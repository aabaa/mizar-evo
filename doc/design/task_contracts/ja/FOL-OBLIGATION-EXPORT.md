# Task FOL-OBLIGATION-EXPORT: FOL検証境界とProduction証明義務の出力

canonical English: [英語契約](../en/FOL-OBLIGATION-EXPORT.md)。
Owner: [mizar-vc](../../mizar-vc/ja/00.crate_plan.md)。未着手。固定mainの初期静的監査結果と実装前の詳細確認項目を正本に記録済み。既存VcSet/Core/handoffを再利用し、ATPに渡らない義務、側条件、前提・量化文脈、由来・依存・実際のKernel入力との対応を含む完全な出力境界を設計する。未対応の非FOL検査や不完全な出力を明示し、証明済み状態と混同しない。既存の開発ゲートと意味論を維持し、独立したTranslation Checkerとの接続を目的とする。まず設計レビュー、実装は真正なproducerが揃った範囲から行う。

[VC-PREMISE-ADMISSIBILITY](./VC-PREMISE-ADMISSIBILITY.md)・[DEF-INTRODUCTION-ORDER](./DEF-INTRODUCTION-ORDER.md)と連携し、前提ごとの意味論上の由来・適用文脈・変数/状態、宣言時環境、宣言/義務ID、署名段階・導入edge、直接/推移的依存と状態を実producerから出力する。欠落は不完全として明示し、内部整合性だけで正当性を主張しない。

[formal PR #47 B1/N2](https://github.com/aabaa/mizar-evo-formal/pull/47#issuecomment-7270804186)：既存出力契約に段階別妥当性・証跡対応を明記する。各実際の義務と検査結果/証跡を、そのsource event、署名 S_i、適格な背景 B_i（S_0で閉じた整形式の初期理論 B_0 と、それ以前に正当に導入された定義公理のみ）、宣言/義務/導入ID、旧新署名、導入条件、完全な文脈と共有assignment、選択前提の由来、直接/推移的supportに対応付ける。最終署名・最終理論やaccepted状態で旧段階の義務を代替せず、後発公理で自己の導入条件を正当化しない。条件付き生成と別途確立する段階別妥当性を区別し、最終署名での妥当性から旧署名での妥当性を推論するには独立に正当化されたモデル/reduct coverageが必要。変換・native/未対応経路を含む実際のproduction入力と証跡対応を出力し、欠落した背景/対応は不完全として扱う。Reference Checkerのidentity-only形式をproductionに強制しない。真正な段階付き定義経路が利用可能になれば、未来記号を含む背景、早すぎる公理、誤ったstage、証跡/request不一致を回帰検査する。既存の前提許容性・宣言順序の所有者、formal #19/#23/#24/#26と連携し、新規受理方針・全体replay・形式freeze・dispatch依存なし。
