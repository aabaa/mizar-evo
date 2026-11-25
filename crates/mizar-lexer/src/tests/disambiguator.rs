use super::common::*;

#[test]
fn parser_facing_token_types_expose_stable_accessors() {
    let token = Token::new(
        TokenKind::Identifier,
        "alpha",
        SourceSpan::new(0, "alpha".len()),
    );
    let diagnostic = crate::LexDiagnostic::new(
        LexDiagnosticCode::NoValidTokenCandidate,
        "no candidate",
        SourceSpan::new(6, 7),
    );
    let stream = crate::TokenStream::new(vec![token.clone()], vec![diagnostic.clone()]);

    assert_eq!(token.kind(), TokenKind::Identifier);
    assert_eq!(token.lexeme(), "alpha");
    assert_eq!(token.span(), SourceSpan::new(0, 5));
    assert_eq!(diagnostic.code(), LexDiagnosticCode::NoValidTokenCandidate);
    assert_eq!(diagnostic.message(), "no candidate");
    assert_eq!(diagnostic.span(), SourceSpan::new(6, 7));
    assert_eq!(diagnostic.payload(), &LexDiagnosticPayload::None);
    assert_eq!(stream.tokens(), std::slice::from_ref(&token));
    assert_eq!(stream.diagnostics(), std::slice::from_ref(&diagnostic));
    assert_eq!(stream.into_parts(), (vec![token], vec![diagnostic]));
}

#[test]
fn disambiguator_prefers_longest_user_symbol_inside_raw_runs() {
    let env = build_lexical_environment(
        &[resolved_import("std.ops")],
        &[summary(
            "std.ops",
            71,
            &[
                exported("+", "std.ops#plus", "std.ops", 0),
                exported("+*", "std.ops#plus_star", "std.ops", 1),
                exported("+*+", "std.ops#plus_star_plus", "std.ops", 2),
            ],
        )],
    )
    .expect("environment should build");
    let raw = scan_raw("x+*+y").expect("source should raw scan");
    let skeleton = build_scope_skeleton(&raw);
    let stream = disambiguate(&raw, &env, &ParserLexContext::general(), &skeleton);

    assert_eq!(
        stream
            .tokens
            .iter()
            .map(|token| (token.kind, token.lexeme.as_str()))
            .collect::<Vec<_>>(),
        vec![
            (TokenKind::Identifier, "x"),
            (TokenKind::UserSymbol, "+*+"),
            (TokenKind::Identifier, "y"),
        ]
    );
    assert!(stream.diagnostics.is_empty());
}

#[test]
fn disambiguator_distinguishes_identifier_symbols_from_scoped_bindings() {
    let env = build_lexical_environment(
        &[resolved_import("std.names")],
        &[summary(
            "std.names",
            72,
            &[exported("succ", "std.names#succ", "std.names", 0)],
        )],
    )
    .expect("environment should build");
    let raw = scan_raw("succ\ndefinition\nlet succ be set;\nsucc;\nend;")
        .expect("source should raw scan");
    let skeleton = build_scope_skeleton(&raw);
    let stream = disambiguate(&raw, &env, &ParserLexContext::general(), &skeleton);

    assert_eq!(
        stream
            .tokens
            .iter()
            .map(|token| (token.kind, token.lexeme.as_str()))
            .collect::<Vec<_>>(),
        vec![
            (TokenKind::UserSymbol, "succ"),
            (TokenKind::ReservedWord, "definition"),
            (TokenKind::ReservedWord, "let"),
            (TokenKind::UserSymbol, "succ"),
            (TokenKind::ReservedWord, "be"),
            (TokenKind::ReservedWord, "set"),
            (TokenKind::ReservedSymbol, ";"),
            (TokenKind::Identifier, "succ"),
            (TokenKind::ReservedSymbol, ";"),
            (TokenKind::ReservedWord, "end"),
            (TokenKind::ReservedSymbol, ";"),
        ]
    );
    assert!(stream.diagnostics.is_empty());
}

#[test]
fn disambiguator_emits_reserved_words_symbols_and_namespace_dots() {
    let env = build_lexical_environment(
        &[resolved_import("std.application")],
        &[summary(
            "std.application",
            73,
            &[
                exported(".", "std.application#dot", "std.application", 0),
                exported("B", "std.application#B", "std.application", 1),
            ],
        )],
    )
    .expect("environment should build");
    let raw = scan_raw("A.B").expect("source should raw scan");
    let skeleton = build_scope_skeleton(&raw);
    let namespace_stream = disambiguate(&raw, &env, &ParserLexContext::namespace_path(), &skeleton);
    let general_stream = disambiguate(&raw, &env, &ParserLexContext::general(), &skeleton);

    assert_eq!(
        namespace_stream
            .tokens
            .iter()
            .map(|token| (token.kind, token.lexeme.as_str()))
            .collect::<Vec<_>>(),
        vec![
            (TokenKind::Identifier, "A"),
            (TokenKind::ReservedSymbol, "."),
            (TokenKind::Identifier, "B"),
        ]
    );
    assert_eq!(
        general_stream
            .tokens
            .iter()
            .map(|token| (token.kind, token.lexeme.as_str()))
            .collect::<Vec<_>>(),
        vec![
            (TokenKind::Identifier, "A"),
            (TokenKind::UserSymbol, "."),
            (TokenKind::UserSymbol, "B"),
        ]
    );
    assert!(namespace_stream.diagnostics.is_empty());
    assert!(general_stream.diagnostics.is_empty());
}

