# Task EXEC-01: 実行時値表現

正本は[英語契約](../en/EXEC-01.md)。未着手の設計・計測計画。設計調整担当：[mizar-core](../../mizar-core/ja/00.crate_plan.md)。既存実装所有者は変更しない。
着手条件：P0設計。R3の対応する値形式確定前。Checker・VC・Artifact・Docと連携。

数学的値と実行可能な有限値の対応、定義域・等値・操作・変換・型と計算可能性を設計する。Nat/Integerの小整数非box化と正確な多倍長fallback、Boolean、Tuple/Record、Sequence、有限Set/Map、AST/DAG等を候補比較する。整数意味・添字・外延的等値・重複・値の不変性を保持し、任意集合の列挙や暗黙の有限精度化をしない。TRACER-COMPUTABILITY-REQUIREMENTSと連携し、解決済み定義IDに基づく対応証明と境界テストを整理する。最小R3/R4 profileを優先し、MML全移植を前提としない。

[formal PR #45](https://github.com/aabaa/mizar-evo-formal/pull/45#issuecomment-7267387281) H1のCodec要件：正確なbyte列、任意精度整数/ordinal、pair/tag/record ID、外延的有限集合、順序と重複を保つ列、一意keyのMapを含む有限値のlossless対応を定義する。decode(encode(x))=xは抽象値の等値でありheap表現の一致ではない。不正/未知/重複key、資源制限、未対応値を区別して拒否する。正準wireと高速な内部表現を比較し、単一の内部encodingを強制しない。構文field viewやbyte-hex captureを値Codecと見なさず、decodeからsource fidelity・意味検査・受理を推論しない。EXEC-02・formal #18/#20と連携し、新規runtime gateなし。

[formal PR #49 N1/N3](https://github.com/aabaa/mizar-evo-formal/pull/49#issuecomment-7273504844)：数学的なFOL木値・展開occurrence数と、物理的不変DAG node・interned IDを区別する。構成子/arity・子の順序・束縛深さ・自由ID文脈、capture回避操作と表現間の外延的構造等値を保持し、hash/pointer一致のみを意味論的根拠にしない。式を共有してもsource occurrence・VC/rule/edge・stage・状態/path・旧値snapshot・依存の由来を別に保持する。分岐Continuation・反復代入で共有候補をEXEC-03/05・既存Core/VC所有者と比較する。表現/refinementの設計要求であり、新構文・必須primitive・production/referenceの共通IRを強制しない。

終了条件：英日設計、既存所有者への引継ぎ、未決事項と必要な後続契約をレビュー。実装・新構文・信頼基盤/受理方針変更・実行済み認定なし。VC53-E1、P6/P13、P10、PERF-A01、既存MVM gateを維持し、全体の新規dispatch gateを設けない。
