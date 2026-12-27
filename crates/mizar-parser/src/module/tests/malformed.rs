use super::*;

fn predicate_argument_case_tokens(source_id: SourceId, formula: &str) -> Vec<ParserToken> {
    let source = format!("theorem Case : {formula} ; theorem Following : thesis ;");
    let entries = source
        .split_whitespace()
        .map(|text| {
            let kind = match text {
                "theorem" | "thesis" | "in" | "not" | "do" | "does" => {
                    ParserTokenKind::ReservedWord
                }
                "P" | "R" | "divides" | "f" => ParserTokenKind::UserSymbol,
                "(" | ")" | "[" | "]" | ":" | ";" | "," | "&" | "=" | "<>" | "." => {
                    ParserTokenKind::ReservedSymbol
                }
                _ => ParserTokenKind::Identifier,
            };
            (text, kind)
        })
        .collect::<Vec<_>>();
    token_sequence(source_id, &entries)
}

#[test]
fn chain_continuation_needs_an_operand_after_a_template_suffix() {
    use SurfaceNodeKind::{ApplicationTerm, PredicateSegment, TemplateArguments};

    let id = source_id(231);
    for (tail, head, operand) in [
        ("in [ p , q ]", "in", "[ p , q ]"),
        ("in [ p , q ] r", "in [ p , q ]", "r"),
        ("in", "in", ""),
    ] {
        let source = format!(
            "definition let m , n , d , e be set ; pred Link : m in [ d , e ] n means m = n ; end ; \
             theorem Arc : u = v {tail} ; lemma Tail : z = z ;"
        );
        let entries = source
            .split_whitespace()
            .map(|word| {
                let kind = match word {
                    "definition" | "let" | "be" | "set" | "pred" | "in" | "means" | "end"
                    | "theorem" | "lemma" => ParserTokenKind::ReservedWord,
                    "," | ";" | ":" | "[" | "]" | "=" => ParserTokenKind::ReservedSymbol,
                    _ => ParserTokenKind::Identifier,
                };
                (word, kind)
            })
            .collect::<Vec<_>>();
        let tokens = token_sequence(id, &entries);
        let output = parse(ParseRequest::new(
            id,
            Edition::new("2026"),
            tokens.clone(),
            vec![],
        ));
        let ast = output.ast.expect("retain the chain and following lemma");
        let span = |text: &str| {
            let start = source.rfind(text).unwrap();
            range(id, start, start + text.len())
        };
        let lemma = single_node(&ast, |k| matches!(k, SurfaceNodeKind::LemmaItem));
        assert_eq!(lemma.range, span("lemma Tail : z = z ;"));
        assert_eq!(formula_root_for_label(&ast, "Tail").range, span("z = z"));
        let chain = formula_root_for_label(&ast, "Arc");
        assert!(matches!(chain.kind, SurfaceNodeKind::PredicateApplication));
        let segments = structural_children(&ast, chain);
        assert_eq!(segments.len(), 2);
        assert!(segments.iter().all(|s| matches!(s.kind, PredicateSegment)));
        assert_eq!(direct_token_texts(&ast, segments[0]), ["="]);
        assert_eq!(segments[0].range, span("u = v"));
        assert_eq!(segments[1].range, span(tail));
        let parts = structural_children(&ast, segments[1]);
        assert_eq!(parts.len(), 2);
        assert!(matches!(parts[0].kind, SurfaceNodeKind::PredicateHead));
        if operand.is_empty() {
            assert_eq!(output.diagnostics.len(), 1);
            assert_matches_expected_diagnostic(
                &output.diagnostics[0],
                &tokens,
                &ExpectedParserDiagnostic::term("expected term after predicate-chain head", ";", 3),
            );
            let at = output.diagnostics[0].primary.start;
            assert_eq!(parts[1].range, range(id, at, at));
            assert!(matches!(
                parts[1].kind,
                SurfaceNodeKind::ErrorRecovery(SyntaxRecoveryKind::MissingTerm)
            ));
        } else {
            assert!(
                output.diagnostics.is_empty(),
                "{tail}: {:?}",
                output.diagnostics
            );
            assert!(ast.nodes().iter().all(|n| !n.recovered));
            assert!(matches!(parts[1].kind, SurfaceNodeKind::TermExpression));
            assert_eq!(parts[1].range, span(operand));
            let (owner, kind) = if head == "in" {
                (parts[1], ApplicationTerm)
            } else {
                (parts[0], TemplateArguments)
            };
            let brackets = structural_children(&ast, owner)[0];
            assert_eq!(brackets.kind, kind);
            assert_eq!(brackets.range, span("[ p , q ]"));
        }
        assert_eq!(parts[0].range, span(head));
    }
}

