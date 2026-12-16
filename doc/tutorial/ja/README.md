# 最初の証明を読む ― 包含関係の推移律

[6行のソースを開く](https://github.com/aabaa/mizar-evo-mml/blob/817e661c0478ba2f7213c3c38c155d8c092fe233/mathematics/set_theory/inclusion/subset_trans.miz) · [検証記録](https://github.com/aabaa/mizar-evo-mml/blob/817e661c0478ba2f7213c3c38c155d8c092fe233/reports/inclusion.md) · [English](../en/README.md)

X のすべての要素が Y に属し、Y のすべての要素が Z に属するとき、なぜ X のすべての要素は Z に属するのでしょうか。

## ソースを順に読む

1. `import base.subset` で部分集合の定義を読み込みます。`X c= Y` は X が Y の部分集合であることを表し、X と Y が等しい場合も含みます。
2. `theorem SubsetTrans` で定理に名前を付けます。`for X, Y, Z being set` で任意の三つの集合を導入します。
3. `st` の後に二つの仮定を `&` でつなげて書きます。`holds` の後の `X c= Z` が結論です。
4. `by SubsetDef` で部分集合の定義を引用します。X の要素を一つ任意に取ると、第一の仮定からその要素は Y に属し、第二の仮定から Z に属します。

## 仮定を一つ外してみる

第二の仮定 `Y c= Z` を外しても、結論は成立するでしょうか。

<details>
<summary>反例を見る</summary>

X = Y = {∅}、Z = ∅ とします。空集合 ∅ は X と Y の要素ですが、Z には要素がありません。したがって X は Y の部分集合ですが、Z の部分集合ではありません。

</details>

## 検証済みの範囲

リンク先の MML 移植試験では、別モジュールの定義を読み込んだこの定理が厳格検証を通り、LRAT 証跡も独立に検査されました。第二の仮定を外した例では Vampire が `CounterSatisfiable` を返しました。使用した処理系と依存関係の版は検証記録を参照してください。この教材はインストールせずに読めます。

[定理と証明](../../spec/ja/16.theorems_and_proofs.md) · [文書一覧](../../README.md)
