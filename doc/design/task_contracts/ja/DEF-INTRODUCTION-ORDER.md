# Task DEF-INTRODUCTION-ORDER: 宣言時Inhabitationと定義導入順序の監査

canonical English: [DEF-INTRODUCTION-ORDER](../en/DEF-INTRODUCTION-ORDER.md). Owner: [mizar-checker](../../mizar-checker/ja/00.crate_plan.md)。未着手の監査・設計。本体の不正受理は未再現。[formal PR #42 B2](https://github.com/aabaa/mizar-evo-formal/pull/42#issuecomment-7256558894)、既存仕様§7.8/§17.3.4に従う。
宣言時の可視環境・正規化された完全な型・Guard・Inhabitation・静的条件、旧署名での導入義務、正当化後の導入、後続利用を区別する。Mode RHSとFunctorの該当する引数・結果型を含め、後続Registrationや最終module環境による遡及的正当化を禁止する。完全な型キー・引数・宣言/義務ID・文脈の対応を保持する。未証明の登録・定義を受理済みにせず、独立参照側の条件付き生成と区別する。
Checker40/43/47、既存Mode/Cluster・VC所有タスクを再利用する。先行する正当なRegistration、後続・不可視・未証明・弱いキー・古いsnapshotの拒否、組込みsetの対照例を対応する真正な経路で検査する。未対応の一般化は明示し、欠陥確認時のみ所有crateの限定修正を計画する。現行開発順序、既存gate、言語仕様を変更しない。