#[test]
fn disambiguator_leaves_same_import_overloads_for_later_resolution() {
    let env = build_lexical_environment(
        &[resolved_import("std.overloaded")],
        &[summary(
            "std.overloaded",
            74,
            &[
                exported("+", "std.overloaded#plus_nat", "std.overloaded", 0),
                exported("+", "std.overloaded#plus_real", "std.overloaded", 1),
            ],
        )],
    )
    .expect("environment should build");
    let raw = scan_raw("x+y").expect("source should raw scan");
    let skeleton = build_scope_skeleton(&raw);
    let stream = disambiguate(&raw, &env, &ParserLexContext::general(), &skeleton);

    assert_eq!(
        stream
            .tokens
            .iter()
            .map(|token| (token.kind, token.lexeme.as_str()))
            .collect::<Vec<_>>(),
        vec![
            (TokenKind::Identifier, "x"),
            (TokenKind::UserSymbol, "+"),
            (TokenKind::Identifier, "y"),
        ]
    );
    assert!(stream.diagnostics.is_empty());
}

#[test]
fn disambiguator_filters_user_symbols_by_parser_kind_context() {
    let env = build_lexical_environment(
        &[resolved_import("std.kinds")],
        &[summary(
            "std.kinds",
            75,
            &[
                exported_with_metadata(
                    "Pred",
                    "std.kinds#Pred",
                    "std.kinds",
                    0,
                    UserSymbolKind::Predicate,
                    UserSymbolArity::exact(2),
                ),
                exported_with_metadata(
                    "Func",
                    "std.kinds#Func",
                    "std.kinds",
                    1,
                    UserSymbolKind::Functor,
                    UserSymbolArity::exact(1),
                ),
            ],
        )],
    )
    .expect("environment should build");
    let raw = scan_raw("Pred Func").expect("source should raw scan");
    let skeleton = build_scope_skeleton(&raw);
    let context = ParserLexContext::general()
        .with_user_symbol_kinds(UserSymbolKindSet::only(UserSymbolKind::Predicate));
    let stream = disambiguate(&raw, &env, &context, &skeleton);

    assert_eq!(
        stream
            .tokens
            .iter()
            .map(|token| (token.kind, token.lexeme.as_str()))
            .collect::<Vec<_>>(),
        vec![
            (TokenKind::UserSymbol, "Pred"),
            (TokenKind::Identifier, "Func"),
        ]
    );
    assert!(stream.diagnostics.is_empty());
}

#[test]
fn disambiguator_splits_parameter_prefix_hyphen_for_local_attribute_names() {
    let source = concat!(
        "definition\n",
        "let n be set;\n",
        "let x be set;\n",
        "attr RankedDef: x is 2-ranked means thesis;\n",
        "attr DimensionalDef: x is n-dimensional means thesis;\n",
        "end;\n",
        "reserve y for dimensional(n) ranked(2) set;\n",
    );
    let raw = scan_raw(source).expect("source should raw scan");
    let locals = collect_local_lexical_declarations(&raw, module_id("current"));
    let env = build_lexical_environment(
        &[resolved_import("std.modes")],
        &[summary(
            "std.modes",
            90,
            &[exported_with_metadata(
                "ranked",
                "std.modes#ranked",
                "std.modes",
                0,
                UserSymbolKind::Mode,
                UserSymbolArity::exact(0),
            )],
        )],
    )
    .expect("environment should build");
    let skeleton = build_scope_skeleton(&raw);
    let stream = disambiguate_with_local_declarations(
        &raw,
        &env,
        &locals,
        &ParserLexContext::general(),
        &skeleton,
    );
    let token_shapes = stream
        .tokens
        .iter()
        .map(|token| (token.kind, token.lexeme.as_str()))
        .collect::<Vec<_>>();

    assert!(stream.diagnostics.is_empty(), "{:#?}", stream.diagnostics);
    assert!(token_shapes.windows(3).any(|window| {
        window
            == [
                (TokenKind::Numeral, "2"),
                (TokenKind::ReservedSymbol, "-"),
                (TokenKind::UserSymbol, "ranked"),
            ]
    }));
    assert!(token_shapes.windows(3).any(|window| {
        window
            == [
                (TokenKind::Identifier, "n"),
                (TokenKind::ReservedSymbol, "-"),
                (TokenKind::UserSymbol, "dimensional"),
            ]
    }));
    assert!(token_shapes.windows(5).any(|window| {
        window
            == [
                (TokenKind::ReservedWord, "for"),
                (TokenKind::UserSymbol, "dimensional"),
                (TokenKind::ReservedSymbol, "("),
                (TokenKind::Identifier, "n"),
                (TokenKind::ReservedSymbol, ")"),
            ]
    }));
    assert!(token_shapes.windows(5).any(|window| {
        window
            == [
                (TokenKind::UserSymbol, "ranked"),
                (TokenKind::ReservedSymbol, "("),
                (TokenKind::Numeral, "2"),
                (TokenKind::ReservedSymbol, ")"),
                (TokenKind::ReservedWord, "set"),
            ]
    }));
}

