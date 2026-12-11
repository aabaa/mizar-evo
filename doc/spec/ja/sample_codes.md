# サンプルコード

> Canonical language: English. English canonical version: [../en/sample_codes.md](../en/sample_codes.md).

以下は仕様の設計検証例であり，テスト済みライブラリ module ではない．名前のある型・数学演算・表現・必要補題を受理して import したと仮定する．省略した証明義務は残り，暗黙の証明済みを主張しない．学習順序は [Getting Started](./getting_started.md) を参照する．[従来の代数・ライブラリ概略](https://github.com/aabaa/mizar-evo/blob/f227197a59c81bd0f31488962e2e4dc6ff0c6541/doc/spec/ja/sample_codes.md) は Git 履歴に移行資料として保持し，現行例とはしない．

## 1. 数学定義と証明
数学 functor は実行手続きではない．等式は受理定義と算術事実から従う．


```mizar
definition
  let n be Nat;
  func DoubleDef: Double(n) -> Nat equals n+n;
end;

theorem DoubleZero:
  Double(0) = 0 by DoubleDef;
```

## 2. Structure と依存型エイリアス


```mizar
definition
  struct Point where
    field x -> Integer;
    field y -> Integer;
  end;

  struct ColoredPoint where
    field x -> Integer;
    field y -> Integer;
    field color -> Nat;
  end;
  inherit ColoredPoint extends Point;
end;
```

継承対応を確立する必要があり，共有フィールド名から同一値を推論しない．受理 ColoredPoint c に対し c qua Point は受理ビュー，c.Point または the Point of c は明示 reduct 構成である．Algorithm 型付き束縛は実正規化格納値を用いる（§20.1.2）．


```mizar
definition
  let G be Group;
  public type Elem[G] = Element of G;
  type E = Element of G;
  let x be E;

  func IdentityDef: identity_value(x) -> E equals x;
end;
```

Group と Element 対応は例示ライブラリ宣言である．定義内エイリアスは字句スコープを持ち，明示 public は外部依存をすべて列挙する．G をインターフェースに持たない public type Bad = Element of G は拒否する．エイリアス宣言だけのための存在証明は要求しない．
## 3. Algorithm と厳密計算証拠


```mizar
definition
  let n be Nat;
  terminating algorithm double_nat(n) -> Nat
    ensures result = Double(n)
  do
    return n+n;
  end;
end;

theorem DoubleThree: Double(3) = 6
  by computation(double_nat(3), evidence: true);
```

契約には静的証明を要する．定理は適切な独立証拠で具体結果を使うか，厳密目標を通常証明する．Double は double_nat の実行で定義されない．


```mizar
definition
  let n be Nat;
  terminating algorithm count_to(n) -> Nat
    ensures result = n
  do
    var cnt := 0 be Nat;
    for i = 1 to n do
      invariant cnt <= n;
      invariant i >= 1;
      invariant cnt = i - 1;
      cnt := cnt+1;
    end;
    return cnt;
  end;
end;
```

最初の不変条件は境界状態，i 依存のものは実入口に関する．n=0 ではループ添字が存在せず，架空の枯渇 i は用いない．
## 4. 一般 Algorithm


```mizar
definition
  let T be type;
  let x be T;
  terminating algorithm identity[T](x) -> T
    ensures result = x
  do
    return x;
  end;
end;
```

厳密受理型・表現・格納法則が実行可能性を決める．型仮引数から任意型の存在・実行表現を推論しない．Template の Algorithm 実引数は明示宣言参照である（§18.8.4）．
## 5. ガード付き論理量化


```mizar
theorem Guarded:
  for x being object st x is T holds P(x)
proof
  let x be object;
  assume A1: x is T;
  reconsider y = x as T by A1;
  thus thesis by ...;
end;
```

T・P と最終証明を概略とする証明骨格である．object の束縛に T の存在は不要であり，正当化した reconsider は実際の x とそのガードを用いる．空虚な前提から独立型付き証人を生成しない．
## 6. Reflection


```mizar
definition
  let p, q be expr;
  algorithm expr_or(p,q) -> expr
  do
    return p or q;
  end;
end;
```

生論理ヘッドはデータを構成し，生オペランドは論理式とは限らない．概略の生 NNF 分岐：


```mizar
case not (p & q) do
  return (not p) or (not q);
end;
```

CNF/NNF では構文整形式性と原子付値下の同値性を証明し，一階変換は別のモデル・シグネチャ条件を要する．受理意味グループについて：


```mizar
definition
  let p, q be expr of Real;
  algorithm expr_add(p,q) -> expr of Real
  do
    return p+q;
  end;
end;
```

一つのパラメータ宣言 let により宣言共通 G を用い，互換拡張 I，固定実数加算対応，厳密出力ガードを要する．異なる G は事前の明示対応を要求する．一方，次の模式的宣言は独立に束縛された G 値を許し，値の不等を要求しない：

```mizar
let p be expr of Real;
let q be expr of Real;
```

構造比較には独立添字付きの値（または生 expr）を利用できるが，意味付き結合には適用可能な共有文脈または明示対応を要する．`type E = expr of Real;` の開いたグループは展開右辺と同様に束縛する．`let p,q be E;` は G を共有し，別々の let 文では一致を要求しない．固定済み依存を保持する．対応する for 量化子と証明導入について第14–16章を参照する．これらは束縛の模式的検証例であり，検査済みの完全モジュールではない．

受理 Binder 照合内の記号微分の積分岐：


```mizar
case p * q do
  const fp := (x |-> p) as expr;
  const fq := (x |-> q) as expr;
  const dp := expr_differentiate(fp);
  const dq := expr_differentiate(fq);
  return x |-> (dp.x * q + p * dq.x);
end;
```

x は捕捉した完全 Binder 頭部，p,q は新規捕捉であり，再構築は C と実定義域を保持する．全再帰入力・出力意味・積微分法則を証明する．詳細は §20.12 を参照する．段階的 Reflection の設計例である．
## 7. 証明・通常実行の方針

通常の証明参照は混在できる．例：`thus P by A1, computation(f(x)), A2;`（名称はすべて模式的）．各明示計算を受理しなければならず，失敗・未完了・必要証拠不足なら A1 と A2 のみで十分でも正当化を拒否する．受理済みの未使用計算は許す．

次の節は一つの Algorithm でなく独立な代替形である．


```mizar
ensures Q
ensures Q by computation(check_q(result), run: mandatory)
ensures Q by computation(check_q(result), run: optional)
ensures Q by computation(check_q(result), run: certificate_only)
unsafe ensures Q
unsafe ensures Q by computation(check_q(result), run: optional)
unsafe ensures Q by computation(check_q(result), run: certificate_only)
```

Q・check_q は概略である．付随手順には全節受理証明を要し，run は通常実行検査，evidence は独立証拠最低要件を決める．付随手順の run 欠如・重複オプション・unsafe mandatory・通常証明の run は不正である．


```toml
[package.metadata.mizar]
proof_evidence = false
optional_checks = false

[package.metadata.mizar.profile.publish]
proof_evidence = true

[package.metadata.mizar.profile.release]
proof_evidence = true
```

合意済み設定方針であり，厳密 profile 選択・metadata 検証は実装契約である．厳格な利用側は局所証明状態ラベルでなく，独立 SAT 証拠を含む実依存を検査する．
## 8. Rust Mapping と診断


```toml
[[package.metadata.mizar.representation]]
type = "geometry.Point"
rust = "geometry::Point"
new = "crate::adapters::new_point"

[package.metadata.mizar.representation.get]
x = "crate::adapters::get_x"
y = "crate::adapters::get_y"

[package.metadata.mizar.representation.set]
x = "crate::adapters::set_x"
y = "crate::adapters::set_y"
```

Adapter パスと Rust 型は例示である．new/get/set 対応・完全ガード，安定した read 寿命，値保存 move/Clone を確立し，Rust 型から数学的正当性を推論しない．数学 requires は呼出側の責任，安全 API の安全性は提供側の義務である．


```mizar
@show_type(double_nat(3))
@eval(double_nat(3))
```

診断は証明事実を確立しない．[付録E](./appendix_e.annotation_quick_reference.md) を参照する．全断片はテスト済み例として公開する前にパーサ・証明・実行・ライブラリ検証を要する．
