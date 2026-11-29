# Task RESOLVE-VARIABLE-LABEL-NAMESPACE: 変数名と命題ラベルの独立した名前空間

canonical English: [英語契約](../en/RESOLVE-VARIABLE-LABEL-NAMESPACE.md)。未着手。2026-11-29のowner決定として、変数と命題ラベルは同時に可視であっても同名を許容する。項と引用の文脈で別々に解決し、異なる役割へのfallbackは行わない。同種の重複禁止・変数shadowing・ラベル可視性規則は維持する。既存R-017/R-018の実装を確認し、第4・15・16章の英日仕様と回帰テストを整備する。実装修正は実際の不一致がある場合に限る。定義ラベル等への一般化は対象外。詳細は英語契約を参照。

Owner: [resolver](../../mizar-resolve/ja/00.crate_plan.md)。
