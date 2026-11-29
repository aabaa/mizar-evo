# Task EXEC-03: メモリモデルと最適化

canonical English: [EXEC-03](../en/EXEC-03.md). Owner: [mizar-core](../../mizar-core/ja/00.crate_plan.md)。未着手の設計・計測計画。設計調整担当：[mizar-core](../../mizar-core/ja/00.crate_plan.md)。既存実装所有者は変更しない。
着手条件：P1設計。EXEC-01/02の関連入力を利用。設計は並行可、実装は真正な実行経路と計測後。

永続構造、コピー、COW、参照カウント、一意性/生存期間/所有権解析、Arena、構造共有を比較する。型特殊化、非box化、破壊的更新、割当て/コピー削減、ループ/呼出し最適化の意味保存条件を定める。別名、旧値、等値、評価順、正常return/失敗、ghost消去を保持する。論理step/nest、共有budget、deadline/cancelを既存MVM契約通り維持し、暗黙の制限変更をしない。Tracer・証跡Checkerで計測し、導出経路を落とす最適化をしない。基本R4への必須実装条件にはしない。

終了条件：英日設計、既存所有者への引継ぎ、未決事項と必要な後続契約をレビュー。実装・新構文・信頼基盤/受理方針変更・実行済み認定なし。VC53-E1、P6/P13、P10、PERF-A01、既存MVM gateを維持し、全体の新規dispatch gateを設けない。
