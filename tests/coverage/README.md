# Spec Traceability

This directory contains the machine-readable mapping between `doc/spec/`
requirements and committed tests.

The specification files do not contain per-test links. `spec_trace.toml` is the
source of truth for coverage tracking.

## S-TRACE inventory through PR #154

Run `cargo run -p mizar-test -- plan --trace-inventory` for the exact cases, refusal keys, links and missing shapes across all profiles. The [metadata test](../../crates/mizar-test/tests/metadata.rs) `trace_inventory_matches_each_tagged_sidecar_to_one_stage_result` matches each active tag to a successful runner observation by stage, ID and sidecar path. A successful observation can be an expected refusal. Only the [manifest](spec_trace.toml) records credit.

| Stage | Sidecars | Tagged pass / fail expectations | Outside the tagged runners |
|---|---:|---:|---|
| Lexical | 67 | — | 62 lexer cases and 5 metadata records |
| Parse only | 176 | 77 / 99 | — |
| Declaration symbol | 13 | 5 / 8 | — |
| Type elaboration | 277 | 182 / 93 | 2 direct and mutual functor cycle failures |
| Formula statement | 24 | 18 / 5 | 1 iff direction goal |
| Proof verification | 24 | 17 / 6 | 1 empty enumeration goal |
| Advanced semantics | 69 | 12 / 1 | 31 semantic seeds, 23 certificate negatives and 2 metadata records |

Of 650 sidecars, 558 belong to `.miz` sources. Those split into 523 tagged cases and 35 open seeds (31 advanced and four at earlier stages). All 120 [Step 5 cases](step5_activation_map.tsv) are among them, even where historical notes still say inactive. Syntax smoke revisits all 382 non-parser `.miz` cases, including the 35 seeds. [Seven syntax refusals](syntax_smoke_expected_rejections.tsv) cover four Template seeds and three active forward references. None establishes a type error. The 93 tagged type negatives split into 57 external gaps, 11 resolution errors, 3 lower-stage errors and 22 type errors.

### Link and requirement gaps

There are 1,547 reciprocal references. Nine more appear only on five sidecars.

- Each untagged functor cycle names `spec.en.10.functors.definition.equals`. Keep both circularity failures open at `type_check` even though local definition checks exercise cycles.
- The [conditioned comprehension](../miz/fail/types/fail_type_elaboration_conditioned_comprehension_source_payload_001.expect.toml) has two reciprocal links and five unlisted payload references. Its `type_check` result is a declaration extraction gap.
- The ordinary-root and pending-redefinition passes each name `spec.en.19.overload.resolution.distinct_loci` without a backlink. The former checks projection and the latter leaves coherence and refinement pending. Preserve the listed distinct-loci control and the ambiguous-candidates refusal at `overload_resolution`.

The manifest records 521 covered, seven partial and 20 deferred requirements (548 total). All 20 deferred lists are empty. Their 25 missing shapes and the missing lexical UTF-8/ASCII pass are separate from 16 missing soundness keys (four cluster, three dependency, one arithmetic, three overload, one policy and four substitution). The other six plan warnings concern source length. The five partial declaration rows and the 18 planned, zero active Architecture 22 scenarios remain open even with no missing shape.

### Family handoffs