#[test]
fn chain_bracket_reading_preserves_logical_actual_recovery() {
    use SurfaceNodeKind::{ApplicationTerm, TemplateArguments};

    let id = source_id(231);
    for (formula, expected, missing) in [
        ("i <> j R [ k , in ]", TemplateArguments, true),
        ("i <> j R [ k , h ]", ApplicationTerm, false),
        ("i <> j R [ k , h ] = w", ApplicationTerm, false),
        ("i <> j R [ k , h ] w", TemplateArguments, false),
    ] {
        let tokens = predicate_argument_case_tokens(id, formula);
        let output = parse(ParseRequest::new(
            id,
            Edition::new("2026"),
            tokens.clone(),
            vec![],
        ));
        let ast = output.ast.unwrap();
        assert_eq!(
            formula_root_for_label(&ast, "Following").range,
            nth_token_range(&tokens, "thesis", 0)
        );
        if missing {
            assert_eq!(output.diagnostics.len(), 1, "{:?}", output.diagnostics);
            assert_matches_expected_diagnostic(
                &output.diagnostics[0],
                &tokens,
                &ExpectedParserDiagnostic::term("expected term after predicate-chain head", ";", 0),
            );
        } else {
            assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
            assert!(ast.nodes().iter().all(|n| !n.recovered));
        }
        let bracket = single_node(&ast, |k| matches!(k, TemplateArguments | ApplicationTerm));
        assert_eq!(bracket.kind, expected);
        assert_eq!(bracket.range.start, nth_token_range(&tokens, "[", 0).start);
        assert_eq!(bracket.range.end, nth_token_range(&tokens, "]", 0).end);
    }
}

#[test]
fn grouped_mixed_predicate_chains_parse_and_recover_following_theorem() {
    for formula in [
        "x R ( y ) = z",
        "x = y R ( z )",
        "( x , y ) R ( z ) in x",
        "not x divides y = z",
        "x do not divides y = z",
        "x divides ( y , z ) = w",
        "x divides [ y ] = R . carrier",
    ] {
        let source_id = source_id(232);
        let output = parse(ParseRequest::new(
            source_id,
            Edition::new("2026"),
            predicate_argument_case_tokens(source_id, formula),
            Vec::new(),
        ));
        assert!(
            output.diagnostics.is_empty(),
            "{formula}: expected a complete grouped mixed chain: {:?}",
            output.diagnostics
        );
        let ast = output.ast.expect("grouped chain should keep an AST");
        assert_eq!(
            count_nodes(&ast, |kind| matches!(kind, SurfaceNodeKind::TheoremItem)),
            2,
            "{formula}: preserve following theorem"
        );
        assert_eq!(
            count_nodes(&ast, |kind| matches!(
                kind,
                SurfaceNodeKind::FormulaExpression
            )),
            2,
            "{formula}: preserve both formula hosts"
        );
        assert!(
            ast.nodes().iter().all(|node| !node.recovered),
            "{formula}: accepted chain must not carry recovery nodes"
        );
    }
}

