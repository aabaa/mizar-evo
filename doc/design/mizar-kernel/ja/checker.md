# Module: checker

> 正本は英語です。英語版:
> [../en/checker.md](../en/checker.md)。

## 目的

`checker` module は kernel evidence に対する phase 14 orchestration を所有する。
Corrected normal path は formula/substitution evidence parsing、provenance validation、
substitution checking、deterministic SAT encoding、trusted in-process SAT checking を
組み合わせ、policy-independent な kernel result を生成する。Legacy normalized-certificate
と resolution-replay orchestration は task-22 migration/audit inventory としてのみ残す。
Task 29 は、その surface を explicit audit policy の背後に gate し、normal proof
policy が受理できないようにする。

この module は
[architecture 15](../../architecture/ja/15.kernel_certificate_format.md) の
「Imported Facts」と「Kernel Rejection Semantics」、
[architecture 17](../../architecture/ja/17.cluster_trace_format.md)、および
[internal 04](../../internal/ja/04.atp_portfolio_and_kernel_check_integration.md) の
「Kernel Check Service」を精緻化する。

## 限定 E1 inhabitation の存在導入

`check_object_inhabitation_witness(core, target, witness, child, context)` は
元の型付き入力仮定の下で `exists r. object(r)` のみを検査する。
借用 tuple の束縛変数・原子本体変数・型名を照合し、witness と異なる新鮮な
binder、object 型、単一 context を要求する。Core の child と context を解決し、
witness 変数の object 述語であることから仮定規則・型 guard・capture-free な
原子置換・存在導入を検査する。不正入力は false。元要求と context の対応は VC 所有。
証拠・受理・E4 解釈・状態変更・symbol・publication はなく、汎用・広範な Proof の binding/adoption は延期する。[限定 native E1 inhabitation adoption](../../mizar-proof/en/status.md#native-e1-inhabitation-adoption) は別の経路である。
詳細は [英語版](../en/checker.md#bounded-e1-inhabitation-witness-introduction) を参照。

## Symbolic Instantiated AlgorithmReturns Child

`check_instantiated_algorithm_returns(core, target, witness, context)` は、単一の元の
`object(a)` Core 仮定の下で置換済み `returns(a,a)` のみを検査する。tuple 全体の
algorithm/flow/statement/input/result、local definition のない不変 parameter、
実際の `Var(a)` witness と所有する単一 Return、role/guard とエラー等の不在を照合する。
context は parameter guard と同一で `object(a)` に解決できなければならない。
共有 Core CFG の再構築前に Core 全体の term/formula-reference cycle を反復検査で拒否する。
量化子の body と binder type guard を含む。If の then/else body、While body、
Match arm を辿る statement-containment cycle も拒否し、非巡回の共有は許容する。
For* metadata と正当な CFG backedge は対象外とする。汎用の
malformed-Core/cycle safety は延期する。map と flow owner を照合して boolean を返す。
実行値は前提を供給しない。
元の関係/context の認証は VC 所有。E4 存在導入、意味的 environment 対応、Proof
identity/policy binding/adoption や広範な credit は与えない。
詳細は [英語版](../en/checker.md#symbolic-instantiated-algorithmreturns-child) を参照。

## Bounded Original E1 Typing

`check_algorithm_return_typing(core, target, binder, conclusion, context)` は元の
`object(a)` guard の下で `forall r. returns(a,r) implies object(r)` を検査する。
結果は入力と異なる `(binder,None)`、結論は同じ結果の atomic object 述語とする。
Core の両 guard はそれぞれの変数の object 述語でなければならない。
symbolic child の immutable parameter・sole Return・CFG 検証を再利用する。
型付けはその parameter を返す意味論（§20.1.2、§20.2.6）に従い、E4 の存在とは独立する。
VC が[元の記述子](../../mizar-vc/ja/generator.md#元の-e1-typing-descriptor)を認証する。
boolean API は維持する。`check_algorithm_return_typing_schema` は同じ入力でこの検査を呼び、成功時だけ Kernel 所有の型付け規則スキーマ `Some(1_u16)`、それ以外は `None` を返す。opaque 値・環境解釈、native evidence、Proof identity/policy/adoption、
single-valuedness や広範な credit はこの API から与えない。別の [typing request association](../../mizar-proof/ja/status.md#original-e1-typing-request-identity-association) は Proof が所有する。

## Bounded Unary Caller E1 Typing

`check_unary_caller_return_typing(core, request, callee_flow, target, binder, conclusion, context)` は、元の caller の object 入力ガードだけの下で `forall r. returns_caller(actual,r) implies object(r)` を真偽値で検査する。既存の unary-child 検証で両 body の唯一の Return、ガード、request/slot の対応、fresh binder、全体の循環を確認し、その後に再構築した caller CFG/Return と binder/object 結論を照合する。
child の各返り値は actual で置換した不変の formal であり、caller はその child の結果だけを返す（§20.1.2、§20.2.6）。これが E4 の存在証明とは独立に全返り値の型を定める。returns/requires/ensures/等式を前提に追加しない。callee flow は局所的に検査し、source 認証は VC が所有する。新しい証拠 holder、Proof 権限、一意性や後続の受理権限は与えない。direct-return 規則は変更しない。
`check_unary_caller_return_typing_schema` は同一入力で既存の真偽値規則を一度呼び、成功時だけ Kernel 所有の `Some(1_u16)`、失敗時は `None` を返す。この scalar は検査した規則の schema だけを報告し、Proof schema association、policy eligibility、native adoption は与えない。

## Bounded Unary Caller E2 Postcondition

`check_unary_caller_return_postcondition(core, request, callee_flow, target, binder, conclusion, context)` は元の caller object guard だけの下で `forall r. returns_caller(actual,r) implies r=actual` を検査する。順序付き等式 `[target.result, target.input]` を要求し、変更しない caller typing 検証で exact bodies、request/slot/Apply の対応、definition-free values、fresh binder、guards、循環安全性と caller CFG/Return の対応を確認する。
child の全 return は actual で具体化した不変 formal であり、caller はその結果を返す（§20.1.2、§20.2.6、§20.13.1 E2）。構造検証から全 return の等式を導き、typing evidence、E4 existence、ensures、function equation を前提としない。保持した contract clauses は解釈せず前提にも使わない。この boolean は source authentication、VC facade、schema reporting/storage、Proof authority、後続 acceptance credit を与えない。

`check_unary_caller_return_postcondition_schema` は同一入力で変更しない boolean を一度だけ呼び、成功時だけ Kernel 所有の `Some(1_u16)`、失敗時は `None` を返す。この scalar は storage や後続 authority を与えない。

## Bounded Unary Caller E1 Single-Valuedness

`check_unary_caller_return_single_valuedness(core, request, callee_flow, targets, binders, conclusion, context)` は、共通の caller/CFG/Return/actual 入力、異なる大域的に fresh な結果 binder、definition-free な結果と順序通りの等式を、元の caller object guard だけの下で検査する。各 binder に既存 unary-child の body/guard/slot/Apply と循環検証を適用してから caller CFG を照合する。
両実行は child を通じて同じ不変の actual を返す（§20.1.2、§20.2.6）。typing と E4 存在は前提にしない。source 認証は VC が所有し、Proof 権限や後続受理は与えない。[正本](../en/checker.md#bounded-unary-caller-e1-single-valuedness) を参照。

`check_unary_caller_return_single_valuedness_schema` は同一入力で未変更の真偽値規則を一度呼び、成功時だけ Kernel 所有の `Some(1_u16)`、失敗時は `None` を返す。この scalar は検査した schema のみを報告し、Proof association、policy eligibility、native adoption は与えない。

## Bounded Original E1 Single-Valuedness

`check_algorithm_return_single_valuedness(core, targets, binders, conclusion, context)`
は `object(a)` の下で元の `forall r,s. (returns(a,r) & returns(a,s)) implies r=s` を確認する。
result binder は相異なり入力とも異なり、result に definition がなく、順序付き等式と共通の
algorithm/CFG/statement/input が一致することを要求する。唯一の入力 guard により capture を避ける。
既存の immutable-parameter/sole-Return profile と再構築 CFG 検証を再利用し、両実行が同じ
parameter を返すことによる (§20.1.2, §20.2.6)。typing、ensures、E4 existence に依存しない。
VC が[元の descriptor](../../mizar-vc/ja/generator.md#元の-e1-single-valuedness-descriptor)を認証する。
boolean API は維持する。`check_algorithm_return_single_valuedness_schema` は同じ入力でこの検査を呼び、成功時だけ Kernel 所有の規則スキーマ `Some(1_u16)`、それ以外は `None` を返す。native typing prerequisite、evidence、Proof association/policy/adoption、symbol、credit はこの API から与えない。別の [single-valuedness request association](../../mizar-proof/ja/status.md#original-e1-single-valuedness-request-identity-association) は Proof が所有する。

## Original AlgorithmReturns Existential

`check_algorithm_returns_existential(core, target, binder, witness, context)` は
元の `exists r. returns(a,r)` を同じ借用 relation tuple から検査する。
result が `(binder,None)`、binder が input と異なることを要求し、result のみを
input に置換して同じ呼出しで child rule を実行する。実際の `Var(a)`、単一の
`object(a)` context、完全な CFG 対応を child が検査するため、binder は context に
自由出現しない。元 body/binder/context の認証は VC が所有する。boolean API は維持する。
`check_algorithm_returns_existential_result` は同じ呼出しでその rule を実行し、成功時だけ
不透明な `AlgorithmReturnsExistentialCheck` を構築する。非公開 field は immutable Core、
元 relation tuple（result に binder を含む）、witness、単一 context を保持し、
`core()`・`target()`・`witness()`・`context()` はその入力だけを公開する。
`checker_schema_version()` はこの正の元存在導入 rule の Kernel 所有 schema `1` を返し、policy 適格性や adoption は与えない。
Proof が限定的な [current-policy 消費](../../mizar-proof/ja/status.md#original-e4-current-policy-consumption) と [native 元 E4 adoption](../../mizar-proof/ja/status.md#native-original-e4-adoption) を所有する。
意味的 environment 対応、別の E1 義務、広範な body 解釈は延期する。evidence・受理・status・symbol・publication・広範な credit はない。
詳細は [英語版](../en/checker.md#original-algorithmreturns-existential) を参照。

## Unary Child Existential Instantiation

`check_unary_child_returns_existential_result(core, request, target, binder, witness, context)` は限定的な caller-input instance `exists r. returns_child(actual,r)` を検査する。同じ呼出しで元 formal 存在規則と CFG/cycle 検査を実行し、正確な request/caller Apply/Return、formal/actual/result-slot、atomic object guard の置換、actual witness を確認する。definition-free target は元 callee/flow/Return、actual input、fresh result binder を保持し、context は元 caller object guard だけである。成功時のみ既存 `AlgorithmReturnsExistentialCheck` を構築する。VC が [source/request 全体の再認証](../../mizar-vc/ja/generator.md#bounded-unary-child-existential) を所有する。元 formal 規則・Proof identity/policy/adoption は変更せず、caller E4 受理・一般置換・一般 malformed-Core 安全性は延期する。詳細は [英語版](../en/checker.md#unary-child-existential-instantiation) を参照。

## Bounded Unary Caller Operational Composition

`check_unary_caller_returns_existential_result(core, request, target, child, context)` は Core のポインタ同一性を要求し、変更しない unary child 規則で child の target/witness/context を再検査してから CFG を再構築する。元 caller flow/sole Return、child の definition-free actual input/fresh result binder、同一の単一 caller guard を要求する。child 規則が元 Return→Apply→callee/actual と formal/result-slot の対応を固定し、caller は child の検査済み actual witness を返す。
成功時のみ caller target・actual witness・guard を保持する既存 `AlgorithmReturnsExistentialCheck` を返す。VC が [source/request 全体の認証](../../mizar-vc/ja/generator.md#bounded-unary-caller-e4-descriptor) を所有する。既存 existential schema を適用し、Proof caller identity/policy/adoption、E1/E2、全体受理は別作業である。一般 evidence/status/publication、complete footprint、profile 拡大は与えない。

## Closeout 後の修正

task 13 から task 22 までの checker は、resolution replay を中心にした legacy
normalized-certificate orchestrator である。アーキテクチャ 15 は現在、その
acceptance contract を、trusted in-process Rust SAT checker で検査する
formula/substitution evidence によって supersede している。[todo.md](./todo.md) の
tasks 23-29 は normal acceptance path を置き換え、legacy implemented surface を
migration/audit-only として gate する。

修正後の checker は、呼び出し側が与えた evidence だけを受理対象にする:
formula ref または formula、明示的 substitution、provenance binding、target/goal
binding。checker は instantiated formula と SAT problem を内部で導出し、その
deterministic problem に対して trusted SAT checker を実行する。ただし formula を探索
したり、substitution を発明したり、alternate encoding を試したり、premise を
minimize したり、ATP/SAT child process を呼び出したり、evidence 外の inference に
fallback したりしてはならない。

したがって legacy `ParsedCertificate` と `resolution_trace` input は migration/audit
compatibility input に限られる。通常 proof policy では `Accepted` ではなく
unsupported-evidence rejection を返さなければならない。Audit mode は deterministic
inspection のためにそれらを replay してよいが、それでも
`unsupported_certificate_format` audit record を持つ `Rejected` を返さなければならない。
Audit result は debugging 用に checked import/substitution/resolution/cluster record を
保持してよいが、trusted `final_goal`、trusted `used_axioms`、proof witness、cache
promotion、artifact `kernel_verified` status を populate してはならない。Resolution
replay が報告する legacy tautology marker は audit data に限られる。その marker が
final goal として名指しされた場合、checker は successful-audit の
`unsupported_certificate_format` wrapper record を生成する前に、final-goal location の
`kernel_rejection/invalid_sat_proof` としてその input を拒否する。
Source では audit mode は explicit である。`check_kernel_certificate` /
`check_kernel_batch` が legacy checker を実行するには
`KernelCheckPolicy.allow_legacy_certificate_audit` が `true` でなければならない。
Default policy ではこの flag は `false` のままであり、
`policy.allow_legacy_certificate_audit` に対する deterministic
`unsupported_certificate_format` rejection を返す。

## Bounded ordinary TG ordinals

`check_tg_finite_ordinals` は要求された interface digest を不変の canonical TG
provider と承認済み digest に照合し、Boolean とは独立な固定規則を再構成する。
Resolver API は `builtin_tg_interface` だけを使い、その決定的 memoization は
呼出側の proof/source admission の権威を与えない。source membership identity は
VC が認証する。封印された `TgFiniteOrdinals`
は numeral 0/1、その等号と ground membership のみを提供する。呼出側からの
formula、witness 名、schema、registration、追加の前提を受け取らず、範囲外を拒否する。

非空の U と partial replacement の関係 not(x=x) から空の image の存在を得る。
私有の formula と捕獲を拒否する substitution により機能性と存在式を検査する。
正確な存在記述を確認した後に限り extensionality で一意性を証明し、保守的に
fresh な 0 を命名する。Pair(0,0) による singleton の存在にも同じ一意性検査を
適用して 1 を命名する。異なる名前を直ちに異なる値とは解釈せず、empty(0)、
member(0,1)、等号の predicate congruence から有限命題検査で 0 != 1 を導く。
ground query は検査済み記述を具体化し、1 not in 1 は証明済みの相違を使う。
量化子の簡約は承認済み非空領域に従う。一般 FOL evidence や SAT/legacy acceptance
の変更ではなく、Boolean guard、source admission、自動 set typing、実行表現、
Proof policy status は与えない。それらの依存関係は consumer が所有する。

## Bounded Boolean normal return

`check_boolean_algorithm` は実際に再構成した CFG と、admit 済みの mode 解釈を
条件として単一の terminating Boolean identity を検査する。正確な mode predicate 表現、
nominal mode と x=0 or x=1 の完全 guard、別の必須 result、result=input のみの
postcondition を要求する。単一の値 Return、または等号 If と二つの値 Return のみを
認め、範囲外の graph、Pick、void、fallthrough、failure を拒否する。guard を尽くす
二入力で各条件の後続は一意に決まり、実 entry から最大 Return まで有限に進むことを
E2 とは独立に検査する。同じ返却 ordinal の result guard と postcondition を確認する。
一般 E1、function symbol、一意性の前提、E5 は与えない。VC が実際の封印された Mode
同一性から predicate を作り、保守的な source 定義と
元の source/Core/CFG/obligation association を所有する。従来の P6 object 規則は
immutable parameter と単一の値 Return に限定され、Boolean/branch は対象外である。
構造的 CFG の void transport はこの admission の対象外のままである。

状態拡張は [finite computation](computation.md) が所有し、完全な Boolean guard を持つ
初期化済み local、代入、入れ子分岐、複数の requires/plain ensures と semantic failure を
認める。scalar 遷移の前に、既存の有限 record 規則と検査済み 0/1 witness による固定の
TG Pair/extensionality 導出を検査する。四つの Kuratowski encoding は相異なり一意に分解でき、
二キー record の射影は宣言順の成分を復元し、Boolean 成分の置換は sibling と完全 guard を
保存する。VC が source の constructor/owning-field 順序と正確な scalarization、tuple の
凍結 capture を認証する。host tuple 解釈や新公理を前提にしない。元の `boolean_profile`、
`check_boolean_algorithm` は上記の identity-only 制限を維持する。検査付き節の正確な返却は[計算証拠](computation.md)が扱う。

## Bounded Var/sole-Return Local Validation

`check_sole_return_var` は証明受理経路から分離した条件付き局所検査である。
既存 Core と `(CoreVarId, CoreFormulaId, T)` の環境を使用する。値の型付けと
初期化は呼出側の前提であり、guard ID の一致は意味的型付けを証明しない。
単一の `parameter`、別の guarded `result`、所有関係の一致する単一の
`Return(Some(Var(parameter)))`、正確に対応する単一環境要素を要求する。
欠落・重複・余分な束縛、guard 欠落、別名化、error/diagnostics、ghost effects、
別 role、非 Var/void return、追加文は拒否する。可変・ghost・未初期化の
ローカル変数は immutable かつ initialized なパラメータを代替できない。
成功時は `(statement_id, term_id, &T)` のみ返し、入力をそのまま返す局所的な
正常終了を表す。結果型や契約、source/CFG/VC/currentness を認証しない。
Formula・evidence・Kernel acceptance・元 E4 証明・存在導入・Proof adoption・
status promotion・symbol introduction・publication・acceptance/coverage credit
は与えない。詳細と権限根拠は英語版の同節を参照する。

`check_object_inhabitation_result` は生成する呼出し内で同じ規則を検査し、成功時のみ
不透明な `ObjectInhabitationCheck` を返す。非公開の immutable Core 借用、元の存在束縛子、
単一 context 式を `core()`・`binder()`・`context()` で参照できる。型が固定結論と Kernel
規則の由来を表し、任意 target hash、汎用 Accepted、axiom、SAT report、Proof policy の
意味を持たない。VC が元要求と witness の対応を保持し、bool API は維持。
詳細は [英語版](../en/checker.md#bounded-e1-inhabitation-witness-introduction) を参照。

`ObjectInhabitationCheck::checker_schema_version()` はこの正の rule の Kernel 所有 schema を返す。実装済みの [限定 native E1 result consumption](../../mizar-proof/ja/status.md#bounded-native-e1-result-consumption) は Proof 所有であり、要求された版を記録せず実際の現在 policy と照合する。

## Trust Statement

この module は trusted kernel code である。必要な evidence がすべて explicit immutable
input から replay または check された後でなければ、proof を受理してはならない。

この module は proof search、ATP search、premise selection、overload resolution、
cluster search、registration activation、implicit coercion insertion、fallback
inference、source loading、cache lookup、artifact lookup、wall-clock / random-state
read、unordered iteration、mutable compiler-global state の hidden read を行っては
ならない。SAT activity は、dependency audit が選んだ trusted in-process SAT checker
による、kernel-built problem の deterministic checking に限られる。Backend-reported
success、backend-reported used axioms、resolver output、cache hit、artifact metadata、
policy permission は kernel checking の代替にならない。

Task 20 は legacy trust boundary を no SAT solving として audit した。task 23-29 は
これを、禁止される proof search と、与えられた evidence に対して許可される
trusted SAT checking のより厳密な区別へ置き換える。この boundary は引き続き
no proof search, no ATP search or backend invocation, no premise selection,
no overload resolution, no cluster search, no implicit coercion insertion,
no fallback inference, no acceptance from backend-reported success alone,
no source loading, no cache lookup, no artifact lookup, no wall-clock or
random-state reads, no unordered iteration dependence, no hidden reads of
mutable compiler-global state を含む。

## Owned behavior

この module が所有するもの:

- `formula_evidence`、`sat_encoding`、`sat_checker` を通じて corrected
  formula/substitution evidence を check すること;
- accepted imported axiom/theorem formula に provenance が bind する accepted formula
  evidence からだけ trusted `used_axioms` を抽出すること;
- task-22 `ParsedCertificate` / `resolution_trace` orchestration を
  `allow_legacy_certificate_audit` の背後の legacy migration/audit surface としてのみ
  残すこと;
- checker が明示的に migration/audit surface として動作している場合に限り、
  legacy certificate target、profile、imported fact、substitution、cluster/reduction
  trace、derived fact、final goal を validate すること;
- 通常 proof policy 下の unsupported legacy evidence には deterministic rejected result を
  返すこと。

この module が所有しないもの:

- certificate byte parsing;
- clause normalization internals;
- MiniSAT resolution replay internals;
- substitution、alpha、freshness、free-variable replay internals;
- cluster / reduction search;
- source-derived certificate production;
- proof-policy projection、witness publication、cache reuse、artifact emission;
- 複数 backend candidate の winner selection;
- ATP translation、backend proof-method parsing、backend log trust。

## 登録の SAT 検査の準備

`prepare_registration_sat` は通常経路と同じ対象、極性、文脈、インポート、符号化の検査を SAT の直前まで行う。v2 の証明義務に限定し、生成した前提と対応する文脈の全行を要求し、インポートを拒否する。内容の真正性は[ソース側](../../mizar-proof/ja/status.md#登録の反証)で確認する。符号化だけでは受理しない。BatSat を呼ぶのは通常経路のみ。

## Corrected input and context

Closeout 後の通常 input:

```text
KernelEvidenceCheckInput
  target_vc_fingerprint
  evidence: ParsedKernelEvidence
  formula_context: FormulaEvidenceContext?
  check_kind: KernelEvidenceCheckKind
  policy: KernelCheckPolicy
  limits: KernelEvidenceCheckLimits

KernelEvidenceCheckKind
  ProofObligation -> AssertFalseForRefutation を要求
  ConsistencyCheck -> AssertTrueForConsistency を要求

FormulaEvidenceContext
  provenance_fingerprint
  imported_axioms: sorted FormulaImportedFactEvidence
  imported_theorems: sorted FormulaImportedFactEvidence
  context_identity?: KernelContextIdentityPayload

KernelContextIdentityPayload
  schema_version = 1
  target_vc
  canonical_handoff_hash
  context_identity_hash
  entries: sorted KernelContextIdentityEntry

KernelContextIdentityEntry
  source: local_hypothesis | cited_premise | generated_vc_fact
  formula_id
  formula_fingerprint
  producer_formula_ref

FormulaImportedFactEvidence
  imported_fact_id
  package_id
  module_path
  exported_item_id
  statement_fingerprint
  accepted_proof_status

KernelEvidenceCheckLimits
  formula_context
  sat_encoding
  sat_checker
  max_pipeline_steps
  max_report_records

KernelCheckPolicy
  imported_fact_policy
  allow_legacy_certificate_audit = false for normal proof policy
```

`check_kernel_evidence_with_schema` は同じ入力で `check_kernel_evidence` を一度呼び、
変更しない結果と、`Accepted` の場合だけ `Some(1_u16)`、それ以外は `None` を返す。
この Kernel 所有の normal-check rule schema は evidence wire/profile と
requested-policy の version から独立する。Whole-body/Core association、Proof policy
eligibility、E2 adoption、aggregate acceptance は与えず、既存の result type と API は維持する。

`kernel_evidence` は `formula_evidence.md` の schema である。Parser は service handoff
前に evidence profile を validate する。Checker は target/context binding、final-goal
polarity、非 import source context identity、formula provenance、imported formula identity と
proof status、explicit substitution、deterministic SAT encoding、trusted SAT checker UNSAT を
validate する。Polarity mismatch は imported formula context
lookup や SAT encoding より前に `final_goal.polarity` の
`certificate_rejection/context_mismatch` として reject する。
`FormulaEvidenceContext` は caller-supplied immutable context である。
Imported formula status が missing、ambiguous、identity-mismatched、too-weak の場合は
acceptance 前に fail-closed で reject する。Task 31 は local-hypothesis、cited-premise、
generated-VC-fact formula entry が SAT encoding に進む前に context identity payload を要求する。
その payload 内の canonical handoff hash は不透明な `mizar-vc` formula-envelope handoff hash
である。Checker は architecture 15 の line grammar から task-28
`context_identity_hash()` を再計算し、formula entry を source class/id、formula id、formula
fingerprint により row と照合する。Producer formula ref は再計算される hash payload の一部に
残る。Checker は target、hash、row、duplicate-row mismatch を
`kernel_rejection/missing_provenance` として reject する。Caller-supplied instantiated
formula、SAT clause、backend proof method、resolution trace、SMT proof object、backend
log、backend-reported used axiom は untrusted acceptance material として ignore または
reject する。

下の legacy `KernelCheckInput` は task-22 source inventory item として残る。Task 29 は
それを `KernelCheckPolicy.allow_legacy_certificate_audit` の背後に gate するため、default
policy は legacy replay や imported-fact checking の前に reject する。Task 29 は crate
closeout 前にその migration-only surface を再監査する。

## Input and context

Task 13 は check-service contract を仕様化し、tasks 14-16 が slice ごとに実装する。

```text
KernelCheckInput
  target_vc_fingerprint
  parsed_certificate
  imported_fact_context
  substitution_context
  cluster_trace_context
  requested_cluster_trace_steps
  checker_policy
    imported_fact_policy
    allow_legacy_certificate_audit
  checker_limits

ImportedFactContext
  imported_axioms: sorted map imported_fact_id -> ImportedFactEvidence
  imported_theorems: sorted map imported_fact_id -> ImportedFactEvidence
  provenance_fingerprint

ImportedFactEvidence
  imported_fact_id
  package_id
  module_path
  exported_item_id
  statement_fingerprint
  accepted_proof_status
  normalized_clause_fingerprint
  clause

ClusterTraceContext
  cluster_steps: sorted map cluster_trace_step_id -> ClusterStepEvidence
  reduction_steps: sorted map reduction_step_id -> ReductionStepEvidence
  provenance_fingerprint

CheckedFactContext
  imported_axioms: sorted imported_fact_id set
  imported_theorems: sorted imported_fact_id set
  generated_clauses: sorted generated_clause_id set

CheckedFactRef
  imported_axiom(imported_fact_id)
  imported_theorem(imported_fact_id)
  generated_clause(generated_clause_id)
  trace_step(cluster_or_reduction_step_id)

CheckerPolicy
  imported_fact_policy: ImportedFactPolicy

ImportedFactPolicy
  allow_externally_attested_imports
```

Concrete Rust type は sorted vector を使ってよい。ただし constructor は sorting 前に
over-budget context entry count を reject し、その bound 内で input order を canonicalize するか、
duplicate id を replay 前に deterministic に reject しなければならない。Context entry は
certificate order の first use で validate し、bounded constructor が成功した後の unused
context entry は無視する。

`ImportedFactEvidence` は caller-supplied immutable evidence である。Resolver、checker、
ATP backend、cache、artifact、package index、global compiler table から query しない。
Imported-fact context または provenance の欠如は `missing_provenance` である。Parsed
imported fact に対応する evidence がない、identity が一致しない、fingerprint が一致しない、
または `RequiredProofStatus` より弱い status でしか受理されていない場合は
`unresolved_symbol` である。

`ImportedFactEvidence.clause` は resolution replay へ渡す normalized clause である。
`resolution_trace` に渡す前に、parsed certificate の kernel profile、symbol manifest、
variable manifest、checker limits に対して validate する。Checker は parsed certificate の
clause profile の下で normalized clause の canonical fingerprint を再計算する。Task 14 が
support する clause fingerprint algorithm id は `1` だけであり、これは cryptographic digest
step を持たない、正確な `Clause::canonical_hash_input()` bytes として定義する。他の
normalized-clause fingerprint algorithm id は、documented digest registry が追加されるまで
imported fact の `unresolved_symbol` として fail closed する。再計算した fingerprint は
`normalized_clause_fingerprint` と等しく、さらにそれと evidence の `statement_fingerprint` は
parsed `ImportedFactRef.statement_fingerprint` と等しくなければならない。提供された immutable
evidence の clause shape または profile mismatch は `missing_provenance` であり、unsupported
fingerprint algorithm、imported identity、clause-content fingerprint、proof-status mismatch は
`unresolved_symbol` である。

`KernelCheckInput` には caller-supplied `imported_clause_context` は存在しない。
`resolution_trace` へ渡す imported-clause context は、identity、fingerprint、proof-status、
clause-validation checks を通過した imported facts から checker が構築したものだけである。
これにより、unchecked clause が imported-fact validation を迂回することを防ぐ。

`cluster_trace_context` は explicit evidence input のままである。Task 15 は requested
cluster/reduction trace ids を、explicit dependencies と normalized commitments の検査に
よって bounded replay する。より豊かな active-rule payload の producer-side generation は
`external_dependency_gap` / `deferred` のままである。Missing または unsupported payload
evidence は placeholder によって受理せず reject する。

Cluster / reduction evidence records は architecture 17 の replay fields を保持しなければ
ならない:

```text
ClusterStepEvidence
  cluster_trace_step_id
  source_type
  applied_cluster
  generated_attribute
  generated_type
  dependency
  generated_fact_fingerprint

ReductionStepEvidence
  reduction_step_id
  applied_reduction
  rule_fqn
  enclosing_term_before
  redex_path
  source_redex
  target_term
  substitution
  required_guard_ids
  discharged_guards
  rule_view
  selection_key
  strategy_audit_key
  result_fingerprint

GuardEvidence
  guard_id
  source_fact_ref
  checked_dependency_ref
```

`enclosing_term_before`、`redex_path`、`rule_view`、`selection_key` のような
strategy-audit fields は、bounded recorded evidence として check し、normalized
commitments に bind する。Task 15 は代替 redex または rule を search せず、registration
から missing active-rule data を推論しない。

Task 15 は `generated_fact_fingerprint`、`strategy_audit_key`、
`result_fingerprint` を normalized replay commitments として扱う。これらは backend assertion
ではない。Kernel は recorded step fields から deterministic canonical bytes を再計算し、
mismatch を `invalid_cluster_trace` として reject する。`strategy_audit_key` は
`enclosing_term_before`、`redex_path`、`rule_view`、`selection_key` から再計算する。
Unsupported upstream trace payload production は `external_dependency_gap` のままであり、
runtime behavior は fail-closed でなければならない。

Cluster step id と reduction step id は、1 つの global ordered trace namespace を共有する。
`cluster_steps` と `reduction_steps` は type safety のため別々の sorted vector に保存してよいが、
id は重複してはならない。Trace step は imported/generated base facts、または既に replay 済みの
strictly smaller id を持つ trace step だけに依存してよい。Current-step / future-step dependency は
`invalid_cluster_trace` である。

Cluster trace context が必須なのは、certificate または checker service が 1 つ以上の
cluster/reduction trace step id の replay を要求する場合だけである。Trace step が要求されない
場合、context 欠如は accepted され、cluster evidence は check しない。Trace id が要求される
場合、context と provenance は必須である。Kernel は requested ids と、その explicit transitive
trace-step dependencies だけを global id order で replay する。Bounded constructor 後の
unrequested context entries は無視し、replay-time の cluster/reduction step limits には数えない。

Reduction rule authority は explicit evidence であり lookup ではない。Task 15 は authority
fields（`applied_reduction`、`rule_fqn`、`rule_view`、`redex_path`、`source_redex`、
`target_term`、`substitution`、`required_guard_ids`、`discharged_guards`）が存在し、
bounded であり、normalized commitments に bind されることを要求する。Task 15 は
`redex_path` が `enclosing_term_before` 内の `source_redex` を選ぶことや、recorded local
`LHS -> RHS` instance がより豊かな active-rule payload から従うことを、まだ semantic に
validate しない。その producer-side payload format は、documented されるまで
`external_dependency_gap` のままである。

## Result shape

Success / failure surface は policy-independent である:

```text
KernelCheckResult
  target_vc_fingerprint
  status
  checked_imports
  checked_substitutions
  checked_resolution_steps
  checked_cluster_steps
  checked_reduction_steps
  checked_derived_facts
  sat_check_report
  final_goal
  used_axioms
  policy_taint
  rejections

KernelCheckStatus
  accepted
  rejected

CheckedImportedFact
  namespace
  imported_fact_id
  statement_fingerprint
  accepted_proof_status
  policy_taint

CheckedDerivedFact
  derived_fact_id
  source_clause_ref
  payload_fingerprint

CheckedFinalGoal
  namespace
  id
```

task-22 legacy inventory では、`accepted` はこの crate が normalized certificate の
final goal を check したことを意味していた。task-23 correction 後、その legacy status は
通常 proof-policy acceptance には十分ではない。Legacy certificate と `resolution_trace`
input は、tasks 25-29 が formula/substitution evidence と SAT-backed checking に
translate または replace しない限り migration/audit-only である。Artifact-facing proof
status は引き続きこの crate の外にあり、corrected normal policy 下で policy layer が
legacy ATP result を `kernel_verified` として project してはならない。

Corrected path では、`used_axioms` は accepted formula/substitution evidence が
assert する checked imported axiom/theorem formula evidence だけから導出する。
Backend-reported used-axiom list は、evidence と imported-fact context が同じ fact を
check 可能にしない限り無視する。Imported axiom と imported theorem の id は、
`used_axioms` の導出と `CheckedFactContext` の構築で別 namespace
として保持する。`imported_axiom(1)` と `imported_theorem(1)` は別の checked fact である。

Checked import のいずれかが `accepted_proof_status =
externally_attested_policy_permitted` を持つ場合、accepted kernel result はその import と
aggregate result に policy taint を持つ。Policy layer はそのような result を無条件の
`kernel_verified` として project してはならない。Policy-controlled な externally attested
または mixed-status result としてのみ emit してよい。Active release policy がその taint を
禁止する場合、immutable imported-fact context は external status を requirement を満たすもの
として提示してはならない。

Task 28 は corrected normal path のために `check_kernel_evidence` と
`check_kernel_evidence_batch` を提供する。Task 30 はこの path に明示的な
`KernelEvidenceCheckKind` 束縛を追加する: proof-obligation evidence result は
`ProofObligation` を運び、consistency-check evidence result は `ConsistencyCheck` を運ぶ。
Consistency check は downstream proof policy に対する proof-obligation acceptance
material ではない。Rejected evidence result も同じ明示 check kind を保持するため、
downstream policy は rejection detail だけを見ずに proof-obligation polarity failure と
consistency-check diagnostic を区別できる。Task 31 はこの path に SAT encoding 前の非
import context identity verification を追加する。Batch checking は target VC fingerprint、
同一 target では caller input order の順で results を sort する。Worker spawn や
cancellation token read は行わない。External scheduler integration はこの crate の外に残る。
Task 16 の legacy certificate batch helper は explicit audit gate の背後にある
migration/audit inventory として残る。Task 29 はその surface を再レビューする。

Corrected batch checking は single evidence checks の deterministic wrapper である:

```text
check_kernel_evidence_batch(inputs: &[KernelEvidenceCheckInput])
  -> Vec<KernelCheckResult>
```

Batch results は target VC fingerprint、同一 target では original caller input index で sort
される。Evidence id、worker completion order、cancellation arrival order、parallel scheduling は、
この crate 内の result order に影響してはならない。

## Legacy task-22 check pipeline

Task-22 checker inventory は legacy normalized certificate について次の手順を
deterministic order で実行していた。Task-23 correction 後、これは通常 proof-policy
acceptance path ではない。通常 proof policy は、tasks 25-29 がこの path を置換するか
explicit migration/audit mode に gate しない限り、legacy `ParsedCertificate` /
`resolution_trace` submission を unsupported として reject しなければならない。

1. Parsed certificate target と kernel profile が caller の expected target / checker
   configuration と一致することを確認する。
2. Parsed certificate data と `checker_limits` から manifest-derived clause / term validation
   contexts を構築する。
3. Imported axiom / theorem reference を `ImportedFactContext` に対して first use で
   validate する。
4. Checked imported fact evidence だけから `resolution_trace` 用 imported-clause context を
   構築する。
5. `substitution_checker` で substitutions を replay し、その checked report だけを保持する。
6. `resolution_trace` で MiniSAT-compatible resolution trace を replay し、その checked report
   だけを保持する。
7. Certificate または checker service が nonempty cluster evidence を要求する場合、requested
   explicit cluster/reduction trace step ids とその explicit trace-step dependencies を replay する。
8. Documented payload schema が実装されていない限り、`derived_facts` を reject する。Task 16
   は derived-fact payload language を仮に作らない。
9. `final_goal` が参照する generated clause、resolution step、または supported derived fact を解決し、
   target VC が要求する empty obligation または canonical final fact であることを check する。
   Legacy tautology marker は empty obligation ではなく、受理されない。
10. Legacy migration/audit mode では、成功した legacy check を deterministic checked-record
    audit data として replay した後でも、`unsupported_certificate_format` audit record を
    1 つ持つ `Rejected` `KernelCheckResult` を emit する。Failed check は、その failed check
    の earliest stable rejection record を emit する。Legacy audit result は trusted
    `final_goal`、trusted `used_axioms`、proof witness、cache promotion、artifact
    acceptance、`kernel_verified` を populate してはならない。

Checker は failed sub-checker report を repair したり、alternate pipeline を試してはならない。
Sub-checker が evidence を reject した場合、checker は legacy audit input も reject する。

## Imported fact checking

Task 14 は resolution replay 前の imported-fact validation を実装する。

Parsed `ImportedFactRef` ごとに、checker は次を比較する:

- `imported_fact_id`;
- `package_id`;
- `module_path`;
- `exported_item_id`;
- `statement_fingerprint`;
- `required_proof_status`。

Proof-status strength は次の順序である:

```text
kernel_verified > discharged_builtin > externally_attested_policy_permitted
```

Evidence status は、parsed requirement 以上の強さを持ち、active kernel profile に許可される場合
だけ requirement を満たす。Externally attested fact は kernel-verified ではない。Parsed
certificate がその requirement を明示的に許可し、immutable context が policy-permitted status
を記録している場合だけ受理する。Task 14 は externally attested imports について explicit
profile-policy gate を受け取る。この gate が external attestation を禁止する場合、parsed
requirement が otherwise 許可していても、`externally_attested_policy_permitted` evidence は
`unresolved_symbol` として rejected される。External attestation を禁止する release policy は
この module の外に残るが、その decision は global lookup ではなく immutable input gate によって
表現する。

Imported proof-status、identity、fingerprint failure は `imported_fact_id` 付きの
`unresolved_symbol` である。Context または context provenance の欠如は
`missing_provenance` である。

Corrected formula-evidence path では、task 33 が caller-owned
`FormulaImportedFactEvidence` row に `formula_evidence.md` で検証される
imported-statement projection を追加する。Checker はまず package、module、exported item、
architecture-18 statement fingerprint によって imported source binding を解決し、その後
context row の projection が parsed formula source projection と完全に一致することを要求する。
Stale または mismatched な context projection は SAT encoding 前に
`formula.imported_statement_projection` の `unresolved_symbol` になる。Parser 側の
projection failure(unsupported algorithm id、空または非正準 payload、stale source projection、
formula-projection mismatch)は `missing_provenance` のままであり、checker の import lookup には
到達しない。この projection check は legacy imported-clause
`normalized_clause_fingerprint` path を変更しない。

## Cluster and reduction trace boundary

Task 15 は explicit cluster/reduction trace replay を実装する。Checker spec は次を要求する:

- cluster search または registration activation を行わない;
- hidden transitive expansion を行わない;
- generated type fact、reduction result、guard discharge はすべて explicit trace evidence に
  よって裏付けられる;
- trace が参照する dependency fact は、imported fact、generated fact、または earlier trace
  step として既に checked である;
- imported dependencies は axiom/theorem namespace を保持する。Trace は曖昧な imported fact id
  を参照してはならない;
- replay は requested trace step ids によって駆動され、unused evidence は bounded construction
  後に無視される;
- cluster steps と reduction steps は 1 つの numeric trace order を共有する;
- reduction rule authority fields（`applied_reduction`、`rule_fqn`、selected redex、
  local rewrite instance、required guards）は explicit normalized evidence に表現される;
- cluster generated-fact と reduction result commitments は acceptance 前に recorded fields から
  deterministic に再計算される;
- reduction required guards は discharged guard evidence と正確に一致しなければならない;
- invalid cluster/reduction evidence は `invalid_cluster_trace` へ map する;
- cluster trace context または provenance の欠如は `missing_provenance` へ map する。

Task 15 開始時点で upstream `mizar-checker` cluster trace payload が未準備なら、その task は
gap を `external_dependency_gap` / `deferred` として記録し、runtime behavior は fail-closed
のままにしなければならない。

## Derived facts and final goal

`ParsedCertificate.derived_facts` は certificate-owned assembly records である。Task 16 は新しい
derived-fact payload schema を定義しない。Nonempty `derived_facts` vector、または
`DerivedFact` を指す `final_goal` は、後続の paired spec と実装が payload grammar を定義するまで
`invalid_sat_proof` として fail-closed に reject する。Context map によって derived-fact payload
を補足する外部入力は受理しない。

`ClusterTraceContext` には caller-supplied derived-fact payload map は存在しない。唯一の
payload authority は parsed normalized certificate である。Checked derived fact は parsed
`derived_fact_id`、`source`、payload bytes に bind し、その payload を既に checked された
imported facts、generated clauses、resolution steps、または cluster/reduction steps に対して
validate しなければならない。External trace evidence は dependency を justify してよいが、
certificate-owned derived-fact payload を置換または補足してはならない。

`final_goal` acceptance は deterministic である:

- `generated_clause` と `resolution_step` goal は checked clause に解決され、後続 spec が別の
  final-fact schema を追加しない限り canonical empty clause でなければならない;
- legacy `tautology` marker は canonical empty clause ではない。tautology marker を指す
  final goal は `invalid_sat_proof` として拒否される;
- `derived_fact` goal は、derived-fact payload schema が未実装であるため task 16 では reject
  される;
- `generated_clause` final goal は、successful checked replay path によってその generated clause
  が消費された場合だけ accepted される。Task 16 では、その path は checked resolution
  final-goal helper である。`ParsedCertificate.generated_clauses` に存在するだけでは proof
  acceptance ではない;
- missing、unchecked、forward、mismatched final-goal reference は、failed evidence family に
  応じて `invalid_sat_proof` または `invalid_cluster_trace` である;
- target mismatch は `context_mismatch` である。

Task 16 は resolution report binding helper 経由でのみ final goal を受理する。
`GeneratedClause` と `ResolutionStep` final goals は checked resolution outputs であり、
canonical empty clause でなければならない。Caller-supplied sub-checker reports や unchecked
generated clauses は信頼しない。

## Limits

`CheckerLimits` は deterministic budgets をまとめ、該当 subset を sub-checkers へ渡す:

```text
CheckerLimits
  parser limits
  resolution replay limits
  substitution replay limits
  imported fact count
  imported fact context entry count
  imported clause validation limits
  cluster trace step count
  reduction trace step count
  cluster trace field byte count
  reduction guard evidence count
  reduction substitution binding count
  normalized commitment byte count
  checker pipeline step budget
  derived fact count
  final report record count
```

Checker-owned budget を超えた場合は `resource_exhaustion` である。Large temporary vector の
allocation、unbounded context entry の sorting、imported clause の clone、report
materialization の前に budget check を行う。

## Rejection mapping

| Failure | Detail | Location |
|---|---|---|
| Missing imported fact context, requested cluster trace context/provenance, substitution context, derived imported-clause context, or provenance | `missing_provenance` | field path plus imported fact, substitution, cluster, reduction, or final-goal id when known |
| Malformed external service witness envelope before parsing or before normalized evidence can be selected | `malformed_witness_data` | service evidence field path; external integration only, not produced by task 16 |
| Imported fact identity, statement fingerprint, unavailable theorem/axiom, or proof-status strength mismatch | `unresolved_symbol` | `imported_fact_id` |
| Substitution replay failure | forwarded `invalid_substitution`, `missing_provenance`, or `resource_exhaustion` | forwarded substitution location |
| Resolution replay failure | forwarded `invalid_sat_proof`, `missing_provenance`, or `resource_exhaustion` | forwarded clause or resolution-step location |
| Cluster/reduction trace replay failure | `invalid_cluster_trace` | cluster or reduction step id |
| Nonempty derived facts、derived-fact final goals、または documented schema 前の derived payload validation | `invalid_sat_proof` | `derived_fact_id`; richer payload/dependency validation は後続 schema task に deferred |
| Final goal mismatch or unchecked final reference | `invalid_sat_proof` | `final_goal` plus referenced id when known |
| Target VC or context binding mismatch | `context_mismatch` | target/context field path |
| Unsupported checker or evidence profile | `unsupported_certificate_format` | profile field path |
| Checker-owned deterministic resource budget exhausted | `resource_exhaustion` | checker budget field path |
| In-crate deterministic checker step budget exhausted | `timeout` | checker step field path |
| External cancellation budget exhausted after parsing | `timeout` | cancellation field path; external integration only, not produced by task 16 |

複数の checks が失敗する場合、deterministic ordering は `rejection.md` に従う。Human diagnostic
text は context を追加してよいが、stable detail key と location は display name、file path、
backend log、cache key、worker completion order、allocation address、wall-clock time、
random state に依存してはならない。

## Determinism and cost

Checker は parsed certificate vectors を parser-validated order で処理する。Context
constructor は check 開始前に caller-supplied evidence を canonicalize する。Reports は stable
id と parser order だけで sort する。

Cost は checked certificate records と explicit に参照された context evidence に対して、設定
limits 内で線形である。Checker は unrelated dependency artifact を scan せず、alternate fact、
trace、substitution、proof を search してはならない。

Task 16 は deterministic checker step budget を公開する。Stopped check は `timeout` を返し、
partial acceptance を返してはならない。Parser-owned malformed bytes は
`malformed_certificate` のままである。Service-envelope witness normalization と external
cancellation-token plumbing はこの crate の外の統合作業である。Documented envelope が提供
されるまで、それらは `external_dependency_gap` のままであり、kernel service は mock しない。

## Gap classification

- `spec_gap`: task 13 以前は、sub-checker report、imported facts、explicit cluster traces、
  derived facts、final-goal acceptance をどう合成するかを定義する local `checker` module
  contract がなかった。この spec は tasks 14-16 のためにその contract を閉じる。
- `test_gap`: task 14 は imported-fact validation tests を必要とする。Task 15 は explicit
  cluster/reduction trace replay tests、または記録済み `external_dependency_gap` を必要とする。
  Task 16 は end-to-end check-service と final-goal tests を必要とする。
- `external_dependency_gap`: source-derived formula/substitution evidence、migration audit
  用の legacy ATP proof translation、`mizar-checker` による cluster trace payload
  production、derived fact payload schemas、service-envelope witness normalization、
  cancellation token plumbing、proof/cache/artifact consumers は、この crate の active
  input ではない。Missing producer / consumer integration はここで mock しない。
- `deferred`: proof-policy projection、witness storage、cache reuse、artifact emission、
  backend-candidate selection、external worker scheduling は `mizar-kernel` の外に残る。

## Planned tests

Task 14 は以下の Rust tests を追加しなければならない:

- imported axiom / theorem evidence は identity、fingerprint、proof status が parsed
  requirement を満たす場合だけ accepted される;
- imported-fact context / provenance 欠如は `missing_provenance`;
- unavailable または mismatched imported facts は `unresolved_symbol`;
- imported clause evidence は resolution replay 前に certificate profile、symbol manifest、
  variable manifest、resource limits に対して validate される;
- mismatched `normalized_clause_fingerprint` と recomputed clause-content fingerprint
  mismatch は imported clause が resolution replay に入る前に rejected される;
- unused malformed imported context entries は無視される。

Task 33 は以下の Rust tests を追加しなければならない:

- architecture-18 statement fingerprint が kernel formula-tree fingerprint と異なるが、
  canonical projection payload が一致する projected imported statement。
- stale projection statement fingerprint、formula-projection mismatch、非正準 projection
  payload が parser で reject されること。
- context-side projection mismatch が SAT encoding 前に `unresolved_symbol` として reject
  されること。

Task 15 は以下の Rust tests を追加しなければならない:

- explicit cluster / reduction traces は recorded evidence からだけ accepted される;
- hidden transitive expansion、malformed または over-budget な reduction substitution
  evidence、missing guard evidence、dependency mismatch、strategy-audit または
  result-commitment mismatch は、failed check に応じて `invalid_cluster_trace` または
  `resource_exhaustion`;
- nonempty trace ids が要求された場合の cluster trace context / provenance 欠如は
  `missing_provenance`;
- upstream trace payload が未準備なら、fail-closed `external_dependency_gap` behavior を
  assert する。

Task 16 は task-22 pipeline inventory の legacy Rust tests を追加した。Task-23 後の
work は、それらの tests を migration/audit coverage としてのみ保持しなければならない。
通常 acceptance tests は tasks 25-28 の formula/substitution evidence、deterministic SAT
encoding、SAT-backed checking に移る。Legacy task-16 coverage は以下を含む:

- checked imports、substitutions、resolution trace、optional cluster trace、final-goal
  validation からの legacy full-pipeline audit replay。これは accepted proof output ではなく
  rejected audit data として報告される;
- final-goal mismatch と unchecked final reference が deterministic に rejected される;
- duplicate context id、duplicate evidence id、simultaneous imported/cluster context
  failures は fail-fast pipeline で解決され、single rejection record が stable location を持つ;
- sub-checker report の accidental reuse を report/input binding が防ぐ;
- shuffled context construction と shuffled caller input order、同一 target の tie preservation の
  下でも result ordering が deterministic である;
- externally attested imported facts の policy taint propagation;
- nonempty または final-goal-referenced derived facts は、documented payload schema が存在する
  まで fail-closed に rejected される;
- deterministic checker step budgets は `timeout`、checker-owned deterministic resource
  limits は `resource_exhaustion` として rejected され、service-envelope witness normalization /
  cancellation token plumbing は mock せず `external_dependency_gap` として記録される;
- trusted-boundary lint/test set が trust statement を mirror すること: proof search、
  ATP search、external SAT/ATP process invocation、premise selection、overload
  resolution、cluster search、registration activation、implicit coercion insertion、
  fallback inference、source loading、hidden dependency-artifact reads、
  ATP/proof/cache/artifact coupling、unordered iteration、wall-clock/random read、
  global mutable-state read がないこと。kernel-built evidence problem に対する trusted
  in-process SAT checking は closeout 後 task 23-29 で扱う。

## 構成的な有限 record

`check_finite_structure` は唯一の canonical `mizar_resolve::resolved_ast::builtin_tg_interface` provider から得る認証済み TG に基づいて（Resolver candidate は受け付けず） [固定 view](../../mizar-core/en/elaborator.md) の Core 義務を検査する。対・有限和で有限集合を構成し、外延性で正規化し、Kuratowski 単射性で functional ground-key graph の一意な値を回収する。guard 仮定には正確な unique-edge 定義が必要で、不透明 key・不明確/不在射影・不正定義・未証明 guard は拒否する。抽象 Property は値の等式を与えず、field 等式から広い guard 上の外延性は導かない。借用結果は正確な Core/goal を示すだけで、source 対応・再利用可能 status は与えない。 等式仮定は正確な正規化 operand pair を保持し、仮定された等式だけを許し、その selector subject の外延的等式は導かない。

## ローカル定義

各ローカル構造体の[Core の証明義務](../../mizar-core/ja/elaborator.md)を再構築し、
同じスキーマと TG 基盤で有限レコード検査の成功を要求する。各定義パラメータを独立に検査する。
検査済みの集約値は、ガードを満たす当該の添字に限って存在証拠を与える。
射影の簡約前にすべての添字項と各フィールドを先行宣言と照合する。選択結果を引数や
次の選択の対象に使う場合は、元の対象について証明済みのセレクタガードを具体化し、
完全なインスタンスを照合する。追加の呼び出し条件は別に検査する。
代入は添字とフィールドに作用する。宣言と順序付きの添字列が一致するときに限って、
検査済みのガードと射影の法則を具体化する。適用条件と前提の両方で射影を簡約する。
束縛変数については引き続きその変数自身のガードを要求する。フィールドの等式は定理の前提に加えない。

存在量化では先頭の Structure ガードが束縛変数自身に適用されている場合に限り、
本体の検査中だけそのガードを仮定する。正規化後の本体がそのガードだけになり、添字が
存在証拠に依存しなければ、当該の添字で検査済みの集約値により存在を証明できる。

`EmptySet` の使用前に TG の空像の導出を再検査する。
この集合への所属は偽に簡約する。引数のガードが自明で、このリテラルを値とする無条件の関手の等式を引用した場合も同様に扱う。
非空の `Enumeration` は現在のガード下で各要素を検査する。
TG の対の公理で単集合を作り、有限和で残りの要素を順に加える。外延性により代入後も構造上の重複を除ける。
列挙された項の所属目標は証明できる。所属の前提は証人の導入に使えるように保つ。
等式の各辺で、引用した無条件の `equals` 定義を高々一度展開して比較する。
引用した二引数の定義が非順序対の所属条件と厳密に一致すれば、入れ子の対でも外延性により列挙に帰着する。
比較で一致しない場合は等式の真偽を確定しない。結果ガードは引き続きすべて検査する。
所属の両オペランドがそれぞれ値の比較または現在の分岐の肯定等式で一致した場合に限り、所属を移送する。
解決済みの宣言の同一性と静的型は変更しない。異なる関手間で順序対の単射性を用いるには、
他方の適用がその引数のまま引用済みの構成子を適用した値に等しいことを先に証明する。

`check_definitions` は processor の TG 基盤で[封じた項目](../../mizar-checker/ja/source_sequent.md)ごとに先行する受理済み宣言だけを使う。入れ子の適用域、結果ガード、独立した存在を別々に検査する。条件付定義の重なる全枝には同時ガード下での一致を要求する。条件付き等式と述語同値は受理後だけ使える。命題含意は有限順序数用検査で不透明な原子、等号の反射律と対称律を扱う。

暗黙的な関手では、新しい結果候補ごとに結果ガードと全分岐の条件付き定義式を再構成する。
すべての入力ガードと明示的な仮定の下で、存在と二候補の一致を独立に証明する。
直接の引用は閉じた義務と照合できる。ブロックでは定義域の条件と番号付き局所事実を分ける。
構成的に検査できる場合も明示された証明をすべて再検査する。省略された証明は構成的検査の成功を要する。
重なり、性質、形成、型の非空性は独立に検査する。

目標の簡約前に明示的な証明ブロックを再検査する。束縛変数が現れない場合も証人の項を
局所文脈で検査し、ガードを含む存在命題の本体全体に代入する。各子証明を検査してから
その命題を使えるようにする。終端の証明に渡す局所事実は引用されたものに限る。
`iff` の証明と量化命題の再利用では、束縛変数の改名を許して正規化後の式全体を比較する。
対応する同種の量化子を、ガードを含む両方の本体に現れない共通の変数で開く。
外側の変数への参照、自由項、解決済みの記号を区別し、比較の外に証人を持ち出さない。
連言の各項は独立に検査する。選言の各項を試す前に、正規化した選言全体を項の順序を保ち、
束縛変数の改名を許して利用可能な各前提と照合する。既知の一項でも選言を証明できる。
前提で場合分けする際は各分岐の文脈を分けて両方を証明する。

Structure 引数を持つ引用済み述語は、全引数のガードを具体化した条件のもとで、検査済みの無条件定義の同値式を使う。
現在の前提と目標のうち未展開の束縛子の外側で具体化し、一括代入でも受け手、添字、フィールド位置を保持する。

明示的に引用した検査済みの先行定理は、閉じた式全体が束縛変数の改名まで一致する目標に使える。
同じ列で検査した import 先の定理も対象とする。
assert の検査では再検証した公開定理の元宣言も引用できる。各 `Assertion` は同じガード付き定理の手順で順に検査し、
証明できなければ `kernel.assertion.unproved` を返す。assert や登録の整合性検査は定理として引用できない。
全称前提と引用定理の先頭の全称変数を、
未展開の束縛子の外にある対応する項から求める。捕獲を避けて一括代入し、ガードを含む式全体の一致を要求する。
具体例は大域的な事実に追加しない。
Algorithm 内の個別の assert では宣言元の全項目と適用を検査してから局所手順を再生する。
状態の仮定は生成した証明義務の次の含意からだけ取り出す。先行表明は式の成立条件と
証明を検査できた場合だけ加える。結論に現れない定理の引数を証明済みの連言項から求め、
一括代入した式全体とすべてのガードを検査する。定理の単独引用で目標の先頭の全称量化が定理より少なく一つ以上ある場合は、
定理・目標・局所前提に現れない相異なる変数で各束縛子を開き、開いた目標全体が同時置換の結果と一致するか検査する。
一般化するのはこの新しい変数だけで、自由な局所項は固定する。
対象の表明で特殊化が失敗した場合、単独で引用した定理の最上位の連言から全称命題を取り出せる。
定義は展開せず、すべてのガードを含む命題全体を束縛変数の改名の範囲で照合する。
複数引用では各原宣言と種別を再生位置と照合してから、引用した全位置を通常の定理検査に渡す。
適格な引用をすべて導出に使う必要はない。目標の先頭の全称量化を順に開き、ガードを含む残りの式全体を
定理の同時置換の結果と照合する。併用時は必要に応じて閉じた定理を宣言順に一度ずつ局所前提に加える。
述語定義の単独引用には通常の定理検査を使う。
保存値の等式には一致する局所事実を要求する。
単独の転送は置換前後が同じ全称具体例であることを要求する。
直接の所属は引用した定義だけを展開し、条件付き代入の両経路の含意を仮定なしで証明する。

証明の末端で、変数の所属を前提とする全称命題を、包含関係から導いた所属も含めて具体化する。
追加する事実の数は残りの証明予算以内とし、導いた存在命題を開く前に使用済みの規則を取り除く。
目標を分解する前に、未展開の束縛子の外にある所属式の左辺で全称前提を具体化する。
変数捕獲を避けて代入し、ガードを含む正規化した式全体を束縛変数の改名まで照合する。
新鮮な任意の対象について両集合への所属が同値なら、左右どちらの順でも TG の外延性を使える。
等式では二つの全称束縛子に両辺を両順序で代入し、ガードの各連言項と正規化した結論の完全一致を要求する。
キーが変数でないときは、外側の所属ガードを確立済みの事実と照合し、事実を追加せずに結論の連言項にある条件付き等式を試す。
同じ関手の適用どうしで所属を移送するときも、一か所だけ異なる引数にこの等式を使える。他の引数は順序を含めて一致させる。

所属条件による定義は分出の前に集合上界を要する。等式は単集合、連言は既存上界の制限、選言は和集合を使う。Kuratowski 対の直積は二段の関数的置換と和集合で構成し、射影はグラフの二重和集合で抑える。外延性で一意性を得る。適用は定義域内で対応する関数的な辺、域外で独立な既定値を使う。
存在命題の証人には、所属が確立した関手適用の各引数を試す。所属の移送を許してその事実から連言の一項を確立し、変数捕獲を避けた同じ代入でガードを含む残りの項をすべて証明する。

パラメーター、結果型、Mode 本体の居住性に用いる存在登録は、型が完全に一致し、
局所または[当該モジュールから可視](../../mizar-checker/ja/source_sequent.md#インポートした登録によるビュー)な先行項目に限る。
登録自身と依存 Mode を使わず証人を検査する。条件付き全域グラフは余域が空なら空グラフ、それ以外は余域要素の単集合との直積を使う。証人と定理では引用された先行法則だけを展開する。Mode は右辺全体の存在を、sethood は別の集合上界を、正確な台集合は双方向の含意を要する。実行や export の根拠は与えない。