#[test]
fn disambiguator_does_not_split_attribute_prefix_when_context_rejects_attributes() {
    let source = concat!(
        "definition\n",
        "let x be set;\n",
        "attr RankedDef: x is 2-ranked means thesis;\n",
        "end;\n",
    );
    let raw = scan_raw(source).expect("source should raw scan");
    let locals = collect_local_lexical_declarations(&raw, module_id("current"));
    let env = build_lexical_environment(&[], &[]).expect("environment should build");
    let skeleton = build_scope_skeleton(&raw);
    let context = ParserLexContext::general()
        .with_user_symbol_kinds(UserSymbolKindSet::only(UserSymbolKind::Mode));
    let stream = disambiguate_with_local_declarations(&raw, &env, &locals, &context, &skeleton);
    let token_shapes = stream
        .tokens
        .iter()
        .map(|token| (token.kind, token.lexeme.as_str()))
        .collect::<Vec<_>>();

    assert!(!token_shapes.windows(3).any(|window| {
        window
            == [
                (TokenKind::Numeral, "2"),
                (TokenKind::ReservedSymbol, "-"),
                (TokenKind::UserSymbol, "ranked"),
            ]
    }));
    let diagnostic = stream
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.span.start == source.find('-').unwrap())
        .expect("context rejection should point at the parameter-prefix hyphen");
    assert_eq!(
        diagnostic.code,
        LexDiagnosticCode::ParserContextRejectedCandidate
    );
    assert!(matches!(
        &diagnostic.payload,
        LexDiagnosticPayload::ParserContextRejectedCandidate { candidates, .. }
            if candidates.iter().any(|candidate| {
                candidate.kind == TokenKind::ReservedSymbol && candidate.lexeme == "-"
            })
    ));
}

#[test]
fn disambiguator_keeps_hyphenated_constructor_names_whole() {
    let source = "C-star-algebraic";
    let raw = scan_raw(source).expect("source should raw scan");
    let env = build_lexical_environment(
        &[resolved_import("std.modes")],
        &[summary(
            "std.modes",
            91,
            &[exported_with_metadata(
                "C-star-algebraic",
                "std.modes#c_star_algebraic",
                "std.modes",
                0,
                UserSymbolKind::Mode,
                UserSymbolArity::exact(0),
            )],
        )],
    )
    .expect("environment should build");
    let skeleton = build_scope_skeleton(&raw);
    let stream = disambiguate(&raw, &env, &ParserLexContext::general(), &skeleton);
    let token_shapes = stream
        .tokens
        .iter()
        .map(|token| (token.kind, token.lexeme.as_str()))
        .collect::<Vec<_>>();

    assert!(stream.diagnostics.is_empty(), "{:#?}", stream.diagnostics);
    assert_eq!(
        token_shapes.as_slice(),
        &[(TokenKind::UserSymbol, "C-star-algebraic")]
    );
    assert!(!token_shapes.contains(&(TokenKind::ReservedSymbol, "-")));
}

#[test]
fn disambiguator_filters_same_spelling_overloads_by_parser_kind_context() {
    let env = build_lexical_environment(
        &[resolved_import("std.kind_overloads")],
        &[summary(
            "std.kind_overloads",
            76,
            &[
                exported_with_metadata(
                    "op",
                    "std.kind_overloads#op_functor",
                    "std.kind_overloads",
                    0,
                    UserSymbolKind::Functor,
                    UserSymbolArity::exact(1),
                ),
                exported_with_metadata(
                    "op",
                    "std.kind_overloads#op_predicate",
                    "std.kind_overloads",
                    1,
                    UserSymbolKind::Predicate,
                    UserSymbolArity::exact(2),
                ),
            ],
        )],
    )
    .expect("same-spelling overloads with distinct kinds should build");
    let raw = scan_raw("op").expect("source should raw scan");
    let skeleton = build_scope_skeleton(&raw);
    let predicate_context = ParserLexContext::general()
        .with_user_symbol_kinds(UserSymbolKindSet::only(UserSymbolKind::Predicate));
    let mode_context = ParserLexContext::general()
        .with_user_symbol_kinds(UserSymbolKindSet::only(UserSymbolKind::Mode));
    let predicate_stream = disambiguate(&raw, &env, &predicate_context, &skeleton);
    let mode_stream = disambiguate(&raw, &env, &mode_context, &skeleton);

    assert_eq!(
        predicate_stream
            .tokens
            .iter()
            .map(|token| (token.kind, token.lexeme.as_str()))
            .collect::<Vec<_>>(),
        vec![(TokenKind::UserSymbol, "op")]
    );
    assert_eq!(
        mode_stream
            .tokens
            .iter()
            .map(|token| (token.kind, token.lexeme.as_str()))
            .collect::<Vec<_>>(),
        vec![(TokenKind::Identifier, "op")]
    );
    assert!(predicate_stream.diagnostics.is_empty());
    assert!(mode_stream.diagnostics.is_empty());
}

fn disambiguate_local_source(
    source: &str,
    context: ParserLexContext,
) -> (crate::LocalLexicalDeclarations, crate::TokenStream) {
    let raw = scan_raw(source).expect("source should raw scan");
    let locals = collect_local_lexical_declarations(&raw, module_id("current"));
    let env = build_lexical_environment(&[], &[]).expect("environment should build");
    let skeleton = build_scope_skeleton(&raw);
    let stream = disambiguate_with_local_declarations(&raw, &env, &locals, &context, &skeleton);
    (locals, stream)
}

