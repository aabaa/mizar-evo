# Task EXEC-05: 実行性能ベンチマーク

canonical English: [EXEC-05](../en/EXEC-05.md).
Owner: [mizar-test](../../mizar-test/ja/00.crate_plan.md)。既存実装所有者は変更しない。
設計・計測計画のみ。状態・境界・終了条件は canonical English を参照。

[formal PR #47 N1](https://github.com/aabaa/mizar-evo-formal/pull/47#issuecomment-7270804186)：Reference Tracer・証跡Checkerに加えてTR-05 Translation Checkerをドッグフーディング用workloadにする。統合比較は実runtime/Codecと真正なproduction exportが利用可能になってから実測し、それ以前の実行可能なrule/helper/手作業Bundleの計測は別扱いとする。ドラフト・合成exportから全体Validation時間やcoverageを報告しない。保守的baselineのReference生成/replay、Bundle適格性・依存/coverage検査、Alignment、Row局所規則、最終Basis再検査、輸送/serialization、全体比較を分離計測し、production証明/証跡の費用も別記する。Row数、式のサイズ・深さ・共有、依存数/fan-out、編集による影響Row数を段階的に増やし、graph/map/set検索・構造等値、wall time・throughput・割当て数/byte・peak memory、cold/warm・変更あり/なしの増分処理を測る。比較可能なcoverage、対応/拒否/不完全ケース、環境・制限を記録する。観測された律速に基づき、不変な検査済みデータの再利用、索引、FOL interning/DAG共有、依存範囲に限定した増分検証をEXEC-02の厳密な対応/refinement/無効化条件の下で評価する。変更前baselineと比較し、適格性・coverage・stage・Basis検査を暗黙に省かない。formal #24/#26、既存corpus・PERF-A06/E04・R8を再利用し、新規queue・cache実装必須化・性能閾値・release gateなし。

[formal PR #49 N3](https://github.com/aabaa/mizar-evo-formal/pull/49#issuecomment-7273504844)：SRC-07/TR-06のVC生成をドッグフーディングに追加する。真正な対応Tracer/helper・production VC経路で、連続/入れ子分岐、ループ（入れ子break/continue・fresh rank snapshot含む）、代入、共有Continuationと実際に異なるContinuationを幾何級数的に規模拡大する。展開式occurrence数、unique DAG node数、serialization byte・深さ、異なる代入/文脈key数・該当時memo hit、必要occurrence/VC/support inventory、依存fan-out・編集影響Row数を記録。生成/lowering・閉包/検査・serialization・solver/証跡・全体費用を分け、時間・割当て・peak memory・cold/warm/edit・実scope/coverage・拒否を測る。各保守的baselineと独立に正当化された義務対応に基づき比較し、件数一致やproduction/referenceの同じ分割を強制しない。合成workloadは明示し、ドラフト実行・速度向上を捏造しない。PERF-B06/C05/A06/E04/R8・formal #22/#24を利用し、新規queue/gate・cache方式必須化なし。
