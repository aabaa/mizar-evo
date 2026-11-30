# Task TRACER-COMPUTABILITY-REQUIREMENTS: Reference Tracerの実行機能要件調査

canonical English: [TRACER-COMPUTABILITY-REQUIREMENTS](../en/TRACER-COMPUTABILITY-REQUIREMENTS.md). Owner: [mizar-core](../../mizar-core/ja/00.crate_plan.md)。凍結済みの設計・棚卸しのみ。本体の新機能・実行済み状態を承認しない。[formal PR #43](https://github.com/aabaa/mizar-evo-formal/pull/43#issuecomment-7263199102)を具体的なユースケースとする。
既存PRED-ARG-PARENS・直接importの確認、有限集合/列のiteration、集合・Map・順序対・等号・列挙/濃度・自然数・グラフ操作について、実際のライブラリ定義と実行可能な実装、未対応箇所を対応付ける。MML移植を必須にせず、既存機能を再利用する。
数学的Functor/Predicateの計算可能性を§20.7.2/20.9.3に照らして調査し、検証済みterminating Algorithmのpromotion、既存実装、真偽値を返す判定Algorithmと数学的述語との対応証明等を比較する。存在/一意性や論理式の記述だけでは実行可能にならない。任意の述語の決定可能性や暗黙のATP呼出しを仮定しない。追加機構は具体的な不足を確認してから別途設計する。
P10/Core44/49・VC49・MVM-R2〜R8・ALG-MVM-EVALUATIONの既存所有者と依存条件を維持する。最小の真正なTracer helperから段階的に回帰テストを検討し、実行、形式的対応証明、by computation受理を区別する。集合の走査順による成功結果の差や未実装の演算を正当化しない。formal #17/#20/#24/#37と連携。VC53-E1、P6/P13、PERF-A01の順序、新構文・信頼基盤・受理方針を変更しない。
