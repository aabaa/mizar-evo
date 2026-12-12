# 付録 A. 文法概要

> Canonical language: English. English canonical version: [../en/appendix_a.grammar_summary.md](../en/appendix_a.grammar_summary.md).

本付録はパーサおよび表層 AST のための統合参照文法の草稿である．静的役割・形成・可視性・意味論・検証は本編を優先する．動的記法，文脈字句役割，優先順位を含むため，そのまま実行できる Lark 文法ではない．本統合はパーサ受理・実装適合性を証明しない．

## A.1 EBNF 記法と共有 alias

この文法では次の記法を使います。

- `::=` は生成規則を定義します。
- `"token"` は literal token spelling です。予約語と予約記号は A.2 に列挙し、
  文脈限定の spelling は使用箇所で明示します。
- `[ item ]` は省略可能です。
- `{ item }` は 0 回以上の繰り返しです。
- `( a | b )` は選択肢のグループです。
- `? ... ?` は字句上の文字クラスを記述します。

章ごとの局所用語をそろえるための共通 alias は次の通りです。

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

条件付き term/formula definiens は明示的な `otherwise` を必須とします。この規則は、
この生成規則を使う属性・述語・functor・property implementation および再定義に適用します。
`otherwise` の要件は条件付き定義式に適用する．Algorithm の `if` と `match` は第20章に従う．共通のガード付き意味論は第10章 §10.12.3 に従う．

`term_expression` と `formula` は優先順位に基づく文法です。以下の生成規則では可能な範囲で直接左再帰を除いています。term レベルのユーザー演算子と template functor application は parser-facing な表層形式であり、その結合の振る舞いは付録 B と第 10 章・第 13 章で定義される active operator table によって解決されます。

## A.2 語彙構造

規範参照: [第 2 章 (語彙構造)](./02.lexical_structure.md)。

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

予約語は大文字小文字を区別し、識別子、ユーザーシンボル、コンストラクタ名として
使えません。

予約語 `in` は `def_predicate_symbol` を通して述語構文に入る．A.20 のコレクション区切りは独立であり，`user_symbol` や `qualified_symbol` は拡張しない．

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

予約特殊記号は次の通りです。

```text
,   .   ..   ;   :   :=   (   )   [   ]   {   }   .{   =   <>   &   ->   |->   .=   .*   @[   ...
```

文字列リテラルは、文字列引数を要求する文法位置でのみ認識されます。現在は演算子宣言と文字列値 annotation が該当します。それ以外の位置では、引用符は通常の識別子またはユーザーシンボルの字句解析に参加します。

`.` が複合予約 token または active user symbol として消費されない場合、
parser は現在の文法位置で見える syntax-only surface を保持します。すでに parse 済みの
term の後にある `.` は selector/update postfix であり、qualified-name head 内の
`.` はその qualified surface の一部として残します。resolver は第 2 章で説明する
scope-dependent な selector-versus-namespace classification を後で適用します。

固定 annotation name と option name は文脈限定 spelling であり、その文法位置の
外では予約識別子ではありません。現在の文脈限定 spelling は `auto`, `cvc5`,
`e`, `max_axioms`, `solver`, `timeout`, `vampire`, `z3`, `result`,
`expr_size`, `val`, `run`, `evidence`, `nest`, `mandatory`, `optional`, `certificate_only` と、A.21 で `@` の後に現れる固定 annotation-name spelling です。
`@` marker は annotation のために語彙的に予約されていますが、単独の予約記号
token ではありません。

予約ブラケットトークン `[` と `]` はユーザー記号ではなく，項の primary およびブラケット型の宣言・参照パターンで明示的な区切りの組として受理する．テンプレート可能な通常の名前またはブラケット型記法の対応する終了区切りの後では，テンプレート実引数列を区切る．複合トークン `@[` は library annotation を開始する．

