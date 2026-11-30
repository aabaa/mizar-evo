# 実行時値表現

正本は [English](../en/runtime_values.md)。設計・計測計画のみであり、実行系・形式・プリミティブ登録・実行済み認定を提供しない。
調整担当：[Core](./00.crate_plan.md)。根拠：[§20.9–20.10](../../../spec/ja/20.algorithm_and_verification.md)、[構文の反映](../../../spec/en/20.algorithm_and_verification.md#2053-reflected-syntax)。既存の [R2](../en/mvm_correspondence.md)、[R3](../../mizar-artifact/en/mvm_runtime_export.md)、[R4](../../mizar-vc/en/mvm_executor.md) のゲート・所有者を維持する。

## 表現と操作

認証済み profile P と型・文脈の証拠 Γ に対し、V(P,Γ) を対応する数学的値、R(P) を有限かつ整形式な実行表現とする。部分抽象化 α(P,Γ): R(P) ⇀ V(P,Γ) により α(r)=v を表現関係とする。複数の表現が同じ v を表してよい。新しい言語型でも、任意の object/set の計算可能性の主張でもない。
decode は値を公開する前に有限性・整形式性・型と定義域の条件・正確な payload・必要な同一性と文脈の結合を確認する。対応する v の encode は α(r)=v を満たす。未対応値や資源不足を別の値で代用しない。往復で保持するのは抽象値であり、割当や同一 bytes ではない。正準 bytes と版互換性は R3 で別途凍結する。型の拡大でも必要な前提を保持し、縮小・変換には実際の定義域の証明を要求する。切捨てや tag の読み替えは禁止する。
各操作について、解決済み定義 ID・依存関係・数学的定義域 D・実装の有無・入出力表現・定義可能性・型条件・対応証明を記録する。D 内の引数に対する正常完了は正確な数学的結果と frame/alias 不変条件を保持する。定義が数学的に意味を持っても実現がなければ実行不能・未対応である。述語には検証済みの実行可能な決定算法と対応が必要で、存在一意性・means 式・暗黙の FOL 探索では代用しない。
通常値の等値は抽象値の等値である。tag や layout の違いだけで不等としない。等しい抽象値の hash は等しくし、衝突には正確な比較を行う。address や走査順を数学的同一性にしない。正確な等値・所属の決定手続が未対応なら操作を拒否する。構文は下表の構造的等値を使う。Boolean/自然数、pair/set の数学的表現が重なる可能性があるため、一律に tag の非交差を仮定しない。

| 値・操作 | 正確な定義域・抽象化・定義可能性 | 候補の費用・不変条件 |
|---|---|---|
| Nat / Integer、算術・比較 | Nat ≥0、Integer は無界。小さい符号付き payload と正確な多倍長 fallback は同じ整数を表す。除算を含む各操作の定義を解決し、暗黙の固定精度意味を導入しない。 | 小 tag は定数領域、多倍長は bit 長 b に比例する領域、加算 O(b)、乗算は実装依存。overflow 前に昇格し、正規化・降格は零・符号・等値を保持する。閾値と多倍長ライブラリは計測後の判断。 |
| Boolean、分岐・決定結果 | 認証済み false/true オブジェクト。0/1 対応は証明済みのライブラリに限る。数学的述語と実行可能な Boolean 値を区別する。 | 小 tag 候補、通常の Boolean 操作は定数費用。綴りで式を変換せず、全述語の決定可能性を仮定しない。 |
| Tuple / record、構築・射影・更新 | 順序付き成分、解決済み constructor/selector と field 順・default・view を含む条件。集合符号の pair は構築・単射性の対応を要する。 | 平坦な積は添字アクセス、copy 費用は field と payload 共有に依存。更新で他の field と捕捉済み旧値を保持する。新 record 型や未認証 update の反映規則は作らない。 |
| 有限 sequence、長さ・添字・append・反復 | 完全な有限順序列。定義域と添字基点は解決済みライブラリ定義による。範囲外動作を host の既定値で決めない。 | 連続 vector は領域 O(n)、添字 O(1)、append/copy は O(n) の可能性。長さは正確で wrap せず、割当制限は未完了。基点変換には対応証明を要求する。 |
| 有限 set、所属・和・等値・列挙・濃度 | 外延的な有限要素で重複を除く。列挙は集合を過不足・重複なく覆う。有限性だけでは要素・等値・列挙の実行可能性を与えない。任意集合・無限集合は本 profile の対象外。 | hash は期待 O(1) lookup と衝突・等値費用、tree は認証済み順序で O(log n) 比較、bitset は O(U) bits と有界 universe/添字証明。優劣を一律に決めず、外延的等値と正確な濃度を保持する。 |
| 有限 map、get・put・remove・keys | 正確な有限定義域と key ごとに一つの値。不在と不正入力を区別する。重複 key の方針は構築定義に従い、host の上書きで決めない。 | hash/tree は set 同様。更新で旧 map と無関係な entry を保持する。定義域と値による外延的等値を使い、列挙順は意味を持たない。 |
| ライブラリの tagged syntax / option / result | tag と payload は証明済み carrier を表す。success/Some はライブラリ結果であり、証明受理や正常復帰の証拠ではない。 | 平坦 tag と共有 tree/DAG を比較する。領域 O(割当 node + edge)、走査は展開後の出現数に依存し得る。carrier/tag 対応を証明し、host binding を信頼しない。 |
| 反映 `expr`、children・構造的等値 | 有限非循環 node は解決済み定義・UID・payload・opaque の保存原本・順序付き child・必要文脈を保持する。alpha 改名は異なる構造で、意味の等値は構文等値を意味しない。 | 共有・memo 化は割当を減らし得るが、pointer 不一致で構造的不等を決めない。重複 child 位置を保持する。ghost `expr_size` は割当数でなく展開出現数を正確に数える。飽和や ghost から runtime への流出は禁止。 |

局所変更は var 束縛に限る。表現更新で共有・内部破壊的更新を使えるのは、観測可能な旧値と alias が全て不変の場合だけである。捕捉された入力・結果・再構成文脈も正確に保持する。copy を参照動作とし、RC・arena・copy-on-write・GC・一意性解析は未選択の EXEC-03 判断とする。資源不足・失敗は正常結果も非復帰定理も生成しない。数学的未定義、runtime verification failure（/0 を含む）、未対応入力、資源による未完了は既存所有者で区別する。表現層が数学的値や診断を創作しない。

## ライブラリ・Tracer との調整

これは Tracer 能力タスクの完了ではなく、限定した入力調査である。固定リビジョンの [foundation README](https://github.com/aabaa/mizar-evo-formal/blob/919022dad3b927b0e8ff11da2bd009c9e494df93/formal/foundation/README.md)、[collections](https://github.com/aabaa/mizar-evo-formal/blob/919022dad3b927b0e8ff11da2bd009c9e494df93/formal/foundation/collections.miz)、[integers](https://github.com/aabaa/mizar-evo-formal/blob/919022dad3b927b0e8ff11da2bd009c9e494df93/formal/foundation/integers.miz)、[Tracer values](https://github.com/aabaa/mizar-evo-formal/blob/919022dad3b927b0e8ff11da2bd009c9e494df93/tracer/values.miz)、[TR-03](https://github.com/aabaa/mizar-evo-formal/blob/919022dad3b927b0e8ff11da2bd009c9e494df93/tracer/resolution-typing.md) を参照する。いずれも draft・未実行の定義で、import 済み検証 runtime artifact ではない。参照 MML 版は §20.5.3 の認証版と異なるため、暗黙に pin を変更せず、再利用前に正確な同一性と証明を整合させる。

| 実際の要求・現状 | gap と既存所有者への引継ぎ |
|---|---|
| LIB-01 の byte/scalar、namespace/serial の opaque ID、有限 collection、整数、tagged tree は数学的 carrier で、実行対応は未提供。 | Checker/Resolver/Core が実際の宣言・module・版の同一性と条件を結合する。綴りや FQN だけでは不足。draft の過去調査は現在の runtime closure を確立しない。 |
| lib_at は零始まり ordinal 定義域で、範囲外の自然数添字に None。FINSEQ は一始まり。lib_enumerates は完全・単射、map は明示的定義域。 | Tracer 調査とライブラリ所有者が列変換・pair 射影・lookup/不在・列挙/濃度・map 更新の対応を証明する。添字を暗黙にずらさない。 |
| draft の負整数は n≠0 の [0,n]、負の零は零。lib_divmod は床除算と除数符号の剰余で、除数零の数学的規約は q=r=0。 | ライブラリ/VC が正確な carrier/算術証明を保持する。関係的な零の場合は runtime /0 の許可でも他操作の意味決定でもない。実現がなければ実行は blocked。 |
| trc_subset は有限反復・所属・Boolean 対応、trc_reachable はさらに pair・和・等値・局所 loop・graph 走査を要求する。数学的 helper だけでは runtime 未実装。 | Tracer 調査と R5/R8 がまず実際の有限 helper を認証し、その後に closure/graph、順序非依存の成功結果、検証済み述語 decider を扱う。R4 は Tracer/MML 全体を前提にしない。 |
| 局所の [Core term](../../../../crates/mizar-core/src/core_ir.rs) は記号的 compiler IR、[解決済み symbol](../../../../crates/mizar-resolve/src/resolved_ast.rs) は宣言同一性を保持する。runtime 値・executor は未実装。 | R2 が実際の body/type/call 対応を提供する。数値文字列・AST node・symbol を runtime/証明証拠にしない。draft 比較は観測済み結果を与えない。 |

## 最小 profile と所有者への引継ぎ

最初の意味 profile は、既に対応する認証済みの型付き有限入力を抽象値のまま直接 return する範囲だけで、算術・collection 操作を要しない。零等の具体的通常入力は実際の型付き call と carrier 証拠を待つ候補であり、通常値限定の bypass や万能 object 符号ではない。既存の [identity source](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz) と [sidecar](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.expect.toml) は Open VC、[computation request](../../../../tests/miz/pass/algorithms/pass_proof_verification_computation_justification_001.miz) は実行 fixture ではない。

| 既存所有者・宛先 | 次の限定 freeze への入力と未決事項 |
|---|---|
| Core/Checker/Resolver + VC/Proof — [R2 対応](../en/mvm_correspondence.md) | 正確な対応 carrier、元の型・条件・文脈、body と順序付き actual、必要な受理済み義務一式、操作対応。AST-TYPE/AST-LOWER を維持し、通常値専用の合成 receipt を作らない。 |
| Artifact + Build/Driver — [R3-Q1/Q3/N3](../../mizar-artifact/en/mvm_runtime_export.md#freeze-preparation-dossier) | profile/VM/encoding 互換性・有限整形式・正準符号・reader 検査を executable/body/dependency 系譜と共に凍結する。具体 tag・整数閾値・wire 形式は未決で、本設計は意味上の義務のみを渡す。 |
| VC — [R4 executor](../../mizar-vc/en/mvm_executor.md) | R2/R3 producer 成立後、値往復と R5-Q1 会計を含む実際の直接 return 契約を限定 freeze する。未対応命令/定義域、古い/欠落 handle、未完了の制限処理から正常 report を出さない。 |
| Proof/VC/Artifact/Cache — 既存 R6/R7 と後続 publication | 正常復帰だけで証明/status を与えない。前提、closure 一意性、replay 根拠、VM/rule/dependency ID、有効 policy、完全な通常値/構文/文脈入力を admission/cache 対応に保持する。 |
| Core の EXEC-02/03 調整、Doc extraction | 意味・refinement 義務を共有し、backend layout は分ける。extraction は terminating 部分集合を維持する。拡張は既存所有者の下で操作・定義域・refinement・test を明示し、registry API・共通 IR・allocator を要求しない。 |

実装契約は既存所有者に委ねる。R3 の値/codec、R4 の identity 実行、Tracer の有限 helper refinement を各々の既存 release 条件で限定する。これは引継ぎ範囲であり、新規 dispatch 契約や独立 queue ではない。未解決のライブラリ ID、決定手続、数値/collection layout、計測閾値は言語意図を変えず延期できる。VC53-E1、P6/P13、P10、PERF-A01、全実行/admission gate を維持し、全体 gate は追加しない。

## 限定した将来 test・計測

以下の十群は所有者契約への計画入力であり、実施 test や獲得 coverage ではない。追加群には必要とする仕様節を示す。[R8 所有 matrix](../../mizar-test/en/mvm_corpus_matrix.md) を再利用し、拡張前に本物の認証済み positive fixture と独立 oracle を確立する。runtime outcome は §20.9、構文同一性/ghost は §20.5.3、ライブラリ事例はさらに解決済み定義と証明を要する。

| 群・入力 | 将来の oracle と負例 |
|---|---|
| 整数境界 | 選択した上下の小整数限界付近、符号付き零、大きい正負結果、昇降格列を独立した正確な整数 oracle と比較し、wrap・切捨て・飽和を拒否。 |
| 表現を跨ぐ等値 | small/big、別 collection/carrier layout の同値、異値、hash 衝突で正確な抽象等値を確認し、tag/address shortcut を禁止。 |
| 変換・添字 | 型付き carrier 変換、各基点の最初/最後/範囲外添字で証明済み往復と定義通りの結果を確認。条件欠落・基点誤り・不正入力を拒否。 |
| 重複・外延 collection | set 重複、列挙順変更、map 重複 key、hash 衝突で外延等値・濃度・定義固有の構築方針を確認し、任意の順序依存を禁止。 |
| 空・大 collection | 空 sequence/set/map、大きい有限長/濃度、不在 key を独立 oracle と比較。資源不足は未完了で、空の成功にしない。 |
| alias・旧値 | 二つの alias と捕捉済み更新前値に対し、局所更新が旧観測と無関係な field を保持することを確認。共有から変更を漏らさない。 |
| 構文・共有 | 共有だけが異なる同一 tree、UID/opaque 原本/child 順の変更、重複 child で構造比較と展開 ghost size を確認。循環と ghost 流出を拒否。 |
| 計算可能性の欠落 | 無限/未提供 enumerator、非実行 means functor、decider のない template predicate は runtime 拒否。暗黙列挙・探索・名前の信頼 binding を禁止。 |
| outcome の分離 | /0、到達 fail、数学的定義域の前提欠落、primitive 途中の budget 中断で所有者の失敗/未定義分類を保持。値や非復帰定理を出さない。 |
| 認証・段階 | 同じ return profile で carrier/body/input/context/VM/dependency 誤り、古い handle、弱い replay record を拒否。実際の正常復帰にも独立 R6/R7 admission が必要。 |

layout 選択前に PERF-A01/EXEC-03 の計測方法を再利用し、識別した tree と実際に対応する経路で、定義域・bit 幅・長さ/濃度・重複/衝突率・共有・操作比率を記録する。同じ値・処理で tagged/big 整数、平坦/連続積・列、hash/tree/bitset set/map、tree/DAG 構文を比較する。変換/encoding/loader、操作実行、割当/copy、等値、admission/replay を分け、独立した正確性・拒否検査と共に latency 分布・割当/peak bytes・保存サイズを報告する。raw log は doc 外に置く。本計画から高速化・backend 選択・受理・閾値を主張しない。将来許可された割当だけの prototype は本物の end-to-end 実行と区別し、未提供経路は未計測とする。
