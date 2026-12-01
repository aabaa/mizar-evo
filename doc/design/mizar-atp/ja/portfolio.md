# Module: portfolio

> 正本は英語です。英語版:
> [../en/portfolio.md](../en/portfolio.md)。

## 目的

`portfolio` module は、すでに `VcStatus::NeedsAtp` に到達した 1 つの VC に対する
phase-13 ATP portfolio planning と candidate collection を仕様化する。

この module は evidence producer と handoff boundary である。backend run の計画、
backend result の収集、candidate ordering の正規化、再現性 metadata の記録、後続の
kernel / proof-policy stage への candidate evidence handoff を行ってよい。ただし、
proof を受理したり、artifact-facing winner を選択したり、`mizar-kernel` を呼び出したり、
witness を publish したり、cache を更新したり、backend proof method、log、unsat core、
SMT proof object、TSTP trace、resolution trace、completion order、instantiated formula を
trusted acceptance material に変えたりしてはならない。

## 範囲

task 17 は specification-only である。この仕様が存在した後、将来の `src/portfolio.rs`
module が policy-neutral な portfolio planning と candidate collection を実装することを
許可する。Rust source、新しい backend adapter の spawn、real backend output の parse、
formula/substitution evidence の発明、kernel 呼び出し、proof policy 評価、artifact witness
publication、proof-cache promotion は追加しない。

task 18 は、early stop しない collection path を実装してよい。early-stop 機構は、stable な
外部 proof-policy finality contract を ATP/proof integration task が消費した後に限って
実装してよい。それまでは no early stop だけが source implementation path である。ただし
`mizar-proof` policy を local に実装してはならない。`mizar-proof` は現在 workspace
proof-policy owner だが、formal API が接続されるまで、policy evaluation、witness
publication、proof cache promotion は `mizar-atp` の `external_dependency_gap` のままである。

task-18 source は、prebuilt `BackendRunInput` value からの deterministic plan construction、
すべての run が同一 `AtpProblem` に属することの検証、portfolio / candidate hash、early stop
なしでの terminal `BackendRunResult` value collection に限定する。完全な backend-profile
selection、encoding orchestration、scheduler integration は conceptual / future scope のままである。
cooperative cancellation は、candidate を持たない cancelled evidence set を返すことで尊重してよい。
backend process を直接実行する、backend adapter を追加する、real output を parse する、kernel
evidence を構築する、kernel を呼ぶ、proof-policy finality を推論する、witness/cache/artifact state
を publish することは行わない。

task 20 は、`tests/property/` 配下に `advanced_semantics` の metadata-only corpus fixture
を追加し、その fixture を crate-local integration test が読み取って、既存の mock backend、
backend classification、portfolio collection API に流してよい。`mizar-test` にはまだ active
`advanced_semantics` runner または tag gate がないため、corpus sidecar は `metadata_only` のままにし、
active tag を使ってはならない。integration test が使ってよいのは実装済みの mock classification
seam だけであり、`.miz` semantic execution、real backend output extraction、kernel call、
proof-policy decision、witness/cache/artifact publication、一時的な evidence schema を追加してはならない。

task 21 は、同一の public `VcIr` input から開始する crate-local determinism integration
test を追加してよい。この test は public VC kernel handoff を再構築し、obligation を
`AtpProblem` に translate し、実装済み concrete encoder profile ごとに encode し、mock
formula/substitution candidate を classify し、backend completion order を shuffle しても
portfolio candidate ordering が安定することを確認する。これは regression coverage のみである。
scheduler、real backend output extraction、kernel call、proof-policy decision、artifact witness、
cache publication、backend proof material の trusted use を追加してはならない。

