# Appendix A. Grammar Summary

> Canonical language: English. Japanese companion: [../ja/appendix_a.grammar_summary.md](../ja/appendix_a.grammar_summary.md).

This appendix is the integrated reference grammar draft for parser and surface-AST work. The main chapters control static roles, formation, visibility, semantics and verification. This is not a directly executable Lark grammar: active notation, contextual lexical roles and precedence require the specified parser/semantic resolution. Appendix integration does not establish parser acceptance or implementation conformance.

## A.1 EBNF Conventions and Shared Aliases

The grammar uses this notation:

- `::=` defines a production.
- `"token"` is a literal token spelling. Reserved words and reserved symbols
  are listed in A.2; contextual spellings are called out where they are used.
- `[ item ]` is optional.
- `{ item }` repeats zero or more times.
- `( a | b )` groups alternatives.
- `? ... ?` describes a lexical character class.

Common aliases used to reconcile chapter-local wording:

```ebnf
(* Shared helper names. Type/value/formula roles are resolved statically. *)
label ::= label_identifier ;
nat_literal ::= numeral ;
term ::= term_expression ;
expr ::= term_expression ;
proof_block ::= proof ;
symbol_name ::= identifier | user_symbol ;
def_symbol ::= identifier | user_symbol ;
field_name ::= identifier ;
selector ::= field_name { "." field_name } ;
inline_func_name ::= identifier ;
inline_pred_name ::= identifier ;
deffunc_identifier ::= identifier ;
defpred_identifier ::= identifier ;
scheme_name ::= label_identifier ;
formula_definiens ::= formula
                    | formula_case { "," formula_case } "otherwise" formula ;
formula_case ::= formula "if" formula ;
term_definiens ::= term_expression
                    | term_case { "," term_case } "otherwise" term_expression ;
term_case ::= term_expression "if" formula ;
```

Conditional term/formula definientia require an explicit `otherwise`, including
attribute, predicate, functor and property implementations and redefinitions
that use these productions. The `otherwise` requirement applies to conditional definientia; Algorithm `if` and `match` follow Chapter 20. Shared guarded semantics follow Chapter 10, §10.12.3.

`term_expression` and `formula` are precedence-driven grammars. The productions
below remove direct left recursion where possible. Term-level user operators
and template functor applications are still parser-facing surface forms whose
binding behavior is resolved by the active operator table described in
Appendix B and Chapters 10 and 13.

## A.2 Lexical Structure

Normative reference: [Chapter 2 (Lexical Structure)](./02.lexical_structure.md).

```ebnf
(* Lexical character classes and contextual tokenization follow Chapter 2. *)
constructor_name ::= identifier | readable_constructor_name ;
whitespace ::= " " | tab | newline ;
tab ::= ? ASCII 0x09 ? ;
newline ::= ? ASCII 0x0A | 0x0D 0x0A ? ;
identifier ::= ( letter | "_" ) { letter | digit | "_" | "'" } ;
label_identifier ::= identifier ;
letter ::= "a"..."z" | "A"..."Z" ;
digit ::= "0"..."9" ;
character ::= ? any Unicode scalar value ? ;
numeral ::= digit { digit } ;
string_literal ::= dq_string | sq_string ;
dq_string ::= '"' { dq_char | escape_seq } '"' ;
sq_string ::= "'" { sq_char | escape_seq } "'" ;
dq_char ::= ? any character except '"' or '\' ? ;
sq_char ::= ? any character except "'" or '\' ? ;
escape_seq ::= "\" ( '"' | "'" | "\" ) ;
symbol_char ::= ? any ASCII graphic character except "@" and whitespace ? ;
user_symbol ::= symbol_char { symbol_char } ; (* no "::" substring; see Ch.2 *)
constructor_segment ::= ( letter | digit | "_" | "'" )
                        { letter | digit | "_" | "'" } ;
readable_constructor_name ::= constructor_segment "-"
                              constructor_segment
                              { "-" constructor_segment } ;
line_comment ::= "::" { character - newline } ( newline | eof ) ;
block_comment ::= "::=" ? characters up to the first "=::" ? "=::" ;
doc_comment ::= ":::" { character - newline } ( newline | eof ) ;
eof ::= ? end of input (zero-width) ? ;
```

Reserved words are case-sensitive and cannot be identifiers, user symbols, or
constructor names.

Reserved `in` enters predicate syntax through `def_predicate_symbol`. A.20 consumes the collection delimiter independently. No extension to `user_symbol` or `qualified_symbol`.

```text
algorithm and antonym as assert assume assumed asymmetry attr
be being break by
case cases cluster coherence commutativity compatibility computation
connectedness const consider consistency continue contradiction
decreasing deffunc definition defpred do does downto draft
else end ensures equals ex expr existence export extends
fail false field for from func
ghost given
hence hereby holds
idempotence if iff impl implies import in infix_operator inherit invariant
involutiveness irreflexivity is it
left lemma let
match means mode
nest non none not now
object of open or otherwise over
per postfix_operator pred prefix_operator private processed
projectivity proof property public
qua
reconsider reduce reducibility redefine reflexivity registration requires
reserve return right
set sethood sorry st step struct such suppose symmetry synonym
take terminating that the then theorem thesis thus to true type
uniqueness unsafe
var
where while with
```

Reserved special symbols are:

```text
,   .   ..   ;   :   :=   (   )   [   ]   {   }   .{   =   <>   &   ->   |->   .=   .*   @[   ...
```

String literals are recognized only at grammar positions that require string
arguments, including operator declarations, string-valued annotations and fail messages.
Outside those positions, quote characters participate in ordinary identifier or
user-symbol lexing.

When `.` is not consumed as a compound reserved token or an active user symbol,
the parser preserves the syntax-only surface that is visible at the current
grammar position: a `.` after an already parsed term is a selector/update
postfix, while a `.` inside a qualified-name head stays part of that qualified
surface. The resolver later applies scope-dependent selector-versus-namespace
classification as described in Chapter 2.

