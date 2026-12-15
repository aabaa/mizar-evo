# Boolean の計算証拠

[英語版](../en/computation.md) · [アルゴリズムの意味論](../../../spec/ja/20.algorithm_and_verification.md)

VC は[限定 Boolean 言語](checker.md#bounded-boolean-normal-return)の source、Core、flow、
Base 解釈と snapshot を認証する。`boolean_paths` は全 term/formula/statement、完全 storage
guard、字句的な読み書き scope を検査し、CFG 全体を再構築する。実行 clause は等式と
prefix 否定である。初期化済み const/var は Boolean 値を capture し、代入先は初期化済み
mutable local に限る。入れ子分岐と else 省略は実際の join に従う。分岐内の Let は認証済み
tuple 展開による無名 const capture に限定する。未選択の経路でも不正・未対応 statement を
拒否する。全 context と保守的な assignment effect を再構築照合し、欠落 write を拒否する。

共通の有限 interpreter は RHS を現在の store から一度読み、immutable copy を保存する。
実 entry と条件が選択した後続をたどり、指定された guarded local のみ更新する。
source 認証済み tuple lowering は両成分を capture してから中断のない二代入を行う。
field lowering は checker 所有の TG 対応を用いる。全 requires の連言が二入力の domain を
制限し、実 normal result は immutable input/result の同時 binding の下で全 plain ensures を
満たす。plain ensures がない Core では、同一の完全 result guard を placeholder として認める。
unsafe clause は VC の仮定として保持し、この証明には含めない。

`boolean_paths` は `Result<[BooleanPath; 2], &'static str>` を返す。
空 path の `None` は domain 外、非空 path の `None` は partial algorithm の semantic failure、
`Some(bit)` は normal return を示す。terminating 宣言の domain 内 failure は
`boolean.e4_failure`、偽の normal clause は `boolean.e2_postcondition` で拒否する。
stuck/cycle を拒否し、CFG/frame 変更は `boolean.frame` で拒否する。failure は normal-return
fact を与えない。

`boolean_program_paths` は依存順に本体を検査する。単項 Apply は本体の通常項と ghost 項に許し、先行する引数と検査済みの呼出し先を要求する。到達した引数値に対応する完全な子の導出を使う。定義域外なら呼出し義務を拒否し、子の失敗時は書込みや継続の前に停止する。VC は E2 と E4 の成立後に限り公開停止ラベルを束縛する。全称入力のガードと requires、単一の存在結果のガードと全 ensures を保持する。unsafe 依存は拒否する。

ghost 書込みがあれば許容入力ごとにその効果を省いた同一 CFG を再生する。
[分離検査](../../mizar-core/ja/control_flow.md#ghost-effect) により、通常の書込みに関する帰納法で
残る各操作の引数が一致する。ブロック列と戻り値または失敗を照合する。呼出し元が部分的でも、
到達した ghost 項は正常に値を返す必要がある。子の失敗は消去前に `boolean.ghost_return` で拒否する。

E5 は元の immutable identity profile のままである。意味論の版、文脈、適用箇所、実入力、
entry から return までの順序付き block と正規化出力を同じ interpreter で照合し、欠落・余分・
改変 transition を拒否する。相異なる parameter/result を承認済み ordinal で同時置換し、
両完全 mode guard と唯一の等式を具体化する。定理はその前提の実際の結論のみ射影する。
Rust、結果表、契約の一意性から transition や proof import 拡張を導かない。

## Trust Statement

This is trusted kernel code. It performs no proof search, no SAT solving,
no ATP search or backend invocation, no premise selection, no overload
resolution, no cluster search, no implicit coercion insertion, no fallback
inference, no acceptance from backend-reported success alone, no source
loading, no cache lookup, no artifact lookup, no wall-clock or random-state
reads, no unordered iteration dependence and no hidden reads of mutable
compiler-global state.