#[test]
fn malformed_predicate_argument_groups_recover_before_the_following_theorem() {
    for formula in [
        "P ( )",
        "( ) P",
        "P ( x , )",
        "P ( , x )",
        "( x , ) P",
        "( , x ) P",
        "P ( x , y",
        "( x , y P",
        "P ( x , y ]",
        "P ( x & y )",
        "P ( x = y )",
        "x = ( y , z )",
        "( x , y ) = z",
        "in = z",
        "x in y in",
        "x = y =",
        "x does not = z",
        "x divides y do not <> z",
        "P ( x , y ) , z",
        "( x , y ) , z R x",
        "x divides ( y ) =",
    ] {
        let source_id = source_id(230);
        let tokens = predicate_argument_case_tokens(source_id, formula);
        let formula_start = tokens[3].span.start;
        let following_start = tokens
            .iter()
            .filter(|token| token.text.as_ref() == "theorem")
            .nth(1)
            .unwrap()
            .span
            .start;
        let output = parse(ParseRequest::new(
            source_id,
            Edition::new("2026"),
            tokens,
            Vec::new(),
        ));
        assert!(
            output.diagnostics.iter().any(|diagnostic| matches!(
                diagnostic.code,
                SyntaxDiagnosticCode::MalformedFormulaExpression
                    | SyntaxDiagnosticCode::MalformedTermExpression
                    | SyntaxDiagnosticCode::MissingSemicolon
            )),
            "{formula}: expected a syntax diagnostic: {:?}",
            output.diagnostics
        );
        assert!(
            output.diagnostics.iter().any(|diagnostic| {
                diagnostic.primary.start >= formula_start
                    && diagnostic.primary.end <= following_start
            }),
            "{formula}: retain a diagnostic at the malformed formula: {:?}",
            output.diagnostics
        );
        let ast = output
            .ast
            .expect("malformed arguments should retain an AST");
        // Unclosed groups retain the existing nesting-based tail recovery.
        if formula.contains('(') && !formula.contains(')') {
            assert!(ast.nodes().iter().any(|node| node.recovered));
            continue;
        }
        assert_eq!(
            count_nodes(&ast, |kind| matches!(kind, SurfaceNodeKind::TheoremItem)),
            2,
            "{formula}: preserve the following theorem"
        );
        assert_eq!(
            count_nodes(&ast, |kind| matches!(
                kind,
                SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis)
            )),
            1,
            "{formula}: preserve the following theorem's formula"
        );
        if output
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code != SyntaxDiagnosticCode::MissingSemicolon)
        {
            assert!(
                ast.nodes().iter().any(|node| matches!(
                    node.kind,
                    SurfaceNodeKind::ErrorRecovery(_)
                ) && node.range.end <= following_start),
                "{formula}: malformed argument syntax needs local recovery"
            );
        }
    }
}

#[test]
fn predicate_argument_groups_preserve_inline_and_nullary_controls() {
    for (formula, inline) in [("Q ( )", true), ("Q ( x )", true), ("P", false)] {
        let source_id = source_id(231);
        let output = parse(ParseRequest::new(
            source_id,
            Edition::new("2026"),
            predicate_argument_case_tokens(source_id, formula),
            Vec::new(),
        ));
        assert!(
            output.diagnostics.is_empty(),
            "{formula}: existing inline/nullary syntax: {:?}",
            output.diagnostics
        );
        let ast = output.ast.unwrap();
        assert_eq!(
            count_nodes(&ast, |kind| matches!(
                kind,
                SurfaceNodeKind::InlinePredicateApplication
            )),
            usize::from(inline),
            "{formula}: preserve identifier-based inline classification"
        );
        assert_eq!(
            count_nodes(&ast, |kind| matches!(
                kind,
                SurfaceNodeKind::PredicateApplication
            )),
            usize::from(!inline),
            "{formula}: preserve ordinary nullary classification"
        );
        assert_eq!(
            count_nodes(&ast, |kind| matches!(
                kind,
                SurfaceNodeKind::ErrorRecovery(_)
            )),
            0,
            "{formula}: valid controls need no recovery"
        );
    }
}

