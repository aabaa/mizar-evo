# Task VC-PREMISE-ADMISSIBILITY: Production検証経路の前提許容条件監査

canonical English: [VC-PREMISE-ADMISSIBILITY](../en/VC-PREMISE-ADMISSIBILITY.md). Owner: [mizar-vc](../../mizar-vc/ja/00.crate_plan.md)。未着手の監査タスク。本体の不正受理は未再現。[formal PR #42 B1](https://github.com/aabaa/mizar-evo-formal/pull/42#issuecomment-7256558894)への対応。
Checker/Core/VCからATP、Kernel、Proof受理、Cache再利用まで、前提の意味論上の由来、正確な論理式・Guard、スコープ、変数・状態、署名・環境、依存ID・状態を確認する。同一性やハッシュ検査だけで正当性を保証しない。先行する未証明命題の条件付き利用と受理済み事実を分離し、登録・定義の既存activation規則を維持する。
不正なfalse前提、先行命題経由の混入、文脈漏出、Guard・依存欠落、早過ぎる定義公理、古いCacheを負例とし、正当な矛盾仮定・条件付き依存を正例とする。対応済みの真正な経路で検証し、未対応は明示する。FOL出力・Kernel独立化と連携し、既存VC32–40/P6の監査・実装を再利用。具体的な欠陥に限って所有crateで修正を計画し、既存gate・順序を変えない。
