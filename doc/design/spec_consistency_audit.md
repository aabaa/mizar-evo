# Language specification consistency audit (working record)

Date: 2026-12-07. Non-normative working record. Remove or archive after the final audit. The canonical specification remains doc/spec/en with its Japanese companion. Do not dispatch implementation work from this record. Owner holds remain in effect.

## Baseline and procedure

- PR #22 head e38aad1e8d3d7076bbb569338c9e86bc60ae4c24, stacked on PR #21 head 1314ae85 at creation. PR #21 subsequently advanced to 7593ff95; compare shows design/contract changes only, no spec files. Reconcile both reviewed PRs before final freeze. This audit branch is stacked on #22 and must not be merged into its review branch; retarget after prerequisites merge.
- Audit for retired semantics, grammar/prose consistency, examples, references, bilingual correspondence and normative/implementation boundary. Resolve clear drift from already approved rules; record genuine choices for owner review. Preserve chapter numbering; defer extensive readability rewrites.
- Status: batches 1–3 initial audit and fixes; later batches not yet audited. No parser, local build, full link lint, proof execution or independent review performed. Examples are not certified as executable. Bilingual EBNF check ignores comments and whitespace; it does not prove correctness.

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


## Batch 2 — Chapters 5–12

Baseline: audit PR #23 head 6a2c4212d46d39ddc65b7e762fc5b3d845bc1d25. PR #21 and #22 remain open at inspection. Read EN/JA chapter material and compared normalized EBNF blocks in Chapters 5–12 (5+2+4+2+4+5+4+4=30, matching at baseline). This pass focuses on cross-specification drift, not proof of every example or complete formal soundness.

| ID | Location | Finding and disposition |
|---|---|---|
| B2-01 | 5.7 | Selector example used undeclared x/y and described nested ring.carrier as a parent inheritance selector. Declare x/y; label nested access as requiring that member. Examples still depend on library declarations. |
| B2-02 | 3.4, 5.3.1, 5.8.3 | Blanket statement that structures cannot be sets conflicted with explicit inherit extends set. Clarify that struct declaration alone does not establish set subtyping; refer to existing inheritance rules. Detailed set-view encoding needs B3 check; do not infer unrestricted subsumption. |
| B2-03 | 6 | No change made in this pass: parameterized attributes and cluster activation are already described. Cross-check attribute-use resolution, accepted redefinitions and registration proofs in B3/B4; no claim of proof completeness. |
| B2-04 | 7.2, 7.8, 7.10, A.7 | Mandatory cluster label missing. Chapter 7 local radix_type included mode heads, contradicting canonical Chapter 3 and radix-only qua_arg; preserve the existing mode RHS alternatives under mode_base, reference canonical radix_type for qua_arg, and align Appendix A mode_def. Include optional mode_property in the introductory production, already present in complete syntax. No new source syntax. Whether expr heads are permitted as mode RHS remains to be checked, not silently expanded. |
| B2-05 | 8.2, 8.5 | Widening example redeclared m in same scope. Remove preceding declaration. Drop stale duplicate type_expression grammar; reference §3.8, preserving parameterized attribute application, expr and mode/radix distinction. |
| B2-06 | 9.1–2, 9.5, 10.2–3 | Predicates are formulas, not Boolean-returning functions. Attribute has one subject plus optional parameters. Functors denote mathematical values; explicit equals does not imply executability or exempt typing/definedness. Remove stale duplicate type_expression grammar in Chapter 10. |
| B2-07 | 11.1.2, 11.5.1 | Retired rule allowing Algorithm synonyms contradicted relational semantics and the existing explicit prohibition in §11.5.1. Remove it; use a separately declared mathematical func with a contract correspondence. Algorithm visibility is public by default as in Chapter 12/20; update summary. |
| B2-08 | 2.5.2, 11.2.4 | EN blanket ban on identical imported spelling differed from JA and incompatible-conflict rule. Align EN: compatible overloads not rejected merely because of spelling. Actual qualification/alias/overload admission needs detailed B4 review. |
| B2-09 | 12.1–3, 12.8 | Legacy five root categories, central registry, scope-registration requirements and std_root paths conflicted with Cargo-first and Chapter 2/23. Replace with manifest package-name root and src-relative paths; names such as mml/pub are illustrative, not reserved or trust markers. Change example paths and wrap a private func fragment in definition with a label. Do not introduce a new package-alias resolution rule. |
| B2-10 | 12.6.2 | ATP symbols must distinguish resolved package/module/declaration identity, not FQN spelling alone. Existing illustrative mangling examples omit version/source/overload identity explicitly. |

