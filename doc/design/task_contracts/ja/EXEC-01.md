# Task EXEC-01: 実行時値表現

canonical English: [EXEC-01](../en/EXEC-01.md).
Owner・設計調整担当：[mizar-core](../../mizar-core/ja/00.crate_plan.md)。既存実装所有者は変更しない。
設計・計測計画は完了、実装は引き続き延期。納品範囲・状態・制約は英語契約を正本とする。

[formal PR #45](https://github.com/aabaa/mizar-evo-formal/pull/45#issuecomment-7267387281) H1のCodec要件：正確なbyte列、任意精度整数/ordinal、pair/tag/record ID、外延的有限集合、順序と重複を保つ列、一意keyのMapを含む有限値のlossless対応を定義する。decode(encode(x))=xは抽象値の等値でありheap表現の一致ではない。不正/未知/重複key、資源制限、未対応値を区別して拒否する。正準wireと高速な内部表現を比較し、単一の内部encodingを強制しない。構文field viewやbyte-hex captureを値Codecと見なさず、decodeからsource fidelity・意味検査・受理を推論しない。EXEC-02・formal #18/#20と連携し、新規runtime gateなし。

[formal PR #49 N1/N3](https://github.com/aabaa/mizar-evo-formal/pull/49#issuecomment-7273504844)：数学的なFOL木値・展開occurrence数と、物理的不変DAG node・interned IDを区別する。構成子/arity・子の順序・束縛深さ・自由ID文脈、capture回避操作と表現間の外延的構造等値を保持し、hash/pointer一致のみを意味論的根拠にしない。式を共有してもsource occurrence・VC/rule/edge・stage・状態/path・旧値snapshot・依存の由来を別に保持する。分岐Continuation・反復代入で共有候補をEXEC-03/05・既存Core/VC所有者と比較する。表現/refinementの設計要求であり、新構文・必須primitive・production/referenceの共通IRを強制しない。
