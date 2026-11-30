# Task EXEC-01: Runtime value representation

Canonical language: English; [Japanese companion](../ja/EXEC-01.md).
Status: design/measurement planning complete; implementation remains deferred. Tier: full documentation gates.
Owner: [mizar-core](../../mizar-core/en/00.crate_plan.md) (sole design coordinator); existing implementation owners retain authority.
Sole design coordinator: [mizar-core](../../mizar-core/en/00.crate_plan.md); existing implementation owners retain authority.
Readiness: P0 design; before the relevant R3 value-format freeze. Checker, VC, Artifact and Doc are consumers.
Authority: [Chapter 20 §§20.9–20.10](../../../spec/en/20.algorithm_and_verification.md), [MVM R3](MVM-R3-ARTIFACT-LOADER-DESIGN.md), [MVM R4](MVM-R4-EXECUTOR-DESIGN.md), [performance roadmap](../../performance_optimization_roadmap.md).

## Scope

- Define a representation relation between mathematical values and executable finite values, including exact domains, abstraction/equality, definedness, conversion and operations. Inventory actual LIB-01/Tracer and MML needs with [TRACER-COMPUTABILITY-REQUIREMENTS](TRACER-COMPUTABILITY-REQUIREMENTS.md); use resolved definition identities, not spelling or arbitrary trusted bindings.
- Compare tagged small integers with exact arbitrary-precision fallback, Boolean, tuple/record, contiguous sequence, finite set (hash/tree/bitset), map, tagged syntax and shared DAG representations. These are candidates, not new language types or mandatory primitives. Preserve mathematical integer semantics, indexing, extensional equality, duplicate handling, immutable observable values and unsupported/infinite-set refusal. Never enumerate arbitrary sets or silently use bounded arithmetic.
- Specify primitive correspondence obligations, typing/computability and representation invariants, and cost/space tradeoffs. Test overflow boundaries, representation transitions, equality across representations, aliasing, empty/large collections and missing computability. Distinguish runtime failure from mathematical undefinedness and proof acceptance.
- Deliver an EN/JA value/operation matrix, minimal R3/R4 profile and extension hooks; identify remaining library gaps without requiring a wholesale MML port. Coordinate EXEC-02/03 and existing R2/R3 owners.

- HOST-01 codec follow-up ([formal PR #45](https://github.com/aabaa/mizar-evo-formal/pull/45#issuecomment-7267387281), H1): define the supported finite value domain and lossless representation/codec correspondence, including exact bytes, arbitrary-size integers/ordinals, pair/tag and record identity, extensional finite sets, ordered sequences with repeated entries, and maps with unique keys. Require mathematical round trips (decode(encode(x)) = x at the abstract value level), not equality of physical heap layouts; specify malformed/unknown/duplicate-key refusal, resource-limited incomplete transport, and explicit unsupported values. Compare canonical wire data with optimized runtime representations without forcing a universal internal encoding. The syntax field view and byte-hex capture are not a set-value codec; no parser fidelity, semantic validation, or acceptance follows from decoding. Coordinate EXEC-02 and formal #18/#20; no new runtime gate.

## Exit and restrictions

Reviewed compact EN/JA design, exact existing-owner handoff, unresolved questions and bounded later implementation/measurement contracts as needed. No code, new grammar, proof status, trusted primitive, backend selection by fiat or fabricated tests. Keep VC53-E1, P6/P13, P10, PERF-A01 and existing MVM execution/admission gates; no global dispatch gate or new independent queue. Review specification, trust/ownership, test sufficiency, scope and EN/JA consistency; run documentation/link checks before design closeout.

## Frozen delivery boundary

Deliver paired [runtime value design](../../mizar-core/en/runtime_values.md) / [Japanese design](../../mizar-core/ja/runtime_values.md); the English design owns the value/operation matrix, refinement obligations, minimal profile, deferred questions and bounded measurement/test plan. The Japanese contract remains a pointer. No source, fixture, schema, trace or coverage status changes; current unavailable execution remains unavailable.
Use the existing [R2 correspondence](../../mizar-core/en/mvm_correspondence.md), [R3 format/loader dossier](../../mizar-artifact/en/mvm_runtime_export.md) and [R4 executor](../../mizar-vc/en/mvm_executor.md) for owner boundaries; EXEC-02/03 consume the shared semantic constraints without selecting a backend or allocator here.
Classify representation/library gaps against actual sources and the Tracer inventory; unresolved external identities remain explicit deferrals, never trusted bindings. No wholesale inventory completion is required for the minimal profile.
Future test-design matrix (ten groups, no executable tests here): small/big integer boundaries; cross-representation equality; typed conversion and indexing; duplicate/extensional collections; empty/large collections; immutable aliases/old values; syntax identity/sharing; missing implementations/infinite sets; undefined operation versus runtime/resource failure; authenticated profile/version and proof-stage refusal. Additional groups require a cited specification clause.
Verification: both `cargo test -p mizar-checker --test lint_policy` and `cargo test -p mizar-test --test lint_policy`, including documentation volume and local links/fragments. No executable change: fmt, Clippy and runtime checks are inapplicable; full regression follows the existing cadence.