task 25 は portfolio completion-order independence gate を再評価する。TODO が述べる
release-policy gate には、後から返った kernel-verifiable candidate が先に返った
externally attested result を置き換えるか、policy/evidence-strength tie をどう解くか、
pending candidate が selected class を覆せなくなるのはいつかを判断する downstream
proof-policy owner が必要である。`mizar-proof` は現在その contract を所有するが、
ATP/proof integration は別 task であるため、task 25 はここでは
`external_dependency_gap` / `deferred` record と lint-policy guard として完了する。
mock proof-policy oracle、placeholder `mizar-proof` adapter、accepted proof state、
kernel call、witness/cache output、early-stop implementation、trusted backend proof material は
追加しない。実装済みの crate-local guarantee は、task-18/task-21 の shuffled completion
order 下の no-early-stop deterministic candidate handoff のままである。

## 入力と出力

概念上の portfolio API は次を消費する:

```text
PortfolioInput
  portfolio_id
  vc_id
  vc_hash
  atp_problem
  backend_profiles
  encoded_problem_set
  obligation_budget
  scheduler_budget
  proof_hint?
  build_snapshot
  policy_constraints
  cancellation
```

そして次を生成する:

```text
PortfolioEvidenceSet
  portfolio_id
  vc_id
  vc_hash
  plan_hash
  backend_results
  candidates
  pending_capabilities
  stop_summary
  diagnostics
  metadata
```

`PortfolioEvidenceSet` は accepted proof result ではない。後続の kernel checking と
proof-policy selection に渡す deterministic evidence set である。

## 境界規則

portfolio layer は次を行ってよい:

- policy constraint、source hint、backend availability、logic profile、concrete encoder、
  obligation budget で許可された configured backend profile を選択する;
- 同じ `AtpProblem` から既に構築された concrete TPTP / SMT-LIB encoding を要求または消費する;
- `BackendRunInput` record を backend runner に dispatch する;
- `BackendRunResult` value、candidate evidence ref または payload bytes、counterexample
  diagnostic、stdout/stderr hash、timing summary、resource observation、cancellation record を収集する;
- deterministic candidate id と candidate ordering key を構築する;
- cancellation が要求された場合、または外部 proof-policy finality decision が pending candidate は
  selected policy class を覆せないと述べた場合に限り、残りの backend run を停止する。

次を行ってはならない:

- proof policy を評価する、canonical proof winner を選ぶ、artifact proof status へ project する;
- `mizar-kernel` を呼び出す、SAT checking を実行する、instantiated formula を導出する;
- premise を追加選択する、substitution を発明する、binder を修復する、overload を解決する、
  cluster を探索する、implicit coercion を挿入する、fallback inference を行う;
- externally attested backend output を kernel-verified proof status と同等に分類する;
- backend-reported `used_axioms`、backend proof method、proof log、unsat core、SMT proof object、
  TSTP trace、MiniSAT-compatible resolution trace、legacy certificate を信頼する;
- raw completion order、wall-clock timing、process id、temporary path、backend output order を
  semantic candidate identity に含める;
- proof witness、cache entry、artifact proof status を publish する。

## portfolio planning

planning は等価な入力に対して deterministic である。plan は、選択された backend profile と
concrete encoding ごとに 1 つの `BackendRunInput` を含む。選択には stable input だけを使う:

- `AtpProblem.problem_id`、`vc_id`、`vc_hash`、target binding、logic profile、expected result;
- profile id、backend kind、concrete format、supported observed result、evidence format、
  deterministic priority、required resource limit;
- portfolio 開始前に materialize 済みの proof hint と policy constraint;
- backend availability record と configured executable identity;
- 明示的な obligation budget と scheduler budget。

plan は selected logic profile または concrete encoding を消費できない profile を reject または skip
しなければならない。externally attested output または diagnostic output しか生成できない profile は、
policy constraint がその evidence の記録を許可する場合に限り schedule してよい。それでも
`mizar-atp` 内で kernel-verified にはならない。

task 18 は planning のうち、already-built run slice だけを実装する。caller が
`BackendRunInput` record を供給し、portfolio は same-problem membership、deterministic order、
budget / cancellation gate を検証する。availability からの profile selection、encoding
construction、scheduler work の dispatch は task 18 の外に残る。

