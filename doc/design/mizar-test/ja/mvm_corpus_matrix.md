# MVM R8 — 段階的検証・統合テストの設計

> 英語正本: [mvm_corpus_matrix.md](../en/mvm_corpus_matrix.md)。
> 設計タスク `MVM-R8-CORPUS-DESIGN`。実行可能なテストやカバレッジの完了ではない。

## テスト分割

| 系列 | 目的 | 必須の前提 |
|---|---|---|
| R8-A | 元ソースの構文、解決済み呼出し、型付き引数 | Parser/Resolver/Checker |
| R8-B | 本体・CFG・契約・VC の完全性 | Core/VC |
| R8-C | E1/E2 と必要時の E4 の真正な証明受理 | VC/Kernel/Proof |
| R8-D | 実行 Artifact と依存関係の検証付き読込 | Artifact/Build/Driver |
| R8-E | 値渡しの実行、分岐・ループ、失敗と制限超過 | R4/R5 の MVM |
| R8-F | 推移的な計算閉包と一意性の義務・免除 | R6 の VC/Proof |
| R8-G | T1〜T8 の変換、候補全体の検査、replay・Cache | R7 の Proof/Artifact |
| R8-H | 元ソースから MVM・証明受理・Artifact 公開までの統合 | R2〜R7 の実処理 |

すべての系列に肯定例、拒否例、改竄例を用意する。
失敗・実行制限超過は E5 や数学的な非停止の証明を生成しない。
計算が成功しても R6 の受理、R7 の T1〜T8 と残留検査なしで
`computed` を発行しない。replay 成功のみ `kernel_verified` の候補となる。
厳格リリースで残留する `computed` 依存を拒否する。

## ステージと未決定事項

既存の `mizar-test` の正式なステージは7種類であり、
`expected_phase` に MVM 実行専用の値はない。
新ステージの追加・後段のエラー判定は別途レビューが必要で、
この設計で構文やテストの値を創作しない。

`idalgo`・`swapalgo`・`loopalgo`・`by computation` の
既存テストは VC 生成までの根拠であり、実行成功例ではない。

**すべて未決定：**

