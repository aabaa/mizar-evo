# mizar-parser: Grammar

## Predicate argument parentheses

Ordinary predicate segments preserve optional argument-list delimiters as direct
`(` / `)` token children; their enclosed `TermExpression` children keep source
order and ranges. No syntax kind is added. Classification follows
[§14.2](../../../spec/en/14.formulas.md#142-atomic-formulas), including existing
term/formula priority and deterministic chain boundaries.

For the existing grouped postfix-functor loci required by that priority,
`PostfixExpression` may own `(`, two or more comma-separated `TermExpression`
children, `)`, and the postfix operator token in source order. Unary postfix
nodes retain `[base, operator_token]`. Grouped loci are arguments to the postfix
pattern, not a tuple or a prefix functor application. This surface extension
does not activate an unsupported checker functor route.

## Task 46: Concrete Operator Declarations

Task 46 implements the canonical notation branch at annotated, optionally
visible top-level positions and at definition-local notation positions:

```ebnf
operator_decl          ::= infix_operator_decl
                         | prefix_operator_decl
                         | postfix_operator_decl ;
infix_operator_decl    ::= "infix_operator" "(" string_literal ","
                           ( "left" | "right" | "none" ) ","
                           nat_literal ")" ";" ;
prefix_operator_decl   ::= "prefix_operator" "(" string_literal ","
                           nat_literal ")" ";" ;
postfix_operator_decl  ::= "postfix_operator" "(" string_literal ","
                           nat_literal ")" ";" ;
```

`OperatorDeclaration` owns the declaration keyword, slots, punctuation, and
terminator. Contextual ownership follows the existing wrapper policy: an
unwrapped annotated top-level declaration retains its annotation prefix on the
declaration node; visible top-level declarations use `VisibleItem` for the
annotation/visibility wrapper; definition-local annotations use
`AnnotatedDefinitionContent`, and definition-local visibility uses
`VisibleItem`. Parsing is syntax-only: it neither resolves the spelling nor
validates activation, overload meaning, or the semantic 0-255 precedence
range, and it does not update Pratt metadata. Raw syntax kind 193 is
append-only; prior raw discriminants remain unchanged.

Status: module skeleton, top-level dispatch, concrete import
items, export items, visibility wrappers, reserve-hosted type expressions,
task-15 term surfaces including set comprehensions, task-14 formula surfaces,
S-013 statement nodes, task-22 theorem/proof items, and the task-23 through
task-30 definition-block / attribute / predicate / functor / mode /
redefinition / notation-alias / property / structure / registration increments,
task-31 template surfaces, task-32 basic algorithm/claim surfaces, task-33
algorithm control-flow surfaces, task-34 algorithm verification clauses, and
task-35 annotation surfaces, Task-48 property implementations, and Task-46
operator declarations are implemented; package-oriented item grammars remain
outside current authority.

## Purpose

This module defines parser entry points and the module/item grammar for Mizar Evo.

## Responsibilities

- consume parser-facing token transfer objects and produce `mizar-syntax::SurfaceAst`;
- parse modules, imports, definitions, registrations, statements, proofs, algorithms, annotations, terms, and formulas;
- keep parsing semantic-free: no name resolution, type inference, overload selection, or proof-obligation generation.

Parser output must preserve source-shaped syntax sufficient for later `ObligationAnchor` construction, but the parser must not compute owner origin ids, `ObligationAnchor`, `DependencySlice`, proof obligations, overload root selection, type inference, or cluster facts. Matching parser node order, `SourceRange`, or `VcId` must not be treated as proof-reuse authority.

Current behavior:

- the crate-root public API (`parse`, `ParseRequest`, `ParserToken`,
  `ParseOutput`, and related transfer enums/entries) remains reachable at the
  original `mizar_parser::...` paths;
- `grammar` owns the current parser orchestration and syntax-event sink handoff,
  while Pratt expression parsing and recovery policy live in sibling
  implementation modules until later tasks grow the full grammar;
- grammar code emits tokens, ordinary nodes, and recovery nodes through the
  private syntax-event sink and documented `mizar-syntax` builder/accessor API,
  not by depending on rowan storage layout or dense arena indices.
- top-level `reserve` items are concrete enough to host syntax-only
  `TypeExpression` trees with attribute chains, generic type heads,
  `of`/`over` `TermExpression` arguments, bracket nested type arguments, and
  bracket `qua_arg` entries parsed as `TermExpression` / `QuaExpression`
  surfaces. Task 12 extends those term arguments with active-lexicon
  prefix/postfix/infix operator expressions before `qua`. Other non-module
  item grammars remain placeholders.

## Task 4: Shared Paths

Production inventory:

```ebnf
module_path       ::= [ relative_prefix ] module_identifier
                      { "." module_identifier } ;
relative_prefix   ::= "." | ".." ;
module_identifier ::= identifier ;

namespace_path    ::= identifier { "." identifier } ;

qualified_symbol            ::= { namespace_segment "." } user_symbol ;
qualified_constructor_name  ::= { namespace_segment "." } constructor_name ;
namespace_segment           ::= identifier ;
```

`module_path` is the import/export path shape from Chapter 12. It is the only
shared path helper that accepts `relative_prefix`; `namespace_path` is reserved
for citation/reference prefixes and must not accept relative import prefixes.
`qualified_symbol` ends in a parser-facing `user_symbol` token supplied by the
active lexicon for functor and predicate notation. Type heads and attribute
references use `qualified_constructor_name`, whose final component is an
ordinary identifier or readable hyphenated constructor name.

Parser task 4 provides shared helper methods and unit coverage only. It does
not introduce a standalone corpus position because these path forms become
frontend-reachable through later consuming grammar tasks: import items (task 6),
type heads (task 8), terms/formulas, and citations (task 17). The helper emits
`mizar-syntax` task-S-009 path nodes through the syntax-event sink and preserves
dot separators syntactically. It performs no module resolution, namespace
shadowing, symbol identity assignment, citation lookup, or validity checking.

## Task 5: Module Skeleton And Top-Level Dispatch

Production inventory:

```ebnf
compilation_unit   ::= import_prelude export_prelude { annotated_declaration } ;
import_prelude     ::= { import_stmt } ;
export_prelude     ::= { export_stmt } ;
declaration        ::= definition_block
                     | reserve_decl
                     | registration_block
                     | [ visibility ] theorem_item
                     | [ visibility ] notation_decl ;
visibility         ::= "private" | "public" ;
theorem_status     ::= "draft" | "open" | "assumed" ;
theorem_role       ::= "theorem" | "lemma" ;
notation_decl      ::= operator_decl | synonym_def | antonym_def ;
```

Task 5 builds the stable surface skeleton that later item parsers replace with
concrete nodes. The parser emits a `CompilationUnit` node with one `ItemList`
child. The `ItemList` contains source-ordered concrete item nodes,
`PlaceholderItem` nodes for not-yet-concrete recognized top-level starts, and
`SkippedToken` recovery nodes for skipped top-level input. Recognized starts
are `import`, `export`, `definition`,
`reserve`, `registration`, `theorem`, `lemma`, theorem-status prefixes
`draft` / `open` / `assumed`, visibility prefixes `private` / `public`,
and notation starts `infix_operator`, `prefix_operator`, `postfix_operator`,
`synonym`, and `antonym`. After task 6, `import` is a concrete item only while
the import prelude is still open; later `import` tokens are recovered as
misplaced top-level input.

Consecutive annotation prefixes beginning with `@[` or `@identifier` are
parser-visible after task 35. Eligible represented declaration and top-level
block starts, ordinary statement, algorithm-statement, definition-content,
and registration-content item starts own concrete `Annotation` /
`LibraryAnnotation` children instead of placeholder-only prefix tokens.
Import/export prelude items remain outside `annotated_declaration` and do not
accept annotation prefixes.
Malformed annotation argument, option, and delimiter surfaces recover with
`MalformedAnnotation` while preserving the following eligible item when
possible. Semicolon-style placeholders scan through nested `proof ... end` and
contextual algorithm/proof blocks, so semicolons inside a proof body do not
split a theorem or lemma item. Contextual formula keywords such as
expression-level `if` and `otherwise` do not affect placeholder block depth.

This task does not parse theorem formulas, visibility semantics, item validity,
or symbol identities. After task 7, `export` and visibility prefixes are
concrete syntax wrappers; non-module declarations remain placeholder items
until their owning grammar tasks land. Token streams that
contain no recognizable top-level item start keep the task-3 compatibility
behavior for the module skeleton: tokens are preserved and the item list is
empty. Such streams remain diagnostic-free only when the earlier recovery pass
also has no findings, as in the legacy minimal token-stream corpus case.
Synthetic block-recovery streams whose first recognized item keyword is nested
under an earlier recovery block opener also keep this compatibility behavior;
ordinary malformed prefixes such as a stray reserved word before a theorem item
still produce `UnexpectedTopLevelToken` recovery.

## Task 6: Import Items

Production inventory:

```ebnf
import_stmt          ::= "import" module_alias_decl
                         { "," module_alias_decl } ";" ;
module_alias_decl    ::= module_path [ "as" module_identifier ]
                       | module_branch_import ;
module_branch_import ::= module_path ".{"
                         module_identifier { "," module_identifier } "}" ;
```

The parser emits one `ImportItem` per `import_stmt` while the import prelude is
open. For well-formed imports, the item children are the `import` token, one or
more import declaration nodes separated by comma tokens, and the terminating
semicolon token. Simple imports and aliases emit `ImportAliasDecl` with a
`ModulePath` child, an optional `as` token, and an optional alias `PathSegment`.
Branch imports emit `ModuleBranchImport` with the base `ModulePath`, the `.{`
token, branch identifier `PathSegment` children separated by comma tokens, and
`}`.

Import paths use the task-4 shared `ModulePath`, `RelativePrefix`, and
`PathSegment` nodes. The parser preserves relative prefixes and branch
components syntactically, but it does not resolve modules, check alias
collisions, inspect exports, assign symbol identities, or decide visibility.

Once a non-import top-level item has been parsed, the import prelude closes.
Later `import` tokens are recovered with `UnexpectedTopLevelToken`,
`SkippedToken` recovery, and skipped-range trivia through the semicolon or next
top-level boundary. Missing import semicolons use `MissingSemicolon`.
Malformed import-internal syntax that can continue at the current statement
boundary, such as `as` without an alias or a branch import missing `}`, uses
`MalformedImport`. When malformed source before the semicolon is consumed, the
parser owns it with a `SkippedToken` recovery node and skipped-range trivia
inside the import item or its malformed declaration. Recovery shapes may
therefore include an `ImportItem` with no declaration after `import`, a trailing
comma without a following declaration, an `ImportAliasDecl` without an alias
segment, or a `ModuleBranchImport` without branch segments or `}`.

## Task 7: Export And Visibility Items

Production inventory:

```ebnf
export_stmt ::= "export" module_path { "," module_path } ";" ;
visibility  ::= "private" | "public" ;
```

The parser emits one `ExportItem` per `export_stmt` while the export prelude is
open. The import prelude still comes first; once the first non-import item is
seen, imports are closed. Contiguous `export` statements immediately after the
import prelude form the export prelude. The first ordinary declaration closes
the export prelude, and later `export` tokens recover as unexpected top-level
input with `UnexpectedTopLevelToken`, `SkippedToken` recovery, and skipped-range
trivia. Later `import` tokens remain late-import recovery.

For well-formed exports, `ExportItem` children are the `export` token, one or
more `ModulePath` nodes separated by comma tokens, and the terminating
semicolon token. Export paths use the task-4 `ModulePath`, `RelativePrefix`,
and `PathSegment` nodes. The parser preserves relative prefixes and comma
lists syntactically, but it does not resolve modules, inspect imported exports,
build facade summaries, or validate visibility.

Malformed export-internal syntax that can continue at the current statement
boundary uses `MalformedExport`. Examples include a missing path after
`export` or after a comma. Malformed source before the semicolon is owned by a
nested `SkippedToken` recovery node plus skipped-range trivia inside the
`ExportItem`. Missing export semicolons use `MissingSemicolon`.

Top-level visibility is represented only for the Chapter 12 forms that accept
it: theorem items and notation declarations. The parser emits a `VisibleItem`
wrapper whose children are source ordered: any already-skipped library
parsed `Annotation` prefix nodes, one `VisibilityMarker` wrapping the `private`
or `public` token, and the following target item node. Represented theorem and
lemma targets use concrete `TheoremItem` / `LemmaItem` nodes; notation targets
and short legacy theorem fragments remain `PlaceholderItem` targets. Task 31
parses theorem payloads with template predicate arguments as concrete theorem
targets when the surrounding theorem shape is represented. Legal target
starts are `theorem`, `lemma`, theorem status plus theorem role (`draft`, `open`
or `assumed` followed by `theorem` or `lemma`), and notation
starts `infix_operator`, `prefix_operator`, `postfix_operator`, `synonym`, and
`antonym`. Visibility on other top-level declarations, duplicate visibility
markers, and a dangling marker use `MalformedVisibility`; any malformed tail
tokens before the statement semicolon are skipped inside the single
`VisibleItem`. A semicolon-only dangling marker keeps the semicolon as a direct
`VisibleItem` child rather than creating an empty recovery node. If the invalid
target is a block-like top-level declaration (`definition` or
`registration`), the same recovery owns the malformed target through its matching
`end`; the following semicolon remains the wrapper's statement terminator when
present, which keeps the wrapper from cascading into additional top-level
recovery nodes.

## Task 8: Type Expressions

Production inventory:

```ebnf
reserve_decl      ::= "reserve" reserve_segment ";" ;
reserve_segment   ::= identifier_list "for" type_expression ;
identifier_list   ::= identifier { "," identifier } ;

type_expression   ::= attribute_chain type_head ;
type_head         ::= radix_type | mode_type ;

attribute_chain   ::= { [ "non" ] attribute_ref } ;
attribute_ref     ::= [ param_prefix ] [ struct_ref_name "." ] attribute_ref_name
                      [ "(" argument_list ")" ] ;
param_prefix      ::= parameter "-" | "(" parameter_list ")" "-" ;

radix_type        ::= builtin_type | struct_ref_name [ type_args ] ;
mode_type         ::= mode_ref_name [ type_args ] ;
type_args         ::= ( "of" | "over" ) argument_list
                    | "[" type_arg_list "]" ;
type_arg_list     ::= type_arg { "," type_arg } ;
type_arg          ::= type_expression | qua_arg ;
qua_arg           ::= identifier { "qua" radix_type } ;
argument_list     ::= term_expression { "," term_expression } ;

builtin_type      ::= "object" | "set" ;
attribute_ref_name ::= qualified_constructor_name ;
mode_ref_name     ::= qualified_constructor_name ;
struct_ref_name   ::= qualified_constructor_name ;
```

Task 8 makes type expressions executable through top-level `reserve`
declarations. The parser emits `ReserveItem` and `ReserveSegment` only as the
current host for `TypeExpression`; local statement-level `reserve` behavior is
not part of the language, and Chapter 4 classifies block-local
`reserve`-shaped statements as syntax errors. A well-formed `ReserveItem` owns
the `reserve` token, one `ReserveSegment`, and the terminating semicolon.
`ReserveSegment` owns source-ordered identifiers and comma tokens, the `for`
token, and a `TypeExpression`.

A well-formed `TypeExpression` has an optional non-empty `AttributeChain`
and a required generic `TypeHead`. It does not decide whether a syntactic head
is a radix type, structure, or mode, and it does not decide whether a dotted
attribute spelling contains a structure qualifier or only namespace segments.
When a sequence of constructor-name-shaped references could be split multiple ways,
the parser keeps the rightmost available syntactic type-head candidate as the
`TypeHead` and treats preceding references as attributes. This is a syntax-only
boundary rule, not semantic classification.

`AttributeRef` preserves optional `non`, optional parameter prefixes, a
constructor-qualified reference surface, and optional parenthesized term
arguments. `TypeHead` preserves builtin `object` / `set` tokens or
constructor-qualified heads plus optional `TypeArguments`. Existing syntax-node
names may still use `QualifiedSymbol` as a storage shape, but the accepted
type/attribute spelling class is `qualified_constructor_name`, not arbitrary
predicate/functor `user_symbol`. Task 8 preserves `ParameterPrefix` only when the
incoming tokens already expose a local prefix split before an attribute
reference: identifier or numeral plus `-`, or a parenthesized identifier/numeral
list plus `-`. It does not validate template-parameter scope and does not split
one whole user-symbol spelling such as `n-dimensional`; that is classified as
source drift until a later parser/lexer task can consume parameter-scope facts
and active attribute suffixes.

### Attribute argument consumption

At root types and ordinary qua targets, pure preflight emits no nodes; after commitment, recompute each attribute plan at the actual consuming cursor, retaining the rightmost-head condition and field-stop policy. Parse each attribute once; its arguments and the `AttributeChain` range use actual consumption, so consumed tokens cannot become later attributes or the head. Each argument is a full ordinary term, including a Binder with multiple heads as one argument. After an argument reaches a stale recovery endpoint, a comma still belongs to the list; only the state expecting another argument after a consumed argument permits continuation beyond that endpoint, while a noncomma preserves the recovery barrier. Bracket/template and explicit-ending bare-is dispatch use the completion boundary below; final bare-name role ambiguity remains deferred. If consumed attributes leave no head, return a `TypeExpression` containing `AttributeChain` then zero-width `MissingTypeExpression` at the unconsumed boundary, with existing `MalformedTypeExpression`; never return `None` after emitting attributes. A completed attribute close has no unmatched-close recovery; an absent close retains existing attribute recovery. Diagnostic primary spans cover the boundary token, while missing nodes use its start.

`TypeArguments` preserves `of` / `over` argument lists. After task 9 those
lists own `TermExpression` children for primary terms rather than temporary
term-entry placeholders. Bracket type arguments recursively parse nested
`TypeExpression` children when possible. From task 11 onward, when a bracket
argument instead matches Appendix-A `qua_arg`, the parser stores it as a
`TermExpression` child whose term-shape is an identifier `TermReference` or a
left-nested `QuaExpression` chain. This bracket fallback remains narrower than
ordinary term parsing: it starts from an identifier-shaped `qua_arg`, and each
`qua` target is parsed as a radix-type-shaped `TypeExpression`. Missing `]` is
kept as `MalformedTypeExpression` plus `UnmatchedOpeningDelimiter` recovery.
The task-8 `TermPlaceholder` node is retained only as legacy vocabulary after
task 11 and must not encode term classification, operator facts, name
resolution, or overload selection.

Malformed type syntax that can continue at the current reserve statement
boundary uses `MalformedTypeExpression`. Missing pure type expressions after
`reserve ... for` or inside bracket `type_arg_list` may insert
`MissingTypeExpression` recovery. Missing `of` / `over` term arguments are
task-9 term recovery (`MalformedTermExpression` plus `MissingTerm`) and must
not be reported as missing type expressions. Malformed tails before `;`, `,`,
`]`, or `)` may use nested `SkippedToken` recovery and skipped-range trivia
owned by the nearest reserve/type node.

Active parse-only corpus imports the syntax-only `parser.type_fixtures` module
to make identifier-shaped mode/attribute/structure symbols visible. The
`mizar-test` parse-only provider exports a small fixed set of task-8 fixture
symbols only for that fixture module; those symbols are test harness inputs only
and do not imply resolver semantics or built-in library content. Task-8 tests
pin at least: the rightmost attribute/type-head split for consecutive fixture
symbols, positive `non` attribute chains, `of` / `over` argument lists,
bracket nested `TypeExpression` arguments, bracket `qua_arg` placeholders,
local `ParameterPrefix` preservation in parser unit tests where tokens expose
the split, missing `]` diagnostics, and malformed type-expression insertion
after `reserve ... for`.

## Task 9: Primary Terms

Production inventory:

```ebnf
term_expression      ::= operator_expression { "qua" type_expression } ;
operator_expression  ::= postfix_expression | functor_application ;
postfix_expression   ::= term_primary { term_postfix } ;

term_primary         ::= variable_identifier
                       | "it"
                       | numeral
                       | "(" term_expression ")"
                       | struct_constructor
                       | set_enumeration
                       | choice_expression
                       | inline_functor_application
                       | bracket_functor_application ;
variable_identifier ::= identifier ;
numeral             ::= digit+ ;

choice_expression   ::= "the" type_expression ;
struct_constructor  ::= struct_ref_name [ type_args ]
                         "(" [ named_arg { "," named_arg } ] ")" ;
named_arg           ::= identifier ":" term_expression ;
set_enumeration     ::= "{" [ term_list ] "}" ;
term_list           ::= term_expression { "," term_expression } ;
inline_functor_application ::= inline_func_name "(" [ term_list ] ")" ;
bracket_functor_application ::= "[" term_list "]" ;
```

Task 9 introduces syntax-only primary term nodes and wires them into the
task-8 type parser wherever the grammar says `argument_list` or `term_list`.
`TypeArguments` for `of` / `over` and parenthesized `AttributeRef` arguments
therefore own `TermExpression` children rather than task-8 `TermPlaceholder`
children. Bracket `type_arg_list` behavior remains deterministic from task 8:
arguments that parse as `type_expression` stay nested `TypeExpression` nodes,
and entries that match `qua_arg` stay `TermPlaceholder` until task 11.
Task 9 does not reinterpret bracket type arguments as term expressions.
`template_functor_application` is a normative term primary, but it requires the
template argument surface owned by parser task 31 / mizar-syntax S-016; task 9
records that as deferred `source_drift` and does not parse template functor
applications.

The parser emits `TermExpression` as the current term wrapper. For task 9 it
contains exactly one primary-term child because selector/update postfixes,
`qua`, and active operator parsing are later parser tasks. `TermReference`
wraps either an identifier token or a shared `QualifiedSymbol` in term
position without deciding whether the symbol is a variable, inline functor,
structure name, or other semantic entity. `NumeralTerm`, `ItTerm`,
`ParenthesizedTerm`, `ChoiceTerm`, `ApplicationTerm`, `StructureConstructor`,
`FieldArgument`, and `SetEnumeration` preserve the corresponding source
delimiters and source-ordered children.

Parenthesized application syntax is parsed as `ApplicationTerm` unless the
argument list contains visible `identifier ":" term_expression` field
assignments, in which case task 9 preserves it as `StructureConstructor`.
This is a syntax-only split: zero-field constructors such as `S()` remain
generic applications until a later semantic boundary supplies structure facts.
Built-in bracket functor notation with reserved `[` and `]` is preserved as
`ApplicationTerm`. Active user-symbol delimiter pairs from
`user_symbol term_list user_symbol` require bracket-pair metadata beyond the
task-12 prefix/postfix/infix `OperatorFixity` entries and remain deferred until
that metadata exists.

Task 9 produces `MalformedTermExpression` diagnostics for missing or malformed
primary terms inside term lists and may insert `MissingTerm` recovery at pure
insertion points. Missing `)` / `}` / `]` delimiters use
`MalformedTermExpression` with `UnmatchedOpeningDelimiter` recovery under the
nearest term node. Malformed tails that can synchronize at `,`, `;`, `)`, `]`,
`}`, or a top-level item boundary may use `SkippedToken` recovery with skipped
range trivia.

Active parse-only corpus should reach task-9 terms through reserve-hosted type
argument lists and attribute argument lists until statement/formula hosts land.
Tests should pin at least: identifiers and numerals in term position,
parenthesized terms, `it`, choice terms using `the type_expression`, ordinary
parenthesized application, named-field structure-constructor syntax, set
enumeration literals, reserved bracket functor application, missing term
arguments, and missing term delimiters.

Result: task 9 is implemented. `of` / `over` and parenthesized `AttributeRef`
argument lists now own syntax-only `TermExpression` children for primary
terms; bracket `type_arg_list` still keeps nested `TypeExpression` children and
`qua_arg` `TermPlaceholder` children. Parser unit tests and active parse-only
pass/fail corpus cases cover the primary-term forms and recovery behavior
listed above.

Task 10 resolves the parser/syntax dot-role surface shape without adding
semantic lookup. A dotted qualified-name head remains a `QualifiedSymbol` when
the incoming token kinds already expose a qualified symbol. A reserved `.`
after an already parsed term is a postfix selector surface. The parser does
not decide whether a spelling is a namespace segment or a selected field using
scope; resolver phases own that classification.

For task 10, `TermExpression` still owns one current term-shape child, but that
child may now be a primary term or a nested postfix chain. `SelectorAccess`
preserves the base term-shape child, the `.` token, an identifier field token,
and an optional parenthesized argument list. Chained selectors nest
left-associatively, so `line.finish.y` is a selector whose base is the selector
`line.finish`. `StructureUpdate` preserves a base term-shape child, the `with`
token, delimiters, source-ordered `FieldUpdate` children, and comma tokens.
`FieldUpdate` owns an identifier selector path, the `:=` token, and a
`TermExpression` or `MissingTerm` recovery for the value. The selector path
uses identifiers only, matching `field_name`; examples and tests avoid
reserved-word field names such as `end`.

Task 10 parses functional update terms such as `p with (x := y)` wherever the
task-9 term parser is currently reachable. It does not parse standalone
in-place selector assignments such as `p.x := t`, because statement and
algorithm hosts are owned by later parser tasks. A leading `with (...)` remains
malformed because `with` is a postfix, not a `term_primary`. Malformed selector
or update syntax uses `MalformedTermExpression`; missing update values insert
`MissingTerm`; missing `)` delimiters use `UnmatchedOpeningDelimiter` under
the nearest selector/update term node.

Task 10 result: selector/update postfix parsing is implemented in the module
grammar. Unit coverage pins selector chains and calls, functional update lists,
missing update values, missing update delimiters, and the structure-constructor
field-list boundary after selector arguments. Active parse-only pass/fail
fixtures cover the frontend seam and trace back to §2.5.3 and §13.3.2-13.3.3.

## Task 11: `qua` Qualification

Production inventory:

```ebnf
term_expression      ::= operator_expression { "qua" type_expression } ;
qua_expression       ::= operator_expression "qua" type_expression
                         { "qua" type_expression } ;
```

Task 11 parses `qua` as the lowest-precedence term-level operator currently
implemented. The parser first forms primary terms and task-10 selector/update
postfix chains, then folds any `qua` suffixes into left-nested
`QuaExpression` nodes. `p.x qua T` therefore qualifies the selector result.
Selectors after a qualified term require parentheses because selector/update
postfixes bind before `qua`: `(p qua T).x` parses the selector on the
parenthesized qualified term, while `p qua T.x` leaves any dot inside the
target type only if the type parser can form that dotted type surface.

The target of ordinary term-level `qua` is a `TypeExpression`. If that type
contains `of` / `over` term arguments, those arguments are parsed with the full
term parser before an outer `qua` chain can continue. Consequently
`x qua Element of S qua Magma` is represented as `x qua Element of (S qua
Magma)`, while `(x qua Element of S) qua Magma` is required to qualify the
outer result again.

Bracket `type_arg_list` entries that match Appendix-A `qua_arg` are no longer
stored as task-8 `TermPlaceholder` nodes. They are parsed as `TermExpression`
children with an identifier `TermReference` base and optional left-nested
`QuaExpression` suffixes. This fallback is intentionally narrower than
ordinary term parsing: it starts from an identifier and each target uses
radix-type syntax, matching `qua_arg ::= identifier { "qua" radix_type }`.

Missing ordinary `qua` target types emit `MalformedTypeExpression` and insert a
`MissingTypeExpression` recovery child under the `QuaExpression`. Malformed
target tails synchronize with the type-expression recovery boundary before the
surrounding term parser continues. Bracket `qua_arg` recovery keeps using the
`TypeArguments` bracket diagnostics for missing `]`; a missing type after
bracket `qua` uses the same `MissingTypeExpression` child under the
`QuaExpression`.

Task 11 tests should pin at least: left-associative `qua` chains, selector and
application precedence (`p.x qua T`, `f(a) qua T`, `(p qua T).x`), the
`Element of S qua Magma` target-type argument binding, bracket `V qua R`
surface migration away from `TermPlaceholder`, missing and malformed target
diagnostics, and active parse-only pass/fail coverage traced to Chapter 13.

Task 11 result: `qua` qualification parsing is implemented in the module
grammar. Unit coverage pins left-associative chains, selector/application
precedence, parenthesized selector-after-`qua`, target-type argument binding,
bracket `qua_arg` migration away from `TermPlaceholder`, missing target
recovery, and malformed target-tail recovery. Active parse-only pass/fail
fixtures cover the frontend seam and trace back to §13.6.

## Task 12: Operator Expressions

Production inventory:

```ebnf
operator_expression ::= prefix_expression
                      | postfix_expression
                      | infix_expression
                      | selector_or_primary_term ;
prefix_expression   ::= prefix_operator operator_expression ;
postfix_expression  ::= operator_expression postfix_operator ;
infix_expression    ::= operator_expression infix_operator operator_expression ;
term_expression     ::= operator_expression { "qua" type_expression } ;
```

The concrete parser uses the Pratt contract in [pratt.md](./pratt.md) rather
than directly recursing through the schematic productions above. Operator
metadata reaches this crate as `ParseRequest::operator_fixity`, derived by the
frontend from `ParserInputs`: each entry records the source spelling, fixity
kind, precedence, source-coordinate activation offset, and infix associativity
when applicable. The parser filters this metadata at each operator token span
and then groups source tokens into `PrefixExpression`,
`PostfixExpression`, and `InfixExpression` syntax nodes. It does not resolve
overloads, validate result types, or invent default fixity for visible symbols
that are not present in the table. Default precedence and associativity from
Chapter 10 / Appendix B are expected to be materialized by the lexical-summary
producer before the frontend builds the parser `ParseRequest`.

Task 12 extends the module term parser rather than the legacy token-only Pratt
entry point. Each Pratt operand is the already implemented primary term plus
fixed selector/update postfix chain, so selectors, selector calls, ordinary
applications, structure updates, and parenthesized terms bind tighter than user
operators. `qua` remains outside Pratt as the fixed lowest-precedence
term-level operator. For example, `p.x ++ y qua T` groups the selector inside
the left operand and then qualifies the full infix expression, while
`(p qua T).x ++ y` requires parentheses for the selector after `qua`.
If the same source spelling is visible as both postfix and infix after a left
operand, the parser chooses the infix form when that infix entry is eligible
and the following token can start a right operand; otherwise it chooses the
postfix form when that postfix entry is eligible at the current binding power.

Postfix operators use a two-child node `[base, operator_token]`. Prefix
operators use `[operator_token, operand]`. Infix operators keep the existing
three-child order `[left, operator_token, right]` and preserve spelling,
precedence, and associativity payload. Non-associative chaining of the same
infix operator emits `NonAssociativeOperatorChain` at the second operator's
range. A missing infix right operand emits `DanglingOperator` at the dangling
operator range and leaves the partial left expression represented. A missing
prefix operand emits `DanglingOperator` at the prefix operator range and keeps
the represented `PrefixExpression` recoverable by inserting a `MissingTerm`
operand.

Step 5A.2 preserves an immediately following `TemplateArguments` child between
a supplied prefix-operator token and its operand. The frontend/lexer producer,
not the parser, remains responsible for materializing the local notation shape,
default precedence, and activation point.

Task 12 tests pin active-lexicon fixity derivation from parse-only fixture
summaries, prefix/postfix/infix surface nodes, left/right/non-associative
grouping, dangling operator diagnostics, interaction with selector/update,
application, parentheses, and `qua`, plus active parse-only pass/fail corpus
coverage traced to Chapter 13 and Appendix B by
`spec.en.13.operator_precedence.parser`.

## Task 13: Atomic Formulas

[Target under #32](../../../spec/en/14.formulas.md#1421-predicate-applications). Parse an ordinary or fixed first segment and then consume continuations, retaining the written boundary once. Keep fixed heads binary. An ordinary continuation must have a right list. Stop at the surrounding comma, connective, terminator or control delimiter where its grammar requires it. A bare `do` closes the condition or pattern. Only `do not` or `does not` can mark a negated segment. In `for x in S do` the loop consumes the delimiter before parsing S.

Use active tokens and complete enclosing interpretations. Preserve a functor term in `P(x) = y` and a term in primitive-only `x in [a,b]`. Completed local predicate declarations and aliases determine template capability per spelling: a non-template alias such as `contains` keeps `[a,b]` as a term, while a template-capable spelling takes a complete Template suffix and leaves an incomplete suffix unconsumed. Grouping forces a bracket term, as in `x core.in ([a,b])`; qualified `core.in` remains primitive. Retain dotted paths separately from selectors. No selection by arity, types, or proof. Apply the same boundary inside contextual formulas and Reflection. The node and test descriptions below record Task 13 only.

```ebnf
formula              ::= atomic_formula ;
atomic_formula       ::= predicate_application
                       | inline_predicate_application
                       | is_assertion ;

predicate_application   ::= predicate_segment { predicate_chain_segment } ;
predicate_segment       ::= [ predicate_arguments ] [ negation ] predicate_head [ predicate_arguments ]
                          | term_expression primitive_predicate term_expression ;
predicate_chain_segment ::= [ negation ] predicate_head predicate_arguments
                          | fixed_predicate term_expression ;
predicate_head          ::= { namespace_segment "." } predicate_symbol [ template_args ] ;
predicate_symbol        ::= user_predicate_symbol | "in" ;
predicate_arguments     ::= term_list | "(" term_list ")" ;
primitive_predicate     ::= "in" | fixed_predicate ;
fixed_predicate         ::= "=" | "<>" ;
inline_predicate_application ::= inline_pred_name "(" [ term_list ] ")" ;
is_assertion                 ::= term_expression "is" [ "not" ]
                                  is_assertion_body ;
is_assertion_body            ::= type_expression | attribute_test_chain ;
attribute_test_chain         ::= [ "non" ] attribute_ref
                                  { [ "non" ] attribute_ref } ;
negation                     ::= "does" "not" | "do" "not" ;
```

Task 13 implements the atomic-formula boundary only. Formula connectives,
quantifiers, parenthesized formulas, `thesis`, and `contradiction` stay with
task 14. Task 13 originally used theorem/lemma placeholder hosts for
`label: formula;` coverage; after task 22, theorem/lemma items with represented
formula payloads are concrete `TheoremItem` / `LemmaItem` nodes. Sources whose
formula payload contained template predicate arguments stayed on the legacy
token-preserving `PlaceholderItem` path until task 31 / S-016; task 31 now
represents those heads when the surrounding theorem shape is concrete.

`FormulaExpression` wraps one atomic formula child. Built-in predicate
applications preserve the left `TermExpression`, builtin predicate token, and
right `TermExpression`; missing right operands use term recovery rather than a
formula-specific diagnostic. `IsAssertion` preserves the subject
`TermExpression`, the `is` token, optional formula-level `not`, and a generic
body child. The body is either a `TypeExpression` or `AttributeTestChain`; the
parser does not decide whether the assertion is a type assertion or an
attribute assertion. `AttributeTestChain` reuses task-8 `AttributeRef`
surfaces and can represent attribute-only bodies such as `non empty` that do
not have a trailing type head. For task-13 active fixtures, bare lowercase
attribute-like bodies such as `empty` are also kept as `AttributeTestChain`
when no trailing type head can form a `TypeExpression`; uppercase or
type-argument-bearing bodies such as `T` remain `TypeExpression` surfaces.
This is a syntactic preservation rule, not resolver classification.

`PredicateApplication` preserves ordinary and mixed chains as source-ordered `PredicateSegment` children. A segment holds left/right term lists, optional negation, and either a `PredicateHead` or direct fixed `=` / `<>` token, never a `BuiltinPredicateApplication` child. Reserved `in` is a direct `PredicateHead` token, with optional `NamespacePath` and dot for `core.in`. An unchained plain binary primitive keeps the compact historical `BuiltinPredicateApplication` shape without semantic selection. Task 13's rejection of mixed chains such as `a < b = c` is historical. Adjacency and overload validity remain resolver-owned, and task 31 now represents `template_args`.

The theorem/lemma formula host is exact for task-13 shapes: represented
`label: formula;` payloads emit `FormulaExpression` under the later concrete
theorem item. A missing right term in a predicate-chain segment reports
`MalformedTermExpression` and inserts `MissingTerm`.

Task 13 tests must pin built-in `in`, `=`, and `<>` atoms, generic `is`
assertions including an attribute-only `non` chain, inline predicate call
shape, active-lexicon user predicate segments, theorem formula
hosting, and malformed atomic formula recovery that does not require semantic
classification.

## Task 14: Connectives And Quantifiers

Production inventory:

```ebnf
formula              ::= quantified_formula | iff_formula ;
iff_formula          ::= implies_formula
                         [ "iff" ( implies_formula | quantified_formula ) ] ;
implies_formula      ::= or_formula
                         [ "implies" ( implies_formula | quantified_formula ) ] ;
or_formula           ::= and_formula
                         { "or" ( and_formula | quantified_formula )
                         | "or" "..." "or"
                           ( and_formula | quantified_formula ) } ;
and_formula          ::= not_formula
                         { "&" ( not_formula | quantified_formula )
                         | "&" "..." "&"
                           ( not_formula | quantified_formula ) } ;
not_formula          ::= "not" ( not_formula | quantified_formula )
                       | atomic_formula
                       | "(" formula ")"
                       | "contradiction"
                       | "thesis" ;

quantified_formula   ::= universal_formula | existential_formula ;
universal_formula    ::= "for" quantified_vars [ "st" formula ]
                         ( "holds" formula | quantified_formula ) ;
existential_formula  ::= "ex" quantified_vars "st" formula ;

quantified_vars      ::= explicit_vars [ "," implicit_vars ] | implicit_vars ;
explicit_vars        ::= qualified_segment { "," qualified_segment } ;
qualified_segment    ::= var_list ( "being" | "be" ) type_expression ;
implicit_vars        ::= var_list ;
var_list             ::= identifier { "," identifier } ;
```

Task 14 completes the S-012 formula surface by replacing the task-13
atomic-only formula parser with a fixed formula-precedence parser. Formula
precedence is separate from term operator fixity: `not` binds tighter than
`&`, then `or`, then right-associative `implies`, then non-associative `iff`,
and quantifiers bind as the outermost formula forms. `iff` chaining without
parentheses reports `NonAssociativeOperatorChain`. Term Pratt parsing still
owns user-defined functor precedence inside atomic formula operands.

`FormulaExpression` continues to wrap exactly one formula child. Task 14 adds
`PrefixFormula` for `not`, `BinaryFormula` for `&`, `or`, `implies`, `iff`,
`ParenthesizedFormula`, `QuantifiedFormula`, `QuantifierVariableSegment`, and
`FormulaConstant` for `thesis` and `contradiction`. Binary formula nodes
preserve the connective token; `& ... &` and `or ... or` preserve both
connective tokens plus the `...` token on the same binary node. Expansion and
alpha-equivalence checks for repetition forms remain semantic/checker work.

`QuantifiedFormula` preserves the quantifier token (`for` or `ex`), one or
more `QuantifierVariableSegment` children separated by comma tokens, optional
`st` condition formula for universal quantification, required `st` body
formula for existential quantification, and either a `holds` body formula or a
nested quantified-formula body for universal quantification. A
`QuantifierVariableSegment` preserves the written variable token list, optional
`be` / `being` token, and optional `TypeExpression`; it does not resolve
implicit variable types from `reserve`.

The theorem/lemma formula host expands from atomic formulas to all task-14
formulas. After task 22, prefixes followed by theorem justification or proof
tails such as `by` or `proof` are concrete theorem items, while template
predicate arguments were deferred to task 31 / S-016. Task 31 now represents
them; task 15 owns Fraenkel and set-builder terms that embed formulas inside
term syntax.

Malformed formula operands after `not`, connectives, quantifier `st`, or
`holds` insert `MissingFormula` recovery and report
`MalformedFormulaExpression`. Quantifier headers are preserved when at least
one variable segment can be represented. A missing explicit type after `be` or
`being` reuses `MissingTypeExpression` recovery and
`MalformedTypeExpression`; malformed quantifier-header separators or tails
report `MalformedFormulaExpression`. Task 14 does not synthesize a missing
variable segment when the quantified variable list is entirely absent; that
input stays outside the concrete formula host until a later binder-recovery
task adds dedicated missing-binder vocabulary.

After predicate priority, a bounded bare identifier may use existing `TermExpression(TermReference)`
in MatchPattern or a selected AlgorithmRhs formula branch, without a raw capture kind. Private `Ordinary/MatchPattern/AlgorithmRhs`
modes keep mathematical formulas, conditions, and quantifier interiors Ordinary.
MatchPattern keeps existing recursive/group behavior; AlgorithmRhs reaches only
recursive operands and balanced groups within selected RHS formulas. Preserve
standalone bare/grouped/application/Binder roots, grouped atomic comparisons,
comma/`do not` predicate-tail priority, and recovery cursors/successors.

Task 14 tests must pin connective precedence and associativity, parenthesized
formula grouping, non-associative `iff` rejection, repetition-token
preservation, `thesis` / `contradiction`, universal and existential
quantifiers with explicit and implicit variables, nested universal
quantification without repeated `holds`, theorem formula hosting,
and missing-formula recovery.

Reserved true/false in term positions use the existing NumeralTerm source shape. Parsing grants neither numeral interpretation nor Boolean typing; Checker and Kernel-backed consumers establish those dependencies. They remain invalid identifier targets in set statements; recovery recognizes the literal term boundary without accepting the target.

## Task 15: Fraenkel And Set-Builder Terms

Production inventory:

```ebnf
set_expression       ::= set_enumeration | set_comprehension ;
set_enumeration      ::= "{" [ term_list ] "}" ;
set_comprehension    ::= "{" term_expression "where" typed_var_list
                          [ ":" formula ] "}" ;
typed_var_list       ::= typed_var { "," typed_var } ;
typed_var            ::= identifier "is" type_expression ;
```

Task 15 completes the S-011 term surface by adding the set-comprehension
primary term from Chapter 13. `SetEnumeration` remains the task-9 surface for
`{}` and `{ term_list }`; `SetComprehension` is selected only when the first
brace child parses as one mapper `TermExpression` followed by a top-level
`where` before the brace closes. The mapper term is the already implemented
task-12 term surface, so selector/update, `qua`, and active operator grouping
are preserved inside it. Nested comprehensions are ordinary nested
`SetComprehension` term children.

`SetComprehension` child order is source order: `{`, mapper
`TermExpression`, `where`, one or more `ComprehensionVariableSegment` children
separated by comma tokens, optional `:` plus `FormulaExpression`, then `}` or
delimiter recovery. `ComprehensionVariableSegment` owns the generator
identifier or a `MissingTerm` recovery in the identifier position, the `is`
token when present, and a `TypeExpression` or `MissingTypeExpression` recovery
when the `is` token is present. The parser does not resolve binder identity, implicit domains,
sethood, capture, mapper result type, or the elaborated Fraenkel symbol.

The optional condition after `:` uses the task-14 formula parser. Template
predicate arguments inside that formula were deferred to task 31 / S-016; task
31 now represents them without changing the task-15 comprehension shape.
Condition omission is represented by the absence of both `:` and
`FormulaExpression`, not by a synthetic `thesis` or implicit true formula.

Missing mapper terms, missing generator identifiers, missing generator `is`,
and malformed generator separators use `MalformedTermExpression`; pure mapper
insertion points use `MissingTerm`, and generator segments may own `MissingTerm`
in the identifier position until a future binder-specific recovery vocabulary
exists. A missing generator type after `is` reuses `MalformedTypeExpression`
plus `MissingTypeExpression`. A colon
without a following condition formula reports `MalformedFormulaExpression` and
inserts `MissingFormula`. Missing `}` uses `MalformedTermExpression` with
`UnmatchedOpeningDelimiter` under the `SetComprehension` node.

Task 15 tests must pin: a comprehension with an omitted condition, a
conditioned comprehension, multiple generators with comma preservation, mapper
term precedence and nested comprehension structure, active parse-only
pass/fail fixtures, missing generator type recovery, missing condition formula
recovery, missing generator `is` recovery, missing closing-brace recovery, and
the distinction between set enumeration and set comprehension.

Task 15 result: `SetComprehension` and `ComprehensionVariableSegment` are
implemented as primary term surfaces. The parser selects comprehension syntax
only when a top-level `where` appears before the first top-level separator,
keeps enumeration syntax on the existing `SetEnumeration` path, reuses the
task-14 formula parser for optional conditions, and emits the documented
missing type, missing formula, missing term, and unmatched delimiter recovery
nodes. Active parse-only pass/fail fixtures and
`spec.en.13.set_expressions.parser` traceability cover the increment. The
lexer scope skeleton also treats expression-level `is set` type words as type
syntax rather than malformed `set name =` binder statements, so
set-comprehension fixtures can run in the active parse-only corpus.

## Task 257C4C8P Parameterized Comprehension Generator Delimiter

The canonical [C4C8P contract](../../task_contracts/en/PARSER-FRAENKEL-GENERATOR-DELIMITER-257C4C8P.md)
repairs one contextual ambiguity in the existing Task-15 grammar. While
parsing a required comprehension-generator type, an unbracketed `of`/`over`
argument list stops before a comma followed by `identifier is`; the
set-comprehension parser retains and emits that comma as the next
`typed_var_list` separator. Generic `of`/`over` multi-argument parsing and a
comma not followed by `identifier is` remain unchanged.

This is a private parsing-context rule, not a new grammar production or public
API. It adds no AST kind, diagnostic, recovery admission, binder identity,
capture, or semantic result. The exact C4C7 nested source must consequently be
diagnostics-free and unrecovered with three generator segments and its bracket
mapper preserved; malformed generator recovery remains fail-closed.

## Task 16: Simple Statements

Task 16 starts S-013 statement syntax with the Chapter 15 statement forms that
carry no justification clause in this increment:

```ebnf
statement_item      ::= simple_statement ;
simple_statement   ::= let_statement
                     | assume_statement
                     | take_statement
                     | set_statement
                     | given_statement ;
let_statement      ::= "let" qualified_variable_segment
                       { "," qualified_variable_segment }
                       [ "such" condition_list ] ";" ;
assume_statement   ::= "assume" ( proposition | condition_list ) ";" ;
take_statement     ::= "take" witness { "," witness } ";" ;
set_statement      ::= "set" equating { "," equating } ";" ;
given_statement    ::= "given" qualified_variable_segment
                       { "," qualified_variable_segment }
                       [ "such" condition_list ] ";" ;
condition_list     ::= "that" proposition { "and" proposition } ;
proposition        ::= [ identifier ":" ] formula_expression ;
witness            ::= term_expression | identifier "=" term_expression ;
equating           ::= identifier "=" term_expression ;
```

`StatementItem` is a parser-owned temporary item host so active parse-only
fixtures can exercise module-level statement fragments. Task 22 proof blocks
own the same concrete statement nodes directly without the `StatementItem`
wrapper. Task 35 adds `AnnotatedStatement` wrappers around ordinary statement
positions when attachable annotation prefixes are present. The canonical
Chapter 4 specification
classifies `reserve` as a top-level module declaration only, so task 16 treats
`reserve` coverage as a non-regression of the existing task-8 `ReserveItem`
path and does not add a block-local `ReserveStatement` node.

`QualifiedVariableSegment` preserves the written identifier list, optional
`be` / `being` token, and optional `TypeExpression` or `MissingTypeExpression`
recovery. It does not resolve implicit types from module-level `reserve`.
`ConditionList` preserves the statement-level `that` / `and` separators; `and`
is not formula conjunction. `Proposition` owns an optional label token plus
colon and one `FormulaExpression` or `MissingFormula` recovery. `Witness`
preserves either an ordinary term witness or the `identifier "=" term` named
witness shape. `Equating` preserves `identifier "=" term_expression` for `set`
abbreviations.

Task 16 originally deferred the justification surface: a `let` statement with
a top-level `by` tail before its semicolon stayed a legacy placeholder rather
than a partially concrete `LetStatement`. Task 17 now replaces that boundary
with a concrete justification-aware shape. The task-16 parser also does not
validate labels, references, witness leakage, type well-formedness, or proof
obligations.

Statement recovery reuses existing syntax-level diagnostics. Missing qualified
types use `MalformedTypeExpression` plus `MissingTypeExpression`.
Missing proposition formulas use `MalformedFormulaExpression` plus
`MissingFormula`. Missing `take` witnesses, `set` equating identifiers, or
`set` right-hand sides use `MalformedTermExpression` plus `MissingTerm` until a
binder-specific recovery kind exists. Malformed statement tails synchronize at
semicolon, EOF, or the next statement/item boundary and preserve skipped source
under `SkippedToken` recovery when tokens must be skipped.

Task 16 tests must pin: concrete `let`, `assume`, `assume that`, `given`,
`take`, and `set` statements; `StatementItem` wrapping for direct statement
heads; statement-level `and` condition splitting; named and unnamed take witnesses;
multiple `set` equatings; top-level `reserve` non-regression through the
existing `ReserveItem` path; deferral of `let ... by ...`; and recovery for
missing type, formula, term, equals, and
semicolon boundaries. Active parse-only corpus coverage should use top-level
statement hosts for non-`reserve` simple statements and keep top-level
`reserve` coverage on the existing `ReserveItem` path.

## Task 17: Justifications And Citations

Task 17 starts S-014 proof-support syntax with justification clauses that can
be consumed by already-concrete statement hosts. Canonical Chapter 15 and
Chapter 16 define simple justifications as `by references`; Chapter 20 adds
the computation proof form. The parser TODO's older `from` wording is derived
documentation drift for this increment and is not implemented because no
Chapter 15/16 justification production admits it.

```ebnf
justification_clause     ::= simple_justification | computation_proof ;
simple_justification     ::= "by" references ;
references               ::= reference { "," reference } ;
reference                ::= identifier
                           | qualified_reference
                           | grouped_reference
                           | bulk_reference ;
qualified_reference      ::= namespace_path "." identifier ;
grouped_reference        ::= namespace_path ".{" grouped_reference_item
                              { "," grouped_reference_item } "}" ;
grouped_reference_item   ::= identifier ;
bulk_reference           ::= namespace_path ".*" ;
computation_proof        ::= "by" "computation"
                              [ "(" computation_argument
                                  { "," computation_argument } ")" ] ;
computation_argument     ::= computation_option | computation_term_call ;
computation_term_call    ::= identifier { "." identifier } [ template_arguments ]
                              "(" [ term_expression { "," term_expression } ] ")" ;
computation_option       ::= ( "steps" | "timeout" | "nest" )
                              ":" numeral | "evidence" ":" ( "true" | "false" ) ;
let_statement            ::= "let" qualified_variable_segment
                              { "," qualified_variable_segment }
                              [ "such" condition_list ]
                              [ simple_justification ] ";" ;
compact_statement        ::= proposition justification_clause ";" ;
```

Before task 31 / S-016 introduced template argument surfaces for references and
grouped items, a reference followed by `[` before the next citation separator was recoverable
malformed justification syntax rather than a partially represented template
invocation.
Full `proof ... end` blocks, theorem/lemma item nodes, and proof-body nesting
land in task 22.

The parser-facing `Numeral` token is the token-level representation used for
the canonical Chapter 20 `nat_literal` in computation options. Numeric
well-formedness beyond token category stays outside this syntax increment.
The option names are matched by spelling: `steps` and `timeout` may arrive as
identifier tokens in the current lexer table, while `nest` arrives as a
reserved-word token.

`JustificationClause` owns the leading `by` token plus either a `ReferenceList`
or a `ComputationJustification`. `ReferenceList` owns source-ordered
`Reference`, `QualifiedReference`, `GroupedReference`, or `BulkReference`
children separated by comma tokens. `Reference` owns a local identifier token.
`QualifiedReference` owns a `NamespacePath`, the final dot token, and the final
identifier token; the earlier namespace path helper remains semantic-free.
`GroupedReference` owns a `NamespacePath`, the compound `.{` token, one or
more `GroupedReferenceItem` children separated by comma tokens, and `}` when
present. `BulkReference` owns a `NamespacePath` plus the compound `.*` token.
`ComputationJustification` owns the `computation` token and optional
parenthesized ordered option/call list; each `ComputationOption` owns its option keyword,
colon token, and a numeral or reserved Boolean token.

Task 17 consumes justifications only at canonical hosts that are small enough
for this increment. `let ... by refs;` is upgraded from task-16 placeholder
behavior to `LetStatement`; this host accepts only `simple_justification`
because Chapter 15 defines the generalization tail as `[ "by" references ]`.
Task 17 also adds a minimal explicit-justification `CompactStatement` host so
`proposition by refs;` and `proposition by computation(...);` can exercise the
shared justification nodes. Compact statements without an explicit `by` tail,
compact equality versus zero-step iterative equality dispatch, conclusions,
`consider`, and `reconsider` remain with later statement tasks. `assume`,
`given`, `take`, and `set` do not gain justification tails in this task because
the canonical Chapter 15 productions do not define such tails. The parser also
does not resolve references, validate computation options, select ATP engines,
or replay computation proofs.

Malformed justification syntax uses `SyntaxDiagnosticCode::MalformedJustification`.
Missing references, grouped items, or computation option operands are
represented with `MissingProofStep` recovery nodes under the relevant
justification node. Unexpected top-level tokens inside a justification recover
to comma, `}`, `)`, semicolon, the next statement/item boundary, or EOF, and
preserve skipped source with `SkippedToken` recovery plus skipped-range trivia.

Task 17 tests must pin: simple local references, qualified references,
grouped citations, bulk citations, comma-separated mixed reference lists,
`by computation` with and without options on explicit compact statements,
upgrade of `let ... by ...` from placeholder to concrete `LetStatement`,
rejection or recovery for non-canonical `assume` / `given` / `take` / `set`
justification tails, malformed leading/trailing commas, missing grouped `}`,
missing computation-option values, deferred template argument recovery, the
derived-documentation-drift `from` tail staying outside task-17 justification
nodes, and
active parse-only pass/fail corpus coverage with traceability to Chapter 15
§15.2.1/§15.8, Chapter 16 §16.5, and Chapter 20 §20.9.2.

## Task 18: `consider` And `reconsider`

Task 18 continued S-013 statement syntax with the Chapter 15 linkable
statement forms that, at the time, were implemented as carrying mandatory
simple justifications. The task uses the task-17 `JustificationClause` and
`ReferenceList` surfaces, but only in the simple citation form; `by
computation` remains accepted only by the explicit task-17 compact-statement
host until a later specification explicitly admits it for more statement
kinds.

Task 18 originally required an explicit `by references` tail and recovered a
missing tail as malformed justification syntax. Checker task 44 later changed
the canonical Chapter 4, 8, 15, and Appendix A contract for `reconsider`:
omitted `reconsider` justification is syntax-admissible but semantically gated
by `type.narrowing_requires_proof`, and proof-block `reconsider` is explicit in
`reconsider_tail`. Parser task 47 supersedes only that historical
`reconsider` tail rule and closes the prior `source_drift` /
`test_expectation_drift`; `consider` remains mandatory-simple.

```ebnf
statement_item       ::= ... | consider_statement | reconsider_statement ;
consider_statement  ::= "consider" qualified_vars
                         "such" condition_list simple_justification ";" ;
reconsider_statement::= "reconsider" reconsider_item
                         { "," reconsider_item }
                         "as" type_expression reconsider_tail ;
reconsider_item     ::= identifier [ "=" term_expression ] ;
reconsider_tail     ::= [ simple_justification ] ";" | proof ";" ;
simple_justification::= "by" references ;
```

`ConsiderStatement` owns the `consider` token, source-ordered
`QualifiedVariableSegment` children and comma tokens, the `such` token, a
`ConditionList`, a simple `JustificationClause`, and the semicolon when
present. It reuses task-16 `qualified_vars` behavior, so a single
`QualifiedVariableSegment` may preserve a shared-type identifier list such as
`x, y being Real`, and multiple typed segments remain source ordered. It also
reuses task-16 condition-list behavior: the child `ConditionList` owns the
`that` token and statement-level `and` separators, and propositions may carry
labels.

`ReconsiderStatement` owns the `reconsider` token, source-ordered
`ReconsiderItem` children and comma tokens, the `as` token, one
`TypeExpression`, an optional simple `JustificationClause` or one
`ProofBlock`, and the final semicolon. A `ProofBlock` owns its `proof`,
reasoning body, and `end`; omission produces neither a justification child nor
a parser diagnostic. `ReconsiderItem` owns either an identifier token for an
existing name or an identifier, `=`, and a `TermExpression` for a newly
introduced narrowed name. The parser does not resolve whether an identifier is
already bound, check that all reconsidered terms have the target type, or
generate proof obligations.

Task 18 recovery reuses existing syntax diagnostics. Missing or malformed
qualified variables and target types use `MalformedTypeExpression` plus
`MissingTypeExpression` when an insertion is needed. Missing `consider`
conditions use `MalformedFormulaExpression` plus `MissingFormula` or malformed
condition-list recovery. Missing or malformed `ReconsiderItem` identifiers or
right-hand-side terms use `MalformedTermExpression` plus `MissingTerm`.
Missing or malformed mandatory `by references` tails on `consider`, and
malformed explicit `by` tails on `reconsider`, use `MalformedJustification`
plus `MissingProofStep` or task-17 malformed reference-list recovery. An
omitted `reconsider` tail is valid syntax. A `reconsider` proof block reuses
the ordinary `MissingEnd` recovery. Malformed statement tails synchronize at
semicolon, EOF, or the next statement/item boundary and preserve skipped
source under `SkippedToken` recovery when tokens must be skipped.

Task 18 tests must pin: concrete `consider` with the canonical shared-type
shape `consider x, y being T ... by ...`, concrete `consider` with multiple
qualified-variable segments, statement-level `such that` / `and` conditions
with labels, concrete `reconsider` with bare and equated items, shared
target-type ownership, simple citation justification reuse, rejection/recovery
for missing `qualified_vars` / `such` / condition / `as` / target type /
justification / reconsider item pieces, recovery for `by computation` on
these statement hosts, top-level `StatementItem` wrapping, active parse-only
pass/fail corpus coverage, and traceability to Chapter 15 §15.3.4, §15.5.1,
and §15.8.

## Task 19: Conclusions, `then`, And Iterative Equality

Task 19 continues S-013 statement syntax with conclusion statements,
sequential `then` modifiers, and iterative equality chains. It also resolves
grammar-audit G-AUD-010 for the parser-owned boundary between explicit
compact equality statements and iterative equality chains.

```ebnf
statement_item              ::= ... | then_statement | conclusion_statement
                              | iterative_equality_statement ;
then_statement              ::= "then" linkable_statement ;
linkable_statement          ::= compact_statement
                              | conclusion_statement
                              | consider_statement
                              | reconsider_statement
                              | iterative_equality_statement
                              | case_reasoning ;
conclusion_statement        ::= ( "thus" | "hence" ) proposition
                                [ justification_clause ] ";" ;
iterative_equality_statement::= [ label_identifier ":" ]
                                term_expression "=" term_expression
                                [ simple_justification ]
                                iterative_equality_step
                                { iterative_equality_step } ";" ;
iterative_equality_step     ::= ".=" term_expression
                                [ simple_justification ] ;
simple_justification        ::= "by" references ;
```

`ThenStatement` is a syntax-only wrapper that owns the `then` token and one
linkable statement child. The parser does not desugar `then`, does not attach
the previous statement semantically, and does not rewrite `hence` into
`then thus`. Case reasoning is spec-valid linkable syntax but its concrete
statement nodes are owned by parser task 20, so task 19 leaves `then per cases`
on the deferred statement-placeholder path rather than rejecting it as an
invalid `then` modifier. A `then` before an implemented standalone statement
such as `let` is rejected with `MissingStatement` recovery under
`ThenStatement`; the following standalone statement remains available as the
next statement boundary.

`ConclusionStatement` owns `thus` or `hence`, one `Proposition`, an optional
explicit `JustificationClause`, optional recovery, and the semicolon when
present. Because Chapter 15 defines simple justifications as optional, a
conclusion without an explicit `by` tail remains syntactically accepted. If an
explicit `by` tail is present, the conclusion uses the task-17 justification
surface; computation justifications are accepted here because `conclusion`
uses the general `justification` production rather than `simple_justification`.
Full `proof ... end` justification blocks land in task 22.

`IterativeEqualityStatement` owns an optional label and colon, the first left
term, `=`, the first right term, an optional simple citation
`JustificationClause`, one or more `IterativeEqualityStep` children, optional
recovery, and the semicolon when present. Each `IterativeEqualityStep` owns
the `.=` token, one term expression, and an optional simple citation
`JustificationClause`. Computation justifications are not accepted in
iterative equality because the Chapter 15 production uses
`simple_justification` for every step.

G-AUD-010 dispatch is resolved as follows: the parser constructs
`IterativeEqualityStatement` only when a top-level `.=` continuation follows
the first equality. A justified equality with no `.=` continuation, such as
`x = y by A;`, remains a `CompactStatement`. The same rule applies to label
and `then` variants: `A1: x = y by A;` is compact, while
`A1: x = y by A .= z by B;` is iterative.

Task 19 recovery reuses existing diagnostics. Missing conclusion propositions
or invalid `then` linkable statements use `MalformedFormulaExpression` plus
`MissingFormula` or `MissingStatement` recovery. Missing or malformed equality
terms and `.=` step terms use `MalformedTermExpression` plus `MissingTerm`.
Malformed explicit citation tails use `MalformedJustification` plus task-17
justification recovery. Malformed statement tails synchronize at semicolon,
EOF, or the next statement/item boundary and preserve skipped source under
`SkippedToken` recovery when tokens must be skipped.

Task 19 tests must pin: `thus` with labels and explicit references, `hence`
without an explicit `by`, `then` wrapping compact/conclusion/current
introduction statements, rejection of `then` before standalone statements,
iterative equality with one and multiple `.=` steps, the compact-versus-
iterative boundary for `x = y by A;` versus `x = y by A .= z by B;`, label
and `then` variants of that boundary, malformed conclusion propositions,
missing iterative-equality terms, disallowed computation justifications inside
iterative equality, active parse-only pass/fail corpus coverage, and
traceability to Chapter 15 §15.4.1, §15.4.2, §15.7, §15.8, and §15.9.1.

## Task 20: Block Statements

Parser task 20 continues mizar-syntax S-013 with concrete syntax nodes for
Chapter 15 reasoning blocks. It upgrades the task-19 deferred `then per cases`
placeholder path to a `ThenStatement` that wraps `CaseReasoningStatement` when
the case-reasoning body is otherwise parseable.

```ebnf
statement_item              ::= ... | now_statement | hereby_statement
                              | case_reasoning_statement ;
linkable_statement          ::= ... | case_reasoning_statement ;
standalone_statement        ::= ... | now_statement | hereby_statement ;
now_statement               ::= [ label_identifier ":" ] "now"
                                reasoning_body "end" ";" ;
hereby_statement            ::= "hereby" reasoning_body "end" ";" ;
case_reasoning_statement    ::= "per" "cases"
                                [ simple_justification ] ";"
                                ( case_list | suppose_list | empty_branch_list ) ;
case_list                   ::= case_item { case_item } ;
suppose_list                ::= suppose_item { suppose_item } ;
empty_branch_list           ::= /* accepted only for fragment recovery */ ;
case_item                   ::= "case" ( proposition | conditions ) ";"
                                reasoning_body "end" ";" ;
suppose_item                ::= "suppose" ( proposition | conditions ) ";"
                                reasoning_body "end" ";" ;
reasoning_body              ::= { statement } ;
```

The parser keeps block reasoning syntax-only. `NowStatement` owns an optional
label and colon, the `now` token, zero or more nested statement nodes, the
closing `end`, optional recovery, and the closing semicolon when present.
`HerebyStatement` has the same block-body shape without a label. `CaseItem` and
`SupposeItem` own their branch keyword, either a `Proposition` or a
`ConditionList` (selected by a leading `that`), the header semicolon, zero or
more nested statement nodes, the branch-closing `end`, optional recovery, and
the closing semicolon when present. `CaseReasoningStatement` owns `per`,
`cases`, an optional simple citation `JustificationClause`, the header
semicolon, and source-ordered homogeneous `CaseItem` children or homogeneous
`SupposeItem` children. Once the first branch kind is visible, the other branch
keyword is a statement boundary outside the current case-reasoning node; the
parser must not silently mix `case` and `suppose` lists.

Chapter 15's prose and examples include `per cases;`, while the complete EBNF
summary prints an unbracketed `simple_justification`. Grammar audit
G-AUD-011 records that nonblocking inconsistency. The parser surface accepts
both `per cases;` and `per cases by A;`, and it does not diagnose a branchless
`per cases;` fragment because active parse-only fixtures may exercise statement
fragments outside a complete proof. The parser still preserves any following
`case` or `suppose` branches when they are present.

Task 20 recovery reuses existing diagnostics. Missing block `end` tokens use
`MissingEnd` recovery plus `MissingEnd` diagnostics with the block opener as a
secondary anchor. Missing semicolons after block `end` or after case headers
use `MissingSemicolon`. Missing case/suppose propositions use
`MalformedFormulaExpression` plus `MissingFormula`. Malformed block tails
synchronize at semicolon, `end`, EOF, or the next statement/item boundary and
preserve skipped source under `SkippedToken` recovery when tokens must be
skipped.

Task 20 tests must pin: labelled `now` blocks, `hereby` blocks, nested
statements inside block bodies, `per cases` with `case` branches, `per cases`
with `suppose` branches, rejection/recovery for mixed branch-list keywords,
`then per cases`, rejection of `then now` / `then hereby`, optional simple `by`
after `per cases`, rejection of `by computation(...)` after `per cases`, branch
headers with proposition and condition-list forms, missing branch/body `end`
recovery, missing branch-header semicolon recovery, active parse-only pass/fail
corpus coverage, and traceability to Chapter 15 §15.4.3, §15.6.1, §15.6.2,
§15.6.3, §15.8, and §15.9.1.

### Task 21: Local Definitions

Task 21 completes the S-013 statement-node bucket by making Chapter 15 inline
definitions concrete statement nodes. The parser accepts the standalone
statement forms only; `then deffunc` and `then defpred` remain invalid because
Chapter 15 keeps inline definitions out of `linkable_statement`.

```ebnf
standalone_statement        ::= ... | inline_functor_definition
                                   | inline_predicate_definition ;
inline_functor_definition   ::= "deffunc" identifier "(" [ typed_parameters ] ")"
                                "->" type_expression "equals"
                                term_expression ";" ;
inline_predicate_definition ::= "defpred" identifier "(" [ typed_parameters ] ")"
                                "means" formula ";" ;
typed_parameters            ::= typed_parameter { "," typed_parameter } ;
typed_parameter             ::= identifier ( "being" | "be" ) type_expression ;
```

`InlineFunctorDefinition` owns the `deffunc` keyword, a definition-name slot,
parameter parentheses, zero or more source-ordered `TypedParameter` children
separated by comma tokens, the `->` token, one return `TypeExpression` or
`MissingTypeExpression` recovery, the `equals` keyword, one `TermExpression` or
`MissingTerm` recovery, optional malformed-tail recovery, and the final
semicolon when present. `InlinePredicateDefinition` owns the same head shape
with the `defpred` keyword, the `means` keyword, and one `FormulaExpression` or
`MissingFormula` recovery. The definition-name slot is either the written
identifier token or `MissingTerm` recovery. `TypedParameter` owns one parameter
identifier token when present, optional `be` or `being` when written, and a
`TypeExpression` or `MissingTypeExpression` recovery. If the binder keyword is
missing but a type can be parsed before a parameter-list delimiter, the parser
keeps that type under the `TypedParameter` and diagnoses the missing binder;
otherwise it inserts `MissingTypeExpression` at the delimiter.

The parser treats `->`, `equals`, and `means` as inline-definition delimiters:
they stop type, term, and formula expression parsing/recovery at top level but
do not become expression operators. Inline definition parsing remains purely
syntactic. It does not expand definitions, validate captured variables, check
parameter guard satisfaction, introduce scope bindings, or classify later
applications of `deffunc` / `defpred` names.

Task 21 recovery reuses existing diagnostics. Missing definition names use
`MalformedTermExpression` plus `MissingTerm` recovery. Missing semicolons use
`MissingSemicolon`; missing `(`, `)`, `->`, `equals`, or `means` delimiters use
the closest existing malformed type/term/formula diagnostic while preserving
the inline-definition node when recovery can continue. Missing parameter and return types use
`MalformedTypeExpression` plus `MissingTypeExpression`; missing functor bodies
use `MalformedTermExpression` plus `MissingTerm`; missing predicate bodies use
`MalformedFormulaExpression` plus `MissingFormula`. Malformed parameter lists
and definition tails synchronize at `,`, `)`, `->`, `equals`, `means`,
semicolon, `end`, the next statement boundary, the next item boundary, or EOF.

Task 21 tests must pin: `deffunc` with typed parameters, zero-argument
`deffunc`, `defpred` with typed parameters, zero-argument `defpred`, use inside
reasoning bodies, rejection of `then deffunc` / `then defpred`, missing
definition names, missing parameter type binders or types, missing `)`, missing
`->`, missing return type, missing `equals`, missing functor body, missing
`means`, missing predicate body, missing semicolon, active parse-only pass/fail
corpus coverage, and traceability to Chapter 15 §15.2.3, §15.2.4, and §15.9.1.

### Task 22: Theorems And Proofs

Task 22 completes the S-014 theorem/proof increment by replacing represented
theorem/lemma formula and proof tails with concrete item nodes. The parser
accepts the canonical Chapter 16 theorem item shape and remains syntax-only:
status tokens are preserved but not validated, references are not resolved,
and proof obligations or theorem validity are not checked.

```ebnf
theorem_item     ::= [ theorem_status ] theorem_role label_identifier ":"
                     formula [ justification ] ";" ;
theorem_status   ::= "draft" | "open" | "assumed" ;
theorem_role     ::= "theorem" | "lemma" ;
justification    ::= justification_clause | proof_block ;
proof_block      ::= "proof" reasoning "end" ;
reasoning        ::= { statement } ;
```

`TheoremItem` and `LemmaItem` own optional status tokens, the role token, a
label identifier or `MissingTerm`, the colon token when present, a
`FormulaExpression` or `MissingFormula`, an optional `JustificationClause` or
`ProofBlock`, optional recovery, and the final semicolon when present. A
visibility wrapper (`public` / `private`) owns its `VisibilityMarker` and wraps
the concrete theorem or lemma target; notation targets continue through the
existing placeholder path until their own item grammar lands.

`ProofBlock` owns `proof`, nested concrete statement nodes parsed by the
reasoning-body parser, optional recovery including `MissingEnd`, and `end` when
present. The following semicolon belongs to the enclosing theorem item or
statement. Task 22 admits `ProofBlock` as a full justification tail on
theorem/lemma items and on already-concrete statement hosts whose canonical
grammar uses `justification`: `ConclusionStatement` and `CompactStatement`.
Hosts whose grammar uses `simple_justification` (`let`, `consider`, iterative
equality steps, and `per cases`) continue to accept only task-17 `by` clauses.
Task 47 separately admits `ProofBlock` through `reconsider_tail`.

The concrete theorem path intentionally keeps short legacy fragments such as
`theorem T;` as token-preserving placeholders, because earlier parser skeleton
tests use them as generic item boundaries. Represented theorem shapes begin
with either a colon, a label-colon pair, or a missing-colon form where a formula
start is visible after the label. Formula payloads containing predicate
template arguments stayed placeholders until task 31 / S-016, which now
represents them when the theorem host is otherwise concrete.

Task 22 recovery reuses existing diagnostics. Missing theorem labels use
`MalformedTermExpression` plus `MissingTerm`. Missing colons and formulas use
`MalformedFormulaExpression`; missing formulas insert `MissingFormula`. Missing
proof `end` tokens insert `MissingEnd` with `MissingEnd` diagnostics. The
parser synchronizes theorem/proof tails at semicolons, `end`, the next
statement or item boundary, case/suppose branch keywords, or EOF, and must not
swallow the following theorem item after a missing proof end.

Task 22 tests must pin: theorem and lemma items, status tokens, visibility
wrapping of theorem targets, `by` and `by computation` theorem justifications,
full theorem proof blocks, proof-body statement wiring, statement-level proof
justifications on conclusions and compact statements, missing label / colon /
formula / proof-end recovery, active parse-only pass/fail corpus coverage, and
traceability to Chapter 16 §16.2, §16.4.1, §16.5, and Chapter 20 §20.9.2.

### Task 23: Definition Blocks And Attribute Definitions

Task 23 starts S-015 by making the shared `definition ... end;` container
concrete and adding the first concrete definition content kinds. The parser
stays syntax-only: it does not introduce symbols, resolve attributes, check
correctness obligations, classify template declarations semantically, or
validate proof bodies beyond the already-concrete statement/proof grammar.

```ebnf
definition_block       ::= "definition" { definition_content } "end" ";" ;
definition_content     ::= definition_parameter_decl
                         | assumption
                         | correctness_condition
                         | attr_def
                         | [ visibility ] theorem_item
                         | placeholder_definition_content ;

definition_parameter_decl ::= "let" definition_qualified_vars
                              [ definition_parameter_constraint ] ";" ;
definition_parameter_constraint ::= "such" conditions
                                  | "such" "that" formula
                                    ( "by" references | proof_block )
                                  | "by" references ;

attr_def               ::= "attr" label ":" subject "is" attr_pattern
                           "means" formula_definiens ";" ;
attr_pattern           ::= [ param_prefix ] attribute_def_name ;
formula_definiens      ::= formula
                         | formula_case { "," formula_case }
                           "otherwise" formula ;
formula_case           ::= formula "if" formula ;

correctness_condition  ::= ( "existence" | "uniqueness" | "coherence"
                           | "compatibility" | "consistency"
                           | "reducibility" )
                           [ justification ] ";" ;
```

`DefinitionBlockItem` owns the `definition` token, source-ordered definition
content nodes, the closing `end` token or `MissingEnd`, and the final semicolon
when present. Supported concrete content has grown across the paired parser
tasks: ordinary `let` parameters with `definition_qualified_vars`, assumption
statements, correctness-condition clauses, attribute/predicate/functor/mode
definitions, redefinitions, property clauses, structures, registrations,
notation aliases, theorem/lemma items, visibility-wrapped theorem targets, and
task-35 annotation wrappers. Template-like parameters such as `let T be type;`
use the task-31 template surface where applicable.

`DefinitionParameter` reuses `QualifiedVariableSegment`, `ConditionList`,
`JustificationClause`, and `ProofBlock` where the specification permits them.
The parser deliberately keeps template-ambiguous binders as placeholders
instead of inventing AST shape for the open definition/template ambiguity.

`AttributeDefinition` owns the `attr` keyword, label, colon, subject token,
`is`, an `AttributePattern`, `means`, a `FormulaDefiniens`, recovery nodes, and
the terminating semicolon. `AttributePattern` preserves an optional task-8
`ParameterPrefix` and a constructor-name-shaped attribute name; arbitrary
operator-like user-symbol spellings are not attribute names.
`FormulaDefiniens` owns either one `FormulaExpression` or a list of
`FormulaCase` nodes separated by commas, plus a required `otherwise` formula.
`FormulaCase` owns the value formula, `if`, and the condition formula.

`CorrectnessCondition` owns one of the correctness keywords and an optional
general justification. Empty simple justifications such as `existence;` are
valid and do not create a recovery node. Ordinary `by` references,
`by computation(...)`, and full proof blocks are accepted because the
specification's `correctness_condition` tail uses `justification`.

A bare leading `let` keeps unannotated `let` and `assume` statements in a
`uniqueness proof`. At the first other introduction or standalone diagnostic,
look ahead once without consuming tokens. Skip attachment annotations and complete
nested blocks. Require a same-depth `end;` before a declaration, correctness clause,
item, unrelated case branch or EOF. Check for nonempty, matched parentheses on
`@eval` and `@show_type`. Read each diagnostic as a separate proof statement.
When a block is unclosed, apply the same local check even to a bare leading
`let` with a tentative proof close, including inside an unclosed definition.
Keep definition synchronization on an uncertain close or incomplete annotation.
Token balance alone cannot certify a proof. A fresh `definition`, including its
annotation prefix, ends recovery of the enclosing definition without consuming
the new item. A theorem remains legal definition content.

Task 23 recovery reuses existing diagnostics. Missing attribute labels,
subjects, and patterns use `MalformedTermExpression` plus `MissingTerm`.
Missing `means` or formula definiens uses `MalformedFormulaExpression` plus
`MissingFormula`. Malformed correctness-condition tails use
`MalformedJustification` and skipped-token recovery. Missing definition `end`
uses `MissingEnd`; duplicate pre-pass missing-end diagnostics are suppressed
when the concrete parser inserts the corresponding recovery node. Definition
content recovery synchronizes at semicolons, `end`, the next recognized
definition-content start, or EOF, and unsupported content placeholders scan
through nested block-like constructs with the same contextual block rules as
top-level placeholders.

Task 23 tests must pin: concrete definition blocks, ordinary definition
parameters, placeholder preservation for template-ambiguous content, attribute
definitions with single-formula bodies and formula-definiens cases with
`otherwise`, correctness conditions with empty / reference / computation /
proof justifications, assumption content, direct theorem/lemma content, visible
theorem/lemma content inside definitions, malformed attribute/correctness
recovery, active parse-only pass/fail corpus coverage, and traceability to
Chapter 6 §6.2 / Appendix A.6, Chapter 16 §16.2 / §16.6 / Appendix A.16, and
Chapter 20 §20.9.2.

### Task 24: Predicate Definitions

[Target under #32](../../../spec/en/09.predicates.md#910-complete-syntax-ebnf). New predicate and alternative notation heads use `pred_pattern`. Redefinitions and original predicate patterns use `pred_reference_pattern`. Accept reserved `in` only in a complete predicate role, including as an explicit logical actual (§16), an alias, or a qualified original/redefinition such as `core.in`. Activate an alias only after its definition is complete. This syntax does not register reserved `in` or its loci. Keep Template loci distinct from actuals, and preserve correctness/property suffixes under §§9, 12. Reject fixed predicate declarations, qualified new names, and `func in`. Never widen the functor matcher. The earlier recovery and fixture results are historical.

Task 24 adds the `pred ... means ...;` definition form inside the task-23
`DefinitionBlockItem` container. The parser stays syntax-only: it does not
introduce predicate symbols, resolve overloads, decide phrase-pattern roles,
check parameter typing, prove predicate properties, or classify template
definitions.

```ebnf
definition_content     ::= ... | pred_def | [ visibility ] pred_def ;

pred_def               ::= "pred" label ":" pred_pattern
                           "means" formula_definiens ";" ;
pred_pattern ::= [ loci ] def_predicate_symbol [ template_loci ] [ loci ] ;
pred_reference_pattern ::= [ loci ] { namespace_segment "." } predicate_symbol [ template_loci ] [ loci ] ;
loci                   ::= locus_list | "(" locus_list ")" ;
locus_list             ::= locus { "," locus } ;
locus                  ::= identifier ;
template_loci          ::= "[" locus_list "]" ;
def_predicate_symbol ::= identifier | user_symbol | "in" ;
predicate_symbol ::= def_predicate_symbol ;
```

`PredicateDefinition` owns the `pred` keyword, label identifier or
`MissingTerm`, colon, `PredicatePattern`, `means`, task-23 `FormulaDefiniens`,
optional recovery, and the semicolon when present. Definition-local
`public pred` and `private pred` are represented with the existing `VisibleItem`
and `VisibilityMarker` wrapper around the concrete predicate definition. Other
visible definition kinds remain with their owning tasks.

`PredicatePattern` preserves raw source-order pattern tokens instead of
recording left-loci / predicate-symbol / right-loci roles. To avoid accepting
arbitrary balanced tokens, the parser accepts the raw span only when it can
match `pred_pattern` under at least one syntactic split: `loci` must be a
non-empty identifier comma-list, optionally parenthesized; `template_loci` is
at most one bracketed non-empty identifier comma-list; and the
`def_predicate_symbol` accepts reserved `in` or an identifier, user-symbol, or
lexeme-run head. A fresh mixed predicate declaration such as `c=` can span
contiguous token pieces while preserving their original token nodes and spans.
Whitespace, structural delimiters, and the ordinary locus/template rules bound
that range. Reference and functor patterns keep their existing token boundaries;
this recognition remains syntax-only.
Empty groups, dangling commas, adjacent loci groups, multiple bracket groups, and unsupported tokens recover as malformed predicate patterns. Task 24's recovery on `in`, `=`, and `<>` is historical. The current complete predicate pattern accepts reserved `in`, while `=` and `<>` remain excluded as declaration symbols.

Template-loci tokens may be preserved in `PredicatePattern`, but task 24 does
not activate template-definition fixtures, add template-specific AST nodes, or
classify `definition ... end;` blocks as template definitions. After a
template-ambiguous parameter such as `let T be type;`, the definition block
continues to preserve subsequent content as placeholders under G-AUD-006.

Task 24 recovery reuses task-23 definition-content synchronization. Missing
predicate labels and malformed predicate patterns use `MalformedTermExpression`
plus `MissingTerm`; missing `means`, missing formula-definiens bodies, missing
formula cases, and missing `otherwise` bodies use
`MalformedFormulaExpression` plus `MissingFormula`; malformed predicate
definition tails may be skipped to semicolon, `end`, the next definition-content
start, or EOF.

Task 24 tests pin ordinary predicate definitions, raw phrase/infix and multi-loci patterns, imported symbols, formula definiens cases, definition-local visibility, template-loci preservation without template classification, reserved `in` acceptance in complete predicate/reference roles, fixed `=` / `<>` and qualified-new-name rejection, malformed recovery, active pass/fail coverage, and Chapter 9 traceability.

### Task 25: Functor Definitions

Task 25 adds the `func ... -> ... means|equals ...;` definition forms inside
the task-23 `DefinitionBlockItem` container. The parser remains syntax-only:
it does not introduce functor symbols, resolve overloads, check return-type
subtyping, prove existence/uniqueness, evaluate `it`, or classify template
definitions.

```ebnf
definition_content     ::= ... | func_def | [ visibility ] func_def ;

func_def               ::= "func" label ":" func_pattern
                           "->" type_expression
                           ( "means" formula_definiens
                           | "equals" term_definiens ) ";" ;
func_pattern           ::= [ loci ] functor_symbol
                           [ template_loci ] [ loci ] ;
loci                   ::= locus_list | "(" locus_list ")" ;
locus_list             ::= locus { "," locus } ;
locus                  ::= identifier ;
template_loci          ::= "[" locus_list "]" ;
functor_symbol         ::= identifier | user_symbol ;
term_definiens         ::= term_expression
                         | term_case { "," term_case }
                           "otherwise" term_expression ;
term_case              ::= term_expression "if" formula ;
```

`FunctorDefinition` owns the `func` keyword, label identifier or
`MissingTerm`, colon, `FunctorPattern`, `->`, a return `TypeExpression` or
`MissingTypeExpression`, the body keyword (`means` or `equals`), either a
task-23 `FormulaDefiniens` or a task-25 `TermDefiniens`, optional recovery, and
the semicolon when present. Definition-local `public func` and `private func`
use the existing `VisibleItem` / `VisibilityMarker` wrapper around the concrete
functor definition. Correctness-condition clauses following a functor remain
separate definition-content nodes, as established by task 23.

`FunctorPattern` preserves raw source-order pattern tokens instead of
recording left-loci / functor-symbol / right-loci roles. The parser accepts a
raw span when it can match the canonical single-symbol `func_pattern` under at
least one syntactic split. It also accepts the documented Chapter 10 circumfix
surface shape with two functor-symbol tokens bracketing a non-empty loci list,
preserving the raw tokens without assigning semantic roles. `loci` must be a
non-empty identifier comma-list, optionally parenthesized; `template_loci` is
at most one bracketed non-empty identifier comma-list; and a functor-symbol
token is exactly one identifier, active user-symbol, or lexeme-run token.
Active parse-only source fixtures exercise imported symbolic functor tokens;
the lexeme-run case keeps the parser-token boundary ready for fresh symbolic
functor definitions once the frontend has a definition-symbol lexing context.
Empty groups, dangling commas, adjacent loci groups, multiple bracket groups,
and unsupported tokens recover as malformed functor patterns.

`TermDefiniens` mirrors `FormulaDefiniens` for `equals` bodies. It owns either
one `TermExpression` or source-ordered `TermCase` children separated by comma
tokens plus a required `otherwise TermExpression`. `TermCase` owns a value
`TermExpression`, `if`, and a condition `FormulaExpression`.

Template-loci tokens may be preserved in `FunctorPattern`, but task 25 does not
activate template-definition fixtures, add template-specific AST nodes, parse
schema functor parameters, or classify `definition ... end;` blocks as
template definitions. After a canonical schema-functor parameter such as
`let F be func(T) -> S;`, the definition block continues to preserve
subsequent content as placeholders under G-AUD-006.

Task 25 recovery reuses task-23 definition-content synchronization. Missing
functor labels, malformed functor patterns, missing `equals` term bodies,
missing term cases, and missing `equals ... otherwise` term bodies use
`MalformedTermExpression` plus `MissingTerm`. Missing return types use
`MalformedTypeExpression` plus `MissingTypeExpression`. Missing colons, `->`
delimiters, body keywords, `means` formula bodies, formula cases,
`means ... otherwise` formula bodies, and `TermCase` condition formulas use
`MalformedFormulaExpression` plus `MissingFormula` where a formula child must
be inserted. When the body keyword is missing, the parser preserves the next
parseable branch by choosing `FormulaDefiniens` if the current token can start
a formula and otherwise choosing `TermDefiniens` if the current token can start
a term; if neither branch can start, it inserts a missing formula body as the
canonical recovery child and synchronizes. Malformed functor definition tails
may be skipped to semicolon, `end`, the next definition-content start, or EOF.

Task 25 tests must pin: ordinary `means` and `equals` functor definitions, raw
identifier, prefix, postfix, infix, parenthesized-argument, circumfix,
imported symbolic, and parser-token lexeme-run symbolic functor patterns, term
definiens cases with `otherwise`, formula definiens reuse for `means`,
definition-local visibility, template-loci token preservation without
template-definition classification, placeholder preservation after canonical
schema-functor parameters, malformed pattern/colon/arrow/return/body-keyword/
body recovery, active parse-only pass/fail corpus coverage, and traceability
to Chapter 10 §10.1 / §10.3 / §10.5 / §10.6 / §10.8 / §10.13.

### Task 26: Mode Definitions

Task 26 adds canonical `mode ... is ...;` definitions inside the task-23
`DefinitionBlockItem` container. The parser remains syntax-only: it does not
introduce mode symbols, distinguish semantic radix types from mode or structure
types, prove existence, prove sethood, validate dependent-mode parameters, or
accept the legacy `means` mode-definition body.

```ebnf
definition_content     ::= ... | mode_def | [ visibility ] mode_def ;

mode_def               ::= "mode" label ":" mode_pattern
                           "is" type_expression ";"
                           [ mode_property ] ;
mode_pattern           ::= mode_def_name [ type_params ] ;
mode_def_name          ::= constructor_name ;
type_params            ::= ( "of" | "over" ) type_parameter_list
                         | "[" type_parameter_list "]" ;
type_parameter_list    ::= identifier { "," identifier } ;
mode_property          ::= "sethood" [ justification ] ";" ;
```

`ModeDefinition` owns the `mode` keyword, label identifier or `MissingTerm`,
colon, `ModePattern`, `is`, a body `TypeExpression` or
`MissingTypeExpression`, the first semicolon when present, and an optional
`ModeProperty` when a following `sethood` property immediately belongs to the
mode definition. Definition-local `public mode` and `private mode` use the
existing `VisibleItem` / `VisibilityMarker` wrapper around the concrete mode
definition.

`ModePattern` preserves raw source-order tokens for the
`mode_def_name [ type_params ]` span. The mode definition name must be exactly
one ordinary identifier or readable hyphenated constructor-name token. Type
parameters are one optional non-empty identifier comma-list introduced by `of`
or `over`, or one optional bracketed non-empty identifier comma-list. Empty
parameter lists, dangling commas, multiple parameter groups, arbitrary
user-symbol / lexeme-run tokens, and unsupported tokens recover as malformed
mode patterns. The AST does not record whether a parameter list is semantically
dependent, over a structure, or otherwise valid.

The mode body reuses task-8 `TypeExpression` for the Chapter 7
attribute-chain plus radix-type surface. That representation preserves the
attribute chain and type head syntactically; resolver and semantic phases own
the distinction between radix, mode, and structure heads. A `mode_property`
owns `sethood`, an optional explicit general justification (`by`,
`by computation(...)`, or `proof ... end`), optional recovery, and the property
semicolon. An immediate semicolon creates no justification or recovery node.
Standalone `sethood` or other property clauses that do not
immediately follow a mode definition remain outside this task and are preserved
as later property-content shapes.

Task 26 recovery reuses task-23 definition-content synchronization. Missing
mode labels and malformed mode patterns use `MalformedTermExpression` plus
`MissingTerm`. Missing body types after `is` use `MalformedTypeExpression`
plus `MissingTypeExpression`. Missing colons, missing `is` delimiters, and
malformed definition tails use the existing formula/term recovery diagnostics
for delimiter or tail preservation. Missing semicolons continue at `sethood`,
the next definition-content start, `end`, or EOF. Non-semicolon material without
a valid `by` / `proof` justification emits `MalformedJustification`; bare
`sethood;` is valid. Malformed property tails may be
skipped to the property semicolon, the next definition-content start, `end`, or
EOF.

Task 26 tests must pin: ordinary canonical `is` mode definitions, readable
hyphenated constructor-name mode definitions, attribute chains in mode bodies,
`of`, `over`, and bracketed type-parameter lists, definition-local visibility,
`sethood` clauses with citation, computation, and proof justifications, rejection of legacy
`means` mode bodies as recovered syntax, malformed label/colon/pattern/`is`/
body/semicolon/property-justification recovery, active parse-only pass/fail
corpus coverage, and traceability to Chapter 7 §7.2 / §7.6 / §7.7 / §7.8 /
§7.8.1.

### Task 27: Redefinitions And Notation Aliases

Task 27 adds the spec-defined redefinition forms and the symbol-management
alias forms. The parser remains syntax-only: it does not resolve the previous
definition being redefined, prove coherence, decide overload membership,
classify alias patterns by active symbol kind, or create synonym/antonym
semantic facts.

```ebnf
definition_content     ::= ... | [ visibility ] redefine_attr
                         | [ visibility ] redefine_pred
                         | [ visibility ] redefine_func
                         | [ visibility ] notation_alias_decl ;
declaration            ::= ... | [ visibility ] notation_decl ;

redefine_attr          ::= "redefine" "attr" label ":" subject "is"
                           attr_pattern "means" formula_definiens ";"
                           coherence_tail ;
redefine_pred ::= "redefine" "pred" label ":" pred_reference_pattern
                           "means" formula_definiens ";"
                           coherence_tail ;
redefine_func          ::= "redefine" "func" label ":" func_pattern
                           "->" type_expression
                           ( "means" formula_definiens
                           | "equals" term_definiens ) ";"
                           coherence_tail ;
coherence_tail         ::= "coherence" [ "with" label ] [ justification ] ";" ;

notation_decl          ::= operator_decl | notation_alias_decl ;
notation_alias_decl    ::= synonym_def | antonym_def ;
synonym_def            ::= "synonym" notation_pattern
                           "for" notation_pattern ";" ;
antonym_def            ::= "antonym" notation_pattern
                           "for" notation_pattern ";" ;
notation_pattern       ::= raw tokens accepted up to top-level "for",
                           semicolon, definition boundary, or item boundary ;
```

Task 36 covers the mandatory label and earlier unqualified pattern. Its result gives no coverage of the qualified reference target above. For the predicate branches of the raw notation spans use A.11's `alt_pattern` versus `original_pattern` and their antonym counterparts.

`AttributeRedefinition`, `PredicateRedefinition`, and `FunctorRedefinition`
reuse the task-23 through task-25 pattern and definiens parsers where the
grammar is identical, then own a mandatory `CoherenceCondition` tail.
`AttributeRedefinition` owns `redefine`, `attr`, label, `:`, subject, `is`,
`AttributePattern`, `means`, `FormulaDefiniens`, the first semicolon when
present, and `CoherenceCondition`. `PredicateRedefinition` owns `redefine`,
`pred`, label, `:`, `PredicatePattern`, `means`, `FormulaDefiniens`, the first
semicolon, and `CoherenceCondition`. `FunctorRedefinition` owns `redefine`, `func`, label, `:`,
`FunctorPattern`, `->`, return `TypeExpression`, the selected `means` /
`equals` definiens branch, the first semicolon, and `CoherenceCondition`.
Definition-local `public` / `private` redefinitions use the existing
`VisibleItem` / `VisibilityMarker` wrapper around the concrete redefinition
node, matching Appendix A's `[ visibility ] definitional_item` shape.

`CoherenceCondition` owns `coherence`, optional `with` plus a label identifier,
an optional explicit general justification (`by` references,
`by computation(...)`, or `proof ... end`), optional recovery, and the
coherence semicolon. An immediate semicolon creates no justification or
recovery node. It is nested
under the owning redefinition rather than emitted as a standalone
`CorrectnessCondition`.

The canonical spec contains `redefine_attr`, `redefine_pred`, and
`redefine_func` productions, but no `redefine_mode` production. Task 27 treats
that absence as a local specification boundary: `redefine mode` is not
invented as a concrete node. Mode syntax participates in `synonym` / `antonym`
through raw notation patterns, and any `redefine mode` source remains
placeholder/recovery unless a later human-reviewed spec change adds such a
production.

`NotationAlias` represents both `synonym` and `antonym`, at top level and
inside definition blocks. Operator declarations remain a deferred branch of
canonical `notation_decl`; this task implements only `notation_alias_decl`.
`NotationAlias` owns the alias keyword, an alternate
`NotationPattern`, the `for` token, an original `NotationPattern`, optional
recovery, and the terminating semicolon. Definition-local and top-level
`public` / `private` aliases use the existing `VisibleItem` wrapper.
`NotationPattern` deliberately preserves each side as raw source-order tokens
instead of choosing the predicate, functor, mode, or attribute branch of
`alt_pattern` / `original_pattern`; that branch depends on symbol tables and
remains resolver-owned. The raw preservation does not relax the language
restriction: predicate and functor alias branches may contain arbitrary
user-symbol notation, while mode and attribute alias branches use
constructor-name spellings.

Task 27 recovery reuses task-23 through task-26 synchronization.
Redefinition labels, subjects, malformed raw patterns, `equals` term bodies,
and notation-pattern placeholders use `MalformedTermExpression` plus
`MissingTerm` where an inserted child is needed. Missing `redefine func`
return types use `MalformedTypeExpression` plus `MissingTypeExpression`.
Missing colons, `is`, `->`, body keywords, `means` formula bodies, formula
cases, term-case conditions, notation `for`, and the mandatory `coherence`
keyword use `MalformedFormulaExpression` plus the relevant inserted formula
when a formula child is required. Malformed non-semicolon coherence material
and `coherence with` without a label use `MalformedJustification` plus
`MissingProofStep` when a placeholder proof step is required; bare coherence
is valid. Malformed tails may be skipped to semicolon, `end`, the next
definition-content start, top-level item boundary, or EOF.

Task 27 tests must pin: attribute, predicate, and functor redefinitions with
bare `coherence;`, bare `coherence with Label;`, `coherence by ...;`, and
proof-block coherence; predicate redefinitions with the required label slot and
missing-label recovery; functor redefinitions for both `means` and `equals`;
top-level and definition-local `synonym` /
`antonym` aliases, including mode-like and attribute-like raw patterns;
visibility-wrapped redefinitions and aliases; absence of concrete
`redefine mode`; malformed pattern/body/coherence/alias recovery; active
parse-only pass/fail corpus coverage; and traceability to Chapter 6 §6.7,
Chapter 9 §9.6, Chapter 10 §10.7, Chapter 11 §11.1 / §11.6, and Appendix A.11.

### Task 28: Property Clauses

Task 28 adds syntax-only definition-content property clauses. The parser
accepts only the property keywords listed in the canonical grammar: predicate
properties from Chapter 9, functor properties from Chapter 10, and standalone
mode `sethood` from Chapter 7 / Appendix A. It does not invent `transitivity`
as a property clause because the current `doc/spec/en` property productions do
not list it. Task 28 did not implement the then-ambiguous `property_impl`
block surface. `SPEC-07-PI-PLACEMENT` later resolved that placement gap by
making the complete Chapter-7 block a top-level declaration; parser Task 48
retains the implementation and active-corpus work.

```ebnf
definition_content     ::= ... | property_item ;
property_item          ::= pred_property | func_property | mode_property ;
pred_property          ::= ( "symmetry" | "asymmetry" | "connectedness"
                           | "reflexivity" | "irreflexivity" )
                           [ justification ] ";" ;
func_property          ::= ( "commutativity" | "idempotence"
                           | "involutiveness" | "projectivity" )
                           [ justification ] ";" ;
mode_property          ::= "sethood" [ justification ] ";" ;
```

`PropertyClause` owns the property keyword, an optional explicit general
justification (`by` references, `by computation(...)`, or `proof ... end`),
optional recovery, and the property semicolon when present. An immediate
semicolon creates no justification or recovery node. A `sethood` clause
immediately following a `mode` definition is still owned by the `ModeDefinition`
as task-26 `ModeProperty`; standalone `sethood` property items use
`PropertyClause`.

Task 28 recovery reuses definition-content synchronization. Malformed
non-semicolon property justifications use `MalformedJustification` and
`MissingProofStep` where an inserted proof placeholder is needed; a bare
property keyword followed by semicolon is valid. Malformed
property tails may skip to a semicolon, `end`, the next definition-content
start, a top-level item boundary, or EOF. Missing property semicolons use
`MissingSemicolon` and continue without consuming a following definition item,
including another property clause.

Task 28 tests must pin: all canonical predicate and functor property keywords,
standalone `sethood`, omitted/citation/computation/proof justifications, preservation
of task-26 mode-attached `ModeProperty`, missing/malformed justification
recovery, missing semicolon recovery before another property item, active
parse-only pass/fail corpus coverage, and traceability to Chapter 7 §7.8.1,
Chapter 9 §9.5.1, Chapter 10 §10.6.1, and Appendix A.12.

### Task 29: Structures

Task 29 adds syntax-only structure definitions and inheritance definitions
inside definition blocks. The parser preserves structure names, type
parameters, field/property declarations, inherited targets, and explicit
field/property mappings, but it does not resolve structure identity, prove
inheritance coherence, check parent coverage, validate type narrowing, create
selector facts, or derive constructors.

```ebnf
definition_content     ::= ... | [ visibility ] struct_def
                         | [ visibility ] inherit_def ;

struct_def             ::= "struct" struct_pattern "where"
                           struct_member { struct_member } "end" ";" ;
struct_pattern         ::= struct_def_name [ type_params ] ;
struct_member          ::= field_decl | property_decl ;
field_decl             ::= "field" identifier "->" type_expression
                           [ ":=" term_expression ] ";" ;
property_decl          ::= "property" identifier "->" type_expression ";" ;

inherit_def            ::= "inherit" inherit_child "extends" parent_type
                           ( ";"
                           | "where" inherit_member { inherit_member }
                             [ inheritance_coherence ] "end" ";" ) ;
inherit_child          ::= struct_name [ type_args ] ;
parent_type            ::= struct_name [ type_args ] | "set" ;
inherit_member         ::= field_redef | property_redef ;
field_redef            ::= "field" identifier [ "->" type_expression ]
                           "from" ( identifier | "it" ) ";" ;
property_redef         ::= "property" identifier [ "->" type_expression ]
                           "from" identifier ";" ;
inheritance_coherence  ::= "coherence" [ justification ] ";" ;
```

`StructureDefinition` owns `struct`, a raw `StructurePattern`, `where`, one or
more `StructureField` / `StructureProperty` members, `end`, and the final
semicolon when present. `StructurePattern` owns source-ordered structure
definition name and parameter tokens (`of`, `over`, or bracket parameters).
The structure name is constrained to an ordinary identifier or readable
hyphenated constructor name, not an arbitrary user-symbol token.
Definition-local `public` / `private` structure definitions reuse the existing
`VisibleItem` / `VisibilityMarker` wrapper.

`StructureField` owns `field`, a field identifier, `->`, a `TypeExpression`,
an optional initializer introduced by `:=` and parsed as `TermExpression`, and
the member semicolon. `StructureProperty` owns the same member skeleton without
an initializer. The parser only checks the grammar shape and leaves selector
declaration validity and field/property uniqueness to later phases.

`InheritanceDefinition` owns `inherit`, a child `InheritanceTarget`, `extends`,
a parent `InheritanceTarget`, either the shorthand semicolon or an explicit
`where ... end;` block, and any nested redefinition/coherence nodes. An
explicit `where` block must contain at least one `FieldRedefinition` or
`PropertyRedefinition`; shorthand inheritance owns no synthetic mapping nodes.
`InheritanceTarget` preserves raw child/parent structure-like references plus
optional raw type arguments, or the parent-side `set` token, without resolving
structure/type identities. `FieldRedefinition` and `PropertyRedefinition` own
the child member name, optional narrowed `TypeExpression`, mandatory `from`,
source member name (`field ... from it` is allowed only for fields), and member
semicolon. Optional inheritance `coherence` owns an optional explicit general
justification; an immediate semicolon creates no justification or recovery
node. It does not accept task-27's redefinition-only `with` label.

Task 29 recovery uses local member synchronization inside `struct` and
explicit `inherit` blocks, plus definition-content synchronization at their
boundaries. Empty or malformed structure patterns, field/property names,
inheritance targets, field/property redefinition names, and malformed member
tails use `MalformedTermExpression` plus `MissingTerm` where an inserted raw
surface placeholder is needed. Missing member or redefinition types use
`MalformedTypeExpression` plus `MissingTypeExpression`. Malformed non-semicolon
inheritance coherence material uses `MalformedJustification` plus
`MissingProofStep`; bare coherence is valid, and `coherence with ...` is recovered rather than accepted for
inheritance. Missing member semicolons and missing outer semicolons use
`MissingSemicolon`; missing block closers use `MissingEnd`. Malformed member
tails may skip to semicolon, `field`, `property`, `coherence`, `end`, the next
definition-content start, top-level item boundary, or EOF. The frontend scope
skeleton also recognizes nested `struct ... end` and explicit
`inherit ... where ... end` ranges so parse-only fixtures do not report
spurious unmatched `end` diagnostics before parsing.

Task 29 tests must pin: structure fields and properties, `of` / `over` /
bracket parameters, field initializers, shorthand inheritance, explicit
inheritance including `extends set`, field/property redefinitions, coherence
with omitted, citation, and proof justifications, definition-local visibility wrappers,
missing names/types/semicolons, empty explicit `where` recovery, malformed
coherence recovery, active parse-only pass/fail corpus coverage, and
traceability to Chapter 5 §5.2, §5.3, §5.3.1, §5.3.2, §5.6, and Appendix A.5 /
A.12.

### Task 30: Registrations And Clusters

Task 30 adds syntax-only Chapter 17 registration blocks and definition-local
registration items. The parser preserves registration-local parameters,
existential, conditional, and functorial cluster registrations, reduction
registrations, and their syntax-level correctness conditions. It does not
compute cluster closure, infer reduced normal forms, validate reducibility, or
check proof obligations.

Production inventory:

```ebnf
declaration             ::= ... | registration_block ;
definition_content      ::= ... | [ visibility ] registration_item ;

registration_block      ::= "registration" { registration_content } "end" ";" ;
registration_content    ::= registration_parameter | registration_item ;
registration_parameter  ::= "let" qualified_variable_segments
                             [ "such" condition_list ]
                             [ "by" references ] ";" ;
registration_item       ::= cluster_registration | reduction_registration ;

cluster_registration    ::= "cluster" label ":"
                             ( existential_cluster
                             | conditional_cluster
                             | functorial_cluster ) ;
existential_cluster     ::= attributed_type ";" "existence" [ justification ] ";" ;
conditional_cluster     ::= registration_adjectives "->"
                             registration_consequent ";"
                             "coherence" [ justification ] ";" ;
functorial_cluster      ::= functorial_payload "->"
                             registration_consequent ";"
                             "coherence" [ justification ] ";" ;
registration_consequent ::= registration_adjectives "for" type_expression ;
registration_adjectives ::= registration_adjective { registration_adjective } ;
registration_adjective  ::= [ "non" ] [ param_prefix ] attribute_ref_name ;
functorial_payload      ::= application_term | operator_term
                           | bracket_functor_application ;

reduction_registration  ::= "reduce" label ":" term_expression "to"
                             term_expression ";"
                             "reducibility" [ justification ] ";" ;
```

`RegistrationBlockItem` owns `registration`, source-ordered
`RegistrationParameter` and registration-item children, optional recovery, and
the closing `end` plus semicolon when present. Registration parameters reuse
the ordinary qualified-variable segment and condition-list surfaces but only
accept syntax-local `by` references; definition-only proof-bearing constraints
remain malformed in this position.

`ExistentialRegistration` owns the `cluster` keyword, label, colon, one
attributed `TypeExpression`, the header semicolon, and an `existence`
`CorrectnessCondition`. The parser requires the type expression to start with
at least one Chapter 17 registration adjective: optional `non`, optional
parameter prefix, and an attribute name without parenthesized arguments.
Semantic checks that the type is inhabitable stay outside the parser.

`ConditionalRegistration` owns one or more registration adjectives before
`->`, one or more consequent registration adjectives, `for`, a target
`TypeExpression`, the header semicolon, and a `coherence`
`CorrectnessCondition`. A missing antecedent before `->` is malformed and
recovers as a conditional registration with a `MissingTypeExpression`
placeholder in the antecedent slot.

`FunctorialRegistration` owns a syntactically unambiguous term payload before
`->`: an application term, an operator expression surface, or a bracket
functor application. Bare identifiers/references, numerals, `it`, choice
terms, set enumerations, structure constructors, selector/update chains, and
`qua` expressions are not accepted as functorial registration payloads.
Nullary functorial registrations remain deferred because the syntax alone
cannot disambiguate them from single-adjective conditional registrations.

`ReductionRegistration` owns `reduce`, the label, colon, left
`TermExpression`, `to`, right `TermExpression`, the header semicolon, and a
`reducibility` `CorrectnessCondition`. Reducibility proof replay and equality
of normal forms remain semantic/proof work.

Each registration correctness condition may omit its explicit justification;
an immediate semicolon creates no justification or recovery node while leaving
the proof obligation to later phases.

Definition-local `public cluster`, `private cluster`, `public reduce`, and
`private reduce` use the existing `VisibleItem` / `VisibilityMarker` wrapper
around the concrete registration item. Top-level bare `cluster` / `reduce`
items remain invalid; top-level registrations must appear inside a
`registration ... end;` block.

Task 30 recovery uses registration-content synchronization. Malformed
registration parameters, missing labels or colons, missing antecedent or
consequent adjectives, unsupported functorial payloads, argument-bearing
registration adjectives, missing target types, malformed non-semicolon
correctness material, missing header semicolons, and missing block `end` delimiters
recover while preserving following registration content where possible. The
frontend scope skeleton recognizes `registration ... end` and skips `for set`
and identifier-shaped target-type occurrences such as `for T` as binder
candidates so active parse-only cases do not report spurious lexical scope
diagnostics.

Task 30 tests pin: registration-local `let`, existential clusters including
parameterized registered types, conditional clusters, functorial
application/operator/bracket clusters, compound reductions, omitted, proof,
and citation correctness conditions, definition-local visibility wrappers for registration
items, malformed definition-only `let T be type` parameters, missing labels,
missing antecedents, unsupported functorial payloads, argument-bearing
registration adjectives, malformed reducibility tails, missing
registration block ends, active parse-only pass/fail corpus coverage, and
traceability to Chapter 17 §17.2-17.6 plus Appendix A.17
registration/cluster/reduction productions, with annotation prefixes covered
separately by S-016/parser task 35.

### Task 31: Templates

Task 31 makes Chapter 18 template syntax parser-visible. Template-shaped
definition blocks are detected from leading `let` declarations and
template-only content such as theorem items, registration items, or
parameterized predicate/functor patterns. In such blocks, leading `let`
declarations become `TemplateParameter` nodes. The parser preserves ordinary
value parameters, `type` parameters with optional `extends`, `pred(...)`
parameters, `func(...) -> ...` parameters, and the same syntax-level
constraint, proof, and `by` tails used by ordinary definition parameters.
This section supersedes the earlier task-local deferred notes for template
predicate arguments, reference template arguments, and template-ambiguous
definition content; those older notes describe the state before task 31 landed.

Pattern-side brackets are represented separately from call-site actuals:
predicate and functor definition patterns own `TemplateLoci` /
`TemplateLocus`, while predicate heads, template functor applications, local
and qualified references, and grouped-reference items own `TemplateArguments`
/ `TemplateArgument`. Template arguments accept parser-visible type
expressions and complete term candidates, including attributed ordinary `qua`;
resolved bounded-type eligibility remains a consumer responsibility. The current
[actual boundary](#general-constructor-actual-boundary) owns payload selection.

The parser also accepts template-local identifier predicate heads such as
`x matches[T]` when the active lexical environment has not exported the symbol
yet, and parses `pick[T](x)` as a template functor application term before
ordinary application arguments. Reference citations such as `Ref[T]`,
`mml.foo.Th[T]`, and `mml.foo.{G[T]}` are concrete reference nodes rather than
malformed justification tails. `nest` is already represented by the task-17
`ComputationOption` surface and remains traceable for task 31.

Task 31 does not instantiate templates, bind template parameters, validate
predicate/functor actual kinds, or check template type constraints. The
formerly inactive template pass/fail seed fixtures are now active parse-only
coverage, and the chained-`iff` failure remains a formula fixity diagnostic
after template predicate arguments become concrete syntax.

### Task 32: Algorithm Blocks, Assignments, Declarations, and Claims

Current source uses scoped ghost bindings and ordinary theorem items (§20.6).
The Task 32 descriptions of `SnapshotStatement` and `ClaimBlockItem` below
apply only to historical parser inputs. Neither form is a source production.

Task 32 introduced the non-contract Chapter 20 algorithm and claim syntax
into the parser. Definition blocks now accept `algorithm` content, including
`public` / `private` visibility wrappers through `VisibleItem`. An algorithm
definition owns the source name, optional identifier-only schema suffix as
`TemplateLoci` / `TemplateLocus`, an `AlgorithmParameters` list, optional
return `TypeExpression`, an `AlgorithmBody`, and the trailing semicolon. The
schema suffix deliberately does not reuse call-site `TemplateArguments`.

The implemented body subset is `do ... end` with an
`AlgorithmStatementList` containing variable declarations, assignments and
returns. The former `SnapshotStatement` for `snapshot` is retired.
`VariableDeclaration` represents `var`, `const`,
`ghost var`, and `ghost const`, with `VariableBinding` children, optional
shared `as TypeExpression`, and optional syntax-level justifications.
`AssignmentStatement` represents ordinary and `ghost` assignment to a
syntactic `Lvalue`, preserving dotted targets without resolving selector or
namespace roles. Tuple assignment preserves parenthesized lists of at least two
identifier-only `Lvalue` children and a term RHS. Obsolete ghost assignment
remains a parser surface; Checker rejects it. `ReturnStatement` covers `return` and may own a term or
selected formula and a syntax-level justification.

The retired `ClaimBlockItem` for top-level `claim name do ... end;` used to
contain theorem/lemma items directly or through task-35 annotation wrappers.
Algorithm header and loop verification clauses are implemented by task 34, and
statement-level, algorithm-body, definition-content and registration-content
annotation prefixes are implemented by task 35. The frontend scope skeleton
recognizes algorithm headers as a single lexical block and treats
`ghost target := term;` as an assignment, so active source-level parse-only
fixtures can exercise the task-32 syntax without frontend recovery diagnostics.

### Task 33: Algorithm Control Flow

Task 33 adds parser-visible surfaces for the Chapter 20 control-flow subset:

```ebnf
if_stmt ::= "if" formula "do" algo_statement_list if_tail ;
if_tail ::= "end" ";"
          | "else" if_stmt
          | "else" algo_statement_list "end" ";" ;

while_stmt ::= "while" formula "do" algo_statement_list "end" ";" ;

for_range_stmt ::= "for" identifier "=" term_expression
                   ( "to" | "downto" ) term_expression
                   [ "step" term_expression ]
                   "do" algo_statement_list "end" ";" ;

for_collection_stmt ::= "for" identifier "in" term_expression
                        [ "processed" identifier ] "do"
                        algo_statement_list
                        "end" ";" ;

match_stmt ::= "match" term_expression "do"
               match_case+
               [ "otherwise" algo_statement_list "end" ";" ]
               "end" ";" ;
match_case ::= "case" ( term_expression | formula ) "do" algo_statement_list "end" ";" ;

break_stmt    ::= "break" ";" ;
continue_stmt ::= "continue" ";" ;
```

`IfStatement`, `WhileStatement`, `ForRangeStatement`,
`ForCollectionStatement`, `MatchStatement`, `MatchCase`, `MatchEnding`,
`BreakStatement`, and `ContinueStatement` preserve the control-flow source
shape. Branch-local `AlgorithmStatementList` parsing and malformed statement
tail recovery stop at the surrounding control-flow boundary (`else`, `case`,
`otherwise`, or `end`) so missing semicolon / inner `end`
recovery can return to the owning construct instead of swallowing the next
branch.

Concrete loop verification clauses and `assert` statements are implemented by
task 34. Task 33 recovery is now limited to malformed control-flow statements
and statement-list boundaries; task 35 handles annotation prefixes before
algorithm statements.

The frontend scope skeleton treats `match ... otherwise ... end; end;` as a
matched block shape by opening a conservative `Do` frame for an algorithm-scope
`otherwise` that immediately follows `end` or `end;`, the token shape of a
completed match `case` branch. Definition-side and other non-algorithm
`otherwise` clauses do not open scope frames.

Match patterns preserve a direct `TermExpression` or explicitly selected `FormulaExpression`; formula operand syntax follows [Task 14](#task-14-connectives-and-quantifiers), while ambiguous bare predicate/template heads remain deferred. The parameterized dispatcher preserves existing opaque, ambiguous, and Binder routes and stops the pattern probe at `do`. Its consumed-range thesis guard applies only at RHS sites; missing-pattern and formula recovery stay unchanged. Recovery-block classification recognizes identifier-led quantifier binder/tail prefixes before fallback lookahead; actual identifier-in/= loop heads keep priority and other fallback behavior remains unchanged.

### Task 34: Algorithm Verification Clauses

Task 34 adds parser-visible syntax for Chapter 20 verification clauses:

```ebnf
algorithm_def ::= ( [ "unsafe" ] "terminating" "algorithm" [ identifier ":" ] | "algorithm" ) identifier
                  [ template_loci ] algorithm_parameters [ "->" type_expression ]
                  { requires_clause } { ensures_clause } [ decreasing_clause ]
                  algorithm_body ";" ;
requires_clause  ::= "requires" formula ;
ensures_clause   ::= [ "unsafe" ] "ensures" formula [ "by" "computation" "(" computation_arguments ")" ] ;
decreasing_clause ::= "decreasing" term_list ;

while_stmt ::= "while" formula "do"
                 { loop_invariant_clause | loop_decreasing_clause }
                 algo_statement_list
               "end" ";" ;
for_range_stmt ::= "for" identifier "=" term_expression
                   ( "to" | "downto" ) term_expression
                   [ "step" term_expression ]
                   "do" { loop_invariant_clause }
                   algo_statement_list "end" ";" ;
for_collection_stmt ::= "for" identifier "in" term_expression
                        [ "processed" identifier ] "do"
                        { loop_invariant_clause }
                        algo_statement_list "end" ";" ;
loop_invariant_clause  ::= "invariant" formula [ justification ] ";" ;
loop_decreasing_clause ::= "decreasing" term_list [ justification ] ";" ;
assert_stmt ::= "assert" formula [ justification ] ";" ;
term_list ::= term_expression { "," term_expression } ;
```

`AlgorithmTerminationClause`, `AlgorithmRequiresClause`,
`AlgorithmEnsuresClause`, `AlgorithmDecreasingClause`, `LoopInvariantClause`,
`LoopDecreasingClause`, `AssertStatement`, and `TermList` preserve the clause
source shape without generating verification conditions or checking
termination. Header clauses are accepted in fixed order (`requires`, `ensures`,
then header `decreasing`), permitting repeated requires and ensures but one
decreasing clause. Out-of-order clauses and duplicate decreasing clauses recover
to the body boundary. Optional `unsafe` tokens stay inside termination or ensures
nodes. Terminating forms also work through visible definition wrappers.

Loop verification clauses are accepted only as the leading clause block after a
loop `do`. `while` accepts both `invariant` and `decreasing`; range and
collection `for` loops accept `invariant` only, so `for ... do decreasing ...;`
remains a syntax recovery case. A later `invariant` or `decreasing` after an
ordinary body statement is parsed as a misplaced algorithm statement and
recovered at the clause semicolon. Empty or dangling `decreasing` term lists
insert `MissingTerm` recovery inside the `TermList`.

### Task 35: Annotations

Task 35 makes Appendix A.21 annotation syntax parser-visible:

```ebnf
annotation_prefix      ::= library_annotation | fixed_annotation | generic_annotation ;
library_annotation     ::= "@[" annotation_label { "," annotation_label } "]" ;
annotation_label       ::= identifier [ annotation_args ] ;
fixed_annotation       ::= "@latex" "(" string_literal ")"
                         | "@suppress" "(" identifier ")"
                         | "@proof_hint" "(" proof_hint_option { "," proof_hint_option } ")"
                         | "@show_thesis"
                         | "@show_resolution" ;
generic_annotation     ::= "@" identifier [ annotation_args ] ;
annotation_args        ::= "(" annotation_arg { "," annotation_arg } ")" ;
annotation_arg         ::= identifier | numeral | string_literal ;
proof_hint_option      ::= ( "max_axioms" | "timeout" ) ":" numeral
                         | "solver" ":" ( "vampire" | "e" | "cvc5" | "z3" | "auto" ) ;
standalone_diagnostic  ::= ( "@show_type" | "@eval" ) "(" term_expression ")" ;
```

Attachable prefixes are represented by `Annotation`, `LibraryAnnotation`,
`AnnotationLabelList`, `AnnotationLabel`, `AnnotationArgumentList`,
`AnnotationArgument`, `ProofHintOptionList`, and `ProofHintOption` nodes.
The parser accepts them before visible and bare theorem/lemma items, top-level
definition/registration block items, definition content, registration
content, ordinary proof statements, and algorithm statements. Import/export prelude items are not annotation hosts
because Appendix A.12 keeps them outside
`annotated_declaration`. When a host already has a concrete syntax node, task
35 wraps the host in `AnnotatedStatement`, `AnnotatedAlgorithmStatement`,
`AnnotatedDefinitionContent`, or `AnnotatedRegistrationContent` as appropriate.

`@show_type(...)` and `@eval(...)` are standalone diagnostic annotations. They
produce `StandaloneDiagnosticAnnotation` nodes and do not attach to the next
statement. `@show_thesis` and `@show_resolution` are argumentless; an argument
list on either marker is parsed only for source-preserving recovery and reports
`MalformedAnnotation`. `@latex` requires a string-literal argument, `@suppress`
requires an identifier argument, and `@proof_hint` requires the fixed
`max_axioms`, `timeout`, and `solver` option names with their Appendix A.21
value forms. Generic annotation names and registry-specific argument meaning
remain semantic or tooling concerns.

Malformed annotation arguments, proof-hint options, empty slots, and unmatched
annotation delimiters recover with `MalformedAnnotation`. Recovery is
source-preserving and synchronizes at the surrounding item, statement, or block
boundary so a bad annotation prefix does not consume the following concrete
host.

## Public Enum Compatibility

`ParserTokenKind` is `#[non_exhaustive]` for downstream crates. The parser token
transfer vocabulary can grow as parser-facing lexing contexts gain additional
token classes, and downstream consumers should keep wildcard fallback arms.
Matches inside `mizar-parser` remain exhaustive so newly added token kinds force
local parser updates.

## Task 48: Top-Level Property Implementations

Task 48 implements the complete Chapter-7 block as a top-level declaration,
following Chapter 12 and corrected Appendix A.12 placement:

```ebnf
property_impl ::= "definition"
                  "let" identifier "be" mode_application ";"
                  "property" identifier "." identifier
                  ( "means" formula_definiens ";"
                    existence_condition uniqueness_condition
                    [ coherence_condition ]
                  | "equals" term_definiens ";" [ coherence_condition ] )
                  "end" ";" ;
```

`PropertyImplementation` directly owns the optional annotation prefix,
`definition`, the specialized `DefinitionParameter`, property owner/dot/name,
the exact `means` or `equals` keyword, its definiens, ordered correctness
conditions, and outer `end;`. The parameter is exactly one identifier with
`be` and a mode application represented by `TypeHead -> QualifiedSymbol` plus
optional `TypeArguments`; generic definition constraints and attribute-bearing
types are rejected. The parser preserves syntax only and does not resolve the
mode/property, accept proofs, or check overlap/coherence semantics.

## `PARSER-TEMPLATE-TYPEHEAD-277P1` Required Template Type Head

The central [Task contract](../../task_contracts/en/PARSER-TEMPLATE-TYPEHEAD-277P1.md)
freezes one parser grammar preservation rule: while parsing a template-shaped
definition block, the grammar-required type expression after a Fraenkel
generator's `is` may preserve a bare one-token `Identifier` as a `TypeHead`
after ordinary strict parsing fails. Its `TypeExpression` and `TypeHead` retain
the source token/range; this is not parameter binding or symbol
classification. Existing `UserSymbol` heads retain their normal
`QualifiedSymbol` shape. The fallback is absent from speculative template/type
arguments and `is`-assertion alternatives, and cannot escape the definition.

### Implementation result

The explicit required-type policy and parse-local template-definition depth
now preserve the frozen generator `Identifier` without widening ordinary or
speculative type parsing. The target produces the exact complete 57-node AST
with zero syntax diagnostics/recovery, and the three focused parser tests pass.
No binding, resolution, sethood, public API, or diagnostic-vocabulary behavior
was added; final task-closure evidence remains owned by the central contract.

## Step 5A.2 Template-Local Binder Type

The [central contract](../../task_contracts/en/STEP5A2-G1-LOCAL-NOTATION.md)
extends the same parse-local template-definition boundary to a required type
after `be`/`being` in a quantified binder. After strict parsing fails, exactly
one bare `Identifier` is preserved as `TypeHead`; speculative type positions
remain strict. No binding, type lookup,
or public parser input is added. For a prefix operator, a following bracket
group becomes `TemplateArguments` only when another term operand follows;
otherwise the bracket group remains the built-in bracket-functor operand.

## Step 5A.4 Omitted Compact Justification

The [central contract](../../task_contracts/en/STEP5A4-G3-THEN-LINKING.md)
aligns `CompactStatement` with Chapter 15 and Appendix A.15: its proposition
may be followed directly by `;` when the optional simple justification is
omitted. The same semicolon-bounded recognition applies beneath `then`, so the
wrapper owns `then` and one compact child without inventing a justification
node. Explicit justification/proof forms and invalid `then` prefixes retain
their existing parsing and local recovery.

## Step 5A.5 NotationAlias Consumer Boundary

The parser continues to consume `synonym` and `antonym` through the existing raw
`NotationAlias` tree. Its grammar, `NotationPattern` token preservation,
syntax-kind vocabulary, recovery behavior, and public API do not change. The
lexer may classify an alternative spelling from an active local original, but
the parser does not resolve that original, choose a symbol kind or overload,
assign alias semantics, or create synonym/antonym facts. Parser cache version
and cache-key ownership therefore remain unchanged; this producer-side fix is
owned by `mizar-lexer`.

## Step 5A.6 Unbracketed Type-Argument Follow Boundary

The [central contract](../../task_contracts/en/STEP5A6-G6-DEPENDENT-MODE-USE.md)
keeps `of`/`over` arguments inside the existing `TypeArguments` node while a
private, context-local follow rule leaves the enclosing `by`, `proof`, `->`,
`equals`, `means`, `st`, `holds`, or formula connective unconsumed. The rule is
checked both before another argument and after a completed argument. Comma
remains the argument separator, and the generic term-list boundary,
comprehension-generator separator, and structure-field opener are unchanged.

The parser still receives a generic `UserSymbol`; it does not resolve a mode,
check arity, or assign semantics. Existing malformed first/trailing arguments
and missing commas retain fail-closed diagnostics and recovery nodes. No AST
kind, public API, or diagnostic vocabulary changes.

## Reflected Syntax Input Boundary

§§3.3/13.10/20.1.1/20.2.5 and Appendix A own expr, Binder, contextual RHS/input, definition-label and computation grammar.
Produce syntax candidates for checker/RESOLVE33; parser enforces terminating-only labels and thesis positions in reflected/computation inputs, plus call/citation forms, while expected types, identity and reference meaning remain consumers' duties.
Lexer/frontend/syntax vocabulary extends here; optional terminating labels and evidence options and calls need source-ordered nodes and recovery.
Tests cover nested expr roles, Binder weakest/right association/whole qua, formula patterns/RHS, mixed calls and options, evidence and terminating labels. Recovery tests reject malformed expr/Binder heads, non-call arguments, non-Boolean evidence, `replay:` and partial labels.

## General Constructor Actual Boundary

**Predicate actuals under #32.** Task 31 and the type/term choice below describe existing payload handling. For generic `TemplateArgument` also retain a complete `predicate_head` candidate through its delimiter, including `core.in` and explicit instances. Preserve overlapping identifier roles until the formal slot is known. Admit a declaration reference only for a logical predicate slot (§§15, 16, 18). No proof-driven reparse and no extension to `TypeArguments`.

The outer constructor field opener bounds ordinary qua target arguments, including recursive expr of targets. Preserve the existing stop context through unbracketed of/over and required-type policies. Explicit bracket actuals pass false to the existing Binder-aware term parser so nested constructor fields stay inside their actual.

General TypeArguments and generic TemplateArgument payloads admit complete candidates from the existing term grammar (§3.3/§18.2.2/A.3/A.18), retaining its underlying limitations. This current boundary supersedes the earlier task-8/11 radix-only parser fallback and task-31 blanket attributed-qua rejection descriptions.
At each payload site, use positive term evidence before the existing consuming type parser; otherwise retain type preference, then the Binder-aware term fallback. Parse once without speculative events/diagnostics or endpoint-only validation.
A completed qualified-symbol/reference prefix followed by selector, with, qua or an active infix/postfix operator is a term; incomplete optional brackets supply no positive tail evidence. Existing named-field constructor lookahead also selects terms, including of/over constructors. An active prefix selects a term only with a following operand.
Existing application lookahead selects a term unless an attribute reference has a complete exactly matched ()[]{} span and a type continuation; active infix/postfix at that continuation defeats the attribute exception. The pure probe reuses name/prefix recognition, extends early recovery endpoints to the first balanced completion, and refuses semicolon/end/item/EOF or mismatched closers without emitting nodes. Thus attr(~ Atom) R stays a type while image(~ Atom) and image(x) ++ Other stay terms. Bare complete type-looking names and recovered builtin/attribute/expr prefixes retain existing type parsing.

Before legacy casing discrimination, bare-is probes a whole completed-ref sequence and chooses AttributeTestChain at a formula boundary only when its last ref has an argument-list close, parameter prefix or non; these cannot be a type head. Uppercase and qualified spellings use that syntax without role inference. Otherwise the existing discriminator and recovery fallback remain unchanged, preserving final bare/bracket/of/over heads and rightmost-head preference under generic IsAssertion. Completion is not term validity: consuming parsers still own holes and partial recovery; a balanced missing-comma list can stop before the completed span and leave its suffix to host recovery. Final bare-name roles and all semantic interpretation remain deferred.
General lists keep direct TypeExpression/TermExpression children; generic lists keep one TemplateArgument wrapper per payload and existing reference/predicate/functor parents. Preserve ordered tokens/ranges, missing nodes, list recovery and successor ownership. Remove the obsolete private radix-only qua route, retaining ordinary qua parsing and field-stop transport.
Raw x qua non empty R is a complete ordinary term candidate at either site; grouping is optional. Bounded-type qua_arg eligibility remains Resolver/Checker-owned: identifier/radix targets and widening evidence still apply, and syntax kind never establishes a parameter role. Unsupported semantic consumers remain fail closed/deferred.
Regression controls preserve mixed type/value ownership, task-31 wrappers, primary/operators, of/over, ordinary-qua fields and Binder formula/iterative syntax; fresh bracket value/type/recovery fixtures pin both payload sites. The derived raw attributed-qua rejection unit becomes positive syntax coverage, with separate real consumer-negative type-role/narrowing/reference tests.

## Bare algorithm failure
§20.2.6/Appendix A.20 require `fail("literal");`. `FailStatement` retains the keyword,
parentheses, string token and semicolon. Missing delimiters or a nonliteral message
receive malformed-term diagnostics; existing semicolon recovery preserves branch
boundaries and successors. Top-level failure remains rejected. Flat, nested,
terminating syntax, annotation hosts, typed views and cache replay retain coverage;
termination and ghost restrictions belong to Checker.

Attached ensures computation retains a JustificationClause containing the `by` token and ComputationJustification. Only this context accepts `run: mandatory|optional|certificate_only`; ordinary computation keeps its existing option rejection. Checker owns required mode, duplicate-option and unsafe-mode validation.

## Expr type syntax
Chapter 3.3/A3: TypeHead preserves `expr`, required `of` and a recursive TypeExpression. On an explicit `expr of` target only, retain exactly an unqualified `Identifier` token spelled `boolean` with no following dot as the raw target: emit the existing one-token `TypeHead` under a one-token `TypeExpression`, preserving the original range. The expr type-end probe mirrors this exact condition. This does not broaden Chapter 3.3 `builtin_type` (`object` / `set`), shared builtin helpers, ordinary type starts, ordinary Boolean term or template-actual parsing, `UserSymbol` `boolean`, or qualified paths. Raw spelling supplies no type identity, visibility or semantic certification. Explicit expr-led of/over actuals remain type candidates; bounded-type eligibility remains unchanged. Missing `of` and operand recovery, nested required-type policies/lookahead, placement, covariance, constructor roles and reflection retain their existing owners.

## Binder expression roots
Chapter13.10/A13 root syntax admits identifier or parenthesized2+ distinct identifier heads, then reserved |-> and a full term body. Binder roots enter set RHS, parentheses, recursive bodies, all existing delimited term lists (attribute/predicate/call/selector/bracket/enumeration), and algorithm term initializers, assignments, returns, loop inputs, measures, match scrutinees and term patterns, plus structure field defaults, named constructor/update values, comprehension mappers, deffunc bodies, named/unnamed take witnesses, reconsider values, both reduction operands and direct/case/otherwise term definiens (functor, redefinition and property equals), of/over constructor actuals, general mode/structure bracket actuals, generic-template actuals, ordinary relation/is/predicate term slots and every iterative-equality term. Qualified/operator operands and contextual formula inputs retain their existing routes; these remain syntax candidates without typing, capture or termination credit.
Preserve unary/multi arity and source order without tuple/nested desugaring. Binder is weakest/right-nested; ordinary operator parsing remains separate, body qua/restriction stays in the body, and whole-Binder qua/application/restriction uses grouping. Existing local functor activation supplies | in the new fixtures.
Probe head boundaries without events/diagnostics until an immediate arrow confirms the candidate; stop at existing semicolon/end/item/statement-keyword barriers, including inside parentheses, and leave such prefixes unconfirmed for existing parsing. Invalid confirmed head gets one MalformedTermExpression at its start and existing SkippedToken recovery over exactly the known head span; keep arrow/body in a recovered Binder. Missing body inserts MissingTerm at its delimiter without consuming it. Unconfirmed/malformed unbalanced prefixes retain existing enclosing recovery. Constructor actuals carry the existing before-field context through recursive Binder bodies and the qualified fallback; a field-list opener at body entry remains unconsumed for MissingTerm. Bracket payload selection follows the general constructor actual boundary above. Conditional if/otherwise and list comma/as/to/semicolon remain with their existing hosts. No new diagnostic/recovery vocabulary or broad host admission policy.

## Computation Replay Syntax Boundary

In an option, `evidence` is an Identifier or UserSymbol and its value must be
reserved `true` or `false`. Reject `replay:` via ordinary option recovery.
Preserve source order, spans and numeric controls. The steps-only theorem
consumer rejects evidence options with `theorems.source.invalid`. Preserve the single computation shape and use ReferenceList for mixed references in either order.
Legacy `steps` syntax grants no computation admission.

## Terminating Algorithm Label Boundary

Only terminating headers admit a label/colon before the algorithm name as original direct token children. Route name-colon headers and terminating leading-colon/adjacent-name errors through the algorithm consumer; the remaining start predicate follows its old path. Preserve visibility wrappers, template suffixes and unlabelled grammar; keep existing partial malformed-header recovery. Labels grant no citation, promotion, termination or execution credit.

## Algorithm Formula RHS Boundary

Initializers, assignments and returns use existing term parsing unless explicit prefix, builtin/is/connective or transparent grouping evidence selects FormulaExpression. On that selected formula branch only, `AlgorithmRhs` may retain a bounded bare Boolean reference as existing `TermExpression(TermReference)` after predicate priority; this adds no capture kind or standalone term-root change. At atomic and parenthesized operands, permit RHS-only `as`, or a comma only when the untouched suffix after the candidate bare reference or matched group exactly matches `, Identifier (, Identifier)* (:= | as | ;)`; stop there without probing an initializer or type. This is not a general formula-tail probe. Preserve ambiguous bare/application and Binder terms, opaque nested term contents, late/qualified/template predicate heads, complex/Binder/container right-term lists, `do not` tail ownership, binding/justification boundaries, and existing consuming recovery for unmatched groups. Check reserved thesis only within a selected formula's consumed range, using existing MalformedFormulaExpression; later proof/citation syntax is outside that range. Expected-type reflection, Boolean evaluation and general predicate interpretation remain deferred; actual bounded scope/type consumers reject formula RHS until owned.

## Explicit Computation Term Call Boundary

Identifier-token bare/dotted/template call heads select direct ApplicationTerm children beside existing options; callee TermReference preserves namespace/final-name/template children. Direct inputs retain ordinary TermExpression or positively selected FormulaExpression candidates in source order. Prefix/builtin/is/connective or transparent-group evidence selects formulas; ambiguous bare/application candidates remain terms. Naked user-predicate comma partitions and broader ordinary algorithm inputs remain deferred, without declaring them invalid.

Input context owns call commas/closers and bounded Boolean operands, preserving predicate priority in selected grouped/prefixed formulas and existing RHS/match/ordinary-call rules. Actual thus/hence ownership of the by clause permits consumed contextual thesis (also grouped/compound); proof entry resets permission for its inner statements. The first forbidden thesis per consumed argument gets existing MalformedFormulaExpression at its token. Existing operand/delimiter recovery retains enclosing calls/options and successors. Labels remain unresolved candidates; expected types, citations, reflection and execution stay with semantic owners. The bounded scope profile still rejects every explicit call with InvalidShape before its steps-only checker/Core guard.

## Structure type positions

Stored-field/property types and typed inheritance mappings reuse template type parsing for local formal names. Bracketed inheritance targets retain their TypeExpression/argument children; bare targets keep their existing surface shape. Unbracketed `of` arguments stop before builtin predicates, including the equality after `the B of x`. Existing EN20 `be`/`being` storage annotations terminate initializer parsing and retain their type child. Legacy `as` syntax remains outside this bounded semantic admission and is refused by the structure intake. These are existing forms; semantic admission remains Checker-owned.

## Transparent type aliases

Accept identifier aliases at module level and in definitions. Use the existing
Template loci and type argument parsers. Preserve identifier and dotted candidates
on alias right-hand sides and in nested arguments. Preserve them at quantified
and definition binder sites after an import or local alias declaration.
Outside a template a bare identifier without an alias source still fails at the
required binder type. Resolver owns visibility, roles and source order.
The same head check applies after attributes, in storage, and in `qua` and
choice targets. Algorithm justifications accept introductions when the
local proof end is available.

## Declaration and diagnostic boundaries

Module aliases own their prefixes, including before visibility. A prefix
without a host and an unsupported item preserved as a `PlaceholderItem` both
require diagnostics. Standalone diagnostics read a complete term, including
binders, in module, proof and Algorithm lists. Direct definition and
registration content exclude them. Interrupted arguments leave subsequent
statement and assignment heads in the enclosing list.

A property implementation is definition content (Appendix A.7 and A.12).
In a composed block, `DefinitionBlockItem` owns the parameters and siblings.
Each `PropertyImplementation` ends with its own correctness clauses. Conditional
bodies allow `consistency` before optional `coherence`. A property cannot own
`compatibility`, and an independent `compatibility` clause is diagnosed.
The original single-property block retains its flat `PropertyImplementation`
shape including the parameter and outer delimiters.