schedulable な profile が 1 つもない場合、portfolio は stable diagnostic reason を持つ open
evidence set を返す。backend result や proof candidate を fabricate してはならない。

## candidate model

portfolio candidate は 1 つの backend result から導出される normalized record である:

```text
PortfolioCandidate
  candidate_id
  source_run_id
  backend_profile_id
  encoded_problem_hash
  target_binding
  candidate_kind
  evidence_format
  evidence_payload_or_ref?
  counterexample_ref?
  observed_result?
  provenance_hash
  candidate_hash
  diagnostics
```

candidate kind は policy-neutral である:

- `FormulaSubstitution`: evidence-extraction route が存在した後の、kernel-owned schema と互換な
  formula/substitution evidence candidate;
- `ExternallyAttested`: policy が記録してよいが kernel acceptance ではない backend evidence;
- `Counterexample`: diagnostic model または counterexample evidence;
- `Unknown` / `Error`: proof candidate ではなく diagnostic のみ。

`FormulaSubstitution` candidate も、`mizar-kernel` が検査するまで untrusted である。
`ExternallyAttested` candidate を黙って kernel-verified status に昇格してはならない。backend
proof log は diagnostic または将来の extractor input として保持してよいが、後続へ handoff する
candidate evidence は formula/substitution evidence bytes または ref と target binding /
provenance でなければならない。

## deterministic ordering and identity

portfolio は private な length-prefixed canonical field と明示的 domain tag により stable hash を構築する:

| Hash | Domain | 必須 field |
|---|---|---|
| `plan_hash` | `mizar-atp/portfolio-plan/v1` | `vc_hash`、`AtpProblem.problem_id`、selected profile id、concrete input hash、policy-constraint fingerprint、budget record |
| `candidate_hash` | `mizar-atp/portfolio-candidate/v1` | candidate kind、evidence format、candidate payload/ref hash、target binding、provenance hash、encoded problem hash、backend profile id、observed result |
| `evidence_set_hash` | `mizar-atp/portfolio-evidence-set/v1` | `plan_hash`、sort 済み backend-result metadata hash、sort 済み candidate hash、stop summary |

candidate ordering は raw completion order から独立している。canonical order は次の通り:

1. candidate kind tag（`FormulaSubstitution`、`ExternallyAttested`、`Counterexample`）
   を handoff grouping として使う。proof policy は評価しない;
2. backend profile deterministic priority;
3. evidence format priority;
4. encoded problem hash;
5. candidate hash;
6. backend profile id;
7. source run id。

この順序は reproducible candidate handoff のためだけのものである。artifact-facing winner order
ではなく、`mizar-proof` policy を上書きしてはならない。

## public enum forward compatibility

task 22 は frontend task 25 の方針を `portfolio` module に適用する。この module が所有する
public enum は downstream crate 向けに `#[non_exhaustive]` とする:
`PortfolioCandidateKind`、`PortfolioEvidenceFormat`、`PortfolioStopReason`、`PortfolioError`。

Public enum inventory: `PortfolioCandidateKind`, `PortfolioEvidenceFormat`, `PortfolioStopReason`, `PortfolioError`.

将来の candidate kind、evidence format、stop reason、error variant は、source が使う前に
仕様化しなければならない。`mizar-atp` 内部では、candidate ordering、evidence-set identity、
cancellation、result matching、proof status に影響する match は、paired spec が意図的 fallback を
記録しない限り、明示的に保ち fail closed しなければならない。新しい candidate または evidence
class は、所有する kernel/proof-policy contract が存在するまで untrusted のままである。

## early stop and cancellation

portfolio が残りの backend process を停止してよいのは次の場合だけである:

- caller cancellation が build snapshot を置き換えた;
- obligation budget または scheduler budget が尽きた;
- 外部 proof-policy finality decision が、active policy の下で pending candidate は selected
  policy class を覆せないと述べている。

外部 finality decision がない場合、安全な既定動作は、scheduled backend result が terminal status
に到達するか cancellation が要求されるまで全て収集することである。`mizar-atp` は backend
completion order、backend priority 単体、externally attested success、まだ kernel checked でない
candidate の存在から policy finality を推論してはならない。

