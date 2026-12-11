# Phase 3 — Batch 3A: cross-chapter grammar audit

Date: 2026-12-11 (JST). PR #25, branch `docs/spec-phase2-pilot`. Input snapshot `a16855a0319932b53841fb3d2ab7655d4d876acf`; mechanical reconciliation commits `1e50604cefcb07850ee1592fe202c8400c861e9a` and `8fa0aaccc6177c1d1ac23ccf066888d8c584193c`, followed by this record and the remaining Ch.18/19 local reconciliation. English is the canonical specification. The existing implementation hold, Phase 1 authority and independent-review gate remain unchanged.

## 1. Scope and performed checks

- Extract fenced EBNF from English and Japanese Ch.2–24 and Appendix A, including indented blocks and Chapter 2's equals-sign definition notation. Remove EBNF comments; tokenize literals and lexical special sequences separately from nonterminal names; compare RHS token sequences by production name, and compare paired raw EBNF blocks.
- Check Appendix A definition uniqueness, nonterminal reference closure, reachability from compilation_unit, nullable fixed point, optional/repetition groups with nullable bodies, and the graph of nonterminals reachable at the left edge before a mandatory token.
- Compare Ch.2 and Appendix A reserved-word/special-symbol inventories; inspect contextual spelling, active-lexicon and precedence provisions in Ch.2, 11–14, 18, 20–21 and Appendix B. Inspect declaration placement, public/local alias restrictions and exact computation payload/option grammar.
- Run reduced Lark Earley ambiguity controls with an abstract fixed proposition, abstract Algorithm/reference and simplified correctness blocks. This is a grammar-fragment test, not a run of the full Mizar-evo parser, proof checker or existing implementation.

## 2. Mechanical fixes

The changes preserve the intended source language and proof/contract admission policies; Ch.8's local qua rule is reconciled to the already specified Ch.13/Appendix B precedence, not an additional precedence policy.

- Ch.2: use library_annotation, label_list and nat_literal from the shared grammar; refer to Ch.21 for generic/fixed annotation names. The reserved inventories remain unchanged.
- Ch.4, 6–10, 14–15, 18: align local helper names and equivalent RHSs with Appendix A, including Ch.8's operator_expression left operand for qua and shared type-changing statement. Ch.11 removes misleading independent generic qualified-name and visibility summaries in favor of Ch.12–14, retaining the public-only definition-alias modifier. Ch.19's local redefine_item is explicitly expository.
- Remove a redundant outer optional around nullable correctness_conditions or justification in Ch.10, 16, 18, 20 and Appendix A (also synchronize any repeated local block). Empty justification remains the existing no-hint form, not permission to bypass evidence.
- A single by computation was derivable both as simple_justification with a single computation_reference and as computation_proof. Keep the reference-list route as the unique shared parse, and keep computation_proof as an expository shorthand in Ch.16, 20 and Appendix A. No source spelling, option, reference-list acceptance or evidence rule changes. Ordinary computation and attached computation continue to have different option/admission constraints.

## 3. Static results

The read-back at the second mechanical commit has 401 distinct Appendix A productions, no duplicate LHSs, no undefined nonterminal references, 367 reachable from compilation_unit and 34 not reachable from that single entry. The last local edit only addresses Ch.18/19, so it does not alter these Appendix A results.

The 34 consist of lexical/trivia entry helpers and descriptive/alternate names, not 34 demonstrated language defects. Record rather than delete: term, expr, proof_block, symbol_name, def_symbol, scheme_name, whitespace, tab, newline, character, line_comment, block_comment, doc_comment, variable_directive, let_decl, set_decl, reconsider_decl, quantified_segment, constructor_call, field_arg, field_access, qualified_symbol, structure_expression, selector_access, functional_update, qua_expression, qualification, template_definition, template_parameter_decl, template_item, param_name, pred_app, func_app, computation_proof. An actual parser/lexer entry-point inventory and AST mapping must classify them individually. No completeness or productivity claim from this reachability count.

Nullable set: attribute_chain, import_prelude, export_prelude, correctness_conditions, justification, reasoning, algo_statement_list, compilation_unit. Nested nullable optional/repetition groups: 8 before normalization, 0 afterwards. This does not imply unambiguity.

One zero-prefix cyclic strongly connected component remains: functor_loci, functor_application, term_expression, qualified_term, operator_expression. It arises from optional left operands of dynamic functor notation. Appendix A explicitly delegates operator parsing to the active-notation/precedence machinery; do not interpret this surface EBNF literally as recursive-descent control flow or claim a directly usable Lark grammar.

Read-back comparison of Ch.2–24 found 63 paired chapter-local EBNF blocks and 707 English rule occurrences; Appendix A has 19 paired blocks. The final local correction removes the remaining theorem_item RHS discrepancy in Ch.18; the sole intentionally chapter-local name is redefine_item in Ch.19. Ch.2/Appendix A reserved-word and reserved-special-symbol lists match. Exact final read-back of the last two changed pairs remains the final check for this record.

