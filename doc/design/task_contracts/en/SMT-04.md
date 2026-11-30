# Task SMT-04: Structured solver model extraction

Canonical language: English; [Japanese pointer](../ja/SMT-04.md).
Status: frozen implementation slice; gate tier: full (new public model producer and fail-closed boundary).
Owner: [atp plan](../../mizar-atp/en/00.crate_plan.md); consumers: Core, VC, Driver, LSP.
Dependencies: SMT-01 projection design; existing uninterpreted emitter; owner decision G-SMT-04-SOLVER selects CVC5 1.1.2. ATP 32 remains a separate consumer.
Authority: [ATP translation/backend](../../../spec/en/21.source_code_annotation_and_atp.md#2172-problem-translation-pipeline-translator), [counterexample diagnostics](../../../spec/en/22.error_handling_and_diagnostics.md#2243-counterexample-generation-integration), [encoding/polarity](../../architecture/en/09.atp_interface_protocol.md#encoding-strategy), and [model projection](../../mizar-atp/en/smtlib_encoder.md#evidence-and-model-projection-interfaces). No language or acceptance change is authorized.

## Scope

Implement the reusable [CVC5 value producer](../../mizar-atp/en/backend.md#cvc5-model-values) over the existing UF encoding. Extract nullary predicates as Bool and nullary functions as abstract elements of exactly `mizar_universe`; retain unresolved interpretations explicitly. Bind results to the exact immutable problem, target, resolved symbol identities and provenance. Distinguish SAT with unvalidated values, UNSAT, unknown, timeout and errors. All model projections remain unvalidated, including pruned-premise and quantified inputs; no result is a concrete source counterexample.

Gap: `source_drift`/`test_gap`: the generic runner captures bytes but has no typed model producer; SMT-01 owns design only. Add the producer under `backend`, its focused tests, and paired backend ownership documentation. Keep the existing emitter output unchanged. The solver contract is CVC5 1.1.2, invoked by an explicit absolute executable path (provisioned wrapper `/data/project/toolchains/cvc5-1.1.2/bin/cvc5`); reject other versions and incomplete output.

Deferred: native theories and widths, positive-arity function interpretations, source-level validation, ATP 32 configuration/diagnostics, Oirase replay and sessions. Forbidden: automatic statement search, E0310, proof/status promotion, source-spec/test-intent changes, owner-gated scope, arbitrary model text as trusted evidence. Existing spec coverage/trace status and native-theory deferrals stay unchanged.

## Tests and exit

Six test families (cap six): (1) genuine SAT: nullary Bool/universe values with resolved source/provenance, explicit abstract/unvalidated and missing interpretation records; (2) genuine UNSAT: no model or proof promotion; (3) genuine quantified unknown and bounded timeout: distinct non-model outcomes; (4) malformed, missing, duplicate, foreign-symbol, wrong-sort, truncated output or wrong solver version: fail closed; (5) wrong target: refuse before execution, and pruned SAT: preserve the pruned identity and unvalidated level; (6) unsupported encoding/native inputs: refuse, without changing existing encoder/consumer behavior. Establish one genuine SAT fixture before other cases.

Independent phases: specification/trust before freeze; test sufficiency; implementation precision; volume/scope; paired source/document consistency and final gate/score review. Freeze runs both lint_policy suites, including links/fragments. Implementation runs fmt, all-target/all-feature Clippy with warnings denied, both lint_policy suites, `cargo test -p mizar-atp`, and a genuine pinned-wrapper producer E2E. Unchanged resolver/cache/evidence heavy matrices defer to integration cadence; full workspace tests follow cadence only.

Exit: genuine reusable typed value producer with explicit unvalidated level and focused refusal coverage. ATP 32 retains its statement-review exit; no validated-counterexample or native-theory completion credit.
