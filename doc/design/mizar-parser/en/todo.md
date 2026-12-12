# mizar-parser TODO

> Canonical language: English. Japanese companion: [../ja/todo.md](../ja/todo.md).

> [#32](../../spec_32_tg_membership.md) retains the Task 13 mixed-chain and Task 24 pattern rejections as historical evidence. S-FRONT and S-TRACE own the revised target and test-intent review in the shared plan.

## Status Legend

- [ ] not started
- [~] in progress
- [x] done

- [~] [ALGDEF-PARSER-FAIL](../../task_contracts/en/ALGDEF-PARSER-FAIL.md) — bare syntax complete; message/report forms retain the lexical spec_gap and AST-PARSE deferral.

- [ ] [PRED-ARG-PARENS](../../task_contracts/en/PRED-ARG-PARENS.md) — optional predicate argument-list parentheses; specification review before implementation.

## Step 5 Frontend Gap Closure

1. [x] **Step 5A.4 / G3** — complete; see the
   [task contract](../../task_contracts/en/STEP5A4-G3-THEN-LINKING.md).
2. [x] **Step 5A.5 / G4** — complete with no parser grammar change; see the
   [task contract](../../task_contracts/en/STEP5A5-G4-NOTATION-ALIASES.md).
3. [x] **Step 5A.6 / G6** — implemented; see the
   [task contract](../../task_contracts/en/STEP5A6-G6-DEPENDENT-MODE-USE.md).
4. [x] **Step 5A.7 / G9** — complete with regression-only changes; see the
   [task contract](../../task_contracts/en/STEP5A7-G9-ACTIVE-PATTERN-SPELLINGS.md).
5. [x] **Step 5A.8 / G7** — approved empty-justification correction complete; see the
   [task contract](../../task_contracts/en/STEP5A8-G7-EMPTY-JUSTIFICATIONS.md).

## Module Implementation

| Module | Spec | Source | Status |
|---|---|---|---|
| grammar | [grammar.md](./grammar.md) | `src/grammar.rs` | [x] Tasks 1-48 complete; Task 46 adds the final currently authorized concrete operator-declaration grammar |
| module grammar | [grammar.md](./grammar.md), [recovery.md](./recovery.md) | `src/module.rs`, `src/module/annotations.rs`, `src/module/tests.rs` | [x] current implementation complete through Task 46, including annotated/visible top-level and definition-local operator declarations |
| pratt | [pratt.md](./pratt.md) | `src/pratt.rs` | [x] active metadata-driven term fixity and fixed formula precedence remain unchanged; Task 46 is syntax-only and does not mutate Pratt metadata |
| recovery | [recovery.md](./recovery.md) | `src/recovery.rs` | [x] all currently authorized producers have local recovery contracts through Task 46 |

`mizar-parser` implements the syntax grammar: frontend-adapted tokens in,
`mizar_syntax::SurfaceAst` plus syntax diagnostics out. It is built as a thin
infrastructure layer (cursor, syntax-event/builder emission, synchronization,
recovery emission, corpus runner) followed by grammar growth a few productions
at a time. Each grammar task is paired with a `mizar-syntax` node-vocabulary
increment and a corpus expansion, and is deliberately sized so that one task
can be implemented, tested, and committed autonomously without holding the rest
of the grammar in flight.

## Crate Prerequisites

The crate depends on `mizar-session` and `mizar-syntax` only. Tokens arrive
already disambiguated by `mizar-frontend` with session `SourceRange`s;
parser-assisted lexing happens only through the precomputed
`ParserLexingPlan` / `StringRequiredContext` contract (resolved at the top
level, see [../../todo.md](../../todo.md) "Resolved And Open Decisions").
`ParseRequest` carries the operator fixity table and string-required context.
Task 12 exposes fixture lexical-summary fixity metadata so active parse-only
cases can exercise the frontend-visible source path without synthetic parser
inputs. The corpus harness (`mizar-test`) and the corpus tree
([tests/README.md](../../../../tests/README.md)) already exist.

`mizar-parser` should not depend on an ad hoc `SurfaceAst` arena layout. The
storage backend belongs to `mizar-syntax` task 2, whose target is rowan-backed
syntax; parser code must construct trees through the `mizar-syntax`
builder/event boundary and consume only documented accessors in tests. The
parser also stays `salsa`-free: later query layers can wrap
`ParseRequest -> ParseOutput` as a pure query only if this crate avoids global
state, hidden caches, and resolver/build-system dependencies.

## Test Corpus Policy

Sufficient corpus coverage is the success criterion for this crate. Every
grammar task ships, in the same change:

- **crate unit tests** for the new productions and their recovery behavior;
- **corpus tests** under `tests/miz/pass/parser/` and `tests/miz/fail/parser/`
  as 5-30 line `.miz` files with `.expect.toml` sidecars at stage
  `parse_only`, following the naming convention
  `pass_parser_<topic>_NNN.miz` / `fail_parser_<topic>_NNN.miz`
  ([tests/README.md](../../../../tests/README.md),
  [staged_model.md](../../mizar-test/en/staged_model.md));
- **coverage entries** in `tests/coverage/spec_trace.toml` mapping each case to
  the spec section it pins
  ([traceability.md](../../mizar-test/en/traceability.md)).

Exception: a helper task whose production has no stand-alone grammar position
(for example task 4, qualified symbols) ships unit tests in its own change and
notes which later task delivers its corpus coverage; that later task must list
the helper's corpus cases explicitly.

Grow toward the recommended pass/fail mix of
[architecture/en/20.test_strategy.md](../../architecture/en/20.test_strategy.md)
(40% pass / 60% fail overall): every accepted form gets at least one
malformed counterpart that must be rejected or recovered with diagnostics, and
recovery cases assert both the diagnostic and the recovered `SurfaceAst`
shape, not just "did not crash".

## Review-Audit Parser Coverage Closure

The grammar/VC review follow-up in `tests/coverage/spec_trace.toml` originally
recorded parser-facing cases to make executable as their owning grammar tasks
landed. The parse-only runner and relevant productions now exist, and every
listed parser case is active:

- Template arguments: completed by task 31. `pass_parser_template_arguments_001`,
  `pass_parser_template_references_001`, and
  `fail_parser_template_arguments_chained_iff_001` are active parse-only cases.
- Algorithm and claim basics: completed by task 32.
  `pass_parser_algorithms_claims_001` and
  `fail_parser_algorithms_claims_recovery_001` are active parse-only cases.
- Accepted syntax cases are complete: `pass_parser_registrations_001` covers
  `let` constraints with `by`; `pass_parser_simple_statements_001` covers named
  and unnamed take witnesses; `pass_parser_functor_definitions_001` covers
  conditional definientia; `pass_parser_set_comprehensions_001` covers
  Fraenkel generators; `pass_parser_operator_terms_001` and
  `pass_parser_qua_terms_001` cover `qua` chains; and
  `pass_parser_atomic_formulas_001` covers predicate chains.
- Rejection cases are complete: `fail_parser_operator_nonassoc_001` covers
  non-associative term-operator chains;
  `fail_parser_atomic_formula_mixed_chain_001` covers builtin/user
  predicate-chain mixing; and `fail_parser_atomic_formula_missing_rhs_001`
  covers an incomplete term-headed atomic formula (`x = ;`).

No parser-owned item remains in this review-derived backlog.

## Resolved And Open Decisions

- **Parser-assisted lexing contract: resolved** at the top level. The parser
  never interleaves with the lexer; string-required positions and user-symbol
  kind filters arrive through the precomputed plan.
- **Grammar source of truth and brush-up protocol: resolved.** The chapter
  specs under [doc/spec/en/](../../../spec/en/00.index.md) are normative;
  [appendix_a.grammar_summary.md](../../../spec/en/appendix_a.grammar_summary.md)
  is the consolidated summary and is still being brushed up. Each grammar task
  starts by transcribing its production inventory into a named section of
  [grammar.md](./grammar.md) (English and Japanese in the same change); that
  section is the task's bounded normative reference. When implementation
  exposes a gap, ambiguity, or contradiction in the EBNF, fix the owning
  chapter and the appendix (English and Japanese together) as part of that
  task rather than deferring. Grammar brush-up proceeds alongside
  implementation, not ahead of it.
- **Dot-role surface shape: resolved for parser/syntax by task 10.** Also
  registered at the top level ([../../todo.md](../../todo.md) "Resolved And
  Open Decisions") because it spans `mizar-parser`, `mizar-syntax`, and the
  future resolver. The parser resolves dot roles only as far as syntax allows
  (spec [§A.2.5](../../../spec/en/appendix_a.grammar_summary.md) "Dot
  disambiguation"): compound reserved tokens and registered user symbols are
  lexer-owned, dotted qualified-name heads stay qualified surfaces, and `.`
  after an already parsed term becomes selector/update postfix syntax.
  Selector-versus-namespace separation that depends on variable scope remains
  resolver-owned.
- **Corpus runner location: resolved by task 3.** Parse-only corpus execution
  lives in `mizar-test`, which now deliberately owns the active runner in
  addition to discovery, expectation sidecars, traceability, and CLI reporting.
  The metadata `plan` path remains payload-free; only the `parse-only`
  subcommand depends on the frontend seam and session source loading.
- **Syntax-tree storage dependency: delegated to `mizar-syntax` task 2.** The
  parser's boundary is a builder/event API that can target rowan-backed syntax
  without letting grammar code depend on raw rowan node layout. Do not add a
  direct `rowan` dependency to `mizar-parser`; if grammar work needs a missing
  tree operation, add it to the `mizar-syntax` builder/accessor API first.
- **Salsa integration: deferred from this crate, required later.** `salsa` is
  required in the compiler's query and cache layers, not in `mizar-parser`.
  Keep parsing deterministic and side-effect-free so later build/frontend
  queries can cache `ParseOutput` without changing grammar code.

## Ordered Task List

Each task is sized to be implemented, tested, and committed on its own. Keep
`cargo test -p mizar-parser` green after each task (see
[Recommended Verification](#recommended-verification)).

### Infrastructure

1. **Module split and lint-policy guard.** [x]
   - Split `src/lib.rs` into internal `grammar`, `pratt`, and `recovery`
     implementation modules, moving task-11/12 code without behavior changes,
     and keep `parse`, `ParseRequest`, `ParserToken`, and `ParseOutput`
     reachable at their current crate-root paths. Keep these modules private
     until a later task intentionally exposes module-level parser APIs.
   - Add `tests/lint_policy.rs` mirroring the `mizar-frontend` guard for
     workspace lint opt-in, the shared rustc/clippy baseline, and documented
     inline rationales for intentional `allow` attributes in parser Rust target
     files. This task does not add the later parser public-enum
     forward-compatibility or rustdoc policy gates.
   - Tests: existing parser and frontend seam tests pass unchanged.
   - Deps: none. Spec: [grammar.md](./grammar.md).

2. **Parser infrastructure: cursor, syntax events, expected-token diagnostics, synchronization.** [x]
   - Add a token cursor with bounded lookahead, an expected-token diagnostic
     helper producing `SyntaxDiagnostic` with precise ranges, a syntax-event
     sink that feeds the `mizar-syntax` builder, synchronization sets (`;`,
     `end`, top-level item keywords, EOF), and recovery-node emission helpers
     built on the `mizar-syntax` builder API.
   - Keep grammar code independent of the concrete `SurfaceAst` storage
     backend: no direct pushes into a syntax arena, no reliance on dense node
     indices, and no raw rowan traversal. Missing construction or inspection
     operations must be added to `mizar-syntax` as documented builder/accessor
     APIs before parser grammar code uses them.
   - Generalize the task-12 recovery plus mizar-frontend task-28 block-stack
     matching (missing `end`, missing string literal, unrecoverable input,
     contextual block openers) onto these helpers without changing observable
     behavior.
   - Tests: synchronization skips to each boundary kind and records skipped
     ranges; expected-token diagnostics carry the right primary range at EOF
     and mid-stream.
   - Initial top-level item synchronization keywords are `theorem`,
     `definition`, `registration`, `notation`, `scheme`, `reserve`, `begin`,
     `environ`, `vocabularies`, `constructors`, and `requirements`; later item
     grammar tasks may refine this placeholder when they add real dispatch.
   - Deps: 1, `mizar-syntax` task 2. Spec: [recovery.md](./recovery.md).

3. **Parse-only corpus runner.** [x]
   - Runner location: `mizar-test` owns the parse-only runner because it already
     owns corpus discovery, expectation sidecars, traceability, and CLI
     reporting. The runner depends on `mizar-frontend` and `mizar-session` only
     for this parse-only execution path; the metadata `plan` mode remains
     payload-free.
   - `mizar-test parse-only` discovers expectations through the normal plan and
     runs active `.miz` cases tagged `active_parse_only` at
     `stage = "parse_only"` / `expected_phase = "parse"` through real
     tokenization and `MizarParserSeam`. Inactive planned grammar seeds remain
     discovery and traceability metadata.
   - Active seed coverage now includes current frontend-reachable parser
     behavior: token stream preservation, missing `end`, stray `end`, and,
     beginning with task 12, source-path operator fixity supplied by fixture
     lexical summaries.
   - Task 31 promotes the committed template-argument seed cases into the active
     runner once tasks 14 and 23-25 provide the needed formula and definition
     hosts; the active set now also includes the reference-citation template
     argument seed.
   - Task 32 adds active algorithm/claim pass/fail cases and the frontend
     scope-skeleton support needed for source-level algorithm body and ghost
     assignment coverage.
   - Tests: active/inactive discovery is deterministic; active-tag mistakes are
     harness errors; a deliberately mismatched sidecar fails; seeded pass and
     fail cases enforce diagnostics; the `parse-only` CLI reports the active
     runner summary.
   - Deps: 2. Spec: [staged_model.md](../../mizar-test/en/staged_model.md),
     [expectation_schema.md](../../mizar-test/en/expectation_schema.md).

### Pre-resolver compatibility gate

**Initial public enum forward-compatibility gate.** [x]
- Decide `#[non_exhaustive]` versus deliberate exhaustiveness for the parser
  public enums that already exist at the phase-3 boundary
  (`ParserTokenKind`, `OperatorAssociativity`, `StringRequiredContext`), using
  the `mizar-frontend` task-25 procedure and the initial `mizar-syntax` gate.
  Later public enums such as task-12 `OperatorFixity` must be classified by the
  same gate.
- Record each decision in the owning module spec and apply the attributes before
  parser tasks 5-7 can become resolver/LSP inputs.
- Result: `ParserTokenKind` and `StringRequiredContext` are
  `#[non_exhaustive]` for downstream crates; `OperatorAssociativity` and the
  task-12 `OperatorFixity` are documented exhaustive exceptions.
  `crates/mizar-parser/tests/lint_policy.rs` guards the classification for
  every current public parser enum.
- Deps: 3 and the initial `mizar-syntax` public-enum gate. Spec:
  [grammar.md](./grammar.md), [pratt.md](./pratt.md),
  [recovery.md](./recovery.md).

### Grammar growth

Each grammar task follows the same template, in one change:

1. transcribe the task's production inventory from the owning spec chapter
   into a named section of [grammar.md](./grammar.md) (English and Japanese
   together), brushing up the chapter and
   [appendix A](../../../spec/en/appendix_a.grammar_summary.md) if the
   transcription exposes gaps;
2. add the paired `mizar-syntax` node increment through the documented
   rowan-backed builder/accessor boundary;
3. implement the productions with synchronization and recovery;
4. ship unit tests plus pass/fail corpus cases with `spec_trace.toml` entries
   per the [Test Corpus Policy](#test-corpus-policy).

In dependency lines, a reference such as `mizar-syntax task 11 / S-011` means
the specific node-vocabulary increment required by that parser task, not
completion of the whole syntax vocabulary bucket. When the crate-plan S-task and
older numeric syntax task references appear to disagree, prefer
`doc/design/mizar-syntax/en/00.crate_plan.md`.

4. **Qualified symbols and namespace paths.** [x]
   - A shared helper for `qualified_symbol = { namespace_segment "." }
     user_symbol`, `qualified_constructor_name = { namespace_segment "." }
     constructor_name`, and dotted module paths, used later by imports, type
     heads, terms, and citations. Path shapes only; variable shadowing stays
     resolver-side.
   - Result: task-4 production inventory is recorded in [grammar.md](./grammar.md),
     and shared helpers now emit `ModulePath`, `NamespacePath`,
     `QualifiedSymbol`, `PathSegment`, and `RelativePrefix` syntax nodes with
     unit coverage. Corpus coverage remains with consuming tasks 6 and 8, as
     planned.
   - Corpus exception: unit tests here; corpus coverage lands with the first
     consuming positions (tasks 6 and 8) and must be listed there.
   - Deps: 3, `mizar-syntax` task 9 / S-009 (shared path-node increment). Spec:
    [12.modules_and_namespaces.md](../../../spec/en/12.modules_and_namespaces.md)
    §12.7, [Appendix A](../../../spec/en/appendix_a.grammar_summary.md) A.3/A.12/A.15,
    and [Chapter 2](../../../spec/en/02.lexical_structure.md) §2.5.3/§2.8.

5. **Module skeleton and top-level item dispatch.** [x]
   - Module file shape and top-level item dispatch by keyword with
     synchronization at item boundaries, so every later category drops into a
     stable skeleton.
   - Recovery: unknown top-level token skips to the next item keyword with a
     skipped-tokens node; missing `;` diagnosed at the next boundary.
   - Result: task-5 production inventory is recorded in [grammar.md](./grammar.md).
     The parser now emits `CompilationUnit`, `ItemList`, and `PlaceholderItem`
     syntax nodes, preserves legacy no-item token streams with an empty item
     list, emits `SkippedToken` recovery plus skipped-range trivia for
     unexpected top-level input, diagnoses missing item semicolons, and ships
     active parse-only pass/fail corpus coverage with traceability.
   - Deps: 3, `mizar-syntax` task 9 / S-009. Spec:
     [12.modules_and_namespaces.md](../../../spec/en/12.modules_and_namespaces.md).

6. **Import items.** [x]
   - `import` items with aliases and relative prefixes (`.`/`..`); shapes stay
     consistent with the frontend import-prescan stubs. Includes the deferred
     corpus cases for task 4 path shapes.
   - Result: task-6 production inventory is recorded in
     [grammar.md](./grammar.md). The parser now emits `ImportItem`,
     `ImportAliasDecl`, and `ModuleBranchImport` syntax nodes under the module
     `ItemList`, uses shared `ModulePath` / `RelativePrefix` / `PathSegment`
     nodes for import paths and aliases, keeps imports concrete only while the
     import prelude is open, recovers late imports with
     `UnexpectedTopLevelToken`, diagnoses malformed alias/branch syntax with
     `MalformedImport`, and ships active parse-only pass/fail corpus coverage
     with traceability. `mizar-test` parse-only runs now resolve import stubs
     to empty syntax-only summaries so import syntax can be tested without
     semantic module availability.
   - Deps: 4, 5, `mizar-syntax` task 9 / S-009. Spec:
     [12.modules_and_namespaces.md](../../../spec/en/12.modules_and_namespaces.md).

7. **Export and visibility items.** [x]
   - Export forms and `public`/`private` visibility markers on items, per the
     module chapter.
   - Result: task-7 production inventory is recorded in [grammar.md](./grammar.md).
     The parser now emits `ExportItem`, `VisibilityMarker`, and `VisibleItem`
     syntax nodes, keeps exports concrete only while the export prelude is
     open, recovers late exports with `UnexpectedTopLevelToken`, diagnoses
     malformed export path lists with `MalformedExport`, diagnoses duplicate or
     invalid visibility prefixes with `MalformedVisibility`, preserves
     annotation-prefix token order inside visible wrappers, and ships active
     parse-only pass/fail corpus coverage with traceability.
   - Deps: 5, `mizar-syntax` task 9 / S-009. Spec:
     [12.modules_and_namespaces.md](../../../spec/en/12.modules_and_namespaces.md).

8. **Type expressions.** [x]
   - Attribute chains (with `non`), radix/mode type heads, `of`/`over`
     argument lists, struct-qualified attribute references. Term arguments
     enter through a term-entry stub until task 9 lands (types and terms are
     mutually recursive). Includes the deferred corpus cases for task 4
     qualified type heads. Tests pin the rightmost attribute/type-head split,
     bracket nested type-expression arguments, bracket `qua_arg` placeholders,
     malformed type arguments, and local parameter-prefix preservation when the
     incoming tokens expose the split.
   - Deps: 4, 5, `mizar-syntax` task 10 / S-010. Spec:
     [03.type_system.md](../../../spec/en/03.type_system.md),
     [§A.3.2](../../../spec/en/appendix_a.grammar_summary.md).
   - Result: implemented concrete top-level `reserve` parsing with
     `ReserveItem`/`ReserveSegment`, syntax-only `TypeExpression`,
     `AttributeChain`, `AttributeRef`, generic `TypeHead`, `TypeArguments`, and
     `TermPlaceholder` nodes; added `MalformedTypeExpression` recovery, parser
     unit coverage for local parameter-prefix token splits, and active
     parse-only pass/fail corpus coverage through `parser.type_fixtures`.

9. **Primary terms.** [x]
   - Identifiers, numerals, qualified symbols in term position, parenthesized
     terms, `it`, choice expressions (`the type_expression`), structure
     constructors with named field arguments, set enumeration literals, and
     application forms; replace the task-8 term-entry stub.
   - Deps: 8, `mizar-syntax` task 11 / S-011. Spec:
     [13.term_expression.md](../../../spec/en/13.term_expression.md).
   - Result: implemented syntax-only `TermExpression` primary terms reachable
     through reserve-hosted `of` / `over` arguments and attribute argument
     lists, replaced task-8 term placeholders in those positions, kept bracket
     `type_arg_list` `qua_arg` placeholders for task 11, added
     `MalformedTermExpression` / `MissingTerm` / term-delimiter recovery, and
     shipped parser unit tests plus active parse-only pass/fail corpus coverage.

10. **Selector access/update and the dot-role surface shape.** [x]
    - Selector access and selector-call chains (`p.x`, `line.finish.y`,
      `M.binop(x, y)`), functional structure updates (`p with (...)`), and the
      syntax-only dot-role representation. Introduce the selector-update
      surface vocabulary, but keep standalone in-place assignments such as
      `p.x := t` with their later statement/algorithm hosts. Resolve the dot-role
      surface-shape decision (see Resolved And Open Decisions) and record it
      in [grammar.md](./grammar.md), the spec appendix, and the top-level
      decision list.
    - Deps: 9, `mizar-syntax` task 11 / S-011. Spec:
      [13.term_expression.md](../../../spec/en/13.term_expression.md),
      [§A.2.5](../../../spec/en/appendix_a.grammar_summary.md).
   - Result: implemented syntax-only `SelectorAccess`, `StructureUpdate`, and
     `FieldUpdate` surfaces as term postfix chains, including selector-call
     argument lists, left-associative selector nesting, functional structure
     update lists, `MalformedTermExpression` recovery for malformed selector /
     update syntax, `MissingTerm` for omitted update values, active parse-only
     pass/fail corpus coverage, and traceability entries. Standalone
     `p.x := t` remains assigned to later statement/algorithm hosts.

11. **`qua` qualification.** [x]
    - `term qua type_expression` with precedence against selector and
      application forms. Parse selector/update/application shapes before `qua`,
      fold `qua` chains left-associatively, preserve the
      `x qua Element of S qua Magma` target-type argument binding, and replace
      bracket `qua_arg` `TermPlaceholder` stubs with the task-11
      `TermExpression` / `QuaExpression` surface while respecting the narrower
      Appendix-A `qua_arg ::= identifier { "qua" radix_type }` shape.
      Missing or malformed `qua` targets use `MalformedTypeExpression` plus
      `MissingTypeExpression` or skipped-tail recovery under `QuaExpression`;
      tests must include selector precedence, parenthesized
      selector-after-`qua`, bracket `qua_arg` migration, left-associative
      chains, target recovery, and active parse-only pass/fail traceability.
    - Deps: 8, 9, `mizar-syntax` task 11 / S-011. Spec:
      [13.term_expression.md](../../../spec/en/13.term_expression.md).
   - Result: implemented syntax-only `QuaExpression` surfaces after
     selector/update postfix parsing, left-associative `qua` chains, target
     type-expression parsing with nested term-argument `qua` binding, bracket
     `qua_arg` migration from `TermPlaceholder` to `TermExpression` /
     `QuaExpression`, `MalformedTypeExpression` recovery with
     `MissingTypeExpression` or skipped target tails, parser unit tests, active
     parse-only pass/fail corpus coverage, and traceability entries.

12. **Operator expressions (Pratt over the active lexicon).** [x]
    - Generalize the task-11 explicit-fixity Pratt parser to user prefix,
      infix, and postfix operators driven by `ParserInputs` fixity metadata,
      with precedence and associativity per
      [appendix_b.operator_precedence.md](../../../spec/en/appendix_b.operator_precedence.md);
      diagnose non-associative chaining and dangling operators with
      source-local ranges.
    - Deps: 10, 11, `mizar-syntax` task 11 / S-011 (operator-node increment). Spec:
      [pratt.md](./pratt.md),
      [13.term_expression.md](../../../spec/en/13.term_expression.md).
   - Result: implemented parser-facing `OperatorFixity` metadata,
     summary-derived `ParserInputs` transfer through the frontend seam,
     module-term Pratt parsing for prefix/postfix/infix operators before
     `qua`, `PrefixExpression` / `PostfixExpression` syntax surfaces,
     non-associative and dangling-operator diagnostics, parser unit tests,
     active parse-only pass/fail corpus coverage, and traceability entry
     `spec.en.13.operator_precedence.parser`.

13. **Atomic formulas.** [x]
    - Predicate application (symbolic and identifier forms), built-in
      membership/equality/inequality atoms, and generic `is_assertion` forms
      that resolution later classifies as type or attribute assertions.
    - Deps: 12, `mizar-syntax` task 12 / S-012. Spec:
      [14.formulas.md](../../../spec/en/14.formulas.md).
   - Result: implemented task-13 `FormulaExpression`,
     `BuiltinPredicateApplication`, generic `IsAssertion`,
     `AttributeTestChain`, `PredicateApplication`/`PredicateSegment`/
     `PredicateHead`, and `InlinePredicateApplication` surfaces; theorem/lemma
     `label: formula;` placeholder hosting; term/type recovery for malformed
     atomic formulas; parser unit tests; active parse-only pass/fail corpus
     coverage; and traceability entry `spec.en.14.atomic_formula.parser`.
     Built-in predicates remain single atoms and mixed user/built-in predicate
     chains are rejected.

14. **Connectives and quantifiers.** [x]
    - The fixed connective table (`not`, `&`, `or`, `implies`, `iff`) with its
      formula-level precedence, kept separate from term-level fixity;
      quantifiers `for`/`ex` with `st`/`holds` bodies.
    - Deps: 13, `mizar-syntax` task 12 / S-012. Spec: [14.formulas.md](../../../spec/en/14.formulas.md),
      [appendix_b.operator_precedence.md](../../../spec/en/appendix_b.operator_precedence.md).
   - Result: implemented task-14 `PrefixFormula`, `BinaryFormula`,
     `ParenthesizedFormula`, `QuantifiedFormula`,
     `QuantifierVariableSegment`, and `FormulaConstant` surfaces; fixed
     formula connective precedence and `iff` non-associativity diagnostics;
     `MissingFormula` / `MalformedFormulaExpression` recovery after formula
     operators and quantifier bodies; parser unit tests; active parse-only
     pass/fail corpus coverage; and traceability entry
     `spec.en.14.formula_connectives_quantifiers.parser`. Template predicate
     arguments were deferred until task 31 / S-016 and are now represented;
     Fraenkel/set-builder terms that embed formulas remain task 15.

15. **Fraenkel and set-builder terms.** [x]
    - `{ term where … : formula }` and related set-builder/comprehension forms,
      including the omitted-condition form; placed after formulas because the
      separator clause embeds a formula. Set enumeration literals are covered by
      task 9.
    - Deps: 14, `mizar-syntax` task 11 / S-011 (Fraenkel-node increment). Spec:
      [13.term_expression.md](../../../spec/en/13.term_expression.md).
    - Result: implemented task-15 `SetComprehension` and
      `ComprehensionVariableSegment` surfaces, top-level `where`
      disambiguation from `SetEnumeration`, optional condition formula parsing
      through the task-14 formula parser, generator type recovery, missing
      condition recovery, missing brace recovery, parser unit tests, active
      parse-only pass/fail corpus coverage, traceability under
      `spec.en.13.set_expressions.parser`, and the scope-skeleton guard that
      keeps expression-level `is set` type words from being reported as
      malformed `set name =` binder statements.

16. **Simple statements.** [x]
    - `let`, `assume`, `take`, `set`, `given` — the statement forms that carry
      no justification clause. `reserve` remains the existing top-level
      `ReserveItem` path because Chapter 4 forbids block-local
      `reserve`-shaped statements; keep that path covered as a non-regression.
    - Deps: 14, `mizar-syntax` task 13 / S-013. Spec:
      [15.statements.md](../../../spec/en/15.statements.md).
    - Implemented as `StatementItem`-hosted simple statements with
      `QualifiedVariableSegment`, `ConditionList`, `Proposition`, `Witness`,
      and `Equating` children; task 17 now upgrades the former `let ... by ...`
      placeholder boundary to a concrete justification-aware shape. Unit tests
      and active parse-only pass/fail corpus coverage are in place for happy
      paths, multiple set equatings, proposition labels, recovery nodes,
      skipped tails, semicolon-boundary synchronization, and the top-level
      `ReserveItem` non-regression.

17. **Justifications and citations.** [x]
    - `by` justification clauses, citation lists, `.{ … }` grouped citations,
      `.*` bulk citations, `let ... by references`, and a minimal explicit
      compact-statement host for `proposition by ...;`, including
      `by computation(...)` options from the algorithm chapter. The canonical
      Chapter 15/16 grammar does not define `from` as a justification form, so
      earlier `from` wording is treated as derived-documentation drift rather
      than implemented syntax.
    - Deps: 16, `mizar-syntax` task 14 / S-014 (justification-node increment). Spec:
      [15.statements.md](../../../spec/en/15.statements.md) §15.2.1/§15.8,
      [16.theorems_and_proofs.md](../../../spec/en/16.theorems_and_proofs.md) §16.5,
      [20.algorithm_and_verification.md](../../../spec/en/20.algorithm_and_verification.md)
      §20.9.2.
    - Result: implemented `JustificationClause`, `ReferenceList`,
      `Reference`, `QualifiedReference`, `GroupedReference`,
      `GroupedReferenceItem`, `BulkReference`, `ComputationJustification`,
      `ComputationOption`, and the minimal explicit-justification
      `CompactStatement` host. `let ... by references` is concrete;
      `let ... by computation` recovers as malformed justification. Unit tests
      and active parse-only pass/fail corpus coverage exercise local,
      qualified, grouped, bulk, and computation justifications, missing proof
      steps, skipped malformed citation tails, pre-task-31 reference template
      argument recovery drift, and semicolon-boundary recovery. Task 31 now
      represents citation reference template arguments concretely.

18. **`consider` and `reconsider`.** [x]
    - `consider … such that … by …` and `reconsider … as … by …`, both of
      which carry justifications.
    - Deps: 17, `mizar-syntax` task 13 / S-013. Spec: [15.statements.md](../../../spec/en/15.statements.md).
    - Result: implemented `ConsiderStatement`, `ReconsiderStatement`, and
      `ReconsiderItem` parsing with shared-type qualified variables, condition
      lists, mandatory simple `by` justifications, recovery for missing
      `such` / conditions / `as` / target type / item pieces / justifications,
      syntax typed accessors, scope-skeleton support for reconsider
      `type_change_list`, and active parse-only pass/fail corpus coverage.

19. **Conclusion steps and iterative equality.** [x]
    - `thus`/`hence`, `then` chains, and iterative equality `.=` steps with
      their per-step justifications. Include the grammar-audit boundary between
      compact equality statements and zero-step iterative equality (`x = y by
      A;` versus `x = y by A .= z by B;`).
    - Deps: 17, `mizar-syntax` task 13 / S-013. Spec: [15.statements.md](../../../spec/en/15.statements.md).
    - Result: added `ConclusionStatement`, `ThenStatement`,
      `IterativeEqualityStatement`, and `IterativeEqualityStep` parser/syntax
      surfaces, with G-AUD-010 dispatch preserving `x = y by A;` as a
      `CompactStatement` unless a top-level `.=` continuation follows. The
      parser now accepts `thus`/`hence` conclusions, linkable `then`
      statements, iterative equality steps with simple per-step `by`
      justifications, label variants, and `then consider`/`then reconsider`.
      At task-19 completion, `then per cases` was left as the task-20
      block-statement placeholder. Parser unit tests, active pass/fail corpus
      fixtures, and traceability metadata cover the new shapes and recovery
      cases.

20. **Block statements.** [x]
    - `now`/`hereby` blocks and `per cases`/`suppose`/`case` blocks with their
      `end` synchronization.
    - Deps: 19, `mizar-syntax` task 13 / S-013. Spec: [15.statements.md](../../../spec/en/15.statements.md).
    - Result: implemented `NowStatement`, `HerebyStatement`,
      `CaseReasoningStatement`, `CaseItem`, and `SupposeItem` parsing with
      optional labels on `now`, nested reasoning bodies, optional explicit
      simple `by` justification for `per cases`, homogeneous `case` or
      `suppose` branch lists, branch propositions and `that` condition-list
      headers, `then per cases` linkability, and recovery for non-linkable
      `then now` / `then hereby`, malformed justification tails, missing
      branch-header semicolons, mixed branch lists, skipped tokens, and missing
      `end`. Parser unit tests, active parse-only pass/fail corpus fixtures,
      and traceability metadata cover the new shapes and recovery cases.

21. **Local definitions.** [x]
    - `deffunc`/`defpred` private local definitions.
    - Deps: 20, `mizar-syntax` task 13 / S-013. Spec: [15.statements.md](../../../spec/en/15.statements.md).
    - Result: implemented standalone-only `InlineFunctorDefinition` and
      `InlinePredicateDefinition` parsing, including `TypedParameter` lists
      with `be` / `being`, zero-argument definitions, `->` / `equals` /
      `means` delimiter recovery, missing name/type/body/formula recovery,
      rejection of non-linkable `then deffunc` / `then defpred`, parser unit
      tests, active parse-only pass/fail corpus fixtures, and traceability
      metadata.

22. **Theorems and proofs.** [x]
    - `theorem`/`lemma` items, labels, `proof … end` nesting, and proof-body
      statement wiring.
    - Deps: 21, `mizar-syntax` task 14 / S-014. Spec:
      [16.theorems_and_proofs.md](../../../spec/en/16.theorems_and_proofs.md).
    - Result: implemented `TheoremItem`, `LemmaItem`, and `ProofBlock`,
      including status-token preservation, visibility-wrapped theorem targets,
      theorem-level `by` / `by computation` / full-proof justification tails,
      proof-body concrete statement wiring, statement-level proof
      justifications on conclusion and compact statement hosts, missing
      label/colon/formula/proof-end recovery, active parse-only pass/fail
      corpus fixtures, and traceability metadata.

23. **Definition block skeleton, correctness conditions, and attribute definitions.** [x]
    - `definition … end` block shape shared by all definition kinds, the
      correctness-condition clause shape (`existence`, `uniqueness`,
      `coherence`, `consistency`, `compatibility`, … with justifications), and
      `attr` definitions as the first concrete kind.
    - Deps: 22, `mizar-syntax` task 15 / S-015. Spec:
      [06.attributes.md](../../../spec/en/06.attributes.md),
      [16.theorems_and_proofs.md](../../../spec/en/16.theorems_and_proofs.md),
      [20.algorithm_and_verification.md](../../../spec/en/20.algorithm_and_verification.md)
      §20.9.2.
    - Result: implemented `DefinitionBlockItem`, `DefinitionParameter`,
      `AttributeDefinition`, `AttributePattern`, `FormulaDefiniens`,
      `FormulaCase`, and `CorrectnessCondition` parsing for the first S-015
      increment. Ordinary definition parameters, assumptions, attr definitions,
      empty/reference/computation/proof correctness conditions, theorem/lemma
      content, and visible theorem/lemma content are concrete.
      Template-ambiguous parameters
      (`let T be type;`) and later definition-family forms remain
      source-preserving placeholders under G-AUD-006. Parser unit tests, active
      parse-only pass/fail corpus fixtures, and traceability metadata cover the
      new shapes and recovery cases.

24. **Predicate definitions.** [x]
    - `pred` definitions with `means` bodies.
    - Deps: 23, `mizar-syntax` task 15 / S-015. Spec: [09.predicates.md](../../../spec/en/09.predicates.md).
    - Result: implemented `PredicateDefinition` and raw `PredicatePattern`
      parsing inside definition blocks, including ordinary and
      definition-local `public` / `private` predicate definitions, task-23
      `FormulaDefiniens` bodies, grammar-shaped validation of ambiguous phrase
      patterns without recording semantic symbol-role splits, built-in
      predicate-token rejection, imported symbolic predicate-token coverage,
      parser-token lexeme-run symbolic pattern coverage, template-loci token
      preservation without template-definition classification, parser unit
      tests, active parse-only pass/fail corpus fixtures, and traceability
      metadata.

25. **Functor definitions.** [x]
    - `func` definitions with `means`/`equals` bodies.
    - Deps: 23, `mizar-syntax` task 15 / S-015. Spec: [10.functors.md](../../../spec/en/10.functors.md).
    - Planned increment: add `FunctorDefinition` and raw `FunctorPattern`
      parsing inside definition blocks, definition-local `public` / `private`
      functor visibility, return `TypeExpression` recovery, task-23
      `FormulaDefiniens` reuse for `means`, task-25 `TermDefiniens` /
      `TermCase` nodes for `equals`, imported symbolic, parser-token symbolic,
      and circumfix functor pattern coverage, template-loci preservation
      without template-definition classification, parser unit tests, active
      parse-only pass/fail corpus fixtures, and traceability metadata.
    - Result: implemented `FunctorDefinition`, raw `FunctorPattern`,
      `TermDefiniens`, and `TermCase` parsing inside definition blocks.
      `public func` / `private func` reuse the existing `VisibleItem` wrapper;
      `means` bodies reuse `FormulaDefiniens`; `equals` bodies preserve term
      cases and `otherwise` terms; malformed labels, patterns, return types,
      body keywords, term bodies, and term-case conditions use the documented
      recovery vocabulary. Parser unit tests, active parse-only pass/fail
      corpus fixtures, source-level circumfix coverage, template-functor
      placeholder preservation, and traceability metadata cover Chapter 10
      functor definitions.

26. **Mode definitions.** [x]
    - `mode` definitions using the canonical `is` form: attribute-chain plus
      radix type, type parameters, and optional `sethood` property clauses.
    - Deps: 23, `mizar-syntax` task 15 / S-015. Spec: [07.modes.md](../../../spec/en/07.modes.md).
    - Result: implemented `ModeDefinition`, raw `ModePattern`, and
      `ModeProperty` parsing inside definition blocks. Definition-local
      `public mode` / `private mode` reuse `VisibleItem`; mode bodies reuse
      `TypeExpression`; type parameters are preserved in raw pattern order;
      `sethood` consumes the required general justification. Semantic radix
      validation, sethood proof obligations, dependent-mode checks, and legacy
      `means` mode bodies remain outside the parser. Parser unit tests, active
      parse-only pass/fail corpus fixtures, readable constructor-name mode
      coverage, and traceability metadata cover Chapter 7 mode definitions.

27. **`redefine`, `synonym`, and `antonym`.** [x]
    - Redefinition and notation-aliasing forms across the definition kinds of
      tasks 23-26.
    - Deps: 24, 25, 26, `mizar-syntax` task 15 / S-015. Spec:
      [06.attributes.md](../../../spec/en/06.attributes.md),
      [07.modes.md](../../../spec/en/07.modes.md),
      [09.predicates.md](../../../spec/en/09.predicates.md),
      [10.functors.md](../../../spec/en/10.functors.md),
      [11.symbol_management.md](../../../spec/en/11.symbol_management.md).
    - Result: implemented `AttributeRedefinition`, `PredicateRedefinition`,
      `FunctorRedefinition`, nested `CoherenceCondition`, `NotationAlias`,
      and raw `NotationPattern` parsing. Definition-local `public` / `private`
      redefinitions and aliases reuse `VisibleItem`. `redefine mode` remains a
      placeholder/recovery boundary because the canonical grammar does not
      define a mode redefinition. Alias branch classification remains
      resolver-owned. Parser unit tests, active parse-only pass/fail corpus
      fixtures, visibility coverage, redefinition recovery, unsupported-mode
      fallback preservation, and traceability metadata cover the task-27
      surface.

28. **Property clauses.** [x]
    - Property clauses across definition kinds (`commutativity`,
      `idempotence`, `involutiveness`, `projectivity`, `reflexivity`,
      `irreflexivity`, `symmetry`, `asymmetry`, `connectedness`,
      `transitivity`, `sethood`, …) with justifications.
    - Deps: 27, `mizar-syntax` task 15 / S-015. Spec: [06.attributes.md](../../../spec/en/06.attributes.md),
      [07.modes.md](../../../spec/en/07.modes.md),
      [09.predicates.md](../../../spec/en/09.predicates.md),
      [10.functors.md](../../../spec/en/10.functors.md).
    - Result: implemented `PropertyClause` parsing for the canonical predicate
      property keywords (`symmetry`, `asymmetry`, `connectedness`,
      `reflexivity`, `irreflexivity`), functor property keywords
      (`commutativity`, `idempotence`, `involutiveness`, `projectivity`), and
      standalone `sethood` property items. Mode-attached `sethood` immediately
      following a `mode` definition remains task-26 `ModeProperty`. The TODO
      wording's `transitivity` entry is a design drift against the canonical
      property productions and remains unimplemented. Parser unit tests, active
      parse-only pass/fail corpus fixtures, recovery coverage, and
      traceability metadata cover the task-28 surface.

29. **Structures.** [x]
    - `struct` definitions: fields, inheritance/`extends`, selector
      declarations.
    - Deps: 28, `mizar-syntax` task 15 / S-015. Spec:
      [05.structures.md](../../../spec/en/05.structures.md).
    - Result: implemented `StructureDefinition`, raw `StructurePattern`,
      `StructureField`, `StructureProperty`, `InheritanceDefinition`,
      `InheritanceTarget`, `FieldRedefinition`, and `PropertyRedefinition`
      parsing inside definition blocks. Structure names are constrained to
      ordinary identifiers or readable hyphenated constructor names; selectors
      remain identifiers. Definition-local `public struct` /
      `private struct` and `public inherit` / `private inherit` reuse
      `VisibleItem`. The parser preserves structure parameters, field
      initializers, shorthand inheritance, explicit `where ... end`
      inheritance, `extends set`, optional type narrowing, and optional
      coherence proofs while leaving selector facts, parent coverage,
      narrowing validity, constructor semantics, and proof obligations outside
      the parse phase. Parser unit tests, active parse-only pass/fail corpus
      fixtures, recovery coverage, frontend scope-skeleton nested-block
      follow-through, and traceability metadata cover the task-29 surface.

30. **Registrations and clusters.** [x]
    - `registration … end` blocks, existential/conditional/functorial cluster
      forms, `reduce`, and their correctness conditions.
    - Deps: 29, `mizar-syntax` task 15 / S-015. Spec:
      [17.clusters_and_registrations.md](../../../spec/en/17.clusters_and_registrations.md).
    - Result: implemented `RegistrationBlockItem`, `RegistrationParameter`,
      `ExistentialRegistration`, `ConditionalRegistration`,
      `FunctorialRegistration`, and `ReductionRegistration` parsing. Top-level
      `registration ... end;` blocks own registration-local `let` parameters,
      cluster registrations, reductions, and missing-end recovery.
      Definition-local `public` / `private` cluster and reduction items reuse
      `VisibleItem`. The parser preserves registration adjectives without
      semantic cluster facts, accepts only syntactically unambiguous
      application/operator/bracket-functor functorial payloads, leaves nullary
      functorial ambiguity deferred, and keeps correctness conditions as
      syntax-level citation/proof obligations. Parser unit tests, active
      parse-only pass/fail corpus fixtures, frontend scope-skeleton
      registration block support, recovery coverage, and traceability metadata
      cover the task-30 surface.

31. **Templates.** [x]
    - Template parameters, bracket-form type arguments and parameter prefixes
      extending the task-8 productions, `nest` forms.
    - Promote the review-audit seed cases
      `tests/miz/pass/parser/pass_parser_template_arguments_001.*` and
      `tests/miz/fail/parser/fail_parser_template_arguments_chained_iff_001.*`
      from traceability metadata into runner-executed parse-only coverage.
    - Result: implemented `TemplateParameter`, `TemplateLoci` /
      `TemplateLocus`, and `TemplateArguments` / `TemplateArgument` surfaces
      with parser-visible predicate/functor/reference/template-functor
      arguments, template-shaped definition-block classification, radix-only
      `qua` argument recovery, active parse-only seed coverage, and `nest`
      traceability through the existing computation-option parser.
    - Deps: 30, `mizar-syntax` task 16 / S-016. Spec:
      [18.templates.md](../../../spec/en/18.templates.md).

32. **Algorithm blocks, assignments, declarations, and claims.** [x]
    - `algorithm` block shape, assignment statements, `var`/`const`
      declarations, `ghost var`/`ghost const`, ghost assignments, `snapshot`,
      top-level `claim` blocks, and `return` statements with optional
      justifications.
    - Result: `AlgorithmDefinition`, `AlgorithmParameters`, `AlgorithmBody`,
      `AlgorithmStatementList`, `VariableDeclaration`, `VariableBinding`,
      `AssignmentStatement`, `Lvalue`, `SnapshotStatement`, `ReturnStatement`,
      and `ClaimBlockItem` surfaces are implemented with active pass/fail
      parse-only coverage and frontend scope-skeleton support for algorithm
      bodies and ghost assignments.
    - Deps: 31, `mizar-syntax` task 16 / S-016. Spec:
      [20.algorithm_and_verification.md](../../../spec/en/20.algorithm_and_verification.md).

33. **Algorithm control flow.** [x]
    - `while ... do`, range `for ... = ... (to|downto) ... [step ...]`,
      `if`/`else`, `match`, `for ... in ... [processed ...]`,
      `otherwise`/`exhaustive` match endings, `break`/`continue`.
    - Result: `IfStatement`, `WhileStatement`, `ForRangeStatement`,
      `ForCollectionStatement`, `MatchStatement`, `MatchCase`, `MatchEnding`,
      `BreakStatement`, and `ContinueStatement` surfaces are implemented with
      parser-unit coverage for else-if chaining and recovery. Active
      pass/fail parse-only coverage exercises ordinary if/else, while,
      `to` / `downto` range loops with optional `step`, collection loops with
      and without `processed`, multiple match cases, `otherwise` and
      `exhaustive` endings with and without justification, and jump statements.
      Concrete loop verification clauses are covered by task 34.
    - Deps: 32, `mizar-syntax` task 16 / S-016. Spec:
      [20.algorithm_and_verification.md](../../../spec/en/20.algorithm_and_verification.md).

34. **Algorithm verification clauses.** [x]
    - Header and loop verification clauses: `requires`/`ensures`,
      `decreasing`, `terminating`, `invariant`, `assert`, and syntax-level
      justifications on loop clauses and assertions.
    - Result: `AlgorithmTerminationClause`, `AlgorithmRequiresClause`,
      `AlgorithmEnsuresClause`, `AlgorithmDecreasingClause`,
      `LoopInvariantClause`, `LoopDecreasingClause`, `AssertStatement`, and
      `TermList` surfaces are implemented. Active pass/fail parse-only
      coverage exercises terminating visible algorithms, header contracts,
      while/range/collection loop clauses, assertions, duplicate/out-of-order
      header recovery, forbidden `for decreasing`, misplaced loop clauses, and
      empty/dangling decreasing term lists.
    - Deps: 33, `mizar-syntax` task 16 / S-016. Spec:
      [20.algorithm_and_verification.md](../../../spec/en/20.algorithm_and_verification.md).

35. **Annotations.** [x]
    - Statement-level annotations, `@[...]` library annotations, and
      string-literal annotation arguments (the string-required positions are
      already covered by the frontend lexing plan).
    - Result: parser task 35 accepts parser-facing `@identifier` annotation
      markers, represents library/fixed/generic annotation forms as concrete
      syntax nodes, keeps standalone `@show_type` / `@eval` as diagnostic
      annotation nodes, attaches annotation wrappers at module, definition,
      registration, proof/algorithm, and claim theorem positions, and covers
      malformed annotation recovery in active parse-only fixtures.
    - Deps: 34, `mizar-syntax` task 16 / S-016. Spec:
      [21.source_code_annotation_and_atp.md](../../../spec/en/21.source_code_annotation_and_atp.md).

36. **Predicate redefinition label repair.** [x]
    - Bring parser task 27 back into sync with the corrected Chapter 9 and
      Appendix A production `redefine pred label: pred_pattern ...`: consume the
      required label and colon before `PredicatePattern`, emit the label child
      before the pattern with `MissingTerm` recovery for omitted labels, update
      pass/fail corpus cases and parser unit tests, and synchronize parser
      grammar/recovery plus mizar-syntax AST documentation.
    - Result: implemented with `mizar-syntax` task 22. The parser consumes and
      emits the required predicate redefinition label slot before
      `PredicatePattern`, inserts `MissingTerm` for omitted labels, updates
      unit and active parse-only corpus coverage, and synchronizes grammar plus
      syntax AST documentation with the labeled contract.
    - Deps: 27. Spec: [09.predicates.md](../../../spec/en/09.predicates.md),
      [appendix_a.grammar_summary.md](../../../spec/en/appendix_a.grammar_summary.md).

### Hardening and cross-cutting follow-ups

37. **Recovery consolidation and fail-corpus expansion.** [x]
    - Audit recovery behavior across all categories: skipped-token nodes,
      unmatched delimiters, malformed annotations; close gaps where a category
      still aborts instead of synchronizing. Expand the fail corpus toward the
      recommended pass/fail mix.
    - Result: audited the implemented recovery surface through task 36,
      classified stale recovery-status prose as `design_drift`, and closed the
      malformed-annotation host synchronization `source_drift` where an
      unmatched top-level `@[` prefix could fall through to unexpected
      top-level recovery instead of preserving the following theorem host.
      Added parser unit coverage for the recovered AST shape, active fail
      corpus case `fail_parser_recovery_consolidation_001`, and traceability
      entry `spec.en.syntax.parser_recovery.annotation_sync`; synchronized
      this TODO and [recovery.md](./recovery.md) in English and Japanese.
    - Deps: 35. Spec: [recovery.md](./recovery.md),
      [architecture/en/20.test_strategy.md](../../architecture/en/20.test_strategy.md).

38. **`SurfaceAst` snapshot baselines.** [x]
    - Add deterministic snapshot baselines under `tests/snapshots/` for
      representative corpus cases, using the `mizar-syntax` rendering (its
      task 3); wire snapshot comparison into the corpus runner.
    - Result: added transitional parse-only `snapshots =
      "snapshots/parser/<id>.surface_ast.snap"` sidecar support in
      `mizar-test`, byte-for-byte comparison of `SurfaceAst::snapshot_text()`
      after diagnostics match, harness failures for missing/unreadable/mismatched
      baselines or snapshot requests without an AST, active pass/fail parser
      baselines for the minimal token stream and unexpected top-level recovery
      cases, and traceability entry `spec.en.testing.surface_ast_snapshots`.
      The general `[[snapshots]]` hash registry and update mode remain future
      `mizar-test` work.
    - Deps: 3, 35, `mizar-syntax` task 3. Spec:
      [../../mizar-test/en/snapshot.md](../../mizar-test/en/snapshot.md).

39. **Determinism property tests.** [x]
    - Crate-level coverage that identical token streams produce identical
      `SurfaceAst` node orders, ranges, and diagnostic orders, mirroring the
      frontend determinism suite.
    - Result: added public-API integration coverage in
      `crates/mizar-parser/tests/determinism.rs` for repeated parses of
      identical module-recovery, Pratt operator, and malformed multi-diagnostic
      token streams. The tests compare `SurfaceAst::snapshot_text()`, token node
      indices/text/ranges, expression-root identity, and the full
      `SyntaxDiagnostic` sequence across repeated parser invocations.
    - Deps: 35. Spec:
      [architecture/en/20.test_strategy.md](../../architecture/en/20.test_strategy.md).

40. **Parser fuzz target.** [x]
    - Add a workspace fuzz target driving tokenization plus parsing over
      arbitrary UTF-8, asserting no panics and recoverable-diagnostics-only
      completion. The `mizar-frontend` task 29 real-parser fuzz follow-up has
      landed the frontend-owned target; this task tracks the parser-owned
      counterpart.
    - Result: added `fuzz/fuzz_targets/parser_valid_utf8.rs` as the
      `parser_valid_utf8` fuzz binary. The target drives arbitrary valid UTF-8
      through source loading, preprocessing, active lexical-environment
      recovery, parser-plan tokenization, `MizarParserSeam`, parser diagnostics,
      and recovered `SurfaceAst` traversal. It validates every produced
      diagnostic and AST token range through the frontend `SpanBridge` and
      renders `SurfaceAst::snapshot_text()` when an AST is present so parser
      tree traversal stays covered. No parser public API or grammar output
      semantics changed.
    - Deps: 37. Spec: [recovery.md](./recovery.md),
      [../../mizar-frontend/en/todo.md](../../mizar-frontend/en/todo.md) task 29.

41. **Frontend passthrough follow-through.** [x]
    - Grammar growth past the current mizar-frontend task-28 parser-recovery
      surface opens a new `mizar-frontend` follow-up:
      keep frontend recovery-marker passthrough, diagnostic merge order, and
      `SurfaceAstCacheKey` invalidation coverage in step with each grammar
      task.
    - Result: audited the paired `mizar-frontend` surface after task 37
      recovery consolidation and task 40 fuzz hardening. No new frontend source
      task is required: `mizar-frontend` task 28 already covers recovery-node
      passthrough, syntax-diagnostic merge ordering, and
      `MIZAR_PARSER_CACHE_KEY_VERSION` invalidation for the current parser
      output semantics; task 29 and parser task 40 cover the real-parser
      frontend and parser-owned fuzz targets. Future parser output semantics
      changes must still open a bounded frontend follow-up for passthrough,
      merge-order, fuzz, and cache-key effects.
    - Deps: starts with 5, completes with 37. Spec:
      [../../mizar-frontend/en/todo.md](../../mizar-frontend/en/todo.md).

42. **Parser module-boundary refactor.** [x]
    - Split the oversized `crates/mizar-parser/src/module.rs` implementation
      into private responsibility modules without changing parse behavior,
      public crate-root APIs, syntax-event output, diagnostics, corpus
      expectations, or snapshot renderings. Candidate boundaries are
      top-level/module items, definitions/registrations, statements/proofs,
      terms/formulas/patterns, algorithms/annotations, and focused test
      helpers; choose the final split from the current code shape and record it
      in this TODO when complete.
    - Keep all new modules semantic-free and parser-owned: no resolver state,
      no `mizar-syntax` raw rowan traversal, no new public grammar API, and no
      behavior-motivated cleanup mixed into the move. Any helper extracted for
      later reuse must remain private unless a separate spec task exposes it.
    - Tests: parser unit tests and active parse-only corpus stay byte-stable;
      no `.expect.toml` changes except path-only test-name updates if the
      harness requires them; `cargo fmt --check` and parser/syntax Clippy stay
      green.
    - Result: split the annotation parser implementation into private
      `crates/mizar-parser/src/module/annotations.rs` and moved the large
      module grammar test/helper surface into private
      `crates/mizar-parser/src/module/tests.rs`. The crate-root API,
      parser-owned grammar semantics, syntax-event output, diagnostics, active
      parse-only corpus expectations, and snapshot rendering are unchanged.
      The remaining `module.rs` implementation keeps the main grammar dispatch
      and shared helpers until future behavior-preserving slices have an
      equally clear ownership boundary.
    - Deps: 36, 37, 39. Spec: [grammar.md](./grammar.md),
      [recovery.md](./recovery.md), this TODO.

43. **Source/spec correspondence audit and reserved-word coverage.** [x]
    - Trace every public API and promised behavior in [grammar.md](./grammar.md),
      [pratt.md](./pratt.md), and [recovery.md](./recovery.md) to
      implementation and tests; record gaps as follow-up tasks.
    - Verify that every reserved word of
      [§A.2.4](../../../spec/en/appendix_a.grammar_summary.md) is consumed by
      at least one parser corpus test (or is explicitly recorded as
      a parser-deferred gap or a future-reserved word with no grammar position
      yet), so silently unimplemented keywords are detected mechanically.
    - Result: [source_spec_audit.md](./source_spec_audit.md) records the public
      API and promised-behavior trace to source, parser unit tests, active
      parse-only corpus cases, and traceability metadata. No blocking
      non-deferred `spec_gap`, `boundary_violation`, or
      `repo_metadata_conflict` was found. `crates/mizar-test/tests/metadata.rs`
      now mechanically checks that every Appendix A reserved word appears as a
      frontend `ReservedWord` token in active parser `.miz` corpus sources
      unless it is explicitly parser-deferred. Concrete operator declarations
      and their reserved-word corpus coverage are recorded as deferred task 46
      because the words have grammar positions but no concrete parser/corpus
      implementation yet; `transitivity` remains future-reserved for parser
      purposes because the canonical implemented property productions do not
      give it a parser grammar position.
    - Deps: 37, 42. Spec: all module specs and this TODO.

44. **Bilingual documentation sync audit.** [x]
    - Compare each English canonical document under
      `doc/design/mizar-parser/en/` with its Japanese companion and
      synchronize API lists, statuses, terminology, links, and behavior
      promises.
    - Result:
      [bilingual_documentation_synchronization.md](./bilingual_documentation_synchronization.md)
      records the paired audit for `README.md`, `grammar.md`, `pratt.md`,
      `recovery.md`, `source_spec_audit.md`, this audit, and `todo.md`. No
      remaining bilingual API, status, terminology, link, or behavior-promise
      drift was found. The only closed finding was documentation
      `design_drift`: parser status/index text still treated task 44 as
      pending, parser audit lists did not include the bilingual audit, and task
      43 had duplicate wording in this TODO. Task 45 is completed by the audit
      below; task 46 remains deferred.
    - Deps: 43. Spec: repository documentation policy.

45. **Public enum forward-compatibility policy.** [x]
    - Revisit the initial public-enum gate after task 35 and decide
      `#[non_exhaustive]` versus deliberate exhaustiveness for any later public
      enums added by grammar growth, aligned with the `mizar-frontend` task-25
      procedure and the `mizar-syntax` task-17 final audit.
    - Result: the final task-45 audit found exactly four public parser enums in
      `crates/mizar-parser/src/lib.rs`: `ParserTokenKind`,
      `OperatorFixity`, `OperatorAssociativity`, and
      `StringRequiredContext`. The existing policy remains the final policy:
      `ParserTokenKind` and `StringRequiredContext` are `#[non_exhaustive]`
      for downstream crates, while `OperatorFixity` and
      `OperatorAssociativity` are deliberate exhaustive exceptions for the
      current closed operator model. `crates/mizar-parser/tests/lint_policy.rs`
      guards the complete classification with
      `public_forward_compatible_enums_are_marked_non_exhaustive`,
      `public_enum_exhaustiveness_exceptions_are_documented`, and
      `every_public_enum_has_a_forward_compatibility_decision`. No Rust source
      change was required. The remaining parser TODOs are deferred tasks 46
      and 47.
    - Deps: 35, 42. Spec: all module specs.

46. **Concrete operator declarations and operator reserved-word corpus.** [x]
    - Complete. The task-43 follow-up adds concrete source-level parsing
      for `operator_decl` (`infix_operator`, `prefix_operator`,
      `postfix_operator`) plus active parser corpus coverage for those reserved
      words and the infix associativity words `left`, `right`, and `none`.
      The completed frontend Task 20 position-sensitive lexing plan and local
      operator metadata handoff satisfy the named trigger. The parser now emits
      append-only `OperatorDeclaration` syntax nodes for the three exact
      canonical forms, including annotation, visibility, definition-local
      placement, and local recovery, without mutating Pratt metadata.
    - One new active pass/fail pair and exact trace row cover all declaration
      keywords, `left`/`right`/`none`, malformed slots/delimiters, and
      following-item preservation. Existing `.miz` and expectation files are
      unchanged. Active-functor validation, overload meaning, activation, and
      precedence semantics remain outside parser credit.
    - Deps: 43 and completed frontend Task 20 string-required operator-declaration
      context. Spec: [grammar.md](./grammar.md), [pratt.md](./pratt.md),
      [source_spec_audit.md](./source_spec_audit.md).

47. **`reconsider` justification parser alignment.** [x]
    - Complete. The parser now implements the canonical omitted, explicit
      `by`, and proof-block `reconsider_tail` forms without changing semantic
      intent. The omitted form has no justification child or parser diagnostic;
      the proof form reuses `ProofBlock` and `MissingEnd` recovery while the
      enclosing statement owns the final semicolon. `consider` remains a
      mandatory-simple host.
    - One new active parse-only pass fixture covers the omitted/proof forms,
      the obsolete omitted-tail diagnostic was removed from the existing mixed
      recovery expectation without editing its `.miz`, and exactly the two
      Task-47 trace rows are covered. The prior `source_drift`,
      `test_expectation_drift`, `test_gap`, and paired-doc `design_drift` are
      closed for this slice.
    - Deps: completed `mizar-checker` task 44; no remaining external gate.
      Spec: [grammar.md](./grammar.md),
      [doc/spec/en/04.variables_and_constants.md](../../../spec/en/04.variables_and_constants.md),
      [doc/spec/en/08.type_inference.md](../../../spec/en/08.type_inference.md),
      [doc/spec/en/15.statements.md](../../../spec/en/15.statements.md),
      [doc/spec/en/appendix_a.grammar_summary.md](../../../spec/en/appendix_a.grammar_summary.md).

48. **Property-implementation grammar and parse-only corpus.** [x]
    - Implements only the canonical top-level Chapter 7 `property_impl`
      declaration: `let M be mode_application;`, `property M.name means`
      formula definiens plus mandatory `existence`/`uniqueness` and optional
      `coherence`, or `property M.name equals` term definiens plus optional
      `coherence`, followed by `end;`. Preserve ordered source nodes, recovery,
      and typed syntax accessors without resolving modes/properties or checking
      overlap/coherence semantics.
    - Adds spec-derived parse-only pass/fail coverage for means/equals forms,
      case/otherwise definiens, mandatory correctness blocks, optional
      coherence, malformed owner/property dots, and recovery boundaries. Update
      the exact parser trace row is covered by the two Task-48 sidecars. The
      Task-39 semantic seed remains inactive.
    - Deps: none on Task 47; both are independently authorized Step-5/Task-49
      prerequisites. Spec: Chapter 7 sections 7.4.1 and 7.8.2; deferred trace
      `spec.en.07.modes.property_implementation.parser`.
    - Forbidden: checker payload extraction, property overlap/coherence
      decisions, proof acceptance, advanced-semantics runner activation,
      existing expectation rebaseline, or broader definition grammar cleanup.
    - Result: `PropertyImplementation` is a dedicated top-level syntax node;
      its parameter reuses `DefinitionParameter -> TypeHead -> QualifiedSymbol
      + TypeArguments`, and recovery preserves the real outer `end;` and a
      following declaration across malformed/nested tails. Parser unit tests
      are 221, parse-only is 99/99, and the prior `source_drift`, `test_gap`,
      paired `design_drift`, and two internal `test_expectation_drift` cases
      are closed without changing existing `.miz` files or semantic intent.

## Post-Task-46 Parser Crate Closeout

`PARSER-CRATE-POST-TASK46-CLOSEOUT` is the documentation-only closeout for the
implemented Tasks 1-48 milestone. P-043-01/P-046 is closed, every protocol hard
gate passes, and [crate_exit_report.md](./crate_exit_report.md) is the canonical
current report; its fresh independent read-only score is 99/100. P-265-47D
remains a separate nonblocking human-owned `spec_gap`. The independently
classified overbroad frontend string-position heuristic remains an external
frontend `source_drift` / `source_undocumented_behavior` with unit
`test_expectation_drift` and receives no parser credit.

No nonempty successor parser task is authorized. This closeout does not close
global Step 5, infer Task 49, or promote Steps 6/7. It changes no specification,
source, test, expectation, trace row, coverage mapping, owner, or deferred
rationale, so `doc/design/spec_coverage_audit.md` remains unchanged.

## Recommended Verification

Run after each task:

```text
cargo test -p mizar-parser
cargo test -p mizar-syntax
cargo fmt --check
cargo clippy -p mizar-parser --all-targets --all-features -- -D warnings
cargo clippy -p mizar-syntax --all-targets --all-features -- -D warnings
```

For every grammar task after the parse-only runner lands, also run the crate
that owns the parse-only corpus runner selected in task 3 and validate
`mizar-test` expectations/discovery. If the default frontend-seam runner is
selected, that means:

```text
cargo test -p mizar-frontend
cargo test -p mizar-test
```

Check the task off here once tests pass.

## Notes

- Parsing stays semantic-free: no name resolution, no type inference, no
  overload selection, no proof obligations. Dot roles are resolved only as
  far as syntax allows; the resolver finishes the job.
- The parser consumes frontend-adapted tokens only; it never re-lexes source
  text and never receives arbitrary lexer or resolver state.
- The parser emits syntax through `mizar-syntax` builder/event APIs. Grammar
  code should not depend on custom arena indices or raw rowan layout.
- `salsa` is a later query/cache layer concern. Preserve deterministic,
  side-effect-free parsing so `ParseRequest -> ParseOutput` can become a query
  without rewriting grammar tasks.
- Grammar growth after the current mizar-frontend task-28 parser-recovery
  surface should open a new `mizar-frontend` follow-up for fuzz coverage,
  recovery-marker passthrough, diagnostic merge ordering, and
  `SurfaceAstCacheKey` invalidation.
- Spec EBNF brush-up is part of each grammar task, not a separate workstream;
  the production inventory transcribed into [grammar.md](./grammar.md) is each
  task's bounded contract, and fixes land in the owning chapter and appendix
  A, English and Japanese together.

## Independently Authorized Lower-Stage Prerequisite

- **`PARSER-RECOVERY-B1B1P-P1`: preserve fallback child ownership.** [x]
  - This identifier is a bounded Checker-B1B1P prerequisite, not the
    previously unpromoted parser Task 49.
  - Freeze and then correct only the nine imported-postfix recovery panics
    recorded in [00.crate_plan.md](./00.crate_plan.md): all seven byte
    positions of `theorem` and the theorem/conclusion equality bytes.
  - Keep the five `proof`-byte unmatched-`end` `ast = None` cases excluded;
    preserve the strict syntax-builder invariant, existing diagnostics,
    public APIs, grammar, semantics, corpus, expectations, and trace status.
  - Documentation and implementation are separate logical tasks and commits.
    After both complete, return to Checker `258B3M2B2B1B1P`; do not infer a
    successor grammar task.
  - Implemented with parse-local non-root child tracking, claimed-child
    fallback filtering, and a contiguous-claimed-prefix theorem boundary.
    Exact nine-case parser/frontend matrices, five excluded controls, the
    unchanged valid-source control, and later-boundary assertions pass.

## Independently Authorized Template Type-Head Prerequisite

- **`PARSER-TEMPLATE-TYPEHEAD-277P1`.** [x]
  - The [central contract](../../task_contracts/en/PARSER-TEMPLATE-TYPEHEAD-277P1.md)
    freezes the required-generator `Identifier` fallback only inside
    template-shaped definitions; no generic/speculative type parsing,
    binding/resolution, or semantic acceptance is authorized.
  - Preserve the immutable inactive Fraenkel seed and all corpus/trace/coverage
    state. Add the exact three parser tests and one frontend v3-cache replay
    test only.
  - This is not Task 49 and does not make Checker Task 277B ready; its resolver
    declaration/use-identity prerequisite remains separate.
  - Implemented in the exact three parser Rust paths with all three focused
    tests passing. Source/docs and bilingual/boundary re-reviews report no
    findings and the coverage-audit no-op is confirmed. Independent
    final-quality review reports no findings; all nine hard gates pass with no
    cap and a 99/100 score. Exact staging/cached review and implementation commit
    `745c67148df78df84e1274de513aa102ed56223a` are complete. Immediately after
    that implementation commit, the read-only post-implementation checkpoint
    observed `HEAD=745c67148df78df84e1274de513aa102ed56223a`, a clean worktree,
    `origin/main...HEAD=0/4`, and unchanged protected
    `stash@{0}=f65cf4a13752ec380710814a9ac6392ccb9d75d4`. This is historical
    evidence, not a current-HEAD claim after the documentation-closure commit.
    The implementation task is closed.

## AST specification implementation follow-up

- [x] [AST-COMPUTATION-CONTEXTUAL-INPUTS](../../task_contracts/en/AST-COMPUTATION-CONTEXTUAL-INPUTS.md) — explicit contextual computation-input syntax and direct thesis placement.

- [~] [AST-PARSE](../../task_contracts/en/AST-PARSE.md) — expr types complete; Binder-root increment complete, remaining hosts/patterns/contextual inputs open; lexical/match retirement implemented.

## Performance follow-up

- [Performance roadmap](../../performance_optimization_roadmap.md): PERF-E02. Pending owner-contract freeze and dependency readiness; no completion credit.

## Conditional definiens specification follow-up

- [ ] [DEF-OTHERWISE-REQUIRED](../../task_contracts/en/DEF-OTHERWISE-REQUIRED.md) — Preserve missing-fallback diagnostics and v31 invalidation (18A-020). See [M-DEF](../../todo.md#ready-order) for residual semantic obligations.
