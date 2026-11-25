# Module: dependency_slice

> 正本は英語です。英語版:
> [../en/dependency_slice.md](../en/dependency_slice.md)。

## 目的

この module は generation、normalization、status policy、discharge 後の canonical
`VcSet` data に対する conservative dependency slice を仕様化する。dependency
slice は、deterministic diagnostics、cache decision、artifact metadata、後続の
prover/proof consumer のために、VC が依存する local fact、generated formula、
imported fact、definition、registration、cluster/reduction trace、policy input、
evidence input を記録する。

Task 26 は [kernel_evidence_handoff.md](./kernel_evidence_handoff.md) が生成する
canonical kernel evidence handoff hash を、slice と proof-reuse identity boundary に追加する。
Task 28 はその boundary に非 import source-binding の `context_identity_hash()` を追加する。
Task 29 は imported formula evidence が供給された場合の imported-statement projection data を
kernel-evidence dependency payload に追加する。これらの field は reuse invalidation input に
すぎない。`mizar-vc` が kernel caller になるわけではなく、handoff package を proof acceptance へ
昇格させるものでもない。

Task 13 は仕様のみである。
[architecture 18](../../architecture/ja/18.dependency_fingerprint.md) と phase-12 boundary
を精緻化するが、language semantics、`.miz` fixture、expectation、`doc/spec`、
traceability metadata、Rust source は変更しない。

## 責務

この module が所有するもの:

- stable per-VC dependency-slice data shape;
- context entry、premise ref、proof hint、discharge evidence、anchor、generated
  formula の dependency classification;
- dependency が存在しないと偽らず、cache miss または downstream recomputation を
  強制する conservative unknown-coverage marker;
- artifact と reuse key に使える stable dependency-slice fingerprint。
- canonical formula-envelope hash、task-28 context-identity hash、task-29
  imported-statement projection payload を含み、task 25 後の proof-reuse candidate を
  invalidation するための optional kernel evidence handoff identity entry。

範囲外:

- task 14 より前の Rust による slice computation;
- ATP translation、proof search、kernel proof acceptance、certificate validation;
- proof/cache artifact persistence または corpus-runner integration;
- kernel checking、SAT solving、ATP backend execution、proof-witness persistence、
  cache lookup;
- 新しい source extraction、新しい VC generation、新しい semantic payload family;
- unknown dependency coverage を empty dependency set として扱うこと。

## Source unary child canonical inputs

`source_unary_child_call_canonical_inputs(source, typed, symbols, core, request)` は最初に既存の真正 child existential を再生成する。既存 Hash の VC・goal・context と DependencySlice 全体を返す。VcSet/seed は作らず、graph ベース収集の限定例外として Proof の native child association だけに供給する。
認証後、callee parameter/result/Return、caller parameter/result/Return-Apply、存在 result binder、実 witness、object(actual) guard を固定 semantic slot へ正規化する。callee/caller 順の owner は実 package/module/namespace/spelling/kind/visibility と terminating flag。arena/source/range ID、binder spelling、trivia は除外する。VC 所有 framed bytes に既存 bridge fingerprint の domain `mizar-vc/source-unary-child/{goal,context,vc}/v1` を使う。goal は定義全体と witness、context は guard/binder、VC は role と goal/context hash を含み、既存 VC dependency boundary を保持する。
raw slice は定義 bytes・context・goal を Definition/LocalContext/GeneratedFormula として既存 fingerprint 関数で結ぶ。UpstreamPayload footprint と DischargeEvidence の unknown により IncompleteUncacheable/cache-miss を保持する。local VcId(0)・AlgorithmE4NormalReturn/Open は child 要求の分類のみ。graph status、evidence、完全依存、reuse 権限を生成せず、direct-return と generic collector は変更しない。

## この仕様の gap 分類

