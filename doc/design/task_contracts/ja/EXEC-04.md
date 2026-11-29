# Task EXEC-04: ネイティブコンパイル戦略

canonical English: [EXEC-04](../en/EXEC-04.md). Owner: [mizar-doc](../../mizar-doc/ja/00.crate_plan.md)。未着手の設計・計測計画。設計調整担当：[mizar-doc](../../mizar-doc/ja/00.crate_plan.md)。既存実装所有者は変更しない。
着手条件：P1設計。EXEC-01/02とDoc16〜22を利用。EXEC-03は参考で必須依存ではない。

Rust/C生成（多倍長整数・collection binding）、LLVM、Cranelift等を比較し、コンパイル遅延、実行性能、メモリ、移植性、ABI/FFI、依存、決定性・保守性を評価する。初回targetはDoc21で決定し、本契約で固定しない。検証済みterminating抽出、ghost消去、数値・集合操作の対応、外部呼出し・失敗を設計する。外部実行と証明時利用を区別し、native結果を無条件にby computation証拠にしない。証明時利用は別途reviewした信頼/独立検査とR6/R7の方針が必要。基本MVMをnative完成待ちにしない。

終了条件：英日設計、既存所有者への引継ぎ、未決事項と必要な後続契約をレビュー。実装・新構文・信頼基盤/受理方針変更・実行済み認定なし。VC53-E1、P6/P13、P10、PERF-A01、既存MVM gateを維持し、全体の新規dispatch gateを設けない。