#[test]
fn malformed_top_level_annotation_prefix_still_finds_the_host_item() {
    let source_id = source_id(70);
    let tokens = token_sequence(
        source_id,
        &[
            ("@[", ParserTokenKind::ReservedSymbol),
            ("label", ParserTokenKind::Identifier),
            ("theorem", ParserTokenKind::ReservedWord),
            ("Recovered", ParserTokenKind::Identifier),
            (":", ParserTokenKind::ReservedSymbol),
            ("thesis", ParserTokenKind::ReservedWord),
            (";", ParserTokenKind::ReservedSymbol),
            ("lemma", ParserTokenKind::ReservedWord),
            ("Next", ParserTokenKind::Identifier),
            (":", ParserTokenKind::ReservedSymbol),
            ("thesis", ParserTokenKind::ReservedWord),
            (";", ParserTokenKind::ReservedSymbol),
        ],
    );
    let output = parse(ParseRequest::new(
        source_id,
        Edition::new("2026"),
        tokens,
        Vec::new(),
    ));

    assert!(!output.diagnostics.is_empty());
    assert!(
        output
            .diagnostics
            .iter()
            .all(|diagnostic| diagnostic.code == SyntaxDiagnosticCode::MalformedAnnotation),
        "malformed annotation should not fall through to unexpected top-level recovery: {:?}",
        output.diagnostics
    );
    let ast = output
        .ast
        .expect("malformed annotation prefix should preserve the following theorem");
    let item_list = single_node(&ast, |kind| matches!(kind, SurfaceNodeKind::ItemList));
    assert_eq!(item_list.children.len(), 2);
    assert!(matches!(
        ast.node(item_list.children[0]).unwrap().kind,
        SurfaceNodeKind::TheoremItem
    ));
    assert!(matches!(
        ast.node(item_list.children[1]).unwrap().kind,
        SurfaceNodeKind::LemmaItem
    ));
}