The hyphen used in parameterized attribute spellings such as `n-dimensional`
or `(m,n)-ary` is a contextual `param_prefix` separator, not a reserved special
symbol. In attribute positions only, the lexer/parser first attempts a
`param_prefix` split when the prefix is an in-scope parameter name, a numeral,
or a parenthesized parameter list, and the suffix either resolves to an active
attribute name at a use site or is the declaration-site `attribute_name` being
introduced by the current `attr_pattern` (A.6). If that check fails, the entire
spelling is matched against the active lexicon as one attribute name. When both
interpretations are valid, the `param_prefix` split wins. A shared
parser-facing lexer may expose the split candidate before the parser has
entered the final attribute production, but non-attribute grammar positions
must reject that token sequence during parsing; the hyphen is still not a
globally reserved special symbol.

Fixed annotation names and option names are contextual spellings, not reserved
identifiers outside their grammar positions. Current contextual spellings are
`auto`, `cvc5`, `e`, `max_axioms`, `solver`, `timeout`, `vampire`,
`z3`, `result`, `expr_size`, `val`, `run`, `evidence`, `nest`,
`mandatory`, `optional`, `certificate_only`,
plus the fixed annotation-name spellings following `@` in A.21.
The `@` marker is lexically reserved for annotations, but it is not a
standalone reserved-symbol token.

The reserved bracket tokens `[` and `]` are not user symbols. They form an explicit delimiter pair in term-primary applications and bracket declaration/reference patterns. After an ordinary template-capable name or the matching closing delimiter of a template-capable bracket notation, they delimit Template actuals. The compound token `@[` starts a library annotation.

## A.3 Type Expressions

Normative reference: [Chapter 3 (Type System)](./03.type_system.md).

```ebnf
(* Type aliases expand transparently; role/visibility/formation checks are separate. *)
type_expression ::= attribute_chain type_head ;
type_head ::= radix_type | mode_type | alias_type | type_formal_name ;
alias_type ::= qualified_constructor_name [ type_args ] ;
type_formal_name ::= identifier ;
attribute_chain ::= { [ "non" ] attribute_ref } ;
attribute_ref ::= [ param_prefix ] [ struct_name "." ] attribute_name
                      [ "(" argument_list ")" ] ;
param_prefix ::= parameter "-" | "(" parameter_list ")" "-" ;
radix_type ::= expr_type | builtin_type | struct_name [ type_args ] ;
mode_type ::= mode_name [ type_args ] ;
type_args ::= ( "of" | "over" ) type_arg_list
                    | "[" type_arg_list "]" ;
type_arg_list ::= type_arg { "," type_arg } ;
type_arg ::= type_expression | term_expression | qua_arg ;
qua_arg ::= identifier { "qua" radix_type } ;
argument_list ::= term_expression { "," term_expression } ;
builtin_type ::= "object" | "set" ;
expr_type ::= "expr" [ "of" type_expression ] ;
type_alias_decl ::= "type" constructor_name [ alias_formals ] "=" type_expression ";" ;
alias_formals ::= "[" identifier { "," identifier } "]" ;
attribute_name ::= qualified_constructor_name ;
mode_name ::= qualified_constructor_name ;
struct_name ::= qualified_constructor_name ;
```

The `attribute_ref` argument-list form is ordinary type-expression use-site
syntax for parameterized attributes declared by A.6 / Chapter 6. Cluster
registrations use the restricted A.17 `adjective` production, which excludes
that argument-list form.

The final token of `qualified_symbol` is a functor/predicate notation symbol
in the active lexicon. The final token of `qualified_constructor_name` is a
mode, structure, or attribute constructor name. Identifier-shaped symbols are
therefore parsed as symbols only when they are available in the active lexicon
and admitted by the current grammar position.

## A.4 Variables and Constants

Normative reference: [Chapter 4 (Variables and Constants)](./04.variables_and_constants.md).

```ebnf
variable_directive ::= reserve_decl
                     | let_decl
                     | set_decl
                     | reconsider_decl ;
reserve_decl ::= "reserve" reserve_segment ";" ;
reserve_segment ::= identifier_list "for" type_expression ;
let_decl ::= "let" qualified_vars [ "such" conditions ] [ "by" references ] ";" ;
qualified_vars ::= explicit_qualified_vars [ "," implicit_qualified_vars ]
                     | implicit_qualified_vars ;
explicit_qualified_vars ::= qualified_segment { "," qualified_segment } ;
qualified_segment ::= identifier_list ( "being" | "be" ) type_expression ;
implicit_qualified_vars ::= identifier_list ;
set_decl ::= "set" equating_list ";" ;
equating_list ::= equating { "," equating } ;
equating ::= identifier "=" term_expression ;
reconsider_decl ::= "reconsider" type_change_list "as" type_expression
                       reconsider_tail ;
type_change_list ::= reconsider_item { "," reconsider_item } ;
reconsider_item ::= identifier
                     | identifier "=" term_expression ;
reconsider_tail ::= [ simple_justification ] ";" | proof ";" ;
quantified_segment ::= identifier_list ( "being" | "be" ) type_expression ;
identifier_list ::= identifier { "," identifier } ;
```

Statement-level forms are normalized in A.15.

## A.5 Structures

Normative reference: [Chapter 5 (Structures)](./05.structures.md).

```ebnf
struct_def_name ::= constructor_name ;
struct_def ::= "struct" struct_def_name [ type_params ] "where"
                   struct_member { struct_member } "end" ";" ;
struct_member ::= field_decl | property_decl ;
field_decl ::= "field" identifier "->" type_expression
                   [ ":=" term_expression ] ";" ;
property_decl ::= "property" identifier "->" type_expression ";" ;
type_params ::= ( "of" | "over" ) type_parameter_list
                 | "[" type_parameter_list "]" ;
type_parameter_list ::= identifier { "," identifier } ;
inherit_def ::= "inherit" inherit_child "extends" parent_type
                   [ "where" inherit_member { inherit_member }
                     [ coherence_block ]
                     "end" ] ";" ;
inherit_child ::= struct_name [ type_args ] ;
parent_type ::= struct_name [ type_args ] ;
inherit_member ::= field_redef | property_redef ;
field_redef ::= "field" identifier [ "->" type_expression ] "from" identifier ";" ;
property_redef ::= "property" identifier [ "->" type_expression ] "from" identifier ";" ;
constructor_call ::= struct_name [ type_args ] "(" [ field_arg { "," field_arg } ] ")" ;
field_arg ::= identifier ":" term_expression ;
field_access ::= term_expression "." identifier [ "(" [ term_list ] ")" ] ;
```