`n-dimensional` や `(m,n)-ary` のような parameterized attribute spelling
に現れるハイフンは、予約 special symbol ではなく、文脈依存の
`param_prefix` separator です。属性位置に限り、lexer/parser はまず、
prefix が scope 内の parameter name、numeral、または parenthesized
parameter list で、suffix が use site で active attribute name として解決できるか、
現在の `attr_pattern` (A.6) が導入する declaration-site `attribute_name` である場合に
`param_prefix` 分割を試みます。この判定に失敗した場合、spelling 全体を
1 つの attribute name として active lexicon に照合します。両方が有効な場合は
`param_prefix` 分割が優先されます。共有された parser-facing lexer は、parser が
最終的な attribute production に入る前にこの分割候補を露出してもよいですが、非
attribute grammar 位置では parser がその token sequence を拒否しなければなりません。
ハイフンは引き続きグローバルな予約 special symbol ではありません。

## A.3 型式

規範参照: [第 3 章 (型システム)](./03.type_system.md)。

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

`attribute_ref` の argument-list 形式は、A.6 / 第 6 章で宣言された parameterized
attribute の通常の型式 use-site 構文です。cluster registration は、引数リスト形式を
除外する制限された A.17 `adjective` production を使います。

`qualified_symbol` の最後のトークンは、アクティブなレキシコンにある functor / 述語の
記法シンボルです。`qualified_constructor_name` の最後のトークンは、モード・構造体・
属性のコンストラクタ名です。そのため、識別子形のシンボルは、アクティブなレキシコンで
利用可能であり、かつ現在の文法位置がその種別を許す場合にだけ、シンボルとして
解析されます。

## A.4 変数と定数

規範参照: [第 4 章 (変数と定数)](./04.variables_and_constants.md)。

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

statement レベルの形式は A.15 で正規化します。

## A.5 構造体

規範参照: [第 5 章 (構造体)](./05.structures.md)。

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

## A.6 属性

規範参照: [第 6 章 (属性)](./06.attributes.md)。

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

型式内での属性利用は A.3 にまとめています。
`attr_pattern` は `param_prefix` で parameter slot を宣言します。
`attr_name(args)` という宣言構文はありません。A.3 の `attribute_ref(args)` 形式は、
宣言済み parameterized attribute の use-site application です。

## A.7 モード

規範参照: [第 7 章 (モード)](./07.modes.md)。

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

## A.9 述語

規範参照: [第 9 章 (述語)](./09.predicates.md)。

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

