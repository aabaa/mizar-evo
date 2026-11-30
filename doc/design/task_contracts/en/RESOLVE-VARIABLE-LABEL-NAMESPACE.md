# Task RESOLVE-VARIABLE-LABEL-NAMESPACE: Separate variable and proposition-label namespaces

Canonical language: English; [Japanese companion](../ja/RESOLVE-VARIABLE-LABEL-NAMESPACE.md).
Status: specified. Gate tier: full (normative specification clarification). Owner decision 2026-11-29: same spelling for a variable and a proposition label is legal.
Owner: [resolver](../../mizar-resolve/en/00.crate_plan.md); coordinate lexer/parser/checker/test owners only where affected.
Motivation: [mizar-evo-formal PR #34](https://github.com/aabaa/mizar-evo-formal/pull/34), E1.

## Scope
Clarify the language specification: variable bindings and proposition labels occupy independent lookup namespaces. A variable and a proposition label may have the same spelling even when both are visible, including proof-local and module theorem/lemma label cases. Term occurrences resolve in the variable/term context and label references in the citation context; neither falls back to the other solely because spelling matches. Preserve all existing same-role uniqueness, variable shadowing, label visibility/no-shadowing and declaration-order rules. Do not generalize this decision to unrelated symbol kinds, namespace aliases or definition labels without separate review.

The existing resolver label contract (R-017/R-018, [labels.md](../../mizar-resolve/en/labels.md)) already uses a dedicated label scope family. First inspect the actual current lexer/frontend/resolver/checker behavior and tests. This is a specification clarification and compatibility check, not a presumed implementation defect. If already implemented, update normative prose and add missing regression coverage only; avoid redundant reimplementation.

## Acceptance criteria
- Synchronize EN/JA Chapter 4 §4.6, Chapter 15 §15.10 and Chapter 16 scope/citation wording as needed; distinguish namespace legality from proof acceptance. No grammar change is assumed.
- Positive minimal example: `theorem T: for A being object holds A = A proof let A be object; assume A: A = A; thus A = A by A; end;` (binding-resolution test, not a claim that this proof skeleton is accepted). Verify variable occurrences and citation resolve to distinct correct identities; also test a well-formed proof-skeleton variant and a visible earlier module theorem/lemma label with the same spelling as a variable.
- Negative controls: duplicate variables in one scope, duplicate visible proposition labels, forward/self citations, missing variable/label with only the other role available. Preserve existing allowed variable shadowing. Check contextual lexical classification and actual downstream resolution; parsing alone is insufficient.
- If an actual ambiguity or implementation mismatch is found, fix only the affected stages and document the minimal case; no unrelated redesign. Run affected existing regression tests and repository-required checks. Report whether implementation change was necessary, and communicate the selected specification/tool revision to mizar-evo-formal (#9/#16 E1).
- No proof, runtime or artifact acceptance claim follows from successful name resolution.

## Sequencing
Specification clarification first; implementation only where necessary.

## Authority and execution boundary
Normative owners: [Chapter 4 §4.6](../../../spec/en/04.variables_and_constants.md#46-scoping-and-shadowing), [Chapter 15 §15.10](../../../spec/en/15.statements.md#1510-scoping-and-context-rules), and [Chapter 16 scope](../../../spec/en/16.theorems_and_proofs.md#1642-scope-and-visibility) and [citations](../../../spec/en/16.theorems_and_proofs.md#1651-simple-citation), with their Japanese companions. Resolver API and visibility invariants remain owned by [labels.md](../../mizar-resolve/en/labels.md#proof-block-scope).
Consumers are the contextual frontend and checker; no new public API, grammar, diagnostic, proof acceptance, trace status, or coverage credit is authorized. Inspect dedicated lookup paths for source drift and missing assertions for test gaps. Source-local tests may exercise real parsing/lowering without corpus activation. Existing coverage ownership and deferrals remain unchanged unless inspection finds a boundary change.

The bounded matrix has at most twelve input shapes: the exact minimal example above; an implication-goal proof-skeleton variant; an earlier module theorem label and an earlier lemma label sharing a variable spelling; duplicate same-scope variables; duplicate same-scope labels; nested visible-label duplication; forward and self citations; missing variable with only a proposition label; missing label with only a variable; and allowed inner-variable shadowing. Assert contextual token classification and downstream variable/citation identities for positives, and existing role-specific failure outcomes for negatives. Reuse existing controls where they already cover a shape; do not change their intent.

Freeze the reviewed specification and contract before test/implementation changes. Exit requires independent specification, test-sufficiency, precision, removable-volume, and source/documentation consistency reviews; required formatting, Clippy, both lint suites, affected lexer/frontend/resolver/checker groups, documentation links/fragments, and relevant corpus checks. Resolver edit/clean and evidence-heavy matrices remain cadence obligations unless their behavior is affected. Full regression follows repository cadence. The orchestrator receives the selected specification/tool commit for the mizar-evo-formal #9/#16 E1 handoff; workers do not post owner-facing PR comments.