Task 25 Re-evaluation: 要求された release-policy completion-order gate は、専用 ATP/proof
integration task が formal `mizar-proof` owner contract を消費するまでこの module の外に残る。
この module は adversarial mock completion order 下の no-early-stop candidate ordering を
テストし続けてよいが、early-stop oracle や local proof-policy winner selector を fabricate
してはならない。

cancellation は in-process portfolio work では cooperative である。child backend process は backend
runner を通じて終了する。cancelled run は diagnostic metadata を残してよいが、partial accepted
proof state は決して残さない。

## result matching

no-early-stop task-18 path では、candidate を handoff する前に backend result が planned run set と
bijective に対応していなければならない:

- planned run id は一意でなければならない;
- cancellation されていない planned run はそれぞれ exactly one terminal result を持たなければならない;
- unknown result run id、duplicate result、missing result、mismatched result metadata は、
  `PortfolioEvidenceSet` を emit する前に `PortfolioError` として fail closed する;
- result metadata は planned run の run id、problem id、input hash、metadata hash、
  command fingerprint、backend kind、profile id と一致しなければならない;
- candidate metadata mismatch は、その candidate を含める前に fail closed する。

cancellation が観測された場合、task 18 は診断のために既に返った matching result を収集してよいが、
candidate は emit せず、cancelled stop summary を記録しなければならない。これは cancellation
handling であり、early-stop policy finality ではない。

## resource budget

portfolio は obligation-level budget と各 run に割り当てた per-backend budget の両方を記録する。
budget assignment は deterministic であり、stable profile configuration と明示的 input budget に
基づく。timeout、memory、process-count、stdout/stderr、temporary-file limit は required または
best-effort limit として backend runner に渡す。

unsupported required limit は、`Proved` candidate が構築される前に対象 run を error にする。
budget exhaustion は obligation を open または diagnostic にするだけで、trusted proof status を
作らない。

## kernel and policy handoff

portfolio は次を handoff する:

- candidate が存在し、外部 policy が kernel-checked evidence を有用と判断する場合、
  formula/substitution candidate を kernel check scheduler へ渡す;
- externally attested record または diagnostic record を、accepted proof material として扱わずに
  proof policy と diagnostics へ渡す;
- reproducibility metadata、hash、stdout/stderr ref を、それぞれの所有 crate が stable contract を
  定義した後に artifact / cache layer が消費できるよう渡す。

portfolio は `KernelCheckResult`、`ProofWitnessDraft`、trusted `used_axioms`、artifact proof
selection、proof-cache entry を構築しない。backend-reported used axiom は kernel に検証されるまで
advisory のままである。

## failure semantics

backend failure は各 run に局所化される:

| Condition | Portfolio handling |
|---|---|
| schedulable profile なし | deterministic diagnostic を持つ open evidence set |
| timeout または budget exhaustion | terminal run status と diagnostic。有用な他の run は継続してよい |
| process crash または spawn failure | backend error diagnostic。verifier は crash しない |
| malformed backend output | unknown または error。extraction が成功しない限り `FormulaSubstitution` candidate はない |
| candidate metadata mismatch | `PortfolioEvidenceSet` を emit する前に `PortfolioError` として fail closed する |
| 後続 kernel rejection | candidate-specific proof error。portfolio evidence set は reproducible のまま |
| 後続 policy rejection | backend rejection と kernel rejection から区別された policy error |

全 run が失敗した portfolio は open proof obligation であり、accepted proof ではない。

## gap classification

- resolved `deferred` spec gap: task 17 は `src/portfolio.rs` が存在する前に、portfolio planning、
  candidate collection、deterministic ordering、early-stop constraint、budget、handoff boundary を
  仕様化する。
- task-18 source scope: prebuilt backend run/result に対する no-early-stop deterministic
  planning と candidate collection、cancellation、fail-closed validation。proof policy、kernel
  check、real-output evidence extraction、witness publication、cache promotion は実装しない。