#[test]
fn disambiguator_admits_collected_readable_constructor_heads() {
    // EN2.5.2, EN5.2/6.2/7.2: use the genuine prepass, including ordinary heads.
    for (kind, head, tail, arity) in [
        (UserSymbolKind::Mode, "mode Label:", "is set;", 0),
        (
            UserSymbolKind::Structure,
            "struct",
            "where field carrier -> set; end;",
            0,
        ),
        (
            UserSymbolKind::Attribute,
            "attr Label: X is",
            "means X = X;",
            1,
        ),
    ] {
        for name in ["R-module", "C-star-algebra", "1-sorted", "Ordinary"] {
            // Numeral-leading attributes retain the existing parameter-prefix role.
            let spelling = if kind == UserSymbolKind::Attribute && name == "1-sorted" {
                "sorted"
            } else {
                name
            };
            for visibility in ["private", "public"] {
                let source = format!(
                    "definition let X be set; {visibility} {head} {name} {tail} {spelling}; end; {spelling};"
                );
                let (locals, stream) =
                    disambiguate_local_source(&source, ParserLexContext::general());
                let declaration = locals
                    .user_symbols
                    .iter()
                    .find(|d| d.spelling == spelling)
                    .unwrap();
                assert_eq!(
                    (declaration.kind, declaration.arity),
                    (kind, UserSymbolArity::exact(arity))
                );
                let tokens = stream
                    .tokens
                    .iter()
                    .filter(|t| t.lexeme == spelling)
                    .collect::<Vec<_>>();
                assert_eq!(tokens.len(), 3, "{source}");
                let own_kind = if name == "Ordinary" {
                    TokenKind::Identifier
                } else {
                    TokenKind::UserSymbol
                };
                assert_eq!(
                    tokens.iter().map(|t| t.kind).collect::<Vec<_>>(),
                    [own_kind, TokenKind::UserSymbol, TokenKind::UserSymbol],
                    "{source}"
                );
                assert_eq!(tokens[0].span, declaration.declared_at);
                assert!(
                    tokens[1..]
                        .iter()
                        .all(|t| t.span.start >= declaration.activation_start)
                );
                assert_final_token_spans_point_to_lexemes(&source, &stream.tokens);
                assert!(
                    stream.diagnostics.is_empty(),
                    "{source}: {:?}",
                    stream.diagnostics
                );
            }
        }
    }
}

#[test]
fn disambiguator_keeps_readable_constructor_activation_and_context_boundaries() {
    for (head, tail) in [
        ("mode Label:", "is R-module;"),
        ("struct", "where field carrier -> R-module; end;"),
        ("attr Label: X is", "means X is R-module;"),
    ] {
        let source = format!("R-module; {head} R-module {tail} R-module;");
        let (locals, stream) = disambiguate_local_source(&source, ParserLexContext::general());
        let declaration = locals
            .user_symbols
            .iter()
            .find(|d| d.spelling == "R-module")
            .unwrap();
        let positions = source
            .match_indices("R-module")
            .map(|(p, _)| p)
            .collect::<Vec<_>>();
        for (index, position) in positions.iter().enumerate() {
            let token = stream
                .tokens
                .iter()
                .find(|t| t.span.start == *position)
                .unwrap();
            assert_eq!(
                token.kind == TokenKind::UserSymbol,
                index == 1 || index == 3,
                "{source}"
            );
        }
        assert_eq!(declaration.declared_at.start, positions[1]);
        assert!(locals.user_symbols("R-module", positions[0]).is_empty());
        assert!(locals.user_symbols("R-module", positions[2]).is_empty());
        assert!(!locals.user_symbols("R-module", positions[3]).is_empty());
        let context = ParserLexContext::general()
            .with_user_symbol_kinds(UserSymbolKindSet::only(UserSymbolKind::Predicate));
        let (_, rejected) = disambiguate_local_source(&source, context);
        assert!(
            !rejected
                .tokens
                .iter()
                .any(|t| t.kind == TokenKind::UserSymbol && t.lexeme == "R-module")
        );
    }
}

#[test]
fn disambiguator_admits_readable_mode_alias_and_attribute_suffix_only_at_selected_heads() {
    let source = concat!(
        "definition let n,X be set; mode Base: Original is set; ",
        "synonym Alias-mode for Original; ",
        "attr Label: X is n-C-star-algebra means X = X; end; ",
        "Alias-mode; C-star-algebra;"
    );
    let (locals, stream) = disambiguate_local_source(source, ParserLexContext::general());
    for (name, kind, arity) in [
        ("Alias-mode", UserSymbolKind::Mode, 0),
        ("C-star-algebra", UserSymbolKind::Attribute, 1),
    ] {
        let declaration = locals
            .user_symbols
            .iter()
            .find(|d| d.spelling == name)
            .unwrap();
        assert_eq!(
            (declaration.kind, declaration.arity),
            (kind, UserSymbolArity::exact(arity))
        );
        let tokens = stream
            .tokens
            .iter()
            .filter(|t| t.lexeme == name)
            .collect::<Vec<_>>();
        assert_eq!(tokens.len(), 2);
        assert!(tokens.iter().all(|t| t.kind == TokenKind::UserSymbol));
        assert_eq!(tokens[0].span, declaration.declared_at);
    }
    assert!(stream.tokens.windows(3).any(|tokens| {
        tokens
            .iter()
            .map(|t| (t.kind, t.lexeme.as_str()))
            .collect::<Vec<_>>()
            == [
                (TokenKind::Identifier, "n"),
                (TokenKind::ReservedSymbol, "-"),
                (TokenKind::UserSymbol, "C-star-algebra"),
            ]
    }));
    assert!(stream.diagnostics.is_empty(), "{:?}", stream.diagnostics);
}

