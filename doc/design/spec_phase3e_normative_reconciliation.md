# Phase 3E — normative reconciliation and re-review handoff

Date: 2026-12-11 JST. Branch: PR #25. Authority: [owner-approved Phase 3E disposition](spec_phase3e_review_resolution.md). Original independent review baseline: aed3c840b09c584ee055db7c001a9ee3ab490c53. Decision/index baseline for this edit: 9eb84fa95ae412e6d08f7cb4698f6a4ae012374b.

## Status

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