### Follow-up queue updates

- X01: incompatible same-spelling wording aligned; contextual tokens, lexical-dot priorities, annotation grammar and overload/name lookup still need B3/B4/B6/B7.
- X02: fixed Chapter 12 mandatory registry/root drift; Chapter 23 feature/export wording and Cargo alias vs intra-package path precedence remain to be checked. Search other chapters, index and samples for legacy pkg/dev/ext roots. Do not treat all former root spellings as invalid identifiers; resolve real package/module identity.
- X03: set inheritance wording aligned; exact set-view logical encoding and proof rules (especially from it) remain B3. Check mode_base vs expr RHS, proof obligations, subtype/reduct views and formula/Boolean distinctions across B3/B4/B5/B7. 
- X05: several schematic snippets still depend on non-authenticated library declarations or undeclared surrounding variables; mark or test examples during B3/B7 and editorial pass. In particular Ch.7 property proof implicit x binders and Ch.8 proof references, Ch.10 set comprehension over sethood and conditional equals, Ch.12 facade sample theorem. 
- X10: distinguish abbreviated chapter grammar from complete Appendix A grammar for correctness blocks, visibility, predicate/functor notation; avoid silently expanding source grammar. Check mode property and inheritance, field/default constructor, parameterized attribute names and qualified grammar globally in B7.
- X11: Chapter 12 import artifact trust, re-export, assumed/draft/computed policy and invalidation must agree with Chapter 16/20/21/23; opaque imports do not themselves establish verification acceptance. Check B3/B5/B6. 
- X12: Chapter 8 qua view, coercion and redefinition compatibility; Chapters 9–10 domain/guard and definedness rules, correctness of conditional definitions; compare Chapters 13–19 in B3/B4. 
- X13: Chapter 12 namespace migration affects existing implementation contracts and examples; record in later task/contract reconciliation, not dispatch-ready now.

No new reserved words or source-level feature. No new implementation dispatch. Local parser/build/proof/link tests, source implementation conformance and independent review are not performed. This pass includes narrow cross-batch edits in Chapters 2–3 and Appendix A; the full appendices audit remains B7.


## Batch 3 — Chapters 13–17

Baseline: audit PR #23 head cbf05f13779219cff42c86309c05c298688c9f04. PRs #21 and #22 were open at inspection. Initial normalized EN/JA EBNF comparison: 11+5+20+7+6=49 blocks match. Inspected chapter rules, cross-chapter authorities and examples; no formal soundness or complete example-verification claim.