#[test]
fn disambiguator_rejects_invalid_or_excluded_constructor_declaration_candidates() {
    let (seed, _) =
        disambiguate_local_source("mode Label: R-module is set;", ParserLexContext::general());
    let env = build_lexical_environment(&[], &[]).unwrap();
    // Manufactured declarations are negative controls only, bypassing registration deliberately.
    for (spelling, kind) in [
        ("++", UserSymbolKind::Mode),
        ("[x]", UserSymbolKind::Structure),
        ("@bad", UserSymbolKind::Attribute),
        ("where", UserSymbolKind::Mode),
        ("R-module", UserSymbolKind::Selector),
        ("R-module", UserSymbolKind::Constructor),
    ] {
        let mut locals = seed.clone();
        let declaration = &mut locals.user_symbols[0];
        declaration.spelling = spelling.into();
        declaration.kind = kind;
        declaration.declared_at = SourceSpan::new(0, spelling.len());
        declaration.activation_start = spelling.len() + 1;
        let raw = scan_raw(spelling).unwrap();
        let skeleton = build_scope_skeleton(&raw);
        let stream = disambiguate_with_local_declarations(
            &raw,
            &env,
            &locals,
            &ParserLexContext::general(),
            &skeleton,
        );
        assert!(
            !stream
                .tokens
                .iter()
                .any(|t| t.kind == TokenKind::UserSymbol),
            "{spelling}: {kind:?}"
        );
    }
}

#[test]
fn disambiguator_admits_punctuation_declarations_at_exact_sites() {
    let source = concat!(
        "func SlashDef: X \\+\\ Y -> set equals X;\n",
        "func AngleDef: X <+> Y -> set equals X;\n",
        "pred ShiftDef: X <<= Y means X = Y;\n",
        "func PairDef: X [: Y -> set equals X;\n",
        "X \\+\\ Y; X <+> Y; X <<= Y; X [: Y;"
    );
    let (locals, stream) = disambiguate_local_source(source, ParserLexContext::general());

    for (spelling, kind) in [
        ("\\+\\", UserSymbolKind::Functor),
        ("<+>", UserSymbolKind::Functor),
        ("<<=", UserSymbolKind::Predicate),
        ("[:", UserSymbolKind::Functor),
    ] {
        let occurrences = stream
            .tokens
            .iter()
            .filter(|token| token.lexeme == spelling)
            .collect::<Vec<_>>();
        assert_eq!(occurrences.len(), 2, "{spelling:?}");
        assert!(
            occurrences
                .iter()
                .all(|token| token.kind == TokenKind::UserSymbol)
        );
        let declaration = locals
            .user_symbols
            .iter()
            .find(|declaration| declaration.spelling == spelling)
            .expect("symbol declaration should be collected");
        assert_eq!(occurrences[0].span.start, declaration.declared_at.start);
        assert_eq!(
            locals
                .user_symbols
                .iter()
                .filter(|declaration| declaration.spelling == spelling)
                .map(|declaration| declaration.kind)
                .collect::<Vec<_>>(),
            vec![kind]
        );
    }
    assert!(stream.diagnostics.is_empty(), "{:#?}", stream.diagnostics);
}

#[test]
fn disambiguator_admits_symbolic_alias_at_its_site_and_after_activation() {
    let source = concat!(
        "definition\n",
        "  let X, Y be set;\n",
        "  func Base: X \\+\\ Y -> set equals X;\n",
        "  synonym X <+> Y for X \\+\\ Y;\n",
        "end;\n",
        "X <+> Y;"
    );
    let (locals, stream) = disambiguate_local_source(source, ParserLexContext::general());

    let occurrences = stream
        .tokens
        .iter()
        .filter(|token| token.lexeme == "<+>")
        .collect::<Vec<_>>();
    assert_eq!(occurrences.len(), 2);
    assert!(
        occurrences
            .iter()
            .all(|token| token.kind == TokenKind::UserSymbol)
    );
    let alias = locals
        .user_symbols
        .iter()
        .find(|declaration| declaration.spelling == "<+>")
        .expect("symbolic alias should be collected");
    assert_eq!(occurrences[0].span.start, alias.declared_at.start);
    assert!(occurrences[1].span.start >= alias.activation_start);
    assert!(stream.diagnostics.is_empty(), "{:#?}", stream.diagnostics);
}

#[test]
fn disambiguator_keeps_identifier_shaped_declaration_as_identifier() {
    let source = "func CallDef: f(X) -> set equals X; f(X);";
    let (_, stream) = disambiguate_local_source(source, ParserLexContext::general());

    assert_eq!(
        stream
            .tokens
            .iter()
            .filter(|token| token.lexeme == "f")
            .map(|token| token.kind)
            .collect::<Vec<_>>(),
        vec![TokenKind::Identifier, TokenKind::UserSymbol]
    );
    assert!(stream.diagnostics.is_empty(), "{:#?}", stream.diagnostics);
}

