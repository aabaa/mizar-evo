# Getting Started

> Canonical language: English. English canonical version: [../en/getting_started.md](../en/getting_started.md).

本ガイドは改稿中の言語仕様を紹介するものであり，現行実装が設計全体をサポートするとの主張ではない．導入・現行開発コマンドはリポジトリの [README](../../../README.md) を参照する．それらは開発系をビルドするコマンドであり，以下の全例を実行するものではない．

## 1. 数学宣言
型付き束縛，数学定義，証明文から始める．Functor は数学対象を表し，述語は論理式を形成する．明示型と実証明参照を用いる．次は反射律の概略導入例である．


```mizar
theorem Reflexive:
  for x being object holds x = x
proof
  let x be object;
  thus x = x;
end;
```

[第3–4章](./03.type_system.md)，[第13–16章](./13.term_expression.md) を読む．型付き証明 let には独立に受理した存在性を要するが，ガード付き全称量化自体はそうでない．空の可能性があるガードにはサンプルの object/assume/reconsider を用いる．

## 2. 型の定義と数学結果の再利用
Structure・属性・Mode・透明型エイリアスで数学をモデル化する．エイリアスは新構成子ではない．必要に応じ qua で明示ビューを選択し，値変更ビュー・格納変換を単なる等号としない．[第5–8章](./05.structures.md)，[第18–19章](./18.templates.md) を参照する．依存 import を明示し，記法の衝突時には修飾名を使う．

## 3. 実行可能 Algorithm
Algorithm は必須結果型，不変入力，初期化済み局所変数，明示返却を持つ．Rust 実装と独立に数学 requires・ensures を記述する．terminating は単なる有限進行でなく受理定義域での全許容実行正常返却を要求する．[第20章](./20.algorithm_and_verification.md) と [サンプル](./sample_codes.md) を参照する．


```mizar
definition
  let n be Nat;
  terminating algorithm identity_nat(n) -> Nat
    ensures result = n
  do
    return n;
  end;
end;
```

実行には受理算術・型・表現・実装対応を要する．純数学利用のために Native 依存のコンパイルを要求しない．

## 4. 計算証明と信頼
by computation は明示呼出しと任意の evidence:true を用い，付随 ensures 手順には run を要求する．検査器は生成器の実返却経路を証明せず命題を確立できる．証明証拠・仮定・通常実行検査を分離する．

通常引用と計算参照を混在できるが，明示要求した計算が失敗・未完了なら他の引用で十分でも当該正当化を拒否する．受理された未使用計算は許す（第16・20章）．


```toml
[package.metadata.mizar]
proof_evidence = false
optional_checks = false

[package.metadata.mizar.profile.publish]
proof_evidence = true

[package.metadata.mizar.profile.release]
proof_evidence = true
```

Cargo は Native ビルド・依存解決，検証器は数学 module 解決・証明方針を担う．dev は開発，publish は数学公開前検証，release はソフトウェアリリース前検証を対象とする．厳格 profile は SAT を含む実依存閉包の独立証拠を要求し，optional_checks は通常実行方針である．厳密 CLI・profile 選択は未確定である．[第20–23章](./20.algorithm_and_verification.md) を参照する．

## 5. Reflection と Rust 相互運用
生 expr は意味主張なしの構造操作を許し，意味付き expr of T は完全解釈・文脈添字を付加する．val は証明・ghost 専用であり，生等号を意味等号の証明に用いない．Reflection の対応は段階的であり例は設計検証例である．Rust は Cargo metadata の受理 Native Binding・Representation Mapping を使い，外部副作用は host が担う．[第13章](./13.term_expression.md)，[第20章](./20.algorithm_and_verification.md)，[第23章](./23.package_management_and_build_system.md) を参照する．

未束縛の意味付き入力について `let p,q be expr of Real;` は一つの環境グループ G を共有し，別の二つの let 文は独立グループを許す．論理的 for/ex も量化子単位の規則に従い，証明 let は量化されたグループを継承する．解釈表の同一視や異なる固定文脈の暗黙併合は行わない．複合オペランドは `val (p.x)`，意味値からの選択は `(val p).x` と書く．第13–16章と §20.5.3 を参照する．

## 次に読む資料
[章索引](./00.index.md)，[統合文法](./appendix_a.grammar_summary.md)，[優先順位](./appendix_b.operator_precedence.md)，[用語集](./appendix_c.glossary.md)，[コーディング規則](./appendix_d.recommended_coding_rules.md)，[注釈一覧](./appendix_e.annotation_quick_reference.md) を参照する．ガイド・例・統合文法は Phase 3 の検証を要し，パーサ検査・独立証明済みプログラムとはしない．
