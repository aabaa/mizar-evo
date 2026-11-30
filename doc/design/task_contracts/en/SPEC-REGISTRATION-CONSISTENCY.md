# Task SPEC-REGISTRATION-CONSISTENCY: Registration grammar and example consistency

Canonical language: English; [Japanese companion](../ja/SPEC-REGISTRATION-CONSISTENCY.md).
Status: frozen; documentation consistency only. Gate tier: full (specification text).
Owner: language specification, with [parser](../../mizar-parser/en/00.crate_plan.md) review if needed.
Motivation: [mizar-evo-formal PR #36](https://github.com/aabaa/mizar-evo-formal/pull/36), finding T3.

## Confirmed discrepancies at the inspected pin

- [Chapter 17 §17.2](https://github.com/aabaa/mizar-evo/blob/22d63fd0673b9b00e589ef4c363f67ca350277ec/doc/spec/en/17.clusters_and_registrations.md#L52) gives a block grammar containing only registration items, whereas §17.10 includes parameter declarations. [Appendix A.17](https://github.com/aabaa/mizar-evo/blob/22d63fd0673b9b00e589ef4c363f67ca350277ec/doc/spec/en/appendix_a.grammar_summary.md#L746) also admits annotations on registration content; check the annotation contract before reconciling the abbreviated chapter grammar.
- [Chapter 6 §6.8.4](https://github.com/aabaa/mizar-evo/blob/22d63fd0673b9b00e589ef4c363f67ca350277ec/doc/spec/en/06.attributes.md#L271) writes `cluster empty -> finite set`, omitting the mandatory label and conditional `for` keyword. It is a schematic logic-encoding example, not a complete source statement. Correct its header and explicitly distinguish schematic notation from full source, including correctness obligation and activation requirements.

## Scope and acceptance

- Audit English and Japanese Chapters 6 and 17 and Appendix A.17 for abbreviated EBNF, labels, parameter declarations, annotation placement, conditional/functorial result guards, and complete versus schematic examples. Cross-check related Chapter 3 references only as needed.
- Make the abbreviated productions agree with the existing normative grammar and documented semantics, or explicitly label them as abridged with a reference to the full production. Preserve mandatory labels, `for` clauses, restricted registration adjectives, correctness conditions and item-ordered activation. Correct misleading statements about FOL axioms so generation of a correctness goal is not confused with an accepted registration.
- Where the normative sources themselves conflict (including annotation placement), inspect the existing parser/specification contract and report any unresolved ambiguity for owner decision; do not silently select a new language rule based on implementation alone.
- Synchronize English/Japanese text; verify all changed complete source examples with the existing syntax probe/parser where feasible. Label schematic examples and proof placeholders explicitly; report syntax-only observations separately from type/proof acceptance.
- No grammar extension, parser redesign, semantic changes, or blanket repin. If an actual implementation discrepancy needs code work, report it separately. No new test infrastructure or mandatory full build for this documentation task. Preserve existing active dispatch gates.

## Authorities and completion

- Authorities: [Chapter 6](../../../spec/en/06.attributes.md) §§6.4/6.8.4, [Chapter 17](../../../spec/en/17.clusters_and_registrations.md), [Appendix A.17](../../../spec/en/appendix_a.grammar_summary.md#a17-clusters-and-registrations), and [Chapter 21](../../../spec/en/21.source_code_annotation_and_atp.md) for annotation attachment; Chapter 3 only for referenced type/attribute rules. Japanese companions follow these authorities.
- Classified gaps: abbreviated grammar and example documentation drift; annotation disagreement requires authority inspection before reconciliation. Existing parser behavior is corroboration, not language authority.
- Artifacts: this contract pair and EN/JA Chapters 6/17 and Appendix A.17 only. No implementation, tests, coverage/trace status, owner boundary, or dispatch-gate change.
- Validation matrix (four groups, no new repository fixtures): block content with parameters/annotations; labeled existential/conditional examples; functorial result guards; schematic encoding versus correctness and activation. Complete changed examples receive existing parser syntax checks where feasible; placeholders remain explicitly schematic. Syntax success does not establish type/proof acceptance.
- Required independent reviews: specification intent before freeze; validation sufficiency; precision; removable volume/scope; final source/documentation consistency and quality assessment.
- Checks: both `lint_policy` suites, changed-document local links/fragments, whitespace, and feasible existing syntax probes. No executable change: formatting, Clippy, owner execution suites and heavy matrices are unaffected; full regression follows the existing cadence.
- Exit: paired text agrees with existing normative rules, changed examples are checked or explicitly schematic, reviews and documentation checks pass; unresolved normative conflicts stop for owner decision.