#[test]
fn malformed_annotation_argument_delimiter_still_finds_nested_hosts() {
    let source_id = source_id(71);
    let tokens = token_sequence(
        source_id,
        &[
            ("theorem", ParserTokenKind::ReservedWord),
            ("StatementHost", ParserTokenKind::Identifier),
            (":", ParserTokenKind::ReservedSymbol),
            ("thesis", ParserTokenKind::ReservedWord),
            ("proof", ParserTokenKind::ReservedWord),
            ("@custom", ParserTokenKind::AnnotationMarker),
            ("(", ParserTokenKind::ReservedSymbol),
            ("note", ParserTokenKind::Identifier),
            ("thus", ParserTokenKind::ReservedWord),
            ("thesis", ParserTokenKind::ReservedWord),
            (";", ParserTokenKind::ReservedSymbol),
            ("@custom", ParserTokenKind::AnnotationMarker),
            ("(", ParserTokenKind::ReservedSymbol),
            ("\"note\"", ParserTokenKind::StringLiteral),
            ("thesis", ParserTokenKind::ReservedWord),
            ("by", ParserTokenKind::ReservedWord),
            ("A", ParserTokenKind::Identifier),
            (";", ParserTokenKind::ReservedSymbol),
            ("end", ParserTokenKind::ReservedWord),
            (";", ParserTokenKind::ReservedSymbol),
            ("definition", ParserTokenKind::ReservedWord),
            ("@custom", ParserTokenKind::AnnotationMarker),
            ("(", ParserTokenKind::ReservedSymbol),
            ("note", ParserTokenKind::Identifier),
            ("theorem", ParserTokenKind::ReservedWord),
            ("DefHost", ParserTokenKind::Identifier),
            (":", ParserTokenKind::ReservedSymbol),
            ("thesis", ParserTokenKind::ReservedWord),
            (";", ParserTokenKind::ReservedSymbol),
            ("algorithm", ParserTokenKind::ReservedWord),
            ("guarded", ParserTokenKind::Identifier),
            ("(", ParserTokenKind::ReservedSymbol),
            (")", ParserTokenKind::ReservedSymbol),
            ("->", ParserTokenKind::ReservedSymbol),
            ("object", ParserTokenKind::ReservedWord),
            ("do", ParserTokenKind::ReservedWord),
            ("@trace", ParserTokenKind::AnnotationMarker),
            ("(", ParserTokenKind::ReservedSymbol),
            ("\"entry\"", ParserTokenKind::StringLiteral),
            ("assert", ParserTokenKind::ReservedWord),
            ("thesis", ParserTokenKind::ReservedWord),
            (";", ParserTokenKind::ReservedSymbol),
            ("end", ParserTokenKind::ReservedWord),
            (";", ParserTokenKind::ReservedSymbol),
            ("end", ParserTokenKind::ReservedWord),
            (";", ParserTokenKind::ReservedSymbol),
            ("registration", ParserTokenKind::ReservedWord),
            ("@custom", ParserTokenKind::AnnotationMarker),
            ("(", ParserTokenKind::ReservedSymbol),
            ("reg", ParserTokenKind::Identifier),
            ("let", ParserTokenKind::ReservedWord),
            ("x", ParserTokenKind::Identifier),
            ("be", ParserTokenKind::ReservedWord),
            ("set", ParserTokenKind::ReservedWord),
            (";", ParserTokenKind::ReservedSymbol),
            ("end", ParserTokenKind::ReservedWord),
            (";", ParserTokenKind::ReservedSymbol),
        ],
    );
    let output = parse(ParseRequest::new(
        source_id,
        Edition::new("2026"),
        tokens,
        Vec::new(),
    ));

    assert_eq!(output.diagnostics.len(), 5, "{:?}", output.diagnostics);
    assert!(
        output
            .diagnostics
            .iter()
            .all(|diagnostic| diagnostic.code == SyntaxDiagnosticCode::MalformedAnnotation),
        "malformed annotation delimiter recovery diagnostics should stay annotation-local: {:?}",
        output.diagnostics
    );
    let ast = output
        .ast
        .expect("malformed nested annotation prefixes should preserve their hosts");
    assert_eq!(
        count_nodes(&ast, |kind| matches!(
            kind,
            SurfaceNodeKind::AnnotatedStatement
        )),
        2
    );
    assert_eq!(
        count_nodes(&ast, |kind| matches!(
            kind,
            SurfaceNodeKind::AnnotatedDefinitionContent
        )),
        1
    );
    assert_eq!(
        count_nodes(&ast, |kind| matches!(
            kind,
            SurfaceNodeKind::AnnotatedAlgorithmStatement
        )),
        1
    );
    assert_eq!(
        count_nodes(&ast, |kind| matches!(
            kind,
            SurfaceNodeKind::AnnotatedRegistrationContent
        )),
        1
    );
    assert_eq!(
        count_nodes(&ast, |kind| matches!(kind, SurfaceNodeKind::TheoremItem)),
        2
    );
    assert_eq!(
        count_nodes(&ast, |kind| matches!(
            kind,
            SurfaceNodeKind::ConclusionStatement
        )),
        1
    );
    assert_eq!(
        count_nodes(&ast, |kind| matches!(
            kind,
            SurfaceNodeKind::CompactStatement
        )),
        1
    );
    assert_eq!(
        count_nodes(&ast, |kind| matches!(
            kind,
            SurfaceNodeKind::AssertStatement
        )),
        1
    );
    assert_eq!(
        count_nodes(&ast, |kind| matches!(
            kind,
            SurfaceNodeKind::RegistrationParameter
        )),
        1
    );
}

