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

`check_module_references` は別途 `ModuleResolver` から entry module の元の参照箇所を
取得する。import 先の package/module identity と symbol anchor から元の述語・定理・
Algorithm 宣言を選び、呼出し側が用意した signature は使わない。二項述語の仮引数は
pattern 順、Algorithm は parameter 順であり、定義の外側の束縛から object/set 型を
得る。仮引数の重複、template、複合型、複合実引数はこの限定 profile の対象外とする。
単純な実引数には外側の束縛が必要で、set から object への widening のみを認める。
個数違反は `checker.arity`、束縛・型違反は `checker.operand-type`、未対応の適用構造は
`checker.unsupported-application` とする。membership は解決済み core identity を使う。
引用は証明本体を調べずに対象宣言を照合する。同じ occurrence table を返すこの検査は、
証明・contract・本体の妥当性検査・実行の受理権限を与えない。
