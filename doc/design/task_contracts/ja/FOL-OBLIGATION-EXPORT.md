# Task FOL-OBLIGATION-EXPORT: FOL検証境界とProduction証明義務の出力

canonical English: [英語契約](../en/FOL-OBLIGATION-EXPORT.md)。
Owner: [mizar-vc](../../mizar-vc/ja/00.crate_plan.md)。未着手。固定mainの初期静的監査結果と実装前の詳細確認項目を正本に記録済み。既存VcSet/Core/handoffを再利用し、ATPに渡らない義務、側条件、前提・量化文脈、由来・依存・実際のKernel入力との対応を含む完全な出力境界を設計する。未対応の非FOL検査や不完全な出力を明示し、証明済み状態と混同しない。既存の開発ゲートと意味論を維持し、独立したTranslation Checkerとの接続を目的とする。まず設計レビュー、実装は真正なproducerが揃った範囲から行う。

[VC-PREMISE-ADMISSIBILITY](./VC-PREMISE-ADMISSIBILITY.md)・[DEF-INTRODUCTION-ORDER](./DEF-INTRODUCTION-ORDER.md)と連携し、前提ごとの意味論上の由来・適用文脈・変数/状態、宣言時環境、宣言/義務ID、署名段階・導入edge、直接/推移的依存と状態を実producerから出力する。欠落は不完全として明示し、内部整合性だけで正当性を主張しない。
