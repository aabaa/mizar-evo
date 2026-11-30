# Task EXEC-02: 実行IRアーキテクチャ

canonical English: [EXEC-02](../en/EXEC-02.md). Owner: [mizar-core](../../mizar-core/ja/00.crate_plan.md)。未着手の設計・計測計画。設計調整担当：[mizar-core](../../mizar-core/ja/00.crate_plan.md)。既存実装所有者は変更しない。
着手条件：P0設計。EXEC-01の関連決定とR2/Core/CFGを利用し、R3-Q1・Doc18/21の対応する設計確定前に調整。

採用方針C：共通の実行意味論・値表現対応契約を持ち、MVM命令/Artifact形式とNative/Extraction形式は分離する。checked Core/CFGから共有可能な型付きIR・loweringの範囲を比較し、新規IR型・crate・共通保存形式を先に強制しない。MVMのpartialと抽出のterminating profile、局所状態・呼出し・ghost消去・失敗・資源制限・由来を区別する。R3-Q1の具体形式は未決のまま、関連設計をfreeze前に確定する。Extraction完成をR3/R4の依存条件にせず、既存の証拠/loader/受理境界を維持する。

[formal PR #45](https://github.com/aabaa/mizar-evo-formal/pull/45#issuecomment-7267387281) H1のCodec要件：薄いHostと実際のMVM/抽出runtime間の独立版管理された値Codec/ABI・decoder信頼境界をEXEC-01の抽象値対応に基づき整理する。Backend実行形式、データ輸送形式、意味recordを区別し、数学的契約を共有しても具体形式を強制しない。request/result、Codec、runtime、実行コードの版・IDの厳密な対応を要求し、不足/不一致は意味結果なしで拒否する。TR-01 framingを維持し、AST検査・型・FOL対応・証明判断は意味処理側に残す。真正なruntime round tripと対応レビュー前にCodec ID/ABIや受理を捏造しない。既存R3/R4・受理方針を変更しない。

終了条件：英日設計、既存所有者への引継ぎ、未決事項と必要な後続契約をレビュー。実装・新構文・信頼基盤/受理方針変更・実行済み認定なし。VC53-E1、P6/P13、P10、PERF-A01、既存MVM gateを維持し、全体の新規dispatch gateを設けない。
