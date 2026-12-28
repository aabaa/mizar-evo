# mizar-proof Status Projection

> 正本: [../en/status.md](../en/status.md)。

## 目的

`mizar-proof` は、決定的な proof selection を artifact 向けおよび diagnostics
向けの proof status record へ射影する責務を持つ。

status projection は proof acceptance ではない。trusted acceptance と trusted
`used_axioms` は、status が `KernelCheckStatus::Accepted`、evidence check kind が
`ProofObligation` であり、`KernelVerified` または `DischargedBuiltin` として選ばれた
`mizar-kernel` の `KernelCheckResult` だけに由来する。externally attested evidence、
backend diagnostic、backend が報告した axiom list、proof cache record、witness
metadata、policy assumption、accepted consistency check は、kernel-verified status や
trusted `used_axioms` にならない。

## 入力

projection は次を消費する:

- deterministic selection merge が作る `ArtifactProofSelection` stream;
- 現在の build に対する active `VerifierPolicy` または同等の publication profile;
- VC/artifact producer が供給する stable obligation identity:
  `VcId`、obligation id、`ObligationAnchor`、obligation fingerprint、canonical
  VC fingerprint、canonical local-context fingerprint、dependency-slice
  fingerprint;
- selected trusted class に対し、selected accepted evidence hash に bind された
  optional trusted kernel result reference;
- policy、kernel、ATP、diagnostics owner が作った optional diagnostic または
  explanation reference。

projection は stale または不一致な入力を reject しなければならない。`VcId`、
`ObligationAnchor`、arrival order、completion time、runtime duration、backend profile
runtime、cache hit だけは proof identity ではなく、status reuse に十分ではない。

## 状態モデル

internal projection result は selection winner class と projected obligation status を
分離して保持する:

| Winner class | Projected obligation status | Trusted | Notes |
|---|---|---:|---|
| `KernelVerified` | `accepted` | yes | 対応する accepted proof-obligation kernel result が必要である。accepted artifact status を publishable として project するには matching selected kernel-witness metadata も必要である。committed witness ref は `witness_store::publish_ref` が別に publish する。 |
| `DischargedBuiltin` | `accepted` | yes | 対応する accepted proof-obligation kernel result が必要である。対応する検証済み source-theorem FILE staging のみが下記の限定 publication を可能にし、他の profile は `external_dependency_gap` を保つ。 |
| `PolicyPermittedExternal` | `externally_attested` | no | policy-controlled evidence のみ。trusted `used_axioms` を持たない。 |
| `PolicyAssumed` | `policy_assumed` internal status | no | accepted status や externally attested status と区別したままにする。現在の artifact schema にはこの public obligation status がないため、後続 schema が追加するまでは artifact publication は `external_dependency_gap` である。 |
| `PolicyOpen` | `open` | no | 利用可能なら explanation reference を持つ。 |
| `Rejected` | `rejected` | no | 選択された rejection または policy/kernel diagnostic reference を持つ。 |
| `NoSelectableEvidence` | `open` または `rejected` | no | active policy が `AllowPolicyOpen` で open obligation の publish を許す場合だけ `open`。`RecordDiagnostic` は diagnostics-only であり `rejected` に射影する。それ以外も `rejected`。no-selectable-evidence explanation を持つ。 |

`not_required` は proof selection を必要としない producer-owned obligation のために
予約される。`ArtifactProofSelection` からは emit しない。

projection は `DischargedBuiltin` を `KernelVerified` に潰してはならず、
`PolicyAssumed` を `externally_attested` に潰してはならず、non-trusted status を
`accepted` に昇格させてはならない。

## Trusted `used_axioms`

trusted `used_axioms` projection は、次をすべて満たす場合だけ許可される:

1. selected winner class が `KernelVerified` または `DischargedBuiltin` である;
2. selected proof selection が trusted `used_axioms` availability を報告している;
3. projection input が accepted proof-obligation kernel result、またはそこから導出された
   trusted kernel-owned reference を含む;
4. accepted proof-obligation kernel evidence hash が selection の selected evidence hash と
   一致する;
5. kernel result が policy-tainted ではなく、status が `Accepted`、evidence check kind が
   `ProofObligation` である。

これらが成り立つ場合、projection は kernel-owned accepted result が供給した
trusted used-axiom reference または ordered axiom list をそのまま公開してよい。
projection は backend-reported axiom list、externally attested citation、cache
dependency record、diagnostic hint、policy-assumption dependency を混ぜてはならない。

すべての non-trusted status では trusted `used_axioms` は absent である。untrusted
diagnostic suggestion は diagnostics-owned reference としてだけ持てるが、accepted
dependency fact ではない。

## Diagnostics And Explanations

すべての non-accepted projection は、metadata と diagnostics-owned reference から
作られる安定した explanation surface を持つ:

- `externally_attested` は external admission status、policy fingerprint、selected
  class、selection reason、optional explanation ref を記録する;
- `policy_assumed` は selected class、selection reason、policy fingerprint、
  optional explanation ref を記録する;
- `open` は selected class、selection reason、ordered diagnostic ref、optional
  explanation ref を記録する;
- `rejected` は selected class、selection reason、ordered diagnostic ref、optional
  explanation ref を記録する;
- `NoSelectableEvidence` は selected class、selection reason、ordered diagnostic ref、
  optional explanation ref、generated diagnostic result id を記録する。

structured policy-assumption、open-obligation、rejection-layer、backend exhaustion
detail は diagnostics-owned payload であり、stable diagnostic または explanation ref
を通じて参照される。status projection はそれらの payload を直接 embed しない。

diagnostic ordering は architecture 19 に従う: source identity、source range、
phase order、severity、diagnostic code、stable detail key である。parallel completion
order、backend runtime、cache lookup timing は diagnostic ordering に参加しない。

## Artifact Projection

projection は stable projection data からだけ artifact obligation field を埋めてよい:

- `status`;
- trusted accepted witness が publish 可能な場合の `accepted_witness_obligation_id`;
- non-accepted outcome の `diagnostic_ref` または explanation reference;
- artifact consistency check に使う policy fingerprint と obligation fingerprint。

現在の `mizar-artifact` `ProofWitnessRef` schema version `2.0` は、
`kernel_verified` formula/substitution evidence に対する trusted `ProofWitnessRef`
だけを受理する。
そのため:

- `KernelVerified` は matching selected witness metadata が利用可能な場合だけ accepted
  artifact status を publishable として project できる。status projection 自体は committed
  witness ref を publish しない;
- `DischargedBuiltin` は `with_source_theorem_witness` で対応する検証済み
  reflexivity FILE staging に結び付けるまでは internal projection gap を保つ;
- `PolicyAssumed` は現在の `ObligationStatus` では lossless に表現できない。

これらは integration gap であり、placeholder witness を emit したり status 名を
置き換えたりする許可ではない。

