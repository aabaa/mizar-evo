# Task PERF-D06: Template proof evidence reuse
Canonical language: English; [Japanese pointer](../ja/PERF-D06.md).
Status: frozen; full tier, design-scoped. Owner: [Proof plan](../../mizar-proof/en/00.crate_plan.md).
Consumers: future Template elaboration, VC/evidence production and cache integration.
Dependencies: [roadmap sequencing](../../performance_optimization_roadmap.md#priority-and-sequencing-exceptions); genuine template/Core/VC/evidence producers gate implementation, not design readiness.

## Authority and ownership

Authority: [§18.2.2](../../../spec/en/18.templates.md#1822-type-parameters), [§18.2.5](../../../spec/en/18.templates.md#1825-constrained-parameters), [§18.9](../../../spec/en/18.templates.md#189-scheme-application-in-proofs), [§18.10](../../../spec/en/18.templates.md#1810-logic-encoding-details), [§21.7.1](../../../spec/en/21.source_code_annotation_and_atp.md#2171-minimum-kernel-architecture-and-de-bruijn-criterion) and [§21.7.5](../../../spec/en/21.source_code_annotation_and_atp.md#2175-kernel-evidence-format).
Owner-local design: [witness reuse](../../mizar-proof/en/witness_store.md#cache-and-reuse-boundary), [provenance](../../mizar-proof/en/witness_store.md#provenance-metadata), [selection metadata](../../mizar-proof/en/selection.md#selected-reuse-metadata); [incremental contract](../../architecture/en/22.incremental_verification_contract.md#proof-witness-and-deterministic-discharge-reuse).
Lower stages retain binding/actual validation, Core instantiation and VC construction; Kernel retains independent validation; Artifact/cache retain committed publication and lookup. Proof owns candidate policy, selection and witness staging only.

## Scope and readiness

Evaluate parametric evidence reuse against identical-instantiation cached evidence; record the conservative eligibility predicate, binding/actual constraints, dependency/policy compatibility, witness identity and per-occurrence provenance in the paired witness-store design. Preserve symbolic body verification once under parameter constraints; substituted evidence must be checked by the independent Kernel for its destination obligation. Acceptance never transfers automatically between distinct instantiations.

`external_dependency_gap`: existing explicit Core template-actual seeds and skipped guard obligations do not supply general Template proof/Core/VC/evidence production; Proof has no Template-specific evidence route. Existing formula/substitution and witness metadata are reusable infrastructure, not a substitute producer. Record the bounded implementation boundary; do not manufacture a route from ordinary theorem, algorithm-call, seed or hand-built accepted fixtures.

Affected artifacts: this contract pair, paired Proof plan index and paired witness-store design. Implement only a bounded optimization demonstrably supported by genuine producers on this HEAD; otherwise land design only. No new public seam, evidence format, cache key serialization or acceptance path. No language-specification, `.miz`/expectation, coverage-credit, receipt-inventory, full-test policy, protocol/AGENTS or owner-gated change. A language-intent gap stops the unit; internal fail-closed design choices are autonomous.

## Review matrix and exit

Six design cases (cap six; no new executable tests without a genuine producer):
1. Identical template/actuals/context at distinct sites: candidate payload sharing may qualify; current obligation/occurrence binding and publication remain separate.
2. Different actual or selected `qua` view: no inherited acceptance; substitute only through genuine producer output and independently revalidate.
3. Missing/mismatched role, bound, inhabitation, constraint, scheme antecedent or directional signature compatibility (contravariant domains, covariant functor result): reuse unavailable; no trusted promotion.
4. Changed dependency slice, availability, policy or checker/evidence schema: compatibility must be established or reuse misses; old acceptance is insufficient.
5. Changed witness bytes/hash, target, binder/substitution or provenance: reject invalid evidence at the owning validator; preserve definition-time closures, capture avoidance and nested substitution composition. Cache/store metadata cannot establish proof.
6. Missing parametric or instantiated producer: defer executable reuse and profiling; retain current paths without claiming Template coverage or speedup.

Existing tests: `crates/mizar-proof/src/{policy,selection,status,witness_store}/tests.rs` and `tests/determinism_suite.rs` constrain current trust/identity behavior; they do not establish Template proof coverage. Inventory relevant Template `.miz` fixtures without changing their intent or trace status.
Independent reviews: specification/test intent before freeze; sufficiency, precision/trust, removable volume, source/documentation consistency and final quality over the whole unit.
Verification: documentation-only freeze/design run both `cargo test -p mizar-checker --test lint_policy` and `cargo test -p mizar-test --test lint_policy` (including local links/fragments and volume); executable changes additionally require fmt, workspace Clippy, owner tests and representative end-to-end checks under existing cadence. Full `cargo test` only on an existing cadence trigger.
Exit: reviewed reuse decision and explicit producer boundary, paired owner design and contract, required checks and local commits. No semantic/audit coverage changes.
