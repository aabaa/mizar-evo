# 実行意味論とbackend refinement

正本は[英語版](../en/executable_semantics.md)。設計・計測計画のみで、実行コード、codec、証明上の認定は提供しない。
調整担当：[Core](./00.crate_plan.md)。権威：[§20.9–20.10](../../../spec/ja/20.algorithm_and_verification.md#209-実行モデルと計算可能性)。値対応は[実行値設計](./runtime_values.md)、真正な定義・呼出しの関連付けは[R2](./mvm_correspondence.md)が所有する。

## 共有方針と最小範囲

方針Cはchecked Core/CFGの実行上の意味とrefinement義務を共有し、backendごとの具体的な命令・保存・出力表現を維持する。意味契約は新IR型・crate・serializer・独立した権威ではない。既存の[Core本体](./core_ir.md)と[CFG](./control_flow.md)、解決済み識別子、型付け、消去判断、source mapを再利用する。backend adapterはこの関連付けを消費し、ソース文の独立loweringや名前再解決を行わない。

| R3の選択肢 | 再利用と費用 | 扱い |
|---|---|---|
| Extraction RuntimeIrを共有 | 型付き射影・消去を共有できる可能性はあるが、[RuntimeIrスケッチ](../../internal/en/05.documentation_extraction.md#extraction-inputs-and-runtime-ir)は実装済みproducerではない。terminating抽出profileでMVMのpartialを暗黙に制限できない。 | その完成や具体型をR3/R4の前提にしない。profileと対応が成立してから物理表現の共有を再検討する。 |
| checked Core/CFG由来の別MVM実行形式 | 狭いMVM profileを独立に表現できるが、消去・命令/値対応・検証readerは必要。 | 方針Cで許容する初期実現。命令配置・形式・backendの具体選定はしない。競合する意味論を作らず共通契約を消費する。 |

凍結する意味範囲はEXEC-01の[認証済み型付き有限入力の直接return](./runtime_values.md#最小-profile-と所有者への引継ぎ)。元の仮引数に既に対応可能な具体実引数を束縛し、そのoperandを抽象値が変わらないまま返す。算術・collection primitive・呼出し・分岐・loop・Pick・特殊化は不要。R2の限定された受理済み定義profileを維持し、`object` shellを万能な実行値領域に広げず、部分本体の証拠も認めない。将来のMVM partial profileに大域的停止性は不要でも、適用される本体/呼出し・実行・受理義務は必要。抽出は[Doc16選択](../../mizar-doc/en/extract_select.md)に従う検証済み`terminating`アルゴリズムに限る。一方の適格性で他方は証明されない。
EXEC-01が参照するidentityソースと計算要求はOpen probeであり実行fixtureではない。ここで選定できる真正なruntime経路やcodecはない。この意味範囲の凍結は既存R3/R4 freezeへの入力で、R3-Q1の具体形式を決めたり実行を解禁したりしない。

## 共通の対応義務

EXEC-01の抽象化関係により、各backend状態を元のchecked制御位置、型付き局所束縛、観測可能な値へ対応付ける。backend stepはchecked操作、または関係を保つ有限の管理処理に対応する。正常returnはchecked結果を表し、十分な資源があれば対応可能なchecked正常実行はbackendでも正常returnへ到達する。新たな発散や無限の管理stepを導入せず、未対応操作を飛ばさない。非決定的拡張は許容される選択と結果を保つ。証明利用時の一意性はR6のclosure義務であり、反復順序の選定で代替しない。

| 関心事 | 共通契約とbackend refinement境界 |
|---|---|
| 入口・呼出し | 解決済み宣言、signature、順序付き仮/実引数、型/領域guard、source/contextを維持。call-by-valueで入口前に実引数を評価し、仕様が定める評価順と失敗効果を保持。内部helperの可視性、package越しのpublic computable検証artifactと推移closureを必須とし、ソースfallbackは禁止。呼出しは最小範囲後の拡張。 |
| 制御・局所状態 | CFG辺、return operand、exit、局所`var`更新、値の不変性と旧aliasを保持。分岐・loop・break/continue・再帰には明示的に対応したloweringが必要。大域状態やhost探索は禁止。論理frameと物理frameを区別。 |
| 値・primitive | EXEC-01の厳密な領域・等価性・定義可能性・識別子/context・解決済み操作対応を再利用。有限表現だけで計算可能性やdeciderは得られない。unboxing、型付きslot、定数畳込み、特殊化にはguardと厳密な結果/alias対応が必要。範囲外は拒否または既に検証済みの厳密fallback。wrap・切捨て・名前による信頼primitiveは禁止。 |
| ghost/proof消去 | Core/CFGとDoc18–20が[§20.13.5](../../../spec/en/20.algorithm_and_verification.md#20135-ghost-variable-erasure)に従い確立済みの仕様/proof/ghost状態だけを消去。runtime効果と必須checkを保持し、ghostからruntimeへの流出を拒否。消去は不足する本体証拠や失敗するruntime operandの削除を正当化しない。 |
| 失敗・資源 | runtime検証失敗、未対応/不正入力、資源による未完了の既存区別を維持。いずれも正常値や非return定理を与えない。R4/R5は実行前に引数処理、共有予算、有限間隔の中断を含むstep/nest/deadline規則を凍結。native資源単位は別で、最適化による互換MVM課金の暗黙変更は禁止。 |
| 由来・信頼 | 元の本体/contracts/CFGと受理証拠を、実際にloadする不変実行コード、source map、依存closure、互換意味論、現policy/snapshot/lockへ束縛。完全性やserialize成功はrefinementを証明しない。native compile/実行でE5や証明statusを作らない。 |

## 版管理された形式とHOST-01 decoder境界

R3の実行命令/serialize形式、薄いhostと実際のMVM/抽出runtime間の値輸送codec・呼出しABI、R4/R7の意味的return/計算recordを区別する。数学的対応の共有は共通byte列を要求しない。codec/ABIは将来のruntime所有者が特定する独立版管理契約で、artifact schema・native container配置・構文field view・byte-hex captureの別名ではない。本設計はcodec ID・ABI・実装を割り当てない。
実runtime側decoderと値/FFI変換は信頼する実行境界に入り、値を公開する前にEXEC-01の整形式・領域/型/context・損失のない抽象化対応を確立する。runtime所有者が輸送のArtifact、抽出bindingのDoc21とレビューする。Python hostは既定のformal TR-01 framingを輸送するだけ。AST/source検査、型付け、FOL対応、証明判断は適切な意味consumerに残り、host framing成功は代替しない。
厳密なrequest/result識別子・内容を、codec/ABI版、runtime実装版、実行コード内容/版、意味profile/VM互換性と依存へ束縛し、完全な順序付き入力と必要contextを保持する。認証は別途再encodeした代用品ではなく、実際にdecode/実行するbytesを覆う。不足・未知・古い・不一致の束縛や不正/未対応輸送は意味出力を与えない。中断は未完了であり切り詰めた成功値ではない。後段import失敗時に保持する真正な内部returnも、拒否した輸送や未検査public候補と区別する。
codec選定には、実際に対応する型付き値をhost輸送から実runtime decoderへ渡し、認証済み本体を実行し、result encoderから意味consumerへ戻す真正な経路が必要。独立oracleを用いて抽象値のround tripと結果対応をレビューし、同じ対応値の異なる物理表現も含める。EXEC-01の不正/未知/重複key・厳密有限値controlを再利用し、framingやmock echoだけでは足りない。その経路がない間codecは未選定・未計測。

## 既存所有者への引継ぎと残るfreeze

| 所有者・既存設計 | 限定した次の入力と未決事項 |
|---|---|
| Core/Checker/Resolver + VC/Proof — [R2](./mvm_correspondence.md) | 厳密な受理済み定義と別途型付けした具体呼出しを認証し、元の型付き射影・消去関連付けを再利用。新proof producerや独立loweringは作らない。 |
| Artifact + Build/Driver — [R3 dossier](../../mizar-artifact/en/mvm_runtime_export.md#freeze-preparation-dossier) | 直接return命令/値encoding、実行/profile/VM互換性、reader証拠を同時freeze。R3-Q2 staging、Q3対応信頼、N3計算可能性の未決判断は既存所有者に残す。 |
| VC — [R4 executor](../../mizar-vc/en/mvm_executor.md) | 真正なR2/R3入力の後で実際の直接return契約とR5-Q1課金/report判断、runtime decoder対応をfreeze。拡張ごとに対応操作と独立oracleが必要。 |
| Doc18–22 — [native設計](../../mizar-doc/en/extract_backend.md) | 同じchecked意味をterminating射影/消去へ再利用し、Doc21で単一target/binding/ABIを選定。物理射影共有は証拠から判断し、抽出完成はMVMを妨げない。 |
| VC/Proof/Artifact/Cache — [R6](../../mizar-vc/en/mvm_computation_admission.md)、[R7](../../mizar-proof/en/mvm_computation_import.md) | closure受理、事前条件、認証済み変換、replay根拠、policyに束縛したrecord/cache識別を実行・codec成功と独立に維持。 |

既存所有者契約への限定入力であり、新queueや全体dispatch gateではない。AST-TYPE/AST-LOWER、VC53-E1、P6/P13、P10、PERF-A01およびR2–R7実行/受理gateを保持。RuntimeIr・runtime decoder・対応操作・計測の不足は延期した設計/実装gapで、仕様変更やcoverage認定ではない。

## 将来のテストと計測

次の六群は計画義務であり実行済みテストではない。追加群には仕様条項が必要。matrix展開前に真正な認証済み直接return fixture一件と独立値oracleを確立する。[R8 corpus所有者](../../mizar-test/en/mvm_corpus_matrix.md)とEXEC-01値controlを再利用。

| 入力群 | 必要oracleとnegative control |
|---|---|
| 直接return | 元の実本体/呼出しが厳密な対応入力を返す。本体・target・順序・carrier/型の変更や受理証拠欠落は拒否。R3 export自体に具体呼出しを要求しない。 |
| profile適格性 | 認証済みpartialは将来の対応MVM profileへ大域E4なしで入れるが、抽出は拒否。検証済みterminatingも各consumerの実前提を要する候補で、自動実行ではない。 |
| 呼出し/制御/消去 | 将来対応する分岐・局所更新・calleeはchecked exit/alias/可視性を保持。未対応操作・private package越し呼出し・ghost流出・source fallbackは拒否。最小直接return範囲には含めない。 |
| 値/特殊化 | 配置間の対応する等値と厳密数値境界で抽象値/結果を保持。損失変換・guard欠落・alias変更・未証明primitive対応は拒否。 |
| 輸送/版 | 真正host/runtime/consumer round tripで値と束縛を保持。request/result・codec/ABI・runtime・実行コード・依存・contextを個別に変更し、不正/未知/重複key payloadと共に意味出力なしを確認。 |
| 結果/受理 | 実際の有限正常returnを到達失敗・未対応処理・予算枯渇と区別。default値/非return定理は作らない。正常returnやnative出力でもR6/R7・strict policy・replayを迂回しない。 |

識別したtree上の対応する真正経路だけを、同じ論理入力/処理と独立した正当性/拒否controlで計測する。checked射影/消去、実行encoding/loading、値encode/decode、実行、allocation、受理/replayの費用を分け、latency分布・peak/allocated bytes・実行/輸送sizeを記録。同じ意味profileで利用可能なbackend別実現と型特殊化を比較し、compile/setup償却と反復実行を区別。EXEC-03とEXEC-05/PERF-A01手法を再利用。ない経路は未計測のままで、prototypeやmock輸送はruntime性能/対応を示さない。raw証拠は`doc/`外に置き、本計画から配置/backend/codec選定や高速化を主張しない。
