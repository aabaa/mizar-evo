# Source sequent lowering

英語正本: [source_sequent](../en/source_sequent.md)。

`lower_source_sequent` は不変な Checker 結果から、scope を持つ変数、source occurrence、
検査済み formula edge を実際の Core table に変換する。primitive identity、型 guard、
定義の iff、閉じた量化定理、正確な引用、source map を保持する。
root provenance は raw input map を含む取得済み source context 全体を束縛し、
表示 formula が同じでも source identity の変化を保持する。
import した出現の Core anchor は引用側の範囲とし、provenance には元宣言の
symbol と source range を残す。定義の根には定理とは別に定義元の context を記録する。
定理は自動証明待ちであり、定理 obligation を生成する。受理済み状態にはしない。
引用した定義だけを obligation context に含める。
既存 VC 生成器がこの通常の Core graph を消費する。ATP は問題を組み立てる前に
lowering と VC 生成の完全一致を再検査する。表示された formula が同じだけでは
source や context を認証できない。

また [ローカル定義列](../../mizar-checker/ja/source_sequent.md) とその項目・式・証明手順の型を変更せず再公開し、Kernel が直接検査する。この経路から ATP 前提は生成しない。
