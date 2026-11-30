# ネイティブ抽出戦略 — Doc21 の設計入力

正本は英語の [English companion](../en/extract_backend.md)。設計・計測計画のみであり、backend、JIT、ABI、library、configuration 既定値、public interface を選定しない。Doc21 の target 決定と規範的 backend 定義は未完、Doc22 の実装も提供しない。
調整担当：[mizar-doc](./00.crate_plan.md)。根拠：[§20.10](../../../spec/en/20.algorithm_and_verification.md#2010-code-extraction)、[architecture13](../../architecture/en/13.documentation_and_extraction.md#extraction-pipeline)、[internal05](../../internal/en/05.documentation_extraction.md#extraction-pipeline)。[Doc16](./extract_select.md) の ES-Q1–ES-Q7 と選択 policy は採用しない。

## 共通 lowering と refinement

抽出は外部 program 用の検証済み terminating algorithm を対象とし、有効 policy 下で必要 obligation が受理され、source/dependency artifact と完全な executable projection が一致する必要がある。root/dependency closure、private root、外部 attestation、分類は Doc16–17 に残す。signature、source、proof-status 名、target compile 成功だけでは不十分。body、policy evidence、mapping、必要 source map の欠落は該当 item を阻止し、dependency source の再解析や未検証 IR で補わない。
EXEC-02 option C に従い、checked Core/CFG からの実行意味と refinement 義務を共有し、MVM instruction/serialization と抽出 emission format は分ける。Doc18–20 が projection/erasure を所有し、新しい共通 IR 型・crate・wire format・重複意味 lowering を要求しない。EXEC-01 の exec/exec-01 runtime-value 設計は統合待ちの暫定入力であり実装済み runtime/layout ではない。EXEC-03 は参考で必須依存ではない。
profile と typing/context evidence ごとに、well-formed native value と数学的値を結ぶ部分抽象化 α を置く。locals、引数、heap 観測、control position と checked 状態を対応させる。entry は元の call の domain/precondition と表現 evidence を要し、各 operation は評価順、local mutation、alias 観測、分岐・call・return を保存する。有限正常 return は同じ前提で checked result と検証済み contract を保存する。lowered operation/call は有限の native progress を要し、十分な resource があるとき source の正常実行から対応する native 正常 return に到達する。新たな発散や無限の管理 step を導入しない。既存 terminating 保証の保存であり有限 budget 内の完了保証ではない。compile 成功・差分一致・benchmark だけでは refinement を証明しない。
[§20.13.5](../../../spec/en/20.algorithm_and_verification.md#20135-ghost-variable-erasure) と architecture13 に従う ghost/proof/specification state だけを消去し、runtime effect と policy 必須 check を残す。ghost escape は拒否または producer defect であり host default で補わない。partial algorithm は対象外。未対応 Pick、noncomputable function、実行 decider の欠落は暗黙探索・stub・文の省略ではなく明示拒否する。

| 関心 | 対応義務と未選択候補 |
|---|---|
| 数値 | Nat/Integer は無限精度の結果・domain guard・overflow 前の昇格が必要。wrap/飽和/浮動小数近似は禁止。除算・剰余・符号・変換は実際の定義に従う。Rust BigInt/BigUint と C GMP は primitive 登録ではなく候補。他 carrier は正確な実現がなければ拒否。 |
| collection・構文 | sequence index/base/bounds、正確な length/cardinality、set の重複除去・外延的等価、map の定義別 duplicate-key/absence を保存。equality/hash/order、衝突、表現間比較も対応が必要。Vec/tree/hash/bitset/shared syntax は候補であり host iteration/address を数学的 identity にしない。旧 alias、構文の構造 identity/context、重複 child、展開した ghost size を保存。 |
| call・FFI | 綴りではなく resolved identity と全 runtime dependency を束縛する。host binding は domain/result/effect、ownership/lifetime/alias、calling convention、layout、error translation を要する。Rust container/GMP 内部を portable ABI とせず、未知 binding/version は拒否。checked algorithm にない global mutation/I/O/非決定性を導入しない。 |
| 失敗・resource | source runtime failure、未対応 lowering、不正入力、枯渇を正常 return と区別。fail/zero division/allocation failure/trap/panic/exception を default result や非 return 定理にしない。実装前に境界処理を定義し unwind/undefined behavior で意味を代用しない。native resource 単位は独自に説明し MVM gas と同一視しない。 |

これは保存義務であり library 定義ではない。[num-bigint](https://docs.rs/num-bigint/latest/num_bigint/) の allocated big integers、[GMP division](https://gmplib.org/manual/Integer-Division.html) の丸め family は Mizar 対応を自動保証しない。Rust の [overflow](https://doc.rust-lang.org/reference/behavior-not-considered-unsafe.html#integer-overflow)、[FFI](https://doc.rust-lang.org/reference/items/external-blocks.html)、[HashSet の任意順 iteration](https://doc.rust-lang.org/std/collections/struct.HashSet.html) にも明示 mapping が必要。

## native 方式の比較

cost は対応計測の仮説であり Mizar 実測ではない。全方式で正確な numeric/collection binding、source traceability、監査可能な lowering が必要。AOT/JIT は配備方式であり正当性の根拠ではなく、JIT 採用も提案しない。

| 方式 | compile・実行・memory | 移植性・依存・ABI・保守 |
|---|---|---|
| Rust source | rustc optimization と pure-Rust big integers/collection の候補。clean/dependency、incremental/unchanged、generic 展開、link、allocation/copy を測る。source の単純さから最速性を推定しない。 | rustc/crates/features/linker/target を固定。ownership は意味や erasure の証明ではない。FFI wrapper/panic 処理と emitter/binding/compiler 更新の保守が必要。source は inspection 可能。 |
| C source + GMP | mpz_t と別途定義する sequence/set/map runtime。C compile/link、GMP call/変換、allocation/copy/init/clear を測る。最適化・throughput は workload 依存。 | C compiler/header、GMP build/link/license、target ABI を確認。明示 ownership/destruction/bounds で leak/alias error/undefined behavior を防ぐ。source は inspection 可能だが wrapper と配布の保守が増す。 |
| direct LLVM | source frontend を省き、IR 構築・検証・最適化・codegen/link、compiler RSS、runtime allocation/throughput を分ける。fixed-width arithmetic にも exact fallback が必要。 | [LLVM IR](https://llvm.org/docs/LangRef.html) の layout/calling convention/undefined・poison 条件を満たす。version/toolchain/runtime 統合の保守と対象 target/linker/library の確認を要する。 |
| direct Cranelift | [Cranelift](https://cranelift.dev/) は compile speed を重視し AOT/JIT embedding を提供。異なる最適化範囲の compile/実行 tradeoff は仮説として IR 構築・codegen/link・RSS・runtime cost を測る。big integers/collection は runtime call。 | Rust library 統合でも link/runtime 配布/ABI/trap/ISA・OS 対応検証は残る。crate/ISA 固定と API/codegen 更新の保守が必要。compiler の正当性検討は抽出全体の証明ではない。 |

他方式には具体的な配備/計測上の利点と同じ義務が必要。独自 machine-code generator は encoding/register allocation/ABI/platform 保守を増やす一方、根拠となる要求がないため延期。MVM は独立 baseline であり native 前提や自動抽出資格ではない。
source/IR の決定性は stable symbol order/mangling/reverse map を要し timestamp/random traversal/absolute path を入れない。Doc21/23 は object/executable byte 再現性と区別し target triple/CPU features/compiler/linker/runtime/options/dependencies/environment を固定、path/build ID/archive order を制御し独立 build 間で比較する。target/toolchain をまたぐ byte identity は約束しない。native build identity と artifact semantic identity は別で schema/cache-key は凍結しない。

## 段階的推奨と対応計測

既存 owner と最小の semantic/profile 義務を凍結し、真正 authenticated positive fixture と独立 oracle を一つ成立させてから拡大する。R4/EXEC-01 direct-return 候補は plumbing の確認のみで数値・collection・speedup の根拠ではない。accepted terminating body を捏造せず既存 Open fixture を実行済みと扱わない。
Doc21 が workload 要求と配備・保守を比較する。不足 evidence には別途許可する限定 toolchain feasibility probe を用い、検証済み end-to-end 抽出と区別する。比較のため backend を四つ実装しない。Doc21 が正当性・配備根拠と実測または計測不可の明示により最初の一つを決め、Doc22 はそれだけ開始する。別方式は未達要求が正当化してから一般化。これは順序推奨であり target 決定や新規 dispatch queue ではない。
[PERF-A01/A06 と実行計測計画](../../performance_optimization_roadmap.md#algorithm-execution-performance-owner-direction-2026-11-30)、[MVM corpus](../../mizar-test/en/mvm_corpus_matrix.md) を再利用。真正 route で checked algorithm/domain/input/oracle/precondition を揃える。return/call、integer bit 長、sequence/set/map の長さ・重複・衝突・順序・alias、syntax sharing は producer 準備に合わせる。未対応 route は unavailable とし丸めた native 作業と正確な MVM 作業を比較しない。
verification/validated load/selection・erasure/emission・IR 構築/optimization・codegen/link/native load/入出力変換/実行/allocation/任意 admission・replay を分離。one-shot は process startup を含め repeated call は別測定。clean/unchanged/affected-item rebuild の cache 状態と分離不能 interval を明示。revision/dirty identity、host/CPU/OS、tools/options/runtime、concurrency、commands、input size、反復・分布と raw log は doc 外へ。wall/CPU、throughput、RSS、観測可能な allocation/live bytes、source/object/executable size を報告。paired run 順を無作為化し instrumentation on/off 等価を確認。普遍的 release threshold は設けない。
n 回で T_native(n)=C_native+L_native+n·(X_native+E_native) とし compile/link C、load L、境界変換/call X、実行 E を分ける。T_baseline(n)=C_baseline+L_baseline+n·(X_baseline+E_baseline) と比較し両方の真正 validation/cache 状態を含める。native 一回 cost が低く追加 startup を償却できる場合のみ break-even が存在。誤差範囲を示し未対応/未観測の break-even を主張しない。admission/replay は別記し省略による proof-time speedup を主張しない。

## 正当性 control と owner 引継ぎ

六つの計画 group を後続 owner 契約の具体 fixture/case cap にする。差分 test に独立 exact oracle と operation/refinement 論証を併用し、共通 lowering defect を見落とさない。golden source/link 成功/速い実行だけでは correctness/proof credit を得ない。

| input/control | 必要な観測 |
|---|---|
| 適格 terminating root と partial/Open/stale/missing body・dependency | 採用済み Doc16 policy で完全適格なものだけ emission。他は所有 stage で失敗。この真正 fixture を先に成立させる。 |
| ghost/proof と escape/unsupported Pick・decider・binding | 消去 state は消え runtime check/effect は残る。未対応は部分 item 出力なしで拒否。 |
| 数値・collection 表現間比較 | small/big 境界、負の除算/変換 domain、重複/衝突/等価/index/旧 alias を独立 exact oracle で確認。wrap/host 順依存/mutation leak なし。 |
| reached failure と primitive/call 中断 | 正常結果/default/非 return 定理なし。target error を封じ stage 別 failure/resource 区分を保存。 |
| 同一入力再 build と body/runtime/toolchain/target/options 変更 | 約束した再現性と完全な source/build lineage。異なる identity の build を再利用しない。schema/compatibility policy は既存 owner。 |
| native value を computation proof/replay へ提出 | 自動 E5/computed/kernel_verified/cache 昇格/admission なし。将来 route も別途 trust/evidence review と provenance/precondition/closure/policy check が必要。 |

| 既存 owner | 限定引継ぎと残る判断 |
|---|---|
| Doc16–17 / [selection](./extract_select.md) | ES-Q と selection/refusal control を採用。ここで policy/diagnostic/subset を追加しない。 |
| Core / [R2 correspondence](../../mizar-core/en/mvm_correspondence.md)、EXEC-01/02 | authentic typed body/operation/value refinement を供給。共通意味は必須 concrete IR ではなく拡張前に library identity/domain を解決。 |
| Doc18–20 | producer 準備後に target-neutral RuntimeIr/erasure/source map を凍結。重複 source lowering と ghost escape を防ぐ。 |
| Doc21–22 / Doc23 publisher | target 一つ、numeric/collection binding、ABI/error 処理、決定性の範囲を選び positive/refusal control 付き限定 emission/publication 契約へ。本計画から readiness は得ない。 |
| Artifact / [R3](../../mizar-artifact/en/mvm_runtime_export.md)、VC / [R4](../../mizar-vc/en/mvm_executor.md) | validated executable/dependency/version と actual return の所有を維持。native 完成を MVM gate とせず R3-Q1 も解決しない。 |
| VC / [R6](../../mizar-vc/en/mvm_computation_admission.md)、Proof / [R7](../../mizar-proof/en/mvm_computation_import.md)、Artifact/Cache | 外部 native 出力は by-computation evidence ではない。別 review の compiler/runtime trust または独立検査 evidence でも body/input/context/transitive/runtime identity と R6/R7 admission/replay/status/cache policy が必要。新 Kernel rule/unchecked fallback なし。 |
| Test / PERF-A01 と既存 corpus | genuine route だけで独立 oracle/negative control 付き限定計測を凍結。未計測 phase を明示。 |

VC53-E1、P6/P13、P10、PERF-A01、既存 execution/admission gate をすべて維持。表現/backend/最適化は内部の後続設計に残し、言語意図、proof policy、owner-gated scope、coverage status は変更しない。
