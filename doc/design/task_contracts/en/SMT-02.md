# Task SMT-02: Native SMT theory encoding

Canonical language: English; [Japanese pointer](../ja/SMT-02.md).
Status: readiness blocked before implementation-slice freeze; gate tier: full (first native-theory slice, no reviewed family predecessor).
Owner: [atp plan](../../mizar-atp/en/00.crate_plan.md); consumers: Core, VC, Proof.
Dependencies: SMT-01 reviewed; genuine VC/translation producers for each supported fragment; SMT-03 evidence contract before trusted adoption, not before encoding work.
Authority: existing specification and [top-level roadmap](../../todo.md); any semantic or acceptance change requires separate reviewed specification/design before implementation.

## Scope

Extend backend-neutral problem/profile and SMT-LIB emission in small slices: linear integer arithmetic first, then linear real arithmetic, fixed-width bit-vectors and arrays as demand and benchmarks justify. Nonlinear arithmetic, datatypes and floating point are separate later decisions. Preserve current UF path. Bind exact library semantics, sorts, widths, guards, translations and target identities. External results are candidate/diagnostic only until an existing approved policy or checked evidence authorizes the relevant status.

## Tests and exit

Test supported and unsupported fragments, signedness, widths, overflow, division, coercions, array domains, deterministic encoding and genuine solver runs. Compare equivalent small tasks with UF baseline; no fixed speed target. Exit per slice: reviewed translation contract, tests and measured supported route; no implicit kernel_verified status.

No production change or completion credit is implied by this planning contract. Preserve existing owner boundaries and review/test requirements; freeze the smallest genuine implementation slice before work.

## Readiness boundary

The intended first slice is the [initial QF_LIA fragment](../../mizar-atp/en/smtlib_encoder.md#initial-fragment-and-exclusions), subject to its [mapping admission](../../mizar-atp/en/smtlib_encoder.md#mapping-admission-and-identity) and [preservation](../../mizar-atp/en/smtlib_encoder.md#preservation-and-domains) prerequisites. Integer modes are library definitions, not built-ins ([soft types §3.7.1](../../../spec/en/03.type_system.md#371-types-as-predicates)); spelling or ring properties cannot supply the required correspondence to SMT `Int`.

`external_dependency_gap`: no genuine numerically discriminating typed numeric obligation or admitted library-integer projection is available to this slice. The existing [source zero-equality fixture](../../../../tests/miz/pass/algorithms/pass_proof_verification_computation_justification_001.miz) produces only an Open symbolic `0 = 0` request: [Checker](../../../../crates/mizar-checker/src/type_checker.rs) supplies `object` typing and [VC](../../../../crates/mizar-vc/src/generator.rs) retains the request. Encoding this reflexivity alone cannot exercise native arithmetic. This is a semantic-input gap, not merely a missing ATP encoder adapter.

Before freezing executable scope, the producer owners must provide either a genuine closed [builtin-natural literal](../../../spec/en/13.term_expression.md#1314-numerals) equality/disequality fragment with distinct values and an equality-preserving representation justification, or a typed library-integer fragment with the exact resolved identities, available domain/representation bridges and dependency bindings required by SMT-01. Then establish one authentic positive translation fixture before expanding its test matrix. Do not invent a typed arithmetic AST, caller-asserted mapping or new library semantics to bypass this dependency.
