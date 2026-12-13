# Phase 3E — normative reconciliation and re-review handoff

Date: 2026-12-11 JST. Branch: PR #25. Authority: [owner-approved Phase 3E disposition](spec_phase3e_review_resolution.md). Original independent review baseline: aed3c840b09c584ee055db7c001a9ee3ab490c53. Decision/index baseline for this edit: 9eb84fa95ae412e6d08f7cb4698f6a4ae012374b.

## Status

> [Owner amendment #32](spec_32_tg_membership.md) supersedes the conflicting M-04/M-05 foundation provisions and dependent instructions. Historical evidence remains unchanged.

The paired EN/JA normative text and integrated Appendix A have been revised for all 38 C11 dispositions. This is an editorial/semantic specification revision, **not** closure of the findings, parser acceptance, a formal soundness result, implementation conformance, release approval, merge, or implementation restart. Unestablished operations and evidence paths must reject. The concrete TG/library definitions and proof obligations below are not treated as proved.

| Work group / findings | Main normative locations | Revision commits |
| --- | --- | --- |
| E-1: CR-01, CR-02, M-01, M-02, M-03, M-06 | Ch.3,5,7,12,16,20,23,A: nonempty maximal executions and E2+E4 existence; owner/target property identities, abstract direct-construction gate, guarded correctness, ordinary definition prefix, consistency attachment, guarded proof skeleton and import gate | 6d8b756, 0858ab9, 342abe6, 24d2cf5 |
| E-2: M-04, M-05, M-07, M-08 | Ch.3,5,13,14,20: designated set and membership interface, result guards, normalization schema and suitable container components, conservative recursive Structure admission | 6d8b756, 0858ab9, 342abe6 |
| E-3: M-11–M-15, M-22–M-25 | Ch.3,11,12,18,20–23: finite budgets and specialization closure, independent compilation boundary, SCC headers and regions, exact premises, native conformance, effective consumer policy and manifest, numeric scope | 0858ab9, 342abe6, d112201, 24d2cf5 and this final reconciliation |
| E-4: M-19–M-21 | Ch.13,20,A: shared valuation and scoped meaning, raw structural patterns, reconstruction evidence/erasure and reflected syntax | b03f6e9, 24d2cf5 and this final reconciliation |
| E-5: M-09, M-10, M-16–M-18, M-26, M-27, m-01–m-09 | Ch.2,4,16,17,19,21–23,A: lexical inventory and scanner priority, EOF, direct comparisons/tie resolution, canonical reduction key, diagnostic registry, cross-references, editor actions, memory/index qualification | 6d8b756, 5ba10ef, 0dc4bbc, d112201, 24d2cf5 and this final reconciliation |

## Concrete choices made during the normative edit

These are reviewable specification choices, not previously agreed numerical values or proof results.

- Ch.20: omitted proof-time timeout = 30000 ms, nest = 1024; ordinary runtime defaults stay 0 and explicit 0 disables the local limit subject to applicable consumer requirements. No mathematical iteration bound. Actual independent compile/elaboration budget and cancellation implementation require validation.
- Ch.23: default dev profile; allowance entries use inline tables with exactly identity and fingerprint; omitted allow is empty. The exact canonical serialization/content fingerprint algorithm and actual conformance/closure record encoding require follow-up. Distinguish semantic data requirements from completed transport/implementation.
- Ch.17: canonical reduction key compares source identity, package name, canonical version, module identity, stable rule declaration ID using componentwise canonical UTF-8 ordering; reject distinct-identity collision.
- Ch.22: allocate E0504–E0508 (native/conformance, compilation, panic, resource, replay), W0203 (noncomputable advisory eval) and I0001–I0004. Retain the existing codes, including W0003's original meaning.
- Ch.2/A: contextual result protection, fixed val/expr_size roles, comment-delimiter exclusion, nonnested first-close block scanner and EOF line/documentation comments. Ch.13/20/A reuse executable_formula as structural syntax in reflected RHS/pattern contexts, not truth evaluation.
- Ch.19: independently filter the full greatest set for local and non-Template preferences; only a singleton intersection is selected.

## Checks performed

Read back all 18 changed EN/JA specification pairs (17 chapters and Appendix A) at 24d2cf55c634127d0b94f6fd8e73332db8e0c077. All 18 pairs had identical fenced EBNF/Lark blocks (73 per language), and all 36 files had balanced Markdown fence counts. Ch.22 registry contained 128 matching code/name entries in each language with no duplicate code in §22.7. A final small prose-only consistency repair follows that checked snapshot. No integrated parser, verifier, proof checker, Rust compilation, CI, or performance benchmark was executed. Cross-chapter syntax composition, example acceptance, exact diagnostic mapping and prose semantics still require targeted review; textual EBNF equality is not grammar validation.

## Targeted independent review gate

1. CR-01/native: nonempty abstract path and reachable stuck/failure rejection; mandatory checks, optional failure distinction, E2+E4 guarded existence and exact E5; exact native and evidence dependency provenance.
2. CR-02/property: distinct siblings (including overlapping Modes), unauthorized third-party definitions, conflicting imports/owner revisions, abstract/complete construction and forgetting, mapped concrete overrides and diamond paths, dependent actuals, noncircular guarded obligations and conditional consistency.
3. Foundation/normalization: give actual ordinary TG definitions and prove designated set/membership and construction closure; normalize dependent fields/components and suitable Set/Map; establish supported recursive fragments. Do not equate TG encoding membership with source membership or infer nonexistent witnesses. Unsupported operations remain rejected.
4. Recursion/resources/trust: finite specialized closure and exact SCC edges, mixed termination regions, consumer scope/minima/allowance validation, exact claim/dependency records and native conformance. Check finite defaults against release usability.
5. Reflection: quantifier order/group/state identity under nested binders and connectives, raw repeated capture with unequal/missing C, semantic reconstruction and proof-only erasure; ensure raw matching remains usable, and no meaning or proof evidence controls execution.
6. Grammar/determinism: positive/reject parser cases for ordinary property prefix and correctness slots, redefinition semicolon (including all justification variants), comments in strings/EOF, contextual collision, raw formula pattern/quotation. Compare full reference overload and reduction decisions, test diagnostic registry emission; verify changed cross references and examples.

Keep concrete TG/library definitions and source-to-TG/VC correspondence, exact supported numeric/recursive/Reflection fragments, artifact schemas/serialization and implementation/task reconciliation open until independently validated. Performance tuning and advanced tooling may follow later. No changes to implementation, issues, execution ledger, or release state.

## Phase 3E-4 — final six-finding reconciliation (2026-12-11 JST)

Authority: [owner-approved final disposition §8](spec_phase3e_review_resolution.md#8-phase-3e-4--owner-approved-final-re-review-disposition-2026-12-11-jst). Independent Phase 3E-3 baseline: `3859ea78d4cce6875368d5ae06dda55fcfdb4c1e`. Decision commit: `b4e92e117acd0aa6a49b0c17128983f8e88bb0e1`. This delta addresses R-MAJ-01–03 and R-MIN-01–03; independent closure is pending.

| Finding | Normative delta (paired EN/JA) |
| --- | --- |
| R-MAJ-01 | Ch.16 §16.6.2 and both obligation tables: same resolved implementation identity only; preserve Ch.5 concrete correspondence and Ch.7 owner closure. |
| R-MAJ-02 | Ch.3 §3.0 and Ch.23 initial library scope: exact Nat/Integer required, Rational target, contract-gated optional numeric types; roadmap mappings and nonnumeric scope retained; reject unsupported execution/evidence. |
| R-MAJ-03 | Ch.13 §§13.11.3–4, Ch.14 §14.8, Ch.20 condition/match/Reflection and complete grammar sections, Appendix A: recursive exec_quantified_formula/exec_universal_formula/exec_existential_formula; all contextual connective edges use that family. Preserve ordinary proposition grammar. Quantified raw structure, pattern-local binder correspondence, child codes, scope/capture rules, and static truth-test/semantic roles specified. No deferral of raw quantified Reflection. |
| R-MIN-01 | Ch.2 local EBNF and prose: no :: substring; single colon remains permitted. |
| R-MIN-02 | Ch.23 LSP I-series display hints reference §21.5. |
| R-MIN-03 | Ch.22 registry: E0504–E0508 remain in Algorithm, Source loading starts at E0600. |

Pre-commit textual checks: all 9 edited specification pairs have identical corresponding fenced EBNF/Lark blocks (46 per language) and balanced fences. Appendix A contains 408 LHS rules (405 before), no duplicate LHS or undefined nonterminal references by a simple lexical scan. Both Ch.20 copies of the contextual formula production family match Appendix A. Ch.22 registry retains 128 matching code/name pairs. These are structural checks, not parser or semantic validation. No integrated parser, proof checker, native execution, CI or benchmark executed.

Request a targeted Codex review of the complete delta from the reviewed baseline. Give particular attention to the quantified contextual grammar (nested quantifiers after every connective, restrictions, ordinary formula preservation and possible parser ambiguity), raw binder-group/UID correspondence and scope, raw expected slots versus as expr and executable Boolean, same-identity overlap and unsupported numeric guarantee publication. Include mechanical corrections and distinguish paper-level checks from executed tests. Do not reopen the general design or conduct another full-specification audit without a new material issue. No merge, implementation restart, task/ledger changes or independent validation are claimed here.

## Phase 3E-4 — independent review closure and Phase 3 handoff (2026-12-11 JST)

The owner-supplied Codex final delta review (`mizar-pr25-phase3e4-review-20261211.md`) of PR #25 at `dfe3cf16510ffb565598548843220dd6ae4e1314` returned **PASS**: all six R-MAJ/R-MIN findings resolved, Critical/Major/Minor 0/0/0, no further normative changes required, merge and Phase 4 transition recommended. The review verified 46 corresponding EBNF blocks per language, 408 Appendix A productions with no duplicate/undefined nonterminals, 128 matching diagnostic entries, and `git diff --check`. The checker lint policy passed 16/16; mizar-test lint policy passed 26/27, with the remaining failure confined to six stale Ch.20 heading fragments in four pre-existing task contracts. The merge-preparation edit repairs exactly those fragments (four while-loop and two state-capture links). All Ch.20 links in the four affected files resolve under the lint's heading/fragment rules after the repair. The actual Cargo lint suite was not rerun in this session; this is a targeted equivalent link check, not a claim of 27/27. No language semantics, grammar, executable code, task status, dependency or ledger changed after the independently reviewed revision. The owner authorized merge preparation and merge; Phase 4 implementation/architecture/contract reconciliation and Phase 5 restart remain separate. Integrated parser/verifier, native execution, proof evidence, artifact and performance validation remain outstanding; raw quantified Reflection is retained in scope. The final review is not a formal soundness proof or an implementation-conformance claim.
