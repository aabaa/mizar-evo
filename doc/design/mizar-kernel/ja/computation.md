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
残る各操作の引数が一致する。ブロック列、通常呼出しの位置・引数・結果と最終成否を照合し、
同じ入力と返却候補について付属検査を行う。呼出し元が部分的でも、
到達した ghost 項は正常に値を返す必要がある。子の失敗は消去前に `boolean.ghost_return` で拒否する。

許容入力ごとに候補の両値で付属節全体を検査する。反例がある場合は、各停止検査器の
ガード付き契約に真を代入した連言で排除できることを要求する。データ専用の引数は
両値を取り得る。特定の返却や保証を前提にしない。単一の実返却値について各入口を順に
独立検査する。静的 ensures を先に検査し、必須検査の拒否で正常返却を失う。任意検査や
証明書専用の結果は E4 の根拠にならない。

E5 は従来の恒等写像と検査付き返却を扱う。現在の Core と CFG から依存順に子の有限経路を
再構成する。検査済み部分導出を共有しても Apply ごとの位置と順序付き入出力を保持する。
それらと選択ブロック、文脈、規則、ソース位置、入力、結果を照合する。両ガード、requires、
全 ensures を同時に具体化し、肯定形の等式連言肢だけを等式として射影する。

## Trust Statement

This is trusted kernel code. It performs no proof search, no SAT solving,
no ATP search or backend invocation, no premise selection, no overload
resolution, no cluster search, no implicit coercion insertion, no fallback
inference, no acceptance from backend-reported success alone, no source
loading, no cache lookup, no artifact lookup, no wall-clock or random-state
reads, no unordered iteration dependence and no hidden reads of mutable
compiler-global state.
