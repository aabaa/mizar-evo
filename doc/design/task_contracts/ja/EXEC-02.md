# Task EXEC-02: 実行IRアーキテクチャ

canonical English: [EXEC-02](../en/EXEC-02.md)。所有者・唯一の設計調整担当：[mizar-core](../../mizar-core/ja/00.crate_plan.md)。設計・計測計画のみ。共有意味論とbackend別形式、最小R3/R4範囲、HOST-01 codec境界および除外事項は英語契約を参照。

[formal PR #47 N1/N2](https://github.com/aabaa/mizar-evo-formal/pull/47#issuecomment-7270804186)：runtime/Codec/consumer境界で比較request全体とresultの厳密な対応を要求し、部分binding・式の等値・row-pair basisの一致だけで再利用しない。独立input/output、完全なP/R、背景、stage/ID/文脈/assignment対応、expected binding、実際のChecker/実行コード/runtime/Codecの版、返却byte/resultをformal consumerで対応付け、不足/不一致を拒否する。内容IDと認証・意味論的妥当性を区別する。全requestの反復copyを避ける不変共有表現・検査済み内容IDは候補であり、hash方式・ABI・具体形式を決め打ちしない。EXEC-05の実測と、同一の適格入力、全gateの保存、依存・版変更時の正確な無効化、別requestへのstale再利用拒否を保証するrefinementのレビュー後に限り、検査済みReference・Bundle/適格性・Basisの再利用を検討する。保守的baselineを保持し、意味検査は各Algorithmの所有者に残す。未検査cache・信頼された成功flag・新規基盤・R3/R4 gateなし。
