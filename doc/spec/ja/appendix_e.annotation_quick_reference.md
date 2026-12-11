# 付録 E. 注釈クイックリファレンス

> Canonical language: English. English canonical version: [../en/appendix_e.annotation_quick_reference.md](../en/appendix_e.annotation_quick_reference.md).

本付録は Mizar Evolution ソースファイルで用いる注釈形式についての非規範的なクイックリファレンスである．規範的な構文と意味論は，[第 2 章、§2.9](./02.lexical_structure.md#29-コメントと注釈)、[第21章](./21.source_code_annotation_and_atp.md)、[第22章](./22.error_handling_and_diagnostics.md)、および [第 24 章、§24.1](./24.documentation_generation.md#241-ドキュメントのコメント構文) で定義されています。

* [E. 注釈のクイックリファレンス](#付録-e-注釈クイックリファレンス)
  * [E.1 注釈コンテキスト](#e1-注釈コンテキスト)
  * [E.2 ステートメント、項目、診断形式](#e2-ステートメント項目診断形式)
  * [E.3 ライブラリの注釈](#e3-library-の注釈)
  * [E.4 ドキュメントタグ](#e4-ドキュメントタグ)
  * [E.5 開発ガイダンス](#e5-開発ガイダンス)

## E.1 注釈コンテキスト

|コンテキスト |表面形状 |典型的な配置 |主な用途 |参照 |
|---|---|---|---|---|
|ステートメント/項目の注釈 | `@name` または `@name(...)` |注釈対象の項目または source 位置の直前 |証明ヒントとレンダリングヒント |第2章、第21章、第22章 |
|単独診断 annotation | `@show_type(expr)`, `@eval(expr)` |独立した source item として配置 |診断と検証時評価 |第21章 |
|library の注釈 | `@[label, ...]` |定義、定理、または登録の直前 |証明探索用の安定したメタデータ ラベル |第21章 |
|ドキュメントタグ | `:::` 内の `@name ...` コメント |ドキュメントコメント段落の最初のtoken |構造化された生成ドキュメント |第24章 |

注釈名は、ステートメントおよび項目の注釈の言語レジストリによって固定されます。 `:::` コメント内のドキュメント タグは、ドキュメント ジェネレーターによって処理されます。認識されないドキュメント タグは、検証器によって拒否されずにスルーされます。

## E.2 ステートメント、項目、診断形式

|注釈 |フォーム |適用対象 |効果 |
|---|---|---|---|
| LaTeX レンダリング | `@latex("...")` | `func`、`pred`、`mode`、または `attr` 定義の直前 |ドキュメントおよび IDE 表示に推奨される数学的レンダリングを提供します。 |
|証明のヒント | `@proof_hint(...)` | `by` ステップ、`thus` ステートメント、または `proof ... end` ブロックの直前 |次の証明義務の ATP 証明検索を制限または構成します。 |
| 証明目標を表示 | `@show_thesis` | 証明位置 | 現在の証明目標を情報診断として出力する． |
| 解決結果を表示 | `@show_resolution` | 受理済み項目・文の直前 | 全適格解決済み出現の位置と解決詳細をソース順に報告する． |
|型を表示 | `@show_type(expr)` |単独診断 item | `expr` の推論された型をバインドせずに出力します。 |
| 式評価 | `@eval(expr)` | 受理文脈での単独診断 | 具体評価可能なら結果，それ以外は型・利用不能を報告．証明証拠ではない． |
| 警告抑制 | `@suppress(Wnnnn)` | 対応警告範囲 | 診断のみを抑制し，証明・方針義務を免除しない． |

`@show_type(expr)` と `@eval(expr)` は単独診断形式です。後続の宣言や文に
annotation として付与されることはありません。

`@proof_hint` は、カンマで区切られたオプションを受け入れます。

|オプション |例 |意味 |
|---|---|---|
| `max_axioms` | `@proof_hint(max_axioms: 32)` |注釈付きステップの ATP に送信される公理の数を制限します。 |
| `timeout` | `@proof_hint(timeout: 60)` |指定義務の各 ATP backend の時間上限（秒）を設定する．計算 timeout（ms）とは別． |
| `solver` | `@proof_hint(solver: vampire)` |ステップのbackend ソルバーを選択します。 `auto` はデフォルトのポートフォリオ ポリシーを使用します。 |

例:

```mizar
@latex("\\gcd(a,b)")
func GcdDef: gcd(a, b) -> Nat means ...;

@proof_hint(max_axioms: 32, solver: vampire)
thus thesis by GroupAssoc, GroupIdentity;

@show_type(total + x)
@eval(factorial(10))
```

## E.3 library の注釈

library の注釈は、証明検索で使用するために、定義、定理、または登録に安定したラベルを付けます。

```ebnf
library_annotation ::= "@[" label_list "]" ;
label_list         ::= label_name { "," label_name } ;
label_name         ::= label_identifier [ "(" annotation_args ")" ] ;
annotation_args    ::= annotation_arg { "," annotation_arg } ;
annotation_arg     ::= identifier | nat_literal | string_literal ;
```

例:

```mizar
@[label, category("algebra")]
theorem Union_empty_right:
  X \/ {} = X by ...;

@[category("set")]
registration
  let X be set;
  reduce UnionEmpty: X \/ {} to X;
  reducibility proof ... end;
end;
```

上記のアノテーションは例示です。組み込み検証器の動作は、言語または実装によって認識されるアノテーションに対してのみ定義されます。追加のアノテーションはlibraryによって登録され、組み込み検証器によって無視される場合があります。リダクションの優先順位はアノテーションでは制御しません。自動規則選択は §17.6.4 で定義されます。

## E.4 ドキュメントタグ

ドキュメント タグは、`:::` ドキュメント コメント内に表示されます。これらは証明チェッカーではなく、`mizar doc` によって解釈されます。

|タグ |フォーム |意味 |
|---|---|---|
|パラメータ | `@param name` | `name` という名前の 1 つのパラメータを文書化します。 |
|戻り値 | `@returns` |戻り値を文書化します。 `result` は戻り値を指します。 |
|前提条件の散文 | `@requires` |前提条件を散文で説明し、形式的な `requires` を補足します。 |
|事後条件散文 | `@ensures` |散文で事後条件を説明し、形式的な `ensures` を補足します。 |
|も参照してください。 `@see ref` |別の項目、セクション、または URL への相互参照を追加します。 |
|導入バージョン | `@since version` |アイテムが導入されたバージョンを記録します。 |
|廃止 | `@deprecated version` | `version` 以降、項目を非推奨としてマークします。次のテキストがメッセージを示しています。 |

例：

```mizar
definition
  let a be Nat;
  ::: Returns its input.
  ::: @param a  the input
  ::: @returns  the same natural number
  ::: @ensures result = a
  terminating algorithm identity_nat(a) -> Nat
    ensures result = a
  do
    return a;
  end;
end;
```

## E.5 開発ガイダンス

|目標 |優先する |
|---|---|
|overloadの曖昧さを解消する |修飾名、明示的なtemplate引数、または `qua`。意味論を変更するためにアノテーションに依存しないでください。 |
|証明状態を探索する | `@show_thesis`、`@show_type`、`@show_resolution`。 |
|計算可能な値を検査する | `@eval(expr)`、式が計算可能であると予想される場合のみ。 |
|チューン証明探索 | `@proof_hint`、実用範囲が最小。 |
|レンダリングされた表記を改善する |エクスポートされたシンボルの `@latex`。 |
|パブリック API を文書化する |構造化ドキュメントタグを含む `:::` コメント。 |
|ノイズの多い診断をサイレントにする | `@suppress`、範囲が狭く、できれば一時的なもの。 |

注釈は意味的に中立です。注釈を削除すると、診断、レンダリング、証明探索のパフォーマンス、または文書化に影響する可能性がありますが、source の論理的な意味を変更してはなりません。

証明証拠・信頼方針は注釈ではなく，第20章の計算オプション・第23章の検証設定に従う．抑制・ヒント・診断結果・散文タグは未解決・単なる外部報告を受理証明に変えない．例は概略であり利用前に実スコープ・metadata を検証する．