R8-Q1：所有者 Test。R8-E〜H の有効化を阻害。MVM・Proof・公開のランナー／ステージ。
R8-Q2：所有者 Test（入力：Resolver/Checker と R2〜R6）。R8-H と最初の肯定例を阻害。真正な型付き ground 呼出しと、独立した肯定例。
R8-Q3：所有者 Test（[R7-Q3](../../mizar-proof/en/mvm_computation_import.md#trust-controls-and-next-implementation-freeze) に従う）。R8-G、R8-H を阻害。replay・厳格ポリシーと依存 Artifact の一致条件。

すべての肯定例は、実際の producer chain 全体が揃うまで有効化しない。
R8-C は R2、R8-D は R2/R3、R8-E〜H は適用される R2〜R7 の
実 producer と必要なステージランナーを待つ。

R8-A〜H は設計上の分割であり、個別実装契約ではない。
既存の `.miz`、期待値、trace、coverage、実装を変更しない。

## 実行性能比較計画

Test が比較設計を調整し、既存 producer の権限は維持する。設計のみで実行・証明・coverage の認定はしない。
上記 R8 gate と[性能測定方針](../../performance_optimization_roadmap.md#benchmark-and-exit-policy)に従う。
適格になった経路を [A06 collector](../../../../tests/perf_scaling.py) と既存 Criterion に追加し、
[A01](../../../../tests/perf_baseline.py) の来歴・資源記録方式を再利用する。E04 は後の規模拡張。
現在の A06 定理公開経路を MVM の baseline と扱わない。

### 同等 workload と適格条件

計測前に、アルゴリズム／疑似コード・演算数、入力 generator／seed・幾何級数的サイズ、
結果 encoding・独立 oracle、整数精度・overflow・除算、表現・計算量、版・revision・flags、実行／replay 制限を固定する。
各系で揃え、ライブラリ・GC・表現の差は開示する。異なるアルゴリズム／layout の慣用実装は別系列とし比較比率へ混ぜない。
結果全体の生成・強制評価は実行区間内、独立検査は区間外とし、未使用結果の除去を防ぎ、入出力変換は別計測する。
最初の2系列を小さく開始し、真正な肯定 fixture と拒否 control の setup が通ってから拡張する。他の行は条件付き計画。

| レビューケース／入力の拡大 | 独立 oracle と適格条件 |
|---|---|
| 厳密整数：Euclid GCD・反復演算。bit 長・反復数を拡大。 | 任意精度参照計算と代数的性質、境界・零。機械整数は共通範囲を証明できる場合のみ。wrap で代用しない。 |
| 有限 Sequence/Set/Map：要素数・重複・key 分布。同一走査／更新方式と可能な限り同じ layout。 | 小入力の全探索モデル。空・反復更新を含む順序列／正規化集合・map 全体。列挙順・hash 差を開示し、対応済み操作のみ。 |
| グラフ／閉包：頂点数・密度。同じ隣接表現と閉包アルゴリズム。 | 小入力の全探索と独立した大入力参照。循環・非連結を含む正規化辺関係。真正な制御・collection 対応が必要。 |
| AST/FOL：サイズ・深さ・共有度。明示した走査／代入。 | 独立構造参照と束縛・capture 検査。表示文字列でなく厳密構造。型付き操作と identity／binder 意味の一致が必要。 |
| Tracer／証跡 checker：真正 helper→接続 slice→全体。trace／証跡サイズを拡大。 | 独立した期待 trace または既存 checker の判断。不正・古い証跡を拒否。同じ前提・証跡・trust mode。mock は不可。 |
| 報告 control：固定入力の fresh／warm 反復、不正入力、制限枯渇、未対応経路。 | 各回の結果一致。失敗は phase・結果・試行費用として記録し、成功時間や非停止の証明にしない。未取得 counter は零ではない。 |

### 比較段階・計測区間・報告

basic MVM 対 Rocq/Coq `vm_compute`、optimized MVM 対 Lean interpreted、native 対 Lean native を別設定にする。
Lean の pinned 版で interpreted が指す具体的 command／runtime を記録する。
Rocq `native_compute` と extraction は compile/link 費用を含めて別系列。Rust は厳密演算を揃えた選定 kernel の参照。
長期目標は Lean native と競争可能、選定 kernel で Rust 級。native はまず Lean native 経過時間の2倍以内、合意 workload で同等以下を目指す。
これは研究目標であり、予測・release gate・backend 選択の許可ではない。

frontend／verification、compile／extraction／link、artifact validation／load、cold／warm 実行、
証明時 admission／replay、end-to-end を分離する。区間の重なりを明示し単純加算しない。
runtime-only は除外した証明費用を明記し、end-to-end は各系の実際の必須作業を含める。
process-first は fresh process、cold-state は fresh application／storage、warm は明示した warmup を用いる。
OS cache の cold 条件は別制御実験が必要。区間内の setup・割当て・I/O を明記する。
実効 steps／timeout／nest と外部 watchdog を記録し、MVM の零既定値は unlimited のまま。
異なる VM の同じ step 数を同じ作業量とみなさない。

反復・warmup・サイズ範囲を事前指定し、初期計画は各サイズ10 fresh-process sample と既存 Criterion sampling。
全 sample・失敗・外れ値を保存し、中央値・ばらつき／分位点・単位付き throughput・CPU／wall・同条件時間比を報告する。
機械／CPU／OS、compiler/runtime、affinity／並行数・負荷・memory／cache、command・dirty identity・seed・raw log は `doc/` 外へ記録する。
process peak RSS と sampled concurrent PSS を区別する。割当て／bytes は counter と観測範囲を特定できる場合のみ。
観測不能な内部呼出し・割当て・phase は gap。真正な測定後に exclusive phase 費用・scaling・memory で bottleneck を順位付けし、
不確実性・正当性・coverage とともに報告する。自動 tuning や速度 gate は追加しない。

### 既存所有者への引継ぎと未決事項

| 所有者／後続の限定 freeze | 入力と成果物 |
|---|---|
| Artifact と Build/Driver：[runtime export](../../mizar-artifact/en/mvm_runtime_export.md#consequences-and-next-freeze-prerequisites) | 受理済み R2 本体対応・承認済み R3 format/loader。実行物 identity・依存閉包・load 区間。source fallback は不可。 |
| VC：[executor](../../mizar-vc/en/mvm_executor.md#readiness-and-test-design) | 真正 R1–R3 入力と凍結済み R5 accounting。最初の認証 call/result と失敗・budget control が先。最適化も同所有者。 |
| Proof と Artifact/Cache：[computation import](../../mizar-proof/en/mvm_computation_import.md#trust-controls-and-next-implementation-freeze) | R6 閉包 admission・R7 conversion/replay。computed／kernel_verified、strict policy・reuse identity を維持し別計測。 |
| Doc と IR/Driver：[extraction selection](../../mizar-doc/en/extract_select.md#authority-and-fixed-boundaries) | 別途 Doc18/21・native strategy の設計判断、terminating algorithm の承認済み経路／設定。実 producer 後に native build/result を比較。target・数値 mapping は選ばない。 |
| Test：R8 と A06 拡張 | 適用される R8-Q1/Q2/Q3 を解決。1つの対応 workload/runner・oracle/refusal と collector 差分を凍結してから拡大。 |

各後続計測 freeze 前に Test と担当所有者が workload/layout・独立 oracle・版／command（Lean mode を含む）・counter・cache 制御を確定する。
Tracer 行は担当所有者の真正 helper／証跡境界を待つ。局所的前提であり新しい dispatch queue は作らない。
VC53-E1、P6/P13、P10、PERF-A01 と既存の実行／受理 gate の順序を維持する。
