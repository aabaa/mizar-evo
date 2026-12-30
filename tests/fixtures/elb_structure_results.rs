// aabaa/mizar-evo-formal 9f8455874b8e74187c9615ca5b840bda048602d3
// Verbatim dependency excerpts. Paths are original, byte ranges are excerpt-local.
// Whole-module comparison stops at conflicting syntax qualifiers in source/reductions.miz.

// formal/fol/syntax.miz 8–99, 126–129, 161–163, 252–259
pub(super) const SYNTAX: &str = "definition
  func FolZeroDef: fol_zero -> set equals {};
end;

definition
  func FolOneDef: fol_one -> set equals {fol_zero};
end;

definition
  func FolTwoDef: fol_two -> set equals {fol_zero, fol_one};
end;

definition
  func FolThreeDef: fol_three -> set equals {fol_zero, fol_one, fol_two};
end;

definition
  let x, y be set;
  func FolPairDef: fol_pair(x, y) -> set equals {{x}, {x, y}};
end;

definition
  func FolTagFreeDef: fol_tag_free -> set equals fol_zero;
end;

definition
  func FolTagBoundDef: fol_tag_bound -> set equals {fol_tag_free};
end;

definition
  func FolTagAppDef: fol_tag_app -> set equals {fol_tag_bound};
end;

definition
  func FolTagAtomDef: fol_tag_atom -> set equals {fol_tag_app};
end;

definition
  func FolTagEqDef: fol_tag_eq -> set equals {fol_tag_atom};
end;

definition
  func FolTagFalseDef: fol_tag_false -> set equals {fol_tag_eq};
end;

definition
  func FolTagNotDef: fol_tag_not -> set equals {fol_tag_false};
end;

definition
  func FolTagAndDef: fol_tag_and -> set equals {fol_tag_not};
end;

definition
  func FolTagOrDef: fol_tag_or -> set equals {fol_tag_and};
end;

definition
  func FolTagImpDef: fol_tag_imp -> set equals {fol_tag_or};
end;

definition
  func FolTagIffDef: fol_tag_iff -> set equals {fol_tag_imp};
end;

definition
  func FolTagAllDef: fol_tag_all -> set equals {fol_tag_iff};
end;

definition
  func FolTagExDef: fol_tag_ex -> set equals {fol_tag_all};
end;

definition
  func FolTagFunctionSymbolDef: fol_tag_function_symbol -> set equals {fol_tag_ex};
end;

definition
  func FolTagPredicateSymbolDef: fol_tag_predicate_symbol -> set equals {fol_tag_function_symbol};
end;

definition
  let n be set;
  func FolFunctionSymbolDef: fol_function_symbol(n) -> set equals fol_pair(fol_tag_function_symbol,
    n);
end;

definition
  let n be set;
  func FolPredicateSymbolDef: fol_predicate_symbol(n) -> set equals
    fol_pair(fol_tag_predicate_symbol, n);
end;

definition
  let p be set;
  func FolNotDef: fol_not(p) -> set equals fol_pair(fol_tag_not, p);
end;

definition
  func FolFalseDef: fol_false -> set equals fol_pair(fol_tag_false, fol_zero);
end;

definition
  struct FolSignature where
    field functions -> set;
    field predicates -> set;
    field function_arities -> set;
    field predicate_arities -> set;
  end;
end;";

// formal/source/types.miz 5, 26–29, 36–44
pub(super) const TYPES: &str = "import ..fol.syntax;

definition
  let r, L be set;
  func TypTypeDef: typ_type(r, L) -> set equals fol_pair(r, L);
end;

definition
  struct TypVocabulary where
    field object_symbol -> set;
    field set_symbol -> set;
    field attribute_symbols -> set;
    field attribute_bases -> set;
    field identities -> set;
  end;
end;";

// formal/source/template_instances.miz 11–19
pub(super) const TEMPLATES: &str = "definition
  struct TplSchema where
    field identity -> set;
    field parameter_count -> set;
    field parameter_types -> set;
    field constraint_formula -> set;
    field body_formula -> set;
  end;
end;";

// formal/source/elaboration_examples.miz 3, 5, 9, 12–34, 36–38, 72–75, 195–200
pub(super) const EXAMPLES: &str = "import ..fol.syntax;

import .types;

import .template_instances;

definition
  func ElbSignatureDef: elb_signature -> FolSignature equals
    FolSignature(functions: {fol_function_symbol(fol_zero), fol_function_symbol(fol_one),
        fol_function_symbol(fol_two)},
      function_arities: {fol_pair(fol_function_symbol(fol_zero), fol_one),
        fol_pair(fol_function_symbol(fol_one), fol_one), fol_pair(fol_function_symbol(fol_two), fol_zero)},
      predicates: {fol_predicate_symbol(fol_zero), fol_predicate_symbol(fol_one),
        fol_predicate_symbol(fol_two), fol_predicate_symbol(fol_three)},
      predicate_arities: {fol_pair(fol_predicate_symbol(fol_zero), fol_one),
        fol_pair(fol_predicate_symbol(fol_one), fol_one), fol_pair(fol_predicate_symbol(fol_two), fol_one),
        fol_pair(fol_predicate_symbol(fol_three), fol_one)});
end;

definition
  func ElbVocabularyDef: elb_vocabulary -> TypVocabulary equals
    TypVocabulary(object_symbol: fol_predicate_symbol(fol_zero), set_symbol: fol_predicate_symbol(fol_one),
      attribute_symbols: {fol_predicate_symbol(fol_two), fol_predicate_symbol(fol_three)},
      attribute_bases: {fol_pair(fol_predicate_symbol(fol_two), fol_predicate_symbol(fol_zero)),
        fol_pair(fol_predicate_symbol(fol_three), fol_predicate_symbol(fol_zero))},
      identities: {fol_pair(fol_predicate_symbol(fol_zero), fol_zero),
        fol_pair(fol_predicate_symbol(fol_one), fol_one), fol_pair(fol_predicate_symbol(fol_two), fol_two),
        fol_pair(fol_predicate_symbol(fol_three), fol_three)});
end;

definition
  func ElbObjectDef: elb_object -> set equals typ_type(fol_predicate_symbol(fol_zero), fol_zero);
end;

definition
  let T be set;
  func ElbVectorDef: elb_vector(T) -> set equals {fol_pair(fol_zero, T)};
end;

definition
  let n, T, c, p be set;
  func ElbSchemaDef: elb_schema(n, T, c, p) -> TplSchema equals
    TplSchema(identity: fol_zero, parameter_count: n, parameter_types: T,
      constraint_formula: c, body_formula: p);
end;";

// Synthetic controls with identical fields on two different owners.
pub(super) const BOXES: &str =
    "definition struct BoxA where field west -> set; field east -> set; end; end;
     definition struct BoxB where field west -> set; field east -> set; end; end;
     definition let x,y be set; func Pack: pack(x,y) -> BoxA equals ";
pub(super) const BAD_BODIES: [(&str, &str); 4] = [
    ("BoxA(west: x, spare: y)", "unknown or repeated field"),
    ("BoxA(west: x, west: y)", "unknown or repeated field"),
    ("BoxA(west: x)", "missing field"),
    ("BoxB(west: x, east: y)", "owner"),
];