| ID | 分類 | 証拠 | 扱い |
|---|---|---|---|
| DEP-G001 | `spec_gap` | task 13 より前に `dependency_slice.md` は存在せず、tasks 14 と 20 には dependency/fingerprint contract が必要である。 | Task 13 は英語/日本語 spec だけを追加する。 |
| DEP-G002 | `source_drift` / `test_gap` | `src/dependency_slice.rs`、slice data shape、fingerprint helper、focused slice tests はまだ存在しない。 | Task 14 がこの仕様に従って source/tests を実装する。 |
| DEP-G003 | `external_dependency_gap` | complete registration、cluster、reduction、import、proof/cache、corpus、artifact consumer はすべてが `mizar-vc` に接続済みではない。 | この仕様は unavailable coverage に conservative marker を要求し、consumer integration を deferred にする。 |
| DEP-G004 | `deferred` | cross-edit reuse identity、canonical VC/context fingerprint、[architecture 22](../../architecture/ja/22.incremental_verification_contract.md) proof-reuse gate は task 20 以降の作業である。 | Task 13 は dependency slice が後続 fingerprint にどう供給されるべきかを定義するが、実装しない。 |

## Source unary caller E4 canonical inputs

`source_unary_caller_e4_canonical_inputs(source, typed, symbols, core, request)` は最初に caller descriptor を新たに認証する。VC 所有の framed bytes は `mizar-vc/source-unary-caller-e4/{definition,goal,context,vc}/v1` の下で caller goal と両 owner/terminating flag、元 Apply/Return/formal/actual/result-slot 結合、guard、fresh binder を結ぶ。child identity を再利用せず、既存 VC/goal/context hash と保守的 slice 全体を返す。三つの正規化 entry と footprint/evidence unknown が Open/IncompleteUncacheable/cache-miss を保ち、policy/adoption、status、VcSet/seeds、currentness、完全 footprint の権限は与えない。

## Source unary caller ensures E4 canonical inputs

`source_unary_caller_ensures_e4_canonical_inputs` は同じ五つの source 入力で最初に既存 ensures E4 request を再認証し、エラーを保持する。caller E4 と同じ framing で固有の `mizar-vc/source-unary-caller-ensures-e4/{definition,goal,context,vc}/v1` domain と existential role を使う。順序付き owner/terminating flag と semantic join に加え、`caller.ensures=equals(caller.result,caller.parameter)` のオペランド順を結ぶ。goal は caller existential と checked actual witness、context は元 object guard と fresh result binder を結ぶ。binder spelling・trivia・arena/source/range ID は中立。既存 Hash と raw slice 全体は local VcId(0)・AlgorithmE4NormalReturn/Open、整列 definition/context/goal entry、ensures 固有 footprint/evidence unknown、IncompleteUncacheable/cache-miss を保持する。従来の canonical bytes/拒否は不変で、native identity・policy・currentness・status・完全 footprint の権限は与えない。

## Source unary caller E1 single-valuedness canonical inputs

`source_unary_caller_e1_single_valuedness_canonical_inputs(source, typed, symbols, core, request)` は最初に未変更の uniqueness tuple を新たに認証する。`mizar-vc/source-unary-caller-e1-single-valuedness/{definition,goal,context,vc}/v1` の framed bytes は callee/caller 順の owner と terminating flag、完全な Return/Apply/formal/actual/result 結合、二つの returns から順序付き結果等式への全称含意、実入力、元 object guard、順序付きの二つの fresh result binder を結ぶ。binder spelling・arena/source/range ID・trivia は中立。既存 VC/goal/context hash と raw slice 全体を返す。local VcId(0)・AlgorithmE1SingleValuedness/Open、整列した Definition/LocalContext/GeneratedFormula entry、明示 footprint/evidence unknown を保持する。固有 domain/role により既存 identity と分離し、IncompleteUncacheable/cache-miss は不変で、policy・Kernel・graph/status・完全 footprint の権限は与えない。

`source_unary_caller_ensures_e1_single_valuedness_canonical_inputs` は同じ五入力で最初に未変更の ensures uniqueness tuple を新たに認証する。上記 uniqueness framing を別の `mizar-vc/source-unary-caller-ensures-e1-single-valuedness/{definition,goal,context,vc}/v1` domain と role `unary-caller-ensures-e1-single-valuedness` で使い、definition は順序付き `caller.ensures=equals(caller.result,caller.parameter)` も結ぶ。ensures uniqueness 固有の slice key と footprint/evidence reason により AlgorithmE1SingleValuedness/Open・unknown/IncompleteUncacheable/cache-miss を保つ。従来の bytes/refusal と対象外の権限は変更しない。

## Source unary caller E1 typing canonical inputs

