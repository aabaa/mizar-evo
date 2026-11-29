# Task RESOLVE-VARIABLE-LABEL-NAMESPACE: Separate variable and proposition-label namespaces

Canonical language: English; [Japanese companion](../ja/RESOLVE-VARIABLE-LABEL-NAMESPACE.md).
Status: planned. Owner decision 2026-11-29: same spelling for a variable and a proposition label is legal.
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
Use the existing sequential dispatch policy; preserve current active work and gates. Specification clarification first; implementation only where necessary.
