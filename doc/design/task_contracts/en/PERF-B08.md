# Task PERF-B08: Term Bank and retrieval primitives
Canonical language: English; [Japanese pointer](../ja/PERF-B08.md).
Status: frozen contract. Gate: full; first Core retrieval implementation.
Owner: [Core plan](../../mizar-core/en/00.crate_plan.md); consumers: future Cache/ATP retrieval owners.
Dependencies: reviewed [B07](PERF-B07.md), [B04](PERF-B04.md), [B06](PERF-B06.md), and [A07](PERF-A07.md) baseline.

## Authority and scope

Authority: [term encoding](../../../spec/en/13.term_expression.md#138-logic-encoding-details), [binding architecture](../../architecture/en/16.substitution_and_binding.md), [Core invariants](../../mizar-core/en/core_ir.md), [binding owner](../../mizar-core/en/binder_normalization.md#term-bank-and-retrieval), [B07 identities and relations](../../mizar-artifact/en/store.md#semantic-bank-and-optional-sharing), and [roadmap](../../performance_optimization_roadmap.md#work-packages).
Gap: `source_drift`/`test_gap`; Core has immutable occurrence arenas and validated canonical binding, but no shared typed semantic lookup keys or structural retrieval primitives.
Implement an immutable module-local bank in existing `binder_normalization.rs`, reusing Core rows and Checker normalized types rather than adding another occurrence arena. Separate shared semantic keys from original occurrence IDs/provenance. Freeze tuple, context, supported relations and validation in the binding owner before implementation.
Scope: one borrowed CoreIr, BinderContext, NormalizedTypeTable and complete occurrence/type association; exact, variant, stored generalization, stored instance, unification, and subterm positions with an explicit base relation. Only declared schematic term-variable positions are substitutable. Other variables and generated-origin metadata remain rigid. Every result is advisory and retains owner rechecking.
Exact lookup uses collision-free structural keys with canonical child references; other relations use exhaustive typed first-order matching. No incomplete filter may return a complete negative answer. Retain identical-input determinism, occurrence memberships and visibility filtering.
Affected: existing binding source/tests and paired owner documents, CoreTermKind ordering traits if required for shallow keys, this contract pair and paired Core plan links. No lower-stage ownership or coverage-audit change.
Forbidden: language/spec/test-intent/diagnostic or acceptance changes; binary publication/schema/migration; persistent indexes/overlays; cross-module/context sharing; formula-binder traversal; dependent-type substitution, higher-order matching or new normalization; source-map/occurrence merging; owner-gated semantics, AGENTS/protocol/trace edits.

## Test matrix and measurement

Case cap six groups in existing binding tests; establish the shared typed Core fixture and one passing setup before expanding it.
1. Duplicate and geometric shared-subterm DAGs: one semantic key per typed structure, all original occurrences retained, deterministic rebuild; measure build/query and retained keys/edges against exhaustive reference without timing thresholds.
2. Exact hits/misses and ordered symbols/children/types: indexed visible occurrence results equal independently expanded exhaustive canonical equality.
3. Variant/generalization/instance/unification over small typed first-order inputs: independent exhaustive substitution oracle agrees; repeated variables, asymmetric direction, disjoint namespaces, occurs and type failures distinguish relations.
4. Ambient binders, free/generated variables, classes/roles/sorts and visibility: rigid identities and fixed context preserved; hidden roots cannot escape through a shared key or subterm.
5. Subterm repeated paths and generated semantic origins: return original root/path/occurrence deterministically; equal origin records share and distinct records remain distinct; no formula crossing.
6. Missing/conflicting types, invalid type references/status, malformed metadata, unsupported terms and cyclic term graphs: fail closed without partial bank/results; existing owner refusals remain unchanged.
Existing binding alpha/substitution/normalization and Core validation tests remain active. Rust-only internal primitives grant no language or semantic coverage credit.

## Reviews, verification and exit

Independent specification/test-intent before freeze; sufficiency, precision/trust, removable volume, paired source/document consistency and final quality after implementation.
Freeze: both lint_policy suites including links/fragments/volume. Implementation: fmt, all-target/all-feature Clippy with warnings denied, both lint suites, complete Core tests, formula-statement corpus and exact short genuine Driver publication check. Run new oracle and geometric checks explicitly; A07 codecs are baseline context, not structural retrieval evidence.
Unchanged evidence/policy/cache/currentness and resolver heavy matrices defer to sealed integration. Full cargo test follows named cadence triggers only; lane push disabled.
Exit: supported relations agree with exhaustive reference, shared-key scaling and deterministic occurrence results demonstrated, required checks/reviews pass; local implementation commit after freeze, pair counted once on landing.