## A.6 Attributes

Normative reference: [Chapter 6 (Attributes)](./06.attributes.md).

```ebnf
(* Definition-site names are unqualified; use-site attribute_name is resolved. *)
attribute_def_name ::= constructor_name ;
attr_def ::= "attr" label ":" subject "is" attr_pattern "means" formula_definiens ";"
             [ { annotation } consistency_block ] ;
subject ::= identifier ;
attr_pattern ::= [ param_prefix ] attribute_def_name ;
parameter_list ::= parameter { "," parameter } ;
parameter ::= identifier | numeral ;
redefine_attr ::= "redefine" "attr" label ":" subject "is" attr_pattern "means" formula_definiens ";"
                  redefinition_coherence [ { annotation } consistency_block ] ;
```

Attribute use inside type expressions is summarized in A.3.
`attr_pattern` declares parameter slots through `param_prefix`; there is no
`attr_name(args)` declaration syntax. The `attribute_ref(args)` form in A.3 is
a use-site application of a declared parameterized attribute.

## A.7 Modes

Normative reference: [Chapter 7 (Modes)](./07.modes.md).

```ebnf
(* Mode RHS expansion must satisfy the admitted mode-base restriction. *)
mode_def_name ::= constructor_name ;
mode_def ::= "mode" label ":" mode_def_name [ type_params ] "is" attribute_chain mode_base ";"
             [ { annotation } mode_property ] ;
mode_base ::= builtin_type
                 | mode_ref_name [ type_args ]
                 | struct_ref_name [ type_args ]
                 | alias_type ;
mode_property ::= "sethood" justification ";" ;
property_impl ::= property_means_impl | property_equals_impl ;
property_means_impl ::= "property" identifier "." identifier "means" formula_definiens ";"
                         existence_block
                         uniqueness_block
                         [ consistency_block ]
                         [ coherence_block ] ;
property_equals_impl ::= "property" identifier "." identifier "equals" term_definiens ";"
                         [ consistency_block ]
                         [ coherence_block ] ;
mode_application ::= mode_name [ type_args ] ;
mode_ref_name ::= qualified_constructor_name ;
struct_ref_name ::= qualified_constructor_name ;
```

## A.9 Predicates

Normative reference: [Chapter 9 (Predicates)](./09.predicates.md).

```ebnf
pred_def ::= "pred" label ":" pred_pattern "means" formula_definiens ";"
             [ { annotation } consistency_block ] { { annotation } pred_property } ;
pred_pattern ::= [ loci ] def_predicate_symbol [ template_loci ] [ loci ] ;

pred_reference_pattern ::= [ loci ] { namespace_segment "." } predicate_symbol [ template_loci ] [ loci ] ;
loci ::= locus_list | "(" locus_list ")" ;
locus_list ::= locus { "," locus } ;
locus ::= identifier ;
template_loci ::= "[" locus_list "]" ;
def_predicate_symbol ::= identifier | user_symbol | "in" ;
predicate_symbol ::= def_predicate_symbol ;
redefine_pred ::= "redefine" "pred" label ":" pred_reference_pattern "means" formula_definiens ";"
                  redefinition_coherence [ { annotation } consistency_block ]
                  { { annotation } pred_property } ;
pred_property ::= ( "symmetry" | "asymmetry" | "connectedness"
                   | "reflexivity" | "irreflexivity" ) justification ";" ;
predicate_application   ::= predicate_segment { predicate_chain_segment } ;
predicate_segment       ::= [ predicate_arguments ] [ negation ] predicate_head [ predicate_arguments ]
                          | term_expression builtin_pred term_expression ;
predicate_chain_segment ::= [ negation ] predicate_head predicate_arguments
                          | builtin_pred term_expression ;
predicate_arguments ::= term_list | "(" term_list ")" ;
negation ::= "does" "not" | "do" "not" ;
builtin_pred ::= "=" | "<>" ;
```

