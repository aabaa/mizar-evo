# メモリモデルと最適化

Canonical English: [Memory model and optimization](../en/memory_optimization.md)。Core が設計調整を担当し、既存生成元の実装権限を維持する。計画のみで、allocator、GC/RC方式、最適化pass、runtime、証明上の達成を選定しない。

## 根拠と保存境界

[§20.9](../../../spec/en/20.algorithm_and_verification.md#209-execution-model-and-computability) の値渡し、局所変更、認証済み実行、正確な正常returnと失敗・未完了の区別を守る。[局所状態の保存](../../../spec/en/20.algorithm_and_verification.md#2061-local-state-capture) とghostはruntime効果を持たない。[Core IR](../en/core_ir.md) は不変な記号的コンパイラデータでruntime heapではない。既存の[identityソース](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz) はOpen VC候補であり、[ghost/snapshotソース](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ghost_snapshot_001.miz) も実行oracleではない。

未着地のEXEC-01入力は整形式runtime表現から数学的値への部分抽象を与える。通常値の等値は外延的で、反映構文は宣言/UID、binder/context、opaque原本、順序付き子の同一性を保つ。共有で展開後の構文サイズを変えない。未着地のEXEC-05入力はTest既存corpus matrixに対応 workload・段階別計測計画を与える。いずれも真正な実行を成立させない。EXEC-02形式選択はArtifactの担当であり、ここで表現やcodecを凍結しない。

変換候補の各到達runtime状態を、同じ対応値抽象、完全な入力と継続を介して参照状態に関係付ける。各遷移は参照実行を模倣し、物理的な割当てステップは観測不能かつ凍結論理課金で非課金の場合に限り許す。実行前に既存対応境界でこの関係を証明するか変換済み実行物を個別検証する。差分テストは補助であり、高速化や最終hash一致だけでは足りない。

- 値と別名：生存する全観測、更新前の保持値、無関係なfieldを保存する。アドレスは数学的等値を代替せず、hash衝突は正確な等値で解決する。保持入力、closure、共有子を含め旧storageの観測者がいないと証明できる場合だけ回収・変更する。runtime消去後もsnapshotの元の論理状態に関する証明義務を維持する。
- 操作と結果：型、正確な非有界算術、定義域を保存する。指定評価順と一度だけのoperand/call評価を守り、同じreturn/失敗を証明せずに失敗し得る操作を移動・融合・投機・削除しない。必要な失敗message、値、call chainの由来を保存する。未対応領域は利用不可のままで、暗黙列挙や新たな信頼primitiveを加えない。
- ghostと由来：消去でruntime依存を加えず、必要なruntime作業を削除しない。元のbody/contracts、実引数/context、推移依存との対応を維持する。実行内容変更はR3 identity/無効化とR2対応に従い、R4正常returnにも独立したR6/R7受理・replayが必要。
- 資源：将来の[R5-Q1課金表](../../mizar-vc/en/mvm_executor.md#r5-q1-accounting-and-report-dossier) を使い、ここで新たなcost modelを作らない。呼出し全体の累積step、論理active frame/nest、deadline/cancelのsafe point、primitive内の有界中断と成功公開前の検査を保存する。inline/tail callでhost frameを削除しても論理frame/課金を残し、作業削除時も必要な論理debitを維持する。子のreset、cap、返却、gas割引を加えない。速度でwall time完了可否は変わり得るが、同じ単調wall clock方針を使い、timeoutを再現可能な証明事実としない。有限limitの厳密比較には制御したclock/cancel観測を用いる。

## 候補の実験順と必要な根拠

意味リスクとworkload適合性による実験順であり、計測済みbottleneck順位ではない。PERF-A01順位と真正なprofileが実装優先度を決める。コピーは意味比較基準であり、必須runtime表現ではない。

| 優先度・候補 | 利点の仮説、費用、後続試験条件 |
|---|---|
| 1. 不変・永続構造と構造共有 | Tracer set/mapの版、FOL部分木、support graphの反復コピーを減らせる可能性。path copyのmetadata、間接参照、保持メモリを低/高共有時のflat/deep copyと比較する。構文同一性と全support候補を保存し、contextを跨ぐmemo化を正当化しない。 |
| 2. 所有権・生存期間・一意性解析とコピー/割当て削減 | 最終使用を証明すれば旧観測者なしのbuffer再利用・破壊的更新が可能。解析、join、call、escape不確実性に費用があり、証明不能時はコピーする。解析費用と実削減byteを測ってから拡張する。 |
| 3. 参照カウントによるCOW | 不変別名は安価で共有write時にコピー。count更新、競合、clone集中、cycleが支配的になり得る。count=1だけでは隠れた読者がいない排他的到達性を保証しない。実際の単一thread/共有workloadで比較し、強参照cycleの回収計画を明示する。RCを選定しない。 |
| 4. Arena・region所有 | FOL走査や一試行の一時graphで割当てを償却できる可能性。出力、証跡、callback、保持参照が離脱/コピー済みの時だけresetし、最大保持量とreset遅延を測る。永続/cycle support graphの寿命を走査から推測しない。 |
| 5. 型特殊化・非box化・call/loop最適化 | 対応する正確なcarrierでdispatch/boxを削減し、inline、loop融合、tail callによるhost stack再利用でoverheadを減らせる可能性。表現guardと任意精度fallbackを維持し、未対応領域はdeopt/拒否する。code増大、変換、論理課金instrumentation費用を真正profile後に比較する。 |

コピーは隔離が単純だが走査・容量が必要。永続共有は履歴を保持し、COW/RCはコピーを検査・回収に、所有権解析はruntime作業を静的証明に、Arenaは個別解放を寿命中保持に置換する。cycle寿命の実測で他候補が不利ならGCも未選定の代替案とする。全体メモリ方式の根拠はまだない。

support graph最適化は同じ結論を共有する候補も含め、全ての許容導出、その前提/context、replay可能な証跡を保存する。損失のない展開/replay関係がある場合だけ共有表現を圧縮する。最安supportだけの選択や指数的候補の打切りを等価としない。厳密処理が資源超過なら既存規則の未完了を返す。context依存FOL置換/memo化はbinder UID、capture回避、必要な型/domain参照と環境前提を保つ。

## 6群のbefore/afterテスト

後続所有者契約への入力であり、実行fixture・coverageではない。最初に真正な認証済みfixtureと独立oracle、拒否controlを成立させる。不可ならgapを記録し、その計測packetを停止する。既存source/CFG/VCテストは実行oracleを代替しない。各群はアドレス/hashだけでなく全結果・outcomeを比較し、追加群には仕様条項を引用する。

| 群・入力形状 | 期待結果とcontrol |
|---|---|
| 別名/等値 | 空・重複の多い有限collection、共有する入れ子の子、更新前保持値：旧別名が不変で、sequence順または外延的set/map内容がコピー基準と等しい。不等値/hash衝突値を区別する。 |
| 特殊化/非box化 | 選定small/big境界とbox遷移の値：独立した正確な算術/値oracle、同じ型/guardを維持。切捨て、wrap、未対応carrier操作を拒否する。 |
| 削減/順序 | 失敗operand、ゼロ除算、到達`fail`の周囲のcopy/割当てと正常control：指定評価回数/順序、正確な結果または同じ失敗由来を維持し、投機成功を許さない。 |
| call/loop/資源 | 入れ子・兄弟・tail call、一度評価するloop境界、primitive途中中断：必要step/nestぴったりと一つ不足、zero/unlimited、累積budgetを比較。制御イベント下で論理debit/depthと結果区分が同じでdeadline/cancel検査を維持し、子budget更新や物理stack依存を許さない。 |
| FOL/support | 共有だけ異なる構文、binder/context変更、重複子、diamond/cycle graph、複数support：構造/binding oracleと展開サイズを維持し、完全なsupport/replay集合を損失なく保持。capture、アドレス等値、候補削除を許さない。 |
| refinement/消去 | 同じ対応bodyにghost/snapshot注釈と最適化を加え、body/input/context/VM/依存を改竄：正しい対応では同じruntime動作、無効入力は使用前に拒否。ghost流出なし、runtime成功は証明statusを与えない。 |

## 計測と既存所有者への引継ぎ

[R8 corpus matrix](../../mizar-test/en/mvm_corpus_matrix.md) と[A01/A06/E04方式](../../performance_optimization_roadmap.md#benchmark-and-exit-policy) を再利用し、着地後のEXEC-05比較計画を利用する。harnessを新設しない。真正な有限Tracer helperを最初に、生成元成立後にFOL変換/support graphと将来の証跡checkerを対象にする。小規模全探索collection/graphモデルと構造/binding oracleを成立させてから幾何的拡大を行う。algorithm、完全な前提、対応領域、入出力、limitを揃え、layout差を明示し、一変換ずつ比較する。

size/depth/sharing、保持版数、更新/lookup比、重複/hash衝突率、graph密度/cycle/support候補数、整数bit幅を記録する。解析/compile、encode/load/validate、実行、割当て/copy/等値、受理/replay、全体の費用を分離する。遅延分布、throughput、割当て回数/byte、最大生存/保持量、process RSSをcounter範囲付きで報告し、不可counterは不可とする。回収、全結果強制、cold/warm状態、失敗試行、非最適化controlを含める。raw sample、toolchain/flag/seed/host/並行度、dirty revisionは`doc/`外に置く。正しさ/拒否と対応計測後に順位付けし、速度・容量閾値を定めない。

| 既存所有者・後続の有界freeze | 必要入力、成果物、未決事項 |
|---|---|
| Core/Checker/Resolver + VC/Proof — [R2](../en/mvm_correspondence.md) | 一変換/profileと状態関係、別名/寿命、型/定義域義務、受理済み元bodyと検証済み変換対応。既存信頼権限で証明かtranslation validationかを決め、未検証optimizerを信頼側へ加えない。 |
| Artifact + Build/Driver — [R3](../../mizar-artifact/en/mvm_runtime_export.md#freeze-preparation-dossier) | 互換値/実行profile、変換body/依存binding、reader検査。EXEC-01/02とlayout/encoding/version無効化を解決し、canonical artifactにpointer/Arena identityを含めない。 |
| VC — [R4/R5](../../mizar-vc/en/mvm_executor.md) | 真正なdirect returnを先に、対応collection/control flow sliceを後に実施。最適化前に課金を凍結し、物理/論理分離で維持。allocator/回収/safe point詳細は実profile待ち。初期R4に最適化を要求しない。 |
| Test — [R8](../../mizar-test/en/mvm_corpus_matrix.md) | 一つの対応fixture/oracle/拒否の後、該当6群を用いたbaseline/candidate計測packet。EXEC-05/A01が観測費用を順位付けし、欠落生成元/counterをgapとして残す。 |
| Proof/VC/Artifact/Cache、Doc抽出 | 独立した受理/replay/current policyと実行物無効化を維持。抽出は§20.10のterminating部分集合を保つ。benchmark/最適化returnは受理証跡ではない。 |

既存所有者への有界入力であり、新契約・queue・全体前提条件ではない。VC53-E1、P6/P13、P10、PERF-A01と全MVM gateを維持する。メモリ方式、具体layout、変換検証方式、実測bottleneckは未決のまま延期する。owner-gated作業と言語意図変更は別の権限を要する。
