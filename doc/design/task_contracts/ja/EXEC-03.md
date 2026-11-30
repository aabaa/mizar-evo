# Task EXEC-03: メモリモデルと最適化

正本は[英語契約](../en/EXEC-03.md)。未着手の設計・計測計画。設計調整担当：[mizar-core](../../mizar-core/ja/00.crate_plan.md)。既存実装所有者は変更しない。
着手条件：P1設計。EXEC-01/02の関連入力を利用。設計は並行可、実装は真正な実行経路と計測後。

永続構造、コピー、COW、参照カウント、一意性/生存期間/所有権解析、Arena、構造共有を比較する。型特殊化、非box化、破壊的更新、割当て/コピー削減、ループ/呼出し最適化の意味保存条件を定める。別名、旧値、等値、評価順、正常return/失敗、ghost消去を保持する。論理step/nest、共有budget、deadline/cancelを既存MVM契約通り維持し、暗黙の制限変更をしない。Tracer・証跡Checkerで計測し、導出経路を落とす最適化をしない。基本R4への必須実装条件にはしない。

[formal PR #49 N3](https://github.com/aabaa/mizar-evo-formal/pull/49#issuecomment-7273504844)：EXEC-05実測後の候補として、不変DAG/Continuation共有、FOL interning、文脈依存の代入memoization、依存範囲限定再利用を比較する。memo keyは式・代入/domain・束縛深さ・自由ID・署名/stage/文脈の該当する条件に厳密に対応させ、fresh snapshot/result/Pick ID、旧状態意味・capture回避を保持する。全occurrence/由来、VC/guard/supportの完全性、入力/環境/版変更時の正確な無効化を保つ。joinや式簡約は元義務との独立に正当化された意味対応/十分性を要求し、構造等値や未検査cacheで義務を落とさない。共有は同一部分構造に効くが異なるpathの全増大を解消するわけではなく、多項式サイズ保証・初期R4への必須最適化なし。PERF-B06/C03/C04/D04・既存VC所有者と連携し重複実装しない。

終了条件：英日設計、既存所有者への引継ぎ、未決事項と必要な後続契約をレビュー。実装・新構文・信頼基盤/受理方針変更・実行済み認定なし。VC53-E1、P6/P13、P10、PERF-A01、既存MVM gateを維持し、全体の新規dispatch gateを設けない。