`source_unary_caller_e1_typing_canonical_inputs(source, typed, symbols, core, request)` は最初に未変更の E1 typing tuple を新たに認証する。`mizar-vc/source-unary-caller-e1-typing/{definition,goal,context,vc}/v1` の framed bytes は callee/caller 順の owner と terminating flag、完全な限定 Return/Apply/formal/actual/result-slot 結合、`forall caller-result.(returns(caller,caller-parameter,caller-result)->object(caller-result))`、実入力、元 object guard、fresh binder を結ぶ。binder spelling・arena/source/range ID・trivia は中立。既存 VC/goal/context hash と raw slice 全体を返す。local VcId(0)・AlgorithmE1Typing/Open、整列した Definition/LocalContext/GeneratedFormula entry、明示 footprint/evidence unknown を保持する。typing 固有 domain/role により child/E4/inhabitation identity と分離し、IncompleteUncacheable/cache-miss は不変で、policy・Kernel・graph/status・完全 footprint の権限は与えない。

`source_unary_caller_ensures_e1_typing_canonical_inputs` は同じ五入力で最初に未変更の ensures typing tuple を新たに認証する。上記 typing framing を別の `mizar-vc/source-unary-caller-ensures-e1-typing/{definition,goal,context,vc}/v1` domain と role `unary-caller-ensures-e1-result-typing` で使い、definition は順序付き `caller.ensures=equals(caller.result,caller.parameter)` も結ぶ。ensures typing 固有の slice key と footprint/evidence reason により AlgorithmE1Typing/Open・unknown/IncompleteUncacheable/cache-miss を保つ。従来の bytes/refusal と対象外の権限は変更しない。

## Source unary caller E1 inhabitation canonical inputs

`source_unary_caller_e1_inhabitation_canonical_inputs(source, typed, symbols, core, request)` は最初に未変更の E1 tuple を新たに認証する。`mizar-vc/source-unary-caller-e1-inhabitation/{definition,goal,context,vc}/v1` の framed bytes は callee/caller 順の owner と terminating flag、完全な限定 Return/Apply/formal/actual/result-slot 結合、object-inhabitation goal、実入力 witness、元 object guard、fresh binder を結ぶ。E1 role/domain により child/E4 identity と分離し、binder spelling・arena/source/range ID・trivia は中立。既存 VC/goal/context hash と raw slice 全体を返す。local VcId(0)・AlgorithmE1ResultInhabitation/Open、整列した Definition/LocalContext/GeneratedFormula entry、明示 footprint/evidence unknown を保持する。IncompleteUncacheable/cache-miss と保留権限は不変で、policy・Kernel・native identity・graph/status・完全 footprint の権限は与えない。

`source_unary_caller_ensures_e1_inhabitation_canonical_inputs` は同じ五入力で未変更の ensures inhabitation tuple を最初に新たに認証する。上記 inhabitation framing を別 domain `mizar-vc/source-unary-caller-ensures-e1-inhabitation/{definition,goal,context,vc}/v1` と role `unary-caller-ensures-e1-object-inhabitation` で使い、definition は順序付き `caller.ensures=equals(caller.result,caller.parameter)` も結ぶ。ensures-inhabitation 固有の slice key と footprint/evidence reason により AlgorithmE1ResultInhabitation/Open、unknown/IncompleteUncacheable/cache-miss を保つ。legacy bytes/refusal と保留権限は不変。

## Source unary caller E2 canonical inputs

`source_unary_caller_e2_canonical_inputs(source, typed, symbols, core, request)` は最初に変更しない四行 E2 tuple を新たに認証する。`mizar-vc/source-unary-caller-e2/{definition,goal,context,vc}/v1` の framed bytes は callee/caller 順の owner と terminating flag、Return/Apply/formal/actual/result 結合、元 ensures の順序付き等式、returns から等式への全称含意、元 object guard、fresh result binder を結ぶ。binder spelling・arena/source/range ID・trivia は中立。既存 VC/goal/context hash と raw slice 全体を返す。local VcId(0)・AlgorithmPostcondition/Open、整列した Definition/LocalContext/GeneratedFormula entry、明示 footprint/evidence unknown を保持する。E2 固有 domain/role により既存 identity と分離し、IncompleteUncacheable/cache-miss は不変で、policy・Kernel・graph/status・完全 footprint の権限は与えない。

## 入力と出力

必須入力:

