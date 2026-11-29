# Task EXEC-05: 実行性能ベンチマーク

canonical English: [EXEC-05](../en/EXEC-05.md). Owner: [mizar-test](../../mizar-test/ja/00.crate_plan.md)。未着手の設計・計測計画。設計調整担当：[mizar-test](../../mizar-test/ja/00.crate_plan.md)。既存実装所有者は変更しない。
着手条件：P0計画。PERF-A01/A06・MVM-R8を利用。設計先行、実測は真正な対応経路でのみ。

長期目標は同等のアルゴリズム・データ構造でLean4 nativeと競争可能、選定kernelでRust級。基本MVMはCoq/Rocq vm_compute、最適化MVMはLean内部実行、nativeはLean native（初期2倍以内、合意workloadで同等以下を最終目標）と段階比較する。Coq native_compute/Extractionは別比較。目標であり予測・達成保証・release gateではない。整数精度、有限Sequence/Set/Map、グラフ/閉包、AST/FOL、Tracer・証跡Checkerの同等workload・正解を揃える。検証、compile/link/load、cold/warm実行、証明時受理/replay、全体時間とRSS/割当て等を分離測定し、環境・版・flags・cache・反復を記録する。PERF-A06/E04・R8を再利用し、未実装経路の成功時間やcoverageを捏造しない。

終了条件：英日設計、既存所有者への引継ぎ、未決事項と必要な後続契約をレビュー。実装・新構文・信頼基盤/受理方針変更・実行済み認定なし。VC53-E1、P6/P13、P10、PERF-A01、既存MVM gateを維持し、全体の新規dispatch gateを設けない。