#[test]
fn malformed_library_annotation_still_finds_identifier_start_hosts() {
    let source_id = source_id(72);
    let tokens = token_sequence(
        source_id,
        &[
            ("theorem", ParserTokenKind::ReservedWord),
            ("StatementHost", ParserTokenKind::Identifier),
            (":", ParserTokenKind::ReservedSymbol),
            ("thesis", ParserTokenKind::ReservedWord),
            ("proof", ParserTokenKind::ReservedWord),
            ("@[", ParserTokenKind::ReservedSymbol),
            ("bad", ParserTokenKind::Identifier),
            ("Step", ParserTokenKind::Identifier),
            (":", ParserTokenKind::ReservedSymbol),
            ("thesis", ParserTokenKind::ReservedWord),
            ("by", ParserTokenKind::ReservedWord),
            ("A", ParserTokenKind::Identifier),
            (";", ParserTokenKind::ReservedSymbol),
            ("end", ParserTokenKind::ReservedWord),
            (";", ParserTokenKind::ReservedSymbol),
            ("definition", ParserTokenKind::ReservedWord),
            ("algorithm", ParserTokenKind::ReservedWord),
            ("guarded", ParserTokenKind::Identifier),
            ("(", ParserTokenKind::ReservedSymbol),
            (")", ParserTokenKind::ReservedSymbol),
            ("->", ParserTokenKind::ReservedSymbol),
            ("object", ParserTokenKind::ReservedWord),
            ("do", ParserTokenKind::ReservedWord),
            ("@[", ParserTokenKind::ReservedSymbol),
            ("bad", ParserTokenKind::Identifier),
            ("x", ParserTokenKind::Identifier),
            (":=", ParserTokenKind::ReservedSymbol),
            ("y", ParserTokenKind::Identifier),
            (";", ParserTokenKind::ReservedSymbol),
            ("end", ParserTokenKind::ReservedWord),
            (";", ParserTokenKind::ReservedSymbol),
            ("end", ParserTokenKind::ReservedWord),
            (";", ParserTokenKind::ReservedSymbol),
        ],
    );
    let output = parse(ParseRequest::new(
        source_id,
        Edition::new("2026"),
        tokens,
        Vec::new(),
    ));

    assert_eq!(output.diagnostics.len(), 2);
    assert!(
        output
            .diagnostics
            .iter()
            .all(|diagnostic| diagnostic.code == SyntaxDiagnosticCode::MalformedAnnotation),
        "malformed library annotation recovery diagnostics should stay annotation-local: {:?}",
        output.diagnostics
    );
    let ast = output
        .ast
        .expect("malformed library annotation should preserve identifier-start hosts");
    assert_eq!(
        count_nodes(&ast, |kind| matches!(
            kind,
            SurfaceNodeKind::AnnotatedStatement
        )),
        1
    );
    assert_eq!(
        count_nodes(&ast, |kind| matches!(
            kind,
            SurfaceNodeKind::AnnotatedAlgorithmStatement
        )),
        1
    );
    assert_eq!(
        count_nodes(&ast, |kind| matches!(
            kind,
            SurfaceNodeKind::CompactStatement
        )),
        1
    );
    assert_eq!(
        count_nodes(&ast, |kind| matches!(
            kind,
            SurfaceNodeKind::AssignmentStatement
        )),
        1
    );
}

