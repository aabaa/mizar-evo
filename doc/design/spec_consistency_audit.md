# Language specification consistency audit (working record)

Date: 2026-12-07. Non-normative working record. Remove or archive after the final audit. The canonical specification remains doc/spec/en with its Japanese companion. Do not dispatch implementation work from this record. Owner holds remain in effect.

## Baseline and procedure

- PR #22 head e38aad1e8d3d7076bbb569338c9e86bc60ae4c24, stacked on PR #21 head 1314ae85 at creation. PR #21 subsequently advanced to 7593ff95; compare shows design/contract changes only, no spec files. Reconcile both reviewed PRs before final freeze. This audit branch is stacked on #22 and must not be merged into its review branch; retarget after prerequisites merge.
- Audit for retired semantics, grammar/prose consistency, examples, references, bilingual correspondence and normative/implementation boundary. Resolve clear drift from already approved rules; record genuine choices for owner review. Preserve chapter numbering; defer extensive readability rewrites.
- Status: batch 1 initial audit and fixes; later batches not yet audited. No parser, local build, full link lint, proof execution or independent review performed. Examples are not certified as executable. Bilingual EBNF check ignores comments and whitespace; it does not prove correctness.

## Batch 1 — Chapters 1–4

| ID | Location | Finding and disposition |
|---|---|---|
| B1-01 | 1.1, 1.4 | Old absolute/minimal TCB claim and SAT search/check conflation; align overview with target §20.9.7, untrusted SAT search and independent evidence, distinguishing trusted computation and translation. Reconcile detailed Ch.21 legacy checker descriptions in B6. |
| B1-02 | 1.4 | Dedicated package manager contradicted Cargo-first; update Rust backend, Native Binding, Cargo and Shared Foundation/library separation. |
| B1-03 | 1.4 | Probabilistic/quantum Hoare logic claimed adopted without corresponding dedicated rules; identify as potential future application, not specified. |
| B1-04 | 1.1–2 | Unsupported exclusivity claim about historical Mizar removed; audience updated per owner decision. Historical milestones, references and compatibility-layer claim not independently verified; revisit editorial pass. |
| B1-05 | 2.1, 2.7 | ASCII rule conflicted with string literal payloads (including fail messages); distinguish ASCII identifiers/keywords/symbols from designated literal contexts. Add Boolean literals true/false per §13.1, remove old blanket denial; add fail(string) example and correct operator reference. Dedicated floating-point literals remain unspecified. |
| B1-06 | 2.8 | mizar.pkg retired; Cargo.toml and src-relative layout per §23.3. Namespace alias specifics remain open; B2/B6. |
| B1-07 | 2.5.1–2 | Assignment references stale; correct to §20.1.3–4. Explicit dot exception consistent with §2.5.1. |
| B1-08 | 3 introduction, 3.3, 3.7 | Structures/attributes/modes references 5–7; expr of Boolean rename; dependent type predicates carry parameters; library type ownership follows foundation. |
| B1-09 | 3.6 | Cluster examples missing mandatory labels/for; replace with fragments taken from Ch.17; no claim of standalone verification. |
| B1-10 | 4.1, 4.3, 4.5–8 | Fixed arbitrary values not generally Skolem witnesses; reserve example redeclared i in same scope, use j instead. Explicit quantified segment must have type, implicit vars separate (Ch.14/Appendix A); remove unsupported exception permitting untyped quantification without reserve. Same-scope redeclaration is compile error per Ch.15. |
| B1-11 | Ch.2–4 | Normalized bilingual EBNF blocks: 5+2+7=14 match; reserved-word lists match at baseline. Rechecked blocks after initial edits. |

## Cross-batch queue (not yet resolved)

| ID | Follow-up | Target |
|---|---|---|
| X01 | Ch.2 §2.5.2 EN import collision bans same spelling whereas JA says incompatible same spelling; reconcile against §11.2.4, ordinary overloads, dot role priority and lexical summaries. Inspect annotation argument grammar and contextual option names (check etc.) against Ch.21 and Appendix A. | B2/B6/B7 |
| X02 | Ch.12 old five namespace roots and central registry conflict with Cargo-first; Ch.23 feature wording re exported definitions versus explicit imports; source alias/version identity remains open. Avoid inventing alias rules. | B2/B6 |
| X03 | Ch.3 Boolean case throughout remaining chapters (including Ch.14 expr of boolean); standard types vs primitive radix types and expr radix classification; clarify set-theoretic object/structure model without changing foundational axioms. Recheck definition of type predicate in light of reduct/view semantics. | B2/B3/B5/B7 |
| X04 | Ch.3 numerical contracts, String literal grammar vs String runtime type, numeric representation exactness, finite-sequence naming and index conversions; do not prematurely specify unsettled numerical contracts. | B3/B5/B6 |
| X05 | Ch.4 examples use old library identifiers (id REAL, Nat_is_nonneg_Real etc.) whose actual declarations are not authenticated; audit examples as schematic or make independently verified examples later. Check claim closure, let/given/consider scope and same-scope diagnostics with Ch.15–16. | B3 |
| X06 | Ch.20 §20.10 still mentions extractor config and C target; Cargo/Rust is target. Inspect all MVM, Pick, general determinism, promotion, obsolete evidence IDs/options across spec and samples. | B5/B6/B7 |
| X07 | Ch.21 legacy trusted in-process SAT checker language vs target independent SAT certificate path §20.9.7; distinguish existing implementation and target. Audit source translation and evidence policy consistently. | B6 |
| X08 | Ch.1 historical claims and compatibility layer scope; cross-reference later chapters, remove unsupported assertions or verify with references in editorial pass. | Final/editorial |
| X09 | Ch.3 overview ordering and Ch.1 audience; restructure for user readership after consistency pass. Keep implementation details only as needed to define observable behavior; move nonnormative details to architecture. | Editorial |

## Subsequent audit batches

- B2: Chapters 5–12 (definitions, name resolution, imports).
- B3: Chapters 13–17 (terms, formulas, proof, clusters).
- B4: Chapters 18–19 (templates and overload resolution).
- B5: Chapter 20 (may split into syntax, Hoare/termination, reflection, runtime/trust).
- B6: Chapters 21–24.
- B7: Appendices, index and sample_codes.md.
- B8: global search, cross-reference and bilingual checks, final open issue inventory, rebase against reviewed PRs. Then editorial policy/representative chapters and implementation contract/dependency reconciliation.

No release, implementation or proof-soundness completion claim.
