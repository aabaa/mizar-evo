# Task KERNEL-LOGICAL-INDEPENDENCE: FOL証拠検査と言語固有の保証の分離

canonical English: [英語契約](../en/KERNEL-LOGICAL-INDEPENDENCE.md)。
Owner: [mizar-kernel](../../mizar-kernel/ja/00.crate_plan.md)。未着手。現行Kernelには一般のformula evidence検査に加え、CoreIr/CFGを参照するAlgorithm固有検査がある。既存P6の監査結果およびFOL出力境界設計を再利用し、論理的健全性、言語固有の規則、呼出し文脈、証明状態の保証を明確に分離する。未検証の前提やProducerへの検査移管で信頼境界を弱めない。モジュール/APIの分離で十分ならcrate分割は行わない。現行VC53/P6/P13の順序を変えず、修正は具体的な問題の確認後に限定する。

[PERF-D07](./PERF-D07.md)と協調し、SAT探索を論理TCBから除外する。FOL/CNF対応、文脈受理、native規則の保証は保持する。小規模な論理Kernelは研究目標であり、固定行数を受入条件にしない。参照Checkerの健全性だけで本体の検証済みを主張しない。

[前提許容条件監査](./VC-PREMISE-ADMISSIBILITY.md)・[定義導入順序監査](./DEF-INTRODUCTION-ORDER.md)と連携し、文脈/同一性の検査、sequentの論理的妥当性、実際の宣言・利用箇所における前提の意味論的正当性を分離する。不正なfalse前提を含む妥当な含意はソースの保証にならない。正当な局所矛盾仮定は保持する。独立検証が未成立の文脈受理は信頼仮定として明示し、論理Checkerにsource再解釈を無条件に追加しない。