適用の括弧と優先規則は [§14.2](./14.formulas.md#142-原子式) に従い、既存の
完全な項・関手・論理式としての解釈を優先します。

## A.10 functor と演算子宣言

規範参照: [第 10 章 (functor)](./10.functors.md)。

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

functor application の構文は term expression とともに A.13 にまとめています。

ブラケット型ファンクタは宣言された区切りの組（または明示的な予約済みブラケット形式）と空でない引数列を持つ．修飾は開始区切りの前，明示テンプレート loci・実引数は終了区切りの後に置く．組と順序付き引数全体を一つの記法として解決する．宣言・参照の役割，有効な記法，入れ子，優先順位は第10–13章，第18章，付録Bを参照する．論理宣言実引数としてブラケット型ファンクタを与えるには識別子形式の synonym を要求し，区切りのみの参照や一般の添字形式を追加しない．

## A.11 シンボル管理

規範参照: [第 11 章 (シンボル管理)](./11.symbol_management.md)。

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

インポート構文と可視性の指定位置は A.12 に従う．定義ブロック内の型エイリアスは，完全な依存閉インターフェースとともに明示的に `public` と指定しない限り字句スコープに属する．モジュールレベルの型エイリアスには通常の可視性規則を適用する．

## A.12 モジュールと namespace

規範参照: [第 12 章 (モジュールと namespace)](./12.modules_and_namespaces.md)。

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

正当性条件と性質の各節は対応する宣言に連続する末尾要素であり，定義ブロックの独立した要素ではない．該当する節は所属先の章が制限し，所属と受理順序は第12章に従う．継承，プロパティ実装，登録に内包される既存の節の所属先を変更しない．

## A.13 項式

規範参照: [第 13 章 (項式)](./13.term_expression.md)。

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

`operator_expression` は、active な prefix、infix、postfix、bracket functor 宣言によって拡張されます。parser 実装では、これらの演算子を直接左再帰 EBNF として展開せず、付録 B の優先順位・結合性 table を使います。

## A.14 論理式

規範参照: [第 14 章 (論理式)](./14.formulas.md)。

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

`iff` は非結合です。括弧なしで `iff` を連鎖させると構文エラーです。
`is_assertion_body` の選択肢は、type head と attribute がいずれも
active-lexicon symbol を使うため、構文上重なりえます。parser-facing AST は、
name / type resolution が type assertion または attribute assertion に分類するまで、
generic な `is_assertion` を保持するべきです。

## A.15 文、証明、参照

規範参照: [第 15 章 (文)](./15.statements.md) および [第 16 章 (定理と証明)](./16.theorems_and_proofs.md)。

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

## A.16 定理と correctness block

規範参照: [第 16 章 (定理と証明)](./16.theorems_and_proofs.md)。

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


`justification` と `correctness_conditions` は空列を許すため，呼出し側で二重に省略可能としない．単独の `by computation` は一要素の参照列として構文解析し，`computation_proof` は説明用の補助規則とする．これは証拠の受理条件や計算オプションを変更しない．

## A.17 cluster と registration

規範参照: [第 17 章 (cluster と registration)](./17.clusters_and_registrations.md)。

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

annotation の形式は A.21、適用対象の制限は [第21章](./21.source_code_annotation_and_atp.md) に従います。`@show_type` と `@eval` は単独の診断形式であり、付加 annotation ではありません。

A.17 の `adjective` production は、A.3 `attribute_ref` の cluster-registration subset です。
cluster closure を有限に保つため、`attribute_name(argument_list)` を意図的に除外します。

## A.18 template

規範参照: [第 18 章 (template)](./18.templates.md)。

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

## A.20 algorithm と computation

規範参照: [第 20 章 (algorithm と検証)](./20.algorithm_and_verification.md)。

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

## A.21 annotation

規範参照: [第 21 章 (ソースコード annotation と ATP 連携)](./21.source_code_annotation_and_atp.md)。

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

`@show_type(...)` と `@eval(...)` は意図的に `annotation` から除外されています。
これらは `standalone_diagnostic_annotation` としてのみ解析され、後続の宣言や文には
付与されません。固定 annotation 名は `statement_annotation` からも除外されるため、
generic annotation として再解釈されることはありません。

## A.22 追加の表層文法を持たない章

第 8 章、第 19 章、第 22 章、第 23 章、第 24 章は、主に推論、overload resolution、診断、package/build、documentation generation を定義します。これらは上でまとめた構文に依存し、すでに列挙した annotation と reference 形式を超える parser-owned surface form は追加しません。

## Implementation Notes / Open Questions

統合草稿は定義済み非終端ごとに一つの生成規則を持ち，第2章の語彙一覧に従う．文脈依存の構文候補は本編に従い証明成否で決定しない．未束縛意味 G グループについて，透過的エイリアス展開後も元の for/ex とパラメータ宣言 let の境界を保持し，証明 let は目標グループの識別を継承する（第14–16章，§20.5.3）．val は primary オペランドを取り，複合オペランドは括弧で囲む．計算参照の混在では明示要求された各計算を別個に受理する（§16.5，§20.9.2）．show_resolution 注釈は受理済み付加対象の全適格ソース出現を報告する（§21.5.2）．これらの意味規則は生成規則を追加しない．宣言・エイリアス配置，役割，修飾記法・impl，Template 実引数，val/result と統合優先順位，生・意味付き構成とパターン，述語グループ，束縛境界，計算オプション，注釈スコープを検証する．静的検査には完全な依存・識別，Boolean と論理式，ghost 流れ，証拠と run 受理を含む．パーサ・証明・Lark 実装検証の完了を主張しない．
