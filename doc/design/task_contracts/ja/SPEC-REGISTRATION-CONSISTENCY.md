# Task SPEC-REGISTRATION-CONSISTENCY: Registrationの文法・例示の整合性

canonical English: [英語契約](../en/SPEC-REGISTRATION-CONSISTENCY.md)。
Owner: language specification, with [parser](../../mizar-parser/ja/00.crate_plan.md) review if needed.契約凍結済み（仕様文書を扱う full tier）。Mizar-evo-formal PR #36 のT3を受け、第17章§17.2の略記文法と§17.10・A.17のパラメータ宣言・annotationの扱い、第6章§6.8.4のラベルと `for` の欠落を点検する。英日第6・17章とA.17を同期し、完全な構文例と模式例を区別する。既存の文法・意味論・正当性証明・活性化順序は変更しない。正式文法間の不整合は既存仕様・Parserを確認し、未解決事項はowner判断へ戻す。変更例は可能な範囲で既存Parserにより構文確認し、証明受理と区別して報告する。詳細は英語契約を参照。