Use the [migration rules](../../doc/design/todo.md#migration-and-updates) before changing any credit. Reproduce the original valid control and intended failure in the same real consumer. Review test-intent changes separately. Case stems below omit the common stage prefix and `_001` suffix.

| Owner | Landed observations and remaining work |
|---|---|
| S-FRONT → M-ROOT / M-PROOF | The [predicate and chain handoff](../../doc/design/spec_32_tg_membership.md#handoffs-before-changing-any-contract) predates S-FRONT. `predicate_definitions` accepts the reserved `in` head. Its recovery case retains nine diagnostics for other faults. `atomic_formulas` accepts `x divides y = z`. The mixed-chain negative now omits the RHS and expects `missing_continuation` at parse. Preserve grouped chains and following-theorem recovery. Resolution and proof must handle both uses of the shared operand. |
| S-IMPORT → M-DEF / M-VIEW | Ten empty imported diagnostic rows span attributes and Structure heads (four chapters and one Checker row each). The tagged imported gaps still stop at payload or evidence requests. [Locked imports](../../crates/mizar-test/tests/module_imports.rs) check alias scope, predicate labels, nested functors and original Structure owners. Changing a field type invalidates reload and fails operand checking. Five Structure inheritance/constructor negatives and three Mode existence/coherence negatives still await `type_check`. |
| M-DEF / M-PROOF | Builtin choice and missing inhabitation form a type-check pair. Guarded comprehension and listed membership reach VC generation. [Local proofs](../../crates/mizar-test/tests/foundation_pin/m_seq.rs) check guarded equality at a known key and reject a missing guard as `kernel.theorem.unproved`. Imported membership preserves the free caller variable and rejects the stronger conclusion. Choice lowering, capture avoidance, escape/guard failures, formula payloads and Core IR snapshots remain open. Six advanced seeds await type checking for nested captures (two), missing sethood, qua (two) and omitted reconsider justification. |
| M-REG / M-REDUCE | Four registration intake passes, two verification failures (false coherence and reducibility) and locked replay with stale proof refusals leave the general pass/fail row empty. Six `cluster_resolution` negatives remain inactive (guard, conflict and four reductions). See the conflict below. |
| M-ROOT / M-TPL | [Overload controls](../../crates/mizar-test/src/runner/tests/step5c13.rs) check actual argument types and reject changed bindings. The general overload pair and five inactive ambiguity failures still need resolution evidence. All six untagged Template negatives need type checks, including the four syntax refusals. |
| A-STATE / A-LOOP with A-BOOL / A-CHECK (18D-013) | [Step 5C.14](../../crates/mizar-test/src/runner/tests/step5c14.rs) checks state, return and while snapshots plus verification failures for assertions and ensures. Break outside a loop and ghost leakage fail at elaboration. Assignment/loop exits, CFG snapshots and the VC corpus are still empty. Keep the historical Pick-based ensures failure separate from the [Boolean source matrix](../../crates/mizar-test/tests/boolean_validation.rs) refusing executable choice, void, bare return and fallthrough. |
| A-BOOL / AST-CORPUS (C18C-016) | Five `expr of boolean` parser fixtures comprise the `algorithm_boolean_operands` pair, `computation_contextual_inputs`, `computation_contextual_recovery` and `computation_thesis_placement`. They supply syntax only. The Boolean tests use the original `Boolean` Mode and reject same-spelling foreign owners and changed guards. |
| M-RAW / M-MEAN | [Boolean and formula match cases](../../crates/mizar-test/src/runner/tests/match_cases.rs) parse cleanly. The plain return control lowers to Core, while the match variants stop at `algorithms.unsupported_source_types`. Raw pattern matching and semantic reflection remain open. |
| R-TRUST | [Certificate controls](../../crates/mizar-test/src/runner/tests.rs) compare TPTP and SMT-LIB. A generated VC fact passes before mutation into an unverifiable local hypothesis. Correcting polarity alone still yields `InvalidSatRefutation`, so that control supplies no valid proof. Keep 11 certificate-check and 12 Kernel-check expectations distinct. |
| M-SEQ / SAT-UNIFY | The [subset development artifact](../../crates/mizar-test/tests/foundation_pin/m_seq.rs) relies on BatSat. The separate LRAT cross-check of the same encoding leaves the artifact unchanged. Strict policy refuses the development evidence. [LRAT mutations](../../crates/mizar-kernel/src/sat_checker/tests.rs) exercise proof checking separately from solver outcomes. |
| R-TRUST / M-SEQ | [Historical pruning names](../../crates/mizar-atp/src/problem/tests.rs) now check the complete premise budget. The subset sequent preserves all premises at cap and rejects excess with E0321 before launch. |
| S-CLI / S-CACHE / S-SCHED / S-UX | [Driver tests](../../crates/mizar-driver/tests/cli.rs) cover locked workspaces, watch edits, interface comparisons and public set transfers. [Nat sequence tests](../../crates/mizar-test/tests/foundation_pin.rs) distinguish present zero from absence and reject invalid storage. Retain separate incremental, parallel, cache-race, editor, native and strict observations for 18F-021. |

### Test intent awaiting separate review

The [contradictory consequent](../miz/fail/clusters/fail_cluster_contradictory_consequent_001.expect.toml) expects fatal `cluster_resolution` failure for a single rule. [§17.7.3](../../doc/spec/en/17.clusters_and_registrations.md#1773-conflict-resolution) distinguishes local opposite signs, failed coherence and global inconsistency. The [M-REG two-rule control](../../crates/mizar-test/tests/foundation_pin/m_seq.rs) retains both signs and rejects unrelated conclusions. It cannot discharge this seed. Review the original coherence proof and refusal phase before replacing the oracle.

### Superseded Algorithm positives

[§20](../../doc/spec/en/20.algorithm_and_verification.md) governs replacements. R-WORD and S-FRONT already moved `algorithm_ghost_snapshot` to scoped ghost copies and `claim_block_theorem` to an ordinary theorem. Their historical IDs survive. Keep the Open VCs and corruption controls.

- `algorithm_fail_bare` now uses a message but still contains resultless headers and a bare return. Also review resultless forms in `algorithms_claims`, `algorithm_verification`, `annotations` and `terminating_labels`.
- Review the old `as set` and `as object` storage annotations in `algorithms_claims` and `algorithm_formula_rhs`, and ghost writes there and in `algorithm_boolean_operands` and `binder_algorithm_roots`. Preserve reflected `as expr` separately.
- Numeric `steps:` occurs in seven parser positives, five type positives and the Open `computation_justification` request. Preserve the six parser negatives containing it. None demonstrates execution.

## Documentation Volume Baseline

`doc_volume_baseline.tsv` is the ratchet behind the `documentation_volume_stays_within_baseline`
lint in `crates/mizar-test/tests/lint_policy.rs`. Each row records the ceiling an
existing document already exceeds: `ceremony_tokens` (evaluation scores, gate
tallies, model names, digests in `doc/design`), `contract_lines` (task contracts
over 60 lines), and `contract_fanout` (module documents linking a contract).
Files without a row are held at the default. Rows may only be lowered or
removed; the rule text is the "Documentation Volume Ledger" section of
`doc/design/autonomous_crate_development.md`.