`ProofStatusProjection::with_source_theorem_witness(self, &ProofWitnessStagedRef)`
は検証済み source-theorem FILE1.0/reflexivity Ref3.0 profile のみを受け付ける。
accepted Builtin class、元の obligation id/fingerprint/anchor、selected evidence、
candidate、VC/dependency/policy および used-axiom provenance の一致を要求する。
同じ projection の publication を accepted にし、対応する witness id を設定する。
reuse metadata、selected witness hash の不在、incomplete slice/MISS、呼出側の
currentness 責務を保持する。committed publication は
[witness_store](./witness_store.md#publication-references) が所有する。

## Proof Reuse Metadata

status projection は proof reuse の validation metadata を export する:

- selected winner class;
- projected obligation status;
- `ObligationAnchor`;
- obligation fingerprint;
- canonical VC fingerprint;
- canonical local-context fingerprint;
- dependency-slice fingerprint;
- policy fingerprint;
- selected evidence hash;
- trusted kernel selection で存在する場合の accepted proof-obligation goal polarity;
- `KernelVerified` candidate で利用可能な場合の selected proof witness payload artifact hash
  （`witness_artifact_hash`）。これは committed `ProofWitnessPublishedRef` ではない;
- 存在する場合の deterministic discharge hash;
- 存在する場合の trusted used-axiom reference hash;
- 存在する場合の external admission status;
- selected candidate id、selected-candidate provenance hash、selection reason、
  tie-break key hash を含む matching proof-evidence identity;
- artifact/cache boundary が供給する場合の dependency artifact fingerprint と
  compatible な dependency/proof-reuse schema version;
- diagnostic または explanation reference hash。

この metadata は cache validation predicate である。proof authority ではない。
reuse にはさらに、matching `ObligationAnchor`、canonical VC fingerprint、
canonical local-context fingerprint、dependency-slice fingerprint、compatible verifier
policy、matching proof evidence、compatible referenced dependency artifact と schema が
必要である。cache record は externally attested、assumed、open、rejected、
no-selectable outcome を trusted status に昇格させられず、trusted `used_axioms` も
合成できない。

status projection は上記すべての field に対する安定した proof-reuse validation hash も
export する。将来の `mizar-cache` は、その hash と structured field を reuse
predicate として比較してよいが、一致は cache validation 後に再計算を省けることを
示すだけである。dependency artifact/schema compatibility の欠落、policy
incompatibility、witness hash mismatch、deterministic discharge mismatch、
accepted-goal-polarity mismatch を含む proof-evidence identity mismatch は miss である。
一致しても `ExternallyAttested`、
`PolicyAssumed`、`Open`、`Rejected`、`NoSelectableEvidence` が `Accepted` に
昇格することはなく、trusted `used_axioms` も作られない。

complete な proof-reuse predicate は class-aware である。`KernelVerified` には
selected proof witness hash が必要であり、`DischargedBuiltin` には deterministic
discharge hash が必要である。non-trusted class は exported metadata のままで、
complete proof-reuse hit にはならない。

`ProofStatusProjection::with_dependency_compatibility` は既存の artifact/cache 境界入力を projection 後に付け、validation hash を再計算する。他の field はすべて保持する。入力時の setter と同様、completeness/currentness は確立しない。実ソース reflexivity は deterministic discharge hash を欠き、raw VC slice も incomplete のため、attachment だけでは Cache miss のままである。

## Deferred And External Dependency Gaps

| Gap | Classification | Handling |
|---|---|---|
| `STATUS8-G001` | `external_dependency_gap` | 現在の artifact obligation status には distinct な public `policy_assumed` value がない。projection は内部で区別を保ち、collapse せず artifact publication を defer する。 |
| `STATUS8-G002` | `external_dependency_gap` | 現在の `ProofWitnessRef` trusted reader は `DischargedBuiltin` witness publication を reject する。projection は trusted status と deterministic discharge hash を記録してよいが、witness publication は deferred のままである。 |
| `STATUS8-G003` | `deferred` | diagnostics、artifact emission、manifest commit、cache lookup、ATP early-stop integration は後続 task がこの projection を消費する。この spec は stable metadata だけを定義する。 |

## Public Enum Policy

task 14 は public-enum forward-compatibility procedure をこの module に適用する。
すべての public status-projection enum は downstream-facing API surface であり、
`#[non_exhaustive]` を維持しなければならない。downstream consumer は wildcard match
arm を保つ。artifact-facing status enum はさらに、新しい variant を publish したり
現在の artifact field に map したりする前に artifact schema compatibility review を必要とする。

| Enum | Compatibility decision |
|---|---|
| `TrustedUsedAxiomsError` | forward-compatible |
| `ProjectedProofStatus` | forward-compatible |
| `CurrentArtifactObligationStatus` | forward-compatible with artifact compatibility review |
| `ArtifactPublicationGap` | forward-compatible with artifact compatibility review |
| `ArtifactStatusPublication` | forward-compatible with artifact compatibility review |
| `StatusProjectionError` | forward-compatible |

No exhaustive public enum exceptions are owned by this module.

## Non-Goals

status projection は ATP backend 実行、SAT solving、kernel 呼び出し、substitution
invention、premise selection、proof cache query、witness の stage/publish、artifact
manifest write、proof acceptance を行わない。

## Source canonical components

`source_registration_canonical_components(&SurfaceResolvedArena, &TypedArena, &SymbolEnv, BuildSnapshotId, VcId) -> Result<(CanonicalVcFingerprint, Hash, Hash), String>` は現在の選択 leaf の VC 全体 fingerprint、goal hash、可視 context hash をこの順で既存型・既存 content profile により返す。
同じ不変入力で source proof checker、既存 Core lowering、source VC generator をこの順に fresh 実行する。既存 Proof の generation schema source-existential-registration-v1 と VC schema vc-v1 を使う。既存 source facade の本体・検査順・error は維持し、この操作はそれらの呼出し、default discharge、Kernel 検査を行わない。
同じ source/env で [arena owner producer](../../mizar-resolve/ja/symbols.md#arena-registration-owner-payloads) を呼ぶ。全 original VC の goal と GeneratedFact premise から、実 generated Ref/Not/And/Or row をたどって到達 Core root の集合を得る。現在の実 id は走査だけに使い、caller graph や再構成 payload を受け取らない。欠損・未対応走査は内部 error registration.proof.invalid_source_components で全体拒否する。
保持した同一 checker result、局所生成 Core、変更していない局所 owner map、全到達 root 集合で [Core formula content](../../mizar-core/ja/elaborator.md#source-registration-formula-payloads) を呼ぶ。続けて全 [canonical VC map](../../mizar-vc/ja/vc_ir.md#source-registration-canonical-vc-fingerprints) を得て現在の選択 VcId を要求し、なければ同じ内部 error とする。同じ Core/map でその [goal/context 値](../../mizar-vc/ja/vc_ir.md#source-registration-canonical-goal-and-context) を得る。選択失敗より先に各 upstream error をそのまま伝播し、全成功時だけ tuple を返す。
この呼出し内で実 producer 出力を関連付け、opaque owner/formula byte を caller 入力にしない。返値は限定 content であり、実行 receipt や移譲可能な trust token ではない。source/snapshot の現在性は caller が所有する。既存 hash algorithm/domain/schema framing、汎用 anchor/dependency/status は維持し、新 encoder・公開型・field・adapter・dependency・下位 API を追加しない。
有効な tuple や未証明・偽の source body から受理を導かない。完全な正規 owner/path/source shape、phase 合成 context/dependency、6 field Proof identity、policy/evidence/witness 関連付け、trusted metadata、再利用資格、source 活性化と公開は別作業である。Proof23/Artifact25/17 と Steps6–8 は保留を維持する。
実 source の追加3系列は既存 setup を再利用する。現在 owner/leaf に対する独立 frozen-profile VC/goal/context 期待値と実下位 producer との一致、中立編集・allocator/現在 id 移動・対応済み declaration/registration 並替・module/owner/body 変更と goal/context 分離、実 foreign/malformed/unsupported 入力・不在選択・upstream error 優先・API 入力不変性を扱う。既存 fixture・期待値・全旧 test は変更せず、架空 accepted control や producer profile matrix の複製を作らない。

## Source theorem canonical inputs

`source_theorem_canonical_inputs(check: &mizar_checker::type_checker::SourceTheoremCheck<'_>, snapshot: BuildSnapshotId, vc_id: VcId) -> Result<(CanonicalVcFingerprint, Hash, LocalContextFingerprint, DependencySlice), String>` は既存 status.rs の単一 inline public 関数で、VC・goal・local context・元の owned slice 全体を既存型だけで返す。caller graph・opaque map/bytes・identity・policy・evidence・accepted result は受け取らない。
最初に不変の lower_source_theorem_skeletons(check, None) を呼び、実 error を保ち、この fresh local Core を保持する。
全ての実 Core obligation seed の context と optional goal から、indexing・fallback なしで ordered set 順に重複排除した root を集める。同一 borrowed check・Core・roots で [Core56 source_theorem_formula_payloads](../../mizar-core/ja/elaborator.md#source-theorem-formula-payloads) を呼び、Lemma/computation 拒否を含む完全 profile 検証と error を保ち、validator を複写しない。
同じ Core、caller snapshot、generation schema source-theorem-local-v1、VC schema vc-v1 で [generate_source_theorem_vcs](../../mizar-vc/ja/generator.md#source-theorem-vc-generation) を呼び、周囲の全 operation/validation/順序/error を保つ。
元 Open graph の [VC70 source_theorem_canonical_components](../../mizar-vc/ja/vc_ir.md#source-theorem-canonical-components)(vc_id, &core, &formulas) をそのままの local map で呼ぶ。全 VC69 replay/VC70 error と既存 content grammar/hash を不変に保ち、handoff hash の再ラベル・値の再 encode をしない。
その後だけ、同じ元 graph 全体に discharge_output None で既存 [try_compute_dependency_slices](../../mizar-vc/ja/dependency_slice.md) を適用し、typed error は Display で保つ。実 slices から vc_id を選び、DependencySlice 全体を clone するか正確に internal theorem.proof.invalid_source_canonical_inputs を返す。全処理成功後だけ four-tuple を atomic に返す。
実 Open/TheoremProofStep・entries・unknowns・IncompleteUncacheable/requires_cache_miss・元 collector fingerprint を保つ。汎用 Core fingerprint は None、元 anchor は incomplete/不変のまま。canonical content で保守的 coverage を代用せず、取得不能 Core/owner/syntax content を partial fingerprint へ要求しない。
全入力は不変。VcId はこの呼出しの graph を選び、同じ数値の foreign handle は区別できない。同一呼出しの実 producer 対応であり execution token・currentness 権限ではない。source/snapshot currentness は caller 所有で、skeleton checking は proof acceptance ではない。
default discharge・Kernel/ATP/policy 実行・Complete marker・cache lookup・source 活性化・trusted metadata・witness/publication は作らない。source owner/declaration syntax、完全 anchor/ProofObligationIdentity、合成 phase dependencies、fresh normalized acceptance origin/classification/evidence/witness、通常 ATP projection、Driver/runtime、Steps6–8 完了は別に残す。
既存 term_proof_tests に source_theorem_canonical_inputs_* family を正確に二つ追加し、with_step5c14_theorem_check を helper/extraction 変更なしで使う。family 一は元 T・別 bound/local 名・trivia・実 owner U・snapshots777/778 を facade に渡す。三 component を Rust 前に doc/ 外で準備/review した独立固定 schema literal hash と実 lower VC70 出力へ比較する。同 schema の元汎用 graph を独立再生成し None collector の全 getter/entry/unknown/status/fingerprint と比較し、Open TheoremProofStep・非空 unknown/cache miss・汎用 fingerprint None・元 incomplete anchor 不変も要求する。反復同値と borrowed check 不変性を保ち、中立編集/snapshot は component を保つが partial slice fingerprint の変化/安定は仮定しない。
family 二は valid source の absent VcId(usize::MAX) を既存 genuine generate_core_vcs/VC69 missing-target error と直接比較する。実 proofless Open は valid/absent 選択より前の lowerer status_unsupported を保つ。実 Lemma と computation は lower 成功後、選択前の実 Core56 profile error を保ち、computation の空 context で安全な root 収集を試す。全 error oracle を実 lowerer/producer から直接得て各 API に到達する。Core56/VC69/VC70 matrix を再利用し、旧 source/test/helper/final-brace bytes・fixture/expectation を保つ。成功 lower 捏造・foreign-byte 認証・合成 collector failure・Accepted/Hit/Complete control を加えない。

## Source registration candidate anchors

`source_registration_candidate_anchor(&SurfaceResolvedArena, &TypedArena, &SymbolEnv, BuildSnapshotId, VcId) -> Result<(ObligationAnchor, CanonicalVcFingerprint, Hash, Hash), String>` は現在の選択 leaf の候補 anchor・VC 全体 fingerprint・goal・可視 context hash をこの順で既存型により返す。caller graph／opaque payload／identity／accepted flag は受け取らず、source／snapshot の現在性は caller が所有する。
既存 checker、Core lowering、source VC generator を fresh 実行し、Proof の既存 generation schema source-existential-registration-v1 と VC schema vc-v1 を使う。[source canonical components](#source-canonical-components) と同様に、実 arena owner、全 graph の Ref/Not/And/Or からの Core root 集合、Core formula、全 canonical VC map を得る。上流 error を維持し、欠損／未対応走査・対応には内部 `registration.proof.invalid_source_anchor` を使う。既存 facade を変更せず、2か所用 shared pipeline helper を作らず inline で結合する。
次に同じ source/env で [Resolver syntax producer](../../mizar-resolve/ja/symbols.md#source-registration-syntax-payloads) を呼ぶ。各実 Core Registration item の SymbolId を未変更の局所 owner／syntax map に結び、その現在の CoreItemId に値を対応付け、全 syntax の完全一致を要求する。再解析・origin/label の捏造・caller opaque map・下流再符号化は行わない。同じ Core／formula／syntax／owner で [VC candidate-anchor producer](../../mizar-vc/ja/vc_ir.md#source-registration-candidate-anchor-hashes) を全実行後、選択 VcId が両全 map にあることを要求し、不在なら内部 error とする。続けて実 goal/context を得る。
既存 Proof ObligationAnchor の文字列は正確に `source-registration-candidate-anchor-v1:` と全32 hash bytes の小文字 hex とする。VC 所有 profile の可逆表示であり、Proof の hash／encoder や identity 代用を作らない。既存の非空 constructor 成功後にだけ返す。入力・元 anchor は不変とし、default discharge・Kernel・policy 評価・trusted metadata・Complete marker・依存／status mutation は行わない。
同一呼出しで実 producer を結ぶ best-effort cross-edit 候補であり、一致だけで reuse は許可しない。architecture22 の VC 全体・local context・完全依存・互換 policy・検証 evidence の要求を保つ。完全な構造化 anchor／Proof identity・source 活性化・受理 metadata・witness・公開・runtime 結合は保留する。未証明・偽の source でも候補を持ち得る。Proof23/Artifact25/17 と Steps6–8 は未完了のままとする。
共有 integration test の所有者は [VC profile](../../mizar-vc/ja/vc_ir.md#source-registration-candidate-anchor-hashes) とする。

## Source dependency slices

`source_registration_dependency_slice(&SurfaceResolvedArena, &TypedArena, &SymbolEnv, BuildSnapshotId, VcId) -> Result<DependencySlice, String>` は既存の所有された [VC-local slice](../../mizar-vc/ja/dependency_slice.md) を返し、entries、unknowns、completeness、status、fingerprint を保持する。呼び出し側の Core/VC graph、discharge output、payload、identity、policy、accepted flag は入力にしない。
変更しない source proof checker、Core lowering、source VC generator を順に新規実行し、既存 Proof generation schema source-existential-registration-v1 と VC schema vc-v1 を使用する。上流のエラーをそのまま伝播し、元の Open graph 全体に既存 try_compute_dependency_slices を discharge_output None で適用する。下流エラーは Display の文字列で伝播する。その後だけ VcId を選択して既存 slice を clone し、不在なら内部 registration.proof.invalid_source_dependency_slice を返す。不変入力と既存 facade の本体を保ち、小さな処理をインラインにし、helper、type、field、adapter、dependency、hash profile を追加しない。
VcId は今回の graph に対する検索 handle であり、来歴や現在性の証拠ではない。別 graph の数値が同じ handle は区別できない。source/snapshot の現在性は呼び出し側が担う。default discharge、Kernel check、policy 評価、status/anchor の変更、trusted metadata、witness、publication を行わない。
汎用 Core/Anchor unknown marker と実際の IncompleteUncacheable/cache-miss 判定を保持し、欠落を依存なしと解釈しない。この raw VC-local fingerprint は architecture22 の phase footprint 合成でも、別の source canonical-content profile でもない。完全な六項目 Proof identity、完全依存、受理/reuse、Proof23/Artifact25/17/Steps6–8 は別の課題として維持する。
既存 source setup を再利用する追加の実ソース三系列で、Proof schema による元の下流 producer と single/aggregate leaf の full-slice 一致、neutral/participating source・snapshot 変更でも実際の unknown/cache miss を保持すること、不在 handle・実際の混合/不正/未対応入力・選択前の上流エラー・入力不変性を確認する。不完全 hash が取得不能な内容の変更ごとに変わるとは仮定しない。既存 fixture/expectation/test を保ち、下流 slice matrix を複製せず、架空の下流エラーや受理済み control を作らない。

## Source original obligation identity

`source_registration_obligation_identity(&SurfaceResolvedArena, &TypedArena, &SymbolEnv, BuildSnapshotId, VcId) -> Result<(ProofObligationIdentity, DependencySlice), String>` は raw な限定データと元 Open slice 全体を返す。同じ不変引数で [candidate anchor](#source-registration-candidate-anchors)、[original slice](#source-dependency-slices) の順に既存 producer を呼び、全成功後だけ構築する。上流 error はそのまま伝播し、caller graph・identity・policy・evidence・受理結果は入力しない。
obligation_id は元 anchor 文字列そのものとし、anchor、正規 VC 全体 hash、可視 context hash、実 VC-local slice fingerprint を既存 identity field に写す。obligation fingerprint は Artifact CanonicalHashDomain の Interface family `mizar-proof/source-registration-original-obligation`、version 1.0、除外 path なしで計算する。CanonicalJson object の key は正確に `obligation_anchor`（元文字列）、`vc_fingerprint`、`canonical_goal_hash`、`local_context_fingerprint`、`vc_local_dependency_slice_fingerprint`（hash は全32 byte の小文字 hex）とする。既存の非空 identity constructor と hex helper を使い、constructor error は Display で伝播する。他 profile・既存 facade 本体は変更しない。
6 field 値とともに元の所有 slice 全体を未変更で返し、Open status、entry、unknown、IncompleteUncacheable、必須 cache miss を保持する。この field は VC-local であり architecture22 の合成依存ではない。同値の数値 handle でも現在の入力 graph を選び、この readout は同じ不変 source 引数に結び付く。source/snapshot freshness は caller が所有する。default discharge・Kernel/policy 検査・受理状態・trusted token・status/witness 公開・cache lookup は行わない。
この original-source profile は candidate/payload 依存 witness profile と独立で、汎用合成 identity や reuse/受理 receipt ではない。trusted witness/reuse には完全 phase footprint と同じ検査内の元 source identity・正確な検査済み payload の consumer enforcement が必要で、Proof23/Artifact25/17 と Steps6–8 は未完了とする。
実 source の追加3系列で既存 producer と独立した literal canonical object/domain による全 field/full slice 一致、中立・関与編集/snapshot/現在 handle、選択前上流 error と入力不変性を確認する。不完全 slice は取得不能内容の全変更で hash が変わるとは要求しない。未証明・偽 source も raw identity を持ち得る。既存 test/fixture/expectation は保つ。

## 登録の反証

`RegistrationSatProblem::reconstruct` は呼出側が最新と確認した名前解決後のソース、型付きノード、記号、スナップショットを使う。対象のローカルな証明義務について、代入と由来を含めて引き渡し情報を独自に再構築し、候補全体と比較する。同じ閉じた選択項の反射律の具体例だけを追加できる。現行のスキーマと式の検査許可を確認してから [Kernel に渡す](../../mizar-kernel/ja/checker.md#登録の-sat-検査の準備)。

`check` は保存済みまたは[監督下で生成した](../../mizar-driver/ja/driver.md#登録用証明の生成)証明のバイト列を受け取る。`RegistrationRefutation` が証明するのは今回の SAT 部分だけである。再利用時は入力を再構築し、`replay` で Core、スナップショット、VC、引き渡し情報、候補、符号化全体、検査器と規則の版を比較し、保存したバイト列を再検査する。同じバイト列で別の矛盾も証明できる場合があるが、元の主張の受理は引き継げない。候補の選択、依存関係全体の判定、公開は対象外。

## Source candidate checking

`check_source_registration_candidate(&SurfaceResolvedArena, &TypedArena, &SymbolEnv, BuildSnapshotId, VcId, (LogicProfile, ConcreteFormat), &VerifierPolicy) -> Result<(KernelCheckResult, PolicyDecision), String>` は leaf 1件の fresh 検査を所有し、登録活性化や公開を行わない。encoding tuple は既存の明示 profile/format をまとめるだけで型を追加しない。source checker と Core lowering を再実行し、既存 source/VC schema で元 graph を生成して実 default Discharge を適用する。選択 NeedsAtp leaf に [実 source candidate factory](../../mizar-atp/ja/backend.md#source-registration-candidate-inputs) を使う。未対応・foreign input、不正・Discharged target、実行許可のない policy では checked result や fallback なしで error とする。
candidate の payload kind、完全な target、input/provenance hash、label、symbol mapping を局所的に生成した encoded container と比較する。この比較から UncheckedFormulaSubstitution の encoded_problem_matches を得て、既存 FormulaSubstitution 検査実行許可を要求する。caller の一致 boolean、encoded/candidate pair、context、Accepted result、hash は入力しない。backend observation は作らない。
fresh Core/default-discharge graph 全体から同じ認証済み source handoff を独立再構成する。実 target/profile を期待値とし、schema 2 を明示許可して返却 v2 byte を parse し、この別 handoff の完全な identity/producer entry から通常の [Kernel context](../../mizar-kernel/ja/checker.md) を構築する。import・未対応 context class は空 context の捏造で補わず拒否する。既存 default policy/limit と ProofObligation で通常 check_kernel_evidence を呼び、legacy audit・過去 result を使わない。
実 result を KernelPolicyInput::from_kernel_result と明示 AtpFormulaSubstitution origin で包み、既存 evaluator に渡す。実 PolicyDecision と KernelCheckResult を返し、偽の goal の実拒否 detail も保つ。通常 Accepted/untainted proof check は既存 policy により KernelVerified となり、拒否を手動昇格したり Open/Builtin/external evidence へ置換しない。policy criteria/fingerprint を保つ。
返却値はこの呼出しの検査出力であって selection・source 活性化・witness 公開・artifact status・cache reuse の移転可能な権限ではない。caller が現 source/snapshot freshness を所有する。元 Open/Builtin facade の公開動作を保つ。汎用 by/built-in integration・探索 budget・import context・witness/artifact/cache 公開と全 milestone は保留する。

## Source screened candidate attempt

`try_check_source_registration_candidate(&SurfaceResolvedArena, &TypedArena, &SymbolEnv, BuildSnapshotId, VcId, (LogicProfile, ConcreteFormat), &VerifierPolicy) -> Result<Option<(KernelCheckResult, PolicyDecision)>, String>` は限定した一回の source attempt を明示選択する。通常 checker と同じ実 source 入力・policy を受け、caller Core/VC/evidence pair/context・Accepted flag・上限 override は受けない。
実 source Checker/Core/元 VC/default Discharge の prefix を先頭に保つ。既存 pair 生成位置で、その実 Core/VcSet/選択 VcId、明示 profile/format、policy.instance_search_limits() を ATP の [screen_source_registration_candidate](../../mizar-atp/ja/backend.md#source-candidate-sat-screening) に渡す。下位 producer/profile/全 graph/target error を任意上限の admission より先に保ち、None/zero の読取りだけで実 screen を省略しない。ATP 所有の admission count は先行する source 再構成/extraction 作業全体の budget ではない。
実 screen None（未設定、zero/実 count 超過、SAT-not-Unsat）は post-pair Kernel scheduling permission より前に Ok(None) を返す。有効な下位入力で admission 不在かつ Kernel permission 拒否なら None、実 malformed/foreign/unsupported 入力なら先に error とする。不在時に旧 fallback・通常 Kernel check・acceptance metadata・selection は行わない。screen の純粋 SAT query は既に実行されている場合がある。
実 Some(encoded, candidate) の正確な pair を、既存 payload-kind/全 container 対応、scheduling permission、独立再構成した元 handoff、実 v2 parse、通常 check_source_kernel_handoff、ATP-origin KernelPolicyInput/evaluator tail の順に渡す。default ProofObligation policy/Kernel limit と元 permission error を保つ。pair の破棄・再取得、第二 factory/check pipeline、candidate 由来 context、受理 data の捏造は禁止する。
共有 tail は check/metadata body 全体を保ち、元五値を Some で包む。None は実 screen からだけ返る。この facade は既存 [private payload checker](#source-candidate-witness-projection) に true を渡し、同じ実行の実 result/decision だけへ写し、他の内部出力は互換 checker と同様に捨てる。実 Kernel 拒否は Some（実拒否 result、実 decision）のままとし、昇格・置換しない。
None はこの明示 attempt の不在であり、検査済み拒否や全探索 exhaustion ではない。有無それ自体は selection・witness/publication・reuse・source 活性化・runtime 使用の移転可能な権限を与えない。受理・分類は実際の通常 Kernel result と既存 Proof policy だけに由来する。source/snapshot freshness は caller 所有、policy identity と旧公開動作は不変。全 ATP30/31・Proof23・Steps6–8、探索/列挙/累積制限適用、backend 実行、完全 footprint と trusted publication は保留する。
試験設計は既存 helper と source_candidate_check_bytes による実 source 三系列の追記だけとし、旧 runner/tests.rs prefix 全体、helper/oracle/fixture、source_registration_instance_search_limits_preserve_fresh_check_results を保持する。None/zero・実データ由来 exact/MAX/代表 underflow と有効な旧 check の対比、単一/aggregate/renamed/negative source・両 format の screen と fresh 通常 Kernel/policy 結果、偽定義依存の不在と独立 true sibling、upstream/foreign/wrong/Discharged/未対応 profile・scheduling/複合不在順序・source/policy 不変性を扱う。実 ground pool、parse 済み v2 substitution、equality name、一 query から count を導く。下位 coordinate matrix を再利用し SAT/Kernel matrix や架空 Accepted control を複製しない。
成功時の screen pair と通常 pair は等しいため、実行時の結果/byte 一致で示せるのは admission と fresh 結果の互換性まで。独立 code review で screen 返却 pair が破棄・再取得なしに共有 tail へ届くことを追跡する。observer/counter/injected writer や静的な実装写し試験は追加しない。

## Source candidate metadata

`check_source_registration_candidate_metadata(&SurfaceResolvedArena, &TypedArena, &SymbolEnv, BuildSnapshotId, VcId, (LogicProfile, ConcreteFormat), &VerifierPolicy) -> Result<(KernelCheckResult, PolicyDecision, Option<KernelAcceptanceMetadata>, BackendCandidateEvidence), String>` はこの呼出しで実際に検査した ATP source candidate と raw acceptance 対応だけを保持する。互換 checker とこの facade は [source witness 投影](#source-candidate-witness-projection) の private payload checker を各一度呼び、不要な出力だけを捨てる。上の producer/binding/scheduling/parser/context/check/error 順序と分類、selector の独立 source/candidate 再構成と全 Builtin path を保ち、raw component/version 対応は変更しない。
通常 factory の実 candidate container を返し、この呼出しで parse/check した Formula-v2 bytes 全体、target、encoded input hash、ATP provenance、label、symbol、candidate identity を保つ。caller candidate/result/metadata は受けず、encoding 成功や返却 container 自体は受理ではない。元 Open/Builtin target を default Discharge 後の NeedsAtp target の代わりにしない。
metadata は KernelVerified と実 Accepted・untainted ProofObligation・AssertFalseForRefutation、AtpFormulaSubstitution origin の KernelPolicyInput から得る実 accepted identity が揃う場合だけ Some とする。実 handoff の local_evidence_component_hashes が必要で、対応不能なら None とし、値の捏造や check/classification 変更をしない。拒否 check は実 candidate と None を保ち、上流 error はそのまま伝える。
raw profile/formula/substitutions/provenance は Interface、family `mizar-vc/local-evidence-component/{profile,formula,substitutions,provenance}`、version 1.0 で包む。[VC canonical-v1 content profile](../../mizar-vc/ja/kernel_evidence_handoff.md#local-evidence-component-hashes) は不変で、v2 section-7 equality-instance name を含まない。返す完全な検査済み candidate bytes は name を含むが、これら component identity は v2 payload 全体の hash ではない。
policy は Interface `mizar-proof/verifier-policy`、version `(policy.schema_version(),0)`、digest は実 policy fingerprint。checker version は `(policy.checker_schema_version(),0)`、evidence version は `(parsed.schema_version(),0)` とし、handoff envelope v1 ではなく実検査 wire v2 を記録する。設定 checker requirement は実行中 implementation/toolchain の認証ではない。
target binding は Interface `mizar-vc/kernel-evidence-handoff-canonical` 1.0 と実 handoff canonical hash、accepted result は Interface `mizar-proof/kernel-accepted-evidence` 1.0 と実 ATP-origin accepted identity。import context は未対応なので formula_context_hash は None とし、通常 pipeline が検証する別の local context identity を代入しない。local component provenance と ATP candidate provenance は別の実 identity として保つ。
plain raw data であって TrustedKernelWitnessMetadata、完全 composite obligation/current-source receipt、witness reference、全 payload content hash、backend 実行、committed publication ではない。既存 trusted-token constructor、normal/Builtin reference guard、staging/unsupported publication/reuse gap は保ち、source/snapshot freshness は caller が持つ。将来の witness producer は equality name を含む完全な検査済み payload と現 context/target/policy/result を公開前に束縛する。
三つの追加実 source family で単一/aggregate・renamed source、両 format、snapshot と policy/schema/profile variant について独立した実 candidate/wire/handoff/component/policy/result を比較する。偽定義に依存する leaf は metadata なしの実拒否を保ち、独立 leaf は自分の identity を保つ。互換 checker/selector の意図、mixed/foreign/unsupported、異なる FormulaSubstitution/Builtin permission failure は不変。既存 fixture/expectation の変更や架空の受理 control は認めない。

## Source candidate witness projection

`project_source_registration_candidate_witness(&SurfaceResolvedArena, &TypedArena, &SymbolEnv, BuildSnapshotId, VcId, (LogicProfile, ConcreteFormat), &VerifierPolicy) -> Result<(ProofSelection, ProofWitnessRef, Vec<u8>), String>` は fresh な未公開の通常 ATP source 投影だけを返す。
private check_source_registration_candidate_payload の引数は七つのまま、内部 encoding tuple だけを (LogicProfile, ConcreteFormat, bool) に拡張する。false は通常 factory、true は [screened attempt](#source-screened-candidate-attempt) を使う。返却型は Result<Option<(KernelCheckResult, PolicyDecision, Option<KernelAcceptanceMetadata>, BackendCandidateEvidence, VcKernelEvidenceHandoff)>, String> とし、通常生成は必ず Some。四 caller は互換 checker、raw metadata facade、この投影、screened attempt。旧三 caller は false を渡し、内部 Some を除去する。不在は既存 registration.proof.invalid_source_candidate とし、その後は従来の mapping/destructuring と不要出力の破棄を保つ。旧公開 signature・値・check/error 順序・policy None/zero 挙動・selector の独立再構成・全 Builtin body を保ち、純粋 hex renderer を改名せず再利用する。type/field/adapter/dependency/lower-stage 変更は加えない。
実 KernelVerified decision・同一呼出し metadata・AtpFormulaSubstitution origin の実 KernelPolicyInput を要求する。既存 selector と同様に result target fingerprint と実 candidate target の一致を要求する。実 candidate_id・encoded_problem_hash・ATP provenance と実 target sort_bytes・供給 policy を既存 trusted-input/selection path に渡し、KernelVerified selection を要求する。二度目の producer/check や caller evidence は受けない。非受理・対応欠如・構造失敗は registration.proof.invalid_source_candidate、上流 error は不変で伝える。
返す bytes はこの呼出しで parse/check した Formula-v2 candidate 全体であり、section-7 equality-instance name も含む。実 handoff の別個の local context_identity_hash を保持し、canonical target-binding hash や未使用 import 用 formula_context_hash で代用しない。上の raw metadata 対応、実 parse version 2 と runtime 認証ではない設定 checker requirement を保つ。
Artifact CanonicalHashDomain を excluded path なし・version 1.0 で二つの producer profile に使う。Artifact family `mizar-proof/source-registration-candidate-witness-payload` は検査済み全 byte の小文字 hex を CanonicalJson string として hash する。canonical-v1 component hash や witness-store payload profile とは別である。
Interface family `mizar-proof/source-registration-candidate-obligation` は以下の正確な key の CanonicalJson object を hash する:
`checked_target_bytes`, `local_context_identity_hash`, `candidate_id`, `encoded_problem_hash`, `atp_provenance_hash`, `kernel_profile_fingerprint`, `verifier_policy_fingerprint`, `checker_schema_version`, `evidence_schema_version`, `target_binding_hash`, `formula_evidence_hash`, `substitution_evidence_hash`, `provenance_hash`, `formula_context_hash`, `accepted_result_hash`, `accepted_goal_polarity`, `witness_artifact_hash`。
実 target sort_bytes と raw local-context/input/ATP-provenance digest は小文字 hex、candidate_id は実 string。metadata hash と witness_artifact_hash は完全 artifact-hash string、version は正規 string、import context 不在は null、実 polarity は stable string とする。generic VC/discharge/dependency identity を代入しない。
既存の通常 ProofWitnessRef 2.0 を使い、obligation_id は実 candidate_id、KernelVerified/FormulaSubstitutionKernelEvidence と実 metadata/hash を持つ。path は `proof-witnesses/source-registration-candidate-v1/<lowercase-payload-digest>.bin`。既存の通常 Artifact value writer で構造検証して selection/reference/bytes を返し、Artifact codec/schema は変更しない。
未公開 tuple は TrustedKernelWitnessMetadata・draft・stage/file write・committed-publication proof・selected witness/discharge reuse hash・source 活性化・runtime lease を作らない。source/snapshot freshness は caller 所有。normal/Builtin version guard、不完全 dependency slice、未対応 publication/reuse と全 Proof23/Artifact25/17/Steps6–8 は保留する。
三つの追加実 source family は独立 wire/handoff/metadata/selection と通常 reference round-trip を比較し、単一/aggregate/renamed・両 format・snapshot・policy/schema/encoding profile・全 hash participant（完全 equality-name bytes と別個の local context を含む）を試験する。mixed/foreign/wrong/Discharged/unsupported・異なる scheduling permission・偽定義依存の実 Kernel 拒否と独立受理 leaf identity を保つ。構造 hash/reference mutation を source 受理や公開の証拠にせず、既存 fixture/expectation/test 意図を保つ。

## Source candidate selection

`select_source_registration_candidate(&SurfaceResolvedArena, &TypedArena, &SymbolEnv, BuildSnapshotId, VcId, (LogicProfile, ConcreteFormat), &VerifierPolicy) -> Result<ProofSelection, String>` は同一 source 内の限定 orchestration を所有する。同じ immutable input と供給 policy で check_source_registration_candidate を新たに呼び、caller check tuple・Accepted flag・evidence pair を受け取らない。元 checking/Builtin facade の公開動作を保つ。
同じ input から既存 source checker/Core/original VC/default Discharge producer を独立に再実行し、実 source candidate factory の encoded container と candidate を取得する。既存 schema/API を使い、hash/codec/parser/check 実装を追加しない。fresh Kernel target の algorithm/digest と実 encoded target fingerprint の一致を selection 前に要求する。現 source/snapshot freshness は caller 所有で、局所対応から runtime lease や source reuse receipt は得られない。
実 candidate_id を CandidateSourceId::new に渡す。実 current decision が KernelVerified の場合だけ、この fresh result と AtpFormulaSubstitution origin による ProofEvidenceCandidate::from_trusted_kernel_input を使い、trusted evidence を得られなければ error とする。他は実 decision を ProofEvidenceCandidate::new で保持し、trusted marker・架空 evidence hash を加えない。両者に実 candidate provenance hash を運び、backend/profile/format priority・witness hash を捏造しない。
fresh target の既存 TargetVcFingerprint::sort_bytes identity、実 encoded input_hash、供給 immutable policy の clone で ProofEvidenceSet を構築し、この束縛 candidate 一件を select_winner に渡す。順序・拒否診断・受理 evidence identity/polarity・未公開 reuse metadata は既存 selection が所有する。binding/producer/check/scheduling error は selection なしの Err。実拒否は既存 non-trusted rejected selection とし、別 leaf の受理や Open/Builtin fallback に置換しない。
試験は original/renamed の単一・三登録 source と両 encoding を、実 producer から独立構成した既存 selector 結果へ比較する。false definition の依存 leaf は拒否し、独立 leaf identity を保つ。fresh-source/policy/target/format の失敗で trusted selection を返さず、FormulaSubstitution/Builtin permission を区別する。checking 試験と元 Builtin 挙動は保つ。
返すものはこの呼出しの既存 ProofSelection のみで、selected witness・committed publication を作らない。activation・artifact projection・trusted cache reuse・現 source validity の移転可能な権限ではない。汎用 by/built-in 受理・finder/backend 実行・対応済み witness/obligation metadata・Artifact publication・全 Steps 6–8 は保留する。

## Source discharge checking

`check_source_registration_discharge_candidate(&SurfaceResolvedArena, &TypedArena, &SymbolEnv, BuildSnapshotId, VcId, &VerifierPolicy) -> Result<(KernelCheckResult, PolicyDecision), String>` は元 source graph と実際の既定 Discharge を新たに構成し、VC の関連付けから選択された元 direct-premise handoff を得る。通常のローカル証拠を encode し、既存 BuiltinKernelEvidence の scheduling 許可を要求して元 target/profile で parse・通常の proof-obligation 検査を行う。実結果を BuiltinDischarge origin と供給 policy で分類し、caller 証拠・結果・receipt は受け取らない。
context 組立と通常 Kernel 呼出しだけを既存 ATP 検査・元 built-in 活性化と private に共有する。既存 parser/schema/instance 選択・error・scheduling・origin・policy・活性化の動作を保つ。未対応・foreign 入力や許可されない format は拒否し、偽定義の direct leaf も不変の premise/goal を証明する。汎用受理・信頼された witness metadata・公開は保留し、caller 所有の source/snapshot freshness は reuse receipt にならない。

## Source discharge metadata

`check_source_registration_discharge_metadata` は既存 discharge facade と同じ六つの source/snapshot/target/policy 入力を取り、既存 Result 内で `(KernelCheckResult, PolicyDecision, Option<KernelAcceptanceMetadata>)` を返す。fresh 再構成・元 direct-premise association・通常 encoding/scheduling/parsing/checking・BuiltinDischarge 評価を一つの pipeline で行い、両 facade は [payload producer](#source-discharge-witness-projection) を使い、不要な tuple 値を捨てて公開 signature と既存結果/error を保つ。
実際の DischargedBuiltin、untainted Accepted ProofObligation、既存 accepted identity、AssertFalseForRefutation の場合だけ plain metadata を作る。同じ呼出しの元 handoff/check/current policy を結び、不足・未対応の関連付けは fallback hash や分類昇格なしの None。caller evidence/result/receipt は受け取らない。
全 hash ref は Interface。[VC component profile](../../mizar-vc/ja/kernel_evidence_handoff.md#local-evidence-component-hashes) を profile/formula/substitution/provenance digest に複写し、family は `mizar-vc/local-evidence-component/{profile,formula,substitutions,provenance}`、version は 1.0。target binding は `handoff.canonical_hash()` を `mizar-vc/kernel-evidence-handoff-canonical` 1.0 で複写し、別 context identity と goal-polarity 検査は既存通常 checker が所有する。
policy は `policy_fingerprint().hash()` と family `mizar-proof/verifier-policy`、version `(policy.schema_version(),0)`。accepted result は BuiltinDischarge KernelPolicyInput の `accepted_evidence_hash()` と `mizar-proof/kernel-accepted-evidence` 1.0。checker/evidence schema version は `(policy.checker_schema_version(),0)` と `(envelope.schema_version(),0)`。checker 値は設定された policy requirement であり、checker 実装や実行中 toolchain version の認証ではない。対応 direct handoff は実 empty substitutions・import 不在なので formula_context_hash は None。
raw data association であり trusted witness token・composite obligation/current-source receipt・committed reachability ではない。Artifact の既存 Builtin/version guard、source freshness 所有、staging/publication/reuse、全 Proof23/Artifact25 は不変または保留する。

## Source discharge selection

`select_source_registration_discharge_candidate(&SurfaceResolvedArena, &TypedArena, &SymbolEnv, BuildSnapshotId, VcId, &VerifierPolicy) -> Result<ProofSelection, String>` は同じ immutable 入力で check_source_registration_discharge_metadata を一度呼ぶ。既存 checker/metadata/ATP-selection/活性化の body/error を保ち、caller の result/evidence/metadata を受けず、source/Core/VC/discharge/handoff/check pipeline を再実行しない。
fresh Kernel result の元 target sort_bytes を obligation identity とし、CandidateSourceId は `source-registration-discharge-v1:` と、その bytes の lowercase hex（既存 algorithm/length framing を含む）を連結する。これは安定 candidate 名で、新たな VC/encoded-input hash ではない。ATP translator 用に再分類せず、元 Open target binding を保つ。
実 DischargedBuiltin decision と返却 metadata がある場合だけ、その result と BuiltinDischarge origin で from_trusted_kernel_input を使い、metadata/trusted evidence 不在は error とする。実 metadata の provenance digest を保つ。他の実 decision は untrusted candidate とし evidence/provenance を作らず、上流 error は selection を返さない。実 target、None encoded input、供給 policy を既存 selector と [input-availability 規則](selection.md#encoded-input-availability) に渡す。
既存 ProofSelection だけを返し、実 class/accepted evidence identity/polarity を保つ。deterministic_discharge_hash や witness metadata を作らず、汎用 Core fingerprint/discharge hash は取得不能、dependency slice は incomplete、built-in 公開は unsupported のまま、trusted cache reuse は成立しない。現 source/snapshot freshness は caller 所有で、活性化・lease・status projection・witness staging・artifact commit は加えない。
試験は original/renamed direct type leaf、単一/複数登録、snapshot、既存 policy/schema/profile variant を使い、実 fresh checker/metadata から独立構成した selection と比較する。未対応・foreign・mixed-input failure、無関係の偽定義があっても有効な direct leaf、実 false-correctness candidate 生成/Kernel 拒否を保つ。現在の source producer が error を返す箇所に rejected built-in check を捏造しない。既存 ATP selection/proof/metadata 試験の意図を保つ。

## Source discharge witness projection

`project_source_registration_discharge_witness(&SurfaceResolvedArena, &TypedArena, &SymbolEnv, BuildSnapshotId, VcId, &VerifierPolicy) -> Result<(ProofSelection, ProofWitnessRef, Vec<u8>), String>` は未公開の direct-premise built-in projection だけを新たに生成する。
同一呼出しで parse・検査した Formula v1 の正確な bytes を保持する。private payload checker は既存 source/Core/VC/discharge/handoff/check/metadata の body/error を保ち、compatibility check、raw metadata facade、この projection の３箇所が呼ぶ。既存 selection は raw metadata を一度だけ呼び、ATP 検査と活性化は変えない。
実 DischargedBuiltin、同一呼出し metadata、既存 trusted Kernel input を要求する。source-selection facade と同じ元 target の candidate 名・provenance・None encoding selection を、producer 再実行や caller evidence なしで構成する。他の結果は既存 invalid_source_candidate family とし、上流 error はそのまま返す。

２つの新 producer-owned reference は Artifact の CanonicalHashDomain、excluded path なし、version 1.0 を使う。payload reference は class Artifact、family `mizar-proof/source-registration-discharge-witness-payload` とし、正確な検査済み bytes の lowercase hex を含む CanonicalJson string を hash する。既存 witness-store payload hash とは別の content profile である。
obligation reference は class Interface、family `mizar-proof/source-registration-discharge-obligation` とし、次の正確な key を持つ CanonicalJson object を hash する:
`original_target_bytes`（元 Kernel target sort_bytes の lowercase hex）、`kernel_profile_fingerprint`、`verifier_policy_fingerprint`、`checker_schema_version`、`evidence_schema_version`、`target_binding_hash`、`formula_evidence_hash`、`substitution_evidence_hash`、`provenance_hash`、`formula_context_hash`、`accepted_result_hash`、`accepted_goal_polarity`、`witness_artifact_hash`。
metadata hash は完全な artifact-hash string、２つの version は canonical string、不在の imported context は null、実 accepted polarity は stable string、真正な payload hash は完全な artifact-hash string として複写する。汎用 VC/discharge/dependency fingerprint で代用しない。

obligation_id は選択された source-target 名、witness_path は `proof-witnesses/source-registration-discharge-v1/<lowercase-payload-digest>.bin` とする。lowercase hex は新 producer の実３箇所（target、payload、path）だけで共有し、既存 selector の書式/error は変えない。この metadata/hash から [明示的 built-in reference](../../mizar-artifact/ja/proof_witness.md#built-in-reference-profile) を構成し、Artifact value writer で構造検証して selection・bytes とともに返す。
この tuple は TrustedKernelWitnessMetadata、ProofWitnessDraft、file I/O、committed-publication proof、accepted witness status projection、selected witness/discharge reuse hash を生成しない。既存 unsupported publication、incomplete dependency slice、保守的な汎用 identity と caller 所有の現 source/snapshot freshness を保つ。完全な source producer による artifact 組立、Proof witness staging／publication 統合と完全な Proof23/Artifact25 は保留する。
試験は新鮮な単一/複数 source leaf、改名 source、snapshot/policy、再構成した正確な通常 payload/raw metadata、canonical round-trip、hash/path 入力と上流拒否を使う。実 false-correctness Kernel 拒否と既存 check/metadata/selection の意図を保ち、Artifact の shape mutation を source 受理/公開の証拠に数えない。

## Source existential-registration proof

`prove_source_existential_registration(&SurfaceResolvedArena, &TypedArena, &SymbolEnv,
BuildSnapshotId, &VerifierPolicy) -> Result<RegistrationDatabase, String>` は
[checker](../../mizar-checker/ja/registration_resolution.md#source-existential-registration-proof)・Core・VC・両
handoff を新たに実行する。[VC local transport](../../mizar-vc/ja/kernel_evidence_handoff.md#local-binary-transport) が実 field を frame 化し、Proof は全 term・置換・provenance・context identity・AssertFalseForRefutation
を含む六 section Formula v1 を構造検査し、この段階では受理を検査しない。
ATP の [未信頼 name writer](../../mizar-atp/ja/backend.md#closed-choice-reflexivity-names) が、その parsed 入力から Formula v2 の名前を供給する。
既存 parser と check_kernel_evidence を両 leaf
に自ら適用し、caller Accepted・result summary・cached handoff・diagnostic/hash text を代用しない。

検査前に既存 UncheckedBuiltinDischarge の実行許可を要求し、結果に KernelEvidenceOrigin::BuiltinDischarge を用いる。両 fresh
Accepted・untainted・ProofObligation 結果が既存 KernelPolicyInput/ProofPolicyEvaluator の真正な
DischargedBuiltin を満たす必要がある。同じ認証済み SymbolEnv と checker validation から関数内で既存
ActivationInput/RegistrationDatabase を構築し、全 pattern・正当性 owner・親/nonempty/leaf
関係・source/module/snapshot・handoff hash・現 policy を結ぶ。失敗で活性化や pending 入力変更は起こらず、kernel receipt や trust
policy は追加しない。

返却 database は当該呼出しの module-local 出力であり transferable proof receipt ではない。後続 consumer は同じ認証済み source
orchestration 内で producer を使い、任意の public database を証明権威にしない。item-order visibility と非遡及性を保ち、限定 C3 widening runner はその場で fresh local 出力を消費できる。
限定 C13 consumer は [harness orchestration](../../mizar-test/ja/harness.md#attributed-ambiguity-admission) が所有し、限定 C5 narrower-loci consumer も同一 immutable 入力で単一登録出力を直ちに消費できる。広域 Task274・artifact publication・cluster/reduction 効果は保留する。

## Three-registration source-proof extension

実装した追加 source profile は既存 prove_source_existential_registration signature のまま C13 の記述された全登録3件について checker/Core/VC 全 graph を新たに構成する。
現在の policy による通常 Formula-v2 leaf 6件の検査が全て成功してから、同一環境の full pattern 3件だけを含む database を構成する。失敗時に部分 activation や先行 pending 入力の変更を返さない。
各 association は各自の registration・parent・独立 nonempty seed・両 leaf・実定義依存・handoff hash・source/module/snapshot を結ぶ。callback・呼出側 receipt・別登録の受理で代替しない。
単一登録の挙動と database の非譲渡性を維持する。この prerequisite は C13 overload/属性付き consumer、C3 widening、汎用 Task274/import、cluster closure、publication を実行しない。

## Accepted-module semantic footprints

`source_theorem_module_footprint(source, check, symbols, snapshot, policy)` は不変の `AcceptedModuleFootprint` を返す。既存 Resolver の全 module projection で閉じた theorem profile と完全な環境を認証し、全 owner の各 obligation に既存 Checker・Kernel・policy による fresh な reflexivity 受理を要求する。
`is_complete` はこの有界 semantic-owner 操作だけを表す。contract dependency は正規化 owner、visibility、検証済み集合反射律の全称命題と受理保証を束縛する。definition と runtime execution の dependency は当該 profile に限り明示的に空であり、証明構文・policy・同じ check の正規化 evidence は別の implementation hash に含める。不完全理由があれば全 dependency class と hash を返さず、未対応宣言を inventory から脱落させない。
既存 raw VC slice の完全化、lexical/parser・edition・configuration/lock・toolchain・live source の合成は行わない。cache/reuse、publication、status promotion と一般 module profile は [architecture 22](../../architecture/ja/22.incremental_verification_contract.md#dependency-slice-完全性) の既存境界を保持する。

## Current closed-module proof reuse

`source_theorem_module_reuse(..., previous)` は旧 footprint 操作と同じ完全な accepted-module profile を共有し、不透明な `SourceTheoremModuleReuse` を返す。
全 owner/VC の coverage を検証した場合だけ、現在の projection・保持した proof names・semantic footprint を公開する。独立再構成した owner/proof syntax、canonical VC/context と現在の policy が一致すれば names を再利用するが、現在の handoff の encode・parse・Kernel 検査・policy 評価は必須である。replay 拒否時は fresh な names 生成へ戻り、counter は選択した fresh/replay 分岐を数える。
opt-in の `DischargedBuiltin` projection は認証済み正規化入力、実 names、policy/profile と schema identity を domain-separated discharge hash に束縛する。旧 status API の discharge 不在、raw slice の不完全性、独立した publication 境界は維持する。
compatibility は completeness や capture currentness を与えない。Driver が現在入力の合成 coverage を所有し、Cache は現在の projection と完全な producer result の一致によってのみ既知空依存を認証する。Proof-to-Cache 依存は追加しない。

## Source theorem original obligation identity

`source_theorem_obligation_identity(source: &mizar_resolve::resolved_ast::SurfaceResolvedArena, check: &mizar_checker::type_checker::SourceTheoremCheck<'_>, symbols: &mizar_resolve::env::SymbolEnv, snapshot: mizar_session::BuildSnapshotId, vc_id: VcId) -> Result<(ProofObligationIdentity, mizar_vc::dependency_slice::DependencySlice), String>` を `crates/mizar-proof/src/status.rs` に一つの inline function として追加する。
最初に未変更 SourceVariableSemanticsChecker::check_theorem_skeletons(source, check.typed_ast(), check.scope(), symbols, check.labels(), check.resolved_labels(), None) を呼び、実 error をそのまま保つ。None は既存 ordinary profile で、algorithm-backed receipt 再構成や新 scope/label/現在性 seal ではない。
borrowed slice のまま check.owners() == fresh.owners() を要求し、不一致は内部 `theorem.proof.invalid_source_identity`。owner fact の clone/relabel や caller owner/hash/map を受け入れない。
既定 facade は明示 schema identity producer に `source-theorem-local-v1` と `vc-v1` を渡す。syntax 処理より先に lower-first の元 Open graph 全体、canonical triple と conservative slice 全体を保持する。
要求 VC の実 Theorem anchor から Core item と fresh owner symbol を求め、その symbol の元 syntax だけを選ぶ。syntax/owner 全体の件数一致、Theorem/Unmodified/Normal と検証済み visibility を要求し、先頭行・綴り・数値位置による代用は禁止する。有限 profile と元の量化引用 context は Core/VC が検証し、この identity は引用式による証明 credit を与えない。
実 owner から既存 CanonicalJson の STRING field 七つだけを作る。package_id = owner.symbol.module().package().as_str()、module_path = owner.symbol.module().path().as_str()、namespace = whole-env replay が確立した同じ module-path text、spelling = owner.spelling、role = role 検証後の "theorem"、status = status 検証後の "unmodified"、visibility = 実検証済み visibility。末尾 LF を含む既存 canonical_json_bytes を使い、別 owner 表現/encoding helper は作らない。
ID・FQN・contribution/site・range・provenance path は対応付けだけで owner content から除外する。実 owner JSON bytes、借用した未変更の同一 source syntax、未変更 canonical triple を [VC raw candidate 関数](../../mizar-vc/ja/vc_ir.md#source-theorem-candidate-anchor-hash) に渡す。hash grammar は VC が所有する。
厳密な `source-theorem-candidate-anchor-v1:` と candidate hash 全32 bytes の既存 source_discharge_hex から既存 ObligationAnchor を作る。可逆 presentation であって Proof 独自の anchor hash ではなく、constructor error は to_string のまま保つ。
既存 CanonicalJson の STRING key 五つだけを作る。obligation_anchor = candidate string、vc_fingerprint = vc.hash() の32-byte lowercase hex、canonical_goal_hash = goal の同 hex、local_context_fingerprint = context.hash() の同 hex、vc_local_dependency_slice_fingerprint = 元 slice.fingerprint().hash() の同 hex。
既存 CanonicalHashDomain(HashClass::Interface, "mizar-proof/source-theorem-original-obligation", SchemaVersion::new(1, 0)) で excluded path 無しに object を hash する。既存 ProofObligationIdentity::new(candidate.as_str().to_owned(), candidate, obligation_fingerprint, vc.hash(), context.hash(), original slice.fingerprint().hash()) を使い constructor error は to_string のまま保つ。obligation_id と anchor は意図的に同じ。identity と所有する元 slice 全体を不可分・変更無しで返す。
実 producer を結び付けるだけで acceptance/reuse/publication 権限は与えない。source/snapshot/filesystem 現在性は caller 責任で、foreign numeric id 一致は認証にならない。元 anchor、不完全 footprint/cache miss、acceptance origin/evidence/witness、ordinary ATP、Driver/runtime/cache、広域 Steps6–8 の保留を保つ。
test plumbing は既存 source_registration_owner_inputs を pub(super) にし、dotted module を親 directory のある階層 source path へ写し、単一 component の path と producer operand を保つ。既存 scope/type/label/check assembly だけを term_proof_tests の private with_source_theorem_check(ast, source, symbols, consume) に抽出する。元 wrapper の source 準備・parameter は完全に保つ。wrapper と新三系列が helper を使い、他の既存 bytes/test intent は保つ。
source_theorem_obligation_identity_* は exact_genuine_fields_and_slices、neutral_allocation_and_participating_edits、preserve_upstream_errors_and_inputs の三系列だけ。真正 arbitrary-source Frontend/parser/collector と同一 arena/env/check を使い、最初に VcId::new(0)、snapshot 777/778 の実旧 canonical inputs を得る。実装前の独立 normalized-owner/syntax/Core/VC/candidate literal と実旧 slice fingerprint による別記述五-key object で全六 getter、正確な anchor/id、slice 全体/entry/unknown/status/kind/completeness/fingerprint/cache miss、反復性、raw 空 owner/syntax error、入力/先行結果不変を検証する。
中立 Unicode trivia/whitespace と実 SourceId skip7 は candidate を保ち実旧 full slice を保持するが、full identity/slice の snapshot 安定は推論しない。真正 package/module（dotted path 含む）・owner label・binder・proof-local spelling edit は該当内容に参加する。Resolver private-neutrality と下位 profile matrix を再利用し、成功する private wrapper、並替え/先行 Lemma receipt、意味同値を捏造しない。
真正 foreign/augmented/recovered source/env の新 error を実既存 checker replay と比較し、不在 VcId も併用して順序を検出する。ordinary Lemma/open・multiowner check が真正に構築可能なら実旧 canonical-input error と比較し、valid source の不在選択も旧 error を保つ。全 asserted API を実行し、架空の正常 AST/owner/check、Accepted/Hit/Complete、placeholder dependency は使わない。

## Source theorem reflexivity check

`check_source_theorem_reflexivity(source: &SurfaceResolvedArena, check: &SourceTheoremCheck<'_>, symbols: &SymbolEnv, snapshot: BuildSnapshotId, vc_id: VcId, policy: &VerifierPolicy) -> Result<(KernelCheckResult, PolicyDecision), String>` は既存 status.rs の互換 facade とし、従来の二-field result と error を保つ。
private check_source_theorem_reflexivity_payload は未変更の下記 pipeline と private 第七引数 include_metadata bool を持つ。直接caller六つは互換check/selection/same-result compositionと[original-graph checking](#source-theorem-reflexivity-original-graph) (false)、raw metadata/wireとwitness projection (true) とし、(KernelCheckResult, PolicyDecision, VcKernelEvidenceHandoff, Vec<u8>, Option<KernelAcceptanceMetadata>, CoreIr, VcSet) を返す。未変更の実 check/evaluator decision の後の true 分岐だけへ既存 guarded metadata mapping と local import を移し、先行 BuiltinDischarge origin で実 KernelPolicyInput を再導出して実 parsed.schema_version() を使う。false 分岐に component/metadata/hash 作業・失敗・Kernel 呼出し・parse・encode を加えない。
最初に指定 source/env、check.typed_ast()/scope()/labels()/resolved_labels()、None で通常 SourceVariableSemanticsChecker::check_theorem_skeletons を replay して error を保つ。その後 borrowed check.owners() == fresh.owners() を要求し、不一致は内部 theorem.proof.invalid_source_evidence。
fresh check を None で lower し、source-theorem-local-v1/vc-v1 と caller snapshot で [raw graph API](../../mizar-vc/ja/generator.md#source-theorem-vc-generation)、同じ Core/graph/selected id で未変更 build_source_theorem_kernel_handoff を呼ぶ。元 Open graph/anchor/status と VC69 whole replay/profile validation を保ち、不要な metadata のため default discharge/Core56/canonical inputs を呼ばない。
実 original handoff envelope の target/profile から通常 schema1 encode_local_evidence(None) と FormulaEvidenceParseContext::v1 parse を行う。未変更 ATP43 encode_local_variable_reflexivity_names を実 parsed variable-equality goal に適用し、同じ handoff からその names で schema2 を encode、同じ target/profile parse context で schema2 を明示許可して通常 parse する。
この手続は決定的 local-reflexivity BuiltinDischarge evidence を意図的に構築し、origin を結果より前に明示する。KernelAccepted/generic Unknown から推定しない。ATP encoded problem/encoded_problem_matches operand は存在しない。
実 stable wire 構築後、Kernel より前に既存 ProofPolicyEvaluator の UncheckedBuiltinDischarge scheduling を要求し、拒否は内部 theorem.proof.kernel_policy_rejected。実 original handoff/parsed schema2 で未変更 check_source_kernel_handoff を再利用し、registration.proof.context error を保つ。
実 result を KernelEvidenceOrigin::BuiltinDischarge と共に KernelPolicyInput::from_kernel_result、既存 evaluator.evaluate_candidate へ渡し、真正 rejection を含む実 result/decision を返す。checker/lower/raw graph/VC69/encode/name の String error は直接保ち、parser error だけ Debug を theorem.proof.parse:{error:?} に写す。自身の profile/owner 不一致は theorem.proof.invalid_source_evidence とし、public diagnostic registry/emission は変更しない。
既存 term_proof_tests に真正 source 三系列だけを追加し、source_registration_owner_inputs/with_source_theorem_check の旧 fixture/helper intent を保って再利用する。通常 formatting と local import alias を使う。
第一系列は original/renamed/trivia/allocation/module/snapshot、実 normal KernelAccepted/DischargedBuiltin、実 fixed schema の独立 generic graph 構築による正確な original target、ProofObligation kind、taint/used-axioms、不変性/反復性を検証し、旧 canonical/identity/full-slice 結果を保つ。
第二系列は実 enabled/disabled/strict policy-format scheduling を API から検証し、真正 enabled 成功/disabled 拒否を要求する。caller boolean/架空 accepted input は使わない。
第三系列は foreign/augmented/recovered source/env の実 checker error が不在選択/policy より先に来ることを保ち、構築可能な真正 Lemma/open/multi/cited profile error を実 lower/VC69 と比較して旧 missing-selected-id error を保つ。既存 no-name/foreign-target/context refusal、lower/oracle matrix を再利用し、Kernel-context wrapper 複製/旧期待変更をしない。
入力は不変で filesystem/source/snapshot 現在性は caller 責任。identity metadata/witness/publication/cache/reuse 権限/full acceptance gate/広域 Steps6–8 closure を返さず、架空 DischargeOutput/Accepted/Hit/Complete、caller payload/hash/graph 代用、Kernel/policy/encoder/try_discharge 変更をしない。

## Source theorem reflexivity selection

`select_source_theorem_reflexivity(source: &SurfaceResolvedArena, check: &SourceTheoremCheck<'_>, symbols: &SymbolEnv, snapshot: BuildSnapshotId, vc_id: VcId, policy: &VerifierPolicy) -> Result<ProofSelection, String>` は既存 status.rs の一つの inline facade とし、[共通の真正検査 payload](#source-theorem-reflexivity-check) を同じ immutable 入力と private include_metadata=false で一度だけ呼んで実 result/decision を取り出し、上流エラーをそのまま返す。
結果取得より前に既存手続きの明示的 BuiltinDischarge origin を選び、受理結果から推測しない。選択対象は実結果の target.sort_bytes とし、snapshot-local Kernel target を theorem の六フィールド original identity や canonical VC と混同しない。
private select_source_theorem_reflexivity_result(&KernelCheckResult, owned crate::policy::PolicyDecision, prior explicit KernelEvidenceOrigin, &VerifierPolicy) -> Result<crate::selection::ProofSelection, String> が local import/error を含む下記の未変更 post-check assembly を所有する。その body だけを移し &result を result に正規化する。実 production 直接 caller はこの selector、[witness](#source-theorem-reflexivity-witness-projection)、[same-result composition](#source-theorem-reflexivity-same-result-composition) の三つを必須とし、それぞれ同じ実 result と検査前に選んだ origin を渡す。
CandidateSourceId は `source-theorem-reflexivity-v1:` と target 全バイトの lowercase hex を既存 source_discharge_hex で連結する可逆名であり、新しい hash profile ではない。constructor 失敗は内部 theorem.proof.invalid_source_selection とする。
実 decision が DischargedBuiltin の場合だけ、実 result と明示 origin から作る KernelPolicyInput を既存 ProofEvidenceCandidate::from_trusted_kernel_input に渡し、trusted evidence 不在も同じ内部エラーにする。他の実 decision は既存 ordinary candidate に保持し、信頼へ昇格しない。
この候補、実 target bytes、encoded input の None、現在 policy の clone を変更なしの ProofEvidenceSet/select_winner に渡し、実 selection 全体を返す。producer のない priority、provenance、deterministic discharge、witness hash を設定しない。
marker/class/evidence hash/polarity の検査と順序は既存 selection が単独所有する。実 builtin 選択でも ExternalDependencyGap と witness/discharge/provenance hash 不在を保つ。trusted used-axiom availability は実受理結果だけを参照し、記録を合成しない。
追加する source_theorem_reflexivity_selection_* は二系列だけとし、実 check と既存 selector から独立に構成した期待値との selection 全体比較、source/rename/allocation/package/dotted-module/snapshot/policy、受理 hash/polarity と欠落 metadata、反復と入力・先行結果の不変性を扱う。実 check エラー・無効 format・上流順序を保持し、既存三検査系列と Kernel/name/profile 行列を再利用する。架空の受理・拒否 source control や context wrapper を追加しない。
source/snapshot/filesystem currentness は caller 所有。これは fresh selection だけであり、original identity 関連付け、metadata/wire 保持、witness/status/publication/activation/cache/reuse、一般受理や Steps6–8 完了を与えない。既存 checker/policy/selector/test/helper の振る舞いを変えない。

## Source theorem reflexivity status projection

`project_source_theorem_reflexivity_status(source: &SurfaceResolvedArena, check: &SourceTheoremCheck<'_>, symbols: &SymbolEnv, snapshot: BuildSnapshotId, vc_id: VcId, policy: &VerifierPolicy) -> Result<(ProofStatusProjection, mizar_vc::dependency_slice::DependencySlice), String>` は同じ immutable source 入力だけを取る既存 status.rs の一つの inline facade とし、caller の selection/identity/result/hash は受け取らない。
まず [source_theorem_obligation_identity](#source-theorem-original-obligation-identity) から実六フィールド identity と元 slice 全体を保持し、次に同じ source/check/env/snapshot/選択 id/現在 policy で [select_source_theorem_reflexivity](#source-theorem-reflexivity-selection) を呼ぶ。両 String error をこの順で直接伝播する。
実選択 id と真正 selection を既存 VcProofSelection で関連付け、空 portfolio と一つの builtin 入力を変更なしの merge_artifact_proof_selections に渡す。owned 出力は一行だけとし、cardinality 不正は内部 theorem.proof.invalid_source_status、実 merge error は Display とする。caller flag や作られた Accepted outcome で代用しない。
実 merged selection/現在 policy の clone/実 original identity を変更なしの ProofStatusProjectionInput::new/project_status に渡し、optional setter は全て使わない。実 projection error を Display に写し、projection 全体と変更なしの元 slice 全体を返す。
実 normal Kernel result 由来 trusted evidence は既存 selection、class からの写像は既存 projection が所有する。真正 builtin の内部 Accepted でも ExternalDependencyGap(DischargedBuiltinWitnessUnsupported)、accepted witness id 不在、trusted-used-axiom ref/hash 不在、provenance/discharge/witness/encoded producer 不在を保つ。selection の availability から保持されていない axiom 記録や空リスト hash を作らない。
元 slice の Open status、非空 entries/unknowns、IncompleteUncacheable と requires_cache_miss を保ち、projection は fingerprint だけを受け取る。compatibility/discharge 不在では局所 reuse predicate も false であり、完全な phase footprint を証明しない。compatibility token/cache Complete environment/metadata/wire/witness/publication を作らない。
同じ immutable genuine producer 入力による通常の source 関連付けであり、retained-wire/同一 Kernel 検査 provenance、転送可能な acceptance/currentness token、異なる Kernel target と canonical VC/anchor/composite identity domain の比較ではない。source/snapshot/filesystem 現在性は caller 所有。
追加する真正 source 二系列は既存 producer の identity/selection/merge/projection から独立に組み立てた projection 全体と元 slice 全体を比較する。source/rename/trivia/allocation/package/dotted-module/snapshot/policy で六 identity fields、実 accepted class/gap/None fields/reuse miss、反復、入力と先行結果の不変性を保つ。disabled policy/不在選択/foreign/recovered source で実 identity-first と後続 selection error 順を保持し、既存 Kernel/name/profile/identity/selection 行列を再利用する。架空 control や新 context helper は追加しない。
既存 producer/policy/selector/merge/projector/test/helper/保護 artifact を変えない。全 source activation、Artifact status/publication、witness token/reachability、完全依存/reuse、通常 ATP/finder、Steps6–8 は未完のまま。

## Source theorem reflexivity status with used axioms

`project_source_theorem_reflexivity_used_axioms_status(source: &SurfaceResolvedArena, check: &SourceTheoremCheck<'_>, symbols: &SymbolEnv, snapshot: BuildSnapshotId, vc_id: VcId, policy: &VerifierPolicy) -> Result<(ProofStatusProjection, mizar_vc::dependency_slice::DependencySlice), String>` は[same-result composition](#source-theorem-reflexivity-same-result-composition)の互換射影とし、caller の result/selection/hash/identity/list/decision/flag を取らない。下記の未変更pipelineはその合成が所有する。
最初に同じ五 source 入力で未変更 [source_theorem_obligation_identity](#source-theorem-original-obligation-identity) を呼び、真正元六-field identity と元 slice 全体を保持する。明示 KernelEvidenceOrigin::BuiltinDischarge を選んでから include_metadata=false の [payload check](#source-theorem-reflexivity-check) を一度だけ呼ぶ。identity、check の String error を直接この順で伝播し、Kernel 再検査や context/handoff 再構築をしない。
実 decision.class DischargedBuiltin を要求し、同じ result、所有 decision、先行 origin、現在 policy で private [result selector](#source-theorem-reflexivity-selection) を呼び、その String error を直接保つ。selected_class DischargedBuiltin を要求する。自身の association/class/cardinality 不正は内部 theorem.proof.invalid_source_used_axioms_status とする。
同じ実 result から既存 TrustedUsedAxiomsRef::from_kernel_result(&result, origin) を導出し、実 factory error を Display/to_string に写す。raw field 複写、test constructor、caller list、新 hash、偽空 hash を使わない。既存 [trusted used-axioms 条件](#trusted-used_axioms) が引き続き権威を持つ。
空 portfolio と一つの実 VcProofSelection(vc_id, selection) を未変更 merge_artifact_proof_selections に渡し、Display error を保ち、出力一つを要求する。実 merged selection/現在 policy clone/元 identity を ProofStatusProjectionInput::new/project_status に渡し、optional setter は .with_trusted_used_axioms(actual_reference) だけを使う。projector Display error を保ち、projection 全体と元 slice 全体を atomic に返す。
現在 policy、trusted class、availability、同一 accepted-evidence hash の検証、実記録由来 reference/hash の保持、既存 reuse-validation hash の計算は既存 projector だけが所有する。reference は accepted evidence identity/hash/count を持ち、FQN、完全 import/source map、artifact 出力ではない。
[旧 status](#source-theorem-reflexivity-status-projection) は production byte 同一で、trusted-reference/hash None の出力全体を保つ。新真正 status も内部 Accepted/Builtin と ExternalDependencyGap(DischargedBuiltinWitnessUnsupported) を保ち、accepted witness id と encoded/provenance/witness/discharge/compatibility/explanation producer はない。元 identity/fingerprint を witness composite にしない。
元 slice 全体の Open、非空 entries/unknowns、IncompleteUncacheable、requires_cache_miss と局所 reuse false を保つ。実 imported 記録ゼロは通常 Kernel 結果から public factory 経由で得て、偽 list/hash で作らない。実 nonempty source import は未対応。source/snapshot/filesystem currentness は caller 所有とし、witness token/constructor visibility、Draft/stage/file I/O/publication/cache Complete/完全 footprint/activation、広域 Steps6–8 完了を追加しない。
既存 proof_verification.rs に真正二系列だけを追加し、旧 test/helper/import/fixture/.miz/expectation の全 byte と source_registration_owner_inputs/with_source_theorem_check を保つ。helper/context wrapper や架空 Accepted/Rejected/None/Hit/Complete control は作らない。
`source_theorem_reflexivity_used_axioms_status_matches_real_kernel_and_original_slice`: facade より先に真正旧 original identity/元 slice 全体、互換 result/decision、selection/旧 status 全体を得る。期待 reference は実 result と先行明示 Builtin origin から public factory だけで作り、実 used_axioms().len()、accepted hash/polarity/class/ProofObligation/no-taint を使う。実 ref setter と元 identity で独立 merge/project し、projection/slice/reference 全体、元六 identity domain/現在 policy、Some 実 ref/hash/evidence 対応、fail-closed field/miss、旧 None 出力全体を比較する。list/hash を入力せず、対応 profile の空記録を実観測として確認する。
真正七変種（original、binder-only rename、proof-local-only rename、Unicode trivia、実 SourceId 差を確認する skip7、package、dotted module）、snapshot777/778、original の六 policy（default、release requirekernel、developmentBuiltinOnly、profile-id、policy schema2、checker schema2）と他変種の default を使う。真正反復と source/check/env/現在 policy/先行結果の不変性を要求する。全 rename の wire/hash 変化を仮定せず、witness hash/metadata oracle や旧行列を複製しない。
`source_theorem_reflexivity_used_axioms_status_preserves_identity_first_errors`: 旧 check/無効 policy error が異なっても新 API unwrap_err と実 identity unwrap_err を最初に比較し、identity 成功後に実互換 check unwrap_err と比較する。original の disabled empty/formula-only/不在 id、構築可能な Lemma/open/multiple/cited、foreign/augmented/recovered source/env、複合 absent+disabled 順序を実行し、先行真正成功/入力を保つ。到達不能な accepted-metadata/factory/selection/None/rejected 分岐と nonempty import を明示し、下位 real-Kernel の nonempty/rejected/tainted/consistency/mismatch tests を source producer coverage とせず保持する。

## Source theorem reflexivity metadata and checked wire

`check_source_theorem_reflexivity_metadata(source: &SurfaceResolvedArena, check: &SourceTheoremCheck<'_>, symbols: &SymbolEnv, snapshot: BuildSnapshotId, vc_id: VcId, policy: &VerifierPolicy) -> Result<(KernelCheckResult, PolicyDecision, Option<KernelAcceptanceMetadata>, Vec<u8>), String>` は既存の不変 source 入力だけを取る。
[共通の真正 payload](#source-theorem-reflexivity-check) を private include_metadata=true で一度だけ呼び String error を保ち、実 result/decision/optional metadata/実際に parse・検査した schema2 bytes を未変更の公開四-tuple へ投影する。payload は実 result より前に明示的 BuiltinDischarge を選び、再検査・再 encode で対応を作らない。
metadata が Some になるのは実 DischargedBuiltin、Kernel Accepted、taint 無しの ProofObligation、実 AssertFalseForRefutation polarity、真正 accepted evidence hash、未変更 local_evidence_component_hashes の成功が揃う場合だけで、それ以外は None。guarded field map の所有元は本節のみとし、対応を未変更のまま private payload の true 分岐へ移す。互換 check/selection に新 hash 作業や失敗を加えない。
既存 Interface ArtifactHashRef を使う。実 v1 四 component を順に kernel_profile_fingerprint/formula_evidence_hash/substitution_evidence_hash/provenance_hash へ写し、mizar-vc/local-evidence-component/{profile,formula,substitutions,provenance} と schema1.0 を使う。文法は [VC component owner](../../mizar-vc/ja/kernel_evidence_handoff.md#local-evidence-component-hashes) が所有し、equality names を除くため検査済み schema2 wire 全体の hash ではない。
verifier_policy_fingerprint は mizar-proof/verifier-policy、schema(policy.schema_version(),0)、現在の policy_fingerprint().hash() とする。checker_schema_version は設定値 policy.checker_schema_version(),0 であり runtime checker/toolchain の認証ではない。evidence_schema_version は実 parsed version,0 を用い、v1 envelope version で代用しない。
target_binding_hash は mizar-vc/kernel-evidence-handoff-canonical、schema1.0、実 handoff.canonical_hash() とし、formula_context_hash は None。accepted_result_hash は mizar-proof/kernel-accepted-evidence、schema1.0、先行する明示 origin による実 accepted evidence hash のみ。新 hash profile や target/context/composite 代用を追加しない。
実 result/decision 全体、任意の plain metadata、実際に検査した所有 bytes を返す。caller が複写できる metadata/bytes は opaque trusted witness metadata、commit publication、source currentness、転送可能な受理 token を作らない。本 raw facade は引き続き元 identity や別 context/composite binding を返さず、それらの対応は [witness 投影](#source-theorem-reflexivity-witness-projection) が所有する。完全 footprint、trusted witness/discharge/publication/reuse は保留し、既存 status は不完全な元 slice 全体と miss を保つ。
追加する source_theorem_reflexivity_metadata_* は真正 source/check/env helper を変更せず使う二系列だけ。既存 original handoff、通常 v1 parse、実 reflexivity names と schema2 wire/parse を新 facade より先に独立構築する。全 metadata field を既存 component/現在 policy/実 result producer と比較し、返す bytes 全体と実互換 result/decision、代表 source/allocation/package/dotted-module/snapshot/policy、反復、入力・先行結果の不変性を検証する。
実 upstream profile/source/env/不在選択/無効 policy の error を既存互換 check と比較し、旧 selection/status/normal-Kernel/name/identity 行列を全て保つ。架空の rejected/None-metadata control、Kernel-context wrapper 複写、旧 test intent 変更、別実行の一致による provenance 主張で coverage を作らない。
旧 checker/selection の戻り型、policy/Kernel/VC/ATP/Artifact の振る舞い、保護 artifact、source activation、通常 finder/runtime/cache、広域 Steps6–8 完了を変えない。

## Source theorem reflexivity witness projection

`project_source_theorem_reflexivity_witness(source: &SurfaceResolvedArena, check: &SourceTheoremCheck<'_>, symbols: &SymbolEnv, snapshot: BuildSnapshotId, vc_id: VcId, policy: &VerifierPolicy) -> Result<(ProofSelection, mizar_artifact::proof_witness::ProofWitnessRef, Vec<u8>), String>` は既存 status.rs の一つの inline public facade で、同じ六つの不変 source 入力だけを取る。caller の result/wire/hash/identity/decision/flag は取らない。
まず policy を除く同一の五 source 入力で [source_theorem_obligation_identity](#source-theorem-original-obligation-identity) を呼び真正 identity を保持する。未使用の元 slice 全体だけを未変更で破棄し、戻り field や Complete 主張を追加しない。次に実 result より前に明示 BuiltinDischarge origin を選び、include_metadata=true の [実 payload check](#source-theorem-reflexivity-check) を一度だけ呼ぶ。identity、payload の String error をこの順で直接伝播する。
実 DischargedBuiltin decision と同一呼出しの metadata Some を要求する。実 result と先行 origin から実 accepted polarity/KernelPolicyInput を導出し、既存 trusted candidate factory Some と既存 selection の selected class DischargedBuiltin を要求する。association、metadata 欠落、trusted factory、selection class、structural writer の失敗は internal theorem.proof.invalid_source_witness。
private [共通 result selector](#source-theorem-reflexivity-selection) へこの実 result、所有 decision、先行 origin、現在 policy を渡し、その失敗を既存 invalid_source_witness に写す。先行 guard/error 順序と optional field 欠落を含む selection 全体を保つ。未変更 composite 用 target_hex だけをこの実 result から再計算し、raw metadata は実 provenance を別に保持する。
二つの producer-owned profile は既存 CanonicalHashDomain/CanonicalJson、version1.0、excluded path 無しとする。codec/hash primitive/type/field/adapter/dependency を追加しない。
Artifact family `mizar-proof/source-theorem-reflexivity-witness-payload` は同一呼出しで実検査した schema2 の全 byte（equality names を含む）の lowercase hex を一つの CanonicalJson STRING として hash する。v1 component や witness-store payload profile とは別。
Interface family `mizar-proof/source-theorem-reflexivity-obligation` は次の厳密な 15 key の CanonicalJson OBJECT を hash する:
`original_obligation_fingerprint`, `checked_target_bytes`, `local_context_identity_hash`, `kernel_profile_fingerprint`, `verifier_policy_fingerprint`, `checker_schema_version`, `evidence_schema_version`, `target_binding_hash`, `formula_evidence_hash`, `substitution_evidence_hash`, `provenance_hash`, `formula_context_hash`, `accepted_result_hash`, `accepted_goal_polarity`, `witness_artifact_hash`。
元 identity.obligation_fingerprint()、実 Kernel target.sort_bytes の全 byte、同一実 handoff.context_identity_hash() は lowercase-hex STRING。旧 identity は既に anchor/canonical VC/goal/元 context/slice fingerprint と id==anchor を結ぶため、六 field をこの object に複写しない。
全 metadata hash reference と full witness hash は完全な to_artifact_hash_string STRING、両 version は canonical schema-version STRING、imported formula_context_hash は null、実 accepted polarity.as_str() は STRING とする。guard/field の唯一の所有元は [raw metadata 対応表](#source-theorem-reflexivity-metadata-and-checked-wire) であり、実 schema2 version は envelope1 や runtime checker 認証ではない。
handoff.context_identity_hash() は [独立 VC context owner](../../mizar-vc/ja/kernel_evidence_handoff.md#conceptual-handoff-shape) が所有する。target_binding_hash/canonical binding/元 context/v1 component hash で代用せず、context のための第二 handoff/check を構築しない。元 identity/id/fingerprint、Kernel target、canonical binding、handoff context、新 composite は別 domain のままで、反復一致は実行 receipt ではない。
既存 ProofWitnessRef を [Artifact built-in profile](../../mizar-artifact/ja/proof_witness.md#built-in-reference-profile) により構築する。schema3.0、実元 identity.obligation_id()、新 Interface composite obligation_fingerprint、DischargedBuiltin/FormulaSubstitutionKernelEvidence、full payload witness_artifact_hash、未変更の同一呼出し raw metadata を使う。
path は `proof-witnesses/source-theorem-reflexivity-v1/<lowercasepayload digest>.bin`。既存 builtin_proof_witness_ref_json で検証して、実 selection/reference/実 wire の全体を atomic に返す。codec は変更しない。
通常の caller-copyable reference は未公開データであり、TrustedKernelWitnessMetadata/CommittedWitnessPublicationProof、draft/stage/file write、selected witness/discharge、reuse/currentness、runtime checker 認証、CompleteSlice/phase footprint、activation/publication を作らない。既存 unsupported Builtin status、不完全な元 slice 全体/cache miss、通常 ref2/enclosing profile、publication guard は未変更。
他の全 production byte、公開出力/error、真正 check/evaluator 順序、通常 Kernel/policy/registration/VC/ATP/Artifact body と、既存 Kernel helper の実直接四 caller・raw VC generator の実三 caller を保つ。三 caller の共通 selection assembly だけを移し、新 field、fixture、source-handoff 再構築を追加しない。
既存 proof_verification.rs に真正三系列だけを追加し、旧 helper/test/import/fixture/.miz/expectation の全 byte を保持する。未変更 source_registration_owner_inputs/with_source_theorem_check を再利用し、新 helper/context wrapper を作らない。
`source_theorem_reflexivity_witness_matches_original_identity_and_checked_wire`: facade より前に真正元六-field identity/不完全 slice 全体と旧公開 raw check/result/decision を独立取得し、実元 Core/raw VC/handoff、v1 parse、実 ATP names、厳密 v2 wire/parse/context、policy input/polarity/trusted factory/旧 selection、既存 CanonicalJson/Artifact field による期待 15-key composite/full-wire hash/reference を独立構築する。selection/reference/bytes 全体、全旧 identity field/domain/anchor id、metadata/schema2/names/context/target/accepted hash、旧 selector None field を比較する。builtin ref3 writer/reader round-trip と任意の通常 ref2 writer rejection 一件のみで、enclosing/artifact/manifest fixture は加えない。
真正 source 七 variant（original、binder-only rename、proof-local-only rename、Unicode、実 SourceId skip7 と差異 assertion、package、dotted module）、original に代表六 policy/他は default、snapshots777/778 を使う。全 rename が wire を変えるとは仮定しない。反復と source/check/env/policy/先行結果/witness の不変性、旧 metadata/check/selector/status を保ち、facade が触れない独立 oracle local の無意味な clone/assert を省く。
`source_theorem_reflexivity_witness_hashes_bind_all_participants`: facade より前に真正旧 product から厳密 15-key 期待 object と期待 payload hash を独立構築する。全 15 単一参加要素の structural CanonicalJson/hash 文法 mutation で composite hash が変わり、実検査 wire/name byte の変更で payload hash が変わる。同一 handoff の別 context と full schema2 wire を使い、v1 component/canonical binding/imported None で代用しない。第一系列の行列を再利用し、setup 複写・架空 KernelAccepted/Rejected/None/Hit/Complete・偽 complete slice・API へ caller metadata/control を渡すことは避ける。mutation は構造 hash coverage のみを示す。
`source_theorem_reflexivity_witness_preserves_identity_first_errors`: 旧 check/無効 format が異なっても実 identity producer unwrap_err を最初に比較し、identity 成功後は実旧 raw-check unwrap_err と比較する。original の disabled empty/formula-only/不在 id、構築可能な Lemma/open/multi/cited、foreign/augmented/recovered source/env、複合 absent+disabled 順序、入力/先行実結果の不変性で真正 API を実行する。現 profile の真正成功は BuiltinAcceptedSome 又は upstream Err とし、association/false/None guard が到達不能なら control を捏造せず明示する。旧独立 normal Kernel/name/profile/identity/raw metadata/selection/status 行列を保つ。

## Source theorem reflexivity trusted witness metadata
### Source theorem trusted witness metadata API
`source_theorem_reflexivity_trusted_witness_metadata(source: &SurfaceResolvedArena, check: &SourceTheoremCheck<'_>, symbols: &SymbolEnv, snapshot: BuildSnapshotId, vc_id: VcId, policy: &VerifierPolicy) -> Result<crate::witness_store::TrustedKernelWitnessMetadata, String>` は既存 status.rs の compatibility facade であり、この六つの不変入力だけを取る。
### Source theorem trusted witness metadata invariants
同じ六つの不変入力で [同一検査 token/wire producer](#source-theorem-trusted-witness-metadata-with-wire) に一度だけ委譲し、wire だけを捨て token を保持する。元 raw-check 順序、class/error/binder 規則と opaque token 検証はその producer が所有し、再検査や caller metadata を受け入れない。
### Source theorem trusted witness metadata boundaries
既存の所有 opaque token だけを返す。元/composite/current-source identity、完全 wire/context receipt、Draft/stage/path/file/manifest/commit proof、selected witness/discharge と trusted-used-axiom reference/hash、status projection、CompleteSlice/完全 footprint、activation/runtime/service/cache/reuse/publication、広域 Steps6–8 権威は作らない。source/check/snapshot freshness は caller 所有とし、BuiltinWitnessUnsupported、元 Open/IncompleteUncacheable slice 全体と cache miss、acceptance/policy、通常/Builtin Artifact profile を保つ。旧 raw metadata facade は引き続き opaque token のない plain data を返す。
### Source theorem trusted witness metadata test design
既存 term_proof_tests/proof_verification.rs に source_theorem_reflexivity_trusted_witness_metadata_matches_fresh_kernel と source_theorem_reflexivity_trusted_witness_metadata_preserves_upstream_errors だけを追加し、未変更 source_registration_owner_inputs/with_source_theorem_check と旧全 byte を保つ。helper/top-level import/fixture は追加しない。positive call より先に実旧 tuple 全体を得て Accepted/ProofObligation/no taint/DischargedBuiltin/Some を確認し、先行 origin と public real-result factory で期待 KernelPolicyInput/TrustedKernelEvidence を導出する。kernel_acceptance/trusted_kernel_evidence 全体と class/origin/hash/polarity、token 全体の反復一致、渡した source/env/check/policy の不変性を検証する。 [旧 raw metadata 系列の source/snapshot/policy case](#source-theorem-reflexivity-metadata-and-checked-wire) を再利用し、実旧生成物と比較し、hash 不変性の仮定や下位行列の重複を避ける。
negative は最初に実旧 metadata facade unwrap_err を得て、完全に同じ入力の新 error と比較する。disabled empty/formula-only format、不在 VC と複合 absent+disabled 優先順、真正で構築可能な Lemma/open/multiple/cited、foreign/augmented/recovered source/env を扱い、渡した入力/先行真正成功を保つ。現真正経路は BuiltinAcceptedSome または upstream Err のため class/None/binder-mismatch guard は静的確認だけの場合があり、下位 constructor tests を保持する。架空 result/token/空 hash/None/Hit/Complete や caller control で coverage を作らない。

## Source theorem trusted witness metadata with wire
`source_theorem_reflexivity_trusted_witness_metadata_with_wire(source: &SurfaceResolvedArena, check: &SourceTheoremCheck<'_>, symbols: &SymbolEnv, snapshot: BuildSnapshotId, vc_id: VcId, policy: &VerifierPolicy) -> Result<(crate::witness_store::TrustedKernelWitnessMetadata, Vec<u8>), String>` を旧 token 専用 facade の doccomment 全体より前に inline で置く。compatibility facade は一度だけ委譲し、wire だけを捨て、API/token/error 順序と他の旧本体を保持する。
result より前に明示 BuiltinDischarge origin を選び、同じ六不変入力で未変更 [check_source_theorem_reflexivity_metadata](#source-theorem-reflexivity-metadata-and-checked-wire) を最初に一度だけ呼ぶ。String error/result/decision/metadata/wire を保ち、実 DischargedBuiltin と Some metadata を要求し、それ以外は theorem.proof.invalid_source_trusted_witness_metadata とする。実 result/先行 origin から既存 KernelPolicyInput::from_kernel_result を作り、同一実行 metadata を未変更 crate-private TrustedKernelWitnessMetadata::from_kernel_policy_input で結び、error.to_string() と全検証を保つ。この token と同じ実行の検査済み wire 全 byte を返す。再検査、private payload 呼出し、再構築、caller evidence/result/metadata/bytes を使わない。
既存型のみとし、helper/field/adapter/codec/hash/dependency や constructor 可視性を変えない。tuple は元/composite/current-source identity、独立 context/currentness receipt、Draft/stage/path/file/manifest/commit proof、status/selected-witness/discharge/used-axiom projection、完全 dependency/phase footprint、activation/runtime/service/cache/reuse/publication、Steps6–8 完了を作らない。source/check/snapshot freshness は caller 所有。acceptance/policy、BuiltinWitnessUnsupported、元 Open/IncompleteUncacheable と Artifact profile は未変更で、source-projection と generic-staging の hash を区別する。
### Trusted witness wire tests
既存 proof_verification.rs の term_proof_tests の最終 brace より前に source_theorem_reflexivity_trusted_witness_metadata_with_wire_matches_same_check と source_theorem_reflexivity_trusted_witness_metadata_with_wire_preserves_errors だけを挿入する。旧全 byte/import/helper/fixture/test を保持し、source_registration_owner_inputs/with_source_theorem_check と local import のみ使う。[既存 token test design](#source-theorem-trusted-witness-metadata-test-design) と raw owner の七 source variant、二 snapshot、original のみ六 policy/他 default を再利用し、下位完全行列や全 rename による wire 変更の仮定を追加しない。
先行 BuiltinDischarge origin と実 raw metadata Result を最初に取得し、Accepted/ProofObligation/no taint/DischargedBuiltin/Some を確認する。public real-result factory で期待 KernelPolicyInput/TrustedKernelEvidence を導出し、token metadata/evidence 全体と wire 全 byte、通常 v2 parse と metadata evidence version を比較する。旧 token 専用 Result 全体との比較、tuple 反復、実際に渡す source/env/check/policy と先行結果の不変性を確認する。
リンク先の真正 unsupported/foreign/augmented/recovered/disabled/absent と複合優先順 case は、最初に raw metadata unwrap_err を取得し、同じ入力の新 error と compatibility error を比較する。先行真正成功と入力を保つ。class/None/binder fallback guard が到達不能なら静的確認と既存下位 constructor test で扱う。架空 result/token/metadata/wire/Hit/Accepted/Complete や caller control を positive coverage に使わない。

## Source theorem witness file candidate
`source_theorem_reflexivity_witness_file_candidate` は[元ソース取得](#original-source-witness-draft-acquisition)と同じ5つの借用入力から `Result<((ProofStatusProjection, DependencySlice, ProofWitnessDraft), CanonicalJson, ProofWitnessRef), String>` を返す。最初に未変更の取得を一度呼び、エラーと所有済み triple 全体を保持する。呼出側の draft/check/result/token/bytes は受け取らない。kernel 合成は Status が所有し、Witness Store は kernel を呼ばない。
同じ draft の元 id/fingerprint、実 wire family/version/bytes と accepted metadata 全体から、別の[witnessファイル](./witness_store.md#source-theorem-witness-file)を作る。既存 private source_discharge_hex と typed hash encoding を再利用する。新 Artifact domain で全体を除外なしに hash し、実 path、元 identity、metadata、新 hash の明示 reference3/DischargedBuiltin/formula-substitution 候補を未変更 Artifact builtin encoder で検証する。元 triple・file・ref を I/O/stage なしに一括で返す。
旧 draft/stage と raw STRING/composite の hash は不変かつ別である。ref は普通の構造データであり committed receipt/token ではない。元 Open/IncompleteUncacheable、Builtin stage reference=None、publish guard を保ち、currentness・file replay の受理・全 footprint・used-axioms・reuse/publication の達成を与えない。

## Original-source witness draft acquisition
`source_theorem_reflexivity_witness_draft_from_original(source: &SurfaceResolvedArena, symbols: &SymbolEnv, snapshot: &BuildSnapshot, policy: &VerifierPolicy, witness_path: &str)` は既存の所有済み `(ProofStatusProjection, DependencySlice, ProofWitnessDraft)` または String を返す。Proof の既存依存で合成し、Syntax 公開、依存境界の迂回、呼出側の target/check/result/token、新しい表現を導入しない。
最初に Resolver の[元ソース proof 入力生成](../../mizar-resolve/ja/symbols.md#original-source-proof-input-acquisition)、次にその scope で Checker の[実 equality 生成](../../mizar-checker/ja/type_checker.md#original-source-theorem-equality-producer)を呼ぶ。base 呼出し成功後、Reserve binding は既存 `theorems.equality.unsupported_source_types` で skeleton 構築前に拒否し、base の予約変数・直接等式の範囲はこの入力へ引き継がない。下位 environment/occurrence error の元の優先順を保つ。実際の推論結果と TypedAst 搬送は別であり、完全な typed phase の達成にはしない。その搬送、scope、実 label collection/resolution 全体を、変更しない SourceVariableSemanticsChecker::check_theorem_skeletons に None とともに渡す。
その check を既存 lower_source_theorem_skeletons(None) で下げ、snapshot.id と既存 generation/schema `source-theorem-local-v1`/`vc-v1` で実 VC 集合全体を生成し、ちょうど1件を要求する。0件または複数件は既存 `theorem.proof.invalid_source_witness_draft` を返す。フィルタ、最小値選択、架空 id、この witness 入力の profile 拡張を行わない。実際の唯一の VC id と同じ source/check/env/snapshot/policy/path を変更しない[7入力 draft 生成](#source-theorem-witness-draft)へ渡し、I/O なしに triple 全体を返す。この順序で元の String エラーを伝播し、既存 draft の identity/check/policy/path 優先順も保つ。
この witness 入力の元 profile と recovery、型、label、診断、証明・受理境界を保つ。元の Open/IncompleteUncacheable、BuiltinWitnessUnsupported、内部 Builtin stage reference=None と publication guard は不変。snapshot/source 所属、currentness、確定 dependency 認証は呼出側の責任であり、渡した metadata は runtime 認証ではない。full footprint、publication、Hit、CompleteSlice、Steps6–8 の完了にはしない。
### Original-source witness draft tests
既存 `original_source_witness_draft_matches_genuine_pipeline` と `original_source_witness_draft_preserves_errors` は変更しない。native 予約変数等式の統合 test は下位の型検査成功を確認してから、この入力の予約変数拒否を検査する。古い Rust/import/helper/test/fixture の全 byte を保ち、新 helper/type/adapter は作らない。成功入力は実 SnapshotRegistry Disk/OpenBuffer capture、source_unit_from_loaded/Frontend::run_loaded、元の resolver arena/environment を使い、実 snapshot/source 変化と purity/replay を検査する。
新しい成功呼出しの前に、変更しない with_source_theorem_check を独立した既存の実生成 control として使い、実 Core/VC 集合がちょうど1件であることを確認し、その実 id で既存 draft 生成を呼ぶ。返る triple 全体、元の status/conservative slice と capture provenance を比較する。架空の正の VC、Accepted、token、complete slice を渡さず、下位推論や既存 draft hash 行列を複製しない。
負例は構成可能な各段階の実エラーを比較する。元・別 source・拡張 environment と recovery/unresolved（複合時の優先順を含む）、未対応 equality profile、実際に型付けできる異変数 source の既存 seal 拒否、不変の lemma-reference fixture から実生成した2件の VC 全体の拒否、単独 lemma の既存 identity 拒否を扱う。下流拒否の前に必要な実下位成功を確立する。有効な唯一の target で既存 draft の policy 無効/path エラーと優先順を比較する。0 target など構成不能な guard は静的に確認し、到達のために中間構造を捏造しない。

## Source theorem witness draft
`source_theorem_reflexivity_witness_draft(source: &SurfaceResolvedArena, check: &SourceTheoremCheck<'_>, symbols: &SymbolEnv, snapshot: &mizar_session::BuildSnapshot, vc_id: VcId, policy: &VerifierPolicy, witness_path: &str) -> Result<(ProofStatusProjection, mizar_vc::dependency_slice::DependencySlice, crate::witness_store::ProofWitnessDraft), String>` を status.rs の既存 status 射影の doccomment 全体の直前へ inline で追加します。入力はこの七つの不変 operand だけで、既存 API・本体・import・下位 producer は変更しません。
最初に snapshot.id で[元の identity と conservative slice 全体](#source-theorem-original-obligation-identity)を取得します。明示的な BuiltinDischarge origin を決めてから、同じ source/check/env/id/vc/policy で既存の[raw metadata 検査](#source-theorem-reflexivity-metadata-and-checked-wire)を一度だけ呼び、identity、raw check の順に String error をそのまま伝播します。実際の DischargedBuiltin decision と Some metadata を要求し、それ以外は theorem.proof.invalid_source_witness_draft です。呼出側の result・decision・token・bytes は受け取りません。
同じ result/decision/origin/policy を既存 private selector に渡し、既存 single-VC merge と元の identity による project_status、同じ result/origin/metadata による既存 crate-private binder を使います。slice・projection 全体を保持し、既存 typed error は to_string で返します。実際の projected candidate がなければ invalid_source_witness_draft です。再検査・trusted marker 再構築・raw composite identity・重複 class guard・任意 reuse field 設定は追加しません。
既存 ProofWitnessProvenance は[保持済み snapshot・依存参照 digest](../../mizar-session/ja/snapshot.md#captured-metadata-fingerprints)、実際の projected candidate、先に決めた origin、元の projected VC/slice fingerprint、現行 policy fingerprint、同じ検査の checker/evidence schema と accepted-result digest から作ります。producer identity は `mizar-proof/source-theorem-reflexivity-witness-draft/v1` です。projection/provenance 両方の trusted-used-axioms 参照と advisory provenance は未設定のままで、全 used-axiom 記録は別作業です。
既存 ProofWitnessDraft::new に元の projected obligation id/anchor、Interface ArtifactHashRef の family `mizar-proof/source-theorem-original-obligation`・version1.0・元の obligation digest、実際の projection/token、同じ検査の wire 全体を渡します。payload schema family は `mizar-proof/source-theorem-reflexivity-checked-wire`、version は実際の evidence_schema_version、既存 canonical encoder に基づき canonical_bytes_required=true です。witness_path をそのまま既存 validator に渡し、error を伝播します。[Witness Store の hash・検証](./witness_store.md#stable-hashing)が引き続き唯一の所有元で、OBJECT envelope は raw STRING/composite profile と別です。
projection/slice/draft 全体を一括で返し、stage・I/O は行いません。snapshot/source/check の対応と現在性は呼出側が所有し、BuildSnapshot と記録済み依存参照は metadata であって registry/native capture・committed dependency の認証ではありません。元の Open/IncompleteUncacheable、公開 BuiltinWitnessUnsupported、内部 Builtin stage reference=None、publish guard、selected witness/discharge hash と G004 は維持します。公開・Hit・CompleteSlice・全 footprint・runtime/service・Steps6–8 完了は与えません。
### Source theorem witness draft tests
既存 proof_verification.rs の term_proof_tests 最終 brace の直前に source_theorem_reflexivity_witness_draft_matches_captured_inputs と source_theorem_reflexivity_witness_draft_preserves_errors だけを追加し、既存 bytes/helper/import/fixture を維持します。実際の native Disk/OpenBuffer の SnapshotRegistry::load_snapshot、source_unit_from_loaded/Frontend::run_loaded と既存 parser/import provider、実際の resolver arena/shell/signature collection を inline で使い、変更しない with_source_theorem_check を再利用します。新しい helper/type/context wrapper/dependency や架空 snapshot で positive provenance を作りません。
新しい成功呼出の前に、既存 API の実際の元 identity/slice 全体、status projection、trusted token/wire を取得し、既存 constructor で期待 Draft 全体を独立に組み立てます。返却 triple 全体、元の domain/field、実際の accepted metadata/wire/policy/candidate と保持済み capture digest を比較します。native origin/source/snapshot と有効 policy の変種、再実行、実際に受け取った入力の不変性を検証します。捕捉した空参照は incomplete のままで、非空参照を与える場合も明示的に metadata だけです。raw file hash を Build の typed lock/config profile や runtime attestation と同一視しません。
実際の identity error を最優先し、identity 成功後は既存 raw-check error を比較します。absent VC/disabled policy の組合せ、構成可能な non-theorem/open/multiple/cited・foreign/recovered source/env を含みます。不正 path は既存の実際の生成物による Draft constructor の error と比較します。構成不可能な防御的 association/selection guard は静的にレビューし、Accepted/Rejected/None metadata・complete slice・公開 receipt を捏造しません。既存の独立した下位行列と受理方針は保持します。

## Original E2 request-identity association

`check_source_algorithm_e2_result(source, check, symbols, core, snapshot, vc_id)` は `(ProofObligationIdentity, DependencySlice, KernelCheckResult, u16)` を返す。fresh Checker 認証と algorithm 一致確認後、Core formula payloads で supplied Core 全体を replay 認証する。同じ Core 上で元の step5c14-return graph、raw slice 全体、singleton return handoff を生成し、実 v1/name/v2 evidence を既存 private helper 経由で normal Kernel に一度だけ渡し、成功時のみの checker schema を運ぶ。既存 caller は schema のみ捨て、結果と error を保持する。
[元 return identity](#source-algorithm-return-obligation-identity) を再生成し、raw slice 全体の一致、実 Accepted・untainted ProofObligation と schema の存在を要求して一括返却する。owner error はそのまま伝え、局所的拒否は `algorithm.proof.invalid_e2_request`。currentness は caller 所有、raw Open/Deferred/unknown/incomplete/cache miss は維持する。policy consumption、native retention/adoption、五 role の aggregate acceptance は別工程で、symbol・promotion・reuse 権限を与えない。

## Original E2 current-policy consumption

直接 return の E2 は BatSat を使う。新規消費・保持後の再採用とも[solver への信頼の許可](policy.md#candidate-policy-classes)を要求し、許可がなければ要求の認証後に `algorithm.proof.e2_policy_rejected` を返す。

`consume_source_algorithm_e2_result(source, check, symbols, core, snapshot, vc_id, policy)` は変更しない [E2 association](#original-e2-request-identity-association) を最初に一度呼び、error を保持する。BuiltinKernelEvidence の許可と、返された schema と policy checker schema の完全一致を要求し、不一致は `algorithm.proof.e2_policy_rejected`。四値を変更せず現在の PolicyFingerprint を加えて返す。currentness は caller 所有で、raw Open/Deferred/unknown/incomplete/cache miss は維持する。native retention/adoption と aggregate acceptance は別工程で、status・reuse 権限は与えない。

## Native E2 body correctness

`NativeE2BodyCorrectness<'core>::from_source` は [E2 consumption](#original-e2-current-policy-consumption) を最初に一度呼び、元の identity、raw slice 全体、Kernel result、checker schema と正確な snapshot、借用 Core を private に保持し、fingerprint は捨てる。opaque result は変換や getter を公開せず保持する。
保持前に E2 の既存 schema で認証済みの[直接 return graph 全体](../../mizar-vc/ja/generator.md#bounded-direct-return-e1e4-producer-design)と元の RETURN graph を再生成し、選択 VC の完全一致と元の generated-formula prefix を要求する。不一致は `algorithm.proof.invalid_e2_request`、producer error は伝播する。厳密な sole-return profile により、実際に検査した保持 postcondition を不変な本体全体・guard・contract・CFG に結び付ける。E2 の元 RETURN identity と slice 全体、および従来の選択 return 検査・consumption は維持する。
`adopt_original_request` は最初に[元 RETURN identity と slice](#source-algorithm-return-obligation-identity) を再生成し error を伝える。identity・slice 全体・snapshot・Core pointer の不一致は policy 検査前に false。完全一致時は現在の BuiltinKernelEvidence 許可と保持 checker schema の一致を要求し、拒否は `algorithm.proof.e2_policy_rejected`。過去の policy 成功に権限はない。採用は E2 のみ、currentness は caller 所有で raw 状態を維持し、aggregate acceptance・symbols・promotion・status・reuse は別工程とする。

## Bounded aggregate five-role acceptance

この原子的 bool の用途は定義側の R3 eligibility 入力／VC59 最初の producer に限る。R3 全体の準備完了・export・publication は与えず、消費側の境界で捕捉ソース・module/依存・snapshot の currentness を確立する。
`accept_source_algorithm_direct_return(source, check, symbols, core, snapshot, policy) -> Result<bool, String>` は既存の直接 return generator と元の固定 schema、E2 用の独立した元の RETURN graph で要求を認証する。kind ごとに E1 typing・single-valuedness・inhabitation、E4 normal return、E2 body correctness を厳密に一つ選び、欠落・重複を拒否する。同一入力と現在の policy で不変の各 native constructor/adopter を呼び、エラーを伝播して論理積を返す。family 間の identity/schema/slice 比較や holder/receipt の追加はしない。
各 native 経路の元 identity・checker schema・raw slice 全体を保つ。currentness は呼出側が所有し、Open/Deferred/unknown/incomplete/cache miss を保持する。symbol・promotion・premise 公開・generic status・coverage・reuse は別の責務とする。

## Source algorithm return reflexivity

`check_source_algorithm_return_reflexivity(source: &SurfaceResolvedArena, nodes: &TypedArena, symbols: &SymbolEnv, snapshot: BuildSnapshotId, vc_id: VcId, policy: &VerifierPolicy) -> Result<(KernelCheckResult, PolicyDecision), String>` を既存 status.rs の theorem reflexivity の完全な doccomment/function 直前へ一つ追加する。caller Core/check/VC/evidence/target/result/flag は受け取らない。
FIRST は既存 check_source_algorithm_types(source, nodes, symbols)、その fresh check の lower_source_algorithms、既存 generate_source_algorithm_postconditions の順。GenerationSchemaVersion("mizar-vc-generation-step5c14-return-v1") と VcSchemaVersion("mizar-vc-vcset-step5c14-return-v1") を固定し、各上流 String をその順で保持する。
その実 Core、全 raw graph、選択 id、generation schema を既存 [build_source_algorithm_return_kernel_handoff](../../mizar-vc/ja/kernel_evidence_handoff.md#source-algorithm-return-local-handoff) へ渡す。object 引数一つの Return/ensures 代入後 reflexivity、guard、policy、normal manifest/wire、provenance、上流優先 replay は同 owner の責任とし、再実装・拡張しない。
実 handoff を names なしの v1 に encode し、その実 target/profile の FormulaEvidenceParseContext::v1 で parse する。ClauseTautologyPolicy は既存 theorem と同じく実 profile から導き、未対応値は内部 algorithm.proof.invalid_source_evidence。
names は parse 済み v1 に既存 mizar_atp::backend::encode_local_variable_reflexivity_names を適用して得る。同じ handoff をその names で encode し、同じ parse context へ schema2 を許可して正確な bytes を parse する。caller names、供給 axiom formula、架空 SAT clauses、二回目の handoff/check 再構築は禁止。
KernelEvidenceOrigin::BuiltinDischarge を検査前に選ぶ。現 policy clone の既存 ProofPolicyEvaluator.can_schedule_kernel_check(UncheckedBuiltinDischarge { has_stable_kernel_representation: true }) を使用し、不許可なら Kernel 前に内部 algorithm.proof.kernel_policy_rejected。
その同じ handoff/parse 済み v2 と内部 algorithm.proof.invalid_source_evidence で既存 private check_source_kernel_handoff を一回呼ぶ。同 helper だけが元 context と normal ProofObligation Kernel を構成する。実 result と先に選んだ origin の KernelPolicyInput::from_kernel_result を同 evaluator へ渡し、実 result/decision 全体を返す。
handoff、ATP-name、private helper の String は直接保持し、両 parser error は内部 algorithm.proof.parse:{error:?} とする。public diagnostic ではない。policy/Kernel/ATP/checker/lowerer/generator/handoff/helper 本体、alias/type/field/adapter/dependency/export/並行表現を変更せず、既存段階を inline で呼ぶだけとする。
実 accepted・untainted ProofObligation のみ既存 DischargedBuiltin 分類を得る。raw Open graph、不完全 anchor、Deferred termination accounting、既存 acceptance/cache 挙動を保持し、return reflexivity や terminating 宣言を E4・algorithm 全体の受理へ昇格しない。
source/snapshot/filesystem currentness は caller 所有。元 obligation identity、完全 context/dependency/footprint、選択 witness/status metadata、trusted witness/token、Artifact/staging/publication、cache/reuse/Hit、広い algorithm/service/LSP/Steps6–8 完了を与えない。新規 file I/O、backend execution、直接 SAT、架空 producer/Core/check/VC/receipt/Accepted を禁止する。

### Source algorithm return reflexivity tests

既存 runner/proof_verification.rs の最終 term_proof_tests brace 前へ source_algorithm_return_reflexivity_checks_genuine_targets と source_algorithm_return_reflexivity_preserves_upstream_and_policy_errors のみ追加する。旧 test/helper/import/fixture/MIZ/expectation 全 byte を保護し、既存 source_registration_inputs/step5c8_test_frontend と [return fixture](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz) を再利用する。旧 harness route は vc_generation のまま。
API より前に実 check/Core/raw graph/VC74 handoff、v1 parse、実 name encoder、v2 wire/parse を独立構成し、doc 外で Rust 前に固定した literal normal grammar vector と name を比較する。実 handoff から元 Kernel context を直接 inline 構成し、実 normal Kernel と明示 Builtin origin の既存 evaluator を実行する。result/decision 全体、target/accepted hash/polarity/ProofObligation/no-taint/実 used_axioms、反復性・純粋性を比較し、構築 Accepted control/helper wrapper を使わない。
原文、parameter rename、Unicode trivia、algorithm owner rename を baseline で扱う。別 snapshot と default/development/interactive policy の変更は原文のみに独立の case とし、直積にしない。実 raw Open/Deferred/不完全 anchor/accounting と source/nodes/symbols/policy/先行実 result を保持し、編集間 hash 不変は仮定しない。
absent id、実 zero-VC と広い profile 一つは既存 handoff error、no-ensures 二 return Core は既存 generator String、object result の bare-return 実 source は既存 checker String を absent-id/disabled-policy より先に返す。valid source/handoff 後の empty・formula-only format は scheduling error、absent target は disabled policy より先。既存 lower profile/normal grammar/name/context/policy の拒否 matrix を再利用し、架空 producer や checker test の重複は禁止。

## Original E1 typing request-identity association

`check_source_algorithm_e1_typing_with_schema(source, check, symbols, core, snapshot, vc_id)` は固定 direct-return schemas で真正な [VC typing schema checker](../../mizar-vc/ja/generator.md#元の-e1-typing-descriptor) を先に呼び、producer エラーを保持する。同一入力から既存の元 identity を再生成し、descriptor.5/raw slice 全体の一致を要求する。不一致は `algorithm.proof.invalid_direct_return_request`。Kernel 所有の schema をそのまま渡し、既存 `(ProofObligationIdentity, DependencySlice, u16)` 値を atomic に返す。`check_source_algorithm_e1_typing` は委譲して schema だけを捨て、既存の pair API を保持する。
検査済みの元 typing 要求だけを関連付ける。native result 前提、新 type、detached input、policy/adoption、generic evidence 変換はない。currentness は呼出側責務。Open4/Deferred、raw unknown/incomplete/cache miss を保持する。single-valuedness、意味的 environment 解釈、opaque type、E4 converse、広い credit は対象外で、登録済み質問は延期する。

## Original E1 typing current-policy consumption

`consume_source_algorithm_e1_typing(source, check, symbols, core, snapshot, vc_id, policy)` は変更しない [typing schema association](#original-e1-typing-request-identity-association) を最初に呼び、エラーを保持する。`BuiltinKernelEvidence` の許可と、`policy.checker_schema_version()` と返された Kernel schema の完全一致を要求し、拒否は `algorithm.proof.e1_typing_policy_rejected`。
元 identity、raw slice 全体、実 schema、`policy.policy_fingerprint()` を atomic に返す。currentness は呼出側責務で、Open4/Deferred と raw unknown/incomplete/cache miss を保持する。retention/adoption、single-valuedness 消費、generic evidence/status、aggregate acceptance、symbol、reuse authority は付与しない。

## Native original-E1 typing adoption

`NativeE1Typing::from_source` は変更しない [typing consumer](#original-e1-typing-current-policy-consumption) を一度呼び、元 identity・raw slice 全体・正確な snapshot・成功時の実際の checker schema・借用 Core を非公開に保持する。切り離した constructor や generic evidence への変換はない。
`adopt_original_request` は最初に identity/slice を再生成し、エラーを保持する。完全一致・正確な snapshot・同一 Core arena が成立しなければ false。続いて保持した schema に対して現在の Builtin 許可/schema 一致を再評価し、consumer と同じ policy 拒否を使う。以前の fingerprint は権限を与えない。
true が採用するのはその元 typing obligation のみ。currentness は呼出側が担い、Open4/Deferred・raw unknown/incomplete/cache miss は保つ。single-valuedness adoption・E2/aggregate acceptance・symbols・promotion・status・reuse は対象外。

## Original E1 single-valuedness request-identity association

`check_source_algorithm_e1_single_valuedness_with_schema(source, check, symbols, core, snapshot, vc_id)` は固定 direct-return schemas で真正な [VC single-valuedness schema checker](../../mizar-vc/ja/generator.md#元の-e1-single-valuedness-descriptor) を先に呼び、producer エラーを保持する。同一入力から既存の元 identity を再生成し、descriptor.5/raw slice 全体の一致を要求する。不一致は `algorithm.proof.invalid_direct_return_request`。Kernel 所有の schema をそのまま渡し、既存 `(ProofObligationIdentity, DependencySlice, u16)` 値を atomic に返す。`check_source_algorithm_e1_single_valuedness` は委譲して schema だけを捨て、既存の pair API を保持する。
検査済みの元 single-valuedness 要求だけを関連付ける。native typing 前提、新 type、detached input、policy/adoption、generic evidence 変換はない。currentness は呼出側責務。Open4/Deferred、raw unknown/incomplete/cache miss を保持し、environment 解釈、opaque types、E4 converse、symbol、広い credit は除外する。登録済み質問は保留する。

## Original E1 single-valuedness current-policy consumption

`consume_source_algorithm_e1_single_valuedness(source, check, symbols, core, snapshot, vc_id, policy)` は変更しない [single-valuedness schema association](#original-e1-single-valuedness-request-identity-association) を最初に呼び、エラーを保持する。`BuiltinKernelEvidence` の許可と、`policy.checker_schema_version()` と返された Kernel schema の完全一致を要求し、拒否は `algorithm.proof.e1_single_valuedness_policy_rejected`。
元 identity・raw slice 全体・実際の schema・`policy.policy_fingerprint()` を atomic に返す。currentness は呼出側が所有し、Open4/Deferred と raw unknown/incomplete/cache-miss 状態を保持する。保持/adoption、generic evidence/status、aggregate acceptance、symbols、reuse 権限は与えない。

## Native original-E1 single-valuedness adoption

`NativeE1SingleValuedness::from_source` は変更しない [single-valuedness consumer](#original-e1-single-valuedness-current-policy-consumption) を一度呼び、元 identity・raw slice 全体・正確な snapshot・成功時の実際の checker schema・借用 Core を非公開に保持する。切り離した constructor や generic evidence への変換はない。
`adopt_original_request` は最初に identity/slice を再生成し、エラーを保持する。完全一致・正確な snapshot・同一 Core arena が成立しなければ false。続いて保持した schema に対して現在の Builtin 許可/schema 一致を再評価し、consumer と同じ policy 拒否を使う。以前の fingerprint は権限を与えない。
true が採用するのはその元 single-valuedness obligation のみ。currentness は呼出側が担い、Open4/Deferred・raw unknown/incomplete/cache miss は保つ。E2/aggregate acceptance・symbols・promotion・status・reuse は対象外。

## Arena-local unary child-request association

`SourceUnaryChildCallAssociation::from_source(source, typed, symbols, core, request)` は、認証済み VC child existential result producer を一度だけ呼び、下位エラーを保持する。private fields は既存 request 全体、existential descriptor 全体、同一呼出しで検査した Core を借用する Kernel result を保持する。変更不可の `request`、`descriptor`、`result` getter は元の値を返す。request は result 単独に含まれない caller/Apply/Return/formal/actual/両 result-slot の対応を保持する。
`matches_source` は最初に全五入力から認証済み descriptor を再生成する。下位エラーを保持し、request と descriptor の全体一致、および保持した result の Core とポインタ一致する場合だけ true を返す。同内容の別 arena は false。private construction と不変データにより、切り離した result の constructor や Kernel 再検査なしで同一呼出しの対応を保持する。source/environment/filesystem currentness は呼出し側の責任。
canonical identity/reuse、current-policy consumption、native adoption、caller E4 acceptance、evidence/status、promotion、publication、coverage credit は与えない。既存 unary object profile と下位 refusal は変更しない。

## Arena-local caller E1 single-valuedness association

`SourceUnaryCallerE1SingleValuednessAssociation::from_source_with_schema(source, typed, symbols, core, request)` は変更しない [fresh VC uniqueness schema checker](../../mizar-vc/ja/generator.md#bounded-unary-caller-e1-single-valuedness-request) を一度呼び、エラーを保持し、実際の同一呼出しの Kernel schema と `(Self, u16)` を返す。`from_source` は委譲して scalar のみ捨てる。private fields は request 全体、六行の context/formula tuple 全体、同一呼出しの借用 Core を保持し、不変の `request` と `descriptor` getter で既存値を返す。
`matches_source` は最初に認証済み uniqueness request を再生成し、request/tuple 全体の一致と Core のポインタ一致より先にエラーを保持する。同内容の別 arena は false、新規構築は成功する。切り離した constructor、Kernel 再検査、schema の保持、opaque Kernel result は追加しない。currentness は呼出側の責任。
`obligation_identity` は同じ五入力で最初に `matches_source` を呼び、認証エラーを保持し、不一致なら None を返す。一致時のみ同じ入力から [uniqueness canonical inputs](../../mizar-vc/ja/dependency_slice.md#source-unary-caller-e1-single-valuedness-canonical-inputs) を取得する。`source-unary-caller-e1-single-valuedness-candidate-anchor-v1:` に完全な小文字 VC hash を続け、既存五文字列 obligation object で anchor・VC・goal・context・slice 全体の fingerprint を Interface `mizar-proof/source-unary-caller-e1-single-valuedness/obligation` v1.0 に結ぶ。既存 ProofObligationIdentity と raw slice 全体を Some で返し、field・policy 入力・Kernel 再検査は追加しない。
arena 間の canonical 一致は association を認可しない。この passive identity は policy/native authority、E2、whole acceptance/status、complete footprints/cache、promotion/publication を与えない。既存 unary profile、child/E4/inhabitation/typing/direct-return と raw unknown/incomplete/cache-miss 境界を保ち、imported VC59 は対象外のままとする。

`from_source_with_ensures_and_schema` は同じ五入力で変更しない [clause-bearing uniqueness schema checker](../../mizar-vc/ja/generator.md#clause-bearing-unary-caller-e1-single-valuedness-request) を一度呼び、実際の同一呼出し schema とともに `(Self, u16)` を返し、request 全体の clone、正確な六行 tuple、同一呼出しの借用 Core を既存 field に保持する。`from_source_with_ensures` は委譲し scalar のみを破棄する。`matches_source_with_ensures` は最初に変更しない clause-bearing request producer を呼び、エラーを request/tuple 全体の一致と Core ポインタ一致より先に保持する。同内容の別 arena は既存 association で拒否し、新規構築は成功する。Kernel 再検査や schema の保持は追加しない。既存 constructor/recheck/identity、従来の policy consumption、従来の native adoption は変更せず、この association の identity を含め caller ensures を拒否する。後続権限は与えない。

`obligation_identity_with_ensures` は同じ五入力で最初に未変更の `matches_source_with_ensures` を呼び、エラーを伝播し、不一致なら None を返す。一致時は同一引数で [ensures uniqueness canonical inputs](../../mizar-vc/ja/dependency_slice.md#source-unary-caller-e1-single-valuedness-canonical-inputs) を取得する。完全な小文字 VC hash を `source-unary-caller-ensures-e1-single-valuedness-candidate-anchor-v1:` に続け、通常の五文字列 obligation object を Interface `mizar-proof/source-unary-caller-ensures-e1-single-valuedness/obligation` v1.0 で hash する。field・policy 入力・Kernel 再検査なしに Some(既存 ProofObligationIdentity, raw slice 全体) を返す。canonical equality は arena 間 association や後段権限を与えず、従来の identity は引き続き ensures を拒否する。

## Caller E1 single-valuedness current-policy consumption

`consume_source_unary_caller_e1_single_valuedness(source, typed, symbols, core, request, policy)` は最初に変更しない [single-valuedness schema association](#arena-local-caller-e1-single-valuedness-association) constructor を一度だけ呼び、policy 検査より先に上流エラーを保持する。`BuiltinKernelEvidence` の有効化と実際の同一呼出しの schema と policy の checker-schema の完全一致を要求し、拒否は `algorithm.proof.unary_caller_e1_single_valuedness_policy_rejected`。association 全体と現在の `policy.policy_fingerprint()` を atomic に返す。各呼出しは渡された policy を検査し、以前の生成物は権限を与えない。受動的 identity は policy に依存せず、currentness は呼出側が担う。native adoption、E2、whole acceptance/status、complete footprints/cache、promotion/publication は対象外。

`consume_source_unary_caller_ensures_e1_single_valuedness` は同じ六入力で最初に `SourceUnaryCallerE1SingleValuednessAssociation::from_source_with_ensures_and_schema` を一度呼び、上流エラーを保持する。同じ Builtin／実際の checker-schema 完全一致規則と上記拒否を適用し、identity を前提とせず clause-bearing association 全体と現在の fingerprint を返す。従来の consumer、identity、従来の native adoption は引き続き caller ensures を拒否し、schema storage や後段の権限は与えない。

## Checked caller ensures E1 single-valuedness evidence

`check_source_unary_caller_ensures_e1_single_valuedness(source, typed, symbols, core, request, policy)` は現行 policy 下で認証済み ensures uniqueness association を消費し、元の identity と raw slice 全体を取得する。既存 Kernel caller postcondition check が、正確な本体・flow・slot と元の入力 guard に対して二つの `returns(a,r_i) => r_i=a` を個別に検査する。一つの非公開 processed VC が元の context と別個の result binder を保持し、goal は `(r1=a and r2=a) => r1=r2`。元の identity と slice fingerprint を canonical target と provenance に束縛する。

汎用 evidence handoff と通常の Kernel `ProofObligation` check が既定 limit で対称律・推移律を検査する。拒否を含む実際の check と、`BuiltinDischarge` origin に対する未変更の policy decision を返す。processed implication は元の量化された returns 命題・raw state・legacy 境界を保持し、他 role、selection/status、receipt/currentness、cache、promotion、publication の権限を与えない。

`produce_source_unary_caller_ensures_e1_single_valuedness_checked_wire` は同じ六入力を取り、同一呼出しで parse・Kernel 検査した bytes 全体、実際の result と変更しない decision を返す。従来の checker は一度だけ委譲し bytes だけを破棄し、エラー順序と policy 動作を保持する。aggregate authority、後段の権限は与えない。

## Native caller E1 single-valuedness adoption

`from_source_with_ensures` は同じ六入力で変更しない [ensures single-valuedness consumer](#caller-e1-single-valuedness-current-policy-consumption) を一度呼び、fingerprint だけを破棄して association 全体を既存 field に保持する。`adopt_original_request_with_ensures` は最初に変更しない `matches_source_with_ensures` を呼び、認証エラーを保持し、whole request/tuple/Core ポインタ不一致なら拒否 policy でも false を返す。一致時は渡された現行 policy で同じ ensures consumer を新たに一度呼び、エラーを保持して元の single-valuedness sub-obligation だけを採用する。schema storage や identity 前提は追加せず、currentness は呼出側が担う。従来の構築・adoption・identity はこの holder の identity を含め caller ensures を拒否し、後段の権限は与えない。

`obligation_identity_with_ensures` は採用と同じ六入力で最初に変更しない `adopt_original_request_with_ensures` を一度呼び、エラーを伝播し、false なら None を返す。true の場合、同じ五つの source 入力で保持した association の変更しない [ensures single-valuedness identity](#arena-local-caller-e1-single-valuedness-association) と raw slice 全体を返す。一致する呼出しは毎回現行 policy を検査する。arena 間の canonical 一致は association・採用・reuse の権限を与えず、raw Open/unknown/IncompleteUncacheable/cache-miss と後続権限の境界を保つ。

`NativeUnaryCallerE1SingleValuedness::from_source(source, typed, symbols, core, request, policy)` は既存の [single-valuedness consumer](#caller-e1-single-valuedness-current-policy-consumption) を一度呼び、fingerprint を破棄して association 全体のみを private field に保持する。`adopt_original_request` は最初に既存の `matches_source` を呼び、認証エラーを保持する。request/tuple 全体または Core の同一性が不一致なら policy 検査前に false を返す。一致時だけ渡された現行 policy で同じ consumer を新たに呼び、エラーを保持し、元の caller uniqueness sub-obligation のみを true で採用する。追加の Kernel 検査により schema の保持を避け、currentness は呼出側が担う。
`obligation_identity` は同じ六入力で最初に変更しない `adopt_original_request` を一度呼び、エラーを伝播し、false は None とする。true では同じ source 入力で保持した association の変更しない passive identity と whole raw slice を返す。毎回、渡された現行 policy を検査し、single-valuedness の domain/hash と caller 所有の currentness を保持する。typing/inhabitation、E2、whole acceptance/status、complete footprints/cache、promotion/publication は与えず、raw Open/unknown/IncompleteUncacheable/cache-miss 境界を保つ。

## Arena-local caller E2 association

`SourceUnaryCallerE2Association::from_source_with_schema(source, typed, symbols, core, request)` は変更しない [fresh VC E2 schema checker](../../mizar-vc/ja/generator.md#bounded-unary-caller-e2-request) を一度呼び、上流とローカルのエラーを保持し、同一呼出しの実際の Kernel schema を含む `(Self, u16)` を返す。`from_source` は委譲して scalar のみを破棄する。private fields は clone した request 全体、検査済み四行の context/formula tuple 全体、同一呼出しの借用 Core を保持し、不変の `request` と `descriptor` getter で既存値を返す。
`matches_source` は最初に認証付き E2 request を再生成し、request/tuple 全体の等値と Core pointer identity の比較より先にエラーを保持する。等値の cloned arena は拒否し、その clone 上の新しい association は成功する。Kernel の再検査や detached construction は加えない。currentness は caller 所有のまま。
元の guard、fresh binder、順序付き definition-free equality は bounded E2 proposition を保つ。schema storage、policy/native authority、whole acceptance/status、complete footprints/cache、promotion/publication は与えない。既存 child/E4/E1/direct-return と raw unknown/incomplete/cache-miss 境界を保つ。

`obligation_identity` は同じ五つの source 入力で最初に変更しない `matches_source` を呼び、エラーを保持し、不一致なら None を返す。一致時だけ [E2 canonical inputs](../../mizar-vc/ja/dependency_slice.md#source-unary-caller-e2-canonical-inputs) を取得し、既存 ProofObligationIdentity と raw slice 全体を返す。anchor は `source-unary-caller-e2-candidate-anchor-v1:` と VC hash 全体の小文字 hex、通常の五文字列 obligation object は Interface `mizar-proof/source-unary-caller-e2/obligation` v1.0 を使う。field・policy 入力・Kernel 再検査を追加せず、currentness は呼出側が担う。arena 間 canonical 一致は association・native identity・reuse の権限を与えない。

## Caller E2 current-policy consumption

`consume_source_unary_caller_e2(source, typed, symbols, core, request, policy)` は最初に変更しない [E2 schema association](#arena-local-caller-e2-association) constructor を一度だけ呼び、policy 検査より先に上流エラーを保持する。`BuiltinKernelEvidence` の有効化と実際の同一呼出しの schema と policy の checker-schema の完全一致を要求し、拒否は `algorithm.proof.unary_caller_e2_policy_rejected`。association 全体と現在の `policy.policy_fingerprint()` を atomic に返す。各呼出しは渡された policy を検査し、以前の生成物は権限を与えない。identity の前提条件や schema storage は加えない。currentness は呼出側が担い、native adoption、whole caller acceptance/status、complete footprints/cache、promotion/publication は対象外。

## Native caller E2 adoption

`NativeUnaryCallerE2::from_source(source, typed, symbols, core, request, policy)` は変更しない [E2 consumer](#caller-e2-current-policy-consumption) を一度呼び、fingerprint を破棄して association 全体のみを private field に保持する。`adopt_original_request` は最初に変更しない `matches_source` を呼び、認証エラーを保持する。request/tuple 全体または Core の同一性が不一致なら policy 検査前に false を返す。一致時だけ渡された現行 policy で同じ consumer を新たに呼び、エラーを保持し、元の caller E2 postcondition sub-obligation のみを true で採用する。追加の Kernel 検査により schema の保持を避け、currentness は呼出側が担う。whole caller acceptance/status、complete footprints/cache、promotion/publication の権限は与えない。
`obligation_identity` は最初に同じ6入力で変更しない `adopt_original_request` を一度呼び、エラーを伝播し、false なら None を返す。true の場合、同じ5つの source 入力で保持した association の変更しない passive E2 identity と conservative slice 全体を返す。各呼出しは渡された現行 policy を新たに検査し、identity は追加の権限を与えない。

## Checked caller ensures E2 evidence

`check_source_unary_caller_ensures_e2(source, typed, symbols, core, request, policy)` は最初に未変更の `NativeUnaryCallerE2` を構築し、同一入力と現行 policy で native `obligation_identity` から元の identity と raw slice 全体を取得する。上流の認証エラーは policy 拒否に先行する。既存 Kernel caller postcondition schema checker が正確な本体・flow・slot・result binder・順序付き equality・元の入力 guard に対して `returns(a,r) => r=a` を独立に検査し、実際の schema と現行 policy の一致を要求する。

一つの非公開 processed VC は元の context と別個の result/input 変数を保持する。非公開の returns premise のみを認証済み equality に置換して `(r=a) => (r=a)` とし、元の量化された relation は変更しない。元の identity と slice 全体の fingerprint を canonical target と provenance に束縛する。generic evidence handoff と通常の Kernel `ProofObligation` check は default limits を使い、拒否を含め実際の check と `BuiltinDischarge` origin による未変更の policy decision を返す。入力・以前の生成物・従来の拒否・raw Open/unknown/incomplete/cache-miss 状態は不変。selection、whole-caller/status、receipt/currentness、complete footprint/cache、promotion、publication の権限は与えない。

`produce_source_unary_caller_ensures_e2_checked_wire` は同じ六入力を取り、同一呼出しで parse・Kernel 検査した bytes 全体、実際の result と変更しない decision を返す。従来の checker は一度だけ委譲し bytes だけを破棄し、エラー順序と policy 動作を保持する。aggregate authority、後段の権限は与えない。

## Arena-local caller E1 typing association

`SourceUnaryCallerE1TypingAssociation::from_source_with_schema(source, typed, symbols, core, request)` は変更しない [fresh VC typing schema checker](../../mizar-vc/ja/generator.md#bounded-unary-caller-e1-typing-request) を一度呼び、エラーを保持し、実際の同一呼出しの Kernel schema と `(Self, u16)` を返す。`from_source` は委譲して scalar のみ捨てる。private fields は request 全体、四行の context/formula tuple 全体、同一呼出しの借用 Core を保持し、不変の `request` と `descriptor` getter で既存値を返す。
`matches_source` は最初に認証済み typing request を再生成し、request/tuple 全体の一致と Core のポインタ一致より先にエラーを保持する。同内容の別 arena は false、新規構築は成功する。切り離した constructor、Kernel 再検査、opaque Kernel result は追加しない。currentness は呼出側の責任。
`obligation_identity` は同じ五入力で最初に `matches_source` を呼び、認証エラーを保持し、不一致なら None を返す。一致時は同一引数で [typing canonical inputs](../../mizar-vc/ja/dependency_slice.md#source-unary-caller-e1-typing-canonical-inputs) を取得する。`source-unary-caller-e1-typing-candidate-anchor-v1:` に完全な小文字 VC hash を続け、通常の五文字列 obligation object が anchor・VC・goal・context・slice 全体の fingerprint を Interface `mizar-proof/source-unary-caller-e1-typing/obligation` v1.0 で結ぶ。field・policy 入力・Kernel 再検査を追加せず Some(既存 ProofObligationIdentity, raw slice 全体) を返す。
arena 間の canonical equality は association を認可しない。この passive identity は policy/native adoption、single-valuedness、E2、whole acceptance、status、complete footprints/cache、promotion/publication を与えない。既存 unary profile、child/E4/inhabitation/direct-return と raw unknown/incomplete/cache-miss 境界を保つ。

`from_source_with_ensures_and_schema` は同じ五入力で変更しない [clause-bearing typing schema checker](../../mizar-vc/ja/generator.md#clause-bearing-unary-caller-e1-typing-request) を一度呼び、実際の同一呼出しの schema と `(Self, u16)` を返し、request 全体の複製、正確な tuple、同一呼出しの借用 Core を既存 field に保持する。`from_source_with_ensures` は委譲して scalar のみ捨てる。`matches_source_with_ensures` は最初に変更しない clause-bearing producer を呼び、request/tuple 全体と Core ポインタの一致より先にエラーを保持する。同内容の別 arena は古い association に一致せず、新規構築は成功する。Kernel 再検査や schema storage は追加しない。従来の constructor/recheck、identity、従来の policy consumption、native adoption は変更せず、この association の identity を含め caller ensures を拒否する。後段の権限は与えない。

`obligation_identity_with_ensures` は同じ五入力で最初に未変更の `matches_source_with_ensures` を呼び、エラーを伝播し、不一致なら None を返す。一致時は同一引数で [ensures typing canonical inputs](../../mizar-vc/ja/dependency_slice.md#source-unary-caller-e1-typing-canonical-inputs) を取得する。完全な小文字 VC hash を `source-unary-caller-ensures-e1-typing-candidate-anchor-v1:` に続け、通常の五文字列 obligation object を Interface `mizar-proof/source-unary-caller-ensures-e1-typing/obligation` v1.0 で hash する。field・policy 入力・Kernel 再検査なしに Some(既存 ProofObligationIdentity, raw slice 全体) を返す。canonical equality は arena 間 association や後段権限を与えず、従来の identity は引き続き ensures を拒否する。

## Caller E1 typing current-policy consumption

`consume_source_unary_caller_e1_typing(source, typed, symbols, core, request, policy)` は最初に変更しない [typing schema association](#arena-local-caller-e1-typing-association) constructor を一度だけ呼び、policy 検査より先に上流エラーを保持する。`BuiltinKernelEvidence` の有効化と実際の同一呼出しの schema と policy の checker-schema の完全一致を要求し、拒否は `algorithm.proof.unary_caller_e1_typing_policy_rejected`。association 全体と現在の `policy.policy_fingerprint()` を atomic に返す。各呼出しは渡された policy を検査し、以前の生成物は権限を与えない。受動的 identity は policy に依存せず、currentness は呼出側が担う。native adoption、single-valuedness、E2、whole acceptance/status、complete footprints/cache、promotion/publication は対象外。

`consume_source_unary_caller_ensures_e1_typing` は同じ六入力で最初に `SourceUnaryCallerE1TypingAssociation::from_source_with_ensures_and_schema` を一度呼び、上流エラーを保持する。上記と同じ Builtin/実際の checker-schema 完全一致規則と拒否を適用し、identity を前提とせず clause-bearing association 全体と現行 fingerprint を返す。従来の consumer、identity、native adoption は引き続き caller ensures を拒否し、schema storage や後段の権限は与えない。

## Checked caller ensures E1 typing evidence

`check_source_unary_caller_ensures_e1_typing(source, typed, symbols, core, request, policy)` は現行 policy 下で未変更の認証済み ensures typing association を消費し、元の identity と raw slice 全体を取得する。既存 Kernel caller postcondition check が、正確な本体・flow・slot と元の `object(a)` guard から `returns(a,r) => r=a` を独立に検査する。一つの非公開 processed VC がその context と別個の result binder を保持し、goal は `r=a => object(r)`。元の identity と slice fingerprint を canonical target と provenance に束縛する。

汎用 evidence handoff と通常の Kernel `ProofObligation` check が、既定 limit で equality/predicate congruence を検査する。拒否を含む実際の check と、`BuiltinDischarge` origin に対する未変更の policy decision を返す。processed implication は元の全称量化された returns 命題を置換しない。入力・raw Open/unknown/incomplete/cache-miss 生成物・legacy refusal を保持し、selection、whole-E1/status、receipt/currentness、complete footprint/cache、promotion/publication の権限を与えない。

`produce_source_unary_caller_ensures_e1_typing_checked_wire` は同じ六入力を取り、同一呼出しで parse・Kernel 検査した bytes 全体、実際の result と変更しない decision を返す。従来の checker は一度だけ委譲し bytes だけを破棄し、エラー順序と policy 動作を保持する。aggregate authority、後段の権限は与えない。

## Native caller E1 typing adoption

`obligation_identity_with_ensures` は adoption と同じ六入力で最初に変更しない `adopt_original_request_with_ensures` を一度呼び、エラーを伝播し、false は None とする。true なら同じ五つの source 入力で保持した association の変更しない [ensures typing identity](#arena-local-caller-e1-typing-association) と whole raw slice を返す。一致する呼出しでは毎回現行 policy を検査し、arena 間 canonical 一致は adoption や再利用の権限を与えない。raw Open/unknown/IncompleteUncacheable/cache-miss と後段の権限境界を保持する。

`from_source_with_ensures` は同じ六入力で変更しない [ensures typing consumer](#caller-e1-typing-current-policy-consumption) を一度呼び、fingerprint だけを破棄して association 全体を既存 field に保持する。`adopt_original_request_with_ensures` は最初に変更しない `matches_source_with_ensures` を呼び、認証エラーを保持し、whole request/tuple/Core ポインタ不一致なら拒否 policy でも false を返す。一致時は渡された現行 policy で同じ ensures consumer を新たに一度呼び、エラーを保持して元の typing sub-obligation だけを採用する。schema storage や identity 前提は追加せず、currentness は呼出側が担う。従来の構築・adoption・identity はこの holder の identity を含め caller ensures を拒否し、後段の権限は与えない。

`NativeUnaryCallerE1Typing::from_source(source, typed, symbols, core, request, policy)` は変更しない [typing consumer](#caller-e1-typing-current-policy-consumption) を一度呼び、fingerprint を破棄して whole association だけを非公開で保持する。`adopt_original_request` は最初に変更しない `matches_source` を呼び、認証エラーを保持し、whole request/tuple/Core の不一致では policy 検査前に false を返す。一致時は現在の policy で同じ consumer を新たに呼び、拒否を保持し、元の typing sub-obligation だけについて true を返す。追加の Kernel 検査により schema の保持や stamping を避け、currentness は caller 所有のままとする。
`obligation_identity` は同じ六入力で最初に変更しない `adopt_original_request` を一度呼び、エラーを伝播し、不一致は None とする。一致時は同じ source 入力で保持した association の変更しない passive identity と whole raw slice を返す。毎回、渡された現在の policy を新たに検査し、typing の domain/hash と caller 所有の currentness を保持する。single-valuedness、E2、whole acceptance/status、complete footprints/cache、promotion/publication は与えず、raw unknown/incomplete/cache-miss 境界を保持する。

## Arena-local caller E1 inhabitation association

`SourceUnaryCallerE1InhabitationAssociation::from_source(source, typed, symbols, core, request)` は変更しない VC caller object-inhabitation checker を一度呼び、エラーを保持する。private fields は request 全体、context/formula/witness tuple 全体、同一呼出しの借用 `ObjectInhabitationCheck` を保持し、不変の `request`、`descriptor`、`result` getter で返す。
`matches_source` は最初に認証済み caller E1 inhabitation request を再生成し、request/tuple 全体の一致と Core のポインタ一致より先にエラーを保持する。同内容の別 arena は false、新規構築は成功する。切り離した構築や Kernel 再検査はない。currentness は呼出側の責任。
`obligation_identity` は同じ五入力で最初に `matches_source` を呼び、認証エラーを伝播し、不一致なら None を返す。一致時は同一引数から [E1 canonical inputs](../../mizar-vc/ja/dependency_slice.md#source-unary-caller-e1-inhabitation-canonical-inputs) を得る。全小文字 VC hash に `source-unary-caller-e1-inhabitation-candidate-anchor-v1:` を前置し、通常の五文字列 obligation object が anchor・VC・goal・context・slice 全体の fingerprint を Interface `mizar-proof/source-unary-caller-e1-inhabitation/obligation` v1.0 で結ぶ。Some(既存 ProofObligationIdentity, 保守的 slice 全体) を返し、field・policy 入力・Kernel 再検査は追加しない。
arena 間 canonical 一致は association を認可しない。typing/single-valuedness checking、E2、whole acceptance、status、complete footprints/cache、promotion/publication は与えない。既存 unary profile と child/E4/direct-return/raw unknown/incomplete/cache-miss 境界を保つ。

`from_source_with_ensures` は同じ五入力で変更しない [clause-bearing E1 checker](../../mizar-vc/ja/generator.md#clause-bearing-unary-caller-e1-inhabitation-request) を一度呼び、request 全体の clone、正確な tuple、同一呼出しの result を既存 field に保持する。`matches_source_with_ensures` は変更しない clause-bearing request producer を先に呼び、エラーを保持してから request/tuple 全体の等価性と Core ポインタ同一性を比較する。同内容の別 arena は旧 association と一致せず、新規構築は成功する。既存 getter が生成物を返し、Kernel 再検査や schema 保存は追加しない。旧 recheck/identity、policy consumption、native adoption は変更せず、この association の identity を含め caller ensures を拒否する。後続権限は付与しない。

`obligation_identity_with_ensures` は同じ五入力で最初に未変更の `matches_source_with_ensures` を呼び、認証エラーを伝播し、不一致は None とする。一致時は同じ引数で [ensures inhabitation canonical inputs](../../mizar-vc/ja/dependency_slice.md#source-unary-caller-e1-inhabitation-canonical-inputs) を得る。完全な小文字 VC hash を `source-unary-caller-ensures-e1-inhabitation-candidate-anchor-v1:` に続け、通常の五文字列 obligation object に Interface `mizar-proof/source-unary-caller-ensures-e1-inhabitation/obligation` v1.0 を使う。Some(既存 ProofObligationIdentity, whole raw slice) を返し、field・policy 入力・追加 Kernel check はない。

## Checked caller ensures E1 inhabitation evidence

`check_source_unary_caller_ensures_e1_inhabitation(source, typed, symbols, core, request, policy)` は既存 native existential-introduction 検証を現行 policy の下で保持し、元の identity と raw slice 全体を取得する。認証済みの exact witness を元の object predicate に代入する。単一の private processed `object(a)` goal は元の `object(a)` context を保持し、identity・slice・代入が canonical target と provenance を結ぶ。

既存 generic handoff と通常 Kernel `ProofObligation` 検査を default limits で実行し、拒否を含む実際の check と `BuiltinDischarge` origin の変更しない policy decision を返す。processed goal は raw existential を置き換えない。入力、raw Open/unknown/incomplete/cache-miss と legacy 拒否を保持し、selection、whole acceptance/status、receipt/currentness、complete footprint/cache、promotion、publication の権限を与えない。

`produce_source_unary_caller_ensures_e1_inhabitation_checked_wire` は同じ六入力を取り、同一呼出しで parse・Kernel 検査した bytes 全体、実際の result と変更しない decision を返す。従来の checker は一度だけ委譲し bytes だけを破棄し、エラー順序と policy 動作を保持する。aggregate authority、後段の権限は与えない。

## Native caller E1 inhabitation adoption

`obligation_identity_with_ensures` は採用と同じ六入力で最初に未変更の `adopt_original_request_with_ensures` を一度呼び、エラーを伝播し、false なら None を返す。true の場合のみ、同じ五つの source 入力で保持 association の未変更の [ensures inhabitation identity](#arena-local-caller-e1-inhabitation-association) と raw slice 全体を返す。一致する呼出しは毎回現行 policy を検査し、arena 間の canonical 一致は association・採用・再利用の権限を与えない。raw Open/unknown/IncompleteUncacheable/cache-miss と後続権限の境界は変更しない。

`NativeUnaryCallerE1Inhabitation::from_source(source, typed, symbols, core, request, policy)` は変更しない [association 全体](#arena-local-caller-e1-inhabitation-association) を一度構築し、保持する実際の Kernel result を既存の [object policy evaluator](./policy.md#bounded-native-positive-result-policy) に渡す。保持するのは association のみで fingerprint は破棄する。認証・checker エラーは既存の `algorithm.proof.native_e1_policy_rejected` より先に返す。
`adopt_original_request` は最初に既存の `matches_source` を呼ぶ。認証エラーを保持し、request/tuple 全体または Core arena 同一性が不一致なら policy 検査前に false を返す。一致時は毎回、渡された現行 policy による Builtin 有効性と実際の checker-schema の完全一致を要求する。currentness は呼出側の責任で、採用時に Kernel 再検査はない。
許可するのは元の caller object-inhabitation obligation のみ。typing/single-valuedness、E2、全体 acceptance、status、完全 footprint/cache、promotion/publication は含まない。child/E4/direct-return と raw unknown/incomplete/cache-miss の境界は変更しない。

`obligation_identity` は採用と同じ六入力で、最初に既存の採用を一度呼ぶ。エラーを保持し、false なら None を返す。true の場合のみ、同じ五つの source 入力で保持 association の既存 [E1 identity](#arena-local-caller-e1-inhabitation-association) と raw slice 全体を返し、E1 domain・hash・anchor を保持する。毎回現行 policy を検査し、arena 間の canonical equality は採用・再利用の権限を与えない。

`from_source_with_ensures` は同じ六入力で既存の clause-bearing association を一度構築し、保持する実際の result を同じ object-policy evaluator に渡し、既存 association のみを保持する。`adopt_original_request_with_ensures` は最初に `matches_source_with_ensures` を呼び、認証エラーを保持し、request/tuple 全体または Core ポインタが不一致なら false を返す。一致時のみ毎回現行 policy を評価し、既存 E1 拒否を保持する。Kernel 再検査や schema storage は追加しない。従来の採用、passive/native identity、独立した policy consumption は変更せず、この holder の identity を含め caller ensures を拒否する。後続権限は付与しない。

## Caller ensures E2 witness draft

`produce_source_unary_caller_ensures_e2_witness_draft(source, typed, symbols, core, request, policy, snapshot, witness_path)` は [inhabitation と同じ構成](#caller-ensures-e1-inhabitation-witness-draft)で、通常の E2 association/identity と一度の同一呼び出し E2 metadata/wire producer から元 projection、全 raw slice、未公開 Draft を返す。欠落は内部 `algorithm.proof.invalid_caller_ensures_e2_witness_draft`、上流および constructor の Display error はそのまま伝播する。
Producer `mizar-proof/source-unary-caller-ensures-e2-witness-draft/v1`、実 schema-1 evidence version の canonical-required payload `mizar-proof/source-unary-caller-ensures-e2-checked-wire`、Interface 1.0 `mizar-proof/source-unary-caller-ensures-e2-original-obligation` は正確な checked bytes、元 fingerprint、実 metadata、供給 snapshot/dependency/現 policy provenance を保持する。snapshot metadata は currentness を与えない。raw Open/incomplete/MISS、publication gap、五つの広い延期事項と owner gate は変更せず、VC53-E1 は未完のままとする。

`consume_source_unary_caller_ensures_e2_witness_file(source, typed, symbols, core, request, policy, snapshot, read, expected)` は変更しない producer を `read.path.as_str()` で一度呼び、projection/slice のみ破棄して fresh Draft の変更しない [E2 FILE staging](./witness_store.md#caller-ensures-e2-witness-file-staging) の結果を返す。producer の認証/policy/path error が reader error、staging mismatch に先行する。別 path、I/O、encoding、追加 Kernel check はない。fresh-source FILE association のみを与え、status eligibility、Driver consumption、既存 committed reachability、広範/owner-gated deferral は維持する。

`consume_source_unary_caller_ensures_e2_witness_file_status` は同じ九入力で実際の `(ProofStatusProjection, DependencySlice, ProofWitnessStagedRef)` を返す。producer の全 projection/slice/Draft を保持し、その Draft を一度 stage して、E2 FILE/original-obligation family に対応する [E1 公開ガード](#caller-ensures-e1-inhabitation-witness-draft) を適用する。ガード失敗は `algorithm.proof.invalid_caller_ensures_e2_file_status`。変更は公開適格性 `Publishable(Accepted)` と元 obligation id の accepted-witness id のみ。上流エラーと順序、全 reuse metadata、raw Open/incomplete/MISS を維持する。五つの広範な closure、owner-gated scope は延期し、VC53-E1 は未完のままとする。

## Caller ensures E1 inhabitation witness draft

`produce_source_unary_caller_ensures_e1_inhabitation_witness_draft(source, typed, symbols, core, request, policy, snapshot, witness_path)` は [single-valuedness と同じ構成](#caller-ensures-e1-single-valuedness-witness-draft)で、inhabitation association と同一呼び出しの metadata/wire から元 projection、全 raw slice、未公開 Draft を返す。欠落は内部 `algorithm.proof.invalid_caller_ensures_e1_inhabitation_witness_draft`、上流および constructor の Display error はそのまま伝播する。
Producer `mizar-proof/source-unary-caller-ensures-e1-inhabitation-witness-draft/v1`、実 schema-1 evidence version の canonical-required payload `mizar-proof/source-unary-caller-ensures-e1-inhabitation-checked-wire`、Interface 1.0 `mizar-proof/source-unary-caller-ensures-e1-inhabitation-original-obligation` は正確な checked bytes、元 fingerprint、実 metadata、供給 snapshot/dependency/現 policy provenance を保持する。raw Open/incomplete/MISS と公開 gap は不変。snapshot metadata は currentness を付与せず、リンク先の五つの完全化および owner-gated scope は対象外である。

`consume_source_unary_caller_ensures_e1_inhabitation_witness_file(source, typed, symbols, core, request, policy, snapshot, read, expected)` は本未変更 producer を `read.path.as_str()` で一度呼び、projection/slice だけを破棄し、fresh Draft の未変更 [inhabitation FILE staging](./witness_store.md#caller-ensures-e1-inhabitation-witness-file-staging) の結果を返す。producer の認証・policy・path error、reader error、staging mismatch の順序を保つ。入力は不変で、別 path・I/O・encoding・追加 Kernel check は導入しない。fresh source-to-FILE association のみを与え、publication eligibility/gap、raw Open/incomplete/MISS、既存 committed reachability、五つの完全化と owner-gated scope の除外は不変。

`consume_source_unary_caller_ensures_e1_inhabitation_witness_file_status(source, typed, symbols, core, request, policy, snapshot, read, expected)` は本 fresh producer の実 projection・slice 全体・Draft を保持し、同じ Draft を未変更の [inhabitation FILE stager](./witness_store.md#caller-ensures-e1-inhabitation-witness-file-staging) で一度 stage する。caller 固有 FILE/profile、元 identity、evidence、candidate と projection/provenance の一致を検査し、publication eligibility を `Publishable(Accepted)`、accepted-witness id を元 obligation id にする二項目だけを変更する。既存 projection/slice/staged tuple を不可分に返し、防御的不一致は内部 `algorithm.proof.invalid_caller_ensures_e1_inhabitation_file_status`。producer error、reader error、staging mismatch の順序を保持し、追加 I/O・encoding・Kernel check は行わない。raw Open/incomplete/MISS、reuse metadata、既存 committed reachability と完全 configuration/currentness/collector/group/aggregate および owner-gated の保留は不変。

## Caller ensures E1 single-valuedness witness draft

`produce_source_unary_caller_ensures_e1_single_valuedness_witness_draft(source, typed, symbols, core, request, policy, snapshot, witness_path)` は [typing Draft](#caller-ensures-e1-typing-witness-draft) と同じ構成で、実 single-valuedness metadata と元 ensures identity/全 raw slice から既存 projection/slice/未公開 Draft tuple を返す。欠落は内部 `algorithm.proof.invalid_caller_ensures_e1_single_valuedness_witness_draft`、上流および constructor の Display error はそのまま伝播する。
Producer `mizar-proof/source-unary-caller-ensures-e1-single-valuedness-witness-draft/v1`、実 evidence version の canonical-required payload `mizar-proof/source-unary-caller-ensures-e1-single-valuedness-checked-wire`、Interface 1.0 `mizar-proof/source-unary-caller-ensures-e1-single-valuedness-original-obligation` は検査済 wire、実 metadata、元 fingerprint と供給 snapshot/dependency/現 policy provenance を保持する。raw Open/incomplete/MISS と公開 gap は不変。snapshot metadata は currentness を付与しない。FILE/Driver、完全 configuration/policy binding、retained-currentness lifecycle、完全 collectors/compatibility binding、全 member acceptance、認証済 aggregate transport および owner-gated scope は対象外。

`consume_source_unary_caller_ensures_e1_single_valuedness_witness_file_status(source, typed, symbols, core, request, policy, snapshot, read, expected)` は本 fresh producer の実 projection・slice 全体・Draft を保持し、同じ Draft を未変更の [single-valuedness FILE stager](./witness_store.md#caller-ensures-e1-single-valuedness-file-staging) で一度 stage する。caller 固有 FILE/profile、元 identity、evidence、candidate と projection/provenance の一致を検査し、publication eligibility を `Publishable(Accepted)`、accepted-witness id を元 obligation id にする二項目だけを変更する。既存 projection/slice/staged tuple を不可分に返し、防御的不一致は内部 `algorithm.proof.invalid_caller_ensures_e1_single_valuedness_file_status`。producer error、reader error、staging mismatch の順序を保持し、追加 I/O・encoding・Kernel check は行わない。raw Open/incomplete/MISS、reuse metadata、既存 committed reachability と完全 configuration/currentness/collector/group/aggregate および owner-gated の保留は不変。

## Caller ensures E1 typing witness draft

`produce_source_unary_caller_ensures_e1_typing_witness_draft(source, typed, symbols, core, request, policy, snapshot, witness_path)` は既存の元 projection、raw slice 全体、未公開 Draft を返す。[E4 構成](#caller-ensures-e4-witness-draft) に従い、元 ensures association/identity の認証、BuiltinDischarge origin 設定、E1 typing metadata 一回の呼出し、実 DischargedBuiltin/Some の確認を行い、同じ result から candidate/selection/merge/projection と trusted metadata を導出する。欠落は内部 `algorithm.proof.invalid_caller_ensures_e1_typing_witness_draft`、上流と constructor の Display error はそのまま伝播する。
Producer `mizar-proof/source-unary-caller-ensures-e1-typing-witness-draft/v1`、実 evidence version の canonical-required payload `mizar-proof/source-unary-caller-ensures-e1-typing-checked-wire`、Interface 1.0 `mizar-proof/source-unary-caller-ensures-e1-typing-original-obligation` は正確な checked bytes、元 fingerprint、実 schema-2 metadata、渡された snapshot/dependency provenance、現在の policy を保持する。通常の path 検証を適用する。snapshot provenance は currentness を与えず、他 role、FILE transport、完全な configuration/policy binding、lifecycle enforcement、cache compatibility/collectors、all-member promotion、authenticated aggregate transport は本 producer の範囲外である。

`consume_source_unary_caller_ensures_e1_typing_witness_file(source, typed, symbols, core, request, policy, snapshot, read, expected)` はこの未変更 Draft producer を `read.path.as_str()` で一度呼び、projection/slice のみ破棄し、fresh Draft の未変更 [E1 typing FILE staging](./witness_store.md#caller-ensures-e1-typing-witness-file-staging) の結果を返す。producer の認証・policy・path error、reader error、staging mismatch の順序を保持する。入力は不変で、別 path・I/O・再 encoding・Kernel 再検査は追加しない。fresh-source-to-FILE association のみを与え、status eligibility・Driver consumption・完全な configuration/policy binding・retained-currentness lifecycle・完全な collectors/compatibility binding・全 member acceptance・認証済み aggregate transport・owner-gated scope は引き続き範囲外。

`consume_source_unary_caller_ensures_e1_typing_witness_file_status` は fresh FILE consumer と同じ九入力を取り、genuine producer の projection/slice/Draft を保持し、その同じ Draft を一度 stage する。caller 固有 FILE/profile・original identity・evidence・candidate・projection/provenance の整合性を検査し、publication eligibility を `Publishable(Accepted)`、accepted-witness id を original obligation id にする二項目だけを変更する。到達不能な不一致は内部 `algorithm.proof.invalid_caller_ensures_e1_typing_file_status`。既存の全 projection/slice/staged tuple を返し、上流 error 順序と consumer を保持する。E1 typing publication eligibility のみを与え、raw Open/incomplete/MISS・reuse metadata・configuration/currentness・完全 cache・aggregate promotion・authenticated aggregate transport・committed publication の保留は変えない。

## Caller ensures E1 and E2 metadata

`produce_source_unary_caller_ensures_e1_typing_metadata`、`produce_source_unary_caller_ensures_e1_single_valuedness_metadata`、`produce_source_unary_caller_ensures_e1_inhabitation_metadata`、`produce_source_unary_caller_ensures_e2_metadata` は既存の六入力を取り、`(result, decision, checked_wire, optional_metadata)` を返す。共有 private map が、同じ呼出しの真正な handoff・parse 済み evidence・実際の result・現在の policy に [Builtin metadata guard と field map](#source-theorem-reflexivity-metadata-and-checked-wire) を適用する。実際の parsed schema と処理済み canonical target を用い、元 identity と後続 authority の分離を保つ。各 triple producer は一度だけ委譲し metadata のみ破棄して、正確な wire・error 順序・policy 動作を保持する。draft・aggregate authority は追加しない。

対応する `produce_source_unary_caller_ensures_e1_typing_checked_handoff`、`produce_source_unary_caller_ensures_e1_single_valuedness_checked_handoff`、`produce_source_unary_caller_ensures_e1_inhabitation_checked_handoff`、`produce_source_unary_caller_ensures_e2_checked_handoff` は同じ六入力から `(result, decision, checked_wire, optional_metadata, handoff)` を返し、同じ parse/check 呼出しの真正な handoff を所有したまま保持する。metadata producer は一度だけ委譲して handoff のみ破棄する。local context は replay enforcement・currentness binding・durable transport association・後続 authority を追加しない。

対応する `consume_source_unary_caller_ensures_e1_typing_checked_wire`、`consume_source_unary_caller_ensures_e1_single_valuedness_checked_wire`、`consume_source_unary_caller_ensures_e1_inhabitation_checked_wire`、`consume_source_unary_caller_ensures_e2_checked_wire` は同じ6入力と `wire: &[u8]` を取る。各 checked-handoff producer を一度呼び、上流エラーを維持した後、wire 全体を新しい checked bytes と比較する。不一致は役割 `e1_typing`、`e1_single_valuedness`、`e1_inhabitation`、`e2` ごとの `algorithm.proof.caller_ensures_<role>_wire_mismatch`、一致はその呼び出しの実際の result/decision を返す。同等な新しい arena 間の一致を許すが、得られるのは exact-wire association のみで、保持された source/configuration binding、live currentness validation、後続権限を与えない。

対応する `produce_source_unary_caller_ensures_e1_typing_trusted_metadata_with_wire`、`produce_source_unary_caller_ensures_e1_single_valuedness_trusted_metadata_with_wire`、`produce_source_unary_caller_ensures_e1_inhabitation_trusted_metadata_with_wire`、`produce_source_unary_caller_ensures_e2_trusted_metadata_with_wire` は同じ六入力で [E4 trusted producer](#checked-caller-ensures-e4-evidence) に従う。metadata producer の変更しない一回の呼出しより前に `BuiltinDischarge` を設定し、実際の `DischargedBuiltin`/`Some` を必須として、その result と metadata を既存 private binder で束縛し、正確な wire を move する。他の class/metadata 組は role が `e1_typing`、`e1_single_valuedness`、`e1_inhabitation`、`e2` の内部 `algorithm.proof.invalid_caller_ensures_<role>_trusted_metadata` を返す。上流 error を先に伝播し、binder error は Display を使う。legacy 動作とすべての後続 authority gap を保持する。

## Bounded caller ensures conjunction

`accept_source_unary_caller_ensures(source, typed, symbols, core, request, policy)` は同一入力で E1 論理積を呼び、新たに E2、次に ensures E4 を構築して直ちに採用する。エラーが返るまで全てを評価し、下位エラーを保持して三つの真偽値の論理積を返す。currentness は呼出側の責任であり、holder、storage、identity 比較、記号、generic status、cache、promotion、publication の権限は付与しない。

## Caller ensures E1 conjunction

`accept_source_unary_caller_ensures_e1(source, typed, symbols, core, request, policy)` は同一入力で native typing、single-valuedness、inhabitation をこの順に毎回構築して直ちに採用し、下位エラーを保持して三つの真偽値の論理積を返す。holder、storage、identity 比較は追加しない。currentness は呼出側の責任であり、記号導入、E2/E4、caller 全体の acceptance/status、promotion、publication、cache の権限は付与しない。

## Arena-local caller E4 association

`SourceUnaryCallerE4Association` の `from_source_with_ensures` は同じ五つの source 入力で既存 VC clause-bearing E4 checker を一度だけ呼び、request 全体の複製、正確な descriptor、同じ呼出しの checked result を既存 field に atomic に保持する。`matches_source_with_ensures` は最初に clause-bearing descriptor を再認証し、Kernel 再検査なしで request/descriptor 全体と Core ポインタの一致を要求する。同内容の別 arena は古い association に一致せず、新規構築は成功する。この二つは局所 association/recheck のみを与え、既存 getter が保持値を返し、currentness は呼出側が担う。従来の構築/recheck、identity、policy consumption、native adoption は変更せず、この association の identity を含め caller ensures を拒否する。schema storage や後段の権限は追加しない。

`SourceUnaryCallerE4Association::from_source(source, typed, symbols, core, request)` は変更しない VC child checker から一時的な真正 child evidence を取得し、同じ Core の evidence で既存 caller composition を呼ぶ。private fields は request 全体、返された caller context/formula descriptor、借用する checked caller result だけを保持し、変更不可の `request`、`descriptor`、`result` getter で元の値を返す。下位エラーを保持し、child descriptor/evidence は保持しない。
`matches_source` は最初に全五入力から caller descriptor を新たに認証し、request/descriptor 全体の一致と Core のポインタ一致より先にエラーを保持する。同内容の別 arena は false、新しい arena での新規構築は可能。不変な全体の対応が元の caller/CFG/Return/Apply/callee/formal/actual/result-slot の結合を保持し、切り離した構築や Kernel 再検査はしない。currentness は呼出側が担う。
`obligation_identity` は同じ五入力で最初に `matches_source` を呼び、認証エラーを保持し、不一致なら None を返す。成功時だけ同じ引数で [caller canonical inputs](../../mizar-vc/ja/dependency_slice.md#source-unary-caller-e4-canonical-inputs) を得る。全小文字 VC hash に `source-unary-caller-e4-candidate-anchor-v1:` を前置し、通常の五文字列 obligation object が anchor・VC・goal・context・slice 全体の fingerprint を Interface `mizar-proof/source-unary-caller-e4/obligation` v1.0 で結ぶ。Some(既存 ProofObligationIdentity, raw slice 全体) を返し、保持 field や child identity 再利用は追加しない。
この受動的 caller identity は currentness、current-policy consumption/native adoption、E1/E2/whole acceptance、status、publication、complete footprint、cache authority を与えない。arena 間 canonical 一致は association を認可しない。既存 unary profile と raw unknown/incomplete/cache-miss 境界を保つ。

同じ association の `obligation_identity_with_ensures` は五つの source 入力で最初に既存 `matches_source_with_ensures` を呼び、エラーを保持し、不一致なら None。一致時は同じ引数で [ensures canonical inputs](../../mizar-vc/ja/dependency_slice.md#source-unary-caller-ensures-e4-canonical-inputs) を取得する。VC hash 全体の小文字 hex に `source-unary-caller-ensures-e4-candidate-anchor-v1:` を前置し、通常の五文字列 obligation object が anchor・VC・goal・context・slice 全体の fingerprint を Interface `mizar-proof/source-unary-caller-ensures-e4/obligation` v1.0 で結ぶ。field や policy 引数を追加せず Some(既存 ProofObligationIdentity, raw slice 全体) を返す。従来 identity/native identity は変更せず ensures を拒否する。canonical equality は別 arena の association、currentness、policy/adoption、status、完全 footprint/cache、後続権限を与えない。

## Caller E4 current-policy consumption

`consume_source_unary_caller_ensures_e4_existential` は同じ六入力で最初に `SourceUnaryCallerE4Association::from_source_with_ensures` を一度呼び、下位エラーを保持する。以下と同じ Builtin・実際の checker-schema 完全一致の規則と拒否を使い、identity を前提にせず clause-bearing association 全体と現在の fingerprint を返す。従来の consumer、identity、native adoption は caller ensures を引き続き拒否し、schema storage や後段の権限は追加しない。

`consume_source_unary_caller_e4_existential(source, typed, symbols, core, request, policy)` は最初に既存の [caller association constructor](#arena-local-caller-e4-association) を一度だけ呼び、policy 検査より先に下位エラーを保持する。`BuiltinKernelEvidence` の有効化と実際の caller Kernel result の checker-schema と policy の完全一致を要求し、不一致は `algorithm.proof.unary_caller_e4_policy_rejected`。association 全体と現在の `policy.policy_fingerprint()` を atomic に返す。過去の成功は権限を与えず、currentness は呼出側が担う。受動的 identity は policy に依存せず、native adoption、status、E1/E2/whole acceptance、publication、cache authority は与えない。

## Checked caller ensures E4 evidence

`check_source_unary_caller_ensures_e4(source, typed, symbols, core, request, policy)` は最初に変更しない native positive E4 と元の identity・raw slice 全体を現在の policy で認証する。保持した existential・target・actual-input witness・object context の完全一致だけが、identity と slice に結ぶ private `a=a` instance を認可し、向き付き ensures equality の認証は上流で保持する。既存 generic handoff と既定 limits の通常 Kernel `ProofObligation` check を使い、実際の result と変更しない policy decision を `BuiltinDischarge` origin で返す。raw existential、入力 product、legacy refusal、後続 authority の境界を保持し、E1/E2、whole acceptance/status、currentness、完全 footprint/cache、promotion/publication の権限は与えない。
`produce_source_unary_caller_ensures_e4_checked_wire` は同じ六入力で、実際の result・変更しない decision・同じ呼出しで parse/Kernel check した bytes 全体を返す。既存 checker は一度だけ委譲して bytes を破棄し、error と policy 動作を保持する。replay・receipt・payload profile・後続 authority は追加しない。
`produce_source_unary_caller_ensures_e4_metadata` は同じ六入力から `(result, decision, checked_wire, optional_metadata)` を返す。同じ呼出しの真正な handoff・parse 済み evidence・実際の result に既存の [Builtin metadata guard と field map](../../mizar-proof/en/status.md#source-theorem-reflexivity-metadata-and-checked-wire) を適用し、parsed schema と処理済み handoff target を使う。元 identity と後続 authority の gap を保持し、三要素 producer は一度だけ委譲して metadata のみ破棄する。
`produce_source_unary_caller_ensures_e4_checked_handoff` は同じ六入力から `(result, decision, checked_wire, optional_metadata, handoff)` を返し、同じ一回の parse/check 呼出しの真正な handoff を所有したまま保持する。metadata producer は一度だけ委譲して handoff のみ破棄する。context identity は replay enforcement・currentness binding・durable transport association・後続 authority を追加しない。
`consume_source_unary_caller_ensures_e4_checked_wire(source, typed, symbols, core, request, policy, wire: &[u8])` は変更しない checked-handoff producer を一度呼び、既存 error を先に伝播してから supplied wire 全体と fresh checked bytes を比較する。不一致は `algorithm.proof.caller_ensures_e4_wire_mismatch`、一致はその呼出しの実 result/decision を返す。exact-wire association のみを与え、等価な fresh arena は一致し得る。保持した source/configuration binding、live currentness validation、完全 cache collectors、whole-algorithm promotion、durable transport association、後続 authority は引き続き延期する。
`produce_source_unary_caller_ensures_e4_trusted_metadata_with_wire` は同じ六入力で、事前の `BuiltinDischarge` origin と metadata producer 一回の呼出しを使う。実際の `DischargedBuiltin`/`Some` を必須とし、他は内部 `algorithm.proof.invalid_caller_ensures_e4_trusted_metadata`。同じ実 result と metadata を変更しない private binder に渡し、既存 opaque trusted metadata と正確な wire を返す。上流および Display binder error、legacy 動作とすべての後続 authority gap を保持する。

## Caller ensures E4 witness draft

`produce_source_unary_caller_ensures_e4_witness_draft(source, typed, symbols, core, request, policy, snapshot, witness_path)` は既存 projection、元 raw slice 全体、未公開 Draft を返す。元 association/identity を最初に認証し、事前の BuiltinDischarge origin と metadata producer 一回の実 DischargedBuiltin/Some から既存 E4 selection/merge/projection を構成する。不可能な欠落は内部 `algorithm.proof.invalid_caller_ensures_e4_witness_draft`、上流および constructor の Display error は保持する。
既存 provenance/schema/trusted binder/Draft constructor で、snapshot/dependency metadata、元 fingerprint、現 policy、選択 candidate、実 metadata の version/accepted hash を保持する。producer `mizar-proof/source-unary-caller-ensures-e4-witness-draft/v1`、実 evidence version の canonical-required payload `mizar-proof/source-unary-caller-ensures-e4-checked-wire`、Interface 1.0 `mizar-proof/source-unary-caller-ensures-e4-original-obligation` により、正確な checked wire を元 projection に結ぶ。通常の path validation を保持し、再 check、I/O、認証済 replay/currentness、完全 footprint/cache、promotion、publication、durable transport association は追加しない。raw/publication gap は変わらない。

`consume_source_unary_caller_ensures_e4_witness_file(source, typed, symbols, core, request, policy, snapshot, read, expected)` は `read.path.as_str()` で変更しない Draft producer を最初に一度呼び、認証・policy・path の error を FILE 検査より先に保持する。projection/slice を破棄し、その新しい Draft の既存 caller FILE staging を一度呼び、既存 staged reference のみを返す。fresh-source-to-FILE association を強制し、snapshot provenance は metadata のまま、retained currentness・live validation・完全 cache collector・whole-algorithm promotion・durable transport authenticated association・後続 authority は保留する。

`consume_source_unary_caller_ensures_e4_witness_file_status` は fresh FILE consumer と同じ九入力を取り、genuine producer の projection/slice/Draft を保持し、その同じ Draft を一度 stage する。caller 固有 FILE/profile・original identity・evidence・candidate・projection/provenance の整合性を検査し、publication eligibility を `Publishable(Accepted)`、accepted-witness id を original obligation id にする二項目だけを変更する。到達不能な不一致は内部 `algorithm.proof.invalid_caller_ensures_e4_file_status`。既存の全 projection/slice/staged tuple を返し、上流 error 順序と consumer を保持する。E4 publication eligibility のみを与え、raw Open/incomplete/MISS・reuse metadata・configuration/currentness・完全 cache・aggregate promotion・authenticated aggregate transport・committed publication の保留は変えない。

## Caller ensures E1 and E2 selection

`select_source_unary_caller_ensures_e1_typing`、`select_source_unary_caller_ensures_e1_single_valuedness`、`select_source_unary_caller_ensures_e1_inhabitation`、`select_source_unary_caller_ensures_e2` は対応 checker と同じ六入力を取り、最初に checker を一度呼び、正確なエラーを保持する。各関数は E4 selection と同じ形で、実際の processed target と役割別の安定 candidate id、実際の `DischargedBuiltin` に対する trusted `BuiltinDischarge` candidate、それ以外では実際の untrusted decision を使い、encoded problem hash なしで現行 policy の unchanged selector を一度呼ぶ。返すのは既存 `ProofSelection` のみで、original identity/raw slice、incomplete/cache-miss 状態、入力、後段 authority 境界を保持する。

## Caller ensures E4 selection

`select_source_unary_caller_ensures_e4` は checker と同じ六入力を受け、最初に一度呼んでエラーを保持する。実際の処理済み target を evidence-set identity と安定 candidate id に用い、`DischargedBuiltin` には既存の trusted Kernel candidate と `BuiltinDischarge` origin を必須とし、他の実際の decision は untrusted のまま渡す。変更しない selector に一候補、encoded problem hash なし、現在の supplied policy を渡し、既存 `ProofSelection` データだけを返す。raw existential、元の identity/slice、入力とすべての後続権限境界は変わらない。

## Caller ensures E4 status projection

`project_source_unary_caller_ensures_e4_status` は selection と同じ六入力から既存 projection 全体と raw slice 全体の組を返す。最初に真正な ensures association と元 identity/slice を取得し、E4 selection を一度呼ぶ。この順序で上流エラーを保持し、identity 不在または merge が一件でない場合は内部 `algorithm.proof.invalid_caller_ensures_e4_status`。既存 merger に空 portfolio と `slice.vc()` の Builtin 一件を渡し、既存 projector に実際の merged selection・現行 policy の clone・元 identity を optional setter なしで渡し、Display エラーを保持する。
処理済み証拠と元 obligation の identity は区別する。内部 Accepted/Builtin は `ExternalDependencyGap(DischargedBuiltinWitnessUnsupported)` と optional metadata 不在を保持し、元の Open/unknown/incomplete/cache-miss slice を変更せず返す。この facade は E4 projection データだけを追加し、algorithm 全体の acceptance、currentness、完全 footprint/cache、promotion/publication、後続権限は対象外。

## Caller ensures E1 and E2 status projections

`project_source_unary_caller_ensures_e1_typing_status`、`project_source_unary_caller_ensures_e1_single_valuedness_status`、`project_source_unary_caller_ensures_e1_inhabitation_status`、`project_source_unary_caller_ensures_e2_status` は selection と同じ六入力から既存 projection 全体と元 slice 全体の組を返す。各関数は変更しない E4 composition を使い、対応 association、元 identity/slice、対応 ensures selector 一回、単一 Builtin merge、optional setter なしの現行 policy による projection の順に進む。E1 は ensures association/identity、E2 は通常 association/identity を使う。上流エラーの順序と Display 表記を保持し、identity 不在または merge が一件でない場合は対応する内部 `algorithm.proof.invalid_caller_ensures_{e1_typing,e1_single_valuedness,e1_inhabitation,e2}_status` を使う。
処理済み証拠と元 identity を区別し、元の Open/unknown/incomplete/cache-miss slice、Accepted/Builtin の publication gap、optional metadata 不在を保持する。各 projection は独立し、ローカル `VcId(0)` は集約時に衝突するため、集約には本 facade の範囲外の役割対応付けが必要である。whole-algorithm acceptance、currentness、完全 footprints/cache、promotion/publication、durable transport association、後続 authority は与えない。

## Caller ensures status tuple

`project_source_unary_caller_ensures_status` は同じ六入力で既存の typing、single-valuedness、inhabitation、E2、E4 status projector をこの順に各一度呼ぶ。変更しない projection/slice 全体の組を tuple の位置 0 から 4 に atomic に返し、最初のエラーをそのまま伝播する。固定位置は独立したローカル `VcId(0)` の役割を区別し、identity の再割当や selection の merge は行わない。bounded role data をまとめるだけで、whole-algorithm acceptance、currentness、完全 footprints/cache、promotion、publication、durable transport association、後続 authority は与えない。

## Native caller E4 adoption

`NativeUnaryCallerE4Existential` の `from_source_with_ensures` は変更しない ensures consumer を一度呼び、既存 field に association 全体を保持し fingerprint を破棄する。`adopt_original_request_with_ensures` は最初に変更しない `matches_source_with_ensures` を呼び、上流エラーを保持する。request/descriptor 全体または Core pointer の不一致は、現行 Builtin 有効性と保持する実際の checker-schema の完全一致検査より先に false を返す。policy 拒否は変更しない。各 adoption は identity 前提・schema 保存・Kernel 再検査なしで渡された現行 policy を確認する。legacy adoption/identity は引き続き caller ensures を拒否し、後段の権限は与えない。

`obligation_identity_with_ensures` は adoption と同じ六入力で変更しない `adopt_original_request_with_ensures` を最初に一度呼び、エラーを保持し false は None を返す。true のとき保持 association の変更しない passive ensures identity を同じ五つの source 入力で返し、tuple と raw slice 全体を保持する。各呼出しは現行 policy を確認し、currentness、status、cache の権限を与えない。

`NativeUnaryCallerE4Existential::from_source` は既存の [caller consumer](#caller-e4-current-policy-consumption) を一度呼び、association 全体を非公開で保持し fingerprint を破棄する。`adopt_original_request` は最初に既存の認証付き `matches_source` を呼ぶ。エラーは保持し、request/descriptor 全体または Core arena 同一性の不一致なら policy 検査前に false を返す。一致時は現行 Builtin 有効性と実際の checker-schema の完全一致を要求し、caller consumer と同じ拒否を使う。
true は渡された現行 policy の下で元の caller existential のみを採用する。currentness は呼出側が担う。切り離した入力、complete footprint/cache、E1/E2/whole acceptance、status、promotion/publication、owner-gated authority は与えない。
`obligation_identity` は adoption と同じ六入力を取り、変更しない adoption を先に一度呼ぶ。エラーを保持し false は None を返す。true のとき同じ五つの source 入力で保持 association の変更しない [caller identity](#arena-local-caller-e4-association) を返し、caller hashes・domain・anchor・raw slice 全体を保持する。各呼出しは現行 policy を確認し、arena 間の canonical equality は adoption や reuse を認可しない。

## Unary child-request current-policy consumption

`consume_source_unary_child_call_existential(source, typed, symbols, core, request, policy)` は最初に既存の [association constructor](#arena-local-unary-child-request-association) を一度だけ呼び、下位エラーを保持する。`BuiltinKernelEvidence` の有効化と実際の Kernel result の checker-schema と policy の完全一致を要求し、不一致は `algorithm.proof.unary_child_policy_rejected`。association 全体と現在の `policy.policy_fingerprint()` を atomic に返す。過去の成功は権限を与えず、currentness は呼出し側の責任。native adoption、canonical identity/reuse、caller E4 acceptance、evidence/status、広い credit は与えない。

## Native unary child-request adoption

`NativeUnaryChildCallExistential::from_source` は既存の [current-policy consumer](#unary-child-request-current-policy-consumption) を一度呼び、返された association 全体を非公開で保持し、fingerprint を破棄する。切り離した constructor、getter、汎用 evidence への変換は設けない。
`adopt_original_request` は最初に保持 association の認証付き `matches_source` を呼び、上流エラーを維持する。request/descriptor 全体または Core arena の同一性が不一致なら policy 検査前に false を返す。一致時は現行 Builtin 有効性と実際の保持結果の checker-schema 一致を要求し、consumer と同じ policy 拒否を使う。以前の成功は権限を与えず、true は元の子 existential のみを採用する。
currentness は呼出側の責任。graph/status/scheduling 変更、canonical identity/reuse、caller E4 acceptance、E1/E2 discharge、generic substitution、広い profile、owner-gated scope、promotion/publication、coverage credit は与えない。

## Native unary child canonical identity

`NativeUnaryChildCallExistential::obligation_identity` は adoption と同じ入力で、最初に adoption を一度呼ぶ。エラーを保持し、要求全体・descriptor・arena 不一致は policy 拒否より先に None。現在 policy で true の場合だけ、同じ不変入力を VC の [真正 child canonical inputs](../../mizar-vc/ja/dependency_slice.md#source-unary-child-canonical-inputs) へ渡す。
VC hash の全小文字 hex に `source-unary-child-candidate-anchor-v1:` を前置して anchor とし、既存五文字列 obligation object が anchor・VC・goal・context・raw slice 全体の fingerprint を Interface `mizar-proof/source-unary-child/obligation` v1.0 で結ぶ。Some(既存 identity, slice 全体) を返し、native state や detached input は追加しない。arena 間 canonical 一致は adoption を認可しない。currentness、caller E4、generic evidence、status、reuse 権限は与えない。

## Original E4 request-identity association

`check_source_algorithm_e4_existential(source, check, symbols, core, snapshot, vc_id)` は元の `ProofObligationIdentity`、raw `DependencySlice` 全体、借用 Kernel `AlgorithmReturnsExistentialCheck` を atomic に返す。最初に固定 direct-return schemas で真正な VC original-existential result producer を呼び、エラーを保持する。同一入力で既存の元 identity を再生成し、descriptor.5 の raw slice 全体との一致を要求する。不一致は `algorithm.proof.invalid_direct_return_request`。
同じ呼出しの真正な結果の関連付けのみを行う。detached result/identity、policy 引数、policy eligibility/消費/adoption、generic evidence 変換はない。currentness は呼出側責務。意味的 environment 解釈、独立 E1 義務、広い credit は延期する。四要求 Open・termination Deferred・raw unknown/incomplete/cache miss を保持し、限定 E1 adoption は独立する。

## Original E4 current-policy consumption

`consume_source_algorithm_e4_existential(source, check, symbols, core, snapshot, vc_id, policy)` は変更しない [同一呼出しの関連付け](#original-e4-request-identity-association) を先に呼び、エラーを保持する。`BuiltinKernelEvidence` の許可と、`policy.checker_schema_version()` と真正な Kernel 結果の schema の完全一致を inline で要求し、拒否は `algorithm.proof.native_e4_policy_rejected`。
元 identity、raw slice 全体、借用結果、実 `policy.policy_fingerprint()` を atomic に返す。detached 入力や helper/type/field は追加しない。currentness は呼出側責務で、Open4/Deferred と raw unknown/incomplete/cache miss を保持する。この consumer は adoption を付与せず、generic evidence/status 変換、意味的 environment 解釈、独立 E1 義務、広い credit は延期する。

## Native original-E4 adoption

`NativeE4NormalReturn::from_source` は上記の変更しない current-policy consumer を使い、元 identity・raw slice 全体・snapshot・借用 Kernel 結果を非公開に保持する。generic evidence/status や selection への変換はない。
`adopt_original_request` は先に元 identity と raw slice 全体を再生成し、上流エラーを保持する。保持した両値と snapshot が一致し、Core が同一の不変 arena でなければ false を返す。その後、保持結果に対して現在の policy の Builtin 許可と checker-schema 完全一致を再評価し、上記と同じ policy 拒否を使う。以前の policy 成功/fingerprint は権限にならず、true は当該元 E4 存在命題だけを採用する。
boolean は graph/status を変更しない。Open4/Deferred・unknown・incomplete/cache-miss slice を保持し、currentness は呼出側責務。意味的 environment 解釈、独立 E1/E2 義務、symbol、promotion、generic evidence、publication、reuse、広い acceptance/coverage は除外する。general-cycle 安全性は主張しない。

## Bounded native E1 result consumption

`check_source_algorithm_e1_inhabitation(source, check, symbols, core, snapshot, vc_id, policy)` は元 identity、raw slice 全体、借用 `ObjectInhabitationCheck`、現在の policy fingerprint を返す。先に上記固定 direct-return schema で真正な VC native-result producer を呼び、エラーを保持する。次に同じ入力から既存の元 identity を取得し、slice 全体の一致を要求する。producer が選択された元の存在量化・binder・context と、同じ不変 Core および固定された正の結論を結び付ける。呼出側の detached token/identity は受け取らない。
関連付け後に [native primitive policy](policy.md#bounded-native-positive-result-policy) で実結果を消費し、四値を atomic に返す。currentness は呼出側の責務。trusted selection/reuse、status、adoption、evidence、symbol、promotion、publication、acceptance/coverage credit は付与しない。四要求は Open、termination は Deferred、独立した E1 義務は未証明のまま。

## Native E1 inhabitation adoption

`NativeE1Inhabitation::from_source` は上記の真正な consumer を使い、元 identity・raw slice 全体・指定 snapshot・借用 Kernel 結果を非公開に保持する。generic evidence/selection への変換はない。
`adopt_original_request` は関連付け・policy 拒否より先に真正な元要求の identity/slice 全体を再生成する。両者、snapshot、同一の不変 Core が一致しなければ false。実 rule/schema に現在の native policy を再評価し、元の全 typed-input inhabitation 義務だけを true で採用する。以前の policy 成功や fingerprint は認可にならず、上流エラーは保持され、失敗は何も付与しない。
raw graph は変更せず、四要求 Open・termination Deferred、currentness は呼出側所有。generic status/reuse、E1 全体・algorithm acceptance、typing/single-valuedness、E4、symbol、promotion、evidence/witness publication、Complete/coverage credit は保留する。

## Source algorithm return canonical inputs

`source_algorithm_return_canonical_inputs(check: &SourceAlgorithmCheck<'_>, snapshot: BuildSnapshotId, vc_id: VcId) -> Result<(CanonicalVcFingerprint, Hash, LocalContextFingerprint, DependencySlice), String>` を既存 status.rs の source_theorem_canonical_inputs の完全な doccomments/function 前へ一つ追加する。実 opaque source check と通常の snapshot/選択だけを受け、caller Core/maps/VC/hashes/slice/result/flag は受けない。
FIRST は lower_source_algorithms(check)、続いてその実 Core と snapshot、固定 GenerationSchemaVersion("mizar-vc-generation-step5c14-return-v1") / VcSchemaVersion("mizar-vc-vcset-step5c14-return-v1") の既存 generate_source_algorithm_postconditions。guard 選択・target lookup 前に lower、generator の String を順に保持する。
生成後、その Core の全 algorithm parameter の実 optional ty_guard root を順序どおり集め、架空 id や早い検証 error を導入しない。単一引数 return profile の絞込みは既存 raw generator/profile と後段 component owner に任せ、別 grammar/checker/profile を実装しない。
同じ check、実 Core、集めた root で既存 [source_algorithm_formula_payloads](../../mizar-core/ja/elaborator.md#source-algorithm-formula-payloads) を呼ぶ。実 fresh Core 全体、全 available formula、選択 Core58 content の認証と encode は同 owner のみが行う。String を保持し、caller label、Debug/syntax byte、架空 map、normal Kernel formula byte を代用しない。
実 raw VcSet.[source_algorithm_return_canonical_components](../../mizar-vc/ja/vc_ir.md#source-algorithm-return-canonical-components) を選択 id、同じ Core/generation schema、実 formula map で呼ぶ。正確な三値と String を保持し、whole replay、実 guard/代入後 goal/context/policy、既存 VC/goal/context hash domain は同 owner の責務とする。generic fingerprint None を fallback にしない。
続いて同じ元 VcSet 全体と discharge_output None で既存 [try_compute_dependency_slices](../../mizar-vc/ja/dependency_slice.md) を呼ぶ。Display error を保持し、slice_for(選択 id).cloned() を選ぶ。欠落のみ内部 algorithm.proof.invalid_source_canonical_inputs とし、正確な三値と元 slice 全体を一括で返す。
順序は lower、raw generation、実 formula payload、specialized components、raw slice producer/選択。mutation、切詰め・再構築、default/None/error 抑制、旧出力変更、新 hash/codec/type/field/helper/adapter/alias/dependency/export/並行表現を禁止する。raw data の合成であり、source check 再実行や別 Kernel check ではない。
positive は実 object 引数/result 一つ、単独 Return/ensures、選択 raw Open postcondition のまま。元 goal/context anchor の不完全性、Deferred termination accounting、slice の非空 entries/unknowns、IncompleteUncacheable と requires_cache_miss を保持し、specialized hash で旧 anchor や全 footprint を完成させない。
source check は実 Checker が供給し、source/snapshot/filesystem currentness は caller 所有。元 obligation identity/candidate anchor を作らず、Proof acceptance/policy/selection、ATP、Kernel、witness、Artifact/staging/publication、cache を呼ばない。広い algorithm/E4/termination/全体受理、完全 context/dependencies/footprints、trusted witness/reuse/Hit/services/LSP/Steps6–8 は未完。架空 producer/Core/check/map/Accepted/Complete を禁止する。

### Source algorithm return canonical inputs tests

既存 proof_verification.rs の最終 term_proof_tests brace 前へ source_algorithm_return_canonical_inputs_preserve_components_and_slice と source_algorithm_return_canonical_inputs_preserve_upstream_order のみ追加する。旧 test/helper/import/fixture/MIZ/expectation 全 byte を保持し、既存 source_registration_inputs/step5c8_test_frontend と [return fixture](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz) の実 Checker を使用する。旧 harness route は vc_generation のまま。
API より前に実 check を lower し、固定 schema の元 raw graph を生成する。実 Core payload factory へ [実 parameter guard] を要求し、既存 VC73 components と旧 raw slice producer を呼ぶ。slice の全 entry/unknown/fingerprint を含む四値全体、選択 id と raw Open/Deferred/不完全 anchor、generic fingerprint None、slice 非空/IncompleteUncacheable/requires_cache_miss、反復性と source/nodes/symbols/check/Core/raw graph/map/先行実 result の不変を比較する。架空 guard map/slice/identity/accepted control を使わない。
原文、parameter rename、Unicode trivia、algorithm owner rename を baseline で扱い、別 snapshot は原文のみの独立 case とする。編集間・slice 全体の snapshot hash 不変を仮定せず、旧 byte/hash/schema/profile matrix をコピーしない。期待値は実既存 producer から得て、独立した下位 oracle は変更しない。
実 absent id、zero-VC、広い raw profile 一つは前段成功後の旧 pipeline error と比較する。実 no-ensures 二 return Core は absent id でも formula 射影前の実 raw generator String が先になることを示す。旧 error を一括で保持し、先行成功/入力を変えない。opaque-check/lower/formula 固有 failure や到達不能な missing slice は既存下位 test/static review に任せ、架空 check/Core/map、新 helper、下位 matrix 重複を作らない。

## Source algorithm return obligation identity

`source_algorithm_return_obligation_identity(source: &SurfaceResolvedArena, check: &SourceAlgorithmCheck<'_>, symbols: &SymbolEnv, snapshot: BuildSnapshotId, vc_id: VcId) -> Result<(ProofObligationIdentity, DependencySlice), String>` は status.rs の既存 return-canonical-input 全 doccomment/function の直前に置く単一 inline facade とする。
最初に既存 check_source_algorithm_types(source, check.typed(), symbols) を呼び、実際の String を保持する。以後はこの fresh opaque check を使用し、algorithm() の対応が入力 check と一致することを要求する。新しい対応拒否は内部 algorithm.proof.invalid_source_identity であり公開診断ではない。
続いて既存 source_algorithm_return_canonical_inputs(&fresh, snapshot, vc_id) を呼ぶ。実際の triple と元の raw slice 全体を保持し、producer/profile/target のエラーを後続の構文・identity 処理より先に伝播する。discharge 結果、書換 graph、呼出側 map/hash、代替 slice は受け取らない。
実際の source_algorithm_syntax_payloads_from_arena(source, symbols) から fresh.algorithm().1 の唯一の行を要求し、fresh check を lower して source_algorithm_core_semantic_payload(&fresh, &core) を呼ぶ。下位エラーを保持する。構文は元の terminating/header token、Core は検査済み guard/contract/body を担う。
fresh symbol に対応する実際の SymbolKind::Algorithm entry を唯一選び、実 module/namespace/primary spelling と Public visibility を使う。欠落・重複・非対応 owner は内部 identity 拒否とする。id/name 単独、Debug、opaque signature、新 producer から owner を作らない。
既存 CanonicalJson の STRING 六項目を構築する: entry.symbol の module から package_id/module_path、entry.namespace() から namespace、entry.primary_spelling() から spelling、実 enum 検査後の kind = algorithm と visibility = public。source id/range/allocation/local/FQN/contribution 座標を新しい owner 項目にしない。
canonical_json_bytes(owner)、変更しない構文/Core 全 bytes、元の VC/goal/context triple を [VC candidate producer](../../mizar-vc/ja/vc_ir.md#source-algorithm-return-candidate-anchor-hash) に一度だけ渡す。grammar/hash は VC、実 same-source operands は Proof が所有する。既存 ObligationAnchor は source-algorithm-return-candidate-anchor-v1: と返却 hash 全32byte の既存 source_discharge_hex から作る。
二つ目の既存 CanonicalJson は STRING 五項目のみ: obligation_anchor = candidate 文字列、vc_fingerprint = hex(vc.hash())、canonical_goal_hash = hex(goal)、local_context_fingerprint = hex(context.hash())、vc_local_dependency_slice_fingerprint = hex(元 slice.fingerprint().hash())。hex は全 bytes の小文字表現とする。
既存 CanonicalHashDomain(HashClass::Interface, mizar-proof/source-algorithm-return-original-obligation, SchemaVersion::new(1, 0)) を除外 path なしで使う。既存 ProofObligationIdentity::new(candidate文字列, candidate, このhash, vc.hash(), context.hash(), 元slice.fingerprint().hash()) を呼び、object/constructor エラーは to_string を保持する。identity と元 slice 全体を変更せず atomic に返す。
raw identity は受理、完全な source/context/dependency footprint、snapshot/filesystem currentness、terminating promotion/E4、algorithm 全体の検証、trusted witness、Artifact/publication、cache/reuse/Hit、services/LSP、Steps6–8 完了を与えない。raw Open/Deferred/incomplete anchors、非空 unknowns、IncompleteUncacheable/requires_cache_miss を保持し Accepted/Complete を作らない。
### Source algorithm return identity tests
既存 term_proof_tests 最終 brace の前に private with_source_algorithm_identity_inputs と三 family source_algorithm_return_obligation_identity_preserves_genuine_fields_and_slice、source_algorithm_return_obligation_identity_preserves_source_associations、source_algorithm_return_obligation_identity_preserves_upstream_errors_and_inputs だけを追加する。helper は三 family に実 call site を持ち、既存 source_registration_owner_inputs と runner.rs の neutral TypedArena projection を再利用して実 Checker を呼ぶ。架空の positive AST/env/check や旧 helper/test 変更は禁止する。
新 API より前に実 fresh check/Core 全 payload/Resolver syntax/current owner/旧 canonical-input tuple を得る。変更しない return fixture と terminating 除去 source について Rust 前に独立固定した candidate/final fingerprint、identity 六 getter、candidate/id 表示、slice 全体、反復性と入力・既存結果の不変性を照合する。raw 不完全性と cache miss を保持し、edit/snapshot 間の slice 全体の安定性を要求しない。
実再構築した Unicode trivia、実 SourceId 再配置、階層 path を含む package/module、owner/parameter 編集を使う。新 API 前に旧 operands を確認する: trivia/再配置は candidate 内容を保ち、terminating 除去と引数名変更は candidate operands 中で declaration syntax だけを変えて candidate を変える。package/module/owner も参加する。別 target snapshot は元 source のみに適用し identity 全体の安定性を要求しない。
実 foreign/augmented source-env では先に実 fresh Checker エラーを得て、未存在選択との組合せでも完全伝播を要求する。fresh check 成功後の absent-id/zero-VC/実 broader profile の存在 target について旧 canonical-input エラーと比較する。実 no-ensures two-return Core の generator エラーを先行させる。既存下位拒否 matrix/static review を再利用し架空 opaque check や重複 test を作らない。
実 baseline owner/syntax/Core/triple で raw VC producer の固定全 hash、三 empty-operand 拒否、反復性と不変性も検査する。raw hash の摂動は非信頼入力であり source receipt/意味的受理ではない。追加 helper/type/adapter/codec/dependency、corpus/expectation/trace/coverage credit の変更は禁止する。

## Source algorithm return reflexivity status

`project_source_algorithm_return_reflexivity_status(source: &SurfaceResolvedArena, check: &SourceAlgorithmCheck<'_>, symbols: &SymbolEnv, snapshot: BuildSnapshotId, vc_id: VcId, policy: &VerifierPolicy) -> Result<(ProofStatusProjection, DependencySlice), String>` は既存 original-identity 全 doccomment/function 直前の単一 inline facade とする。
最初に既存 source_algorithm_return_obligation_identity(source, check, symbols, snapshot, vc_id) を呼び、identity/slice 全体と実 error を保持する。続いて既存 check_source_algorithm_return_reflexivity(source, check.typed(), symbols, snapshot, vc_id, policy) の実 normal Kernel result/decision と error を使う。両者は同じ immutable source/typed/env/snapshot/選択 VC を使い、呼出側 result/decision/hash/receipt は受け取らない。
result.target_vc_fingerprint().sort_bytes() を selection identity とし、CandidateSourceId は source-algorithm-return-reflexivity-v1: と全 byte vector の既存 source_discharge_hex から作る。これは same-check selection key であり元 anchor や編集間/currentness identity ではない。Kernel target と元 specialized VC hash の異なる domain を同一視しない。
実 CandidatePolicyClass::DischargedBuiltin のときだけ同じ result と明示的 KernelEvidenceOrigin::BuiltinDischarge の KernelPolicyInput から既存 trusted candidate を作る。それ以外は実 decision の既存 ProofEvidenceCandidate::new を使う。空 id/trusted construction failure は内部 algorithm.proof.invalid_source_status とし公開診断にしない。架空 evidence/witness/discharge/provenance/encoded-problem 項目を加えない。
既存 ProofEvidenceSet::new(全 target bytes, None, policy.clone()) に実 candidate 一つを渡して select_winner を呼ぶ。実 VcProofSelection::new(vc_id, selection) 一つを ATP selections 空列と merge_artifact_proof_selections でまとめ、実 error String を保持する。返却 row が一つでなければ内部 status 拒否とする。
既存 project_status(ProofStatusProjectionInput::new(row, policy.clone(), 元 identity)) を呼び、error String を保持して projection と元 slice 全体を atomic に返す。compatibility/trusted used-axioms/explanation は既定の absent を保ち、source/policy/先行結果/raw graph を変更しない。
class/metadata の規則は既存 selection/projector が所有する。実 DischargedBuiltin は DischargedBuiltinWitnessUnsupported を保持し、accepted witness id、完全 reuse predicate、cache hit を供給しない。raw Open/Deferred/不完全 anchors/非空 unknowns/IncompleteUncacheable と必須 cache miss を保持する。
結果は実 return VC 一つのみで E1/E2/E4 adoption、terminating promotion、algorithm 全体の受理ではない。source/snapshot/filesystem currentness、完全 footprint、witness/Artifact/publication/reuse、広い algorithm、services/LSP、Steps6–8 は別 task とする。type/field/helper/adapter/codec/dependency や下位 policy を変更しない。
### Source algorithm return status tests
既存 term_proof_tests 最終 brace 前に source_algorithm_return_status_matches_genuine_projection と source_algorithm_return_status_preserves_upstream_errors_and_inputs のみを追記し、既存 with_source_algorithm_identity_inputs を再利用する。旧 bytes/intent を保持し、新 helper や架空の正 source/env/check/Core/VC/Kernel result を作らない。
新 API より前に実 old identity/slice 全体と normal check result/decision を得る。固定 id grammar と既存 constructor/selector/merger/projector から期待 projection 全体を独立構築し、返却 tuple 全体、元 field、実 trusted class、publication/witness/reuse input の absent、反復と入力/先行結果の不変を比較する。baseline id は Rust 前に別構築した全 literal を使い、下位 Kernel/hash/policy matrix を変更しない。
元 source、terminating 除去、Unicode trivia、実 SourceId 再配置を再構築し、API 前に実再配置を示す。別 target snapshot と development policy は元 source のみ。各実 old 期待値を使い、編集/snapshot 間の target/identity/slice 安定性を仮定しない。
実 foreign/augmented env、absent id、zero-VC、実存在 target の broader source、no-ensures 二 return では、前段の実 producer と old identity error を先に確認し、disabled Kernel policy を併用しても順序を保持する。identity 成功後は実 disabled-format policy failure を old normal-check String と比較する。入力/先行結果の不変を保持し、架空 negative opaque check や下位 matrix 重複を作らない。

## Source algorithm state transitivity

`check_source_algorithm_state_transitivity(source: &SurfaceResolvedArena, nodes: &TypedArena, symbols: &SymbolEnv, snapshot: BuildSnapshotId, vc_id: VcId, middle: VariableId, policy: &VerifierPolicy) -> Result<(KernelCheckResult, PolicyDecision), String>` は渡された元 source を既存段階で再検査する。source/snapshot/filesystem の currentness は呼出側責務とし、Core/check/VC/evidence/target/result/flag は受け取らない。
最初に既存 check_source_algorithm_types(source, nodes, symbols)、その fresh check の lower_source_algorithms、generate_source_algorithm_postconditions を順に呼ぶ。GenerationSchemaVersion("mizar-vc-generation-step5c14-state-v1") と VcSchemaVersion("mizar-vc-vcset-step5c14-state-v1") を使い、各 upstream String をそのまま伝播する。
実 Core・raw graph 全体・選択 id・generation schema を既存 [state handoff](../../mizar-vc/ja/kernel_evidence_handoff.md#source-algorithm-state-local-handoff) に渡す。全 replay と flat local-state/単一 return profile の検査は同 owner に任せ、guard を複製・拡張しない。
同じ handoff を名前なしで符号化し、実 target/profile に対して v1 parse する。ClauseTautologyPolicy は実 Kernel profile から得る。呼出側 middle を使う既存 [明示的推移律 encoder](../../mizar-atp/ja/backend.md#explicit-local-variable-transitivity-names) の名前のみを使い、同じ handoff を再符号化し、同じ parse context で schema2 を許可して実 byte を parse する。middle の自動選択や等式 formula の供給はしない。
KernelEvidenceOrigin::BuiltinDischarge を選び、既存 ProofPolicyEvaluator(policy.clone()).can_schedule_kernel_check(UncheckedBuiltinDischarge { has_stable_kernel_representation: true }) を使う。拒否時は Kernel 前に内部 algorithm.proof.kernel_policy_rejected を返す。
実 handoff/parsed v2 と内部 algorithm.proof.invalid_source_evidence を既存 private check_source_kernel_handoff に一度だけ渡す。同 helper だけが元 context と通常 ProofObligation Kernel を構築する。同じ origin と evaluator の KernelPolicyInput::from_kernel_result で実 result 全体を分類し、result/decision 全体を返す。
handoff/name/helper String は保持し、両 parser error は内部 algorithm.proof.parse:{error:?} に写す。未対応 tautology profile は algorithm.proof.invalid_source_evidence とする。公開診断を追加せず、実通常 Kernel 受理のみ既存 DischargedBuiltin 分類を得る。
旧 API/helper/下位 policy は保持する。type/field/helper/adapter/codec/hash/dependency/export、直接 SAT/backend 実行、架空 source/producer/Core/check/Accepted は追加しない。raw Open/Deferred/不完全 anchor を保持し、元 state identity/完全 slice、selection/status/witness/Artifact/publication/reuse/Hit、termination、algorithm 全体や Steps6–8 の完了は別作業とする。
### Source algorithm state transitivity tests
既存 runner/proof_verification.rs term_proof_tests に source_algorithm_state_transitivity_checks_genuine_targets と source_algorithm_state_transitivity_preserves_upstream_and_policy_errors のみを追記する。既存 source_registration_inputs/step5c8_test_frontend と未変更 var_const_assert fixture を使い、assertion 一行だけをメモリ内で除去する。旧 helper/test/fixture/expectation byte は保持する。
新 API より前に実 fresh check/Core/raw graph/state handoff/v1 parse を構築し、既存 encoder の名前を Rust 前に独立固定した通常 grammar literal と比較する。元 context/v2 input/通常 Kernel result/Builtin policy decision を独立構築し、tuple 全体、実 target/accepted hash/polarity/ProofObligation/no-taint/used_axioms、反復性、source/nodes/env/Core/rawVC/policy/先行結果の不変を比較する。raw Open/Deferred/不完全状態を保持し、下位 no-name/wrong-name/context/parser matrix は重複させず再利用する。
元 source、owner と binder の rename、独立 const 追加を baseline とする。別 snapshot と development/interactive policy は元 source のみとし、直積や編集間 hash 安定性を仮定しない。
absent id、実 zero-VC、元 assertion 付き source は実旧 handoff error、no-ensures 二 return は実 generator error、object-result の bare return は実 Checker error と比較し、absent-id/disabled-policy に先行させる。valid source の既存/未登録 wrong middle は旧 encoder error を disabled-policy より先に保持する。valid chain のみ empty/formula-only format scheduling 拒否へ進む。架空 opaque check/正結果は作らない。

## Bounded source algorithm state transitivity

`try_check_source_algorithm_state_transitivity(source: &SurfaceResolvedArena, nodes: &TypedArena, symbols: &SymbolEnv, snapshot: BuildSnapshotId, vc_id: VcId, policy: &VerifierPolicy) -> Result<Option<(KernelCheckResult, PolicyDecision)>, String>` を旧明示 middle checker の後に一つ inline で追加する。source/snapshot/filesystem の currentness は caller 所有で、Core/check/VC/evidence/target/result/flag を受け取らない。
最初に既存明示 checker と同じ順序・state generation/VC schema で fresh Checker、fresh check の lowering、state postcondition generation、選択した全 graph の state handoff を実行する。同じ handoff の実 target/profile に対して v1 encode/parse し、既存 upstream/tautology/parser String を保持する。limits None/zero でもこれらを optional search より先に行い、非対応 source/存在しない VC id は実 upstream Err のままで search miss にしない。
不変の ATP bounded selector に policy.instance_search_limits().map(|limits| limits[2]) を渡す。消費するのは named-equality-candidate 座標だけで、ground pool/premise instantiation/untrusted SAT search は行わず、trusted Kernel SAT を search counter と混同しない。literal None/zero/MAX を default/狭い型変換なしで保つ。name 無しは v2/scheduling/Kernel 前に Ok(None) とし、正当な候補無し入力は disabled-format scheduling に到達しない。
選ばれた name で同じ handoff を v2 encode し、同じ parse context に schema2 を加え、旧 parser error を保つ。既存 BuiltinDischarge origin と UncheckedBuiltinDischarge scheduling guard を使い、拒否は algorithm.proof.kernel_policy_rejected。既存 private check_source_kernel_handoff を algorithm.proof.invalid_source_evidence で一度だけ呼び、その完全な実 result を KernelPolicyInput と不変 evaluator で分類して Ok(Some((result, decision))) を返す。選択後に旧 public facade を呼び直して graph/wire/check を再生成しない。
旧 facade/status/witness/helper の全 byte、error順序、policy default、schema/hash、raw Open/Deferred/incomplete accounting を保つ。helper/type/field/adapter/dependency、直接 SAT/backend 実行、trusted source/currentness/receipt、identity/status/draft/witness/publication/reuse/cache、ATP30/Steps6–8 全体の完了を加えない。有限の optional normal check であり四座標全体の finder enforcement や status promotion ではない。
既存 term_proof_tests 内へ source_algorithm_state_transitivity_search_matches_fresh_explicit_check と source_algorithm_state_transitivity_search_preserves_errors_and_misses の二 family だけを追記し helper を保つ。新 facade Rust 前に元/owner-binder-rename/独立 constant の実 source/Core/raw graph、literal/実 selector name、旧明示 fresh Kernel/policy 全 tuple の基準を確認する。new optional 全 tuple、None/zero/不足/一致/MAX/他座標zero、再現性、全入力/旧結果不変を比較し、snapshot/development/interactive 変更は元 source のみに限定する。正当な chain 無し入力は既存 upstream/v1/selector 全段階の成功を先に確認し、非対応 source を None にしない。bare-return Checker/no-ensures two-return generator/存在しないid/zero-VC/assertion handoff の実旧 error を None/zero/disabled format と比較し、name 有りだけ旧 scheduling 拒否へ到達させる。旧 encoder/parser/context/ATP two-middle matrix を再利用し、source/Core/Accepted 偽造や新 helper を作らない。

## Source algorithm state obligation identity

`source_algorithm_state_obligation_identity(source: &SurfaceResolvedArena, check: &SourceAlgorithmCheck<'_>, symbols: &SymbolEnv, snapshot: BuildSnapshotId, vc_id: VcId) -> Result<(ProofObligationIdentity, DependencySlice), String>` は既存 return-identity の説明コメントと関数全体の直前に置く単一の inline status.rs facade である。余分な canonical-input facade は追加しない。
最初に既存 check_source_algorithm_types(source,check.typed(),symbols) を呼び、実際の String を保持する。その fresh opaque check だけを使い、algorithm() が入力の関連付けと一致することを要求する。関連付け・owner・slice 不在の固有拒否は内部 algorithm.proof.invalid_source_state_identity であり公開診断ではない。
fresh check を一度 lower し、generation mizar-vc-generation-step5c14-state-v1 と VC schema mizar-vc-vcset-step5c14-state-v1 で元の raw postconditions を生成する。同じ check/Core の実際の全 parameter guard roots から source_algorithm_formula_payloads を呼び、選択 id の既存 [state canonical components](../../mizar-vc/ja/vc_ir.md#source-algorithm-state-canonical-components) を得る。この順序で各 lower String を保持し、外から graph/map/hash/result を受け取らない。
次に try_compute_dependency_slices(DependencySliceInput{vc_set:&vcs,discharge_output:None}) を呼び、エラーを to_string とし、vc_id の実際の slice 全体を選んで clone する。不在は固有の内部拒否とする。entries、unknowns、fingerprint、completeness、raw accounting/anchors を書き換えず、不完全な依存関係は IncompleteUncacheable で miss を必須とする。
その後にだけ source_algorithm_state_syntax_payloads_from_arena(source,symbols) を呼び、現在の fresh.algorithm().1 のちょうど1行を要求し、同じ Core で source_algorithm_core_semantic_payload(&fresh,&core) を呼ぶ。後の owner/identity 構築より実際のエラーを優先する。通常 Kernel 結果や state handoff の target/context hash は元入力の代わりにならない。
[return identity](#source-algorithm-return-obligation-identity) から共有するのは実際の一意な SymbolKind::Algorithm/Public owner 選択、6 STRING owner object fields、5 STRING obligation object fields、既存 lowercase hex/CanonicalJson/ProofObligationIdentity constructors と to_string 変換だけである。Source ids/ranges/local/FQN/contribution 座標を owner fields に追加しない。入力検査と producer/profile/hash strings は分離する。
canonical_json_bytes(owner)、実際の state syntax/Core bytes 全体、元の VC/goal/context を [state VC candidate](../../mizar-vc/ja/vc_ir.md#source-algorithm-state-candidate-anchor-hash) に一度渡す。source-algorithm-state-candidate-anchor-v1: と hash 全32 bytes の既存 source_discharge_hex 表現から既存 ObligationAnchor を作る。
共有 obligation fields に実際の candidate/triple/slice 全体の fingerprint を使い、除外なしの CanonicalHashDomain(HashClass::Interface,mizar-proof/source-algorithm-state-original-obligation,SchemaVersion::new(1,0)) で hash する。ProofObligationIdentity::new(candidate string,candidate,その hash,vc.hash(),context.hash(),original slice.fingerprint().hash()) を呼び、identity と元の slice 全体を atomic/pure に返す。
raw identity は complete source/context/provenance/dependency footprint や snapshot/filesystem currentness、terminating promotion/E4/全体検証、selected/trusted status,witness,Artifact/publication,cache/reuse/Hit,services/LSP,Steps6–8 の完了を与えない。Open/Deferred/incomplete anchors、unknowns、miss 方針を保持する。type/field/helper/adapter/codec/dependency や return/lower API の変更を追加しない。
### Source algorithm state identity tests
最後の term_proof_tests brace の直前に source_algorithm_state_obligation_identity_preserves_genuine_fields_and_slice、source_algorithm_state_obligation_identity_preserves_source_participants、source_algorithm_state_obligation_identity_preserves_upstream_errors_and_inputs だけを追加する。本物の with_source_algorithm_identity_inputs/source_registration_owner_inputs と、唯一の assertion をメモリ上で除いた既存 var_const_assert fixture を再利用し、positive AST/env/Core/check/VC/producer を捏造せず既存 bytes を変更しない。
新 API の前に実際の fresh check/Core/guard/raw graph/全体再生成/state handoff、state syntax/全 semantic bytes、正確な current owner、raw slice 全体を確立する。base、owner-binder 全体改名、c の後・代入の前の独立定数追加、header terminating 除去について、既存入力と記述した grammar から完全な candidate/final fingerprint を独立して固定し、新 producer 出力を使わない。identity の全6 getters、id/anchor、slice 全体、repeat/input/prior-result purity、raw incomplete/miss 境界を確認する。
Unicode trivia、実際の SourceId relocation、package/module 階層、parameter-only binder、owner、assignment/return operand 変更は本物の再構築と対応する lower 成功を先行させる。trivia/relocation は candidate 内容を保持し、表現される syntax/Core/schema-owner 入力を反映する。header 除去は semantic/triple が同じでも syntax と raw provenance/slice を変え得るため、編集や snapshot 間で slice 全体の不変性を要求しない。別 snapshot は base source だけで、実際に選ばれた既存 slice と比較する。
本物の foreign/augmented source-env pair では実際の fresh Checker 失敗を確立し、選択不在でもそのエラーを保持する。fresh check 成功後の absent id、zero-VC、元の assertion-bearing graph は実際の既存 state pipeline と比較する。本物の no-ensures two-return Core は後の formula/selection より実際の generator String を優先する。既存成功と入力を保持し、opaque check の捏造や helper 重複をせず lower owner/auth/resource 行列と到達不能 width/missing-slice の静的確認を継承する。
実際の baseline owner/syntax/Core/triple で raw candidate の独立した全体 hash、3種類の空入力拒否、repeat/purity も確認する。raw opaque 入力の変更は producer/source/proof の権限を持たない。広い algorithm、dependency、status、publication、reuse ゲートは別作業とする。

## Source algorithm state transitivity status

`project_source_algorithm_state_transitivity_status(source: &SurfaceResolvedArena, check: &SourceAlgorithmCheck<'_>, symbols: &SymbolEnv, snapshot: BuildSnapshotId, vc_id: VcId, middle: VariableId, policy: &VerifierPolicy) -> Result<(ProofStatusProjection, DependencySlice), String>` を既存 return-status 全 doccomment/function の直前に単一 inline public facade として置く。呼出側 result/decision/hash/receipt/代替 slice は受け取らない。
最初に既存 `source_algorithm_state_obligation_identity(source,check,symbols,snapshot,vc_id)` の正確な error、元 identity、raw slice 全体を保持する。成功後だけ、同じ immutable source/check.typed/env/snapshot/id、明示 middle、policy で既存 `check_source_algorithm_state_transitivity` の実 normal Kernel result/decision と error を得る。
`CandidateSourceId` は `source-algorithm-state-transitivity-v1:` と実 `result.target_vc_fingerprint().sort_bytes()` の全 byte の lowercase hex である。同一 check の selection key に限り、元 identity/currentness ではない。 各実 check から再計算し、trivia・SourceId relocation・snapshot 変更による checked target の不変性を仮定しない。empty id、実 trusted conversion 失敗、1行不足は内部 `algorithm.proof.invalid_source_state_status` とする。
実 `DischargedBuiltin` のみ同じ result の `KernelPolicyInput::from_kernel_result(&result, BuiltinDischarge)` を `from_trusted_kernel_input` に渡す。それ以外は実 decision を `ProofEvidenceCandidate::new` に渡す。実 target bytes、encoded-problem `None`、policy clone の候補1件を選択し、空 portfolio と1行 merge し、元 identity で既存 projector を呼ぶ。merge/projector error は `to_string()` を保持し、projection と元 slice 全体を atomic/pure に返す。optional compatibility、trusted used-axioms ref、witness、explanation は absent とする。
分類・受理・公開・reuse は既存 selector/projector が所有する。raw Open/Deferred/incomplete と cache miss を保持し、実 DischargedBuiltin は `DischargedBuiltinWitnessUnsupported` と不完全 reuse predicate のままである。閉じた return status と lower API/policy を保持する。currentness、完全 footprint、middle 自動探索、広い algorithm/assertion、termination 昇格、witness/Artifact/publication/cache/reuse/Hit、services/LSP、Steps6–8 は別作業とする。

### Source algorithm state status tests
最後の `term_proof_tests` brace 前に `source_algorithm_state_status_matches_genuine_projection` と `source_algorithm_state_status_preserves_upstream_errors_and_inputs` だけを追加する。実 `with_source_algorithm_identity_inputs`/`source_registration_owner_inputs` と、既存 var_const_assert fixture の唯一の assertion 行をメモリ上で除いたものを使う。新 facade 前に旧 identity/slice 全体、normal result/decision、既存 constructor/selector/merger/projector と記述した grammar から期待 projection 全体を独立に作り、実旧観測後だけ literal を固定する。 baseline candidate id は独立固定した旧 result 全体の literal と比較する。
baseline、全改名、`c` 後・代入前の独立定数、terminating header 除去、Unicode prefix trivia、実 SourceId relocation を使う。別 snapshot と development/interactive policy は baseline のみ。元の全 field、slice 全体、実 trusted class、optional metadata 不在、publication/reuse 境界、repeat/input/prior-result purity を比較し、編集・snapshot 間の identity/slice 同一性を仮定しない。
facade 前に実 foreign/augmented env、absent id、zero VC、元 assertion graph、no-ensures two-return の identity error を確立し、disabled Kernel policy または invalid middle より優先する。identity 成功後に invalid middle と disabled format の実旧 normal-check String を比較する。lower 拒否行列を複製せず、positive producer を捏造しない。

## Optional bounded source algorithm state status

`try_project_source_algorithm_state_transitivity_status(source: &SurfaceResolvedArena, check: &SourceAlgorithmCheck<'_>, symbols: &SymbolEnv, snapshot: BuildSnapshotId, vc_id: VcId, policy: &VerifierPolicy) -> Result<Option<(ProofStatusProjection, DependencySlice)>, String>` を旧 state-status の完全な doccomment 前に一つ inline で追加する。identity/slice/Core/result/decision/evidence/hash/receipt を受け取らず、全旧 API/helper byte を保つ。
最初に同じ元入力で不変の source_algorithm_state_obligation_identity を呼び、limits None/zero でも実 error、元 identity、全 raw slice を保持する。成功後だけ try_check_source_algorithm_state_transitivity(source, check.typed(), symbols, snapshot, vc_id, policy) を呼ぶ。Err は保ち、None は candidate生成/selection/merge/projection 前に Ok(None)。None で別 slice は返さず、optional 不在だけを意味し VC/依存の不在とはしない。
Some の実 result/decision に旧 state-status と同じ grammar を使う。CandidateSourceId は source-algorithm-state-transitivity-v1: と実 target_vc_fingerprint().sort_bytes() 全 byte の source_discharge_hex。source編集/SourceId/snapshot を跨ぐ同一性を仮定せず、その実 check の key を再計算する。構築不能な empty-id/trusted変換/単一row失敗は algorithm.proof.invalid_source_state_status を使い、実 upstream/merge/projector String を保つ。
実 decision.class が DischargedBuiltin の時だけ、その実 result と BuiltinDischarge origin の KernelPolicyInput::from_kernel_result から既存 trusted candidate factory を使い、それ以外は実 decision の plain candidate を使う。実 target、None encoded-problem hash、同じ policy clone の一 candidate を選び、empty portfolio と一 VcProofSelection を merge し、単一rowを元 identity に対して project する。Some(projection,不変の全元slice) を返し、選択後に旧 public status facade を呼び直したり normal pipeline を再生成・再検査しない。
class/trust/publication/reuse は既存 selection/projector 所有で、compatibility/used-axioms reference/witness/explanation は無く、raw Open/Deferred/incomplete、IncompleteUncacheable/requires-cache-miss を保ち、実 DischargedBuiltin は DischargedBuiltinWitnessUnsupported/incomplete reuse のまま。source/snapshot/filesystem currentness は caller 所有。helper/type/field/adapter/dependency/schema/hash/policy/default、complete footprint、SourceAccepted/witness/Artifact/publication/cache Hit/Driver/登録/SAME/一般finder/Steps6–8 完了を加えない。
既存 term_proof_tests 内へ source_algorithm_state_transitivity_search_status_matches_original_projection と source_algorithm_state_transitivity_search_status_preserves_errors_and_absence の二 family だけを追記し、with_source_algorithm_identity_inputs/source_registration_owner_inputs を不変で再利用する。facade Rust 前に実元identity/全slice/optional check tuple と既存candidate/selector/merge/projector・固定grammarによる独立期待projectionを得て、同一configured policyの旧明示status全tupleと比較する。元/真正owner-binder rename/独立constant、None/0/1/2/3/MAX/他座標0、実class/不在metadata/pub/reuse境界、反復/全入力・旧結果不変を扱い、旧relocation/trivia/profile matrixを継承する。真正なchain無しsourceは先にidentity成功を確認してからMAX try-check Noneを使い、identity拒否ならErrを保ち元chainの上限不足で不在を検証しproducerを緩めない。foreign/augmented-env/存在しないid/zero-VC/assertion/two-returnの実identity errorをNone/zero/disabled formatより先に保ち、identity成功後は実selected scheduling errorと候補無しNoneを比較する。bare-returnでは真正opaque checkを渡せないため下位testを継承し、構築不能factory/shape guardはsource review/既存testで扱いAccepted/checkを偽造しない。

## Source algorithm state transitivity witness draft

`source_algorithm_state_transitivity_witness_draft(source: &SurfaceResolvedArena, check: &SourceAlgorithmCheck<'_>, symbols: &SymbolEnv, snapshot: &BuildSnapshot, middle: VariableId, policy: &VerifierPolicy, witness_path: &str) -> Result<(ProofStatusProjection, DependencySlice, ProofWitnessDraft), String>` は `status.rs` の既存 state-status 全 doccomment/function の直前に置く単一 inline public producer。呼出側 VC id/result/wire/hash/receipt は受け取らず、source/snapshot currentness は呼出側の責務。

最初に `check_source_algorithm_types(source,check.typed(),symbols)` の実 String を保持し、fresh algorithm と `check.algorithm()` の一致を要求する。不一致は内部 `algorithm.proof.invalid_source_state_witness_draft`。fresh check を一度 lower し、既存 state schema で raw VC graph を生成し、実際の単一 `[vc]` を要求する。zero/multiple は同じ内部 error。実 `vc.id` で既存 state identity と元の raw slice 全体を取得する。この発見処理が identity error より先行する。

同じ fresh Core/VC から元の state handoff/v1 encode・parse/明示 `middle` による transitivity names/v2 encode・parse/Builtin scheduling/private `check_source_kernel_handoff` 一回を実行し、その wire、handoff、正常 Kernel result、decision を保持する。旧 facade 後の wire 再生成や status facade 経由の再検証は行わない。旧 encoder/parser (`algorithm.proof.parse:{error:?}`)/scheduling (`algorithm.proof.kernel_policy_rejected`)/private evidence error と順序を保持する。

実際の `DischargedBuiltin`、untainted Accepted `ProofObligation`、`AssertFalseForRefutation`、accepted hash を要求する。同じ handoff の四 component hash、parsed v2 schema、実 policy/result だけから既存 `KernelAcceptanceMetadata` の field/domain を構築する。`formula_context_hash=None` は既存 private helper が imported context を拒否する範囲のみ。accepted data/component の欠落は内部 draft error。theorem target/context/profile/family は流用しない。

候補 id は実 checked target sort bytes 全体の lowercase hex を `source-algorithm-state-transitivity-v1:` に付ける。実 Builtin guard 後だけ trusted candidate を作り、1件 select/merge して元 identity で project する。provenance は実 snapshot id・dependency ref fingerprint、producer `mizar-proof/source-algorithm-state-transitivity-witness-draft/v1`、実候補・Builtin・元 VC/slice fingerprint・policy・schema version・accepted hash を使う。payload schema は `mizar-proof/source-algorithm-state-transitivity-checked-wire`、実 v2 version、canonical required。既存 private token を同一 result/metadata から作り、元の `mizar-proof/source-algorithm-state-original-obligation` Interface 1.0 fingerprint、projection、正確な wire、path、provenance で既存 Draft を構築し、projection・元 slice 全体・未公開 draft を atomic に返す。

file/Artifact ref/committed publication/status 昇格/完全 footprint/currentness/cache Hit は得られない。generic Builtin stage reference は absent、projection の publication は `DischargedBuiltinWitnessUnsupported`、reuse は incomplete。raw VC/seed/slice は Open/Deferred/IncompleteUncacheable と cache miss を保持する。下位 API、policy、候補 grammar、旧 facade、閉じた theorem/return profile を保持する。

### Source algorithm state witness draft tests

`runner/proof_verification.rs` に `source_algorithm_state_witness_draft_matches_genuine_checked_wire_and_fields`、`source_algorithm_state_witness_draft_stages_generic_hash_without_reference`、`source_algorithm_state_witness_draft_preserves_upstream_errors_and_inputs` の実 producer 三 family だけを追加する。test-only native snapshot capture callback `with_source_algorithm_state_draft_inputs` は三 family 全てで共有する一つだけを許す。実 `SnapshotRegistry::load_snapshot`、`LoadedFrontend`、Parser/Resolver/Checker/Core と未拡張 collector を使う。

新 API の前に旧 original identity/slice 全体、実 handoff/v1 names/v2 wire、normal Kernel、policy、selection/projection、通常 metadata を独立構築する。draft の公開 getter、provenance/schema 全体、正確な wire、元 Interface fingerprint/path を比較し、既存七 field payload hash canonical JSON と末尾 LF を独立に記述して既存 Artifact hash を検証し、generic stage hash と `reference=None` を比較する。private trusted token と selected witness hash は外部では構築せず、private constructor と observable stage を確認する。

base/default・development、全 rename、独立 constant、header 除去、trivia の実 snapshot を使い、portable whole-hash literal や編集間不変性を仮定しない。実 foreign/augmented env、zero/multiple VC、assertion、two-return、bad middle、disabled policy、invalid path の先行旧 producer error と identity/name/policy/path の順序、純粋性を確認する。到達不能・authority・resource 行列は下位検査を継承し、Accepted/Complete を捏造しない。

## Optional bounded source algorithm state witness draft

`try_source_algorithm_state_transitivity_witness_draft(source: &SurfaceResolvedArena, check: &SourceAlgorithmCheck<'_>, symbols: &SymbolEnv, snapshot: &BuildSnapshot, policy: &VerifierPolicy, witness_path: &str) -> Result<Option<(ProofStatusProjection, DependencySlice, ProofWitnessDraft)>, String>` を旧明示 state-draft の完全な doccomment 前に一つ inline で追加する。middle/VC id/result/wire/hash/receipt を受け取らず、全旧 producer/helper byte と既存 family/schema/hash を保つ。
最初に旧 fresh check、algorithm association guard、fresh lowering、state schema、実単一VC発見、元identity/全raw sliceを実行し、旧errorとalgorithm.proof.invalid_source_state_witness_draftを保つ。同じgraphのstate handoffと実target/profileのv1 parseもNone/zeroを含むoptional不在より先に行う。Core/checkを差し替えずreplayをcurrentness権限にしない。
明示middle namesだけを既存selector(policy.instance_search_limits().map(|limits| limits[2]))に置換する。name無しはv2/scheduling/Kernel/metadata/candidate/projection/path検査/Draft前にOk(None)。Noneではsliceを返さず有限探索の不在だけを表しVC/依存の不在にしない。literal None/zero/MAXと他座標を保ち、default/ground・premise生成/untrusted SAT workを加えない。
name有りは旧same-call flowを厳密に保つ。同じhandoff/contextで実named v2 wireをencode/parseし、旧Builtin scheduling、private normal Kernel一回の後、そのwire/result/input/decision/parsed versionをmetadata/Draftまで保持する。Try69/70や旧public draftを呼びSome後にwire/checkを再生成しない。実DischargedBuiltin/Accepted/untainted ProofObligation/refutation polarity/accepted hash存在を要求し、旧scheduling/parser/guard errorを保つ。
同じhandoff component/policy/checker/parsed version/canonical target/実accepted hashから通常metadataを作る。formula_context_hash Noneの根拠は不変private helperのimported/非対応context拒否のみ。旧実target candidate grammar/trusted factory/select/merge/projectを元identityに対して行い、snapshot/dependency/policy provenanceとproducer/payload/元obligation familyを保つ。その実input+metadataからcrate-private trusted metadataを作り、既存ProofWitnessDraft::newへ厳密な検査済wireを渡して旧projection/slice/draft全tripleをSomeで返す。
Draft::newのclass/Interface/projection/provenance、canonical bytes、late path、selected hash検証順を保つ。正当なmissはdisabled format+bad pathでもNone、names有りはbad pathより先に旧scheduling拒否を保つ。proof-witnesses/childの旧規則/Stringを使い、early path check/writer/FILE/ref/commit/generic token constructorを加えない。
raw Open/Deferred/incomplete/IncompleteUncacheable/MISS、不在optional reuse data、DischargedBuiltinWitnessUnsupportedを保つ。generic stageはBuiltin draftをhash化してもArtifact reference candidate無し、theorem-FILE stagingとBuiltin publish拒否は維持する。source/snapshot/filesystem currentnessはcaller所有。helper/type/field/adapter/dependency/profile/default/schema/hash、publication/cache Hit/Driver/登録/SAME/一般finder/Steps6–8完了を加えない。
既存term_proof_testsへsource_algorithm_state_transitivity_search_draft_matches_checked_wireとsource_algorithm_state_transitivity_search_draft_preserves_errors_and_absenceの二familyだけを追記し、不変native Disk with_source_algorithm_state_draft_inputsを使う。facade Rust前に同一configured policyの旧全triple、実元identity/全slice、selector==明示name、実named wire、通常metadata/provenance/7-key canonical hash+LFの小さな独立基準を作り、旧全public-Kernel/context/staging matrixを継承する。元/真正rename/独立constant、None/0/1/2/3/MAX/他座標0、反復/不変/raw/pub/reuse境界を確認する。native helperのchain無しは単一VC/identity/handoff/v1成功を先に示してからMAX missを使い、実errorならproducerを広げず保つ。foreign/augmented/zero-multi/assertion-singleton/two-returnの実discovery/identity errorをNone/zero/disabled format/bad pathより先に保ち、その後の実selected scheduling/path errorと不在を比較する。bare-return/構築不能token guardは継承しsnapshot/check/Accepted/wire偽造や新helperを作らない。

## Optional bounded source algorithm state witness file

`try_source_algorithm_state_transitivity_witness_file_candidate(source: &SurfaceResolvedArena, check: &SourceAlgorithmCheck<'_>, symbols: &SymbolEnv, snapshot: &BuildSnapshot, policy: &VerifierPolicy, witness_path: &str) -> Result<Option<((ProofStatusProjection, DependencySlice, ProofWitnessDraft), CanonicalJson, ProofWitnessRef)>, String>` を完全なoptional state-draft doccomment前に一つinline追加する。供給Draft/result/wire/hash/receiptを受け取らず、旧body/helper/exportを保つ。
最初に不変try_source_algorithm_state_transitivity_witness_draftを同一引数で一回呼ぶ。実Errを保ち、NoneはFILE/hash/reference処理前に返す。Someの実projection/全raw slice/Draftの全tripleをmoveで保持し、実getterを借用するだけでsource/Kernel再検査やwire/identity再生成をしない。
同じ実Draftから[状態FILEと参照](./witness_store.md#source-algorithm-state-witness-file)を直接作り、元identity/実path/全metadata/全検査済bytesを保つ。不変builtin_proof_witness_ref_jsonで参照を検証し下位errorをStringで保つ。Some((元全triple,file,reference))を純粋かつ原子的に返し、generic七key hash/profileとprojection/selected hashを保つ。
I/O、staging、theorem profile拡張、enclosing Artifact、committed token/publicationを加えない。既存generic Artifact transport/ref3は未公開値を扱えるが、theorem FILE reader/stagerとBuiltin publish拒否を保つ。source/snapshot/filesystem関連付け/currentnessはcaller所有。raw Open/Deferred/incomplete/IncompleteUncacheable/MISS、不在optional reuse data、DischargedBuiltinWitnessUnsupportedを保持する。helper/type/field/adapter/dependency/default/policy、cache Hit/Driver/登録/SAME/一般finder/Steps6–8完了を加えない。
最終term_proof_tests brace前へsource_algorithm_state_witness_file_matches_genuine_transportとsource_algorithm_state_witness_file_preserves_absence_and_errorsだけを追記し、不変native Disk with_source_algorithm_state_draft_inputsを再利用する。facade Rust前に実Try71全tripleから全八FILE field/全metadata/独自全体hash/ref3を独立構築し、Builtin encode/read roundtripと実Artifact canonical write/readの全bytes+LF/digestを示す。真正base/rename/独立constant、反復/入力不変と実raw/publication/reuse/generic-stage-refNoneを確認し、state FILEへの実theorem reader/stager拒否を保つ。
最終の元triple/file/reference全体を独立基準と比較する。None/zero/bounded/MAX/chain無しはFILE/ref無しを保ち、disabled format+bad pathも含める。代表的実source/discovery/identity errorとselected scheduling/path errorをTry71で先に取得し、複合error順の一例も保つ。71の全source/Kernel/metadata/boundsとArtifact malformed-codec/I/O matrixを継承し、check/snapshot/Accepted/committed token偽造や注入seamを加えない。source検証はproducer所有のままで、構造codec/transportをacceptance/publication権限にしない。

## Source theorem reflexivity original graph
`check_source_theorem_reflexivity_with_original_graph(source: &SurfaceResolvedArena, check: &SourceTheoremCheck<'_>, symbols: &SymbolEnv, snapshot: BuildSnapshotId, vc_id: VcId, policy: &VerifierPolicy) -> Result<(mizar_core::core_ir::CoreIr, mizar_vc::vc_ir::VcSet, KernelCheckResult, PolicyDecision), String>` は同じ実新規[検証pipeline](#source-theorem-reflexivity-check)の元データを公開する。旧互換facadeのdoccomment全体の直前へinline追加し、caller Core/VC/result/hash/decision/flagやtype/field/helper/holder/alias/export/dependency/fileを加えない。
既存private check_source_theorem_reflexivity_payloadのtuple末尾へ、既にownedな実CoreIr/VcSetを追加し `(KernelCheckResult, PolicyDecision, VcKernelEvidenceHandoff, Vec<u8>, Option<KernelAcceptanceMetadata>, CoreIr, VcSet)` とする。旧直接caller5箇所は新しい末尾2値だけを破棄し、公開result/error/wire/metadataと他のbody bytesを保持する。private include_metadata flagと局所type-complexity理由を保持し、いずれの分岐にもsource/policy/Kernel作業を加えない。fresh checkから旧tuple返却までpipelineをそのまま保ち、再replay/lower/generation/check、状態変更、error順変更をしない。
新facadeは同じ6つの不変inputとinclude_metadata=falseでprivate producerを1回呼び、既存handoff/wire/metadataだけを破棄して実ownedCore/VcSet/Kernel result/policy decisionを返す。handoff/検証が消費した正確な元graphであり、後の再構築やdischarged代替ではない。Proof所有source-theorem-local-v1/vc-v1とprofile/ATP names/schema2 parse/Kernel scheduling/check/evaluatorを保持する。データ公開からDriver default、policy再解釈、schema変更、hashだけのtarget関連付けを認めない。
同呼出しの実Kernel結果がAcceptedでも、元Core proof/seed/VcsのPendingAutomaticProof/Active/Openを保持する。source/snapshot/filesystem現在性seal、広域profile、新acceptance mode、status昇格、metadata生成、witness/publication/Artifact/cache/reuse/context完全性を与えない。後続consumerはphysical/source contextを結び実graph全体を比較し、target/handoff hashだけを代用しない。従来facadeは同じ結果の互換projectionを保つ。
source_theorem_reflexivity_original_graph_matches_genuine_checkとsource_theorem_reflexivity_original_graph_preserves_errorsだけを既存crates/mizar-test/src/runner/proof_verification.rsの最終term_proof_tests brace直前へ追加する。source_registration_owner_inputs/with_source_theorem_checkと旧import/helperを保持しlocal importを使う。新呼出し前に既存owner-local schema labelによる実lower_source_theorem_skeletons/generate_source_theorem_vcs、および旧互換result/decisionを独立に得る。返却Core/VcSet/result/decision全体、実source/module/caller snapshot/対象id/schema stamp、非空元Open VC/Pending proof/Active seed対応、成立する実Kernel Accepted/ProofObligation/taintなし/DischargedBuiltinを比較する。compact binder/triviaまたはsource-ID/module variantと既存明示policy/snapshotで反復しcross-edit hash安定を推定しない。
source/env/check/policy/snapshot/idと先行実出力を保持する。代表的対象欠落/disabled policy/構築可能な未対応source/別source/envのerrorは旧互換errorを先に得て比較し、複合error順の1例も含め全新APIを実行する。既存Source/Kernel/name/metadata/profile/policy matrixと旧facade回帰を再利用しpipeline複製やAccepted/Rejected捏造をしない。inline cfg(test)追加はproductionでなくtestと数え、2追加familyと許可status.rs tuple範囲外の全bytesを保持する。

## Source theorem reflexivity same-result composition
`check_source_theorem_reflexivity_with_status(source: &SurfaceResolvedArena, check: &SourceTheoremCheck<'_>, symbols: &SymbolEnv, snapshot: BuildSnapshotId, vc_id: VcId, policy: &VerifierPolicy) -> Result<(CoreIr, VcSet, KernelCheckResult, PolicyDecision, ProofStatusProjection, DependencySlice), String>` は既存の所有値を返す。新しい意味モデルやcaller作成の受理は認めない。
[trusted-status](#source-theorem-reflexivity-status-with-used-axioms)の本体を移す。元identity/full sliceを最初に生成し、明示BuiltinDischarge originの後、include_metadata=falseでprivate payloadを一度だけ評価し、実際の元Core/VC/result/decisionを保持する。消費型private selectorにはdecisionだけcloneし、同じ実resultと元identityからtrusted used_axiomsとprojectionを導出する。既存guardと上流/internal String errorの順序・内容を維持し、六つの所有値を一括返却する。旧trusted-status facadeはこの合成を一度呼びprojection/sliceだけ返し、他facadeは変更しない。
元graphはPending/Active/Open、元slice全体はincomplete/MISSを維持する。statusはDischargedBuiltin、実trusted reference/hash、既存witness-publication gapを保持する。metadata/wire/witness/publication、currentness、service binding、通常candidate guard、広いprofileの権限を拡張せず、移譲可能なcurrentness tokenも提供しない。
既存reflexivity test moduleへ`source_theorem_reflexivity_same_result_matches_genuine_producers`と`source_theorem_reflexivity_same_result_preserves_identity_first_errors`を追加する。既存producer全graph/resultと独立identity/selection/merge/project/trusted-ref oracle、入力/過去結果の不変性、実source/policy/snapshot変種、identity-first拒否を検証する。下位profile/Kernel拒否matrixを再利用し、合成受理や新helperを加えない。

## Source theorem candidate check
`check_source_theorem_candidate` の公開7引数/7値tupleは[英語の同節](../en/status.md#source-theorem-candidate-check)と同じ。既存original-graph facadeのdoccomment全体直前へinline追加し、旧function/import/helperを保持する。既にownedな元Core/VC・whole discharge・実encoded/candidate pair・実Kernel結果/policy decisionをmoveで返す。後続のphysical parent全体照合用であり、holder/alias/field/helperや追加lower/check、重複wire/handoff返却を加えない。
最初に実source/check/symbolsで通常check_theorem_skeletons(None)を実行しStringを保持、owners全体一致後に実fresh Coreをlower(None)する。caller snapshot/明示schema参照で元VCを生成、明示policyで実try_discharge(Display error保持)、同じ入力でATP46を1回呼ぶ。上流errorがpolicy拒否に先行し、旧Builtin checker/固定schemaへ迂回しない。
実非空FormulaSubstitutionBytesとcandidate/encodedのtarget・input/provenance hash・labels・symbols全体から照合boolを導出する。結果より前にAtpFormulaSubstitution originを選び、現policyの通常UncheckedFormulaSubstitution schedulingをKernel前に通す。Builtin-only/空formatは拒否し、旧Builtin経路の独立permission/classを維持する。
許可後、同じCore/元VC/id/whole discharge/明示policyから独立にVC79 handoffを作り、その実target/profileと通常v1 parse context・Reject/Marker・明示schema2で正確なcandidate wireをparseする。変更しないprivate check_source_kernel_handoffにfull context/producer ref・imported拒否・通常ProofObligation/既定policy/limitsを委ね、registration.proof.context prefixを保持する。先に選んだATP originで実結果を評価し、そのまま返す。Accepted/classを強制しない。
固有errorはtheorem.candidate.proof.invalid_source_evidence、kernel_policy_rejected、parse:{error:?}（後二者にも同じtheorem.candidate.proof prefix）。他の下位errorと順序を保持。元PendingAutomaticProof/Active/Openとprocessed NeedsAtpはAccepted後も不変。whole graph/pair照合が必要で、origin/currentness/publication receiptではない。fresh Proof/future KernelCheck所有、AtpSolveは未信頼pairのみ。status/witness/metadata/selection/Artifact/cache/finder探索制限/general profile/Driver serviceは対象外。
既存term_proof_tests末尾に英語節指定2familyのみ追加しnative helperを保持、SourceIdはparse前に実割当する。新API前に旧実producerからfresh check/Core/明示schema VC/discharge/ATP46/VC79/v2 parse/full context/通常Kernel/evaluator baselineを構築、返却7値全体・source/module/snapshot/schema/id/seed・processed target・実untainted ProofObligation/KernelVerified・元/processed status・入力と過去出力純粋性を比較する。
実owner/alpha/trivia/SourceId/package/dotted module/snapshot/schema/policy variantと両formatをcompactに検証する。FormulaSubstitution-onlyとBuiltin-only/空format、および旧Builtin facadeの逆permissionを必須controlとしdefault/releaseも確認する。実下位errorを先に得てabsent/profile/format/source/foreign env/checkと複合順序を比較。旧Open/Builtin結果と新processed結果の全体一致を仮定せず、下位malformed/parser行列は継承しinjected seamや架空Accepted/Rejectedを加えない。

## Source theorem candidate selection
select_source_theorem_candidateは英語同節と同じ公開7引数を取り、既存7値CoreIr/VcSet/DischargeOutput/EncodedBackendProblem/BackendCandidateEvidence/KernelCheckResult/PolicyDecisionにProofSelectionを加えた8値Resultをmoveで返す。fresh candidate checker後、旧original-graph facadeの完全doccomment直前へinline追加する。正当なtype_complexity expectation1個だけ許し、holder/type/alias/field/helper/export/dependency/module/追加check・lowering・handoff・wireを作らず全旧byteを維持する。
AtpFormulaSubstitution originを先に選び、既存check_source_theorem_candidateを全引数そのままで最初に1回呼び、元String/順序を保持する。同呼出の実candidate_idをCandidateSourceId::newへ渡しto_stringでerrorを転送。実decision.classがKernelVerifiedだけ実KernelPolicyInput(result,先のorigin)から既存trusted factoryを使い、Noneはtheorem.candidate.proof.invalid_source_selection。それ以外は実decision.cloneの通常untrusted candidate。返却decisionは元値のままでclass固定/Builtin付替えをしない。
実candidate.provenance_hashだけ付け、実result.target.sort_bytes、実encoded.input_hashと指定VerifierPolicy cloneを持つ既存ProofEvidenceSet/1実candidateからselect_winnerを呼ぶ。fresh checkerがencoded/candidate/処理targetの完全結合を所有する。決定的順序/信頼hash・polarity/reject/reuse metadataは既存selectionの所有であり、新grammar/選択規則/default/priority/deterministic-discharge/witness hashを加えない。同呼出7実値とselectionを返し、hashだけの全親代替/origin-currentness-publication-config receiptにしない。
元Core proof/seed/VCはPendingAutomaticProof/Active/Open、処理VCはNeedsAtpのまま。選択DATAはsource status/checked witness metadata/commit/Artifact/cache reuse/一般backend-profile-proof統合を与えない。Driver service/phase/output型を登録せずDriver103の同dual-mode gate全byteを保持し、架空STEP6C creditを主張しない。将来の実登録は同gate拡張が必要で、明示source identity/statusとsame-call checked-wire witness metadataは別前提。
既存runner/proof_verification.rsの最終term_proof_tests brace直前へsource_theorem_candidate_selection_matches_fresh_pipelineとsource_theorem_candidate_selection_preserves_errorsだけを追加。既存source_registration_owner_inputs/with_source_theorem_checkを変えずlocal importsを使う。新API前に実旧checker7値と独立KernelPolicyInput/実id-provenance-encoded hash/trusted factory/既存selector baselineを作り8値全体、選択id/class/policyfp/encoded/accepted hash-polarity/provenance/witness hashなし・実ProofWitnessPublication::NotApplicable/元処理状態/入力旧結果不変を比較する。
真正FOF/Tptp・SMT/SmtLibと明示schema/D/full profile/policy、binder/trivia/rename/SourceId/module/snapshot/schema/未使用keyを小行列で使い、無根拠な全pair不変や重複cross productを避ける。非対応profile/format/不存在target/無効Builtin-only policy/source/構築可能なforeignと1個の複合優先errorを実旧checkerで先に校正し同じStringを要求する。下位matrixを継承し、到達不能reject/trusted-Noneはdataflow reviewとして架空結果やinjection seamを作らない。公開拒否の主張だけを目的にlegacy/default obligation identityのstatus projectionを構成しない。

## Source theorem obligation identity with explicit schemas
source_theorem_obligation_identity_with_schemas(source,check,symbols,snapshot,vc_id,schemas:(&GenerationSchemaVersion,&VcSchemaVersion))->Result<(ProofObligationIdentity,DependencySlice),String>を旧original-theorem identity完全doccomment直前へinline1関数追加する。旧source/import/helper/function/testと固定source-theorem-local-v1/vc-v1 profile、全Driver103/104 byteを保持する。helper/type/holder/alias/field/export/module/dependency/file/default schema-id/旧hash書換えを増やさない。
最初に指定source/checkのtyped_ast/scope/symbols/labels/resolved labels/Noneで通常fresh Checkerを呼び元Stringを保持し、borrowed owners不一致は既存theorem.proof.invalid_source_identity。FRESH checkのlower(None)→実seed context/goal roots→実Core/formula payload→指定EXACT generation/VC schemaとsnapshotで原VC生成→実selected canonical components→ORIGINAL graph/discharge_output:Noneで依存sliceの順にinlineする。元String/to_stringと全selected sliceを保持し欠損は既存theorem.proof.invalid_source_canonical_inputs。旧固定schema facadeや生成済containerの付替えを使わない。
canonical/slice成功後だけ既存source_theorem_syntax_payloads_from_arenaを呼び、[元 obligation identity](#source-theorem-original-obligation-identity) の選択owner/syntax結合検証を完全なowner/syntax件数一致と同invalid_source_identityで使う。旧七つのSTRING CanonicalJson owner field package_id/module_path/namespace/spelling/role/status/visibilityと実module namespace/visibility、LF付き既存canonical_json_bytesをそのまま使う。SourceId/dense id/FQN/contribution/site/range/provenanceはassociationだけでowner contentへ加えない。同source syntaxをborrowしたまま実owner bytes/canonical tripleを既存VC candidate anchor hashへ渡す。
既存source-theorem-candidate-anchor-v1:表現/source_discharge_hex/ObligationAnchor/errorを維持。旧五つのSTRING obligation field anchor/VC/goal/context/sliceのfingerprintを実原producerから作り、SAME Interface/mizar-proof/source-theorem-original-obligation/Schema1.0/除外pathなしdomainと既存ProofObligationIdentity constructorで全identity/sliceを返す。新encoding/domain/normalization/hash実装/広いsupport validatorを作らない。
空/Unicode/control stampも既存lower入力として有効。旧EXACT stampではlegacy identity/slice全体と等しく、異stampは原VCを実際に再生成して既存canonical componentsへ参加する。fresh Checker/Core/formula/generator/原handoff/canonical/slice errorはsyntax-owner処理より前。元PendingAutomaticProof/Active/Openと保守的不完全unknown/cache-miss sliceを保持し、処理NeedsAtp graphやKernel/encoded targetで原identityを代用しない。
source association DATAだけでsource-snapshot-file currentness/status/受理/witness metadata-hash/Artifact/cache/一般backend-profile/complete footprint権限を与えない。ORIGINAL identityにpolicy/D/encoding/KernelResult/Selectionや証明検査を追加しない。将来statusは同capture実schemaとfresh選択/実Kernel結合を使い、原canonical targetと処理ATP targetを区別する。Driver登録/出力/service/gateを変えず架空STEP6C creditを与えない。
既存runner/proof_verification.rs最終term_proof_tests brace直前にsource_theorem_obligation_identity_schemas_match_original_producersとpreserve_errorsだけ追記し、既存owner inputs/check helperとlocal importを使う。新API前に独立fresh source/Core/roots/formula/指定schema原VC/canonical triple/None collector全sliceと旧七owner・五obligation object/public anchor-domain baselineを作る。identity全getters/id/anchor/hashと全slice/entries/unknown/kind/status/completeness/hash/cache miss、元状態/入力過去結果設定不変を比較する。
旧EXACT stamp whole legacy一致と現Driver/特殊空control stamp、owner/module/package/SourceId/snapshot/binder/triviaを小行列で実producer校正し、hash付替えやsnapshot/sliceの普遍安定を仮定しない。error familyは実fresh Checker/下位canonical-slice/syntax-ownerを先に校正して不存在id/構築可能foreign env-check/recovered/unsupportedと複合優先1例を比較し、旧matrixを継承。架空private/Lemma/owner/Core/map/Accepted/Hit/Complete/完全footprint、重複cross product、新hash実装は禁止。

## Source theorem candidate internal status
project_source_theorem_candidate_status(source,check,symbols,snapshot,vc_id,encoding:(&Gen,&VC,LogicProfile,ConcreteFormat),policies:(&DischargePolicy,&VerifierPolicy))->Result<(ProofStatusProjection,DependencySlice),String>を旧Builtin theorem status完全doccomment直前へinline1関数追加。旧source/import/helper/API/testとDriver103/104 source/gate byteを保持。basic/used専用の重複entry/private flag/type/holder/alias/field/helper/export/dependency/module/file/defaultや独自選択policy-status規則/追加証明検査を作らない。
FIRSTで64identityを同source/check/env/snapshot/idとEXACT borrowed schema refsで呼び、元errorをcandidate-policyより先に保持する。AtpFormulaSubstitution originを先に選び、63selectionを同全context/current設定policyで1回呼び同呼出の実Kernel結果/selectionを保持。62再実行/旧Builtin checker・固定identity流用はしない。原canonical identityと処理ATP/Kernel targetは異なるfamilyで、同immutable source実schemaが結合を所有しhash一致を強制しない。
実vc_id/selectionのVcProofSelection1個をmerge_artifact_proof_selectionsのFIRST Portfolio引数へ渡しBuiltin側は空。merge errorはto_string、既存array conversionのsingleton以外だけtheorem.candidate.proof.invalid_source_status。実merged result/currentVerifierPolicy clone/実原identityで既存projection inputを作り、caller任意identity/selection/result flagや別targetにしない。
ONE条件付き実used-axiom参照を出力契約とする。実merged selected_classがKernelVerifiedのときだけ同63結果/prior ATP originから既存TrustedUsedAxiomsRef::from_kernel_resultを呼びto_string転送、with_trusted_used_axiomsを付ける。他実classは参照なしで通常generic投影し、拒否/固定classにしない。import不在/backend list/status flagから空を推論しない。現在の真正空参照Some(count0/hash)とNoneは異なりreuse hash契約に含まれるが2つ目のAPI/flagは作らない。
既存project_statusを1回呼びto_stringと全projection/全原sliceを返す。policyfp/信頼class・availability/accepted evidence hashは既存generic ownerが検証。dependency compatibility/explanation/witness hashを作らない。真正KernelVerifiedは内部Acceptedでも元PendingAutomaticProof/Active/Open・処理NeedsAtpと不完全unknown/cache-miss sliceを維持しraw状態/complete footprintに変えない。
選択witness hashなし/NotApplicableのままで、generic ArtifactはMissingKernelVerifiedWitness外部gap、accepted_witness_obligation_id Noneを維持。実used AXはwitness/currentness/config-origin/Artifact/cache receiptではない。source/ModuleSummary/export昇格、witness metadata-wire-stage-file-ref-token/manifest commit/Driver service-phase-storage/一般backend-profile/STEP6C closureは含めない。将来Driver statusは同capture実schemaと実Kernel結合が必要で、純DATA投影はそのreceiptではない。
既存runner最終term_proof_tests brace直前にsource_theorem_candidate_status_matches_existing_projectionとpreserves_errorsだけ追加し、owner/check helperは変更しない。新API前に実64 identity/全sliceと実63全8値、独立Portfolio merge/同結果priorATP trustedRef/既存generic投影baselineを確立。全projection-sliceと実identity-policy-class-selection-provenance-evidence-polarity-usedAXのcount/hash/reuse metadata、raw状態・入力不変/No witness/公開gap/原保守sliceを比較。encoded input hash結合は実63選択baselineで検査し、ProofStatusProjection/StatusReuseMetadataに存在しないencoded_problem_hash fieldは追加・保持を主張しない。
真正FOF/Tptp・SMT/SmtLib/現特殊空control schema/代表source-owner-binder-module-SourceId-snapshot-policy-Dを小行列とし、63-64重複cross product/hash普遍安定を仮定しない。identity64 absent/foreign/recovered/unsupported errorを先、identity成功後の63 profile-format/disabled/Builtin-only errorを校正し複合優先1例。generic reject/非信頼・trustedRef不一致/private singleton不可到達は既存matrix/dataflow継承で、架空source Accepted/Rejected/identity-selection-参照injectionや下位parser-Kernel matrixを作らない。

## Source theorem candidate acceptance metadata
check_source_theorem_candidate_metadataは既存63と同じ公開7引数を取り、CoreIr/原VcSet/D/Encoded/Candidate/KernelResult/Decision/SelectionのSAME実8値とOption<KernelAcceptanceMetadata>の9値Resultをmoveで返す。既存63後、旧original-graph facadeの完全doccomment直前へinline1関数追加。実candidateが検査wireを所有するため重複Vec/type/holder/alias/field/helper/private flag/export/dependency/module/fileや旧API変更はなく、正当なtype_complexity expectation1個だけ許容。全旧source/import/helper/API/test/Driver103104 byteを保持する。
AtpFormulaSubstitution originを先に選び、63を全指定引数そのままでFIRSTに1回呼び元errorをmetadata処理より先に保持する。63内の62は同candidateのFormulaSubstitutionBytesをborrowして通常parse/Kernel検査しSAME candidateを変更せず返す。62/Kernel再検査/wire再encode/facadeからの別source-Core-VC-D producer直接呼出し/candidate再構築/Builtin検査/caller結果flagからの信頼metadata生成をしない。
実decisionとselection両方KernelVerified、実結果Accepted/untainted/ProofObligationとpriorATP KernelPolicyInputのAssertFalseForRefutation polarityだけmetadata対象。他実結果は8値+Noneで再構築なしを返しclass固定/真正rejectのerror化をしない。実accepted_evidence_hashとlocal component hashesが揃うと既存[通常ATP metadata map](#source-candidate-metadata)のSomeを作り、欠損はNoneでdigestを捏造しない。
対象結果では返却candidateのEXACT FormulaSubstitutionBytesだけをborrowし他payloadはtheorem.candidate.proof.invalid_source_metadata。同実Core/原VC/D/id/指定Dpolicyから処理handoffを既存関数で再構築し、実target/profileを通常v1 parse contextへ渡しReject/Markerを既存通り対応、他は同invalid metadata。schema2を明示許可してEXACT wireを通常parseする。handoff下位Stringを保持しparseはtheorem.candidate.metadata.parse:{error:?}。handoff owner内部の通常discharge replay認証は維持し、本facadeで直接dischargeを追加・認証回避しない。再parseは構造/version読取で受理検査ではなく、Kernel/check_source_kernel_handoff/source再構築を呼ばない。
既存通常metadata map/family/versionを使う。実4 component hashをInterface mizar-vc/local-evidence-component/{profile,formula,substitutions,provenance}v1.0、実currentVerifier ownerfp/設定policy schema、configured checker schema、実parsed evidence schema、処理handoff canonical target、None imported formula context、同結果accepted evidence hashで埋める。default/binary認証/新hashgrammarは作らない。
componentはcanonical-v1でv2 section7 equality namesを意図的に含まずwhole-wire hashではない。既存所有candidateに実fullwire/namesを保持し将来witnessで全payloadを結合する。formula_context_hash Noneは既存62のimported context拒否範囲でありlocal context不在ではない。実処理context_identity_hash/entriesは別で将来witnessに必要。原64identityとmetadata処理targetを同一視しない。
Some metadataは既存public structural Artifact recordだけでtrusted witness token/source-currentness-config receipt/selected witness hash/stage-ref-file-commit/Artifact/cache/一般profile権限ではない。元Pending/Active/Open・処理NeedsAtp/選択NoWitness-NotApplicableを維持し、status65/公開guard/SourceExport/Driver phase-service-output-storage/STEP6Cを変えない。2度目Kernel/private include flag/helper/重複basic APIも不要。
既存runner最終term_proof_tests brace直前へsource_theorem_candidate_metadata_matches_checked_pipelineとpreserves_errorsだけ追加。新API前に実63全8値/exactwire/実処理handoff/通常parse実schema-target-profile/実component・KernelPolicyInput acceptedhash-polarityから独立既存map metadataを作る。全9値/Some全field-family-version/candidate id-provenance-label-symbol-encoded/fullwire-v2names/schema2/local context対Noneimported/元状態・入力過去出力不変/NoWitness公開guardを比較する。
真正2formatと現特殊空control schema/source-owner-binder-SourceId-module-snapshot-D-policyを小行列で実producer校正し、fieldやformatの普遍不変・重複crossproductを避ける。不存在foreignunsupported source/profile-format/disabledBuiltin-only errorを実63でFIRST校正し複合優先1例。現在のfactoryで到達不能なnonacceptedNone/後段parse-handoff-component失敗はdataflow reviewとし、candidate-result-handoff-meta injection/架空KernelRejectAccepted/AST root SourceId変更/transmute/test hookを作らない。独立CODEは63一度/追加Kernelや直接source-producer呼出しなしを検査する。

## Source theorem candidate internal witness draft
`source_theorem_candidate_witness_draft` は source/check/env、`&BuildSnapshot`、VC id、実際の generation/VC schema と ATP profile/format、D/verifier policy、witness path を受け、既存 `(ProofStatusProjection, DependencySlice, ProofWitnessDraft)` を返す単一の追加 API。既存 reflexivity draft の完全な doccomment の前に置き、旧ソース・import・helper・API・テストおよび Driver103104/SAME gate は不変。型・field・helper・公開 accessor・別 witness 文法を追加しない。既存所有者の8引数に対する理由付き too_many_arguments expectation 一つは許可する。
最初に64で同じ source/check/env/snapshot.id/id/実際 schema の元 identity と全 slice を取得し、そのエラーを保持する。AtpFormulaSubstitution を66より先に選び、66を同じ引数で一回だけ呼ぶ。実際 decision/selection が共に KernelVerified かつ実際 metadata が Some の場合だけ進み、その他は `theorem.candidate.proof.invalid_source_witness_draft`。66エラーを保持し、65・二回目 Kernel・直接の source/Core/VC/D/ATP 生成や追加 handoff 再構築を行わない。
同じ実際 selection を Portfolio FIRST の singleton merge に渡し、singleton を確認する。同じ実際 result/prior origin から本物 TrustedUsedAxiomsRef を得て、元64 identity/現在 verifier と既存 project_status を使う。空でも実在する参照/count0/hash を None と区別し、全元 slice を返す。merge/factory/projection の既存 to_string エラーを保持し、元 identity と処理後 Kernel/metadata target を等置しない。
既存 ProofWitnessProvenance に snapshot.id.fingerprint、producer `mizar-proof/source-theorem-candidate-witness-draft/v1`、実際 candidate id/origin、元 projection VC/slice、snapshot.dependency_artifact_fingerprint、実際 verifier fingerprint/metadata checker/evidence version を渡す。実際 accepted_result_hash と同じ used-axiom 参照を付け、advisory backend は None。与えられた snapshot/dependency/toolchain/config は metadata であり source membership・設定由来・実行 binary・物理 currentness の認証ではない。
既存 canonical-required payload schema `mizar-proof/source-theorem-candidate-checked-wire` と実際 evidence version を使い、同じ result/origin/metadata から通常の crate-private trusted factory を呼ぶ。同じ candidate の FormulaSubstitutionBytes を借用し、不一致は上記独自エラー。消費 accessor が無いため正確な全 bytes を一回 clone して通常 Draft に渡す。元 projection id/anchor と Interface `mizar-proof/source-theorem-original-obligation`1.0/元 fingerprint、projection/trusted metadata/schema/path/provenance を保持し、通常 path 検証とエラーを変更しない。
既存 seven-key payload_hash_value/stage hash は元 fingerprint・全 wire（v2 section7 names を含む）・accepted evidence・schema・verifier を既存 witness-payload/v1 で束縛する。v1 component hash は v2 names を含まない。別 raw-string hash 文法や localContextIdentityHash field は追加しない。metadata の imported context None は local context 不在ではなく、元 identity の元 context と処理後 target は別。独立して保存された処理後 context/currentness receipt を主張しない。
通常 stage はこの本物 KernelVerified draft から未公開 Ref2 candidate を作れるが、実 Artifact stage/file/manifest commit・opaque Proof committed reachability を意味しない。返す projection は MissingKernelVerifiedWitness/no accepted-witness-id/no selected witness hash、元 Pending/Active/Open・処理後 NeedsAtp・不完全 slice/cache miss のまま。source export/Artifact/cache 許可/token mint/Driver 登録/全STEP6C完了は無く、将来の実登録は同じ dual-mode five-edit gate を同時拡張する。
最終 term_proof_tests brace 前に二つの family `source_theorem_candidate_witness_draft_matches_checked_inputs` / `source_theorem_candidate_witness_draft_preserves_errors` のみ追加する。既存 helper と通常 SnapshotRegistry capture を使い、parse 前に正しい source id を設定する。新API前に実64/全slice・実66全9・同じ result の参照・Portfolio-first/generic projection・期待 provenance/schema/既存 seven-key JSON/hash を独立生成する。projection/slice 全体と全 draft getter/metadata/全wire/実参照、元/処理後 target、local/imported/v2names/raw状態/purity/no-witness および通常 stage の独立期待 Ref2/hash/writer を検証する。
小さい実 FOF/Tptp・SMT/SmtLib、実/特殊 schema、source/snapshot/dependency metadata/D/verifier/path 変種を実 producer baseline で検証し、全 field の普遍的 hash 不変性や下位 cross-product を仮定しない。v2 names の全wire hash input を確認し、byte感度 control は generic hash データだけとする。エラーは64FIRST→66→独自/通常 path の順を実 baseline と一つの lower-before-invalid-path で確認する。本物の成功 draft の後に既存公開 InvalidWitnessPath 値と不変 private validator の dataflow を path oracle とし、下位 Draft 再構築のため candidate trusted factory を公開しない。private trusted factory/deep matrix は継承する。偽 Accepted/Rejected/Hit/Complete・注入・test hook は禁止し、used-axiom 参照を projection と provenance の両方で照合する。

## Source theorem candidate witness file
`source_theorem_candidate_witness_file_candidate` は67と同じ8引数で既存 `((ProofStatusProjection, DependencySlice, ProofWitnessDraft), CanonicalJson, ProofWitnessRef)` を返す単一の追加 inline API。既存 Builtin file producer の完全な doccomment 前に置く。理由付き too_many_arguments/type_complexity expectation は許可するが helper/type/field/alias/accessor/新sourcefile/依存/flag は増やさない。旧 status.rs/API/test/Driver103104/SAME gate は全 byte 不変、witness_store の既存 reader/stager profile 分岐だけ拡張する。
最初に同じ source/check/env/snapshot/id/実 GenVC/profile/format/D/verifier/path で67を一回呼び、実 triple 全体を保持して64FIRST/66/pathを含むエラーを伝播する。追加 proof/Kernel/source生成/handoff、偽 Accepted/token、Builtin 改名は禁止。同じ Draft getter から既存10 field metadata map と[既存8 key file文法](./witness_store.md#source-theorem-witness-file)を使い、実 schema/全wire/元id/fingerprint/metadata をそのまま記録する。hex は v2 section7 names を含む全 bytes。再encode/置換/別 STRING/composite/seven-key hash 文法は作らない。
既存 SOURCE_THEOREM_WITNESS_FILE_SCHEMA_FAMILY Artifact1.0/除外なしで全 FILE を hash する。元 id/fingerprint/path、typed FILEhash、実 metadata の通常 Ref2.0 KernelVerified/FormulaSubstitutionKernelEvidence を作り、通常 proof_witness_ref_json で検証して String を伝播する。元 triple は不変で file/ref と返す。generic Draft7 key hash と file hash は別物で、selected-witness hash/projection を変更しない。
既存 reader/stager の厳密な二つの profile は[witness store](./witness_store.md#source-theorem-witness-file)だけが所有する。従来 Builtin/reflexivity-checked-wire2.0/ref3 は同じ、追加は KernelVerified/candidate-checked-wire2.0/通常ref2。それ以外の組合せ/version は拒否する。reader は非信頼構造データであり、実 Draft class/payload profile と検証済 ref status の三者一致を必須にして、整合 rehash 付き profile relabel でも本物の class を変更できないようにする。
source mainArtifact、実書込み、manifest commit、opaque Proof publication token、source/currentness/config-origin/export/cache 許可、Driver登録/gate変更/全STEP6C達成は無い。projection は MissingKernelVerifiedWitness/noacceptedWitnessId/no selectedhash、元 Pending/Active/Open/不完全cacheMiss・処理後NeedsAtpのまま。実 Artifact ManifestCommit は存在するが witness内容を検査せず存在/coverageだけを見るため、Proof reachability は作らない。
最終 term_proof_tests brace 前に `source_theorem_candidate_witness_file_matches_transport` と `source_theorem_candidate_witness_file_rejects_cross_associations` のみ追記し、既存 helper、通常 SnapshotRegistry/sourceid を parse 前に設定し src/配置を使う。新API前に実67 triple全体、通常 generic stage/ref2/7keyhash、独立8key全metadata/FILEhash/通常Ref2を取得し、全戻り値とcanonical全bytes、保持する全staged field/本物AXprovenance、全wire/v2names、元/処理後・local/imported区別/raw状態/purity/no-witness、異なる両hashを比較する。
実 Artifact write/read（expectedFILEhash）→既存readerによる正確wire→実Draft.stage_source_theorem_file を検証する。小さい二つの実format/Disk/OpenBuffer/source/policy/path/現在schemaを実baselineで比較し、下位cross-productは複製しない。旧Builtin全テストを保持し、本物Builtin生成/reader/stagerと実Ref3も正例として確認するが、通常受理に改名しない。
負例は実生成物の非信頼fileを整合編集/rehashできる。内容より先の互換性、profile/version/field/hex/metadata/readhash/ref/path、実別source/policy/wireを確認する。両方向のprofile relabelを必須とし、本物wire/metaから非信頼opposite-profile FILE/refを作って構造reader成功を先に示し、実際の元classのDraft関連付けは拒否させる。これは非信頼データだけで新しいAccepted/Kernel/token正例ではない。readerエラーFIRST、67下位エラーFIRSTと一つの優先例を照合し、private/selectedhash/deepmatrixは静的/下位テストに委ね、hookを作らない。

## アルゴリズム直接 return の要求 identity

[英語正本の設計](../en/status.md#source-algorithm-direct-return-request-identity)に従い、Proof は同じ source/check/symbols を再検査し、Core と四つの Open 要求を再生成する。二つの専用 API は既存 Hash・DependencySlice・ProofObligationIdentity を使い、要求別 role、正規化 Core/guard、宣言束縛変数、policy 入力、所有者と構文を結び付ける。ハッシュの厳密なフィールド・domain・schema は正本が所有する。
旧 postcondition API は維持する。依存 slice 全体、不完全な anchor、Deferred termination、必須 cache miss を保持する。source/snapshot/filesystem の currentness は呼出側が所有する。証拠生成・検査・採用、symbol 導入、promotion、acceptance/coverage、publication の権限は生じない。E1 inhabitation は真正な存在証人、他の要求は認証済み運用証拠 bridge と Kernel 検査を VC/Kernel/Proof の責務として待つ。

## 固定 view のローカル検査

直接の `mizar-syntax` 依存は、この再生に元の immutable AST だけを供給する。

`check_source_structure_views` は元構文と resolver 宣言を Checker/Core で再生し、candidate 全体を照合して全 finite-record 義務を新たに検査する。現在の policy は `consume_guarded_tg` で借用 Kernel 結果の checker version・processor TG identity を確認し、既存 BuiltinKernelEvidence support を使う。返却 goal ID はローカル検査であり、artifact・cache・imported fact・image evidence・再利用可能 proof status を作らない。

`check_source_definitions` は edition を照合した source と symbol を Checker と [TG 規則](../../mizar-kernel/ja/checker.md) で検査する。同一の policy 検査に成功すると、証明済みの登録を一時的なデータベースで元の symbol に結び付ける。[静的ビューの再生](../../mizar-checker/ja/source_sequent.md)後に限りローカル symbol を順に返す。登録は永続化せず、呼出側の証明データも受け付けない。

[§§5.8.4–5](../../../spec/en/05.structures.md#584-constructor-axioms) の
`compare_exact_structure_equality` は、格納フィールドだけの Structure 宣言に続く、
封印済みローカル列の末尾の定理を symbol で指定して比較する。現行 policy の下で
各有限レコード宣言を検査し、全添字と宣言順の全フィールドのガードを確認してから
構成子の射影を使う。各階層で両方の対象が同じ宣言と全実引数を持つ構成子に
帰着する必要がある。集合フィールドは射影後の反射律で比較する。親の全射影が
揃っても広いガードだけでは構成子像の義務が残る。

直前のローカルな等式一件により、選択項と反対側のガード確認済み構成子の間で
像の証拠を移せる。両等式とも無条件で引用と証明ブロックを含まないことを要する。
[Kernel](../../mizar-kernel/ja/checker.md) は先行等式を対象より先に検査する。
結果は列全体を対象とするため、現行 policy の下で対象自体も独立に検査を通る必要がある。
全称束縛子を順に対応させ、両項全体の一致と解決済みインスタンスの同一性を確認する。
入れ子の像は個別に検査する。失敗時は項と理由が残る。定理の承認や再利用可能な証拠は与えない。

## Algorithm 内の個別の表明

`check_assertion_instance` はロック済みグラフ、スナップショット、policy、入口の assert ノードを受け取る。
収集前、受理前、policy と登録の再検査後に鮮度を確かめる。
成功の範囲は[対象文列](../../mizar-checker/ja/source_sequent.md)に入る任意の値についての選択した表明全体に限る。再利用可能な証拠、到達性、契約、
パッケージ検証や実行の結果は与えない。

## インポートした登録の証拠

`check_staged_definitions` はロックしたモジュールの数学部分と対象の assert の証明義務に同じ検査を適用する。[ドライバ](../../mizar-driver/ja/cli.md#public-set-transfers)は別途特定した Algorithm を全件検査する。記号だけを前提や証明、実行許可には使わない。

`check_imported_registration_views` はソースに基づいて同じ値の set ビューを検査する。
利用側が import 前置部だけの場合も、今回の検査で entry から可視な登録の宣言元の識別子だけを返す。
既存のローカル検査は引き続き import を拒否する。返却された symbol、ヘッダー、
[成果物の射影](../../mizar-artifact/ja/registration_summary.md)、呼出側の有効化情報だけでは規則を証明できない。

1. 利用側、再公開元、宣言元を[同じロック済みグラフ](../../mizar-resolve/ja/imports.md#locked-source-interfaces)で読み込む。
   `visible_symbols` の各公開登録を宣言元パッケージ（取得元、名前、版）、モジュール、元の symbol に一意に対応付ける。
   種別、シグネチャ、公開経路を照合してから同じ宣言を一つにまとめる。内容が食い違えば失敗する。
   読み込み済みでも非公開の規則や再公開されていない依存先の規則は候補に加えない。
2. 依存順に各宣言元の列を一度だけ再構築する。元のソースと symbol、宣言ガード、順序付きパラメータ、
   解決済みの本体、引用、非公開の補助宣言も含む依存関係全体を保持する。同じ列に対し上記のローカル検査
   （先行項目の制限、Kernel による証明、policy 検査、局所ビューの再生）を完了する。各規則を自身の検査済みの
   正当性条件とその列に結び付け、言語版、TG 基底、検査スキーマ、実効 policy を保持する。
   他の規則に依存する宣言元は自身の import 環境で検査する。通常の import で宣言元が使える規則は
   それだけでは利用側に公開されない。局所登録の整合性を含め、利用側の全証明責務も検査する。
   保留中の証明や循環証明を仮定せず、依存先の省略や弱い規則への切り替えも行わない。
3. [利用箇所での再生](../../mizar-checker/ja/source_sequent.md#インポートした登録によるビュー)まで対応関係を検査内に保持する。
   利用前と返却前にスナップショット、ロック済みグラフ、マニフェスト、ソース全文を照合する。
   インターフェースのハッシュが同じでも不一致があれば結果を破棄する。再読込時は現行 policy で再検査する。
   型検査の成功から永続的な証拠や利用側の定理の証明は得られず、厳格な import 検査も省略できない。