- `external_dependency_gap`: `mizar-proof` は現在 workspace proof-policy owner だが、
  proof policy finality consumption、artifact-facing winner selection integration、
  witness publication は、専用 ATP/proof integration task が formal API を接続するまで
  ここでは実装できない。
- `external_dependency_gap` / `deferred`: first real-backend formula/substitution extraction は
  ATP-G-015 により blocked のままである。task 18 は既存 mock candidate または既に仕様化された
  candidate input を使わなければならず、fake real-output schema を発明してはならない。
- `external_dependency_gap`: proof witness storage、artifact projection、proof-cache promotion は
  `mizar-atp` の外に残る。
- `external_dependency_gap`: active `advanced_semantics` corpus execution は `mizar-test` でまだ
  利用できない。そのため task 20 は metadata-only sidecar で corpus intent を記録し、
  crate-local mock backend integration test で ATP path を検査する。
- `external_dependency_gap` / `deferred`: task 25 は release-policy portfolio
  completion-order gate を再評価する。`mizar-proof` は現在 formal owner contract を
  所有するが、専用 ATP/proof integration task がその API をまだ消費しないため、
  later-kernel-verifiable-vs-earlier-externally-attested winner selection、policy
  tie-breaking、early-stop finality は、boundary violation なしに `mizar-atp` で実装できない。

## task-18 test coverage

task 18 は次の Rust coverage を追加する:

- backend availability と profile input order を shuffle しても deterministic portfolio planning になること;
- backend completion order を shuffle しても candidate ordering が同一であること;
- 外部 policy finality decision がない場合は early stop しない collection になること;
- 明示的な cancellation を尊重し、partial accepted proof state を残さないこと;
- stable な外部 policy finality contract が存在しない間は、implementation が early-stop oracle を
  fabricate しないこと;
- timeout、crash、malformed output、unsupported-limit propagation、
  same-problem validation、stopped-plan result matching、result/candidate metadata mismatch が
  backend result から伝播すること;
- portfolio API から kernel call、proof policy evaluation、witness/cache publication、accepted proof
  status、trusted backend proof material、caller-supplied instantiated formula、SAT problem が排除されること。

## Task-25 Deferred Gate

task 25 は lint/documentation coverage だけを追加する。guard は、この module spec、TODO、
crate plan、audit が release-policy completion-order gate を `external_dependency_gap` /
`deferred` として分類することを要求し、`src/portfolio.rs` が proof-policy oracle、
`mizar-proof` adapter、accepted state、kernel call、witness/cache output、trusted backend
proof material をまだ含まないことを検査する。runtime release-policy winner test は、
ATP/proof integration task が `mizar-proof` policy API を消費した後にだけ追加する。

## task-20 corpus and mock-backend coverage

task 20 は、`advanced_semantics` corpus manifest と mock backend integration path を結び付ける
coverage を追加する:

- committed fixture は metadata-only で、`stage = "advanced_semantics"` を使い、
  `tests/coverage/spec_trace.toml` から link される。
- crate-local integration test は fixture を読み、fixture case から deterministic な prebuilt
  backend run を構築し、mock backend runner を実行し、mock observed-result classification を適用し、
  portfolio evidence を収集する。
- fixture case は、formula/substitution candidate、counterexample、unknown/open result を cover し、
  backend observation を trusted acceptance material へ変換しない。
- suite は deterministic candidate handoff と metadata-only corpus boundary を assert する。
  active `.miz` advanced-semantic execution、real-output extraction、kernel checking、proof policy、
  artifact witness、cache promotion はそれぞれの所有 task へ deferred のままにする。

## task-21 determinism suite

task 21 は、実装済み candidate-production path に cross-module determinism coverage を追加する:

- public `mizar-vc` API で構築した同一の `VcSet` / `VcIr` fixture が、各 concrete
  encoder profile で同一の kernel handoff、`AtpProblem` id、debug rendering を生むこと。
