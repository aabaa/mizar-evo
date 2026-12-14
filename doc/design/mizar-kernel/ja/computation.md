# Boolean の計算証拠

[英語版](../en/computation.md) · [アルゴリズムの意味論](../../../spec/ja/20.algorithm_and_verification.md)

[制限された Boolean 言語](checker.md) の状態はガードを満たす不変な順序数一つである。
VC がソース、Core、制御フロー、Base の解釈とスナップショットを認証する。
意味論の版、文脈、適用箇所、入力、入口から返却までの順序付きブロック列と
正規化された出力を照合する。等式と実際のオペランドから遷移を再構成し、
欠落、余分な遷移、改変を拒否する。Rust、結果表、契約の一意性に依存しない。

相異なる引数と結果の変数を承認済み順序数で同時に置換し、両方の完全な
モードガードと唯一の等式を具体化する。定理はその前提の結論だけを射影できる。

## Trust Statement

This is trusted kernel code. It performs no proof search, no SAT solving,
no ATP search or backend invocation, no premise selection, no overload
resolution, no cluster search, no implicit coercion insertion, no fallback
inference, no acceptance from backend-reported success alone, no source
loading, no cache lookup, no artifact lookup, no wall-clock or random-state
reads, no unordered iteration dependence and no hidden reads of mutable
compiler-global state.