### Reduced Lark results (executed)

The fixed proposition P and reference A1 are abstract test tokens, not a claim of valid library names. Before/after alternatives preserve the surrounding theorem syntax. Earley with explicit ambiguities, counting the alternative derivations:

| Source suffix on a theorem | Before | After |
|---|---:|---:|
| ; | 2 | 1 |
| by A1; | 1 | 1 |
| by computation; | 2 | 1 |
| by computation(f(1), evidence:true); | 2 | 1 |
| by computation(evidence:true); | 2 | 1 |
| by A1, computation(f(1)); | 1 | 1 |
| by computation(run:mandatory); | reject | reject |

The mixed-reference example tests syntactic preservation, not semantic proof admission. In the reduced definition grammar retaining the two existing correctness-condition routes, zero correctness blocks gives one derivation, one existence block gives two, and existence followed by uniqueness gives three. This confirms the residual attachment issue below independently of dynamic notation.

## 4. Residual grammar and role obligations

No new language decision is authorized by this record. The following are not closed by the mechanical changes.

| ID | Issue / evidence | Recommended disposition |
|---|---|---|
| G3A-01 | Correctness/property attachment: A.10 func_def includes correctness_conditions, while A.12 definition_content independently allows correctness_condition; mode_def/mode_property has a similar overlap via property_item. The reduced Lark test confirms ambiguous ownership of contiguous correctness blocks. | Prefer one canonical source/AST ownership rule for trailing correctness/property items, with explicit association to the declaration being justified. Reconcile all declaration/redefinition forms, mandatory coherence/existence/uniqueness and annotations before changing grammar. Owner confirmation of the scope/association contract; no change to proof obligations. |
| G3A-02 | Bracket declaration patterns: Ch.10/13 and A.10 allow application such as [: X,Y :] and [a,b], but func_pattern contains only one functor_symbol. The Ch.2 bracket examples and the existing Ch.10/11 integration notes identify missing declaration/reference shapes. impl_functor_pattern similarly has a single head. | Define the bracket-pattern head and operand/Template-actual placement consistently for declaration, redefinition, synonym original/alternative and impl reference roles where admitted. Retain the reserved bracket-token distinction. No assumption of arbitrary paired token or new template syntax; obtain owner confirmation on the precise syntax. |
| G3A-03 | Dynamic term grammar left-edge cycle; overlapping variable/functor/inline/Algorithm applications and term/formula boundaries. | Use one active-lexicon, role-preserving parser contract and Appendix B binding powers; compare ASTs for prefix/postfix/infix/bracket, Binder, qua, predicate chains, grouped operands and same-spelling declarations. Do not choose parse or root by subsequent proof success. |
| G3A-04 | Contextual val/result and primary operand grouping; the T of x choice vs forgetting, dot namespace/selector/application/forgetting, qualified aliases and exact Template actuals. Some surfaces overlap by construction. | Preserve declared static roles and reject unresolved ambiguity. Proposed initial val convention remains the current primary-operand rule: val (p.x) versus (val p).x; confirm with owner/independent reviewer before freeze. Test lexical shadowing, scope, parenthesized Binder/qua, alias-not-constructor/selector and no proof-driven retry. |
| G3A-05 | Proof/executable Boolean/formula/raw/semantic construction and pattern roles overlap; executable quantifiers/repetition reuse the ordinary formation rules and require separately admitted execution. f-1/f-6 group/interface decisions in Batch 12 are draft elaboration, not a new surface syntax. | Preserve the agreed staged raw/semantic/advanced order; check fixed static roles/group sources and compatible-I extension with exact evidence, no arbitrary context merge. Confirm default group and still-open alias dependency behavior at owner/independent semantic review. |
| G3A-06 | Existing reference grammar allows mixed ordinary and computation references; the exact proof import/evidence handling of a mixed list needs confirmation. Standalone diagnostic syntax and attachment-target restrictions must likewise be checked together. | Do not silently change existing reference list syntax. In Phase 3B/independent review confirm exact evidence and target-scope admission, and parser/static rejection controls for unsupported annotation placements. |
| G3A-07 | Full integrated parser/lexer, actual pinned library/example proof tests, parser ambiguity/rejection and declaration activation are not validated by the fragment tests. | Produce a parser-facing grammar/AST contract and positive/reject controls for G3A-01–06, including all exact computation option segments, declaration scopes, reserved/contextual names and alias dependencies. Run the actual checks under the agreed implementation/validation plan; record unsupported cases. |

## 5. Handoff and limitations

Mechanical grammar reconciliation and static inventory audit are complete subject to final read-back; complete parser acceptance/unambiguity is not established. The audit leaves two concrete unresolved grammar design issues (G3A-01 and G3A-02), and the existing contextual/semantic validation gates. Phase 3B may analyze semantics in parallel with resolving these issues, but do not freeze the grammar, merge, restart implementation, or declare the parser/Lark gate passed. No full parser, proof, cargo build/lint/CI, benchmark, formal conservativity, library/API or implementation conformance claim. No implementation/task/ledger/DAG change.