#[test]
fn disambiguator_does_not_admit_forward_or_self_use_of_declaration_symbol() {
    let source = concat!(
        "X \\+\\ Y;\n",
        "func SlashDef: X \\+\\ Y -> set equals X \\+\\ Y;\n",
        "X \\+\\ Y;"
    );
    let (_, stream) = disambiguate_local_source(source, ParserLexContext::general());

    let symbol_positions = source
        .match_indices("\\+\\")
        .map(|(position, _)| position)
        .collect::<Vec<_>>();
    assert_eq!(symbol_positions.len(), 4);
    assert_eq!(
        symbol_positions
            .iter()
            .map(|position| {
                stream
                    .tokens
                    .iter()
                    .find(|token| token.span.start == *position)
                    .expect("each spelling should produce a token at its start")
                    .kind
            })
            .collect::<Vec<_>>(),
        vec![
            TokenKind::ErrorRecovery,
            TokenKind::UserSymbol,
            TokenKind::ErrorRecovery,
            TokenKind::UserSymbol,
        ]
    );
    for position in [symbol_positions[0], symbol_positions[2]] {
        assert!(stream.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == LexDiagnosticCode::NoValidTokenCandidate
                && diagnostic.span.start == position
        }));
    }
}

#[test]
fn disambiguator_filters_declaration_kind_without_weakening_reserved_controls() {
    let source = concat!(
        "func SlashDef: X \\+\\ Y -> set equals X;\n",
        "func BadEquals: X = Y -> set equals X;\n",
        "func BadAnnotation: X @[ Y -> set equals X;"
    );
    let context = ParserLexContext::general()
        .with_user_symbol_kinds(UserSymbolKindSet::only(UserSymbolKind::Predicate));
    let (locals, stream) = disambiguate_local_source(source, context);

    let symbol_position = source
        .find("\\+\\")
        .expect("declaration symbol should exist");
    let token = stream
        .tokens
        .iter()
        .find(|token| token.span.start == symbol_position)
        .expect("declaration symbol token should exist");
    assert_eq!(token.kind, TokenKind::ErrorRecovery);
    assert_eq!(
        stream
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.span.start == symbol_position)
            .map(|diagnostic| diagnostic.code),
        Some(LexDiagnosticCode::ParserContextRejectedCandidate)
    );
    assert_eq!(locals.user_symbols.len(), 1);
    assert!(
        stream
            .tokens
            .iter()
            .any(|token| token.kind == TokenKind::ReservedSymbol && token.lexeme == "=")
    );
    assert!(
        stream
            .tokens
            .iter()
            .any(|token| token.kind == TokenKind::ReservedSymbol && token.lexeme == "@[")
    );
}

#[test]
fn disambiguator_recognizes_strings_only_when_required() {
    let env = build_lexical_environment(&[], &[]).expect("environment should build");
    let raw = scan_raw("\"abc\"").expect("source should raw scan");
    let skeleton = build_scope_skeleton(&raw);
    let string_stream = disambiguate(&raw, &env, &ParserLexContext::string_required(), &skeleton);
    let general_stream = disambiguate(&raw, &env, &ParserLexContext::general(), &skeleton);

    assert_eq!(
        string_stream
            .tokens
            .iter()
            .map(|token| (token.kind, token.lexeme.as_str()))
            .collect::<Vec<_>>(),
        vec![(TokenKind::StringLiteral, "\"abc\"")]
    );
    assert_eq!(
        general_stream
            .tokens
            .iter()
            .map(|token| token.kind)
            .collect::<Vec<_>>(),
        vec![
            TokenKind::ErrorRecovery,
            TokenKind::Identifier,
            TokenKind::ErrorRecovery,
        ]
    );
    assert_eq!(
        general_stream
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.code)
            .collect::<Vec<_>>(),
        vec![
            LexDiagnosticCode::ParserContextRejectedCandidate,
            LexDiagnosticCode::NoValidTokenCandidate,
        ]
    );
    assert!(string_stream.diagnostics.is_empty());
}

#[test]
fn disambiguator_preserves_final_token_spans() {
    let env = build_lexical_environment(
        &[resolved_import("std.symbols")],
        &[summary(
            "std.symbols",
            88,
            &[exported("*+", "std.symbols#star_plus", "std.symbols", 0)],
        )],
    )
    .expect("environment should build");
    let raw = scan_raw("x*+y").expect("source should raw scan");
    let skeleton = build_scope_skeleton(&raw);
    let stream = disambiguate(&raw, &env, &ParserLexContext::general(), &skeleton);

    assert_eq!(
        stream.tokens,
        vec![
            token(TokenKind::Identifier, "x", 0, 1),
            token(TokenKind::UserSymbol, "*+", 1, 3),
            token(TokenKind::Identifier, "y", 3, 4),
        ]
    );
    assert!(stream.diagnostics.is_empty());
}

