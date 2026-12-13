# Module: sat_checker

> 正本は英語です。英語版:
> [../en/sat_checker.md](../en/sat_checker.md)。

## 目的

`sat_checker` module は、task 24 が選んだ audited in-process Rust SAT checker の小さな
trusted wrapper を所有する。Task 24 は direct
`batsat = { version = "=0.6.0", default-features = false }` を選択した。完全な
監査は [sat_dependency_audit.md](./sat_dependency_audit.md) にある。これは
kernel-derived SAT problem が unsatisfiable かどうかだけを判定する。

## Trust Statement

この module は trusted kernel code である。SAT checking は、validated
formula/substitution evidence から `sat_encoding` が導出した SAT problem に対してだけ許可される。
共通 lint vocabulary では、no SAT solving は caller-supplied、backend-supplied、または
search-oriented な SAT problem solving を行わないことを意味する。この module は
kernel-derived problem に対する trusted in-process acceptance check だけを行う。

この module は no proof search、no ATP search or backend invocation、no premise
selection、no formula selection、no substitution invention、no overload resolution、no
cluster search、no implicit coercion insertion、no fallback inference、no acceptance from
backend-reported success alone、no source loading、no cache lookup、no artifact lookup、no
network access、no external process execution、no wall-clock or random-state reads、no
unordered iteration dependence、no hidden reads of mutable compiler-global state を守る。

## Wrapper API

Task 27 が実装する wrapper API:

```text
SatCheckContext
  limits: SatCheckLimits

SatCheckLimits
  max_variables
  max_clauses
  max_literals
  max_literals_per_clause
  max_canonical_bytes
  max_conflicts = unsupported unless None
  max_propagations = unsupported unless None

SatCheckResult
  Unsat(SatCheckReport)
  Sat(SatCheckReport)
  Rejected(RejectionRecord)
```

Public entry point は `check_sat_problem(problem, context)` であり、`problem` は
`sat_encoding` が生成し、wrapper には read-only accessor だけで expose される
`EncodedSatProblem` である。Wrapper は `batsat` type、
model enumeration、proof search configuration、premise minimization、backend
profile、solver heuristic option、external solver command を expose しない。DRAT/proof
production、theory solver surfaces、callback surfaces、DIMACS parsing/printing、
model/statistics printing、`print_stats`、file parser paths、string parser paths も call
または expose しない。Limits は solver 構築前に variables、clauses、literals、clause
width、canonical input bytes を cover する。

Task 27 は dependency audit のうち callback interruption を使わない選択肢を採る。
`batsat` 0.6.0 には stable exact public conflict/propagation budget setter がないため、
non-`None` の `max_conflicts` または `max_propagations` request は solver construction 前に
deterministically reject する。Exact solver step budget は、dependency が stable
deterministic API を expose するまで `deferred` のままである。

## Dependency requirements

Task 24 は選択した pure-Rust dependency を記録する:

```text
batsat = { version = "=0.6.0", default-features = false }
```

Task 27 はこの dependency を正確に追加し、`batsat 0.6.0` と exact audited
transitive dependency `bit-vec 0.5.1` の lockfile resolution を検証し、crate-local
dependency lint guard を更新しなければならない。Audit は version pinning、license、determinism、unsafe
code、transitive dependencies、process/network behavior の不在、resource limits、API
surface、failure mapping を cover する。

Solver error、unsupported clause、limit exhaustion、satisfiable result、internal inconsistency は
non-acceptance outcome である。Task 27 は wrapper evidence だけを返す。`Unsat` を kernel
check service と normal proof-policy acceptance に wire する責務は task 28 が持つ。それまでは
`Unsat` は necessary acceptance evidence だが、単体では legacy service path を変更しない。

Task 27 は wrapper 内で `batsat::SolverOpts` の全 field を audited 0.6.0 default に pin し、
random and heuristic surface について明示的に assert する: `random_var_freq = 0.0`、
`random_seed = 91648253.0`、`rnd_pol = false`、`rnd_init_act = false`、
`phase_saving = 2`、`luby_restart = true`、`restart_first = 100`、`restart_inc = 2.0`。
これらの deterministic heuristic controls は test するが、`SatCheckContext` や evidence には
expose しない。

## 登録の独立検査