## 6. Owner-approved resolution of G3A-01 and G3A-02 (2026-12-11 JST)

The owner approved Q1–Q8 after discussion, with Q7 revised to require a readable identifier-form synonym rather than any direct bare-delimiter-pair reference. The following supersedes the open design status in §§4–5 for these two findings only.

- **G3A-01 (Q1–Q2):** Attach contiguous correctness/property suffixes to their owning declaration in the surface AST, never independently to definition_content or across a different declaration. Retain applicable correctness and property admission, order, proof-local scopes and annotation target checks. Required correctness precedes additional properties; reject circular use of pending facts. Preserve the existing nested inheritance, registration and property-implementation clauses. Mode inhabitation remains independent of optional sethood. The integrated syntax places conditional attr/pred consistency with its owner, mandatory redefinition coherence (including with label) before optional consistency and applicable properties; the generic functor correctness list remains subject to semantic admission. No new proof authority.
- **G3A-02 (Q3–Q6, Q8):** A bracket notation is an ordered delimiter pair and a nonempty ordered ordinary operand list. Explicit Template formals/actuals occur after the matching closing delimiter; namespace qualification precedes the opening delimiter and applies to the whole pair. New notations are unqualified; redefinition, synonym originals and impl use existing references. Retain the reserved [ ] pair without treating its tokens as user symbols. Use the same admitted bracket application in a functorial registration's functor-term slot, with all prior static restrictions. This is a grammar integration consequence, not new matching semantics. The complete bracket application is a primary, including the suffix actual list; use declaration/activation/role checks for matching and reject unresolved parses without proof-driven retry. Explicit runtime-needed actuals retain Chapter 18's evaluation order. No general indexing.
- **Q7:** To pass a bracket functor as a logical declaration actual, use an identifier-form synonym, e.g. synonym cartesian(X,Y) for [: X,Y :]; then SomeFunctor[cartesian](X,Y). No direct bare-pair reference such as [: :] or SomeFunctor[[: :]](X,Y). A fully applied bracket term may still fill a value slot under existing admission rules. Preserve exact root, instance, argument correspondence and full signature/domain checks.

Normative EN/JA changes landed at `4ef0dd5efff3b4dc6d243ad0b7890ebf9251b4de` (ownership), `5641a0cbab238524002d05298c04d27425dc3b7d` (bracket integration), and the subsequent wording/read-back record. The newly common qualified reference pattern also applies to ordinary functor redefinitions and synonym originals; no new declaration-site namespace ownership.

### Validation

Read-back at the bracket integration commit: Chapter 2–24 and Appendix A EBNF blocks match EN/JA (63+19=82); 713/714 local English production occurrences match Appendix A by normalized tokens, with the explicitly expository redefine_item as the sole exception. Appendix A has 404 distinct productions and no duplicate definitions or undefined references. These checks compare documentation, not the complete executable grammar.

Executed Lark 1.3.1 Earley tests with explicit ambiguity reporting on two manually reduced grammars (fixed proposition/type tokens, fixed known delimiter pairs, abstract annotations and identifiers): 32/32 expected outcomes (7 accepted + 5 rejected ownership controls; 13 accepted + 7 rejected bracket controls). Each accepted case had one derivation. The ownership controls included empty/one/multiple correctness suffixes, annotated clauses followed by another declaration, predicate consistency/property, Mode sethood, mandatory redefinition coherence; rejection of detached/standalone/reordered clauses and wrong category. Bracket controls included nested pairs, namespace prefix, suffix actuals, reserved pair with suffix, declaration/redefinition, both synonym directions, impl and identifier-form declaration actual; rejection of bare pair, mismatched closing delimiter, generic indexing, misplaced Template formals and qualified declaration site. This is a reduced syntactic experiment, not actual source parsing, proof checking, declaration activation or static signature/operand validation. The fragment harness was executed locally and is not an implementation or repository test change.

G3A-01 and G3A-02 design decisions and normative reconciliation are complete; their full-parser/semantic validation remains under G3A-03–07. Ordinary template-functor surface forms outside the bracket change, shared delimiter disambiguation, exact overload/Template role resolution, annotation scope and conditional property-implementation proof admission remain subject to the integrated validation gates. No arbitrary new spelling, new logical rule, proof/build/CI result, normative freeze, merge or implementation restart. Proceed with Batch 3B under the existing hold.

## 7. Later Batch 3B owner resolution (2026-12-11 JST)

[Batch E §6](spec_semantics_phase1_batch_e_final_precision.md#6-owner-approved-batch-3b-semantic-decisions-2026-12-11-jst) records owner approval of the primary operand for val (G3A-04), semantic alias and quantifier/let group binding (G3A-05), mixed computation reference admission and show_resolution occurrence policy (G3A-06). This resolves those design questions only, not the remaining integrated grammar/role, parser, proof, or implementation checks in G3A-03–07. No EBNF production is changed for these decisions.