| ID | Location | Finding and disposition |
|---|---|---|
| B3-01 | 13.3.3 | Field update example used an invalid standalone algorithm header and conflated mathematical update with physical in-place mutation. Mark body fragment and preserve old values/alias observations (§20.9.5). |
| B3-02 | 13.5 | Stable mathematical choice requires inhabitation evidence, not necessarily an existential registration for every type; refer to §17.3.4. Executable choice remains prohibited. |
| B3-03 | 13.6, 13.8.7, 8.4.4 | Old assertion of unchanged term for all views and simplified FOL reachability/closure rules contradicted path-specific reduct encoding, dependent arguments, target type conditions, guarded multi-antecedent clusters and static resolution. Replace these descriptions with cross-references to the accepted rules, retaining the existing no-additional-user-proof policy. Distinct views do not automatically inherit each other's facts. Do not claim a complete formalization of static resolution. |
| B3-04 | 13.6.4 | Template qua_arg is identifier plus radix-only targets, not unrestricted term-level qua. Clarify the distinction, following Ch.3/18 and B2. |
| B3-05 | 14.1, 16.5.1 | Formula is not a Boolean-valued term; align expr of Boolean spelling. Reflecting a formula or label is contextual, not general formula-to-term conversion. |
| B3-06 | 14.7.5 | Mixed explicit/reserved quantifier encoding omitted the reserved variable's guard. Restore both guards and note dependent earlier bindings. |
| B3-07 | 15.3, 15.6, 15.11 | Replace misleading unqualified Skolem-constant description with fresh scoped local existential witnesses; preserve non-escape (§16.3.3). Fix predicate application and hence implicit premise explanation. |
| B3-08 | 16.5.1 | Restriction on thesis placement was written as general, contradicting assume not thesis. Restrict the statement to reflected inputs, preserve contradiction rule. Review detailed computation placement in B5. |
| B3-09 | 16.6–7 | Correct mandatory functor/cluster labels and predicate application in illustrative examples; restore missing Japanese existence/uniqueness formulas. Result-type redefinition obligations must be guarded, and alone do not justify redefinition. Align pending/failed refinement behavior with §10.12.7; do not silently omit depended-on refinements. |
| B3-10 | 16.9 | Correct annotation spelling to @show_thesis. |
| B3-11 | 17.3.4 | Limit blanket inhabitation statement to the specified value-introducing/assuming positions; a mere type test is not an inhabitation assertion. |
| B3-12 | 17.7.3 | Opposite consequents under different guards are not intrinsically inconsistent; a local contradictory context is not proof of global unsoundness. Preserve existing fatal cluster diagnostic, explicitly record unresolved interaction with contradiction proofs. |

### Follow-up queue updates

- X01/X03/X12: clarified term-level qua, template qua_arg and path-specific encoding in Ch.8/13. Detailed formal validation of set inheritance (from it), dependent view correspondence, same-radix closure, mode RHS expr admissibility and parameterized cluster substitutions still needed. Check against Ch.18–19 in B4 and Appendix A in B7. Do not infer equality or inequality of view values merely from different core term identities.
- X04/X06: Boolean spelling and choice/exec distinction in Ch.13–16 corrected; Chapter 20 contains old Boolean spellings, return-formula and reflection-placement descriptions to review in B5.
- X05: witness scope explanation aligned with Ch.4/16. Many examples rely on schematic or unverified library declarations and proof placeholders; parser/proof corpus validation remains B7/editorial work.
- X07/X11: Ch.16 policy-admitted dependencies, holes and refinement acceptance must be carried through imports, computation, artifacts and proof cache; B5/B6.
- X14 (design question): Ch.17 fatal cluster conflict on a subject may arise from a legitimate inconsistent local proof context (e.g. contradiction reasoning), not only malformed registration or invalid accepted evidence. Determine intended distinction between global registration rejection and local proof checking, including diagnostics and proof scope, before freeze; preserve existing diagnostic until owner decision.
- X15 (formal review): Ch.13.4/13.8.6 comprehension introduction must preserve set bounds, captured dependent parameters, mapper definedness and proof guards. Check exact generated axiom admission and multiple/nested generators against existing formal model rather than invent a new rule. Binder formation and reflection correspondence also need B5 review.
- X16: Inhabitation for expr radix, exact coverage of value-introducing/assuming positions, and interaction with empty domains/quantifier guards should be reconciled with Ch.3/7/18/20 and Formal. No new inhabitation axiom introduced in this audit.
- X17: B4 must check qualified/parameterized theorem syntax, overload resolution and refinement join against B3; B5 must reconcile Chapter 20 example saying reflected thesis only under thus with §16.5.1 (thus or hence); no expansion of accepted syntax here.

No new implementation tasks activated; no changes to ledger/DAG. Local parser/proof execution, full link lint and independent soundness review remain outstanding. 