SAT-CHECK の `check_lrat` は、以下の順序付き RUP 規則を実装する。[準備済みの問題](checker.md#登録の-sat-検査の準備)と未検証の証明バイト列を受け取り、その符号化の充足不能性だけを確認する。従来の診断実験で前提とした通常検査は不要である。

十進表記を正規形に限定し、1 行に 1 レコードを読む。証明サイズ、レコード、トークン、ID、変数、節、リテラル、節幅、ヒント、処理量を使用前に `LratLimits` と照合し、削除後も累計を維持する。疎な ID はキーとして扱い、配列の大きさには使わない。削除リストが空なら拒否する。空節が追加された後も全レコードを検査する。

## 証跡評価の設計

これは非公開の診断用評価のみを対象とする。通常のserviceは言語仕様21.7の信頼されたBatSat再探索を維持する。PERF-D07では先に通常の受理検査を行った。[SAT-EVAL](../../sat_evaluation.md#sat-eval-comparison-after-r0)では登録の引き渡し情報と候補を再構築して対応を確かめ、`encode_formula_evidence`を直接呼ぶ。BatSatは比較用に別途実行する。この評価は独立したadmissionの代替でも証跡に基づくstatus公開でもなく、FOL・等号検査を複製しない。本番移行には別途レビューしたadmission共有と仕様変更の承認が必要である。

Kernelの読み取り専用節から簡約せずDIMACSを出力し、節順と変数IDを維持する。原節IDは1始まりの位置とする。replayを期待target/profile、candidate全体と正当な文脈、encoding version、正確なcanonical problem bytesに構造的に結び付ける。solver提供のhashやCNFを権威としない。入力変更時は期待問題を再導出する。solverの前処理と補助変換は非信頼であり、原節に対する証跡によって正当化する。

初期形式はASCII LRATのRUP recordのみとする。追加は正の追加ID、符号付き非零literal、零、正の順序付きhint ID、零。削除は現在の追加ID、`d`、active節ID、零とする。十進tokenは検査した整数範囲内でなければならない。余分なtoken、終端欠落、binary入力、負のhint（RAT）を拒否する。追加IDは原節と過去の追加IDより厳密に増加し再利用しない。削除はactive節のみを指定し現在の追加IDを保持する。literalは既存変数のみとし、重複・相補literalを拒否する。暗黙の節やsolver提供の原節は認めない。

各追加についてliteralの否定を新しい割当てに置く。指定されたactive節を順番通りに訪問し、未充足unitは残りのliteralを強制し、未充足empty節は矛盾を確立する。充足済み・非unitのhint、未知・削除済み参照、矛盾欠落、矛盾後のhintを拒否する。検査後にのみ追加節をactiveにする。成功には検査済み空節追加と入力末尾までの完全parseを要し、UNSAT flagや矛盾した原CNFだけでは証跡成功としない。削除は証明を生成しない。不正・欠落・古い・途中切れ・未対応証跡、およびbyte、record、節/literal保存量、伝播budgetの枯渇は診断成功を与えない。producerの実行時間と出力量も別途制限し、process失敗で未検査UNSATへfallbackしない。

同一の実ソース由来問題で現行再探索と固定版の直接LRAT生成＋replayを比較する。初回process、反復process、ソース編集を区別し、未確立のcache-cold保証とは区別する。admission/encoding、外部生成・転送を含む時間、replay、証跡/CNF bytes、成功/未対応件数、resourceの帰属と保持入力を記録する。探索・証跡生成の排他的時間やcomponentから製品全体の高速化を主張しない。形式保証には正当な前提、代入・等号、極性、充足可能性を保存するencoding、RUP健全性の合成が必要である。本番実装のrefinementとソースadmissionは別の保証義務である。

## Gap classification

- `test_gap`: task 27 は satisfiable rejection、unsatisfiable acceptance、limit failure、
  solver error、deterministic outcome、external process/network behavior の不在を cover
  する。exact dependency/lockfile lint guard と、wrapper-owned deterministic `batsat`
  heuristic options の pinning / non-exposure も cover しなければならない。
- `source_drift`: task 24 は docs-only であり、`Cargo.toml`、`Cargo.lock`、
  `src/sat_checker.rs` は task 27 が wrapper を統合するまで変更しない。
- `deferred`: `batsat` は public exact conflict/propagation budget setter を持たない。
  task 27 は wall-clock timeout や unstable callback accounting を使わず、unsupported
  step-budget request を拒否する。