- validated `VcSet`;
- generated formula、local context、premise、proof hint、anchor、status、seed
  accounting、利用可能な場合の discharge output evidence/explanation;
- caller が dependency slice と proof-reuse key に kernel evidence identity を含めたい場合の、
  `VcId` で key 付けされた optional task-25 `VcKernelEvidenceHandoff`;
- `VcIr` に既に存在する explicit upstream identifier、たとえば `CoreFormulaId`、
  `ContextEntryId`、`CoreDefinitionId`、premise ref、trace ref、policy key、evidence hash。
  これらの identifier は diagnostic dependency entry に現れてよいが、producing crate が stable
  payload content も公開していない限り、reuse 可能な cross-edit fingerprint payload ではない。

各 concrete VC の必須出力:

- snapshot-local VC id、VC kind、slice 計算時に観測した status;
- stable class と source reference を持つ sorted dependency entries;
- coverage が不完全または利用不能な dependency family に対する conservative unknown marker;
- normalized entries、schema version、policy input、status/evidence boundary、unknown marker に基づく stable cross-edit dependency-slice fingerprint。

slice は batch output 内の VC order を保持しなければならない。VC を削除したり、goal を書き換えたり、
status を変更したり、hidden fact を推論したり、missing upstream payload を dependency がない証拠として扱ったりしてはならない。

immutable slice lookup は検証済みの dense `VcId` の位置と identity check を使う。
既存 vector、順序、fingerprint、拒否条件は維持する。

`VcId`、`ContextEntryId`、`VcGeneratedFormulaId`、`CoreFormulaId`、`CoreDefinitionId`、
seed handoff id、candidate sort key、source id/range、dense owner id は 1 つの build snapshot
内の ownership/order metadata であり、reuse 可能な cross-edit dependency-slice fingerprint
の入力ではない。artifact record は diagnostics と result collation のために現在の id を
fingerprint の横に保存してよいが、proof/cache reuse は
[architecture 22](../../architecture/ja/22.incremental_verification_contract.md) が述べる
`ObligationAnchor` と canonical VC/context key を通して fingerprint content を検証しなければならない。

## Dependency Entry Classes

Task 14 は structured Rust enum を導入してよいが、semantic class は次である:

- `local_context`: context entry diagnostic id と、stable sort key、kind、provenance、
  policy-input relationship、利用可能な場合の resolved formula payload;
- `generated_formula`: generated-formula diagnostic id と、formula kind/shape/provenance
  payload、およびそれが transitively に参照する generated formula。fingerprint 前に generated id
  を payload へ解決する;
- `core_formula`: goal、context formula、checker fact、type predicate、generated formula leaf、
  premise target として使われる diagnostic `CoreFormulaId`。raw core row id は reuse 可能な
  payload ではない。stable core formula content が利用できない場合、slice は conservative
  unknown coverage を追加し、fingerprint payload には unresolved marker だけを使う;
- `definition`: definition boundary、permitted unfolding、unfold request、definitional discharge
  evidence が参照する diagnostic `CoreDefinitionId`。raw definition row id は reuse 可能な
  payload ではない。stable definition content が利用できない場合、slice は conservative
  unknown coverage を追加し、fingerprint payload には unresolved marker だけを使う;
- `imported_fact`: `PremiseRef` として既に存在する imported symbol と cited premise;
- `trace`: explicit registration、cluster、reduction、conservative-unknown trace ref;
- `policy`: status、discharge、unfolding、computation limit、ATP dispatch に影響した policy key/value;
- `anchor`: cache/reuse eligibility に影響する complete/incomplete anchor ingredient;
- `discharge_evidence`: `DischargeOutput` 由来の rule name、evidence hash、evidence input、preserved-evidence marker;
- `kernel_evidence`: caller が提供した task-25 canonical kernel evidence handoff hash、
  task-28 context-identity hash と rows、task-29 imported-statement projection payload、
  target binding、schema/encoding/profile identity、imported formula context requirements;
- `seed`: diagnostics のために concrete-VC cardinality を stable に保つ seed handoff id と seed
  mapping row。ただし reuse 可能な fingerprint payload は handoff id ではなく current-obligation
  mapping shape を使う。

entry は VC id、class rank、stable local key、debug-stable payload の順で並ぶ。hash-map
iteration order、absolute path、wall-clock time、backend availability、worker scheduling は順序に影響してはならない。