- 実装済み両 encoder を明示的に exercise する。FOF profile では TPTP FOF、SMT profile では
  SMT-LIB uninterpreted を使う。
- emitted encoder text、formula label、symbol-binding side metadata が同一 input で
  byte-identical であること。
- target binding、encoded-problem hash、provenance hash、formula label、symbol binding が一致する
  mock formula/substitution candidate を、trusted acceptance material にせず classification /
  collection すること。
- planned run input order と backend completion order を反転しても、portfolio plan hash、
  candidate id、candidate hash、evidence-set hash、candidate ordering が同一であること。

この suite は real backend extraction、kernel checking、proof-policy winner selection、
artifact witness、proof-cache promotion、active `.miz` advanced-semantics execution を、
それぞれの所有 task に deferred のまま残す。

## Explicit sequential execution

`execute_vampire_portfolio(PortfolioInput, &VcKernelEvidenceHandoff, Option<[u64; 4]>) -> Result<PortfolioEvidenceSet, PortfolioError>` は元の構造化 problem の local clone を保持して既存 planner を呼び、canonical 順の run を `run_vampire_backend` で実行し既存 collector に渡す。元の problem/handoff、finder limits、run token を保持し、各起動前の portfolio cancellation 確認、停止済み plan の無起動、成功・局所失敗で早期停止しない収集を維持する。guard 拒否時の fallback はない。既存 finder candidate のみを渡し、backend report は advisory、独立 Kernel 検証は必須。solver:auto、並列 scheduler、policy、publication authority は追加しない。

`execute_portfolio(PortfolioPlan) -> Result<PortfolioEvidenceSet, PortfolioError>` は検証済み canonical 順の planned run の clone を既存 run_backend で逐次実行し、元の実結果と消費する plan を collect_portfolio_results に渡す。stdout 解釈、input/command/limit/seed/token の置換、架空 result/candidate、正常終了・timeout・局所 error による早期終了は禁止し、cancel がなければ全 terminal result を収集する。停止済み plan は起動せず、既存 collector の検証・identity・cancel 時の candidate 抑止を維持する。
各起動前に portfolio token を確認し、cancel 観測後は後続を起動せず実際に返った結果だけを収集する。各 run の元 token を保持し、portfolio と共有なら既存の実行中 cancel が働き、別 token なら元の run cancel/timeout に従う。新しい即時 cross-token 伝播は保証しない。明示的な診断用実行であり profile 探索・solver:auto/並列 scheduler・output extractor・proof policy・kernel/witness/cache 操作・trusted status は追加しない。試験は実 concrete encoder bytes と実 local child を使い、決定的順序、非証明 output、error/timeout 後の継続、停止 plan、共有/別 token を検証し、対応 solver の成功とはしない。

## Bounded guarded execution

`execute_vampire_portfolio_bounded` は逐次 guarded 入力に `NonZeroUsize` worker 上限を加え、呼出し内で共有する。空いた worker は canonical queue の次の run を取り、全 terminal result を既存 collector に渡す。元 problem/handoff と encoded input は不変で、private file、probe、抽出 guard、finder limit は各 run で保持する。probe を含む active guarded run 数を制限し、既存 total-run admission と per-run resource limit は維持する。
Portfolio cancellation は queued work を抑制し、元 token とともに active run に伝達する。worker を join し全 candidate を抑制するが、元 run token 自体は cancel しない。逐次 API の token 動作は維持する。成功による早期停止、policy/winner 決定、publication は追加しない。obligation 間 admission は Build/C01、Driver/profile 自動接続と persistent execution は別 owner のままとする。
準備の再利用は不変 problem/handoff と既存 encoded input に限定し、executable probe と新しい private file は run ごとに分離する。prebuilt-run scheduler は premise を再 ranking しない。既存 [ranking](../en/problem.md#structured-local-ranking) は呼出しごとに symbol set と supplied-pool frequency を構築する。inverted index や保持 ranking state には反復 query workload と pool identity boundary が必要で、ranking/re-proving task は各 owner に残す。
