# Reference Tracer 実行機能の棚卸し

canonical English: [capability-to-owner matrix](../en/tracer_computability.md)。Owner: [Core](00.crate_plan.md)。英語版を正本とする設計資料。定義元・実装状態・直接import・段階的fixture設計・既存所有者への限定的な引継ぎを記載する。言語変更、実装、実行済み・証明受理の主張は含まない。

[SubsetTrans の再確認](../en/tracer_computability.md#subsettrans-pilot-recheck)では、Formal #74・#75 の依存先の公開範囲、Algorithm の型検査、単一パッケージ内の複数ソース、有限データ操作の担当と未実装部分を区別する。
`Leaf` と `FolSignature` の読込み後、`terms` は依存先 12 件を含めて参照検査に到達する。Formal #86 の singleton は依存先 7 件を保った先頭 23 行で参照検査を通る。公開補題を含む完全ファイルからも Algorithm 単独で型検査と Core 変換に進む。object と set の恒等関数は未束縛の戻り値を拒否する。[通常ビルド](../../mizar-driver/ja/cli.md#public-set-transfers) は公開 Boolean 呼出しと set の線形な受け渡しに対応する。引数なしの呼出元と検査した定義からの構成子展開は比較用であり、グラフ演算、証明内ラベルの解決、`whole` と `terms` のシグネチャと構造体メンバー、実装と表現の対応は残る。

A-MAP では依存名を入れ替えても 2025 年版 `evo_foundation` と 2026 年版 `base` の Cargo 識別子は異なる。 `subset` と `truth`（現 `boolean`）のソースはバイト単位で一致するが、4 つの宣言の所有元は異なる。`subset` における所属関係の参照先はそれぞれ `miz_core.in` と `core.in` である。Nat・列・Option の表現の検査には、Base 側で relations・numeric・finite のソースと表現の検証要件を 2026 年版に対応させる必要がある。

§§3.0、20.9.5 に従い、Codegen の `nat_sequence::Validated` は全要素を検査したベクトルを所有する。追加時は新しい負値を変更前に拒否し、借用による取得では正確な添字を検査する。どちらも既存要素を再走査しない。生の入力は引き続き全件検査する。Foundation のグラフ対照に加え、不正な列、更新失敗、複製の独立性、巨大な添字を確認する。列長を倍増して反復追加・取得を測定し、時間の合否基準は設けない。

有限列の Rust 表現例では、機械語長の参照実装と Codegen の `nat-sequence` 機能による `Vec<rug::Integer>` の操作を比較する。空列に 0 を追加し、長さ 1、最終添字 0、添字 0 の `Some(0)` と添字 1 の `None` を確認する。`pc_get` はどちらも 0 を返す。A-MAP・A-NUM を経た A-DATA の Algorithm 実行と X-STD の追加・取得の証明は未達。