## Conservative Unknown Coverage

unknown coverage は first-class dependency result であり、それ自体は error ではない。次の場合は
conservative marker を使う:

- premise が `ConservativeUnknown` である;
- anchor が incomplete、または必要な anchor ingredient が unavailable である;
- registration、cluster、reduction、import、definition、computation trace が opaque textual marker でしか分からない;
- discharge が replay data なしの pre-existing status evidence を preserved した;
- upstream crate が dependency family を完全に列挙する payload をまだ公開していない。

unknown coverage を含む slice は、complete dependency precision を必要とする consumer に対して cache miss
または downstream revalidation を強制しなければならない。それでも deterministic であり、どの family が不完全かを説明しなければならない。
unknown coverage を fingerprint から黙って落としてはならない。

## Fingerprint Contract

`AlgorithmReturns` は数値 ID を含めず、入力/結果の変数の同一性、各定義の有無、
存在する定義間および return 文との同一性だけを寄与させる。algorithm/CFG/body/value の
意味は未解決のまま、unknown marker、`IncompleteUncacheable`、cache miss を維持する。

dependency-slice fingerprint は proof certificate ではない。untrusted で deterministic な reuse input である。
reuse 可能な cross-edit fingerprint は snapshot-local id（`VcId`、context/generated-formula/core/
definition row id、handoff id、source id/range、candidate sort key、dense owner id）を除外し、
次を含まなければならない:

- dependency-slice schema version;
- `VcKind`、status boundary、evidence boundary;
- ordered dependency entries と conservative unknown marker;
- 関連する policy key/value;
- generated formula reference と discharge evidence boundary;
- handoff が供給された場合の kernel evidence handoff hash、context-identity hash、
  imported-statement projection payload、imported formula context requirements;
- stable anchor/context hash marker が利用可能な場合はそれ、利用不能な場合は conservative unknown marker。

diagnostic entry local key は developer が slice を調べられるよう snapshot-local id を含んでよいが、
fingerprint construction はその local key を hash してはならない。stable entry payload と
conservative-unknown family/reason marker を hash する。ある dependency family について利用可能な
payload が opaque row id だけである場合、その slice は incomplete / uncacheable であり、Task 20 の
proof-reuse candidate key を生成してはならない。

discharge evidence record は diagnostics または artifact payload のために raw evidence-hash
bytes を保持してよい。reuse 可能な cross-edit dependency-slice fingerprint は、その hash が
cross-edit stable であることが分かる場合だけ bytes を含めてよい。現在の evidence hash が
`VcId` など snapshot-local ingredient を含み得る場合、slice は rule と hash availability/stability
boundary を fingerprint し、実際の witness または deterministic-discharge hash validation は
consumer-specific proof-evidence gate に委ねなければならない。

consumer は matching `VcId`、source range、anchor だけで proof/cache reuse を許可してはならない。後続の reuse
task は confident な `ObligationAnchor` match、canonical VC fingerprint、context fingerprint、
dependency-slice fingerprint、policy/evidence hash、consumer-specific validation policy を組み合わせなければならない。

Task 20 は現在利用可能な deterministic discharge evidence boundary 向けに proof-reuse
candidate-key helper を追加する。Task 26 はこの helper を強化し、現在の task-25 kernel
evidence handoff が供給され、その canonical hash が slice/key identity に参加しない限り
candidate key を利用不能にした。Task 28 は同じ boundary に `context_identity_hash()` を
追加する。この helper は次がすべて成り立つ場合にだけ key を返す:

- query 対象 VC が evidence を生成した同じ `DischargeOutput::vc_set()` から取得されていること;
- 渡された `DependencySliceSet` が、その同じ `VcSet` と `DischargeOutput` から新しく計算した
  slice、および kernel evidence handoff と fingerprint、completeness、kind、status で一致すること;
- `ObligationAnchor` が complete で slice も complete であること;
- canonical VC fingerprint と local-context fingerprint が利用可能であること;
- 同じ VC に対する task-25/28/29 `VcKernelEvidenceHandoff` が供給され、その canonical
  formula-envelope hash、`context_identity_hash()`、imported-statement projection payload
  boundary が、slice が他の条件で complete な場合の proof-reuse key payload に含まれていること;
- explicit verifier-policy input と status policy が policy fingerprint に含まれること;
- 同じ VC に対する newly produced replayable deterministic discharge evidence record が存在し、
  VC の `Discharged` status evidence と一致すること。

