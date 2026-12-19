# Main Parser correspondence after Z3: preparation

Status: development candidate only; Owner directive 2026-12-20 ④.
This document prepares a later dispatch, not implementation authorization.
The [Z3 investigation](https://github.com/aabaa/mizar-evo/blob/f1d0485d2d9a997dfb8aa760c6d507488ff15037/doc/design/schema_declaration_grammar_z3.md)
and [Owner adoption of option A](https://github.com/aabaa/mizar-evo/pull/214#issuecomment-7870262831)
are its starting points. Options B/C were not adopted.

## Scope and authority

Inventory revision: `00bd5b1bf7ce29ab970ef9944bb07bb57c9b3e72` (main).
All relative source/specification references describe that tree; Git preserves
this snapshot. Observations below are static reads, not executed conformance
results. Z3 inspected earlier main `d2d73c48`; this preparation checks the
dispatched revision independently without rerunning its experiments.

English specification is canonical: [§16.2](../spec/en/16.theorems_and_proofs.md#162-syntax-of-theorem-declarations),
[§18.2](../spec/en/18.templates.md#182-template-declarations),
[§18.8](../spec/en/18.templates.md#188-parameterized-theorems-and-schemes),
§18.11 and Appendix A.16/A.18 define the starting correspondence.
The bounded inventory includes declaration dispatch, surrounding template
parameters, citation suffixes and an Algorithm control, not every Parser
production. Formula/proof internals, all other declarations and a whole-language
grammar audit require separately selected units.

The Owner retained explicit, dependency-closed enclosing formals in declaration
order and complete positional citation actuals. The additional rejection of
duplicate and surplus formals is adopted design awaiting separate EN/JA
specification wording. Do not silently insert that policy into grammar tests.
Names, roles, dependency closure (including proof-only dependencies), guarded
value closure, capture avoidance and actual admission belong to later semantic
consumers. The [Parser owner](mizar-parser/en/grammar.md#responsibilities)
keeps parsing free of binding, type inference and proof checking.

## Production inventory at the dispatched revision

Source locations below refer to [module.rs](../../crates/mizar-parser/src/module.rs).
“Present” means a source route exists; it does not certify all alternatives.

| ID / normative productions | Source observation | Correspondence obligation / state |
| --- | --- | --- |
| G1: `theorem_item`, `theorem_formals`; Ch.16 §16.2 and repeated grammar, Ch.18 §18.11, Appendix A.16 | `parse_theorem_item` L3025 consumes the label then expects `:`. `looks_like_theorem_item_after_role` L15381 has no declaration-header list branch. | **Source gap:** no header-list consumption. Establish optional absent versus nonempty identifier-only list, with separate theorem/lemma nodes. Recovery or retained bracket tokens do not demonstrate this production. |
| G2: `theorem_status`, `theorem_role`, `[ visibility ] theorem_item`, annotated declarations; Ch.16 §16.2, Ch.12 and Appendix A.12/A.16 | `theorem_role_position_at`, `parse_visible_item`, top-level dispatch and definition-content dispatch share the theorem path. `is_theorem_status_keyword_at` also recognizes `conditional`, outside the three alternatives in §16.2. | Existing wrappers need header regression coverage. Record the extra status as a separate correspondence question; do not remove or bless it in the header repair. |
| G3: `template_definition`, `template_item`, `template_parameter_decl` / `definition_parameter_decl`, `pred_param`, `func_param`, `let_type`; Ch.18 §18.11, Appendix A.18 | Definition-block classification and `parse_template_parameter_at` L4545 preserve leading value/type/pred/func parameters; definition content reaches the shared theorem parser. Task-31 tests assert `TemplateParameter` structure. | Present surrounding syntax, but no theorem-header binding or closure result. Check one real frontend fixture reaches this context before expanding the matrix. Algorithm parameter semantics remain outside this work. |
| G4: `reference`, `qualified_reference`, `grouped_reference`, `grouped_item`; Ch.16 §16.5 shared grammar and Appendix A.16, referenced by Ch.18 §18.11 | `parse_local_reference_at` L1637, `parse_qualified_reference_at` L1662 and `parse_grouped_reference_item_at` L1798 attach bracket suffixes as `TemplateArguments`. | Present use-site routes. Demonstrate independent per-item ownership and source order; ordinary references may omit suffixes syntactically. Required schema actuals are a semantic obligation. Bulk/computation references remain controls, not new implementation scope. |
| G5: `template_args`, `template_arg`, `qua_arg`, `algorithm_actual_ref`; same shared grammar | `parse_template_arguments_at` L11389 handles nonempty lists and recovery; `parse_template_argument_at` L11492 selects type/term/predicate candidates. | Present syntax with overlapping candidates. Check representative existing payloads and delimiters, not a new role-classification algorithm. Parsed identifiers cannot prove formal/actual role or arity compatibility. |
| G6: `algorithm_def`, `schema_params`; Ch.20 §20.1.1, Appendix A.20 | `parse_algorithm_definition_at` L5569 consumes a bracket list using `parse_template_loci_at` L11593, emitting `TemplateLoci` / `TemplateLocus`. | Existing declaration-side control distinct from citation `TemplateArguments`. Do not import Algorithm omission/reconstruction rules into theorem schemas or expand typed Algorithm input examples. |

The [Task-31 owner section](mizar-parser/en/grammar.md#task-31-templates)
documents existing surfaces, not complete correspondence to today's theorem
grammar. Its broad status and the [source/spec audit](mizar-parser/en/source_spec_audit.md)
must not be used as evidence that G1 is implemented. A later boundary-changing
implementation updates affected paired owner sections and the existing audit;
this preparation changes no audit status or coverage credit.

## Demonstrating correspondence

For each production, pair an exact EN production and normative prose with its
JA/Appendix counterpart, entry route, current test and uncovered alternative.
Use the [existing parser test modules](../../crates/mizar-parser/src/module/tests/)
and [corpus](../../tests/miz/), preserving their intent and expectations:

- `parser_parses_task31_template_definition_content` and
  `parser_parses_task31_template_fixture_with_unregistered_local_symbols`
  establish enclosing template syntax, not declaration headers.
- `parser_parses_task31_template_arguments_on_references_and_functors` covers
  local, qualified and grouped citation arguments;
  `parser_parses_task32_algorithm_and_theorem_surfaces`
  asserts declaration `TemplateLoci` versus use-site `TemplateArguments`.
- `parser_recovers_task31_malformed_template_arguments` supplies existing
  citation delimiter/recovery assertions, not a theorem-header negative oracle.
- [The pred-parameter pass seed](../../tests/miz/pass/templates/pass_type_elaboration_template_pred_param_001.miz)
  has a headerless theorem; parse-only success cannot establish a well-formed
  schema interface. [StaysSmall](../../tests/miz/fail/templates/fail_template_func_actual_result_widening_001.miz)
  has an explicit header but its expectation is an inactive advanced-semantics
  seed. Preserve its intended later rejection; do not claim it reaches typing.

Later tests use two layers: direct Parser token fixtures for exact structure,
and at least one real lexer/frontend `.miz` route for each affected entry
context. Establish the first shared template fixture and confirm its setup
before adding dependent cases. If that needs changes beyond the selected unit,
report the dependency instead of constructing the remaining cases.

Positive syntax evidence requires zero syntax diagnostics and recovery nodes,
the intended concrete theorem/lemma and header ownership, identifiers and
punctuation in source order, exact source ranges and intact formula/justification.
AST existence, exit status, token preservation and whole-file snapshots alone
are insufficient. Check ordinary headerless items and Algorithm controls too.
Choose existing syntax nodes after inspecting consumer assumptions; a new public
kind or consumer contract needs a separate reviewed scope before coding.

Negative syntax evidence covers empty lists, leading/trailing/doubled commas,
missing commas, missing `]`, and non-identifier entries. Require a syntax
diagnostic at the offending token or missing-delimiter boundary, bounded recovery
and preservation of a following sibling theorem and enclosing `end;`.
Pin exact diagnostic/range assertions against existing recovery policy in the
implementation packet; this proposal allocates no new diagnostic codes.
Repeat representative valid and malformed parses to check deterministic trees,
diagnostics and recovery ranges. Check both direct tokens and real token classes.

Syntactically valid unknown, duplicate, surplus or reordered names, a headerless
schema, and citations with missing/wrong-role actuals must not acquire semantic
rejection in the Parser. Preserve their syntax for the later owner. A future
semantic matrix separately covers type/pred/func and required value dependencies,
transitive signature/bound/constraint/proof dependencies, ordinary value closure,
capture/shadowing and complete actual count/order/role. Mathematical/Kernel
acceptance is a third result and cannot be inferred from either earlier layer.

Record divergences in the existing task PR/Issue #30, without a new ledger:
production/EN clause, fixed base/head/tree, exact input or committed fixture and
hash, edition/import/token context, command or static source locator, expected
structure/phase, observed diagnostics/recovery/structure, first stopping phase,
unreached phases, classification, owner and unblock condition. Separate existing
evidence from new measurements. Successful later phases never erase an earlier
syntax/recovery failure. This is a reporting method, not new acceptance policy.

| Classification | Disposition |
| --- | --- |
| Clear EN grammar/prose and test intent agree; Parser consumes the wrong shape or loses boundaries (G1) | Parser defect (`source_drift`); repair only in a separately authorized implementation dispatch. Missing focused assertions are `test_gap`. |
| EN/JA/Appendix/examples conflict, a role or refusal policy is unspecified, or repair would change an accepted language rule | Record authority/design divergence and ask Owner to resolve that item; do not normalize tests/specification to Parser output. G2's extra status needs wider authority tracing before classification as a defect. |
| Syntax succeeds but binding, closure, type/admission or proof fails/is unimplemented | Route to the existing semantic owner; not a Parser defect and no downstream success credit. Duplicate/surplus policy wording is a separate specification task. |
| Incomplete record or nonessential stoppage | Retain valid existing evidence under NO-RETEST; record an exception and fix the cause separately. Never rerun the full set merely to repair a record. |

## Ordered development candidates

These are proposed units, not a dispatch queue. Muse selects each after Owner
authorizes implementation. Each must freeze exact test shapes, expectations,
write scope and verification state from its then-current base.

| Candidate | Entry and bounded work | Exit evidence |
| --- | --- | --- |
| P1: G1 declaration correspondence | Confirm current EN productions and shared fixture setup; inspect syntax consumers. Change only shared theorem lookahead/header consumption and focused tests. Up to 8 cases: headerless control, one and multiple identifiers, lemma, template context, empty list, unclosed list, following-sibling preservation. | Lookahead recognizes the declaration header. The theorem parser produces the concrete header nodes. Basic malformed cases diagnose/recover; lexer and direct-token routes agree. No binding checks or semantic activation. |
| P2: G1/G2 context and recovery | P1 reviewed and available. Up to 12 additional cases across visibility/annotation/status wrappers, top-level/definition placement, omitted/simple/proof justifications and remaining delimiter/non-identifier mutations. Reuse existing tests for already covered combinations. | Expected wrapper ownership, formula/proof ranges, closing definition and following items survive; deterministic valid/malformed controls. Resolve G2 status separately if normative investigation requires Owner choice. |
| P3: G3–G6 citation/control audit | P1/P2 evidence available. Up to 10 additional cases: local/qualified/grouped mixed suffixes, nested type/term and predicate/qua representatives, malformed/empty actual list, ordinary citation and Algorithm declaration controls. Reuse existing cases first. | Per-production evidence or explicitly owned divergence; declaration identifiers stay distinct from use-site actuals. Any newly found defect becomes a separately bounded dispatch, not an automatic expansion. |

Budget: at most 30 new input cases across P1–P3, not a Cartesian product;
parameterized rows count individually. Extra cases require a named uncovered
clause or `.miz` obligation. Each repair candidate targets at most 150 production
lines in `module.rs` and two existing parser test modules; split before exceeding
that budget or adding a public seam. Corpus/paired owner-document updates must
trace to the selected production; no new harness, dependency or full MML census.
The existing semantic seeds are references, not fixtures to activate wholesale.

At each exit use the repository's [verification cadence](autonomous_crate_development.md#verification-cadence):
affected Parser/unit/determinism checks, selected parse corpus and a real frontend
case, with syntax-consumer checks when representation changes. Select actual
commands and expected test selection from the existing runner at dispatch time.
Keep Cargo jobs at four; serialize shared builds. Full/solver checks follow the
existing triggers/preflight, never a new preparation gate. Review source/test
sufficiency, negative phases, ownership, scope and evidence independently.

## Preparation exit and non-goals

This unit exits with a reviewed document, checked facts/links, a Draft PR and a
summary on Issue #30. No Rust/parser, `.miz`, expectation, trace manifest, coverage
status, EN/JA specification or runner changes are included. Prose-only checks
use the documentation exception; no builds, solver runs or full-suite retests.
There is no new conformance or downstream acceptance result.

No change to the accepted language, semantics, Kernel acceptance, inference
rules, axioms, TCB or acceptance criteria is authorized here. Formal pin
`22d63fd0673b9b00e589ef4c363f67ca350277ec` stays unchanged and is not reinterpreted.
Specification wording for Owner's added refusals, Algorithm example repairs,
semantic Schema implementation, pin migration, implementation authorization and
merge remain separate Owner decisions. Owner merges; this PR remains Draft.