Application grouping and precedence follow [§14.2](./14.formulas.md#142-atomic-formulas),
including priority for existing complete term, functor and formula interpretations.

## A.10 Functors and Operator Declarations

Normative reference: [Chapter 10 (Functors)](./10.functors.md).

```ebnf
func_def ::= "func" label ":" func_pattern "->" type_expression
             ( "means" formula_definiens | "equals" term_definiens ) ";"
             correctness_conditions { { annotation } func_property } ;
func_pattern ::= ordinary_func_pattern | bracket_func_pattern ;
ordinary_func_pattern ::= [ loci ] functor_symbol [ template_loci ] [ loci ] ;
bracket_func_pattern ::= ( user_symbol locus_list user_symbol | "[" locus_list "]" )
                         [ template_loci ] ;
functor_reference_pattern ::= [ loci ] functor_head [ template_loci ] [ loci ]
                            | { namespace_segment "." } bracket_func_pattern ;
functor_symbol ::= identifier | user_symbol ;
func_property ::= ( "commutativity" | "idempotence"
                   | "involutiveness" | "projectivity" ) justification ";" ;
redefine_func ::= "redefine" "func" label ":" functor_reference_pattern "->" type_expression
                  ( "means" formula_definiens | "equals" term_definiens ) ";"
                  redefinition_coherence [ { annotation } consistency_block ]
                  { { annotation } func_property } ;
bracket_functor_application ::= { namespace_segment "." }
                                ( user_symbol term_list user_symbol | "[" term_list "]" )
                                [ template_args ] ;
functor_loci ::= term_expression | "(" term_list ")" ;
infix_operator_decl ::= "infix_operator"   "(" string_literal "," infix_assoc "," nat_literal ")" ";" ;
prefix_operator_decl ::= "prefix_operator"  "(" string_literal "," nat_literal ")" ";" ;
postfix_operator_decl ::= "postfix_operator" "(" string_literal "," nat_literal ")" ";" ;
infix_assoc ::= "left" | "right" | "none" ;
operator_decl ::= infix_operator_decl | prefix_operator_decl | postfix_operator_decl ;
```

Functor application syntax is summarized with term expressions in A.13.

A bracket functor is a declared delimiter pair (or the explicit reserved bracket form) with a nonempty operand list. Qualification precedes the opening delimiter and explicit Template loci/actuals follow the closing delimiter. Resolve the whole pair and its ordered operands as one notation. See Chapters 10–13, 18 and Appendix B for declaration/reference roles, active notation, nesting and precedence. An identifier-form synonym is required when passing a bracket functor as a logical declaration actual; no bare-pair reference or general indexing form is added.

## A.11 Symbol Management

Normative reference: [Chapter 11 (Symbol Management)](./11.symbol_management.md).

```ebnf
(* impl operand correspondence and activation are semantic checks. *)
synonym_def ::= "synonym" alt_pattern "for" original_pattern ";" ;
antonym_def ::= "antonym" antonym_alt_pattern "for" antonym_original_pattern ";" ;
alt_pattern ::= pred_pattern | func_pattern | alt_mode_pattern | alt_attr_pattern ;
original_pattern ::= pred_reference_pattern | functor_reference_pattern | original_mode_pattern | original_attr_pattern ;
antonym_alt_pattern ::= pred_pattern | alt_attr_pattern ;
antonym_original_pattern ::= pred_reference_pattern | original_attr_pattern ;
impl_def ::= "impl" impl_algorithm_pattern "for" impl_functor_pattern ";" ;
impl_algorithm_pattern ::= impl_algorithm_ref [ template_args ] "(" [ locus_list ] ")" ;
impl_algorithm_ref ::= { namespace_segment "." } identifier ;
impl_functor_pattern ::= [ loci ] impl_functor_ref [ template_args ] [ loci ]
                       | { namespace_segment "." }
                         ( user_symbol locus_list user_symbol | "[" locus_list "]" )
                         [ template_args ] ;
impl_functor_ref ::= { namespace_segment "." } functor_symbol ;
alt_mode_pattern ::= mode_def_name [ type_params ] ;
original_mode_pattern ::= mode_ref_name [ type_params ] ;
alt_attr_pattern ::= [ param_prefix ] attribute_def_name ;
original_attr_pattern ::= [ param_prefix ] attribute_ref_name ;
attribute_ref_name ::= qualified_constructor_name ;
```

Import syntax and visibility sites follow A.12. A definition-local type alias is lexical unless explicitly public with a complete dependency-closed interface; module aliases use ordinary visibility.

## A.12 Modules and Namespaces

Normative reference: [Chapter 12 (Modules and Namespaces)](./12.modules_and_namespaces.md).

```ebnf
(* Module aliases use visibility; definition-local aliases are lexical unless public. *)
notation_decl ::= operator_decl | synonym_def | antonym_def | impl_def ;
qualified_symbol ::= { namespace_segment "." } user_symbol ;
qualified_constructor_name ::= { namespace_segment "." } constructor_name ;
namespace_segment ::= identifier ;
compilation_unit ::= import_prelude export_prelude { annotated_declaration } ;
import_prelude ::= { import_stmt } ;
export_prelude ::= { export_stmt } ;
import_stmt ::= "import" module_alias_decl { "," module_alias_decl } ";" ;
export_stmt ::= "export" module_path { "," module_path } ";" ;
module_alias_decl ::= module_path [ "as" module_identifier ]
                     | module_branch_import ;
module_branch_import ::= module_path ".{" module_identifier { "," module_identifier } "}" ;
module_path ::= [ relative_prefix ] module_identifier { "." module_identifier } ;
relative_prefix ::= "." | ".." ;
module_identifier ::= identifier ;
annotated_declaration ::= { annotation } declaration
                        | standalone_diagnostic_annotation ;
declaration ::= definition_block         
                     | reserve_decl
                     | [ visibility ] type_alias_decl

                     | [ visibility ] theorem_item
                     | [ visibility ] notation_decl
                     | registration_block ;
visibility ::= "private" | "public" ;
definition_block ::= "definition" { definition_content } "end" ";" ;
definition_content ::= { annotation }
                       ( definition_parameter_decl 
                       | assumption               
                       | [ visibility ] definitional_item
                       | [ "public" ] type_alias_decl
                       | [ visibility ] theorem_item
                       | [ visibility ] registration_item ) ;
definition_parameter_decl ::= "let" definition_parameter_binding
                              [ definition_parameter_constraint ] ";" ;
definition_parameter_binding ::= definition_qualified_vars
                               | pred_param
                               | func_param
                               | algorithm_param ;
definition_qualified_vars ::= definition_explicit_vars [ "," definition_implicit_vars ]
                            | definition_implicit_vars ;
definition_explicit_vars ::= definition_qualified_segment
                             { "," definition_qualified_segment } ;
definition_qualified_segment ::= variable_list parameter_qualification ;
definition_implicit_vars ::= variable_list ;
parameter_qualification ::= ( "being" | "be" ) let_type ;
definition_parameter_constraint ::= "such" conditions
                                  | "such" "that" formula
                                    ( "by" references | proof )
                                  | "by" references ;
definitional_item ::= func_def | pred_def | mode_def | attr_def | struct_def
                     | inherit_def | redefine_attr | redefine_pred | redefine_func
                     | algorithm_def | notation_decl | property_impl ;
```

Correctness and property clauses are consecutive suffixes of their owning declaration, not independent definition-content items. The owning chapters restrict applicable clauses; Chapter 12 controls attachment and admission order. Existing nested inheritance, property implementation and registration blocks retain their owners.

## A.13 Term Expressions

Normative reference: [Chapter 13 (Term Expressions)](./13.term_expression.md).

```ebnf
(* Dynamic notation uses Appendix B; val is contextual and proof/ghost-only.
   Parenthesize a compound val operand. result has its admitted contract scope.
   Forgetful syntax requires an actual Structure head, not a type alias. *)
term_list ::= term_expression { "," term_expression } ;
functor_application ::= [ functor_loci ] functor_head [ functor_loci ] ;
template_functor_application ::= functor_head template_args
                                 [ "(" [ term_list ] ")" ] ;
term_expression ::= binder_expression | qualified_term ;
binder_expression ::= binder_head "|->" term_expression ;
binder_head ::= identifier
              | "(" identifier "," identifier { "," identifier } ")" ;
qualified_term ::= operator_expression { "qua" type_expression } ;
operator_expression ::= postfix_expression | functor_application ;
postfix_expression ::= term_primary { term_postfix } ;
term_primary ::= variable_identifier
                       | "it"
                       | "result"
                       | val_expression
                       | expr_size_expr
                       | numeral
                       | boolean_literal
                       | "(" term_expression ")"
                       | struct_constructor
                       | set_expression
                       | choice_expression
                       | forgetful_expression
                       | inline_functor_application
                       | algorithm_application
                       | template_functor_application
                       | bracket_functor_application ;
variable_identifier ::= identifier ;
term_postfix ::= "." field_name [ "(" [ term_list ] ")" ]
                      | "." struct_name
                      | "with" "(" field_update_list ")" ;
val_expression ::= "val" term_primary ;
functor_head ::= { namespace_segment "." } functor_symbol ;
inline_functor_application ::= inline_func_name "(" [ term_list ] ")" ;
structure_expression ::= struct_constructor | selector_access | forgetful_expression ;
struct_constructor ::= struct_name [ type_args ] "(" [ field_assignment_list ] ")" ;
field_assignment_list ::= field_assignment { "," field_assignment } ;
field_assignment ::= field_name ":" term_expression ;
selector_access ::= term_expression "." field_name [ "(" [ term_list ] ")" ] ;
functional_update ::= term_expression "with" "(" field_update_list ")" ;
field_update_list ::= field_update { "," field_update } ;
field_update ::= selector ":=" term_expression ;
boolean_literal ::= "true" | "false" ;
set_expression ::= set_enumeration | set_comprehension ;
set_enumeration ::= "{" [ term_list ] "}" ;
set_comprehension ::= "{" term_expression "where" typed_var_list [ ":" formula ] "}" ;
typed_var_list ::= typed_var { "," typed_var } ;
typed_var ::= identifier "is" type_expression ;
choice_expression ::= "the" type_expression ;
forgetful_expression ::= "the" struct_name "of" term_expression ;
qua_expression ::= operator_expression "qua" type_expression { "qua" type_expression } ;
```

`operator_expression` is extended by active prefix, infix, postfix, and bracket
functor declarations. Parser implementations should use the precedence and
associativity table from Appendix B instead of expanding those operators as
directly left-recursive EBNF.

## A.14 Formulas

Normative reference: [Chapter 14 (Formulas)](./14.formulas.md).

```ebnf
(* Right-associated implies, non-associated iff; term/formula roles follow Chapter 14. *)
predicate_head ::= { namespace_segment "." } predicate_symbol [ template_args ] ;
formula ::= quantified_formula | iff_formula ;
atomic_formula ::= predicate_application
                       | inline_predicate_application
                       | is_assertion ;
inline_predicate_application ::= inline_pred_name "(" [ term_list ] ")" ;
is_assertion ::= term_expression "is" [ "not" ] is_assertion_body ;
is_assertion_body ::= type_expression | attribute_test_chain ;
attribute_test_chain ::= [ "non" ] attribute_ref { [ "non" ] attribute_ref } ;
iff_formula ::= implies_formula
                         [ "iff" ( implies_formula | quantified_formula ) ] ;
implies_formula ::= or_formula
                         [ "implies" ( implies_formula | quantified_formula ) ] ;
or_formula ::= and_formula
                         { "or" ( and_formula | quantified_formula )
                         | "or" "..." "or"
                           ( and_formula | quantified_formula ) } ;
and_formula ::= not_formula
                         { "&" ( not_formula | quantified_formula )
                         | "&" "..." "&"
                           ( not_formula | quantified_formula ) } ;
not_formula ::= "not" ( not_formula | quantified_formula )
                       | atomic_formula
                       | "(" formula ")"
                       | "contradiction"
                       | "thesis" ;
quantified_formula ::= universal_formula | existential_formula ;
universal_formula ::= "for" quantified_vars [ "st" formula ]
                         ( "holds" formula | quantified_formula ) ;
existential_formula ::= "ex" quantified_vars "st" formula ;
quantified_vars ::= explicit_vars [ "," implicit_vars ] | implicit_vars ;
explicit_vars ::= qualified_segment { "," qualified_segment } ;
implicit_vars ::= var_list ;
var_list ::= identifier { "," identifier } ;
```

`iff` is non-associative. Chaining `iff` without parentheses is a syntax error.
The `is_assertion_body` alternatives can overlap syntactically because type
heads and attributes both use active-lexicon symbols. Parser-facing ASTs should
preserve a generic `is_assertion` until name/type resolution classifies it as a
type assertion or an attribute assertion.

## A.15 Statements, Proofs, and References

Normative references: [Chapter 15 (Statements)](./15.statements.md) and
[Chapter 16 (Theorems and Proofs)](./16.theorems_and_proofs.md).

```ebnf
(* Local alias form has no exposed formals or visibility. *)
annotated_statement ::= { annotation } statement ;
statement ::= [ "then" ] linkable_statement
                        | standalone_statement ;
linkable_statement ::= compact_statement
                        | conclusion
                        | choice_statement
                        | type_changing_statement
                        | iterative_equality
                        | case_reasoning ;
standalone_statement ::= generalization
                        | constant_definition
                        | local_type_alias_decl
                        | inline_functor_definition
                        | inline_predicate_definition
                        | assumption
                        | diffuse_statement
                        | diffuse_conclusion
                        | exemplification
                        | sorry_statement
                        | standalone_diagnostic_annotation ;
sorry_statement ::= "sorry" ";" ;
generalization ::= "let" qualified_vars [ "such" conditions ] [ "by" references ] ";" ;
constant_definition ::= "set" equating_list ";" ;
inline_functor_definition ::= "deffunc" identifier "(" [ typed_params ] ")" "->" type_expression
                                 "equals" term_expression ";" ;
inline_predicate_definition ::= "defpred" identifier "(" [ typed_params ] ")" "means" formula ";" ;
typed_params ::= typed_param { "," typed_param } ;
typed_param ::= identifier ( "being" | "be" ) type_expression ;
assumption ::= single_assumption
                               | collective_assumption
                               | existential_assumption ;
single_assumption ::= "assume" proposition ";" ;
collective_assumption ::= "assume" conditions ";" ;
existential_assumption ::= "given" qualified_vars [ "such" conditions ] ";" ;
choice_statement ::= "consider" qualified_vars "such" conditions
                                 simple_justification ";" ;
conclusion ::= ( "thus" | "hence" ) proposition justification ";" ;
diffuse_conclusion ::= "hereby" reasoning "end" ";" ;
exemplification ::= "take" example_list ";" ;
example_list ::= example { "," example } ;
example ::= term_expression | identifier "=" term_expression ;
type_changing_statement ::= "reconsider" type_change_list "as" type_expression
                                 reconsider_tail ;
compact_statement ::= proposition justification ";" ;
iterative_equality ::= [ label_identifier ":" ] term_expression "=" term_expression
                                 simple_justification ".=" term_expression
                                 simple_justification
                                 { ".=" term_expression simple_justification } ";" ;
diffuse_statement ::= [ label_identifier ":" ] "now" reasoning "end" ";" ;
case_reasoning ::= "per" "cases" simple_justification ";"
                                 ( case_list | suppose_list ) ;
case_list ::= case_item { case_item } ;
suppose_list ::= suppose_item { suppose_item } ;
case_item ::= "case" ( proposition | conditions ) ";" reasoning "end" ";" ;
suppose_item ::= "suppose" ( proposition | conditions ) ";" reasoning "end" ";" ;
proposition ::= [ label_identifier ":" ] formula ;
conditions ::= "that" proposition { "and" proposition } ;
variable_list ::= identifier { "," identifier } ;
qualification ::= ( "being" | "be" ) type_expression ;
qualified_reference ::= namespace_path "." identifier ;
grouped_reference ::= namespace_path ".{" grouped_item { "," grouped_item } "}" ;
grouped_item ::= identifier [ template_args ] ;
bulk_reference ::= namespace_path ".*" ;
namespace_path ::= identifier { "." identifier } ;
```

## A.16 Theorems and Correctness Blocks

Normative reference: [Chapter 16 (Theorems and Proofs)](./16.theorems_and_proofs.md).

```ebnf
(* Algorithm actual references are explicit and allowed only in Algorithm roles. *)
coherence_block ::= "coherence" justification ";" ;
existence_block ::= "existence" justification ";" ;
uniqueness_block ::= "uniqueness" justification ";" ;
correctness_conditions ::= { { annotation } correctness_condition } ;
justification ::= [ simple_justification ] | proof ;
simple_justification ::= "by" references ;
proof ::= "proof" reasoning "end" ;
references ::= reference { "," reference } ;
reference ::= label_identifier [ template_args ]
                       | qualified_reference [ template_args ]
                       | grouped_reference
                       | bulk_reference
                       | computation_reference ;
template_args ::= "[" template_arg { "," template_arg } "]" ;
template_arg ::= type_expression
                       | term_expression
                       | qua_arg
                       | defpred_identifier
                       | deffunc_identifier
                       | predicate_head  (* logical predicate actual only *)
                       | algorithm_actual_ref ;
theorem_item ::= [ theorem_status ] theorem_role label_identifier [ theorem_formals ] ":" formula justification ";" ;
theorem_formals ::= "[" identifier { "," identifier } "]" ;
theorem_status ::= "draft" | "open" | "assumed" ;
theorem_role ::= "theorem" | "lemma" ;
reasoning ::= { annotated_statement } ;
redefinition_coherence ::= { annotation } "coherence" [ "with" label ] justification ";" ;
correctness_condition ::= existence_block
                         | uniqueness_block
                         | coherence_block
                         | compatibility_block
                         | consistency_block
                         | reducibility_block ;
compatibility_block ::= "compatibility" justification ";" ;
consistency_block ::= "consistency" justification ";" ;
reducibility_block ::= "reducibility" justification ";" ;
algorithm_actual_ref ::= [ namespace_path "." ] identifier [ template_args ] ;
```


`justification` and `correctness_conditions` are nullable, so their callers do not wrap them in a second optional group. A standalone `by computation` is parsed as a one-element reference list; `computation_proof` is an expository helper. This does not change evidence admission or computation options.

## A.17 Clusters and Registrations

Normative reference: [Chapter 17 (Clusters and Registrations)](./17.clusters_and_registrations.md).

```ebnf
(* Static finite episode and complete locus/guard admission: Chapter 17. *)
registration_block ::= "registration" { registration_content } "end" ";" ;
registration_content ::= { annotation } ( parameter_decl | registration_item ) ;
parameter_decl ::= "let" qualified_vars [ "such" conditions ] [ "by" references ] ";" ;
registration_item ::= existential_registration
                       | conditional_registration
                       | functorial_registration
                       | reduction_registration ;
existential_registration ::= "cluster" label ":" adjective_list type_expression ";"
                              "existence" justification ";" ;
conditional_registration ::= "cluster" label ":" antecedent_adjectives "->"
                              consequent_adjectives "for" type_expression ";"
                              "coherence" justification ";" ;
functorial_registration ::= "cluster" label ":" functor_term "->"
                              consequent_adjectives "for" type_expression ";"
                              "coherence" justification ";" ;
reduction_registration ::= "reduce" label ":" term_expression "to" term_expression ";"
                              "reducibility" justification ";" ;
adjective_list ::= adjective { adjective } ;
adjective ::= [ "non" ] [ param_prefix ] attribute_name ;
antecedent_adjectives ::= adjective_list ;
consequent_adjectives ::= adjective_list ;
functor_term ::= functor_application | bracket_functor_application ;
```

Annotation forms are defined in A.21; their target restrictions follow [Chapter 21](./21.source_code_annotation_and_atp.md). `@show_type` and `@eval` are standalone diagnostics, not attachment annotations.

The A.17 `adjective` production is the cluster-registration subset of A.3
`attribute_ref`; it intentionally excludes `attribute_name(argument_list)` so
cluster closure remains finite.

## A.18 Templates

Normative reference: [Chapter 18 (Templates)](./18.templates.md).

```ebnf
(* Exact actual reconstruction and bound/role restrictions: Chapter 18. *)
template_definition ::= definition_block ;
template_parameter_decl ::= definition_parameter_decl ;
let_type ::= "type" [ "extends" bound_type ]
                  | type_expression ;
bound_type ::= type_expression ;
template_item ::= attr_def
                  | mode_def
                  | struct_def
                  | pred_def
                  | func_def
                  | algorithm_def
                  | theorem_item
                  | registration_item
                  | [ "public" ] type_alias_decl ;
pred_param ::= identifier "be" "pred" "(" type_list ")" ;
type_list ::= type_expression { "," type_expression } ;
func_param ::= identifier "be" "func" "(" type_list ")" "->" type_expression ;
algorithm_param ::= identifier "be" [ "terminating" ] "algorithm"
                    "(" [ algorithm_param_signature ] ")" "->" type_expression
                    { requires_clause } { algorithm_param_ensures } ;
algorithm_param_signature ::= type_list | named_algorithm_param { "," named_algorithm_param } ;
named_algorithm_param ::= identifier ":" type_expression ;
algorithm_param_ensures ::= "ensures" formula ;
(* Predicate references use predicate_head, including reserved "in". *)

param_name ::= qualified_symbol [ template_args ] ;
pred_app ::= identifier "(" term_list ")" ;
func_app ::= identifier "(" term_list ")" ;
```

## A.20 Algorithms and Computation

Normative reference: [Chapter 20 (Algorithm and Verification)](./20.algorithm_and_verification.md).

```ebnf
(* Attached computation requires exactly one run; reject duplicate keys.
   Applications precede options; option order otherwise free.
   Check unsafe/mandatory, return/type, Boolean, Reflection and ghost roles in Chapter 20. *)
(* Single-computation shorthand; parsed through simple_justification. *)
computation_proof ::= "by" computation_reference ;
algorithm_def ::= ( [ "unsafe" ] "terminating" "algorithm" [ label_identifier ":" ] | "algorithm" )
                  identifier [ "[" schema_params "]" ] "(" [ identifier_list ] ")" "->" type_expression
                  { requires_clause } { ensures_clause }
                  [ "decreasing" term_list ] [ algorithm_body ] ";" ;
schema_params ::= identifier { "," identifier } ;
requires_clause ::= "requires" formula ;
ensures_clause ::= [ "unsafe" ] "ensures" formula [ attached_computation ] ;
algorithm_body ::= "do" algo_statement_list "end" ;
algorithm_application ::= ( identifier | namespace_path "." identifier )
                          [ template_args ] "(" [ algorithm_inputs ] ")" ;
algorithm_inputs ::= expr_input { "," expr_input } ;
expr_input ::= algorithm_rhs | label_identifier | "thesis" ;
algo_statement_list ::= { annotated_algo_statement } ;
annotated_algo_statement ::= { annotation } algo_statement ;
algo_statement ::= var_decl | ghost_var_decl | const_decl | ghost_const_decl
                 | local_type_alias_decl | assignment | if_stmt | while_stmt
                 | for_range_stmt | for_collection_stmt | match_stmt
                 | return_stmt | break_stmt | continue_stmt | fail_stmt
                 | assert_stmt | standalone_diagnostic_annotation ;
var_decl ::= "var" var_binding { "," var_binding } [ storage_type_annotation ] ";" ;
ghost_var_decl ::= "ghost" "var" var_binding { "," var_binding } [ storage_type_annotation ] ";" ;
const_decl ::= "const" const_binding { "," const_binding } [ storage_type_annotation ] ";" ;
ghost_const_decl ::= "ghost" "const" const_binding { "," const_binding } [ storage_type_annotation ] ";" ;
var_binding ::= identifier ":=" algorithm_rhs ;
const_binding ::= identifier ":=" algorithm_rhs ;
storage_type_annotation ::= ( "be" | "being" ) type_expression justification ;
algorithm_rhs ::= term_expression | formula | executable_formula | reflected_rhs ;
reflected_rhs ::= ( term_expression | executable_formula ) "as" "expr" [ "of" type_expression ] ;
local_type_alias_decl ::= "type" constructor_name "=" type_expression ";" ;
assignment ::= lvalue ":=" algorithm_rhs ";"
             | "(" identifier "," identifier { "," identifier } ")" ":=" term_expression ";" ;
lvalue ::= identifier { "." identifier } ;
if_stmt ::= "if" executable_condition "do" algo_statement_list if_tail ;
if_tail ::= "end" ";"
          | "else" if_stmt
          | "else" algo_statement_list "end" ";" ;
executable_condition ::= executable_formula ;
executable_formula ::= exec_iff | exec_quantified_formula ;
exec_iff ::= exec_implies [ "iff" ( exec_implies | exec_quantified_formula ) ] ;
exec_implies ::= exec_or [ "implies" ( exec_implies | exec_quantified_formula ) ] ;
exec_or ::= exec_and
             { "or" ( exec_and | exec_quantified_formula )
             | "or" "..." "or" ( exec_and | exec_quantified_formula ) } ;
exec_and ::= exec_not
              { "&" ( exec_not | exec_quantified_formula )
              | "&" "..." "&" ( exec_not | exec_quantified_formula ) } ;
exec_not ::= "not" ( exec_not | exec_quantified_formula )
           | atomic_formula
           | term_expression
           | "(" executable_formula ")"
           | "contradiction" ;
exec_quantified_formula ::= exec_universal_formula | exec_existential_formula ;
exec_universal_formula ::= "for" quantified_vars [ "st" executable_formula ]
                           ( "holds" executable_formula | exec_quantified_formula ) ;
exec_existential_formula ::= "ex" quantified_vars "st" executable_formula ;
while_stmt ::= "while" executable_condition "do"
                 { while_annotation ";" } algo_statement_list "end" ";" ;
while_annotation ::= "invariant" formula justification
                   | "decreasing" term_list justification ;
for_range_stmt ::= "for" identifier "=" term_expression ( "to" | "downto" ) term_expression
                   [ "step" term_expression ]
                   "do" { for_annotation ";" } algo_statement_list "end" ";" ;
for_annotation ::= "invariant" formula justification ;
for_collection_stmt ::= "for" identifier "in" term_expression [ "processed" identifier ]
                        "do" { for_annotation ";" } algo_statement_list "end" ";" ;
match_stmt ::= "match" term_expression "do" match_case { match_case }
               [ "otherwise" algo_statement_list "end" ";" ] "end" ";" ;
match_case ::= "case" term_pattern "do" algo_statement_list "end" ";" ;
term_pattern ::= term_expression | executable_formula ;
return_stmt ::= "return" algorithm_rhs justification ";" ;
break_stmt ::= "break" ";" ;
continue_stmt ::= "continue" ";" ;
fail_stmt ::= "fail" "(" string_literal ")" ";" ;
assert_stmt ::= "assert" formula justification ";" ;
computation_reference ::= "computation" [ "(" computation_payload ")" ] ;
computation_payload ::= algorithm_application { "," algorithm_application }
                        [ "," proof_option { "," proof_option } ]
                      | proof_option { "," proof_option } ;
attached_computation ::= "by" "computation" "(" algorithm_application
                         { "," algorithm_application }
                         "," attached_option { "," attached_option } ")" ;
attached_option ::= proof_option | "run" ":" run_option ;
proof_option ::= "timeout" ":" nat_literal
               | "nest" ":" nat_literal
               | "evidence" ":" boolean_option ;
boolean_option ::= "true" | "false" ;
run_option ::= "mandatory" | "optional" | "certificate_only" ;
expr_size_expr ::= "expr_size" "(" term_expression ")" ;
```

## A.21 Annotations

Normative reference: [Chapter 21 (Source Code Annotation and ATP Integration)](./21.source_code_annotation_and_atp.md).

```ebnf
(* Standalone diagnostics do not attach to following items. *)
standalone_diagnostic_annotation ::= show_type_annotation | eval_annotation ;
annotation ::= library_annotation
                      | statement_annotation
                      | latex_annotation
                      | proof_hint_annotation
                      | show_thesis_annotation
                      | show_resolution_annotation
                      | suppress_annotation ;
statement_annotation ::= generic_annotation_name [ "(" annotation_args ")" ] ;
generic_annotation_name ::= "@" generic_annotation_identifier ;
generic_annotation_identifier ::= ? identifier other than fixed annotation names
                                    latex, proof_hint, show_thesis,
                                    show_resolution, show_type, eval,
                                    suppress ? ;
library_annotation ::= "@[" label_list "]" ;
label_list ::= label_name { "," label_name } ;
label_name ::= label_identifier [ "(" annotation_args ")" ] ;
annotation_args ::= annotation_arg { "," annotation_arg } ;
annotation_arg ::= identifier | nat_literal | string_literal ;
latex_annotation ::= "@latex" "(" latex_string ")" ;
latex_string ::= string_literal ;
proof_hint_annotation ::= "@proof_hint" "(" proof_hint_options ")" ;
proof_hint_options ::= proof_hint_option { "," proof_hint_option } ;
proof_hint_option ::= "max_axioms" ":" nat_literal
                        | "timeout"    ":" nat_literal
                        | "solver"     ":" solver_name ;
solver_name ::= "vampire" | "e" | "cvc5" | "z3" | "auto" ;
show_resolution_annotation ::= "@show_resolution" ;
show_type_annotation ::= "@show_type" "(" term_expression ")" ;
eval_annotation ::= "@eval" "(" term_expression ")" ;
show_thesis_annotation ::= "@show_thesis" ;
suppress_annotation ::= "@suppress" "(" identifier ")" ;
```

`@show_type(...)` and `@eval(...)` are intentionally excluded from
`annotation`; they are parsed only as `standalone_diagnostic_annotation` and do
not attach to a following declaration or statement. Fixed annotation names are
also excluded from `statement_annotation`, so they cannot be reinterpreted as
generic annotations.

## A.22 Chapters Without Additional Surface Grammar

Chapters 8, 19, 22, 23, and 24 primarily define inference, overload
resolution, diagnostics, package/build behavior, and documentation generation.
They rely on the syntax summarized above and do not add parser-owned surface
forms beyond the annotation and reference forms already listed.

## Implementation Notes / Open Questions

The integrated draft has one production per defined nonterminal and uses the Chapter 2 inventories. Resolve context-sensitive parse alternatives using the owning chapters, not proof success. Preserve original for/ex and parameter-declaring let boundaries for otherwise-unbound semantic G groups, including after transparent alias expansion; proof let inherits the target group identities (Chapters 14–16, §20.5.3). The val operand rule takes a primary; parenthesize compound operands. Mixed computation references require separate admission of every explicitly requested computation (§16.5, §20.9.2). Show-resolution annotations report all eligible source occurrences in the admitted attachment target (§21.5.2). These semantic rules add no production. Validate exact declaration and alias placement, roles, qualified notation and impl, Template actuals, val/result and combined precedence, raw/semantic construction and patterns, predicate groups, binder boundaries, computation options, and annotation scope. Static checks include complete dependencies, identity, Boolean vs formula, ghost flow, evidence and run admission. No parser, proof, or Lark implementation verification is claimed.
