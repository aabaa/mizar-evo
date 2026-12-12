# Task R-WORD: Reconcile reserved words and source names

Canonical language: English. [Japanese pointer](../ja/R-WORD.md).
Full tier. [mizar-lexer](../../mizar-lexer/en/00.crate_plan.md#task-index)
leads [Phase 5a vocabulary repair](../../todo.md#ready-order) after
[R-ENV](R-ENV.md). Session, Build, Parser and the test runner consume it.
Refreeze for the authorized source and regression migration only.

## Scope and controls

Use [§2.4](../../../spec/en/02.lexical_structure.md#24-reserved-words),
§§2.5–6, [A.2](../../../spec/en/appendix_a.grammar_summary.md#a2-lexical-structure)
and [§12.2](../../../spec/en/12.modules_and_namespaces.md#122-repository-layout-and-naming),
§12.7. Repair the 131-word mirrors in Lexer tables, Session identity and
Build module_index. Keep [token spans](../../mizar-lexer/en/disambiguator.md#final-token-spans)
and existing environment fingerprint inputs in table order. No schema change.

Cap at six parameterized groups in existing tests and paired fixtures.

1. Check all 133 spellings against both inventories and the lexical table
   fixture. Reject duplicates, omissions and extras. Keep exhaustive an identifier.
2. In source with comments and adjacent punctuation, draft, false, impl,
   sorry, true and unsafe are reserved. Refuse identifier, constructor and
   user-symbol collisions. Preserve case variants, longer names and byte ranges.
3. Reject those file stems and directory names at Session normalization,
   snapshot validation and Build indexing. Accept claim, conditional, snapshot
   and transitivity as identifiers and module components.
4. Use [§15.2.2](../../../spec/en/15.statements.md#1522-constant-definition-set)
   simple statements for positive names and malformed reserved targets.
   Remove the transitivity deferral in metadata and the paired
   [parser audit](../../mizar-parser/en/source_spec_audit.md#reserved-word-coverage).
   Require every word in active frontend tokens, with no new deferrals.
5. Replace conditional status in theorems_proofs with an ordinary theorem
   under A.16. Check computation_replay, term calls and contextual inputs.
   [§20.9.2](../../../spec/en/20.algorithm_and_verification.md#2092-by-computation-proof-step)
   requires reserved true/false with contextual evidence. Refuse replay:
   and bad values at parse, retain successors, token kinds, spans, cache
   separation and round trips. Put calls before options. Require clean
   evidence inputs to reach Step 5C.14 source refusal. A1b owns remaining
   numeric steps removal, duplicate/order enforcement and execution. Keep
   the independent steps-only Open request and corruption controls intact.
6. Migrate algorithms_claims, annotations, resolver labels, ghost_snapshot
   and claim_block_theorem under [§20.6](../../../spec/en/20.algorithm_and_verification.md#206-state-capture-and-mathematical-guarantees)
   and A.20. Require current-source rejection of retired syntax. Verify
   scoped ghost copies and ordinary quantified theorem through real Open VCs
   with exact source, binding and seed accounting. No implicit dependency.
   Separately exercise the pre-cutover parser inputs in Rust tests only.
   Preserve both original VC snapshots, sealed visible storage, algorithm
   dependency, foreign seals and semantic mutants at their original stages.
   No production compatibility grammar. S-FRONT retains tag retirement.
   S-TRACE retains wider reconciliation. Align affected descriptions only,
   keeping trace identities, status, required tests and coverage levels.

## Exit

No proof, public diagnostic, policy or credit changes. Require independent
specification, test-intent, soundness, sufficiency, precision, consistency
and final reviews. Check links, planning verifier, both lint_policy suites,
fmt, Clippy, affected crates, parser/resolver/cache standard, proof-verification
and full regression under [verification cadence](../../autonomous_crate_development.md#verification-cadence).
