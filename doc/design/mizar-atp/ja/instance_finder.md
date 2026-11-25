# バックエンド不要のインスタンス探索

正本: [English](../en/instance_finder.md)。根拠は仕様 §21.7.1–§21.7.5 と [architecture 10](../../architecture/ja/10.atp_backend_integration.md) にある。

## API と境界

`instance_finder::find_instance_evidence(&AtpProblem, &EncodedBackendProblem, &VcKernelEvidenceHandoff, Option<[u64; 4]>, Option<&[String]>) -> Result<Option<CandidateKernelEvidence>, String>` はバックエンドなしで探索する。`CandidateKernelEvidence` は既存の `BackendCandidateEvidence` transport の再公開であり、証明の受理状態を与えない。
構造化問題は encoded 入力全体を再現し、元の local handoff の target、source formula、provenance と一致しなければならない。対応範囲は local formula evidence、先頭の全称量化された前提、量化されていない goal（元 Kernel variable ID と対応する自由変数を含む）であり、type guard は認証済み前提と完全に一致する重複に限る。encoded property、既存の substitution payload、未対応の式や項は fail closed とする。encoded problem 外の前提は使わない。
参考用 used-premise label は実際の前提 label へ探索を制限するだけであり、未知または conjecture の label は無効とする。backend trace、log、report から式や信頼された事実を得ない。

## Scoped theorem の対応

[限定 theorem producer](../en/translator.md#source-theorem-scoped-sequent) の、外部 axiom がゼロ、元の local guard が一つ、全称量化した guarded reflexive conjecture の形にも対応する。前件と後件を同じ binder/manifest-variable 対応で元 guard/goal と照合する。handoff に結び付く primitive metadata suffix 全体と、共通の正規 source/module/binder prefix、role/source row、generated-binder 対応を要求する。opaque な Core identity は一致の metadata であり、独立に認証した origin とは扱わない。
元の local guard、goal、context、provenance を wire に保持し、前提置換は加えない。共通 local variable は rigid な等式探索項として term 上限に数えるが ground 置換領域には加えない。十分な最小上限は `[1,0,1,2]`。上限指定なし、または term、equality-name、query 上限不足なら証拠を返さない。一般の量化 conjecture と非反射的 scoped goal は未対応。既存 guarded backend route は実際の finder 結果を利用できるが、Driver 登録は別作業である。

## 探索と上限

呼出側は [verifier-policy limits](../../mizar-proof/en/policy.md#instance-search-limits) をそのまま渡す。None は証拠を返さず、Some はゼロを含む値をそのまま扱う。4 座標は distinct observed/generated ground terms、premise-instantiation candidates（ground 前提の空置換を含む）、named equality-instance candidates、kernel/SAT checks の上限である。上限到達による探索失敗は証拠を返さない。
goal 変数は rigid な等式探索項として term 上限に数え、前提置換から除外する。異なる ATP goal 変数は異なる Kernel variable ID に対応しなければならない。
置換の定義域は既存の観測済み閉部分項に固定する。名前付き等式探索は有限個の置換インスタンスの部分項も使うが、置換の定義域へ追加しない。前提の原子と観測済み ground 原子の完全な構造照合を優先し、反復変数の一貫性と定義域を検査する。未照合・部分照合の形には遅延した決定的 Cartesian fallback を残す。重複置換と冗長な symmetry、transitivity、congruence 名を省く。同じ引数は恒真または先行する reflexivity で覆われる。rigid goal 項を含む reflexivity は維持する。等式の式は渡さず、kernel が名前から構築する。
Kernel/SAT は累積候補を8件ずつ決定的に検査し、上限到達前の最後の部分 batch も検査する。同じ wire は再検査しない。4 上限は実際の distinct 項、前提候補、等式名、Kernel query を数える。順序と batch により固定予算内で見つかる証明は変わり得る。信頼境界へ incremental SAT 状態は導入しない。
元の source/provenance と goal binding を local wire に保持する。返す候補はすべて、元の handoff context に対する通常の kernel evidence checker を通過する。利用側も通常の kernel 受理と policy 検査を維持する。
backend extraction、portfolio execution、source-language extraction の完全性、proof witness、publication、cache reuse は別作業とし、task-29 joint corpus の拒否を維持する。

## テスト

translator tests は実際の構造化・encoded 問題と local wire を用い、first-order instantiation、congruence/transitivity の等式鎖、両 encoder による決定的な backend-free 探索、上限と exhaustion、各候補の独立 kernel 検査、stale input と偽 report を検査する。照合、fallback、重複除去、batch 境界の回帰検査と、時間および Kernel 検証済み証明成功を記録する opt-in 幾何 profile を設ける。backend success report で kernel 受理を代用しない。
