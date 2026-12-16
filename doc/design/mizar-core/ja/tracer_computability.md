# Reference Tracer 実行機能の棚卸し

canonical English: [capability-to-owner matrix](../en/tracer_computability.md)。Owner: [Core](00.crate_plan.md)。英語版を正本とする設計資料。定義元・実装状態・直接import・段階的fixture設計・既存所有者への限定的な引継ぎを記載する。言語変更、実装、実行済み・証明受理の主張は含まない。

[SubsetTrans の再確認](../en/tracer_computability.md#subsettrans-pilot-recheck)では、Formal #74・#75 の依存先の公開範囲、Algorithm の型検査、単一パッケージ内の複数ソース、有限データ操作の担当と未実装部分を区別する。
`Leaf` と `FolSignature` の読込み後、`terms` は依存先 12 件を含めて参照検査に到達する。未解決の参照と構造体メンバーの型検査が残る。
有限列の Rust 表現例では、機械語長の参照実装と Codegen の `nat-sequence` 機能による `Vec<rug::Integer>` の操作を比較する。空列に 0 を追加し、長さ 1、最終添字 0、添字 0 の `Some(0)` と添字 1 の `None` を確認する。`pc_get` はどちらも 0 を返す。A-MAP・A-NUM を経た A-DATA の Algorithm 実行と X-STD の追加・取得の証明は未達。
