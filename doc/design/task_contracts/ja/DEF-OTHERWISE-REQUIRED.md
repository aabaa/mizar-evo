# Task DEF-OTHERWISE-REQUIRED: 条件付き定義の otherwise 必須化
正本は[英語契約](../en/DEF-OTHERWISE-REQUIRED.md)。未着手。Mizar-evo-formal PR #41 D2に対するowner決定。
条件付き term/formula definiens（1個以上の if 分岐）は otherwise を必須とする。通常の定義、Algorithmのif/match等は変更しない。定義域は引数の型Guardと明示的assume（対応する構文に限る）で定まり、分岐条件で暗黙に狭めない。残余分岐は全明示条件の論理和の否定。重複する明示分岐の一致は従来どおりconsistencyで保証し、先勝ち規則を導入しない。Coverageは構文上保証し、新規予約語・独立Coverage義務を追加しない。既存の存在性・一意性・型・定義域・その他の正当性義務は保持する。Expansion Policyによる定義域の変更は認めない。
英日第6・9・10・16章、Appendix A、該当する文法・設計文書を同期し、全適用箇所を確認する。Parserでotherwise欠落を拒否し、回復ASTを受理しない。CHECKER257B4と既存Core/VCを再利用し、残る意味論統合は既存ownerに引き継ぐ。通常定義とAlgorithmの回帰を含む実ソース正負例を追加する。MML移植時に勝手なデフォルト値・assumeを追加しない。旧Mizarの健全性不具合は未確定。既存dispatch gateは維持。詳細な受入条件は英語契約参照。
