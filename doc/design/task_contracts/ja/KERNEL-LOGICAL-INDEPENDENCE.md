# Task KERNEL-LOGICAL-INDEPENDENCE: FOL証拠検査と言語固有の保証の分離

canonical English: [英語契約](../en/KERNEL-LOGICAL-INDEPENDENCE.md)。
Owner: [mizar-kernel](../../mizar-kernel/ja/00.crate_plan.md)。未着手。現行Kernelには一般のformula evidence検査に加え、CoreIr/CFGを参照するAlgorithm固有検査がある。既存P6の監査結果およびFOL出力境界設計を再利用し、論理的健全性、言語固有の規則、呼出し文脈、証明状態の保証を明確に分離する。未検証の前提やProducerへの検査移管で信頼境界を弱めない。モジュール/APIの分離で十分ならcrate分割は行わない。現行VC53/P6/P13の順序を変えず、修正は具体的な問題の確認後に限定する。
