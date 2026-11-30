# Task EXEC-03: メモリモデルと最適化

canonical English: [EXEC-03](../en/EXEC-03.md)。所有者・唯一の設計調整担当：[mizar-core](../../mizar-core/ja/00.crate_plan.md)。英語契約が範囲、設計成果物、後続テスト計画、既存所有者への引継ぎと検証条件を所有する。設計・計測計画のみで、実装・実行・受理・カバレッジの認定を追加しない。

[formal PR #49 N3](https://github.com/aabaa/mizar-evo-formal/pull/49#issuecomment-7273504844)：EXEC-05実測後の候補として、不変DAG/Continuation共有、FOL interning、文脈依存の代入memoization、依存範囲限定再利用を比較する。memo keyは式・代入/domain・束縛深さ・自由ID・署名/stage/文脈の該当する条件に厳密に対応させ、fresh snapshot/result/Pick ID、旧状態意味・capture回避を保持する。全occurrence/由来、VC/guard/supportの完全性、入力/環境/版変更時の正確な無効化を保つ。joinや式簡約は元義務との独立に正当化された意味対応/十分性を要求し、構造等値や未検査cacheで義務を落とさない。共有は同一部分構造に効くが異なるpathの全増大を解消するわけではなく、多項式サイズ保証・初期R4への必須最適化なし。PERF-B06/C03/C04/D04・既存VC所有者と連携し重複実装しない。
