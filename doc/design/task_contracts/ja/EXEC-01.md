# Task EXEC-01: 実行時値表現

canonical English: [EXEC-01](../en/EXEC-01.md). Owner: [mizar-core](../../mizar-core/ja/00.crate_plan.md)。未着手の設計・計測計画。設計調整担当：[mizar-core](../../mizar-core/ja/00.crate_plan.md)。既存実装所有者は変更しない。
着手条件：P0設計。R3の対応する値形式確定前。Checker・VC・Artifact・Docと連携。

数学的値と実行可能な有限値の対応、定義域・等値・操作・変換・型と計算可能性を設計する。Nat/Integerの小整数非box化と正確な多倍長fallback、Boolean、Tuple/Record、Sequence、有限Set/Map、AST/DAG等を候補比較する。整数意味・添字・外延的等値・重複・値の不変性を保持し、任意集合の列挙や暗黙の有限精度化をしない。TRACER-COMPUTABILITY-REQUIREMENTSと連携し、解決済み定義IDに基づく対応証明と境界テストを整理する。最小R3/R4 profileを優先し、MML全移植を前提としない。

終了条件：英日設計、既存所有者への引継ぎ、未決事項と必要な後続契約をレビュー。実装・新構文・信頼基盤/受理方針変更・実行済み認定なし。VC53-E1、P6/P13、P10、PERF-A01、既存MVM gateを維持し、全体の新規dispatch gateを設けない。