#[test]
fn disambiguator_reports_context_rejection_stably() {
    let env = build_lexical_environment(&[], &[]).expect("environment should build");
    let raw = scan_raw(":").expect("source should raw scan");
    let skeleton = build_scope_skeleton(&raw);
    let stream = disambiguate(
        &raw,
        &env,
        &ParserLexContext::identifier_required(),
        &skeleton,
    );

    assert_eq!(
        stream
            .tokens
            .iter()
            .map(|token| (token.kind, token.lexeme.as_str()))
            .collect::<Vec<_>>(),
        vec![(TokenKind::ErrorRecovery, ":")]
    );
    assert_eq!(
        stream
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.code)
            .collect::<Vec<_>>(),
        vec![LexDiagnosticCode::ParserContextRejectedCandidate]
    );
    assert_eq!(stream.tokens[0].span, stream.diagnostics[0].span);
    assert_eq!(
        stream.diagnostics[0].payload,
        LexDiagnosticPayload::ParserContextRejectedCandidate {
            mode: ParserLexMode::IdentifierRequired,
            rejected_lexeme: ":".to_owned(),
            candidates: vec![RejectedTokenCandidate {
                kind: TokenKind::ReservedSymbol,
                lexeme: ":".to_owned(),
                span: SourceSpan { start: 0, end: 1 },
            }],
            recovery: LexRecoveryHint::EmitErrorRecoveryToken,
        }
    );
}

#[test]
fn disambiguator_diagnostics_carry_structured_recovery_payloads() {
    let env = build_lexical_environment(&[], &[]).expect("environment should build");

    let raw = scan_raw("\"").expect("source should raw scan");
    let skeleton = build_scope_skeleton(&raw);
    let no_candidate = disambiguate(&raw, &env, &ParserLexContext::general(), &skeleton);
    assert_eq!(
        no_candidate.diagnostics[0].payload,
        LexDiagnosticPayload::NoValidTokenCandidate {
            rejected_lexeme: "\"".to_owned(),
            recovery: LexRecoveryHint::EmitErrorRecoveryToken,
        }
    );

    let raw = scan_raw("\"bad\\n\"").expect("source should raw scan");
    let skeleton = build_scope_skeleton(&raw);
    let malformed = disambiguate(&raw, &env, &ParserLexContext::string_required(), &skeleton);
    assert_eq!(
        malformed.diagnostics[0].payload,
        LexDiagnosticPayload::MalformedStringLiteral {
            opening_quote: '"',
            reason: MalformedStringLiteralReason::UnsupportedEscape { escape: 'n' },
            recovery: LexRecoveryHint::EmitErrorRecoveryToken,
        }
    );

    for (source, reason) in [
        (
            "\"unterminated",
            MalformedStringLiteralReason::MissingClosingQuote,
        ),
        ("\"dangling\\", MalformedStringLiteralReason::DanglingEscape),
    ] {
        let raw = scan_raw(source).expect("source should raw scan");
        let skeleton = build_scope_skeleton(&raw);
        let malformed = disambiguate(&raw, &env, &ParserLexContext::string_required(), &skeleton);

        assert_eq!(
            malformed.diagnostics[0].payload,
            LexDiagnosticPayload::MalformedStringLiteral {
                opening_quote: '"',
                reason,
                recovery: LexRecoveryHint::EmitErrorRecoveryToken,
            },
            "{source:?}"
        );
    }

    let raw = scan_raw("\"abc\"").expect("source should raw scan");
    let skeleton = build_scope_skeleton(&raw);
    let rejected = disambiguate(&raw, &env, &ParserLexContext::general(), &skeleton);
    assert_eq!(
        rejected.diagnostics[0].payload,
        LexDiagnosticPayload::ParserContextRejectedCandidate {
            mode: ParserLexMode::General,
            rejected_lexeme: "\"".to_owned(),
            candidates: vec![RejectedTokenCandidate {
                kind: TokenKind::StringLiteral,
                lexeme: "\"abc\"".to_owned(),
                span: SourceSpan { start: 0, end: 5 },
            }],
            recovery: LexRecoveryHint::EmitErrorRecoveryToken,
        }
    );
}

#[test]
fn disambiguator_unsupported_raw_token_payload_identifies_raw_token() {
    let env = build_lexical_environment(&[], &[]).expect("environment should build");
    let raw = crate::RawTokenStream::new(vec![RawToken::new(
        RawTokenKind::Error,
        "\u{000b}",
        SourceSpan::new(0, 1),
    )]);
    let skeleton = build_scope_skeleton(&raw);
    let stream = disambiguate(&raw, &env, &ParserLexContext::general(), &skeleton);

    assert_eq!(
        stream.diagnostics[0].payload,
        LexDiagnosticPayload::UnsupportedRawToken {
            raw_kind: RawTokenKind::Error,
            raw_lexeme: "\u{000b}".to_owned(),
            recovery: LexRecoveryHint::EmitErrorRecoveryToken,
        }
    );
}

