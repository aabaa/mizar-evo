# Source sequent checking

英語正本: [source_sequent](../en/source_sequent.md)。

`check_source_sequent` は実パーサー witness と現行 disk を照合した source context を
必須とする。構造だけの lowering はこの context を持たない。完全な定義・定理構造と
source symbol environment を再検査し、不変な `SourceSequentCheck` を返す。
primitive は processor 所有の object、set、membership identity のみであり、
競合する root や未対応構文は結果を生成する前に拒否する。綴りだけで意味を与えない。

結果は source/module、解決済み述語・定理 symbol、source range、scope ごとの
binding 型、formula/term occurrence table を公開する。id は結果内で局所的であり、
formula は既存 `FormulaKind` を使う。量化には明示的な型 guard、述語展開には
guarded iff を保持する。引用した定義だけを前提に含める。
consumer はこの不変な結果から lowering し、候補データとの一致を再検査する。

証明を受理する経路ではない。一般 root 選択、import した定義、Kernel の候補証拠検査は
各所有 phase に残す。テストは実際の Base client、包含削除、前提権限と上限、
競合、型、provenance、束縛変数名の変更、決定性を検査する。