この helper は kernel evidence handoff identity がない場合、preserved / pre-existing discharged
status、欠けている replay data、missing または unstable evidence hash、incomplete anchor、
incomplete slice、stale slice set、non-discharged status、policy/evidence mismatch では
key を返してはならない。Proof-witness hash、cache lookup、kernel acceptance、
ATP certificate validation、artifact consumer は downstream
`external_dependency_gap` のままである。

## Planned Tests

Task 14 は Rust coverage として次を追加しなければならない:

- local context、generated formula、core goal formula、premise、proof hint、
  policy、anchor、seed、discharge-evidence dependency;
- definition と permitted-unfolding dependency;
- registration、cluster、reduction、conservative unknown marker の trace ref;
- stable ordering と deterministic debug/fingerprint rendering;
- reuse 可能な fingerprint boundary: `VcId` だけが違う otherwise identical slice は
  distinct owner/order metadata を保持しながら同じ reusable dependency-slice fingerprint を持つこと;
- goal、premise、proof hint、discharge evidence、policy boundary から参照されない unused local fact の除外;
- missing または incomplete dependency coverage が conservative unknown marker、cache-miss intent、
  fingerprint participation を生成すること;
- `NeedsAtp`、policy、skipped、deferred、error、discharged status boundary の保持。

canonical VC/context fingerprint と artifact consumer が存在する後続 task では、cross-edit reuse identity と
architecture-22 gate の coverage を追加しなければならない。

Task 26 は Rust coverage として次を追加する:

- canonical kernel evidence handoff hash が dependency-slice fingerprint と
  proof-reuse candidate key に参加すること;
- kernel evidence handoff がない場合に proof-reuse key が利用不能であること;
- canonical kernel evidence hash が変わると proof-reuse が invalidation されること;
- duplicate、unknown、または selected-VC と mismatch する kernel evidence handoff input が
  fail closed になること;
- downstream proof/cache/artifact consumer が external/deferred のままであること。

Task 28 は Rust coverage として次を追加する:

- context-identity hash が dependency-slice fingerprint と proof-reuse candidate key に
  参加すること;
- canonical evidence hash が変わらないまま context-identity hash が変わると proof-reuse が
  invalidation されること;
- local-hypothesis、cited-premise、generated-VC-fact row が context identity で cover され、
  imported axiom/theorem entry は除外されること。

Task 29 は Rust coverage として次を追加する:

- imported formula evidence 由来の imported-statement projection payload が
  `kernel_evidence` dependency payload に参加すること;
- projection payload または mapped statement/formula fingerprint が変わると
  dependency-slice fingerprint が変わること;
- imported fact が conservative import coverage を残す間、proof-reuse key は利用不能なままであること;
- kernel-side trusted validation と pass fixture は paired `mizar-kernel` task 33 で
  実装済みであること。

## public enum policy

task 17 は `dependency_slice` の public enum をすべて downstream forward-compatible API surface
として分類する。後続の slice completeness state、dependency class、unknown family、slice error
を downstream の exhaustive match を壊さず追加できるよう、各 enum は `#[non_exhaustive]`
を維持しなければならない。

| public enum | decision |
|---|---|
| `DependencySliceCompleteness` | `#[non_exhaustive]` downstream forward-compatible surface。 |
| `DependencyEntryClass` | `#[non_exhaustive]` downstream forward-compatible surface。 |
| `DependencyUnknownFamily` | `#[non_exhaustive]` downstream forward-compatible surface。 |
| `DependencySliceError` | `#[non_exhaustive]` downstream forward-compatible surface。 |

この module が所有する exhaustive public enum exception はない。現在の variant を意図的に
列挙する `mizar-vc` 内部 match は exhaustive のままでよい。

## 認証済み direct-return Core 寄与

正本の [Authenticated direct-return Core contribution](../en/dependency_slice.md#authenticated-direct-return-core-contribution) を参照。source/check/symbol/Core から要求グラフ全体を再生成し、一致した元の relation を持つ E1 typing・single-valuedness・E4 slice のみへ既存 Core semantic payload を追加する。通常の収集、inhabitation/postcondition、未解決マーカー、cache miss、Open4/Deferred は維持し、証明・採用・credit は与えない。