#[test]
fn batch_disambiguation_matches_single_raw_token_calls_with_context_changes() {
    let env = build_lexical_environment(
        &[resolved_import("std.ops")],
        &[summary(
            "std.ops",
            101,
            &[
                exported("+", "std.ops#plus", "std.ops", 0),
                exported("+*+", "std.ops#plus_star_plus", "std.ops", 1),
                exported_with_metadata(
                    "R-module",
                    "std.ops#module",
                    "std.ops",
                    2,
                    UserSymbolKind::Mode,
                    UserSymbolArity::exact(0),
                ),
            ],
        )],
    )
    .expect("environment should build");
    for source in [
        " \tx+*+y A.B \"λ🙂\" : @latex \r",
        concat!(
            "R-module; definition let n,X be set; ",
            "mode Label: R-module is set; ",
            "attr Attr: X is n-C-star-algebra means X = X; end; ",
            "R-module; C-star-algebra; R-module;"
        ),
    ] {
        let recovered = scan_raw_recoverable(source);
        let mut raw = crate::RawTokenStream::new(recovered.tokens);
        // Frontend string protection supplies one raw token even for Unicode text.
        if let Some(start) = source.find('"') {
            let literal = "\"λ🙂\"";
            let end = start + literal.len();
            let index = raw.tokens.partition_point(|token| token.span.start < start);
            raw.tokens
                .retain(|token| token.span.end <= start || token.span.start >= end);
            raw.tokens.insert(
                index,
                RawToken::new(
                    RawTokenKind::LexemeRun,
                    literal,
                    SourceSpan::new(start, end),
                ),
            );
        }
        let locals = collect_local_lexical_declarations(&raw, module_id("current"));
        let skeleton = build_scope_skeleton(&raw);
        let rejected_mode = source.rfind("R-module");
        let context_at = |position| {
            let suffix = &source[position..];
            if suffix.starts_with("A.B") {
                ParserLexContext::namespace_path()
            } else if suffix.starts_with('"') {
                ParserLexContext::string_required()
            } else if suffix.starts_with(':') {
                ParserLexContext::identifier_required()
            } else if suffix.starts_with("@latex") {
                ParserLexContext::recovery()
            } else if Some(position) == rejected_mode {
                ParserLexContext::general()
                    .with_user_symbol_kinds(UserSymbolKindSet::only(UserSymbolKind::Predicate))
            } else {
                ParserLexContext::general()
            }
        };
        let starts = std::cell::RefCell::new(Vec::new());
        let batch = crate::disambiguate_with_contexts(
            &raw,
            &env,
            &locals,
            |position| {
                starts.borrow_mut().push(position);
                context_at(position)
            },
            &skeleton,
        );
        let mut expected = crate::TokenStream::new(Vec::new(), Vec::new());
        for raw_token in raw.tokens() {
            let one = crate::RawTokenStream::new(vec![raw_token.clone()]);
            let stream = disambiguate_with_local_declarations(
                &one,
                &env,
                &locals,
                &context_at(raw_token.span.start),
                &skeleton,
            );
            expected.tokens.extend(stream.tokens);
            expected.diagnostics.extend(stream.diagnostics);
        }
        assert_eq!(batch, expected, "{source:?}");
        assert_eq!(
            starts.into_inner(),
            raw.tokens()
                .iter()
                .map(|token| token.span.start)
                .collect::<Vec<_>>()
        );
        assert_final_token_spans_point_to_lexemes(source, batch.tokens());
        assert!(!batch.diagnostics.is_empty());
        if locals.user_symbols.is_empty() {
            assert!(!recovered.diagnostics.is_empty());
            assert!(batch.tokens.iter().any(|token| token.lexeme == "+*+"));
            assert!(
                batch
                    .tokens
                    .iter()
                    .any(|token| token.kind == TokenKind::StringLiteral)
            );
            assert!(
                batch.diagnostics.iter().any(|diagnostic| {
                    diagnostic.code == LexDiagnosticCode::UnsupportedRawToken
                })
            );
        } else {
            assert_eq!(locals.user_symbols.len(), 2);
            for name in ["R-module", "C-star-algebra"] {
                assert!(
                    batch.tokens.iter().any(|token| {
                        token.kind == TokenKind::UserSymbol && token.lexeme == name
                    })
                );
            }
        }
    }
}

#[test]
fn batch_disambiguation_resets_attribute_prefix_history_between_raw_tokens() {
    let source = "definition let X be set; attr Attr: X is X-C-star-algebra means X = X; end;";
    let original = scan_raw(source).expect("source should raw scan");
    let locals = collect_local_lexical_declarations(&original, module_id("current"));
    assert_eq!(locals.user_symbols.len(), 1);
    assert_eq!(locals.user_symbols[0].spelling, "C-star-algebra");
    let skeleton = build_scope_skeleton(&original);
    let start = source.find("X-C-star-algebra").unwrap();
    let raw = crate::RawTokenStream::new(vec![
        RawToken::new(
            RawTokenKind::LexemeRun,
            "X",
            SourceSpan::new(start, start + 1),
        ),
        RawToken::new(
            RawTokenKind::LexemeRun,
            "-C-star-algebra",
            SourceSpan::new(start + 1, start + "X-C-star-algebra".len()),
        ),
    ]);
    let env = build_lexical_environment(&[], &[]).expect("environment should build");
    let context = ParserLexContext::general();
    let batch = crate::disambiguate_with_contexts(&raw, &env, &locals, |_| context, &skeleton);
    let mut expected = crate::TokenStream::new(Vec::new(), Vec::new());
    for raw_token in raw.tokens() {
        let one = crate::RawTokenStream::new(vec![raw_token.clone()]);
        let stream = disambiguate_with_local_declarations(&one, &env, &locals, &context, &skeleton);
        expected.tokens.extend(stream.tokens);
        expected.diagnostics.extend(stream.diagnostics);
    }
    assert_eq!(batch, expected);
    assert!(!batch.diagnostics.is_empty());
    let uniform = disambiguate_with_local_declarations(&raw, &env, &locals, &context, &skeleton);
    assert_ne!(batch, uniform);
    assert!(uniform.diagnostics.is_empty());
}