#[test]
fn malformed_proof_hint_options_remain_annotation_local() {
    let source_id = source_id(245);
    let tokens = token_sequence(
        source_id,
        &[
            ("@proof_hint", ParserTokenKind::AnnotationMarker),
            ("(", ParserTokenKind::ReservedSymbol),
            ("foo", ParserTokenKind::Identifier),
            (":", ParserTokenKind::ReservedSymbol),
            ("1", ParserTokenKind::Numeral),
            (",", ParserTokenKind::ReservedSymbol),
            ("max_axioms", ParserTokenKind::Identifier),
            (":", ParserTokenKind::ReservedSymbol),
            ("vampire", ParserTokenKind::Identifier),
            (",", ParserTokenKind::ReservedSymbol),
            ("solver", ParserTokenKind::Identifier),
            (":", ParserTokenKind::ReservedSymbol),
            ("10", ParserTokenKind::Numeral),
            (")", ParserTokenKind::ReservedSymbol),
            ("theorem", ParserTokenKind::ReservedWord),
            ("BadOptions", ParserTokenKind::Identifier),
            (":", ParserTokenKind::ReservedSymbol),
            ("thesis", ParserTokenKind::ReservedWord),
            (";", ParserTokenKind::ReservedSymbol),
            ("lemma", ParserTokenKind::ReservedWord),
            ("Next", ParserTokenKind::Identifier),
            (":", ParserTokenKind::ReservedSymbol),
            ("thesis", ParserTokenKind::ReservedWord),
            (";", ParserTokenKind::ReservedSymbol),
        ],
    );
    let output = parse(ParseRequest::new(
        source_id,
        Edition::new("2026"),
        tokens,
        Vec::new(),
    ));

    assert_eq!(output.diagnostics.len(), 3);
    assert!(
        output
            .diagnostics
            .iter()
            .all(|diagnostic| diagnostic.code == SyntaxDiagnosticCode::MalformedAnnotation),
        "malformed proof-hint options should not fall through to top-level recovery: {:?}",
        output.diagnostics
    );
    let ast = output
        .ast
        .expect("malformed proof-hint options should preserve following items");
    assert_eq!(
        count_nodes(&ast, |kind| matches!(kind, SurfaceNodeKind::TheoremItem)),
        1
    );
    assert_eq!(
        count_nodes(&ast, |kind| matches!(kind, SurfaceNodeKind::LemmaItem)),
        1
    );
}

#[test]
fn malformed_annotation_stops_at_host_before_later_stray_closer() {
    let source_id = source_id(73);
    let tokens = token_sequence(
        source_id,
        &[
            ("@custom", ParserTokenKind::AnnotationMarker),
            ("(", ParserTokenKind::ReservedSymbol),
            ("note", ParserTokenKind::Identifier),
            ("theorem", ParserTokenKind::ReservedWord),
            ("OrdinaryHost", ParserTokenKind::Identifier),
            (":", ParserTokenKind::ReservedSymbol),
            ("thesis", ParserTokenKind::ReservedWord),
            (";", ParserTokenKind::ReservedSymbol),
            (")", ParserTokenKind::ReservedSymbol),
            ("lemma", ParserTokenKind::ReservedWord),
            ("AfterOrdinary", ParserTokenKind::Identifier),
            (":", ParserTokenKind::ReservedSymbol),
            ("thesis", ParserTokenKind::ReservedWord),
            (";", ParserTokenKind::ReservedSymbol),
            ("@[", ParserTokenKind::ReservedSymbol),
            ("bad", ParserTokenKind::Identifier),
            ("theorem", ParserTokenKind::ReservedWord),
            ("LibraryHost", ParserTokenKind::Identifier),
            (":", ParserTokenKind::ReservedSymbol),
            ("thesis", ParserTokenKind::ReservedWord),
            (";", ParserTokenKind::ReservedSymbol),
            ("]", ParserTokenKind::ReservedSymbol),
            ("lemma", ParserTokenKind::ReservedWord),
            ("AfterLibrary", ParserTokenKind::Identifier),
            (":", ParserTokenKind::ReservedSymbol),
            ("thesis", ParserTokenKind::ReservedWord),
            (";", ParserTokenKind::ReservedSymbol),
        ],
    );
    let output = parse(ParseRequest::new(
        source_id,
        Edition::new("2026"),
        tokens,
        Vec::new(),
    ));

    assert_eq!(
        output
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.code.clone())
            .collect::<Vec<_>>(),
        vec![
            SyntaxDiagnosticCode::MalformedAnnotation,
            SyntaxDiagnosticCode::UnexpectedTopLevelToken,
            SyntaxDiagnosticCode::MalformedAnnotation,
            SyntaxDiagnosticCode::UnexpectedTopLevelToken,
        ]
    );
    let ast = output
        .ast
        .expect("malformed annotation prefixes should preserve hosts before stray closers");
    assert_eq!(
        count_nodes(&ast, |kind| matches!(kind, SurfaceNodeKind::TheoremItem)),
        2
    );
    assert_eq!(
        count_nodes(&ast, |kind| matches!(kind, SurfaceNodeKind::LemmaItem)),
        2
    );
}
