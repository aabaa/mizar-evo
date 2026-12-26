use super::*;
use crate::env::{SymbolEnv, SymbolEnvIndexes};
use crate::imports::{ImportPathCandidate, ImportPathPrefix, ImportPathResolver};
use crate::module_index::WorkspaceStubModuleIndexProvider;
use crate::resolved_ast::{
    AmbiguousNameRef, FullyQualifiedName, LocalSymbolId, NameRefEntry, NameResolution,
    NameResolutionCandidate, ResolvedArenaBuilder, ResolvedNode, SymbolId,
};
use mizar_build::module_index::{
    DependencyModuleSummaryRef, ModuleIndexEntry, ModuleIndexLocation, PackageIndexEntry,
    PackageIndexSource,
};
use mizar_session::{
    BuildSnapshotId, Edition, Hash, InMemorySessionIdAllocator, SessionIdAllocator, SourceAnchor,
    SourceId,
};
use mizar_syntax::ast::SurfaceNodeKind;
use mizar_syntax::{SurfaceAst, SurfaceAstBuilder, SurfaceFormulaPrefixOperator, SurfaceTokenKind};
use semver::Version;

fn proof_binding_ast(source: SourceId, statements: &[(&str, &str, &str)]) -> SurfaceAst {
    use mizar_syntax::SurfaceBuilderNodeId as Id;
    fn term(builder: &mut SurfaceAstBuilder, source: SourceId, start: usize, name: &str) -> Id {
        let span = range(source, start, start + name.len());
        let token = builder.add_token(SurfaceTokenKind::Identifier, name, span);
        let reference = builder.add_node(SurfaceNodeKind::TermReference, span, vec![token]);
        builder.add_node(SurfaceNodeKind::TermExpression, span, vec![reference])
    }
    let mut builder = SurfaceAstBuilder::new(source);
    let mut blocks = vec![(0, Vec::new())];
    let mut end = 1;
    for (index, &(kind, names, values)) in statements.iter().enumerate() {
        let start = index * 100 + 1;
        end = start + 99;
        if kind == "now" {
            blocks.push((start, Vec::new()));
            continue;
        }
        let (node_kind, children) = match kind {
            "end" => {
                let (start, children) = blocks.pop().unwrap();
                let node = builder.add_node(
                    SurfaceNodeKind::NowStatement,
                    range(source, start, end),
                    children,
                );
                blocks.last_mut().unwrap().1.push(node);
                continue;
            }
            "let" | "given" | "consider" => {
                let segment = source_variable_typed_segment(&mut builder, source, start + 1, names);
                let mut children = vec![segment];
                if kind != "let" {
                    let left = term(&mut builder, source, start + 30, names);
                    let equals = builder.add_token(
                        SurfaceTokenKind::ReservedSymbol,
                        "=",
                        range(source, start + 32, start + 33),
                    );
                    let right = term(&mut builder, source, start + 34, names);
                    let predicate = builder.add_node(
                        SurfaceNodeKind::BuiltinPredicateApplication,
                        range(source, start + 30, start + 35),
                        vec![left, equals, right],
                    );
                    let formula = builder.add_node(
                        SurfaceNodeKind::FormulaExpression,
                        range(source, start + 30, start + 35),
                        vec![predicate],
                    );
                    let proposition = builder.add_node(
                        SurfaceNodeKind::Proposition,
                        range(source, start + 30, start + 35),
                        vec![formula],
                    );
                    children.push(builder.add_node(
                        SurfaceNodeKind::ConditionList,
                        range(source, start + 30, start + 35),
                        vec![proposition],
                    ));
                }
                (
                    match kind {
                        "let" => SurfaceNodeKind::LetStatement,
                        "given" => SurfaceNodeKind::GivenStatement,
                        _ => SurfaceNodeKind::ConsiderStatement,
                    },
                    children,
                )
            }
            "set" | "take" => {
                let mut children = Vec::new();
                for (index, (name, value)) in names.split(',').zip(values.split(',')).enumerate() {
                    let start = start + index * 20 + 1;
                    let rhs = term(&mut builder, source, start + 4, value);
                    let mut parts = Vec::new();
                    if !name.is_empty() {
                        parts.push(builder.add_token(
                            SurfaceTokenKind::Identifier,
                            name,
                            range(source, start, start + name.len()),
                        ));
                        parts.push(builder.add_token(
                            SurfaceTokenKind::ReservedSymbol,
                            "=",
                            range(source, start + 2, start + 3),
                        ));
                    }
                    parts.push(rhs);
                    children.push(builder.add_node(
                        if kind == "set" {
                            SurfaceNodeKind::Equating
                        } else {
                            SurfaceNodeKind::Witness
                        },
                        range(source, start, start + 4 + value.len()),
                        parts,
                    ));
                }
                (
                    if kind == "set" {
                        SurfaceNodeKind::SetStatement
                    } else {
                        SurfaceNodeKind::TakeStatement
                    },
                    children,
                )
            }
            _ => unreachable!(),
        };
        let node = builder.add_node(node_kind, range(source, start, end), children);
        blocks.last_mut().unwrap().1.push(node);
    }
    assert_eq!(blocks.len(), 1);
    let proof = builder.add_node(
        SurfaceNodeKind::ProofBlock,
        range(source, 0, end),
        blocks.pop().unwrap().1,
    );
    let root = builder.add_node(SurfaceNodeKind::Root, range(source, 0, end), vec![proof]);
    builder.finish(Some(root), None)
}

#[test]
fn proof_bindings_resolve_all_forms_conditions_lists_and_nested_scopes() {
    let source = source_id();
    let module = module_id("pkg", "proof_bindings");
    let symbols = SymbolEnv::new(module.clone(), SymbolEnvIndexes::default());
    let ast = proof_binding_ast(
        source,
        &[
            ("let", "x", ""),
            ("given", "y", ""),
            ("consider", "c", ""),
            ("set", "a,b", "x,a"),
            ("take", "t,", "b,b"),
            ("now", "", ""),
            ("let", "x", ""),
            ("set", "a", "x"),
            ("take", "u", "a"),
            ("end", "", ""),
            ("take", "", "x"),
        ],
    );
    let scope = SourceVariableScopeResolver::resolve_proof_bindings(SourceVariableScopeInput::new(
        &ast, &module, &symbols,
    ))
    .unwrap();
    assert_eq!(
        scope
            .bindings()
            .iter()
            .map(|row| row.spelling())
            .collect::<Vec<_>>(),
        ["x", "y", "c", "a", "b", "t", "x", "a", "u"]
    );
    assert_eq!(
        scope.bindings()[5].kind(),
        SourceVariableBindingKind::NamedWitness
    );
    assert_eq!(
        scope.bindings()[8].kind(),
        SourceVariableBindingKind::NamedWitness
    );
    assert_eq!(
        scope
            .references()
            .iter()
            .map(|row| row.binding().index())
            .collect::<Vec<_>>(),
        [1, 1, 2, 2, 0, 3, 4, 4, 6, 7, 0]
    );
    for (index, binding) in scope.bindings().iter().enumerate() {
        assert_eq!(binding.ordinal(), index);
        assert!(binding.captures().is_empty());
    }
    assert_eq!(scope.bindings()[0].scope().path(), [0]);
    assert_eq!(scope.bindings()[6].scope().path(), [0, 5]);
    assert!(scope.thesis().is_none());
    assert!(scope.statements().is_empty());
}

#[test]
fn proof_bindings_exclude_own_rhs_and_duplicates_without_changing_legacy_profiles() {
    let source = source_id();
    let module = module_id("pkg", "proof_bindings");
    let symbols = SymbolEnv::new(module.clone(), SymbolEnvIndexes::default());
    for kind in ["set", "take"] {
        let ast = proof_binding_ast(
            source,
            &[
                ("let", "x", ""),
                ("now", "", ""),
                (kind, "x", "x"),
                ("end", "", ""),
            ],
        );
        let scope = SourceVariableScopeResolver::resolve_proof_bindings(
            SourceVariableScopeInput::new(&ast, &module, &symbols),
        )
        .unwrap();
        assert_eq!(scope.references()[0].binding().index(), 0);
        let old = SourceVariableScopeResolver::resolve_proof_occurrences(
            SourceVariableScopeInput::new(&ast, &module, &symbols),
        )
        .unwrap();
        assert_eq!(old.bindings().len(), if kind == "set" { 2 } else { 1 });
        assert_eq!(
            old.references()[0].binding().index(),
            if kind == "set" { 1 } else { 0 }
        );
        let ast = proof_binding_ast(source, &[(kind, "x", "x")]);
        assert_eq!(
            SourceVariableScopeResolver::resolve_proof_bindings(SourceVariableScopeInput::new(
                &ast, &module, &symbols
            )),
            Err(SourceVariableScopeError::UnresolvedReference)
        );
    }
    for (statements, error) in [
        (
            vec![("let", "x", ""), ("take", "a,b", "b,x")],
            SourceVariableScopeError::ForwardReference,
        ),
        (
            vec![("let", "x", ""), ("set", "a,b", "b,x")],
            SourceVariableScopeError::ForwardReference,
        ),
        (
            vec![("let", "x", ""), ("set", "x", "x")],
            SourceVariableScopeError::DuplicateLocalConstant,
        ),
        (
            vec![("let", "x", ""), ("let", "x", "")],
            SourceVariableScopeError::DuplicateLocalConstant,
        ),
        (
            vec![("let", "x", ""), ("take", "x", "x")],
            SourceVariableScopeError::DuplicateLocalConstant,
        ),
    ] {
        let ast = proof_binding_ast(source, &statements);
        assert_eq!(
            SourceVariableScopeResolver::resolve_proof_bindings(SourceVariableScopeInput::new(
                &ast, &module, &symbols
            )),
            Err(error)
        );
    }
    let ast = proof_binding_ast(source, &[("let", "x", ""), ("set", "x", "x")]);
    assert!(
        SourceVariableScopeResolver::resolve_proof_occurrences(SourceVariableScopeInput::new(
            &ast, &module, &symbols
        ))
        .is_ok()
    );
}

#[test]
fn proof_bindings_reject_malformed_named_witness_separator() {
    let source = source_id();
    let module = module_id("pkg", "proof_bindings");
    let symbols = SymbolEnv::new(module.clone(), SymbolEnvIndexes::default());
    for separator in ["=", ":"] {
        let mut builder = SurfaceAstBuilder::new(source);
        let let_token =
            builder.add_token(SurfaceTokenKind::ReservedWord, "let", range(source, 0, 3));
        let name = builder.add_token(SurfaceTokenKind::Identifier, "x", range(source, 4, 5));
        let being = builder.add_token(
            SurfaceTokenKind::ReservedWord,
            "being",
            range(source, 6, 11),
        );
        let ty = source_variable_type_expression(&mut builder, source, 12);
        let segment = builder.add_node(
            SurfaceNodeKind::QualifiedVariableSegment,
            range(source, 4, 18),
            vec![name, being, ty],
        );
        let semicolon =
            builder.add_token(SurfaceTokenKind::ReservedSymbol, ";", range(source, 18, 19));
        let declaration = builder.add_node(
            SurfaceNodeKind::LetStatement,
            range(source, 0, 19),
            vec![let_token, segment, semicolon],
        );
        let take = builder.add_token(
            SurfaceTokenKind::ReservedWord,
            "take",
            range(source, 20, 24),
        );
        let name = builder.add_token(SurfaceTokenKind::Identifier, "t", range(source, 25, 26));
        let equals = builder.add_token(
            SurfaceTokenKind::ReservedSymbol,
            separator,
            range(source, 27, 28),
        );
        let value = builder.add_token(SurfaceTokenKind::Identifier, "x", range(source, 29, 30));
        let reference = builder.add_node(
            SurfaceNodeKind::TermReference,
            range(source, 29, 30),
            vec![value],
        );
        let value = builder.add_node(
            SurfaceNodeKind::TermExpression,
            range(source, 29, 30),
            vec![reference],
        );
        let witness = builder.add_node(
            SurfaceNodeKind::Witness,
            range(source, 25, 30),
            vec![name, equals, value],
        );
        let semicolon =
            builder.add_token(SurfaceTokenKind::ReservedSymbol, ";", range(source, 30, 31));
        let take = builder.add_node(
            SurfaceNodeKind::TakeStatement,
            range(source, 20, 31),
            vec![take, witness, semicolon],
        );
        let items = builder.add_node(
            SurfaceNodeKind::ItemList,
            range(source, 0, 31),
            vec![declaration, take],
        );
        let unit = builder.add_node(
            SurfaceNodeKind::CompilationUnit,
            range(source, 0, 31),
            vec![items],
        );
        let root = builder.add_node(SurfaceNodeKind::Root, range(source, 0, 31), vec![unit]);
        let ast = builder.finish(Some(root), None);
        assert!(ast.node_views().all(|node| !node.is_recovered()));
        let result = SourceVariableScopeResolver::resolve_proof_bindings(
            SourceVariableScopeInput::new(&ast, &module, &symbols),
        );
        if separator == "=" {
            assert_eq!(result.unwrap().bindings().len(), 2);
        } else {
            assert_eq!(result, Err(SourceVariableScopeError::InvalidShape));
        }
        assert!(
            SourceVariableScopeResolver::resolve_proof_occurrences(SourceVariableScopeInput::new(
                &ast, &module, &symbols
            ))
            .is_ok()
        );
    }
}

fn proof_binding_source_ast(source: SourceId, text: &str) -> SurfaceAst {
    use mizar_frontend::{
        lexical_env::LocalLexicalDeclarations,
        lexing::{ParserLexContext, ParserLexingPlan, ScopeView, Token, TokenStream},
        parsing::{
            MizarParserSeam, OperatorFixityTable, ParseRequest, ParserInputs, ParserSeam,
            StringRequiredContext,
        },
    };
    let raw = mizar_lexer::scan_raw(text).unwrap();
    let environment = mizar_lexer::build_lexical_environment(&[], &[]).unwrap();
    let skeleton = mizar_lexer::build_scope_skeleton(&raw);
    assert!(
        skeleton.diagnostics.is_empty(),
        "{text}: {:?}",
        skeleton.diagnostics
    );
    let context = ParserLexContext::general();
    let lexed = mizar_lexer::disambiguate(&raw, &environment, &context, &skeleton);
    assert!(lexed.diagnostics().is_empty());
    let tokens = TokenStream {
        source_id: source,
        parser_context: context,
        parser_lexing_plan: ParserLexingPlan::uniform(context),
        tokens: lexed
            .tokens()
            .iter()
            .map(|token| Token {
                kind: token.kind,
                text: token.lexeme.as_str().into(),
                span: range(source, token.span.start, token.span.end),
            })
            .collect(),
        scope_view: ScopeView::empty(source),
        local_declarations: LocalLexicalDeclarations::empty(),
        diagnostics: Vec::new(),
    };
    let parsed = MizarParserSeam.parse(ParseRequest::new(
        &tokens,
        ParserInputs::new(
            Edition::new("2026"),
            OperatorFixityTable::empty(),
            StringRequiredContext::None,
        ),
    ));
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    let ast = parsed.ast.unwrap();
    assert!(ast.node_views().all(|node| !node.is_recovered()));
    ast
}

#[test]
fn bracket_mapper_source_controls_preserve_original_occurrences() {
    let source = source_id();
    let module = module_id("pkg", "bracket_mapper");
    let symbols = SymbolEnv::new(module.clone(), SymbolEnvIndexes::default());
    // The bare mapper separates generator collection from bracket acquisition.
    for (body, names, winners) in [
        (
            "z where z is object, w is object : z in A & w in A",
            vec!["A", "z", "w"],
            vec![0, 1, 1, 0, 2, 0],
        ),
        (
            "[z,z] where z is object : z in A",
            vec!["A", "z"],
            vec![0, 1, 1, 1, 0],
        ),
        (
            "[z,w] where z is object, w is object : z in A & w in A",
            vec!["A", "z", "w"],
            vec![0, 1, 2, 1, 0, 2, 0],
        ),
        (
            "[z,z] where z is object, w is object : z in A",
            vec!["A", "z", "w"],
            vec![0, 1, 1, 1, 0],
        ),
    ] {
        let text = format!("theorem T: for A being set holds A in {{ {body} }};");
        let ast = proof_binding_source_ast(source, &text);
        let original = ast.clone();
        let scope = SourceVariableScopeResolver::resolve_occurrences(
            SourceVariableScopeInput::new(&ast, &module, &symbols),
        )
        .expect("source mapper variable occurrences");
        assert_eq!(
            scope
                .bindings()
                .iter()
                .map(|binding| binding.spelling())
                .collect::<Vec<_>>(),
            names
        );
        assert_eq!(
            scope
                .references()
                .iter()
                .map(|reference| reference.binding().index())
                .collect::<Vec<_>>(),
            winners
        );
        // Source offsets and lexical paths are independent of resolver output.
        let declarations = names
            .iter()
            .map(|name| {
                text.find(&format!(
                    "{name} {}",
                    if *name == "A" { "being" } else { "is" }
                ))
                .unwrap()
            })
            .collect::<Vec<_>>();
        let mut uses = names
            .iter()
            .flat_map(|name| text.match_indices(name).map(|(offset, _)| offset))
            .filter(|offset| {
                !declarations.contains(offset)
                    && text
                        .as_bytes()
                        .get(offset + 1)
                        .is_none_or(|byte| !byte.is_ascii_alphanumeric())
                    && offset
                        .checked_sub(1)
                        .and_then(|before| text.as_bytes().get(before))
                        .is_none_or(|byte| !byte.is_ascii_alphanumeric())
            })
            .collect::<Vec<_>>();
        uses.sort_unstable();
        for (index, binding) in scope.bindings().iter().enumerate() {
            assert_eq!(binding.id().index(), index);
            assert_eq!(binding.ordinal(), index);
            assert_eq!(
                binding.range(),
                range(source, declarations[index], declarations[index] + 1)
            );
            assert_eq!(
                binding.scope().path(),
                if index == 0 { &[0][..] } else { &[0, 0][..] }
            );
            assert_eq!(
                binding.kind(),
                if index == 0 {
                    SourceVariableBindingKind::Quantifier
                } else {
                    SourceVariableBindingKind::ComprehensionGenerator
                }
            );
            assert_eq!(
                binding.declared_type().unwrap().radix(),
                if index == 0 {
                    SourceVariableTypeRadix::Set
                } else {
                    SourceVariableTypeRadix::Object
                }
            );
        }
        for (index, reference) in scope.references().iter().enumerate() {
            assert_eq!(reference.id().index(), index);
            assert_eq!(reference.ordinal(), index);
            assert_eq!(
                reference.range(),
                range(source, uses[index], uses[index] + 1)
            );
            assert_eq!(reference.range(), ast.node(reference.node()).unwrap().range);
            assert_eq!(
                reference.scope().path(),
                if index == 0 { &[0][..] } else { &[0, 0][..] }
            );
            assert_eq!(reference.kind(), SourceVariableReferenceKind::Term);
        }
        assert!(scope.thesis().is_none() && scope.statements().is_empty());
        assert_eq!(
            scope,
            SourceVariableScopeResolver::resolve_proof_occurrences(SourceVariableScopeInput::new(
                &ast, &module, &symbols
            ))
            .unwrap()
        );
        if body.starts_with('[') {
            assert_eq!(
                SourceVariableScopeResolver::resolve(SourceVariableScopeInput::new(
                    &ast, &module, &symbols
                )),
                Err(SourceVariableScopeError::InvalidShape)
            );
            assert_eq!(
                SourceVariableScopeResolver::resolve_proof_bindings(SourceVariableScopeInput::new(
                    &ast, &module, &symbols
                )),
                Err(SourceVariableScopeError::InvalidShape)
            );
        }
        assert_eq!(ast, original);
    }
}

#[test]
fn bracket_mapper_admission_preserves_application_and_operand_refusals() {
    let source = source_id();
    let module = module_id("pkg", "bracket_mapper");
    let symbols = SymbolEnv::new(module.clone(), SymbolEnvIndexes::default());
    for formula in [
        "[A,A] = A",
        "A in { z where z is object : [z,z] = A }",
        "A in { { z where z is object : [z,z] = A } where w is object : w in A }",
        "A in { [z] where z is object : z in A }",
        "A in { [z,z,z] where z is object : z in A }",
        "A in { [[z,z],z] where z is object : z in A }",
        "A in { [(z),z] where z is object : z in A }",
        "A in { [z qua expr of object,z] where z is object : z in A }",
        "A in { f(z) where z is object : z in A }",
    ] {
        let ast = proof_binding_source_ast(
            source,
            &format!("theorem T: for A being set holds {formula};"),
        );
        for resolve in [
            SourceVariableScopeResolver::resolve_occurrences,
            SourceVariableScopeResolver::resolve_proof_occurrences,
        ] {
            assert_eq!(
                resolve(SourceVariableScopeInput::new(&ast, &module, &symbols)),
                Err(SourceVariableScopeError::InvalidShape),
                "{formula}"
            );
        }
    }
    for (arity, error) in [
        (1, None),
        (2, Some(SourceVariableScopeError::ArityMismatch)),
    ] {
        let ast = source_variable_inline_functor_ast(source, arity);
        for resolve in [
            SourceVariableScopeResolver::resolve_occurrences,
            SourceVariableScopeResolver::resolve_proof_occurrences,
        ] {
            assert_eq!(
                resolve(SourceVariableScopeInput::new(&ast, &module, &symbols)).err(),
                error
            );
        }
    }
}

#[test]
fn bracket_mapper_requires_authentic_normal_delimiters() {
    let (source, foreign) = distinct_source_ids();
    let module = module_id("pkg", "bracket_mapper");
    let symbols = SymbolEnv::new(module.clone(), SymbolEnvIndexes::default());
    let original = proof_binding_source_ast(
        source,
        "theorem T: for A being set holds A in { [z,z] where z is object : z in A };",
    );
    for corruption in ["open", "close", "comma", "recovery", "source"] {
        let mut builder = SurfaceAstBuilder::new(source);
        let mut nodes = Vec::new();
        for view in original.node_views() {
            let mut span = view.range();
            let node = if let Some(token) = view.as_token() {
                let (mut kind, mut text) = (token.kind, token.text.as_ref());
                if (corruption == "open" && text == "[") || (corruption == "comma" && text == ",") {
                    kind = SurfaceTokenKind::Identifier;
                }
                if corruption == "close" && text == "]" {
                    text = ")";
                }
                if corruption == "source" && text == "[" {
                    span.source_id = foreign;
                }
                if corruption == "recovery" && text == "]" {
                    builder.add_recovered_token(kind, text, span)
                } else {
                    builder.add_token(kind, text, span)
                }
            } else {
                builder.add_node(
                    view.kind().clone(),
                    span,
                    view.children()
                        .iter()
                        .map(|child| nodes[child.index()])
                        .collect(),
                )
            };
            nodes.push(node);
        }
        let ast = builder.finish(Some(nodes[original.root().unwrap().index()]), None);
        let expected = match corruption {
            "recovery" => SourceVariableScopeError::RecoveredSyntax,
            "source" => SourceVariableScopeError::SourceMismatch,
            _ => SourceVariableScopeError::InvalidShape,
        };
        for resolve in [
            SourceVariableScopeResolver::resolve_occurrences,
            SourceVariableScopeResolver::resolve_proof_occurrences,
        ] {
            assert_eq!(
                resolve(SourceVariableScopeInput::new(&ast, &module, &symbols)),
                Err(expected),
                "{corruption}"
            );
        }
    }
}

#[test]
fn proof_bindings_inline_captures_exclude_body_local_binders() {
    let source = source_id();
    let module = module_id("pkg", "inline_captures");
    let symbols = SymbolEnv::new(module.clone(), SymbolEnvIndexes::default());
    let mut captures = Vec::new();
    for (text, targets) in [
        (
            "let m be object;\ndefpred P(n be object) means for q being object st q = n holds q = m;\n",
            vec![3, 2, 3, 0],
        ),
        (
            "let m be object;\ndeffunc F(n be object) -> set equals {q where q is object : q = m};\n",
            vec![3, 3, 0],
        ),
    ] {
        let ast = proof_binding_source_ast(source, text);
        let legacy = SourceVariableScopeResolver::resolve_occurrences(
            SourceVariableScopeInput::new(&ast, &module, &symbols),
        )
        .unwrap();
        assert_eq!(
            legacy,
            SourceVariableScopeResolver::resolve_proof_occurrences(SourceVariableScopeInput::new(
                &ast, &module, &symbols
            ))
            .unwrap()
        );
        assert_eq!(
            legacy
                .bindings()
                .iter()
                .map(|binding| binding.spelling())
                .collect::<Vec<_>>(),
            [
                "m",
                if text.contains("defpred") { "P" } else { "F" },
                "n",
                "q"
            ]
        );
        assert_eq!(
            legacy.bindings()[1].captures(),
            [SourceVariableBindingId(0), SourceVariableBindingId(3)]
        );
        let scope = SourceVariableScopeResolver::resolve_proof_bindings(
            SourceVariableScopeInput::new(&ast, &module, &symbols),
        )
        .unwrap();
        assert_eq!(
            scope
                .references()
                .iter()
                .map(|reference| reference.binding().index())
                .collect::<Vec<_>>(),
            targets
        );
        captures.push(scope.bindings()[1].captures().to_vec());
        let mut normalized = scope;
        normalized.bindings[1].captures = legacy.bindings[1].captures.clone();
        assert_eq!(normalized, legacy);
    }
    assert_eq!(
        captures,
        [
            vec![SourceVariableBindingId(0)],
            vec![SourceVariableBindingId(0)]
        ]
    );
}

#[test]
fn proof_bindings_reconsider_preserves_bare_identity_list_order_and_outer_shadow() {
    let source = source_id();
    let module = module_id("pkg", "reconsider_bindings");
    let symbols = SymbolEnv::new(module.clone(), SymbolEnvIndexes::default());
    let mut observed = Vec::new();
    for (text, names, old_targets, targets, bare, old_shape_error) in [
        (
            "let x be set; now reconsider x = x as object; reconsider x as object; end; reconsider x as object;",
            vec!["x", "x"],
            vec![1],
            vec![0, 1, 0],
            vec![1, 2],
            true,
        ),
        (
            "let x be set; reconsider x, y = x, z = y as object;",
            vec!["x", "y", "z"],
            vec![0, 1],
            vec![0, 0, 1],
            vec![0],
            false,
        ),
    ] {
        let ast = proof_binding_source_ast(source, text);
        let legacy = SourceVariableScopeResolver::resolve_occurrences(
            SourceVariableScopeInput::new(&ast, &module, &symbols),
        )
        .unwrap();
        assert_eq!(
            legacy,
            SourceVariableScopeResolver::resolve_proof_occurrences(SourceVariableScopeInput::new(
                &ast, &module, &symbols
            ))
            .unwrap()
        );
        let semantic = SourceVariableScopeResolver::resolve(SourceVariableScopeInput::new(
            &ast, &module, &symbols,
        ));
        if old_shape_error {
            assert_eq!(semantic, Err(SourceVariableScopeError::InvalidShape));
        } else {
            let semantic = semantic.unwrap();
            assert_eq!(semantic.bindings(), legacy.bindings());
            assert_eq!(semantic.references(), legacy.references());
        }
        assert_eq!(
            legacy
                .bindings()
                .iter()
                .map(|binding| binding.spelling())
                .collect::<Vec<_>>(),
            names
        );
        assert_eq!(
            legacy
                .references()
                .iter()
                .map(|reference| reference.binding().index())
                .collect::<Vec<_>>(),
            old_targets
        );
        let scope = SourceVariableScopeResolver::resolve_proof_bindings(
            SourceVariableScopeInput::new(&ast, &module, &symbols),
        )
        .unwrap();
        assert_eq!(scope.bindings(), legacy.bindings());
        for (index, reference) in scope.references().iter().enumerate() {
            assert_eq!(reference.id().index(), index);
            assert_eq!(reference.ordinal(), index);
            assert_eq!(reference.range(), ast.node(reference.node()).unwrap().range);
            assert_eq!(reference.kind(), SourceVariableReferenceKind::Term);
        }
        assert_eq!(
            bare.iter()
                .map(|index| scope.references()[*index].node())
                .collect::<Vec<_>>(),
            ast.node_views()
                .filter(
                    |node| matches!(node.kind(), SurfaceNodeKind::ReconsiderItem)
                        && node.children().len() == 1
                )
                .map(|node| node.children()[0])
                .collect::<Vec<_>>()
        );
        observed.push((
            scope
                .references()
                .iter()
                .map(|reference| reference.binding().index())
                .collect::<Vec<_>>(),
            targets,
        ));
    }
    assert!(
        observed.iter().all(|(actual, expected)| actual == expected),
        "{observed:?}"
    );
}

#[test]
fn proof_bindings_reconsider_rejects_own_unbound_and_forward_sources_only_in_new_mode() {
    let source = source_id();
    let module = module_id("pkg", "reconsider_bindings");
    let symbols = SymbolEnv::new(module.clone(), SymbolEnvIndexes::default());
    let mut observed = Vec::new();
    for (text, expected, legacy_targets, old_shape_error) in [
        (
            "reconsider x = x as object;",
            SourceVariableScopeError::UnresolvedReference,
            Some(vec![0]),
            false,
        ),
        (
            "reconsider x as object;",
            SourceVariableScopeError::UnresolvedReference,
            Some(vec![]),
            true,
        ),
        (
            "let x be set; reconsider y = z, z = x as object;",
            SourceVariableScopeError::ForwardReference,
            None,
            false,
        ),
        (
            "let x be set; reconsider z as object; reconsider z = x as object;",
            SourceVariableScopeError::ForwardReference,
            Some(vec![0]),
            true,
        ),
    ] {
        let ast = proof_binding_source_ast(source, text);
        for (index, resolve) in [
            SourceVariableScopeResolver::resolve,
            SourceVariableScopeResolver::resolve_occurrences,
            SourceVariableScopeResolver::resolve_proof_occurrences,
        ]
        .into_iter()
        .enumerate()
        {
            let legacy = resolve(SourceVariableScopeInput::new(&ast, &module, &symbols));
            if index == 0 && old_shape_error {
                assert_eq!(legacy, Err(SourceVariableScopeError::InvalidShape));
                continue;
            }
            if let Some(targets) = &legacy_targets {
                assert_eq!(
                    &legacy
                        .unwrap_or_else(|error| panic!("{text}: {error:?}"))
                        .references()
                        .iter()
                        .map(|reference| reference.binding().index())
                        .collect::<Vec<_>>(),
                    targets
                );
            } else {
                assert_eq!(legacy, Err(SourceVariableScopeError::ForwardReference));
            }
        }
        observed.push((
            SourceVariableScopeResolver::resolve_proof_bindings(SourceVariableScopeInput::new(
                &ast, &module, &symbols,
            ))
            .err(),
            expected,
        ));
    }
    assert!(
        observed
            .iter()
            .all(|(actual, expected)| *actual == Some(*expected)),
        "{observed:?}"
    );
}

#[test]
fn proof_binding_native_validator_authenticates_both_genuine_profiles() {
    use crate::{
        declarations::DeclarationShellCollector,
        symbols::{
            SignatureProjectionExtractor, source_proof_scope_maps,
            validate_source_proof_occurrences,
        },
    };
    let source = source_id();
    let module = module_id("pkg", "proof_bindings");
    let ast = proof_binding_ast(source, &[("let", "x", ""), ("take", "t", "x")]);
    let native = SurfaceResolvedArena::lower(&ast, &module).unwrap();
    let shells = DeclarationShellCollector::new(&ast, &module).collect();
    let collection = SignatureProjectionExtractor::new(
        &ast,
        &shells,
        NamespacePath::new(module.path().as_str()),
    )
    .collect(&module);
    assert!(collection.diagnostics().is_empty());
    let symbols = collection.env();
    let old = SourceVariableScopeResolver::resolve_proof_occurrences(
        SourceVariableScopeInput::new(&ast, &module, symbols),
    )
    .unwrap();
    let new = SourceVariableScopeResolver::resolve_proof_bindings(SourceVariableScopeInput::new(
        &ast, &module, symbols,
    ))
    .unwrap();
    assert_eq!(old.bindings().len(), 1);
    assert_eq!(new.bindings().len(), 2);
    for scope in [&old, &new] {
        validate_source_proof_occurrences(&native, symbols, scope).unwrap();
        assert!(
            !source_proof_scope_maps(&native, symbols, scope)
                .unwrap()
                .0
                .is_empty()
        );
    }
    let mut forged = new;
    forged.bindings[1].spelling.push_str("forged");
    assert!(validate_source_proof_occurrences(&native, symbols, &forged).is_err());
}

#[test]
fn task277r1_collects_exact_template_generator_identity() {
    let source_id = source_id();
    let module = module_id("pkg", "templates");
    let ast = task277r1_identity_ast(source_id);
    let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
    let collection = TemplateTypeParameterSourceCollector::new(&ast, &module, &resolved)
        .unwrap()
        .collect()
        .unwrap();

    assert_eq!(collection.source_id(), source_id);
    assert_eq!(collection.module(), &module);
    assert_eq!(collection.bindings().len(), 1);
    assert!(!collection.bindings().is_empty());
    assert_eq!(collection.generator_links().len(), 1);
    assert!(!collection.generator_links().is_empty());
    assert_eq!(
        collection.debug_text(),
        "template-type-parameter-source-v1|module=pkg.templates|bindings=1|generator-links=1"
    );

    let binding_id = TemplateTypeParameterBindingId::new(0);
    assert_eq!(binding_id.index(), 0);
    let binding = collection.bindings().get(binding_id).unwrap();
    assert_eq!(
        binding.definition_block(),
        resolved_node(&ast, &resolved, 0, 62, |kind| {
            matches!(kind, SurfaceNodeKind::DefinitionBlockItem)
        })
    );
    assert_eq!(
        binding.parameter(),
        resolved_node(&ast, &resolved, 11, 25, |kind| {
            matches!(kind, SurfaceNodeKind::TemplateParameter)
        })
    );
    assert_eq!(
        binding.binder(),
        resolved_node(&ast, &resolved, 15, 16, |kind| {
            matches!(kind, SurfaceNodeKind::Token(token) if token.kind == SurfaceTokenKind::Identifier && token.text.as_ref() == "T")
        })
    );
    assert_eq!(binding.spelling(), "T");
    assert_eq!(binding.source_range(), range(source_id, 11, 25));
    assert_eq!(binding.source_ordinal(), 0);
    assert_eq!(
        collection
            .bindings()
            .iter()
            .map(|(id, row)| (id, row.spelling()))
            .collect::<Vec<_>>(),
        vec![(binding_id, "T")]
    );
    assert!(
        collection
            .bindings()
            .get(TemplateTypeParameterBindingId::new(1))
            .is_none()
    );

    let link = collection.generator_links().get(0).unwrap();
    assert_eq!(link.definition_block(), binding.definition_block());
    assert_eq!(
        link.type_head(),
        resolved_node(&ast, &resolved, 48, 49, |kind| {
            matches!(kind, SurfaceNodeKind::TypeHead)
        })
    );
    assert_eq!(
        link.identifier(),
        resolved_node(&ast, &resolved, 48, 49, |kind| {
            matches!(kind, SurfaceNodeKind::Token(token) if token.kind == SurfaceTokenKind::Identifier && token.text.as_ref() == "T")
        })
    );
    assert_eq!(link.binding(), binding_id);
    assert_eq!(link.source_range(), range(source_id, 48, 49));
    assert_eq!(link.source_ordinal(), 0);
    assert_eq!(
        collection.generator_links().iter().collect::<Vec<_>>(),
        vec![link]
    );
    assert!(collection.generator_links().get(1).is_none());
}

#[test]
fn task277r1_isolates_scope_and_ignores_non_generator_roles() {
    let source_id = source_id();
    let module = module_id("pkg", "templates");
    let ast = task277r1_scoped_ast(source_id);
    let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
    let collection = TemplateTypeParameterSourceCollector::new(&ast, &module, &resolved)
        .unwrap()
        .collect()
        .unwrap();

    assert_eq!(
        collection
            .bindings()
            .iter()
            .map(|(id, binding)| (id.index(), binding.spelling(), binding.source_ordinal()))
            .collect::<Vec<_>>(),
        vec![
            (0, "T", 0),
            (1, "T", 1),
            (2, "V", 2),
            (3, "N", 3),
            (4, "X", 4),
            (5, "U", 5),
        ]
    );
    assert_eq!(collection.generator_links().len(), 3);
    assert_eq!(
        collection
            .generator_links()
            .iter()
            .map(|link| (
                link.binding().index(),
                link.source_range(),
                link.source_ordinal()
            ))
            .collect::<Vec<_>>(),
        vec![
            (2, range(source_id, 138, 139), 0),
            (5, range(source_id, 198, 199), 1),
            (2, range(source_id, 268, 269), 2),
        ]
    );
}

#[test]
fn task277r1_rejects_unsupported_parameter_and_recovery_shapes() {
    let source_id = source_id();
    let module = module_id("pkg", "templates");
    let ast = task277r1_rejected_shapes_ast(source_id);
    let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
    let collection = TemplateTypeParameterSourceCollector::new(&ast, &module, &resolved)
        .unwrap()
        .collect()
        .unwrap();

    assert_eq!(collection.bindings().len(), 1);
    let binding = collection
        .bindings()
        .get(TemplateTypeParameterBindingId::new(0))
        .unwrap();
    assert_eq!(binding.spelling(), "Z");
    assert_eq!(binding.source_range(), range(source_id, 190, 204));
    assert!(collection.generator_links().is_empty());
}

#[test]
fn task277r1_revalidates_surface_resolved_arena_and_replays_deterministically() {
    let source_id = source_id();
    let module = module_id("pkg", "templates");
    let ast = task277r1_identity_ast(source_id);
    let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
    let collector = TemplateTypeParameterSourceCollector::new(&ast, &module, &resolved).unwrap();

    let first = collector.collect().unwrap();
    let second = collector.collect().unwrap();
    assert_eq!(first, second);
    assert_eq!(first.debug_text(), second.debug_text());

    let wrong_module = module_id("pkg", "other");
    assert!(matches!(
        TemplateTypeParameterSourceCollector::new(&ast, &wrong_module, &resolved),
        Err(SurfaceResolvedArenaError::ModuleMismatch)
    ));

    let stale_ast = task277r1_scoped_ast(source_id);
    assert!(matches!(
        TemplateTypeParameterSourceCollector::new(&stale_ast, &module, &resolved),
        Err(SurfaceResolvedArenaError::NodeCountMismatch)
    ));
    let stale_collector = TemplateTypeParameterSourceCollector {
        ast: &stale_ast,
        module: &module,
        resolved: &resolved,
    };
    assert!(matches!(
        stale_collector.collect(),
        Err(SurfaceResolvedArenaError::NodeCountMismatch)
    ));
}

#[test]
fn task277r2_collects_exact_f5_generator_binding_and_uses() {
    let source_id = source_id();
    let module = module_id("pkg", "fraenkel");
    let ast = task277r2_identity_ast(source_id);
    let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
    let collection = FraenkelGeneratorVariableSourceCollector::new(&ast, &module, &resolved)
        .unwrap()
        .collect()
        .unwrap();

    assert_eq!(collection.source_id(), source_id);
    assert_eq!(collection.module(), &module);
    assert_eq!(
        collection.debug_text(),
        "fraenkel-generator-variable-source-v1|module=pkg.fraenkel|bindings=1|uses=3"
    );
    assert_eq!(collection.bindings().len(), 1);
    assert!(!collection.bindings().is_empty());
    assert_eq!(collection.uses().len(), 3);
    assert!(!collection.uses().is_empty());

    let binding_id = FraenkelGeneratorVariableBindingId::new(0);
    assert_eq!(binding_id.index(), 0);
    let binding = collection.bindings().get(binding_id).unwrap();
    assert_eq!(
        binding.definition_block(),
        resolved_node(&ast, &resolved, 0, 120, |kind| {
            matches!(kind, SurfaceNodeKind::DefinitionBlockItem)
        })
    );
    assert_eq!(
        binding.functor_definition(),
        resolved_node(&ast, &resolved, 20, 105, |kind| {
            matches!(kind, SurfaceNodeKind::FunctorDefinition)
        })
    );
    assert_eq!(
        binding.comprehension(),
        resolved_node(&ast, &resolved, 60, 100, |kind| {
            matches!(kind, SurfaceNodeKind::SetComprehension)
        })
    );
    assert_eq!(
        binding.segment(),
        resolved_node(&ast, &resolved, 70, 76, |kind| {
            matches!(kind, SurfaceNodeKind::ComprehensionVariableSegment)
        })
    );
    assert_eq!(
        binding.binder(),
        resolved_node(&ast, &resolved, 70, 71, |kind| {
            matches!(kind, SurfaceNodeKind::Token(token) if token.kind == SurfaceTokenKind::Identifier && token.text.as_ref() == "x")
        })
    );
    assert_eq!(binding.spelling(), "x");
    assert_eq!(binding.segment_range(), range(source_id, 70, 76));
    assert_eq!(binding.binder_range(), range(source_id, 70, 71));
    assert_eq!(binding.source_ordinal(), 0);
    assert_eq!(
        collection
            .bindings()
            .iter()
            .map(|(id, row)| (id, row.spelling()))
            .collect::<Vec<_>>(),
        vec![(binding_id, "x")]
    );
    assert!(
        collection
            .bindings()
            .get(FraenkelGeneratorVariableBindingId::new(1))
            .is_none()
    );

    let uses = collection.uses().iter().collect::<Vec<_>>();
    assert_eq!(uses.len(), 3);
    for link in &uses {
        assert_eq!(link.definition_block(), binding.definition_block());
        assert_eq!(link.functor_definition(), binding.functor_definition());
        assert_eq!(link.comprehension(), binding.comprehension());
        assert_eq!(link.binding(), binding_id);
    }
    assert_eq!(uses[0].role(), FraenkelGeneratorVariableUseRole::Mapper);
    assert_eq!(uses[0].source_ordinal(), 0);
    assert_eq!(uses[0].role_source_ordinal(), 0);
    assert_eq!(uses[0].identifier_range(), range(source_id, 62, 63));
    assert_eq!(
        uses[0].role_owner(),
        resolved_node(&ast, &resolved, 62, 63, |kind| {
            matches!(kind, SurfaceNodeKind::TermExpression)
        })
    );
    assert_eq!(
        uses[0].term_reference(),
        resolved_node(&ast, &resolved, 62, 63, |kind| {
            matches!(kind, SurfaceNodeKind::TermReference)
        })
    );
    assert_eq!(
        uses[0].identifier(),
        resolved_node(&ast, &resolved, 62, 63, |kind| {
            matches!(kind, SurfaceNodeKind::Token(token) if token.kind == SurfaceTokenKind::Identifier && token.text.as_ref() == "x")
        })
    );
    assert_eq!(
        uses.iter()
            .map(|link| (
                link.role(),
                link.source_ordinal(),
                link.role_source_ordinal(),
                link.identifier_range(),
            ))
            .collect::<Vec<_>>(),
        vec![
            (
                FraenkelGeneratorVariableUseRole::Mapper,
                0,
                0,
                range(source_id, 62, 63),
            ),
            (
                FraenkelGeneratorVariableUseRole::Condition,
                1,
                0,
                range(source_id, 83, 84),
            ),
            (
                FraenkelGeneratorVariableUseRole::Condition,
                2,
                1,
                range(source_id, 88, 89),
            ),
        ]
    );
    assert!(collection.uses().get(3).is_none());
}

#[test]
fn task277r2_scopes_mapper_before_binder_and_orders_condition_uses() {
    let source_id = source_id();
    let module = module_id("pkg", "fraenkel");
    let ast = task277r2_ordering_ast(source_id);
    let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
    let collection = FraenkelGeneratorVariableSourceCollector::new(&ast, &module, &resolved)
        .unwrap()
        .collect()
        .unwrap();

    let bindings = collection.bindings().iter().collect::<Vec<_>>();
    assert_eq!(bindings.len(), 3);
    assert_eq!(
        bindings
            .iter()
            .map(|(id, binding)| (
                id.index(),
                binding.source_ordinal(),
                binding.segment_range()
            ))
            .collect::<Vec<_>>(),
        vec![
            (0, 0, range(source_id, 70, 76)),
            (1, 1, range(source_id, 70, 76)),
            (2, 2, range(source_id, 270, 276)),
        ]
    );
    assert!(bindings[0].1.binder().index() < bindings[1].1.binder().index());
    let uses = collection.uses().iter().collect::<Vec<_>>();
    assert_eq!(uses.len(), 9);
    assert!(uses[0].identifier_range().start < bindings[0].1.binder_range().start);
    assert_eq!(
        uses[0].binding(),
        FraenkelGeneratorVariableBindingId::new(0)
    );
    assert_eq!(uses[0].role(), FraenkelGeneratorVariableUseRole::Mapper);
    assert_eq!(
        uses.iter()
            .map(|link| (
                link.binding().index(),
                link.role(),
                link.source_ordinal(),
                link.role_source_ordinal(),
            ))
            .collect::<Vec<_>>(),
        vec![
            (0, FraenkelGeneratorVariableUseRole::Mapper, 0, 0),
            (1, FraenkelGeneratorVariableUseRole::Mapper, 1, 1),
            (0, FraenkelGeneratorVariableUseRole::Condition, 2, 0),
            (1, FraenkelGeneratorVariableUseRole::Condition, 3, 1),
            (0, FraenkelGeneratorVariableUseRole::Condition, 4, 2),
            (1, FraenkelGeneratorVariableUseRole::Condition, 5, 3),
            (2, FraenkelGeneratorVariableUseRole::Mapper, 6, 2),
            (2, FraenkelGeneratorVariableUseRole::Condition, 7, 4),
            (2, FraenkelGeneratorVariableUseRole::Condition, 8, 5),
        ]
    );
    assert!(uses[1].identifier_range().start < uses[2].identifier_range().start);
}

#[test]
fn task277r2_ignores_unsupported_and_recovered_fraenkel_shapes() {
    let source_id = source_id();
    let module = module_id("pkg", "fraenkel");
    let ast = task277r2_rejected_shapes_ast(source_id);
    let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
    let collection = FraenkelGeneratorVariableSourceCollector::new(&ast, &module, &resolved)
        .unwrap()
        .collect()
        .unwrap();

    assert!(collection.bindings().is_empty());
    assert!(collection.uses().is_empty());
    assert_eq!(
        collection.debug_text(),
        "fraenkel-generator-variable-source-v1|module=pkg.fraenkel|bindings=0|uses=0"
    );

    let mixed_ast = task277r2_mixed_shapes_ast(source_id);
    let mixed_resolved = SurfaceResolvedArena::lower(&mixed_ast, &module).unwrap();
    let mixed = FraenkelGeneratorVariableSourceCollector::new(&mixed_ast, &module, &mixed_resolved)
        .unwrap()
        .collect()
        .unwrap();
    assert_eq!(mixed.bindings().len(), 1);
    assert_eq!(mixed.uses().len(), 3);
    assert!(
        mixed
            .uses()
            .iter()
            .all(|link| link.binding() == FraenkelGeneratorVariableBindingId::new(0))
    );
}

#[test]
fn task277r2_revalidates_surface_resolved_arena_and_replays_deterministically() {
    let source_id = source_id();
    let module = module_id("pkg", "fraenkel");
    let ast = task277r2_identity_ast(source_id);
    let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
    let collector =
        FraenkelGeneratorVariableSourceCollector::new(&ast, &module, &resolved).unwrap();

    let first = collector.collect().unwrap();
    let second = collector.collect().unwrap();
    assert_eq!(first, second);
    assert_eq!(first.debug_text(), second.debug_text());

    let wrong_module = module_id("pkg", "other");
    assert!(matches!(
        FraenkelGeneratorVariableSourceCollector::new(&ast, &wrong_module, &resolved),
        Err(SurfaceResolvedArenaError::ModuleMismatch)
    ));

    let stale_ast = task277r2_rejected_shapes_ast(source_id);
    assert!(matches!(
        FraenkelGeneratorVariableSourceCollector::new(&stale_ast, &module, &resolved),
        Err(SurfaceResolvedArenaError::NodeCountMismatch)
    ));
    let stale_collector = FraenkelGeneratorVariableSourceCollector {
        ast: &stale_ast,
        module: &module,
        resolved: &resolved,
    };
    assert!(matches!(
        stale_collector.collect(),
        Err(SurfaceResolvedArenaError::NodeCountMismatch)
    ));
}

#[test]
fn task257c4c2_collects_exact_nested_capture_relation() {
    let source_id = source_id();
    let module = module_id("pkg", "nested_capture");
    let ast = task257c4c2_ast(source_id, Task257c4c2Shape::Exact);
    let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
    let collection = FraenkelGeneratorVariableSourceCollector::new(&ast, &module, &resolved)
        .unwrap()
        .collect()
        .unwrap();

    assert_eq!(
        collection.debug_text(),
        "fraenkel-generator-variable-source-v1|module=pkg.nested_capture|bindings=2|uses=1"
    );
    assert_eq!(collection.source_id(), source_id);
    assert_eq!(collection.module(), &module);
    assert_eq!(collection.bindings().len(), 2);
    assert_eq!(collection.uses().len(), 1);
    assert_eq!(
        collection
            .bindings()
            .iter()
            .map(|(id, binding)| (
                id.index(),
                binding.spelling(),
                binding.segment_range(),
                binding.binder_range(),
                binding.source_ordinal(),
            ))
            .collect::<Vec<_>>(),
        vec![
            (
                0,
                "y",
                range(source_id, 102, 121),
                range(source_id, 102, 103),
                0,
            ),
            (
                1,
                "x",
                range(source_id, 136, 155),
                range(source_id, 136, 137),
                1,
            ),
        ]
    );
    let inner = collection
        .bindings()
        .get(FraenkelGeneratorVariableBindingId::new(0))
        .unwrap();
    assert_eq!(
        inner.definition_block(),
        resolved_node(&ast, &resolved, 39, 164, |kind| {
            matches!(kind, SurfaceNodeKind::DefinitionBlockItem)
        })
    );
    assert_eq!(
        inner.functor_definition(),
        resolved_node(&ast, &resolved, 52, 158, |kind| {
            matches!(kind, SurfaceNodeKind::FunctorDefinition)
        })
    );
    assert_eq!(
        inner.comprehension(),
        resolved_node(&ast, &resolved, 92, 123, |kind| {
            matches!(kind, SurfaceNodeKind::SetComprehension)
        })
    );
    assert_eq!(
        inner.segment(),
        resolved_node(&ast, &resolved, 102, 121, |kind| {
            matches!(kind, SurfaceNodeKind::ComprehensionVariableSegment)
        })
    );
    assert_eq!(
        inner.binder(),
        resolved_node(&ast, &resolved, 102, 103, |kind| {
            matches!(kind, SurfaceNodeKind::Token(token) if token.kind == SurfaceTokenKind::Identifier && token.text.as_ref() == "y")
        })
    );
    let outer = collection
        .bindings()
        .get(FraenkelGeneratorVariableBindingId::new(1))
        .unwrap();
    assert_eq!(outer.definition_block(), inner.definition_block());
    assert_eq!(outer.functor_definition(), inner.functor_definition());
    assert_eq!(
        outer.comprehension(),
        resolved_node(&ast, &resolved, 90, 157, |kind| {
            matches!(kind, SurfaceNodeKind::SetComprehension)
        })
    );
    assert_eq!(
        outer.segment(),
        resolved_node(&ast, &resolved, 136, 155, |kind| {
            matches!(kind, SurfaceNodeKind::ComprehensionVariableSegment)
        })
    );
    assert_eq!(
        outer.binder(),
        resolved_node(&ast, &resolved, 136, 137, |kind| {
            matches!(kind, SurfaceNodeKind::Token(token) if token.kind == SurfaceTokenKind::Identifier && token.text.as_ref() == "x")
        })
    );
    let use_link = collection.uses().get(0).unwrap();
    assert_eq!(use_link.definition_block(), inner.definition_block());
    assert_eq!(use_link.functor_definition(), inner.functor_definition());
    assert_eq!(use_link.comprehension(), inner.comprehension());
    assert_eq!(
        use_link.role_owner(),
        resolved_node(&ast, &resolved, 94, 95, |kind| {
            matches!(kind, SurfaceNodeKind::TermExpression)
        })
    );
    assert_eq!(
        use_link.term_reference(),
        resolved_node(&ast, &resolved, 94, 95, |kind| {
            matches!(kind, SurfaceNodeKind::TermReference)
        })
    );
    assert_eq!(
        use_link.identifier(),
        resolved_node(&ast, &resolved, 94, 95, |kind| {
            matches!(kind, SurfaceNodeKind::Token(token) if token.kind == SurfaceTokenKind::Identifier && token.text.as_ref() == "x")
        })
    );
    assert_eq!(
        use_link.binding(),
        FraenkelGeneratorVariableBindingId::new(1)
    );
    assert_eq!(use_link.role(), FraenkelGeneratorVariableUseRole::Mapper);
    assert_eq!(use_link.identifier_range(), range(source_id, 94, 95));
    assert_eq!(
        (use_link.source_ordinal(), use_link.role_source_ordinal()),
        (0, 0)
    );
}

#[test]
fn task257c4c2_preserves_outer_scope_and_distinct_inner_binding() {
    let source_id = source_id();
    let module = module_id("pkg", "nested_capture");
    let ast = task257c4c2_ast(source_id, Task257c4c2Shape::Exact);
    let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
    let collection = FraenkelGeneratorVariableSourceCollector::new(&ast, &module, &resolved)
        .unwrap()
        .collect()
        .unwrap();
    let inner = collection
        .bindings()
        .get(FraenkelGeneratorVariableBindingId::new(0))
        .unwrap();
    let outer = collection
        .bindings()
        .get(FraenkelGeneratorVariableBindingId::new(1))
        .unwrap();
    let mapper = collection.uses().get(0).unwrap();

    assert_ne!(inner.comprehension(), outer.comprehension());
    assert_eq!(mapper.comprehension(), inner.comprehension());
    assert_ne!(mapper.role_owner(), mapper.term_reference());
    assert!(matches!(
        ast.nodes()[mapper.role_owner().index()].kind,
        SurfaceNodeKind::TermExpression
    ));
    assert!(matches!(
        ast.nodes()[mapper.term_reference().index()].kind,
        SurfaceNodeKind::TermReference
    ));
    assert_ne!(mapper.binding(), FraenkelGeneratorVariableBindingId::new(0));
    assert_eq!(mapper.binding(), FraenkelGeneratorVariableBindingId::new(1));
}

#[test]
fn task257c4c2_rejects_near_miss_nested_profiles() {
    let source_id = source_id();
    let module = module_id("pkg", "nested_capture");
    for shape in [
        Task257c4c2Shape::InnerAlternateType,
        Task257c4c2Shape::OuterAlternateType,
        Task257c4c2Shape::EqualBinders,
        Task257c4c2Shape::WrongMapper,
        Task257c4c2Shape::Recovered,
        Task257c4c2Shape::ConditionBearing,
        Task257c4c2Shape::ExtraGenerator,
        Task257c4c2Shape::MissingGenerator,
        Task257c4c2Shape::ReorderedGenerator,
        Task257c4c2Shape::AdditionalMapperIdentifierRefs,
        Task257c4c2Shape::ExtraNesting,
        Task257c4c2Shape::NonExactWrapper,
    ] {
        let ast = task257c4c2_ast(source_id, shape);
        let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
        let collection = FraenkelGeneratorVariableSourceCollector::new(&ast, &module, &resolved)
            .unwrap()
            .collect()
            .unwrap();
        assert!(collection.bindings().is_empty(), "{shape:?}");
        assert!(collection.uses().is_empty(), "{shape:?}");
    }
}

#[test]
fn task257c4c2_revalidates_arena_and_replays_deterministically() {
    let source_id = source_id();
    let module = module_id("pkg", "nested_capture");
    let ast = task257c4c2_ast(source_id, Task257c4c2Shape::Exact);
    let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
    let collector =
        FraenkelGeneratorVariableSourceCollector::new(&ast, &module, &resolved).unwrap();
    assert_eq!(collector.collect().unwrap(), collector.collect().unwrap());

    let wrong_module = module_id("pkg", "other");
    assert!(matches!(
        FraenkelGeneratorVariableSourceCollector::new(&ast, &wrong_module, &resolved),
        Err(SurfaceResolvedArenaError::ModuleMismatch)
    ));
    let stale_ast = task277r2_identity_ast(source_id);
    assert!(matches!(
        FraenkelGeneratorVariableSourceCollector::new(&stale_ast, &module, &resolved),
        Err(SurfaceResolvedArenaError::NodeCountMismatch)
    ));
    let stale_collector = FraenkelGeneratorVariableSourceCollector {
        ast: &stale_ast,
        module: &module,
        resolved: &resolved,
    };
    assert!(matches!(
        stale_collector.collect(),
        Err(SurfaceResolvedArenaError::NodeCountMismatch)
    ));
}

#[test]
fn task257c4c8r_collects_exact_nested_multi_capture_relation() {
    let source_id = source_id();
    let module = module_id("pkg", "nested_multi_capture");
    let ast = task257c4c8r_ast(source_id, Task257c4c8rShape::Exact);
    let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
    let collection = FraenkelGeneratorVariableSourceCollector::new(&ast, &module, &resolved)
        .unwrap()
        .collect()
        .unwrap();

    assert_eq!(
        collection.debug_text(),
        "fraenkel-generator-variable-source-v1|module=pkg.nested_multi_capture|bindings=3|uses=2"
    );
    assert_eq!(
        collection
            .bindings()
            .iter()
            .map(|(id, binding)| (
                id.index(),
                binding.spelling(),
                binding.segment_range(),
                binding.binder_range(),
                binding.source_ordinal(),
            ))
            .collect::<Vec<_>>(),
        vec![
            (
                0,
                "z",
                range(source_id, 110, 129),
                range(source_id, 110, 111),
                0,
            ),
            (
                1,
                "x",
                range(source_id, 144, 163),
                range(source_id, 144, 145),
                1,
            ),
            (
                2,
                "y",
                range(source_id, 165, 184),
                range(source_id, 165, 166),
                2,
            ),
        ]
    );
    assert_eq!(
        collection
            .uses()
            .iter()
            .map(|link| (
                link.binding().index(),
                link.role(),
                link.source_ordinal(),
                link.role_source_ordinal(),
                link.identifier_range(),
            ))
            .collect::<Vec<_>>(),
        vec![
            (
                1,
                FraenkelGeneratorVariableUseRole::Mapper,
                0,
                0,
                range(source_id, 98, 99),
            ),
            (
                2,
                FraenkelGeneratorVariableUseRole::Mapper,
                1,
                1,
                range(source_id, 101, 102),
            ),
        ]
    );
}

#[test]
fn task257c4c8r_preserves_outer_scope_and_excludes_inner_generator() {
    let source_id = source_id();
    let module = module_id("pkg", "nested_multi_capture");
    let ast = task257c4c8r_ast(source_id, Task257c4c8rShape::Exact);
    let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
    let collection = FraenkelGeneratorVariableSourceCollector::new(&ast, &module, &resolved)
        .unwrap()
        .collect()
        .unwrap();
    let inner = collection
        .bindings()
        .get(FraenkelGeneratorVariableBindingId::new(0))
        .unwrap();
    let outer_x = collection
        .bindings()
        .get(FraenkelGeneratorVariableBindingId::new(1))
        .unwrap();
    let outer_y = collection
        .bindings()
        .get(FraenkelGeneratorVariableBindingId::new(2))
        .unwrap();
    let links = collection.uses().iter().collect::<Vec<_>>();

    assert_ne!(inner.comprehension(), outer_x.comprehension());
    assert_eq!(outer_x.comprehension(), outer_y.comprehension());
    assert!(links.iter().all(|link| {
        link.comprehension() == inner.comprehension()
            && link.role_owner() == links[0].role_owner()
            && link.role() == FraenkelGeneratorVariableUseRole::Mapper
    }));
    assert!(
        links
            .iter()
            .all(|link| link.binding() != FraenkelGeneratorVariableBindingId::new(0))
    );
    assert_eq!(
        links[0].binding(),
        FraenkelGeneratorVariableBindingId::new(1)
    );
    assert_eq!(
        links[1].binding(),
        FraenkelGeneratorVariableBindingId::new(2)
    );
    assert_eq!(links[0].identifier_range(), range(source_id, 98, 99));
    assert_eq!(links[1].identifier_range(), range(source_id, 101, 102));
}

#[test]
fn task257c4c8r_rejects_near_miss_profiles() {
    let source_id = source_id();
    let module = module_id("pkg", "nested_multi_capture");
    for shape in [
        Task257c4c8rShape::InnerAlternateType,
        Task257c4c8rShape::OuterXAlternateType,
        Task257c4c8rShape::OuterYAlternateType,
        Task257c4c8rShape::EqualOuterBinders,
        Task257c4c8rShape::WrongMapper,
        Task257c4c8rShape::MissingMapperArgument,
        Task257c4c8rShape::AdditionalMapperIdentifierRefs,
        Task257c4c8rShape::Recovered,
        Task257c4c8rShape::ConditionBearing,
        Task257c4c8rShape::ExtraGenerator,
        Task257c4c8rShape::MissingGenerator,
        Task257c4c8rShape::ReorderedGenerator,
        Task257c4c8rShape::ExtraNesting,
        Task257c4c8rShape::NonExactWrapper,
    ] {
        let ast = task257c4c8r_ast(source_id, shape);
        let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
        let collection = FraenkelGeneratorVariableSourceCollector::new(&ast, &module, &resolved)
            .unwrap()
            .collect()
            .unwrap();
        assert!(collection.bindings().is_empty(), "{shape:?}");
        assert!(collection.uses().is_empty(), "{shape:?}");
    }
}

#[test]
fn task257c4c8r_revalidates_arena_and_replays_deterministically() {
    let source_id = source_id();
    let module = module_id("pkg", "nested_multi_capture");
    let ast = task257c4c8r_ast(source_id, Task257c4c8rShape::Exact);
    let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
    let collector =
        FraenkelGeneratorVariableSourceCollector::new(&ast, &module, &resolved).unwrap();
    assert_eq!(collector.collect().unwrap(), collector.collect().unwrap());

    let wrong_module = module_id("pkg", "other");
    assert!(matches!(
        FraenkelGeneratorVariableSourceCollector::new(&ast, &wrong_module, &resolved),
        Err(SurfaceResolvedArenaError::ModuleMismatch)
    ));
    let stale_ast = task257c4c2_ast(source_id, Task257c4c2Shape::Exact);
    assert!(matches!(
        FraenkelGeneratorVariableSourceCollector::new(&stale_ast, &module, &resolved),
        Err(SurfaceResolvedArenaError::NodeCountMismatch)
    ));
    let stale_collector = FraenkelGeneratorVariableSourceCollector {
        ast: &stale_ast,
        module: &module,
        resolved: &resolved,
    };
    assert!(matches!(
        stale_collector.collect(),
        Err(SurfaceResolvedArenaError::NodeCountMismatch)
    ));
}

#[test]
fn task33r_surface_fingerprint_binds_exact_ast_snapshot() {
    let source_id = source_id();
    let module = module_id("pkg", "nested_multi_capture");
    let ast = task257c4c8r_ast(source_id, Task257c4c8rShape::Exact);
    let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
    let collection = FraenkelGeneratorVariableSourceCollector::new(&ast, &module, &resolved)
        .unwrap()
        .collect()
        .unwrap();
    let snapshot = ast.snapshot_text();

    assert_eq!(collection.surface_fingerprint(), snapshot.as_str());
    assert_eq!(collection.surface_fingerprint(), ast.snapshot_text());
    assert_eq!(
        collection.debug_text(),
        "fraenkel-generator-variable-source-v1|module=pkg.nested_multi_capture|bindings=3|uses=2"
    );
}

#[test]
fn task33r_surface_fingerprint_distinguishes_stale_same_source_ast() {
    let source_id = source_id();
    let module = module_id("pkg", "nested_multi_capture");
    let ast = task257c4c8r_ast(source_id, Task257c4c8rShape::Exact);
    let stale_ast = task257c4c8r_ast(source_id, Task257c4c8rShape::StaleDefinitionSpelling);
    let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
    let stale_resolved = SurfaceResolvedArena::lower(&stale_ast, &module).unwrap();
    let collection = FraenkelGeneratorVariableSourceCollector::new(&ast, &module, &resolved)
        .unwrap()
        .collect()
        .unwrap();
    let stale_collection =
        FraenkelGeneratorVariableSourceCollector::new(&stale_ast, &module, &stale_resolved)
            .unwrap()
            .collect()
            .unwrap();

    assert_eq!(collection.source_id(), stale_collection.source_id());
    assert_eq!(collection.module(), stale_collection.module());
    assert_eq!(collection.bindings(), stale_collection.bindings());
    assert_eq!(collection.uses(), stale_collection.uses());
    assert_eq!(collection.debug_text(), stale_collection.debug_text());
    assert_ne!(
        collection.surface_fingerprint(),
        stale_collection.surface_fingerprint()
    );
    assert_ne!(collection, stale_collection);
}

#[test]
fn language_core_qualified_lookup_requires_the_canonical_module_and_enabled_key() {
    let source = source_id();
    let current = module_id("app", "main");
    let namespace = NamespacePath::new("main");
    let core = ModuleId::language_core().unwrap();
    for selector in ["object", "set", "in"] {
        let expected = BuiltinId::language_core(selector).unwrap();
        let builtins = [BuiltinNameProjection::new(expected.clone(), selector)];
        let candidates = [
            qualified_name_candidate(
                source,
                current.clone(),
                0,
                10,
                selector,
                core.clone(),
                NamespacePath::new("core"),
            ),
            qualified_name_candidate(
                source,
                current.clone(),
                1,
                30,
                selector,
                ModuleId::language_core().unwrap(),
                NamespacePath::new("core"),
            ),
        ];
        let resolved =
            SymbolNameResolver::new(&[], &builtins).resolve(&current, &namespace, &candidates);
        assert_resolved_builtin(&resolved, 0, expected.as_str());
        assert_resolved_builtin(&resolved, 1, expected.as_str());
        for enabled in [
            vec![],
            vec![BuiltinNameProjection::new(
                BuiltinId::new("stale"),
                selector,
            )],
            vec![
                builtins[0].clone(),
                BuiltinNameProjection::new(BuiltinId::new("conflicting"), selector),
            ],
            vec![
                BuiltinNameProjection::new(BuiltinId::new("conflicting"), selector),
                builtins[0].clone(),
            ],
            vec![BuiltinNameProjection::new(expected.clone(), "other")],
        ] {
            let refused =
                SymbolNameResolver::new(&[], &enabled).resolve(&current, &namespace, &candidates);
            assert_unresolved(&refused, 0, NameLookupClass::Symbol, selector);
            assert_unresolved(&refused, 1, NameLookupClass::Symbol, selector);
        }
    }
    let builtins = [BuiltinNameProjection::new(
        BuiltinId::language_core("in").unwrap(),
        "in",
    )];
    let candidates = [
        qualified_name_candidate(
            source,
            current.clone(),
            0,
            10,
            "in",
            module_id("other", "core"),
            NamespacePath::new("core"),
        ),
        qualified_name_candidate(
            source,
            current.clone(),
            1,
            30,
            "in",
            core.clone(),
            NamespacePath::new("core.child"),
        ),
        qualified_name_candidate(
            source,
            current.clone(),
            2,
            50,
            "in",
            ModuleId::new(core.package().clone(), ModulePath::new("core.child")),
            NamespacePath::new("core"),
        ),
        failed_namespace_candidate(source, current.clone(), 3, 70, "in"),
        qualified_name_candidate(
            source,
            current.clone(),
            4,
            90,
            "member",
            core,
            NamespacePath::new("core"),
        ),
    ];
    let refused =
        SymbolNameResolver::new(&[], &builtins).resolve(&current, &namespace, &candidates);
    for index in [0, 1, 2] {
        assert_unresolved(&refused, index, NameLookupClass::Symbol, "in");
    }
    assert_unresolved(&refused, 3, NameLookupClass::Namespace, "in");
    assert_unresolved(&refused, 4, NameLookupClass::Symbol, "member");
}

#[test]
fn language_core_spelling_does_not_replace_ordinary_symbol_projections() {
    let source = source_id();
    let current = module_id("app", "main");
    let namespace = NamespacePath::new("main");
    let dep = module_id("dep", "relations");
    let projections = [
        current_private_projection(
            source,
            current.clone(),
            namespace.clone(),
            "in",
            "app::main::in",
            0,
            0,
        ),
        imported_projection(
            source,
            dep.clone(),
            NamespacePath::new("relations"),
            "in",
            "dep::relations::in",
            Visibility::Public,
            0,
        ),
    ];
    let builtins = [BuiltinNameProjection::new(
        BuiltinId::language_core("in").unwrap(),
        "in",
    )];
    let candidates = [
        name_candidate(source, current.clone(), 1, 10, "in"),
        qualified_name_candidate(
            source,
            current.clone(),
            2,
            30,
            "in",
            dep,
            NamespacePath::new("relations"),
        ),
    ];
    let resolved =
        SymbolNameResolver::new(&projections, &builtins).resolve(&current, &namespace, &candidates);
    assert_resolved_symbol(&resolved, 0, "app::main::in");
    assert_resolved_symbol(&resolved, 1, "dep::relations::in");
}

#[test]
fn unqualified_lookup_uses_declaration_point_shadowing_and_builtins() {
    let source_id = source_id();
    let current = module_id("app", "main");
    let dep = module_id("dep", "logic");
    let namespace = NamespacePath::new("main");
    let projections = vec![
        imported_projection(
            source_id,
            dep.clone(),
            namespace.clone(),
            "P",
            "dep::logic::P",
            Visibility::Public,
            0,
        ),
        current_private_projection(
            source_id,
            current.clone(),
            namespace.clone(),
            "P",
            "app::main::P",
            10,
            5,
        ),
        current_public_projection(
            source_id,
            current.clone(),
            namespace.clone(),
            "Fwd",
            "app::main::Fwd",
            20,
            20,
        ),
    ];
    let builtins = vec![
        BuiltinNameProjection::new(BuiltinId::new("builtin:P"), "P"),
        BuiltinNameProjection::new(BuiltinId::new("builtin:TRUE"), "TRUE"),
    ];
    let candidates = vec![
        name_candidate(source_id, current.clone(), 12, 50, "TRUE"),
        name_candidate(source_id, current.clone(), 10, 40, "Fwd"),
        name_candidate(source_id, current.clone(), 9, 30, "P"),
    ];

    let resolved =
        SymbolNameResolver::new(&projections, &builtins).resolve(&current, &namespace, &candidates);

    assert!(resolved.has_unresolved());
    assert_resolved_symbol(&resolved, 0, "app::main::P");
    assert_unresolved(&resolved, 1, NameLookupClass::Symbol, "Fwd");
    assert_resolved_builtin(&resolved, 2, "builtin:TRUE");
}

#[test]
fn qualified_lookup_restricts_namespace_and_visibility() {
    let source_id = source_id();
    let current = module_id("app", "main");
    let dep = module_id("dep", "logic");
    let current_namespace = NamespacePath::new("main");
    let dep_namespace = NamespacePath::new("logic");
    let projections = vec![
        imported_projection(
            source_id,
            dep.clone(),
            dep_namespace.clone(),
            "Q",
            "dep::logic::Q",
            Visibility::Public,
            0,
        ),
        imported_projection(
            source_id,
            dep.clone(),
            dep_namespace.clone(),
            "Secret",
            "dep::logic::Secret",
            Visibility::Private,
            1,
        ),
        current_private_projection(
            source_id,
            current.clone(),
            current_namespace.clone(),
            "Secret",
            "app::main::Secret",
            2,
            0,
        ),
    ];
    let builtins = vec![BuiltinNameProjection::new(BuiltinId::new("builtin:Q"), "Q")];
    let qualified_public = qualified_name_candidate(
        source_id,
        current.clone(),
        0,
        20,
        "Q",
        dep.clone(),
        dep_namespace.clone(),
    );
    let qualified_private_dep = qualified_name_candidate(
        source_id,
        current.clone(),
        1,
        30,
        "Secret",
        dep,
        dep_namespace,
    );
    let qualified_current_private = qualified_name_candidate(
        source_id,
        current.clone(),
        2,
        40,
        "Secret",
        current.clone(),
        current_namespace.clone(),
    );
    let qualified_missing = qualified_name_candidate(
        source_id,
        current.clone(),
        3,
        50,
        "Missing",
        current.clone(),
        current_namespace.clone(),
    );

    let resolved = SymbolNameResolver::new(&projections, &builtins).resolve(
        &current,
        &current_namespace,
        &[
            qualified_missing,
            qualified_current_private,
            qualified_private_dep,
            qualified_public,
        ],
    );

    assert_resolved_symbol(&resolved, 0, "dep::logic::Q");
    assert_unresolved(&resolved, 1, NameLookupClass::Symbol, "Secret");
    assert_resolved_symbol(&resolved, 2, "app::main::Secret");
    assert_unresolved(&resolved, 3, NameLookupClass::Symbol, "Missing");
}

#[test]
fn two_import_aliases_resolve_each_dot_chain_to_the_original_symbol() {
    let source = source_id();
    let current = module_id("app", "main");
    let provider = fixture_provider();
    let input = ModuleIndexInput::new(&provider);
    let paths = [(0, "A"), (1, "B")].map(|(i, alias)| {
        ImportPathCandidate::new(
            vec!["dep".into(), "logic".into()],
            ImportPathPrefix::Unprefixed,
            Some(alias.into()),
            range(source, i * 24, i * 24 + 22),
            i,
        )
    });
    let imports = ImportPathResolver::new(input).resolve(&current, &paths);
    assert!(imports.unresolved().is_empty());
    assert_eq!(imports.resolved().len(), 2);
    let projections = imports
        .resolved()
        .iter()
        .map(|binding| {
            imported_projection(
                source,
                binding.target().clone(),
                NamespacePath::new("logic"),
                "P",
                "dep::logic::P",
                Visibility::Public,
                0,
            )
        })
        .collect::<Vec<_>>();
    let chains = [(50, "A"), (60, "B")].map(|(at, alias)| {
        dot_chain_candidate(
            source,
            current.clone(),
            at,
            at,
            &[alias, "P"],
            LocalTermScope::new(vec![]),
        )
    });
    let resolved = DotChainFinalizer::new(
        NamespaceResolver::new(input),
        SymbolNameResolver::new(&projections, &[]),
        &[],
    )
    .finalize(
        &current,
        &NamespacePath::new("main"),
        imports.resolved(),
        imports.unresolved(),
        &chains,
    );
    assert_eq!(resolved.namespaces().resolved().len(), 2);
    let original = symbol_id(module_id("dep", "logic"), "P", "dep::logic::P");
    for (i, at) in [52, 62].into_iter().enumerate() {
        let entry = resolved.table().get(resolved.ids()[i]).unwrap();
        assert_eq!(
            entry.resolution(),
            &NameResolution::Resolved(
                SymbolRef::new(original.clone(), range(source, at, at + 1)).with_spelling("P")
            )
        );
    }
}

#[test]
fn bare_import_multiplicity_preserves_package_and_overload_identity() {
    let source = source_id();
    let current = module_id("app", "main");
    let namespace = NamespacePath::new("main");
    let uses = [name_candidate(source, current.clone(), 1, 30, "P")];
    let resolve = |rows: &[NameSymbolProjection]| {
        SymbolNameResolver::new(rows, &[]).resolve(&current, &namespace, &uses)
    };
    let row = |package, visibility| {
        imported_projection(
            source,
            module_id(package, "logic"),
            namespace.clone(),
            "P",
            "logic::P",
            visibility,
            0,
        )
    };
    let private = row("dep", Visibility::Private);
    let hidden = resolve(&[private.clone(), private]);
    assert_unresolved(&hidden, 0, NameLookupClass::Symbol, "P");

    let p = row("dep", Visibility::Public);
    let other = row("altdep", Visibility::Public);
    let group = symbol_id(module_id("dep", "logic"), "group", "logic::group");
    let grouped = p.clone().with_overload_group(group);
    for distinct in [other, grouped.clone()] {
        let result = resolve(&[p.clone(), distinct.clone(), p.clone()]);
        let entry = result.table().get(result.ids()[0]).unwrap();
        let NameResolution::Ambiguous(ambiguous) = entry.resolution() else {
            panic!("distinct imported projections must compete");
        };
        assert_eq!(
            ambiguous.candidates(),
            &[distinct, p.clone()].map(|row| {
                NameResolutionCandidate::new(row.symbol().clone(), row.declaration_range())
            })
        );
    }
    for single in [p, grouped] {
        let resolved = resolve(&[single.clone(), single.clone()]);
        let entry = resolved.table().get(resolved.ids()[0]).unwrap();
        assert_eq!(
            entry.resolution(),
            &NameResolution::Resolved(
                SymbolRef::new(single.symbol().clone(), range(source, 30, 31)).with_spelling("P")
            )
        );
    }
}

#[test]
fn overload_groups_collapse_without_names_phase_ambiguity() {
    let source_id = source_id();
    let current = module_id("app", "main");
    let dep = module_id("dep", "logic");
    let namespace = NamespacePath::new("main");
    let overload_group = symbol_id(current.clone(), "P#group", "app::main::P#group");
    let projections = vec![
        current_public_projection(
            source_id,
            current.clone(),
            namespace.clone(),
            "P/1",
            "app::main::P/1",
            0,
            0,
        )
        .with_overload_group(overload_group.clone()),
        imported_projection(
            source_id,
            dep.clone(),
            namespace.clone(),
            "P/3",
            "dep::logic::P/3",
            Visibility::Public,
            2,
        )
        .with_overload_group(overload_group),
        imported_projection(
            source_id,
            dep.clone(),
            namespace.clone(),
            "Q/dep",
            "dep::logic::Q",
            Visibility::Public,
            3,
        ),
        imported_projection(
            source_id,
            module_id("dep", "alt"),
            namespace.clone(),
            "Q/alt",
            "dep::alt::Q",
            Visibility::Public,
            4,
        ),
    ];
    let candidates = vec![
        name_candidate(source_id, current.clone(), 11, 40, "Q"),
        name_candidate(source_id, current.clone(), 10, 30, "P"),
    ];

    let resolved =
        SymbolNameResolver::new(&projections, &[]).resolve(&current, &namespace, &candidates);

    assert_resolved_symbol(&resolved, 0, "app::main::P#group");
    let NameResolution::Ambiguous(ambiguous) = resolved
        .table()
        .get(resolved.ids()[1])
        .unwrap()
        .resolution()
    else {
        panic!("expected ambiguous Q");
    };
    let candidates = ambiguous
        .candidates()
        .iter()
        .map(|candidate| candidate.symbol().fqn().as_str())
        .collect::<Vec<_>>();
    assert_eq!(candidates, vec!["dep::alt::Q", "dep::logic::Q"]);
}

#[test]
fn failed_recovered_and_malformed_name_candidates_are_unresolved_in_order() {
    let source_id = source_id();
    let current = module_id("app", "main");
    let namespace = NamespacePath::new("main");
    let projections = vec![current_public_projection(
        source_id,
        current.clone(),
        namespace.clone(),
        "Recovered",
        "app::main::Recovered",
        0,
        0,
    )];
    let candidates = vec![
        recovered_name_candidate(source_id, current.clone(), 2, 40, "Recovered"),
        empty_name_candidate(source_id, current.clone(), 1, 30),
        failed_namespace_candidate(source_id, current.clone(), 0, 20, "Ns.Missing"),
    ];

    let resolved =
        SymbolNameResolver::new(&projections, &[]).resolve(&current, &namespace, &candidates);

    assert!(resolved.has_unresolved());
    assert_unresolved(&resolved, 0, NameLookupClass::Namespace, "Ns.Missing");
    assert_unresolved(&resolved, 1, NameLookupClass::Symbol, "");
    assert_unresolved(&resolved, 2, NameLookupClass::Symbol, "Recovered");
}

#[test]
fn name_diagnostics_preserve_ambiguous_candidate_order() {
    let source_id = source_id();
    let current = module_id("app", "main");
    let dep = module_id("dep", "logic");
    let namespace = NamespacePath::new("main");
    let projections = vec![
        imported_projection(
            source_id,
            dep,
            namespace.clone(),
            "Q/dep",
            "dep::logic::Q",
            Visibility::Public,
            20,
        ),
        imported_projection(
            source_id,
            module_id("dep", "alt"),
            namespace.clone(),
            "Q/alt",
            "dep::alt::Q",
            Visibility::Public,
            10,
        ),
    ];
    let resolved = SymbolNameResolver::new(&projections, &[]).resolve(
        &current,
        &namespace,
        &[name_candidate(source_id, current.clone(), 0, 50, "Q")],
    );

    let report = NameDiagnosticCollector::new().collect_resolution(&resolved);

    let primary = report.primary().collect::<Vec<_>>();
    assert_eq!(primary.len(), 1);
    assert_eq!(primary[0].role(), NameDiagnosticRole::Primary);
    assert_eq!(primary[0].kind(), NameDiagnosticKind::AmbiguousName);
    let candidate_fqns = primary[0]
        .symbol_candidates()
        .iter()
        .map(|candidate| candidate.symbol().fqn().as_str())
        .collect::<Vec<_>>();
    assert_eq!(candidate_fqns, vec!["dep::alt::Q", "dep::logic::Q"]);
}

#[test]
fn unresolved_import_dependency_produces_one_primary_name_diagnostic() {
    let source_id = source_id();
    let provider = fixture_provider();
    let input = ModuleIndexInput::new(&provider);
    let current = module_id("app", "main");
    let namespace = NamespacePath::new("main");
    let import_resolution = ImportPathResolver::new(input).resolve(
        &current,
        &[ImportPathCandidate::new(
            vec!["missing".to_owned(), "thing".to_owned()],
            ImportPathPrefix::Unprefixed,
            Some("util".to_owned()),
            range(source_id, 0, 18),
            0,
        )
        .with_alias_range(range(source_id, 14, 18))],
    );
    let namespace_candidates = vec![
        candidate(source_id, 0, 25, &["util"]),
        candidate(source_id, 1, 40, &["util"]),
    ];
    let namespace_resolution = NamespaceResolver::new(input).resolve(
        &current,
        import_resolution.resolved(),
        import_resolution.unresolved(),
        &namespace_candidates,
    );
    let name_resolution = SymbolNameResolver::new(&[], &[]).resolve(
        &current,
        &namespace,
        &[
            failed_namespace_candidate(source_id, current.clone(), 0, 25, "util"),
            failed_namespace_candidate(source_id, current.clone(), 1, 40, "util"),
            failed_namespace_candidate(source_id, current.clone(), 2, 25, "util"),
        ],
    );

    let report = NameDiagnosticCollector::new()
        .with_namespace_roots(namespace_resolution.unresolved())
        .collect_resolution(&name_resolution);

    let primary = report.primary().collect::<Vec<_>>();
    assert_eq!(primary.len(), 1);
    assert_eq!(
        primary[0].kind(),
        NameDiagnosticKind::UnresolvedImportAliasDependency {
            class: ImportPathFailureClass::UnknownModule
        }
    );
    assert_eq!(primary[0].attempted_spelling(), "util");
    assert_eq!(
        primary[0].dependent_ranges(),
        &[range(source_id, 25, 29), range(source_id, 40, 44)]
    );
    let cascades = report.cascades().collect::<Vec<_>>();
    assert_eq!(cascades.len(), 5);
    assert!(
        cascades
            .iter()
            .all(|diagnostic| diagnostic.root() == primary[0].root())
    );
    let cascade_order = cascades
        .iter()
        .map(|diagnostic| {
            (
                diagnostic.kind(),
                diagnostic.range(),
                diagnostic.name_ref().map(NameRefId::index),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        cascade_order,
        vec![
            (
                NameDiagnosticKind::UnresolvedName {
                    lookup: NameLookupClass::Namespace
                },
                range(source_id, 25, 29),
                Some(0),
            ),
            (
                NameDiagnosticKind::UnresolvedName {
                    lookup: NameLookupClass::Namespace
                },
                range(source_id, 25, 29),
                Some(2),
            ),
            (
                NameDiagnosticKind::UnresolvedName {
                    lookup: NameLookupClass::Namespace
                },
                range(source_id, 40, 44),
                Some(1),
            ),
            (
                NameDiagnosticKind::UnresolvedNamespace {
                    class: NamespaceFailureClass::UnresolvedImportAlias
                },
                range(source_id, 25, 29),
                None,
            ),
            (
                NameDiagnosticKind::UnresolvedNamespace {
                    class: NamespaceFailureClass::UnresolvedImportAlias
                },
                range(source_id, 40, 44),
                None,
            ),
        ]
    );
    assert_eq!(
        cascades
            .iter()
            .filter(|diagnostic| matches!(
                diagnostic.kind(),
                NameDiagnosticKind::UnresolvedNamespace { .. }
            ))
            .count(),
        2
    );
    assert_eq!(
        cascades
            .iter()
            .filter(|diagnostic| matches!(
                diagnostic.kind(),
                NameDiagnosticKind::UnresolvedName {
                    lookup: NameLookupClass::Namespace
                }
            ))
            .count(),
        3
    );
}

#[test]
fn name_diagnostics_use_mixed_root_ordering() {
    let source_id = source_id();
    let provider = fixture_provider();
    let input = ModuleIndexInput::new(&provider);
    let current = module_id("app", "main");
    let namespace = NamespacePath::new("main");
    let import_resolution = ImportPathResolver::new(input).resolve(
        &current,
        &[ImportPathCandidate::new(
            vec!["missing".to_owned(), "thing".to_owned()],
            ImportPathPrefix::Unprefixed,
            Some("util".to_owned()),
            range(source_id, 0, 18),
            0,
        )
        .with_alias_range(range(source_id, 14, 18))],
    );
    let namespace_resolution = NamespaceResolver::new(input).resolve(
        &current,
        import_resolution.resolved(),
        import_resolution.unresolved(),
        &[candidate(source_id, 0, 25, &["util"])],
    );
    let projections = vec![
        imported_projection(
            source_id,
            module_id("dep", "logic"),
            namespace.clone(),
            "Q/dep",
            "dep::logic::Q",
            Visibility::Public,
            20,
        ),
        imported_projection(
            source_id,
            module_id("dep", "alt"),
            namespace.clone(),
            "Q/alt",
            "dep::alt::Q",
            Visibility::Public,
            10,
        ),
    ];
    let name_resolution = SymbolNameResolver::new(&projections, &[]).resolve(
        &current,
        &namespace,
        &[
            name_candidate(source_id, current.clone(), 1, 70, "Q"),
            failed_namespace_candidate(source_id, current.clone(), 0, 25, "util"),
        ],
    );

    let report = NameDiagnosticCollector::new()
        .with_namespace_roots(namespace_resolution.unresolved())
        .collect_resolution(&name_resolution);

    let order = report
        .iter()
        .map(|diagnostic| {
            (
                diagnostic.role(),
                diagnostic.kind(),
                diagnostic.attempted_spelling().to_owned(),
                diagnostic.range(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        order,
        vec![
            (
                NameDiagnosticRole::Primary,
                NameDiagnosticKind::UnresolvedImportAliasDependency {
                    class: ImportPathFailureClass::UnknownModule
                },
                "util".to_owned(),
                range(source_id, 0, 18),
            ),
            (
                NameDiagnosticRole::Cascade,
                NameDiagnosticKind::UnresolvedName {
                    lookup: NameLookupClass::Namespace
                },
                "util".to_owned(),
                range(source_id, 25, 29),
            ),
            (
                NameDiagnosticRole::Cascade,
                NameDiagnosticKind::UnresolvedNamespace {
                    class: NamespaceFailureClass::UnresolvedImportAlias
                },
                "util".to_owned(),
                range(source_id, 25, 29),
            ),
            (
                NameDiagnosticRole::Primary,
                NameDiagnosticKind::AmbiguousName,
                "Q".to_owned(),
                range(source_id, 70, 71),
            ),
        ]
    );
}

#[test]
fn name_diagnostics_keep_namespace_payloads_on_import_dependency_primaries() {
    let source_id = source_id();
    let provider = fixture_provider();
    let input = ModuleIndexInput::new(&provider);
    let current = module_id("app", "main");
    let import_resolution = ImportPathResolver::new(input).resolve(
        &current,
        &[
            ImportPathCandidate::new(
                vec!["app".to_owned(), "util".to_owned()],
                ImportPathPrefix::Unprefixed,
                Some("Shared".to_owned()),
                range(source_id, 30, 46),
                9,
            ),
            ImportPathCandidate::new(
                vec!["dep".to_owned(), "logic".to_owned()],
                ImportPathPrefix::Unprefixed,
                Some("Shared".to_owned()),
                range(source_id, 0, 16),
                3,
            ),
        ],
    );
    let namespace_resolution = NamespaceResolver::new(input).resolve(
        &current,
        import_resolution.resolved(),
        import_resolution.unresolved(),
        &[candidate(source_id, 0, 60, &["Shared"])],
    );

    let report = NameDiagnosticCollector::new()
        .with_namespace_roots(namespace_resolution.unresolved())
        .collect(&NameRefTable::new());

    let primaries = report.primary().collect::<Vec<_>>();
    assert_eq!(primaries.len(), 2);
    for primary in primaries {
        assert_eq!(
            primary.kind(),
            NameDiagnosticKind::UnresolvedImportAliasDependency {
                class: ImportPathFailureClass::DuplicateAlias
            }
        );
        assert_eq!(
            primary.normalized_namespace_prefix(),
            &["Shared".to_owned()]
        );
        let candidates = primary
            .namespace_candidates()
            .iter()
            .map(|candidate| {
                (
                    candidate.stable_variant(),
                    candidate.target().package().as_str(),
                    candidate.target().path().as_str(),
                    candidate.range(),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(
            candidates,
            vec![
                (
                    "import-alias-target",
                    "app",
                    "util",
                    range(source_id, 30, 46),
                ),
                (
                    "import-alias-target",
                    "dep",
                    "logic",
                    range(source_id, 0, 16),
                ),
            ]
        );
        assert_eq!(primary.dependent_ranges(), &[range(source_id, 60, 66)]);
    }
}

#[test]
fn name_diagnostics_include_reserved_roots_in_normalized_prefixes() {
    let source_id = source_id();
    let provider = fixture_provider();
    let input = ModuleIndexInput::new(&provider);
    let current = module_id("app", "main");
    let namespace_resolution = NamespaceResolver::new(input).resolve(
        &current,
        &[],
        &[],
        &[
            candidate(source_id, 0, 10, &["pub", "math", "missing"]),
            candidate(source_id, 1, 40, &["mml", "missing"]),
        ],
    );

    let report = NameDiagnosticCollector::new()
        .with_namespace_roots(namespace_resolution.unresolved())
        .collect(&NameRefTable::new());

    let prefixes = report
        .primary()
        .map(|diagnostic| diagnostic.normalized_namespace_prefix().to_vec())
        .collect::<Vec<_>>();
    assert_eq!(
        prefixes,
        vec![
            vec!["pub".to_owned(), "math".to_owned()],
            vec!["mml".to_owned()],
        ]
    );
}

#[test]
fn name_diagnostics_match_namespace_roots_by_spelling_and_range() {
    let source_id = source_id();
    let current = module_id("app", "main");
    let first_namespace = unresolved_namespace_fixture(
        source_id,
        0,
        10,
        "Ns",
        NamespaceFailureClass::UnknownNamespaceSegment,
        &["Ns"],
    );
    let second_namespace = unresolved_namespace_fixture(
        source_id,
        1,
        40,
        "Ns",
        NamespaceFailureClass::RecoveredSyntax,
        &["RecoveredNs"],
    );
    let first_order = vec![first_namespace.clone(), second_namespace.clone()];
    let second_order = vec![second_namespace, first_namespace];
    let mut name_refs = NameRefTable::new();
    let first_name = failed_namespace_candidate(source_id, current.clone(), 1, 40, "Ns");
    name_refs.insert(NameRefEntry::new(
        first_name.site().clone(),
        unresolved_name(&first_name, NameLookupClass::Namespace),
        first_name.origin().clone(),
    ));
    let second_name = failed_namespace_candidate(source_id, current.clone(), 0, 10, "Ns");
    name_refs.insert(NameRefEntry::new(
        second_name.site().clone(),
        unresolved_name(&second_name, NameLookupClass::Namespace),
        second_name.origin().clone(),
    ));

    let first_report = NameDiagnosticCollector::new()
        .with_namespace_roots(&first_order)
        .collect(&name_refs);
    let second_report = NameDiagnosticCollector::new()
        .with_namespace_roots(&second_order)
        .collect(&name_refs);

    let first_roots = primary_root_ranges(&first_report);
    let second_roots = primary_root_ranges(&second_report);
    assert_eq!(first_roots, second_roots);
    assert_eq!(
        first_roots,
        vec![
            (NameDiagnosticRootId::new(0), range(source_id, 10, 12)),
            (NameDiagnosticRootId::new(1), range(source_id, 40, 42)),
        ]
    );
    for cascade in first_report.cascades() {
        assert_eq!(cascade.root_range(), cascade.range());
    }
}

#[test]
fn name_diagnostics_order_same_range_by_class_spelling_and_candidate_key() {
    let source_id = source_id();
    let current = module_id("app", "main");
    let mut table = NameRefTable::new();
    insert_unresolved_name_entry(&mut table, source_id, current.clone(), 0, 50, "Z");
    insert_ambiguous_name_entry(
        &mut table,
        source_id,
        current.clone(),
        1,
        50,
        "Q",
        &[("B", "app::main::B", 20)],
    );
    insert_unresolved_name_entry(&mut table, source_id, current.clone(), 2, 50, "A");
    insert_ambiguous_name_entry(
        &mut table,
        source_id,
        current,
        3,
        50,
        "Q",
        &[("A", "app::main::A", 10)],
    );

    let report = NameDiagnosticCollector::new().collect(&table);

    let order = report
        .primary()
        .map(|diagnostic| {
            (
                diagnostic.kind(),
                diagnostic.attempted_spelling().to_owned(),
                diagnostic
                    .symbol_candidates()
                    .first()
                    .map(|candidate| candidate.symbol().fqn().as_str().to_owned()),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        order,
        vec![
            (
                NameDiagnosticKind::AmbiguousName,
                "Q".to_owned(),
                Some("app::main::A".to_owned()),
            ),
            (
                NameDiagnosticKind::AmbiguousName,
                "Q".to_owned(),
                Some("app::main::B".to_owned()),
            ),
            (
                NameDiagnosticKind::UnresolvedName {
                    lookup: NameLookupClass::Symbol
                },
                "A".to_owned(),
                None,
            ),
            (
                NameDiagnosticKind::UnresolvedName {
                    lookup: NameLookupClass::Symbol
                },
                "Z".to_owned(),
                None,
            ),
        ]
    );
}

#[test]
fn dot_chain_local_binding_defers_selector_without_namespace_lookup() {
    let source_id = source_id();
    let provider = fixture_provider();
    let current = module_id("app", "main");
    let namespace = NamespacePath::new("main");
    let local_scope = LocalTermScope::new(vec![1, 2]);
    let chain = dot_chain_candidate(
        source_id,
        current.clone(),
        10,
        40,
        &["dep", "logic", "P"],
        local_scope.clone(),
    );
    let base_node = chain.base_node();
    let local_terms = vec![LocalTermBinding::new(
        "dep",
        LocalTermScope::new(vec![1]),
        range(source_id, 0, 3),
        0,
    )];

    let resolved = DotChainFinalizer::new(
        NamespaceResolver::new(ModuleIndexInput::new(&provider)),
        SymbolNameResolver::new(&[], &[]),
        &local_terms,
    )
    .finalize(&current, &namespace, &[], &[], &[chain]);

    assert!(resolved.namespaces().resolved().is_empty());
    assert!(resolved.namespaces().unresolved().is_empty());
    let entry = resolved.table().get(resolved.ids()[0]).unwrap();
    let NameResolution::DeferredSelector(selector) = entry.resolution() else {
        panic!("expected deferred selector");
    };
    assert_eq!(selector.base(), base_node);
    assert_eq!(selector.member(), "logic.P");
    assert_eq!(selector.range(), range(source_id, 40, 51));
}

#[test]
fn dot_chain_without_visible_local_resolves_namespace_symbol() {
    let source_id = source_id();
    let provider = fixture_provider();
    let current = module_id("app", "main");
    let namespace = NamespacePath::new("main");
    let dep = module_id("dep", "logic");
    let projections = vec![imported_projection(
        source_id,
        dep,
        NamespacePath::new("logic"),
        "P",
        "dep::logic::P",
        Visibility::Public,
        0,
    )];
    let chain = dot_chain_candidate(
        source_id,
        current.clone(),
        10,
        40,
        &["dep", "logic", "P"],
        LocalTermScope::new(vec![1, 2]),
    );
    let out_of_scope_locals = vec![LocalTermBinding::new(
        "dep",
        LocalTermScope::new(vec![9]),
        range(source_id, 0, 3),
        0,
    )];

    let resolved = DotChainFinalizer::new(
        NamespaceResolver::new(ModuleIndexInput::new(&provider)),
        SymbolNameResolver::new(&projections, &[]),
        &out_of_scope_locals,
    )
    .finalize(&current, &namespace, &[], &[], &[chain]);

    assert_eq!(resolved.namespaces().resolved().len(), 1);
    let entry = resolved.table().get(resolved.ids()[0]).unwrap();
    let NameResolution::Resolved(symbol) = entry.resolution() else {
        panic!("expected resolved qualified symbol");
    };
    assert_eq!(symbol.symbol().fqn().as_str(), "dep::logic::P");
    assert_eq!(symbol.range(), range(source_id, 50, 51));
}

#[test]
fn dot_chain_uses_innermost_visible_local_binding() {
    let source_id = source_id();
    let provider = fixture_provider();
    let current = module_id("app", "main");
    let namespace = NamespacePath::new("main");
    let chain = dot_chain_candidate(
        source_id,
        current.clone(),
        10,
        40,
        &["x", "field"],
        LocalTermScope::new(vec![1, 2, 3]),
    );
    let local_terms = vec![
        LocalTermBinding::new("x", LocalTermScope::new(vec![1]), range(source_id, 0, 1), 0),
        LocalTermBinding::new(
            "x",
            LocalTermScope::new(vec![1, 2]),
            range(source_id, 10, 11),
            0,
        ),
        LocalTermBinding::new(
            "x",
            LocalTermScope::new(vec![1, 2]),
            range(source_id, 12, 13),
            5,
        ),
        LocalTermBinding::new(
            "x",
            LocalTermScope::new(vec![1, 2]),
            range(source_id, 14, 15),
            5,
        ),
        LocalTermBinding::new(
            "x",
            LocalTermScope::new(vec![1, 2, 3]),
            range(source_id, 20, 21),
            20,
        ),
    ];
    let finalizer = DotChainFinalizer::new(
        NamespaceResolver::new(ModuleIndexInput::new(&provider)),
        SymbolNameResolver::new(&[], &[]),
        &local_terms,
    );

    let selected = finalizer.local_term_binding(&chain).unwrap();
    assert_eq!(selected.declaration_range(), range(source_id, 14, 15));

    let resolved = finalizer.finalize(&current, &namespace, &[], &[], &[chain]);
    let entry = resolved.table().get(resolved.ids()[0]).unwrap();
    assert!(matches!(
        entry.resolution(),
        NameResolution::DeferredSelector(selector) if selector.member() == "field"
    ));
}

#[test]
fn dot_chain_unresolved_namespace_uses_earliest_failed_segment() {
    let source_id = source_id();
    let provider = fixture_provider();
    let current = module_id("app", "main");
    let namespace = NamespacePath::new("main");
    let chain = dot_chain_candidate(
        source_id,
        current.clone(),
        0,
        20,
        &["pub", "math", "missing", "P"],
        LocalTermScope::new(vec![1]),
    );

    let resolved = DotChainFinalizer::new(
        NamespaceResolver::new(ModuleIndexInput::new(&provider)),
        SymbolNameResolver::new(&[], &[]),
        &[],
    )
    .finalize(&current, &namespace, &[], &[], &[chain]);

    assert_eq!(resolved.namespaces().unresolved().len(), 1);
    let entry = resolved.table().get(resolved.ids()[0]).unwrap();
    let NameResolution::Unresolved(unresolved) = entry.resolution() else {
        panic!("expected unresolved namespace");
    };
    assert_eq!(unresolved.lookup(), NameLookupClass::Namespace);
    assert_eq!(unresolved.range(), range(source_id, 29, 36));

    let report = NameDiagnosticCollector::new()
        .with_namespace_roots(resolved.namespaces().unresolved())
        .collect(resolved.table());
    assert_eq!(report.primary().count(), 1);
    let cascades = report.cascades().collect::<Vec<_>>();
    assert_eq!(cascades.len(), 1);
    assert_eq!(cascades[0].root_range(), range(source_id, 20, 36));
    assert_eq!(cascades[0].range(), range(source_id, 29, 36));
}

#[test]
fn recovered_inputs_do_not_emit_name_diagnostic_roots() {
    let source_id = source_id();
    let provider = fixture_provider();
    let current = module_id("app", "main");
    let namespace = NamespacePath::new("main");
    let recovered_reference = recovered_name_candidate(source_id, current.clone(), 0, 10, "R");

    let resolved_names =
        SymbolNameResolver::new(&[], &[]).resolve(&current, &namespace, &[recovered_reference]);

    assert!(resolved_names.has_unresolved());
    let name_report = NameDiagnosticCollector::new().collect_resolution(&resolved_names);
    assert!(name_report.is_empty());

    let recovered_namespace = candidate(source_id, 1, 20, &["RecoveredNs"]).with_recovered();
    let namespace_resolution = NamespaceResolver::new(ModuleIndexInput::new(&provider)).resolve(
        &current,
        &[],
        &[],
        &[recovered_namespace],
    );

    assert_eq!(namespace_resolution.unresolved().len(), 1);
    assert_eq!(
        namespace_resolution.unresolved()[0].class(),
        NamespaceFailureClass::RecoveredSyntax
    );
    let namespace_report = NameDiagnosticCollector::new()
        .with_namespace_roots(namespace_resolution.unresolved())
        .collect(&NameRefTable::new());
    assert!(namespace_report.is_empty());

    let recovered_chain = dot_chain_candidate(
        source_id,
        current.clone(),
        2,
        40,
        &["x", "field"],
        LocalTermScope::new(vec![1]),
    )
    .with_recovered();
    let dot_resolution = DotChainFinalizer::new(
        NamespaceResolver::new(ModuleIndexInput::new(&provider)),
        SymbolNameResolver::new(&[], &[]),
        &[],
    )
    .finalize(&current, &namespace, &[], &[], &[recovered_chain]);
    let entry = dot_resolution.table().get(dot_resolution.ids()[0]).unwrap();

    assert!(entry.origin().is_recovered());
    assert!(matches!(
        entry.resolution(),
        NameResolution::Unresolved(unresolved)
            if unresolved.lookup() == NameLookupClass::Selector
    ));
    let dot_report = NameDiagnosticCollector::new()
        .with_namespace_roots(dot_resolution.namespaces().unresolved())
        .collect(dot_resolution.table());
    assert!(dot_report.is_empty());
}

#[test]
fn dot_chain_finalizer_orders_out_of_order_inputs() {
    let source_id = source_id();
    let provider = fixture_provider();
    let current = module_id("app", "main");
    let namespace = NamespacePath::new("main");
    let local_terms = vec![LocalTermBinding::new(
        "x",
        LocalTermScope::new(vec![1]),
        range(source_id, 0, 1),
        0,
    )];
    let late = dot_chain_candidate(
        source_id,
        current.clone(),
        2,
        40,
        &["x", "late"],
        LocalTermScope::new(vec![1]),
    );
    let early = dot_chain_candidate(
        source_id,
        current.clone(),
        1,
        20,
        &["x", "early"],
        LocalTermScope::new(vec![1]),
    );

    let resolved = DotChainFinalizer::new(
        NamespaceResolver::new(ModuleIndexInput::new(&provider)),
        SymbolNameResolver::new(&[], &[]),
        &local_terms,
    )
    .finalize(&current, &namespace, &[], &[], &[late, early]);

    let spellings = resolved
        .ids()
        .iter()
        .map(|id| resolved.table().get(*id).unwrap().site().spelling())
        .collect::<Vec<_>>();
    assert_eq!(spellings, vec!["x.early", "x.late"]);
}

#[test]
fn dot_chain_malformed_or_recovered_inputs_stay_unresolved() {
    let source_id = source_id();
    let provider = fixture_provider();
    let current = module_id("app", "main");
    let namespace = NamespacePath::new("main");
    let malformed = dot_chain_candidate(
        source_id,
        current.clone(),
        0,
        20,
        &["x", ""],
        LocalTermScope::new(vec![1]),
    );
    let recovered = dot_chain_candidate(
        source_id,
        current.clone(),
        1,
        40,
        &["x", "field"],
        LocalTermScope::new(vec![1]),
    )
    .with_recovered();
    let single = dot_chain_candidate(
        source_id,
        current.clone(),
        2,
        60,
        &["x"],
        LocalTermScope::new(vec![1]),
    );

    let resolved = DotChainFinalizer::new(
        NamespaceResolver::new(ModuleIndexInput::new(&provider)),
        SymbolNameResolver::new(&[], &[]),
        &[],
    )
    .finalize(
        &current,
        &namespace,
        &[],
        &[],
        &[malformed, recovered, single],
    );

    assert_unresolved_entry(
        resolved.table(),
        resolved.ids()[0],
        NameLookupClass::Selector,
        range(source_id, 22, 22),
    );
    assert_unresolved_entry(
        resolved.table(),
        resolved.ids()[1],
        NameLookupClass::Selector,
        range(source_id, 40, 47),
    );
    assert_unresolved_entry(
        resolved.table(),
        resolved.ids()[2],
        NameLookupClass::Selector,
        range(source_id, 60, 61),
    );
}

#[test]
fn resolver_resolves_alias_roots_and_package_names_deterministically() {
    let source_id = source_id();
    let provider = fixture_provider();
    let input = ModuleIndexInput::new(&provider);
    let current = module_id("app", "main");
    let import_resolution = ImportPathResolver::new(input).resolve(
        &current,
        &[ImportPathCandidate::new(
            vec!["dep".to_owned(), "logic".to_owned()],
            ImportPathPrefix::Unprefixed,
            Some("Logic".to_owned()),
            range(source_id, 0, 16),
            0,
        )
        .with_alias_range(range(source_id, 14, 19))],
    );
    let candidates = vec![
        candidate(source_id, 0, 0, &["Logic"]),
        candidate(source_id, 1, 20, &["pub", "math", "algebra", "group"]),
        candidate(source_id, 2, 50, &["dep", "logic"]),
        candidate(source_id, 3, 70, &["util"]),
        candidate(source_id, 4, 90, &["mml", "core"]),
        candidate(source_id, 5, 105, &["pkg", "vendor", "lib"]),
        candidate(source_id, 6, 125, &["dev", "sandbox", "tools"]),
        candidate(source_id, 7, 150, &["ext", "mirror", "logic"]),
    ];

    let resolved = NamespaceResolver::new(input).resolve(
        &current,
        import_resolution.resolved(),
        import_resolution.unresolved(),
        &candidates,
    );

    assert!(resolved.unresolved().is_empty());
    let targets = resolved
        .resolved()
        .iter()
        .map(|path| {
            (
                path.spelling().to_owned(),
                path.target().package().as_str().to_owned(),
                path.target().path().as_str().to_owned(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        targets,
        vec![
            ("Logic".to_owned(), "dep".to_owned(), "logic".to_owned()),
            (
                "pub.math.algebra.group".to_owned(),
                "dep".to_owned(),
                "algebra.group".to_owned()
            ),
            ("dep.logic".to_owned(), "dep".to_owned(), "logic".to_owned()),
            ("util".to_owned(), "app".to_owned(), "util".to_owned()),
            (
                "mml.core".to_owned(),
                "stdpkg".to_owned(),
                "core".to_owned()
            ),
            (
                "pkg.vendor.lib".to_owned(),
                "pkgdep".to_owned(),
                "lib".to_owned()
            ),
            (
                "dev.sandbox.tools".to_owned(),
                "devdep".to_owned(),
                "tools".to_owned()
            ),
            (
                "ext.mirror.logic".to_owned(),
                "extdep".to_owned(),
                "logic".to_owned()
            ),
        ]
    );
    assert!(matches!(
        resolved.resolved()[0].origin(),
        NamespaceResolutionOrigin::ImportAlias { alias, .. } if alias == "Logic"
    ));
    assert!(matches!(
        resolved.resolved()[1].origin(),
        NamespaceResolutionOrigin::ReservedRoot { root: NamespaceRoot::Pub, matched_prefix, .. }
            if matched_prefix == &vec!["math".to_owned()]
    ));
    assert!(matches!(
        resolved.resolved()[2].origin(),
        NamespaceResolutionOrigin::PackageNameBinding { matched_prefix, .. }
            if matched_prefix == &vec!["dep".to_owned()]
    ));
    assert!(matches!(
        resolved.resolved()[3].origin(),
        NamespaceResolutionOrigin::CurrentPackage { package } if package.as_str() == "app"
    ));
    assert!(matches!(
        resolved.resolved()[4].origin(),
        NamespaceResolutionOrigin::ReservedRoot { root: NamespaceRoot::Std, matched_prefix, .. }
            if matched_prefix.is_empty()
    ));
    assert!(matches!(
        resolved.resolved()[5].origin(),
        NamespaceResolutionOrigin::ReservedRoot { root: NamespaceRoot::Pkg, matched_prefix, .. }
            if matched_prefix == &vec!["vendor".to_owned()]
    ));
    assert!(matches!(
        resolved.resolved()[6].origin(),
        NamespaceResolutionOrigin::ReservedRoot { root: NamespaceRoot::Dev, matched_prefix, .. }
            if matched_prefix == &vec!["sandbox".to_owned()]
    ));
    assert!(matches!(
        resolved.resolved()[7].origin(),
        NamespaceResolutionOrigin::ReservedRoot { root: NamespaceRoot::Ext, matched_prefix, .. }
            if matched_prefix == &vec!["mirror".to_owned()]
    ));
}

#[test]
fn namespace_root_spelling_reserves_mml_and_leaves_std_ordinary() {
    let source_id = source_id();
    let current = module_id("app", "main");
    let provider = WorkspaceStubModuleIndexProvider::new(
        vec![
            package("app"),
            package("dep"),
            package("std"),
            package("mml_pkg"),
        ],
        vec![
            namespace(NamespaceRoot::PackageName, &["app"], "app"),
            namespace(NamespaceRoot::PackageName, &["dep"], "dep"),
            namespace(NamespaceRoot::PackageName, &["std"], "std"),
            namespace(NamespaceRoot::Std, &[], "mml_pkg"),
        ],
        vec![
            workspace_module("app", "main"),
            workspace_module("app", "mml.core"),
            dependency_module("dep", "logic"),
            dependency_module("std", "core"),
            dependency_module("mml_pkg", "core"),
        ],
        Vec::new(),
    );
    let input = ModuleIndexInput::new(&provider);
    let paths = [
        candidate(source_id, 0, 0, &["mml", "core"]),
        candidate(source_id, 1, 20, &["std", "core"]),
    ];
    let resolution = NamespaceResolver::new(input).resolve(&current, &[], &[], &paths);
    assert!(resolution.unresolved().is_empty());
    assert_eq!(
        resolution.resolved()[0].target(),
        &module_id("mml_pkg", "core")
    );
    assert_eq!(resolution.resolved()[1].target(), &module_id("std", "core"));
    assert!(matches!(
        resolution.resolved()[0].origin(),
        NamespaceResolutionOrigin::ReservedRoot {
            root: NamespaceRoot::Std,
            ..
        }
    ));

    let alias_import = ImportPathResolver::new(input).resolve(
        &current,
        &[ImportPathCandidate::new(
            vec!["dep".to_owned(), "logic".to_owned()],
            ImportPathPrefix::Unprefixed,
            Some("std".to_owned()),
            range(source_id, 60, 79),
            0,
        )],
    );
    assert!(alias_import.unresolved().is_empty());
    let alias = NamespaceResolver::new(input).resolve(
        &current,
        alias_import.resolved(),
        alias_import.unresolved(),
        &[candidate(source_id, 0, 80, &["std"])],
    );
    assert_eq!(alias.resolved()[0].target(), &module_id("dep", "logic"));
    assert!(matches!(
        alias.resolved()[0].origin(),
        NamespaceResolutionOrigin::ImportAlias { alias, .. } if alias == "std"
    ));

    let local_provider = WorkspaceStubModuleIndexProvider::new(
        vec![package("app")],
        vec![namespace(NamespaceRoot::PackageName, &["app"], "app")],
        vec![
            workspace_module("app", "main"),
            workspace_module("app", "std.local"),
            workspace_module("app", "mml.core"),
        ],
        Vec::new(),
    );
    let local = NamespaceResolver::new(ModuleIndexInput::new(&local_provider)).resolve(
        &current,
        &[],
        &[],
        &[
            candidate(source_id, 0, 90, &["std", "local"]),
            candidate(source_id, 1, 110, &["mml", "core"]),
        ],
    );
    assert_eq!(local.resolved().len(), 1);
    assert_eq!(local.resolved()[0].target(), &module_id("app", "std.local"));
    assert_eq!(local.unresolved().len(), 1);
    assert_eq!(
        local.unresolved()[0].class(),
        NamespaceFailureClass::UnknownNamespaceSegment
    );
    assert_eq!(
        local.unresolved()[0]
            .failed_segment()
            .map(NamespacePathSegment::spelling),
        Some("core")
    );
}

#[test]
fn missing_namespace_records_the_earliest_failing_segment_range() {
    let source_id = source_id();
    let provider = fixture_provider();
    let input = ModuleIndexInput::new(&provider);
    let current = module_id("app", "main");
    let candidates = vec![
        candidate(source_id, 0, 10, &["pub", "unknown", "logic"]),
        candidate(source_id, 1, 40, &["pub", "math", "missing"]),
        candidate(source_id, 2, 70, &["dep", "algebra", "missing"]),
    ];

    let resolved = NamespaceResolver::new(input).resolve(&current, &[], &[], &candidates);

    assert!(resolved.resolved().is_empty());
    let failures = resolved
        .unresolved()
        .iter()
        .map(|path| {
            (
                path.spelling().to_owned(),
                path.class(),
                path.failed_segment().map(NamespacePathSegment::spelling),
                path.failed_segment().map(NamespacePathSegment::range),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        failures,
        vec![
            (
                "pub.unknown.logic".to_owned(),
                NamespaceFailureClass::UnknownNamespaceSegment,
                Some("unknown"),
                Some(range(source_id, 14, 21)),
            ),
            (
                "pub.math.missing".to_owned(),
                NamespaceFailureClass::UnknownModule,
                Some("missing"),
                Some(range(source_id, 49, 56)),
            ),
            (
                "dep.algebra.missing".to_owned(),
                NamespaceFailureClass::UnknownModule,
                Some("missing"),
                Some(range(source_id, 82, 89)),
            ),
        ]
    );
}

#[test]
fn longest_namespace_bindings_win_over_shorter_prefixes() {
    let source_id = source_id();
    let provider = fixture_provider();
    let input = ModuleIndexInput::new(&provider);
    let current = module_id("app", "main");
    let candidates = vec![
        candidate(source_id, 0, 0, &["dep", "nested", "logic"]),
        candidate(source_id, 1, 30, &["pub", "math", "logic", "core"]),
    ];

    let resolved = NamespaceResolver::new(input).resolve(&current, &[], &[], &candidates);

    assert!(resolved.unresolved().is_empty());
    let targets = resolved
        .resolved()
        .iter()
        .map(|path| {
            (
                path.target().package().as_str().to_owned(),
                path.target().path().as_str().to_owned(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        targets,
        vec![
            ("altdep".to_owned(), "logic".to_owned()),
            ("altdep".to_owned(), "core".to_owned()),
        ]
    );
    assert!(matches!(
        resolved.resolved()[0].origin(),
        NamespaceResolutionOrigin::PackageNameBinding { matched_prefix, .. }
            if matched_prefix == &vec!["dep".to_owned(), "nested".to_owned()]
    ));
    assert!(matches!(
        resolved.resolved()[1].origin(),
        NamespaceResolutionOrigin::ReservedRoot { root: NamespaceRoot::Pub, matched_prefix, .. }
            if matched_prefix == &vec!["math".to_owned(), "logic".to_owned()]
    ));
}

#[test]
fn malformed_namespace_paths_are_unresolved_in_deterministic_order() {
    let source_id = source_id();
    let provider = fixture_provider();
    let input = ModuleIndexInput::new(&provider);
    let current = module_id("app", "main");
    let candidates = vec![
        candidate(source_id, 3, 50, &["Recovered"]).with_recovered(),
        candidate(source_id, 1, 20, &[""]),
        NamespacePathCandidate::new(Vec::new(), range(source_id, 0, 0), 0),
        candidate(source_id, 2, 30, &["pub", "unknown"]),
    ];

    let resolved = NamespaceResolver::new(input).resolve(&current, &[], &[], &candidates);

    assert!(resolved.resolved().is_empty());
    let failures = resolved
        .unresolved()
        .iter()
        .map(|path| {
            (
                path.ordinal(),
                path.class(),
                path.failed_segment().map(NamespacePathSegment::spelling),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        failures,
        vec![
            (0, NamespaceFailureClass::EmptyPath, None),
            (1, NamespaceFailureClass::IllegalCandidateState, Some("")),
            (
                2,
                NamespaceFailureClass::UnknownNamespaceSegment,
                Some("unknown")
            ),
            (3, NamespaceFailureClass::RecoveredSyntax, Some("Recovered")),
        ]
    );
}

#[test]
fn recovered_and_ambiguous_alias_paths_remain_explicit() {
    let source_id = source_id();
    let provider = fixture_provider();
    let input = ModuleIndexInput::new(&provider);
    let current = module_id("app", "main");
    let import_resolution = ImportPathResolver::new(input).resolve(
        &current,
        &[
            ImportPathCandidate::new(
                vec!["dep".to_owned(), "logic".to_owned()],
                ImportPathPrefix::Unprefixed,
                Some("Shared".to_owned()),
                range(source_id, 0, 16),
                0,
            ),
            ImportPathCandidate::new(
                vec!["dep".to_owned(), "algebra".to_owned(), "group".to_owned()],
                ImportPathPrefix::Unprefixed,
                Some("Group".to_owned()),
                range(source_id, 18, 40),
                1,
            ),
        ],
    );
    let mut ambiguous_imports = import_resolution.resolved().to_vec();
    let duplicate_target = ImportPathResolver::new(input)
        .resolve(
            &current,
            &[ImportPathCandidate::new(
                vec!["app".to_owned(), "util".to_owned()],
                ImportPathPrefix::Unprefixed,
                Some("Shared".to_owned()),
                range(source_id, 42, 58),
                2,
            )],
        )
        .resolved()[0]
        .clone();
    ambiguous_imports.push(duplicate_target);
    let candidates = vec![
        candidate(source_id, 0, 60, &["Shared"]),
        candidate(source_id, 1, 70, &["Group", "extra"]),
        candidate(source_id, 2, 85, &["Recovered"]).with_recovered(),
    ];

    let resolved = NamespaceResolver::new(input).resolve(
        &current,
        &ambiguous_imports,
        import_resolution.unresolved(),
        &candidates,
    );

    assert!(resolved.resolved().is_empty());
    let failures = resolved
        .unresolved()
        .iter()
        .map(|path| {
            (
                path.spelling().to_owned(),
                path.class(),
                path.failed_segment().map(NamespacePathSegment::spelling),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        failures,
        vec![
            (
                "Shared".to_owned(),
                NamespaceFailureClass::AmbiguousImportAlias,
                Some("Shared"),
            ),
            (
                "Group.extra".to_owned(),
                NamespaceFailureClass::UnknownNamespaceSegment,
                Some("extra"),
            ),
            (
                "Recovered".to_owned(),
                NamespaceFailureClass::RecoveredSyntax,
                Some("Recovered"),
            ),
        ]
    );
    let ambiguous = &resolved.unresolved()[0];
    assert!(ambiguous.partial().unwrap().package().is_none());
    let candidate_targets = ambiguous
        .candidate_targets()
        .iter()
        .map(|target| {
            (
                target.target().package().as_str().to_owned(),
                target.target().path().as_str().to_owned(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        candidate_targets,
        vec![
            ("app".to_owned(), "util".to_owned()),
            ("dep".to_owned(), "logic".to_owned()),
        ]
    );
    assert!(resolved.unresolved()[2].recovered());
}

#[test]
fn duplicate_import_aliases_drive_ambiguous_namespace_payloads_deterministically() {
    let source_id = source_id();
    let provider = fixture_provider();
    let input = ModuleIndexInput::new(&provider);
    let current = module_id("app", "main");
    let import_resolution = ImportPathResolver::new(input).resolve(
        &current,
        &[
            ImportPathCandidate::new(
                vec!["app".to_owned(), "util".to_owned()],
                ImportPathPrefix::Unprefixed,
                Some("Shared".to_owned()),
                range(source_id, 30, 46),
                9,
            ),
            ImportPathCandidate::new(
                vec!["dep".to_owned(), "logic".to_owned()],
                ImportPathPrefix::Unprefixed,
                Some("Shared".to_owned()),
                range(source_id, 0, 16),
                3,
            ),
        ],
    );
    assert!(import_resolution.resolved().is_empty());

    let candidates = vec![
        candidate(source_id, 2, 60, &["Shared"]),
        candidate(source_id, 1, 80, &["pub", "math", "algebra", "group"]),
        candidate(source_id, 0, 110, &["util"]),
    ];

    let resolved = NamespaceResolver::new(input).resolve(
        &current,
        import_resolution.resolved(),
        import_resolution.unresolved(),
        &candidates,
    );

    let resolved_spellings = resolved
        .resolved()
        .iter()
        .map(ResolvedNamespacePath::spelling)
        .collect::<Vec<_>>();
    assert_eq!(resolved_spellings, vec!["util", "pub.math.algebra.group"]);
    let ambiguous = &resolved.unresolved()[0];
    assert_eq!(ambiguous.spelling(), "Shared");
    assert_eq!(
        ambiguous.class(),
        NamespaceFailureClass::AmbiguousImportAlias
    );
    let dependency_ordinals = ambiguous
        .import_dependencies()
        .iter()
        .map(|dependency| (dependency.ordinal(), dependency.class()))
        .collect::<Vec<_>>();
    assert_eq!(
        dependency_ordinals,
        vec![
            (3, ImportPathFailureClass::DuplicateAlias),
            (9, ImportPathFailureClass::DuplicateAlias),
        ]
    );
    let candidate_targets = ambiguous
        .candidate_targets()
        .iter()
        .map(|target| {
            (
                target.target().package().as_str().to_owned(),
                target.target().path().as_str().to_owned(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        candidate_targets,
        vec![
            ("app".to_owned(), "util".to_owned()),
            ("dep".to_owned(), "logic".to_owned()),
        ]
    );
}

#[test]
fn unresolved_import_alias_blocks_namespace_fallback_with_dependency_payload() {
    let source_id = source_id();
    let provider = fixture_provider();
    let input = ModuleIndexInput::new(&provider);
    let current = module_id("app", "main");
    let import_resolution = ImportPathResolver::new(input).resolve(
        &current,
        &[ImportPathCandidate::new(
            vec!["missing".to_owned(), "thing".to_owned()],
            ImportPathPrefix::Unprefixed,
            Some("util".to_owned()),
            range(source_id, 0, 18),
            0,
        )
        .with_alias_range(range(source_id, 14, 18))],
    );
    assert!(import_resolution.resolved().is_empty());

    let candidates = vec![candidate(source_id, 0, 25, &["util"])];
    let resolved = NamespaceResolver::new(input).resolve(
        &current,
        import_resolution.resolved(),
        import_resolution.unresolved(),
        &candidates,
    );

    assert!(resolved.resolved().is_empty());
    let unresolved = &resolved.unresolved()[0];
    assert_eq!(
        unresolved.class(),
        NamespaceFailureClass::UnresolvedImportAlias
    );
    assert_eq!(
        unresolved
            .failed_segment()
            .map(NamespacePathSegment::spelling),
        Some("util")
    );
    assert!(unresolved.candidate_targets().is_empty());
    let dependencies = unresolved.import_dependencies();
    assert_eq!(dependencies.len(), 1);
    assert_eq!(dependencies[0].alias(), "util");
    assert_eq!(
        dependencies[0].class(),
        ImportPathFailureClass::UnknownModule
    );
    assert_eq!(
        dependencies[0].alias_range(),
        Some(range(source_id, 14, 18))
    );
}

#[test]
fn stale_namespace_bindings_are_provider_errors() {
    let source_id = source_id();
    let provider = WorkspaceStubModuleIndexProvider::new(
        vec![package("app")],
        vec![namespace(NamespaceRoot::PackageName, &["ghost"], "ghost")],
        vec![workspace_module("app", "main")],
        Vec::new(),
    );
    let input = ModuleIndexInput::new(&provider);
    let current = module_id("app", "main");
    let candidates = vec![candidate(source_id, 0, 0, &["ghost", "logic"])];

    let resolved = NamespaceResolver::new(input).resolve(&current, &[], &[], &candidates);

    assert!(resolved.resolved().is_empty());
    let unresolved = &resolved.unresolved()[0];
    assert_eq!(unresolved.class(), NamespaceFailureClass::ProviderError);
    assert_eq!(
        unresolved
            .failed_segment()
            .map(NamespacePathSegment::spelling),
        Some("ghost")
    );
}

#[test]
fn stale_empty_prefix_reserved_root_bindings_report_the_root_segment() {
    let source_id = source_id();
    let provider = WorkspaceStubModuleIndexProvider::new(
        vec![package("app")],
        vec![namespace(NamespaceRoot::Std, &[], "missingstd")],
        vec![workspace_module("app", "main")],
        Vec::new(),
    );
    let input = ModuleIndexInput::new(&provider);
    let current = module_id("app", "main");
    let candidates = vec![candidate(source_id, 0, 0, &["mml", "core"])];

    let resolved = NamespaceResolver::new(input).resolve(&current, &[], &[], &candidates);

    assert!(resolved.resolved().is_empty());
    let unresolved = &resolved.unresolved()[0];
    assert_eq!(unresolved.class(), NamespaceFailureClass::ProviderError);
    assert_eq!(
        unresolved
            .failed_segment()
            .map(NamespacePathSegment::spelling),
        Some("mml")
    );
}

#[test]
fn source_variable_resolver_authenticates_and_resolves_quantified_equality() {
    let source_id = source_id();
    let module = module_id("pkg", "variables");
    let ast = source_variable_quantified_ast(source_id, "x", true);
    let symbols = SymbolEnv::new(module.clone(), SymbolEnvIndexes::default());
    let resolved = SourceVariableScopeResolver::resolve(SourceVariableScopeInput::new(
        &ast, &module, &symbols,
    ))
    .expect("well-shaped quantified source should resolve");

    assert_eq!(resolved.source_id(), source_id);
    assert_eq!(resolved.module_id(), &module);
    assert_eq!(resolved.bindings().len(), 1);
    assert_eq!(resolved.references().len(), 2);
    assert_eq!(resolved.bindings()[0].id().index(), 0);
    assert_eq!(resolved.bindings()[0].ordinal(), 0);
    assert_eq!(resolved.bindings()[0].range(), range(source_id, 4, 5));
    assert_eq!(resolved.bindings()[0].scope().path(), &[0]);
    assert_eq!(
        resolved.bindings()[0].kind(),
        SourceVariableBindingKind::Quantifier
    );
    assert_eq!(resolved.bindings()[0].spelling(), "x");
    assert_eq!(
        resolved.references()[0].binding(),
        resolved.bindings()[0].id()
    );
    assert_eq!(
        resolved.references()[1].binding(),
        resolved.bindings()[0].id()
    );
    assert_eq!(resolved.references()[0].ordinal(), 0);
    assert_eq!(resolved.references()[0].range(), range(source_id, 20, 21));
    assert_eq!(resolved.references()[0].scope().path(), &[0]);
    assert_eq!(resolved.references()[1].ordinal(), 1);
    assert_eq!(resolved.references()[1].range(), range(source_id, 24, 25));
    assert_eq!(resolved.references()[1].scope().path(), &[0]);
    assert!(matches!(
        resolved.thesis(),
        Some(SourceVariableFormula::ForAll { .. })
    ));
}

#[test]
fn source_variable_resolver_reports_semantic_errors_before_reference_walk() {
    let source_id = source_id();
    let module = module_id("pkg", "variables");
    let symbols = SymbolEnv::new(module.clone(), SymbolEnvIndexes::default());

    let unreserved = source_variable_quantified_ast(source_id, "Z", false);
    assert_eq!(
        SourceVariableScopeResolver::resolve(SourceVariableScopeInput::new(
            &unreserved,
            &module,
            &symbols,
        )),
        Err(SourceVariableScopeError::UnreservedImplicitVariable)
    );
    assert_eq!(
        SourceVariableScopeError::UnreservedImplicitVariable.detail_key(),
        Some("variables.reserve.unreserved_implicit_variable")
    );

    let recovered = source_variable_recovered_ast(source_id);
    assert_eq!(
        SourceVariableScopeResolver::resolve(SourceVariableScopeInput::new(
            &recovered, &module, &symbols,
        )),
        Err(SourceVariableScopeError::RecoveredSyntax)
    );
    assert_eq!(SourceVariableScopeError::RecoveredSyntax.detail_key(), None);
}

#[test]
fn source_variable_resolver_rejects_provenance_and_module_mismatches() {
    let (source, foreign_source) = distinct_source_ids();
    let module = module_id("pkg", "variables");
    let ast = source_variable_quantified_ast(source, "x", true);
    let symbols = SymbolEnv::new(module.clone(), SymbolEnvIndexes::default());
    let other_module = module_id("pkg", "other");
    let other_symbols = SymbolEnv::new(other_module.clone(), SymbolEnvIndexes::default());

    assert_eq!(
        SourceVariableScopeResolver::resolve(SourceVariableScopeInput::new(
            &ast,
            &other_module,
            &symbols,
        )),
        Err(SourceVariableScopeError::ModuleMismatch)
    );

    let foreign_ast = {
        let mut builder = SurfaceAstBuilder::new(source);
        let token = builder.add_token(
            SurfaceTokenKind::Identifier,
            "x",
            range(foreign_source, 0, 1),
        );
        let root = builder.add_node(SurfaceNodeKind::Root, range(source, 0, 1), vec![token]);
        builder.finish(Some(root), None)
    };
    assert_eq!(
        SourceVariableScopeResolver::resolve(SourceVariableScopeInput::new(
            &foreign_ast,
            &module,
            &symbols,
        )),
        Err(SourceVariableScopeError::SourceMismatch)
    );
    let module_mismatch_ast = source_variable_quantified_ast(source, "x", true);
    assert_eq!(
        SourceVariableScopeResolver::resolve(SourceVariableScopeInput::new(
            &module_mismatch_ast,
            &module,
            &other_symbols,
        )),
        Err(SourceVariableScopeError::ModuleMismatch)
    );
}

#[test]
fn source_variable_resolver_protects_definition_block_variable_surface() {
    let source_id = source_id();
    let module = module_id("pkg", "variables");
    let mut builder = SurfaceAstBuilder::new(source_id);
    let callee = builder.add_token(SurfaceTokenKind::Identifier, "P", range(source_id, 0, 1));
    let open = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        "(",
        range(source_id, 1, 2),
    );
    let close = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        ")",
        range(source_id, 2, 3),
    );
    let application = builder.add_node(
        SurfaceNodeKind::InlinePredicateApplication,
        range(source_id, 0, 3),
        vec![callee, open, close],
    );
    let local_segment = source_variable_typed_segment(&mut builder, source_id, 5, "l");
    let left_token = builder.add_token(SurfaceTokenKind::Identifier, "x", range(source_id, 21, 22));
    let left_reference = builder.add_node(
        SurfaceNodeKind::TermReference,
        range(source_id, 21, 22),
        vec![left_token],
    );
    let left_term = builder.add_node(
        SurfaceNodeKind::TermExpression,
        range(source_id, 21, 22),
        vec![left_reference],
    );
    let equals = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        "=",
        range(source_id, 23, 24),
    );
    let right_token =
        builder.add_token(SurfaceTokenKind::Identifier, "x", range(source_id, 25, 26));
    let right_reference = builder.add_node(
        SurfaceNodeKind::TermReference,
        range(source_id, 25, 26),
        vec![right_token],
    );
    let right_term = builder.add_node(
        SurfaceNodeKind::TermExpression,
        range(source_id, 25, 26),
        vec![right_reference],
    );
    let equality = builder.add_node(
        SurfaceNodeKind::BuiltinPredicateApplication,
        range(source_id, 21, 26),
        vec![left_term, equals, right_term],
    );
    let condition = builder.add_node(
        SurfaceNodeKind::FormulaExpression,
        range(source_id, 21, 26),
        vec![equality],
    );
    let local_let = builder.add_node(
        SurfaceNodeKind::LetStatement,
        range(source_id, 4, 27),
        vec![local_segment, condition],
    );
    let definition_block = builder.add_node(
        SurfaceNodeKind::DefinitionBlockItem,
        range(source_id, 0, 27),
        vec![application, local_let],
    );
    let item_list = builder.add_node(
        SurfaceNodeKind::ItemList,
        range(source_id, 0, 27),
        vec![definition_block],
    );
    let unit = builder.add_node(
        SurfaceNodeKind::CompilationUnit,
        range(source_id, 0, 27),
        vec![item_list],
    );
    let root = builder.add_node(SurfaceNodeKind::Root, range(source_id, 0, 27), vec![unit]);
    let ast = builder.finish(Some(root), None);
    let symbols = SymbolEnv::new(module.clone(), SymbolEnvIndexes::default());

    let resolved = SourceVariableScopeResolver::resolve(SourceVariableScopeInput::new(
        &ast, &module, &symbols,
    ))
    .expect("definition-block variable surface is outside the resolver slice");
    assert!(resolved.references().is_empty());
    assert!(resolved.statements().is_empty());
}

#[test]
fn source_variable_resolver_rejects_multi_theorem_items_fail_closed() {
    let source_id = source_id();
    let module = module_id("pkg", "variables");
    let ast = source_variable_two_theorem_take_ast(source_id);
    let symbols = SymbolEnv::new(module.clone(), SymbolEnvIndexes::default());

    assert_eq!(
        SourceVariableScopeResolver::resolve(SourceVariableScopeInput::new(
            &ast, &module, &symbols,
        )),
        Err(SourceVariableScopeError::InvalidShape)
    );
}

#[test]
fn source_variable_resolver_emits_one_receipt_per_multi_binding_statement() {
    let source_id = source_id();
    let module = module_id("pkg", "variables");
    let ast = source_variable_multi_binding_statements_ast(source_id);
    let symbols = SymbolEnv::new(module.clone(), SymbolEnvIndexes::default());

    let resolved = SourceVariableScopeResolver::resolve(SourceVariableScopeInput::new(
        &ast, &module, &symbols,
    ))
    .expect("well-shaped multi-binding statements should resolve");
    let statement_bindings = resolved
        .statements()
        .iter()
        .filter_map(|statement| match statement {
            SourceVariableStatement::Let { binding, .. }
            | SourceVariableStatement::Set { binding, .. }
            | SourceVariableStatement::Reconsider { binding, .. } => Some(
                resolved
                    .bindings()
                    .get(binding.index())
                    .expect("statement binding should be present")
                    .spelling(),
            ),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(statement_bindings, vec!["l", "m", "s", "t", "r", "q"]);
    assert_eq!(
        resolved
            .bindings()
            .iter()
            .map(|binding| (
                binding.ordinal(),
                binding.range(),
                binding.scope().path().to_vec()
            ))
            .collect::<Vec<_>>(),
        vec![
            (0, range(source_id, 8, 9), Vec::<u32>::new()),
            (1, range(source_id, 21, 22), Vec::<u32>::new()),
            (2, range(source_id, 35, 36), Vec::<u32>::new()),
            (3, range(source_id, 61, 62), Vec::<u32>::new()),
            (4, range(source_id, 71, 72), Vec::<u32>::new()),
            (5, range(source_id, 101, 102), Vec::<u32>::new()),
            (6, range(source_id, 111, 112), Vec::<u32>::new()),
        ]
    );
    assert_eq!(
        resolved
            .statements()
            .iter()
            .map(|statement| statement.range().start)
            .collect::<Vec<_>>(),
        vec![20, 20, 60, 60, 90, 90]
    );
}

#[test]
fn source_variable_resolver_reports_inline_functor_arity_mismatch() {
    let source_id = source_id();
    let module = module_id("pkg", "variables");
    let ast = source_variable_inline_functor_ast(source_id, 2);
    let symbols = SymbolEnv::new(module.clone(), SymbolEnvIndexes::default());

    assert_eq!(
        SourceVariableScopeResolver::resolve(SourceVariableScopeInput::new(
            &ast, &module, &symbols,
        )),
        Err(SourceVariableScopeError::ArityMismatch)
    );
}

#[test]
fn source_variable_resolver_reports_inline_predicate_arity_mismatch() {
    let source_id = source_id();
    let module = module_id("pkg", "variables");
    let ast = source_variable_inline_predicate_arity_ast(source_id);
    let symbols = SymbolEnv::new(module.clone(), SymbolEnvIndexes::default());

    assert_eq!(
        SourceVariableScopeResolver::resolve(SourceVariableScopeInput::new(
            &ast, &module, &symbols,
        )),
        Err(SourceVariableScopeError::ArityMismatch)
    );
}

#[test]
fn source_variable_resolver_rejects_malformed_application_shape() {
    let source_id = source_id();
    let module = module_id("pkg", "variables");
    let mut builder = SurfaceAstBuilder::new(source_id);
    let application = builder.add_node(
        SurfaceNodeKind::ApplicationTerm,
        range(source_id, 0, 1),
        Vec::new(),
    );
    let root = builder.add_node(
        SurfaceNodeKind::Root,
        range(source_id, 0, 1),
        vec![application],
    );
    let ast = builder.finish(Some(root), None);
    let symbols = SymbolEnv::new(module.clone(), SymbolEnvIndexes::default());

    assert_eq!(
        SourceVariableScopeResolver::resolve(SourceVariableScopeInput::new(
            &ast, &module, &symbols,
        )),
        Err(SourceVariableScopeError::InvalidShape)
    );
}

#[test]
fn source_variable_resolver_reports_unresolved_reference() {
    let source_id = source_id();
    let module = module_id("pkg", "variables");
    let mut builder = SurfaceAstBuilder::new(source_id);
    let token = builder.add_token(SurfaceTokenKind::Identifier, "x", range(source_id, 0, 1));
    let reference = builder.add_node(
        SurfaceNodeKind::TermReference,
        range(source_id, 0, 1),
        vec![token],
    );
    let root = builder.add_node(
        SurfaceNodeKind::Root,
        range(source_id, 0, 1),
        vec![reference],
    );
    let ast = builder.finish(Some(root), None);
    let symbols = SymbolEnv::new(module.clone(), SymbolEnvIndexes::default());

    assert_eq!(
        SourceVariableScopeResolver::resolve(SourceVariableScopeInput::new(
            &ast, &module, &symbols,
        )),
        Err(SourceVariableScopeError::UnresolvedReference)
    );
}

#[test]
fn source_variable_occurrences_bind_comprehension_mapper_and_guard() {
    let source_id = source_id();
    let module = module_id("pkg", "variables");
    let ast = source_variable_comprehension_ast(source_id, "x", "x");
    let symbols = SymbolEnv::new(module.clone(), SymbolEnvIndexes::default());

    let resolved = SourceVariableScopeResolver::resolve_occurrences(SourceVariableScopeInput::new(
        &ast, &module, &symbols,
    ))
    .expect("comprehension occurrences should resolve");
    let generator = resolved
        .bindings()
        .iter()
        .find(|binding| binding.kind() == SourceVariableBindingKind::ComprehensionGenerator)
        .expect("generator binding should be present");
    let reserve = resolved
        .bindings()
        .iter()
        .find(|binding| binding.kind() == SourceVariableBindingKind::Reserve)
        .expect("outer reservation should be present");
    assert_eq!(generator.spelling(), "x");
    assert_eq!(generator.range(), range(source_id, 30, 31));
    assert_eq!(
        resolved
            .references()
            .iter()
            .map(|reference| (reference.spelling(), reference.binding()))
            .collect::<Vec<_>>(),
        vec![
            ("x", generator.id()),
            ("x", generator.id()),
            ("x", generator.id()),
            ("x", reserve.id()),
        ]
    );
    assert!(resolved.thesis().is_none());
    assert!(resolved.statements().is_empty());
}

#[test]
fn source_variable_occurrences_do_not_capture_comprehension_generators_outside() {
    let source_id = source_id();
    let module = module_id("pkg", "variables");
    let ast = source_variable_comprehension_ast(source_id, "x", "x");
    let symbols = SymbolEnv::new(module.clone(), SymbolEnvIndexes::default());

    let resolved = SourceVariableScopeResolver::resolve_occurrences(SourceVariableScopeInput::new(
        &ast, &module, &symbols,
    ))
    .expect("outer reservation should resolve outside the comprehension");
    let reserve = resolved
        .bindings()
        .iter()
        .find(|binding| binding.kind() == SourceVariableBindingKind::Reserve)
        .expect("outer reservation should be present");
    let generator = resolved
        .bindings()
        .iter()
        .find(|binding| binding.kind() == SourceVariableBindingKind::ComprehensionGenerator)
        .expect("generator binding should be present");
    assert_eq!(
        resolved
            .references()
            .iter()
            .map(|reference| reference.binding())
            .collect::<Vec<_>>(),
        vec![generator.id(), generator.id(), generator.id(), reserve.id()]
    );
}

#[test]
fn source_variable_occurrences_report_only_unbound_mapper_references() {
    let source_id = source_id();
    let module = module_id("pkg", "variables");
    let ast = source_variable_comprehension_ast(source_id, "missing", "x");
    let symbols = SymbolEnv::new(module.clone(), SymbolEnvIndexes::default());

    assert_eq!(
        SourceVariableScopeResolver::resolve_occurrences(SourceVariableScopeInput::new(
            &ast, &module, &symbols,
        )),
        Err(SourceVariableScopeError::UnboundComprehensionMapper)
    );
    assert_eq!(
        SourceVariableScopeError::UnboundComprehensionMapper.detail_key(),
        Some("terms.comprehension.unbound_mapper_variable")
    );
    assert_eq!(
        SourceVariableScopeResolver::resolve(SourceVariableScopeInput::new(
            &ast, &module, &symbols,
        )),
        Err(SourceVariableScopeError::UnresolvedReference)
    );
}

#[test]
fn source_variable_resolver_authenticates_inline_functor_captures() {
    let source_id = source_id();
    let module = module_id("pkg", "variables");
    let ast = source_variable_inline_functor_ast(source_id, 1);
    let symbols = SymbolEnv::new(module.clone(), SymbolEnvIndexes::default());

    let resolved = SourceVariableScopeResolver::resolve(SourceVariableScopeInput::new(
        &ast, &module, &symbols,
    ))
    .expect("well-shaped inline functor should resolve");
    let functor = resolved
        .bindings()
        .iter()
        .find(|binding| binding.kind() == SourceVariableBindingKind::InlineFunctor)
        .expect("inline functor binding should be present");
    let reserve = resolved
        .bindings()
        .iter()
        .find(|binding| binding.kind() == SourceVariableBindingKind::Reserve)
        .expect("outer reserve binding should be present");
    assert_eq!(functor.arity(), Some(1));
    assert_eq!(reserve.id().index(), 0);
    assert_eq!(functor.captures(), &[reserve.id()]);
}

#[test]
fn source_variable_resolver_accepts_parser_style_root_token_overlay() {
    let source_id = source_id();
    let module = module_id("pkg", "variables");
    let ast = source_variable_root_token_overlay_ast(source_id);
    let symbols = SymbolEnv::new(module.clone(), SymbolEnvIndexes::default());
    let resolved = SourceVariableScopeResolver::resolve(SourceVariableScopeInput::new(
        &ast, &module, &symbols,
    ))
    .expect("parser-style root token overlay should be metadata only");
    assert_eq!(resolved.bindings().len(), 1);
    assert_eq!(resolved.bindings()[0].spelling(), "x");
    assert_eq!(resolved.bindings()[0].ordinal(), 0);
    assert_eq!(resolved.bindings()[0].range(), range(source_id, 8, 9));
    assert!(resolved.bindings()[0].scope().path().is_empty());
}

#[test]
#[should_panic(expected = "cannot be shared by multiple non-root parents")]
fn source_variable_surface_builder_rejects_true_non_root_sharing() {
    let source_id = source_id();
    let mut builder = SurfaceAstBuilder::new(source_id);
    let token = builder.add_token(SurfaceTokenKind::Identifier, "x", range(source_id, 0, 1));
    let left = builder.add_node(
        SurfaceNodeKind::TermExpression,
        range(source_id, 0, 1),
        vec![token],
    );
    let right = builder.add_node(
        SurfaceNodeKind::TermReference,
        range(source_id, 0, 1),
        vec![token],
    );
    let root = builder.add_node(
        SurfaceNodeKind::Root,
        range(source_id, 0, 1),
        vec![left, right],
    );
    let _ = builder.finish(Some(root), None);
}

fn distinct_source_ids() -> (SourceId, SourceId) {
    let snapshot_id = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        "05".repeat(Hash::BYTE_LEN)
    ))
    .unwrap();
    let allocator = InMemorySessionIdAllocator::new();
    (
        allocator.next_source_id(snapshot_id).unwrap(),
        allocator.next_source_id(snapshot_id).unwrap(),
    )
}

fn source_variable_comprehension_ast(
    source_id: SourceId,
    mapper_spelling: &str,
    generator_spelling: &str,
) -> SurfaceAst {
    let mut builder = SurfaceAstBuilder::new(source_id);
    let reserve_keyword = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "reserve",
        range(source_id, 0, 7),
    );
    let reserve_binder =
        builder.add_token(SurfaceTokenKind::Identifier, "x", range(source_id, 8, 9));
    let reserve_be = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "be",
        range(source_id, 10, 12),
    );
    let reserve_object = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "object",
        range(source_id, 13, 19),
    );
    let reserve_head = builder.add_node(
        SurfaceNodeKind::TypeHead,
        range(source_id, 13, 19),
        vec![reserve_object],
    );
    let reserve_type = builder.add_node(
        SurfaceNodeKind::TypeExpression,
        range(source_id, 13, 19),
        vec![reserve_head],
    );
    let reserve_segment = builder.add_node(
        SurfaceNodeKind::ReserveSegment,
        range(source_id, 8, 19),
        vec![reserve_binder, reserve_be, reserve_type],
    );
    let reserve_item = builder.add_node(
        SurfaceNodeKind::ReserveItem,
        range(source_id, 0, 19),
        vec![reserve_keyword, reserve_segment],
    );

    let mapper_token = builder.add_token(
        SurfaceTokenKind::Identifier,
        mapper_spelling,
        range(source_id, 22, 22 + mapper_spelling.len()),
    );
    let mapper_reference = builder.add_node(
        SurfaceNodeKind::TermReference,
        range(source_id, 22, 22 + mapper_spelling.len()),
        vec![mapper_token],
    );
    let mapper = builder.add_node(
        SurfaceNodeKind::TermExpression,
        range(source_id, 22, 22 + mapper_spelling.len()),
        vec![mapper_reference],
    );
    let where_keyword = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "where",
        range(source_id, 24, 29),
    );
    let generator_token = builder.add_token(
        SurfaceTokenKind::Identifier,
        generator_spelling,
        range(source_id, 30, 30 + generator_spelling.len()),
    );
    let generator_is = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "is",
        range(source_id, 32, 34),
    );
    let generator_type_head = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "object",
        range(source_id, 35, 41),
    );
    let generator_head = builder.add_node(
        SurfaceNodeKind::TypeHead,
        range(source_id, 35, 41),
        vec![generator_type_head],
    );
    let generator_type = builder.add_node(
        SurfaceNodeKind::TypeExpression,
        range(source_id, 35, 41),
        vec![generator_head],
    );
    let generator_segment = builder.add_node(
        SurfaceNodeKind::ComprehensionVariableSegment,
        range(source_id, 30, 41),
        vec![generator_token, generator_is, generator_type],
    );
    let guard_left_token = builder.add_token(
        SurfaceTokenKind::Identifier,
        generator_spelling,
        range(source_id, 50, 50 + generator_spelling.len()),
    );
    let guard_left_reference = builder.add_node(
        SurfaceNodeKind::TermReference,
        range(source_id, 50, 50 + generator_spelling.len()),
        vec![guard_left_token],
    );
    let guard_left = builder.add_node(
        SurfaceNodeKind::TermExpression,
        range(source_id, 50, 50 + generator_spelling.len()),
        vec![guard_left_reference],
    );
    let equals = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        "=",
        range(source_id, 52, 53),
    );
    let guard_right_token = builder.add_token(
        SurfaceTokenKind::Identifier,
        generator_spelling,
        range(source_id, 54, 54 + generator_spelling.len()),
    );
    let guard_right_reference = builder.add_node(
        SurfaceNodeKind::TermReference,
        range(source_id, 54, 54 + generator_spelling.len()),
        vec![guard_right_token],
    );
    let guard_right = builder.add_node(
        SurfaceNodeKind::TermExpression,
        range(source_id, 54, 54 + generator_spelling.len()),
        vec![guard_right_reference],
    );
    let guard = builder.add_node(
        SurfaceNodeKind::BuiltinPredicateApplication,
        range(source_id, 50, 54 + generator_spelling.len()),
        vec![guard_left, equals, guard_right],
    );
    let condition = builder.add_node(
        SurfaceNodeKind::FormulaExpression,
        range(source_id, 50, 54 + generator_spelling.len()),
        vec![guard],
    );
    let open = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        "{",
        range(source_id, 20, 21),
    );
    let colon = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        ":",
        range(source_id, 42, 43),
    );
    let close = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        "}",
        range(source_id, 60, 61),
    );
    let comprehension = builder.add_node(
        SurfaceNodeKind::SetComprehension,
        range(source_id, 20, 61),
        vec![
            open,
            mapper,
            where_keyword,
            generator_segment,
            colon,
            condition,
            close,
        ],
    );
    let outside_token =
        builder.add_token(SurfaceTokenKind::Identifier, "x", range(source_id, 70, 71));
    let outside_reference = builder.add_node(
        SurfaceNodeKind::TermReference,
        range(source_id, 70, 71),
        vec![outside_token],
    );
    let outside = builder.add_node(
        SurfaceNodeKind::TermExpression,
        range(source_id, 70, 71),
        vec![outside_reference],
    );
    let root = builder.add_node(
        SurfaceNodeKind::Root,
        range(source_id, 0, 71),
        vec![reserve_item, comprehension, outside],
    );
    builder.finish(Some(root), None)
}

fn source_variable_quantified_ast(source_id: SourceId, spelling: &str, typed: bool) -> SurfaceAst {
    let mut builder = SurfaceAstBuilder::new(source_id);
    let for_keyword = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "for",
        range(source_id, 0, 3),
    );
    let binder = builder.add_token(
        SurfaceTokenKind::Identifier,
        spelling,
        range(source_id, 4, 4 + spelling.len()),
    );
    let (segment_end, segment) = if typed {
        let being = builder.add_token(
            SurfaceTokenKind::ReservedWord,
            "being",
            range(source_id, 5 + spelling.len(), 10 + spelling.len()),
        );
        let object = builder.add_token(
            SurfaceTokenKind::ReservedWord,
            "object",
            range(source_id, 11 + spelling.len(), 17 + spelling.len()),
        );
        let head = builder.add_node(
            SurfaceNodeKind::TypeHead,
            range(source_id, 11 + spelling.len(), 17 + spelling.len()),
            vec![object],
        );
        let type_expression = builder.add_node(
            SurfaceNodeKind::TypeExpression,
            range(source_id, 11 + spelling.len(), 17 + spelling.len()),
            vec![head],
        );
        let end = 17 + spelling.len();
        (
            end,
            builder.add_node(
                SurfaceNodeKind::QuantifierVariableSegment,
                range(source_id, 4, end),
                vec![binder, being, type_expression],
            ),
        )
    } else {
        (
            4 + spelling.len(),
            builder.add_node(
                SurfaceNodeKind::QuantifierVariableSegment,
                range(source_id, 4, 4 + spelling.len()),
                vec![binder],
            ),
        )
    };

    let left_token = builder.add_token(
        SurfaceTokenKind::Identifier,
        spelling,
        range(source_id, segment_end + 2, segment_end + 2 + spelling.len()),
    );
    let left_reference = builder.add_node(
        SurfaceNodeKind::TermReference,
        range(source_id, segment_end + 2, segment_end + 2 + spelling.len()),
        vec![left_token],
    );
    let left_term = builder.add_node(
        SurfaceNodeKind::TermExpression,
        range(source_id, segment_end + 2, segment_end + 2 + spelling.len()),
        vec![left_reference],
    );
    let equals = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        "=",
        range(
            source_id,
            segment_end + 3 + spelling.len(),
            segment_end + 4 + spelling.len(),
        ),
    );
    let right_start = segment_end + 5 + spelling.len();
    let right_token = builder.add_token(
        SurfaceTokenKind::Identifier,
        spelling,
        range(source_id, right_start, right_start + spelling.len()),
    );
    let right_reference = builder.add_node(
        SurfaceNodeKind::TermReference,
        range(source_id, right_start, right_start + spelling.len()),
        vec![right_token],
    );
    let right_term = builder.add_node(
        SurfaceNodeKind::TermExpression,
        range(source_id, right_start, right_start + spelling.len()),
        vec![right_reference],
    );
    let formula_start = segment_end + 2;
    let formula_end = right_start + spelling.len();
    let equality = builder.add_node(
        SurfaceNodeKind::BuiltinPredicateApplication,
        range(source_id, formula_start, formula_end),
        vec![left_term, equals, right_term],
    );
    let body = builder.add_node(
        SurfaceNodeKind::FormulaExpression,
        range(source_id, formula_start, formula_end),
        vec![equality],
    );
    let holds = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "holds",
        range(source_id, segment_end + 1, segment_end + 6),
    );
    let quantified = builder.add_node(
        SurfaceNodeKind::QuantifiedFormula(SurfaceQuantifierKind::Universal),
        range(source_id, 0, formula_end),
        vec![for_keyword, segment, holds, body],
    );
    let theorem = builder.add_node(
        SurfaceNodeKind::TheoremItem,
        range(source_id, 0, formula_end),
        vec![quantified],
    );
    let root = builder.add_node(
        SurfaceNodeKind::Root,
        range(source_id, 0, formula_end),
        vec![theorem],
    );
    builder.finish(Some(root), None)
}

fn source_variable_two_theorem_take_ast(source_id: SourceId) -> SurfaceAst {
    let mut builder = SurfaceAstBuilder::new(source_id);
    let reserve = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "reserve",
        range(source_id, 0, 7),
    );
    let reserved_x = builder.add_token(SurfaceTokenKind::Identifier, "x", range(source_id, 8, 9));
    let reserve_be = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "be",
        range(source_id, 10, 12),
    );
    let reserve_object = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "object",
        range(source_id, 13, 19),
    );
    let reserve_head = builder.add_node(
        SurfaceNodeKind::TypeHead,
        range(source_id, 13, 19),
        vec![reserve_object],
    );
    let reserve_type = builder.add_node(
        SurfaceNodeKind::TypeExpression,
        range(source_id, 13, 19),
        vec![reserve_head],
    );
    let reserve_segment = builder.add_node(
        SurfaceNodeKind::ReserveSegment,
        range(source_id, 8, 19),
        vec![reserved_x, reserve_be, reserve_type],
    );
    let reserve_item = builder.add_node(
        SurfaceNodeKind::ReserveItem,
        range(source_id, 0, 19),
        vec![reserve, reserve_segment],
    );

    let first_theorem = source_variable_typed_quantified_theorem(
        &mut builder,
        source_id,
        20,
        SurfaceQuantifierKind::Existential,
        "ex",
        "y",
        "st",
    );
    let second_theorem = source_variable_typed_quantified_theorem(
        &mut builder,
        source_id,
        100,
        SurfaceQuantifierKind::Universal,
        "for",
        "z",
        "holds",
    );
    let proof_start = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "proof",
        range(source_id, 131, 136),
    );
    let take_keyword = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "take",
        range(source_id, 137, 141),
    );
    let witness_token = builder.add_token(
        SurfaceTokenKind::Identifier,
        "x",
        range(source_id, 142, 143),
    );
    let witness_reference = builder.add_node(
        SurfaceNodeKind::TermReference,
        range(source_id, 142, 143),
        vec![witness_token],
    );
    let witness_term = builder.add_node(
        SurfaceNodeKind::TermExpression,
        range(source_id, 142, 143),
        vec![witness_reference],
    );
    let witness = builder.add_node(
        SurfaceNodeKind::Witness,
        range(source_id, 142, 143),
        vec![witness_term],
    );
    let semicolon = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        ";",
        range(source_id, 144, 145),
    );
    let take = builder.add_node(
        SurfaceNodeKind::TakeStatement,
        range(source_id, 137, 145),
        vec![take_keyword, witness, semicolon],
    );
    let proof_end = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "end",
        range(source_id, 146, 149),
    );
    let proof = builder.add_node(
        SurfaceNodeKind::ProofBlock,
        range(source_id, 131, 149),
        vec![proof_start, take, proof_end],
    );
    let second_theorem = builder.add_node(
        SurfaceNodeKind::TheoremItem,
        range(source_id, 100, 149),
        vec![second_theorem, proof],
    );

    let item_list = builder.add_node(
        SurfaceNodeKind::ItemList,
        range(source_id, 0, 149),
        vec![reserve_item, first_theorem, second_theorem],
    );
    let unit = builder.add_node(
        SurfaceNodeKind::CompilationUnit,
        range(source_id, 0, 149),
        vec![item_list],
    );
    let root = builder.add_node(SurfaceNodeKind::Root, range(source_id, 0, 149), vec![unit]);
    builder.finish(Some(root), None)
}

fn source_variable_multi_binding_statements_ast(source_id: SourceId) -> SurfaceAst {
    let mut builder = SurfaceAstBuilder::new(source_id);
    let reserve_keyword = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "reserve",
        range(source_id, 0, 7),
    );
    let reserve_binder =
        builder.add_token(SurfaceTokenKind::Identifier, "x", range(source_id, 8, 9));
    let reserve_be = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "be",
        range(source_id, 10, 12),
    );
    let reserve_object_token = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "object",
        range(source_id, 13, 19),
    );
    let reserve_head = builder.add_node(
        SurfaceNodeKind::TypeHead,
        range(source_id, 13, 19),
        vec![reserve_object_token],
    );
    let reserve_type = builder.add_node(
        SurfaceNodeKind::TypeExpression,
        range(source_id, 13, 19),
        vec![reserve_head],
    );
    let reserve_segment = builder.add_node(
        SurfaceNodeKind::ReserveSegment,
        range(source_id, 8, 19),
        vec![reserve_binder, reserve_be, reserve_type],
    );
    let reserve_item = builder.add_node(
        SurfaceNodeKind::ReserveItem,
        range(source_id, 0, 19),
        vec![reserve_keyword, reserve_segment],
    );

    let let_segment_l = source_variable_typed_segment(&mut builder, source_id, 21, "l");
    let let_segment_m = source_variable_typed_segment(&mut builder, source_id, 35, "m");
    let let_statement = builder.add_node(
        SurfaceNodeKind::LetStatement,
        range(source_id, 20, 49),
        vec![let_segment_l, let_segment_m],
    );

    let set_s =
        source_variable_equating(&mut builder, source_id, 61, "s", SurfaceNodeKind::Equating);
    let set_t =
        source_variable_equating(&mut builder, source_id, 71, "t", SurfaceNodeKind::Equating);
    let set_statement = builder.add_node(
        SurfaceNodeKind::SetStatement,
        range(source_id, 60, 80),
        vec![set_s, set_t],
    );

    let reconsider_target = source_variable_type_expression(&mut builder, source_id, 92);
    let reconsider_r = source_variable_equating(
        &mut builder,
        source_id,
        101,
        "r",
        SurfaceNodeKind::ReconsiderItem,
    );
    let reconsider_q = source_variable_equating(
        &mut builder,
        source_id,
        111,
        "q",
        SurfaceNodeKind::ReconsiderItem,
    );
    let reconsider_statement = builder.add_node(
        SurfaceNodeKind::ReconsiderStatement,
        range(source_id, 90, 120),
        vec![reconsider_target, reconsider_r, reconsider_q],
    );

    let item_list = builder.add_node(
        SurfaceNodeKind::ItemList,
        range(source_id, 0, 120),
        vec![
            reserve_item,
            let_statement,
            set_statement,
            reconsider_statement,
        ],
    );
    let unit = builder.add_node(
        SurfaceNodeKind::CompilationUnit,
        range(source_id, 0, 120),
        vec![item_list],
    );
    let root = builder.add_node(SurfaceNodeKind::Root, range(source_id, 0, 120), vec![unit]);
    builder.finish(Some(root), None)
}

fn source_variable_inline_functor_ast(source_id: SourceId, argument_count: usize) -> SurfaceAst {
    let mut builder = SurfaceAstBuilder::new(source_id);
    let reserve_keyword = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "reserve",
        range(source_id, 0, 7),
    );
    let reserve_binder =
        builder.add_token(SurfaceTokenKind::Identifier, "x", range(source_id, 8, 9));
    let reserve_be = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "be",
        range(source_id, 10, 12),
    );
    let reserve_type = source_variable_type_expression(&mut builder, source_id, 13);
    let reserve_segment = builder.add_node(
        SurfaceNodeKind::ReserveSegment,
        range(source_id, 8, 19),
        vec![reserve_binder, reserve_be, reserve_type],
    );
    let reserve_item = builder.add_node(
        SurfaceNodeKind::ReserveItem,
        range(source_id, 0, 19),
        vec![reserve_keyword, reserve_segment],
    );

    let deffunc = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "deffunc",
        range(source_id, 20, 27),
    );
    let functor_name =
        builder.add_token(SurfaceTokenKind::Identifier, "F", range(source_id, 28, 29));
    let formal_name =
        builder.add_token(SurfaceTokenKind::Identifier, "a", range(source_id, 31, 32));
    let formal_being = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "being",
        range(source_id, 33, 38),
    );
    let formal_type = source_variable_type_expression(&mut builder, source_id, 39);
    let formal = builder.add_node(
        SurfaceNodeKind::TypedParameter,
        range(source_id, 31, 45),
        vec![formal_name, formal_being, formal_type],
    );
    let definition_open = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        "(",
        range(source_id, 29, 30),
    );
    let result_type = source_variable_type_expression(&mut builder, source_id, 46);
    let body_token = builder.add_token(SurfaceTokenKind::Identifier, "x", range(source_id, 53, 54));
    let body_reference = builder.add_node(
        SurfaceNodeKind::TermReference,
        range(source_id, 53, 54),
        vec![body_token],
    );
    let body_term = builder.add_node(
        SurfaceNodeKind::TermExpression,
        range(source_id, 53, 54),
        vec![body_reference],
    );
    let definiens = builder.add_node(
        SurfaceNodeKind::TermDefiniens,
        range(source_id, 53, 54),
        vec![body_term],
    );
    let definition = builder.add_node(
        SurfaceNodeKind::InlineFunctorDefinition,
        range(source_id, 20, 55),
        vec![
            deffunc,
            functor_name,
            definition_open,
            formal,
            result_type,
            definiens,
        ],
    );

    let application_open = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        "(",
        range(source_id, 60, 61),
    );
    let application_name =
        builder.add_token(SurfaceTokenKind::Identifier, "F", range(source_id, 61, 62));
    let application_callee = builder.add_node(
        SurfaceNodeKind::TermReference,
        range(source_id, 61, 62),
        vec![application_name],
    );
    let mut application_children = vec![application_open, application_callee];
    for index in 0..argument_count {
        if index > 0 {
            let comma_start = 62 + (index * 3) - 1;
            let comma = builder.add_token(
                SurfaceTokenKind::ReservedSymbol,
                ",",
                range(source_id, comma_start, comma_start + 1),
            );
            application_children.push(comma);
        }
        let argument_start = 63 + (index * 3);
        let argument_token = builder.add_token(
            SurfaceTokenKind::Identifier,
            "x",
            range(source_id, argument_start, argument_start + 1),
        );
        let argument_reference = builder.add_node(
            SurfaceNodeKind::TermReference,
            range(source_id, argument_start, argument_start + 1),
            vec![argument_token],
        );
        let argument = builder.add_node(
            SurfaceNodeKind::TermExpression,
            range(source_id, argument_start, argument_start + 1),
            vec![argument_reference],
        );
        application_children.push(argument);
    }
    let close_start = 63 + (argument_count * 3);
    let application_close = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        ")",
        range(source_id, close_start, close_start + 1),
    );
    application_children.push(application_close);
    let application = builder.add_node(
        SurfaceNodeKind::ApplicationTerm,
        range(source_id, 60, close_start + 1),
        application_children,
    );

    let item_list = builder.add_node(
        SurfaceNodeKind::ItemList,
        range(source_id, 0, close_start + 1),
        vec![reserve_item, definition, application],
    );
    let unit = builder.add_node(
        SurfaceNodeKind::CompilationUnit,
        range(source_id, 0, close_start + 1),
        vec![item_list],
    );
    let root = builder.add_node(
        SurfaceNodeKind::Root,
        range(source_id, 0, close_start + 1),
        vec![unit],
    );
    builder.finish(Some(root), None)
}

fn source_variable_inline_predicate_arity_ast(source_id: SourceId) -> SurfaceAst {
    let mut builder = SurfaceAstBuilder::new(source_id);
    let defpred = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "defpred",
        range(source_id, 0, 7),
    );
    let predicate_name =
        builder.add_token(SurfaceTokenKind::Identifier, "P", range(source_id, 8, 9));
    let definition = builder.add_node(
        SurfaceNodeKind::InlinePredicateDefinition,
        range(source_id, 0, 10),
        vec![defpred, predicate_name],
    );

    let application_name =
        builder.add_token(SurfaceTokenKind::Identifier, "P", range(source_id, 20, 21));
    let application_open = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        "(",
        range(source_id, 21, 22),
    );
    let argument_token =
        builder.add_token(SurfaceTokenKind::Identifier, "x", range(source_id, 23, 24));
    let argument_reference = builder.add_node(
        SurfaceNodeKind::TermReference,
        range(source_id, 23, 24),
        vec![argument_token],
    );
    let argument = builder.add_node(
        SurfaceNodeKind::TermExpression,
        range(source_id, 23, 24),
        vec![argument_reference],
    );
    let application_close = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        ")",
        range(source_id, 24, 25),
    );
    let application = builder.add_node(
        SurfaceNodeKind::InlinePredicateApplication,
        range(source_id, 20, 25),
        vec![
            application_name,
            application_open,
            argument,
            application_close,
        ],
    );
    let item_list = builder.add_node(
        SurfaceNodeKind::ItemList,
        range(source_id, 0, 25),
        vec![definition, application],
    );
    let unit = builder.add_node(
        SurfaceNodeKind::CompilationUnit,
        range(source_id, 0, 25),
        vec![item_list],
    );
    let root = builder.add_node(SurfaceNodeKind::Root, range(source_id, 0, 25), vec![unit]);
    builder.finish(Some(root), None)
}

fn source_variable_root_token_overlay_ast(source_id: SourceId) -> SurfaceAst {
    let mut builder = SurfaceAstBuilder::new(source_id);
    let reserve_keyword = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "reserve",
        range(source_id, 0, 7),
    );
    let reserve_binder =
        builder.add_token(SurfaceTokenKind::Identifier, "x", range(source_id, 8, 9));
    let reserve_be = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "be",
        range(source_id, 10, 12),
    );
    let reserve_type = source_variable_type_expression(&mut builder, source_id, 13);
    let reserve_segment = builder.add_node(
        SurfaceNodeKind::ReserveSegment,
        range(source_id, 8, 19),
        vec![reserve_binder, reserve_be, reserve_type],
    );
    let reserve_item = builder.add_node(
        SurfaceNodeKind::ReserveItem,
        range(source_id, 0, 19),
        vec![reserve_keyword, reserve_segment],
    );
    let item_list = builder.add_node(
        SurfaceNodeKind::ItemList,
        range(source_id, 0, 19),
        vec![reserve_item],
    );
    let unit = builder.add_node(
        SurfaceNodeKind::CompilationUnit,
        range(source_id, 0, 19),
        vec![item_list],
    );
    let mut root_children = vec![unit];
    root_children.extend(builder.token_node_ids().iter().copied());
    let root = builder.add_node(
        SurfaceNodeKind::Root,
        range(source_id, 0, 19),
        root_children,
    );
    builder.finish(Some(root), None)
}

fn source_variable_typed_segment(
    builder: &mut SurfaceAstBuilder,
    source_id: SourceId,
    start: usize,
    spelling: &str,
) -> mizar_syntax::SurfaceBuilderNodeId {
    let binder_end = start + spelling.len();
    let being_start = binder_end + 1;
    let being_end = being_start + 5;
    let object_start = being_end + 1;
    let object_end = object_start + 6;
    let binder = builder.add_token(
        SurfaceTokenKind::Identifier,
        spelling,
        range(source_id, start, binder_end),
    );
    let being = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "being",
        range(source_id, being_start, being_end),
    );
    let object = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "object",
        range(source_id, object_start, object_end),
    );
    let head = builder.add_node(
        SurfaceNodeKind::TypeHead,
        range(source_id, object_start, object_end),
        vec![object],
    );
    let type_expression = builder.add_node(
        SurfaceNodeKind::TypeExpression,
        range(source_id, object_start, object_end),
        vec![head],
    );
    builder.add_node(
        SurfaceNodeKind::QualifiedVariableSegment,
        range(source_id, start, object_end),
        vec![binder, being, type_expression],
    )
}

fn source_variable_type_expression(
    builder: &mut SurfaceAstBuilder,
    source_id: SourceId,
    start: usize,
) -> mizar_syntax::SurfaceBuilderNodeId {
    let object = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "object",
        range(source_id, start, start + 6),
    );
    let head = builder.add_node(
        SurfaceNodeKind::TypeHead,
        range(source_id, start, start + 6),
        vec![object],
    );
    builder.add_node(
        SurfaceNodeKind::TypeExpression,
        range(source_id, start, start + 6),
        vec![head],
    )
}

fn source_variable_equating(
    builder: &mut SurfaceAstBuilder,
    source_id: SourceId,
    start: usize,
    spelling: &str,
    kind: SurfaceNodeKind,
) -> mizar_syntax::SurfaceBuilderNodeId {
    let binder_end = start + spelling.len();
    let equals_start = binder_end + 1;
    let value_start = equals_start + 2;
    let value_end = value_start + 1;
    let binder = builder.add_token(
        SurfaceTokenKind::Identifier,
        spelling,
        range(source_id, start, binder_end),
    );
    let equals = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        "=",
        range(source_id, equals_start, equals_start + 1),
    );
    let value_token = builder.add_token(
        SurfaceTokenKind::Identifier,
        "x",
        range(source_id, value_start, value_end),
    );
    let value_reference = builder.add_node(
        SurfaceNodeKind::TermReference,
        range(source_id, value_start, value_end),
        vec![value_token],
    );
    let value = builder.add_node(
        SurfaceNodeKind::TermExpression,
        range(source_id, value_start, value_end),
        vec![value_reference],
    );
    builder.add_node(
        kind,
        range(source_id, start, value_end),
        vec![binder, equals, value],
    )
}

fn source_variable_typed_quantified_theorem(
    builder: &mut SurfaceAstBuilder,
    source_id: SourceId,
    start: usize,
    quantifier: SurfaceQuantifierKind,
    keyword_text: &str,
    spelling: &str,
    tail_text: &str,
) -> mizar_syntax::SurfaceBuilderNodeId {
    let keyword_end = start + keyword_text.len();
    let binder_start = keyword_end + 1;
    let binder_end = binder_start + spelling.len();
    let being_start = binder_end + 1;
    let being_end = being_start + 5;
    let object_start = being_end + 1;
    let object_end = object_start + 6;
    let segment_end = object_end;
    let tail_start = segment_end + 1;
    let tail_end = tail_start + tail_text.len();
    let left_start = tail_end + 1;
    let left_end = left_start + spelling.len();
    let equals_start = left_end + 1;
    let equals_end = equals_start + 1;
    let right_start = equals_end + 1;
    let right_end = right_start + spelling.len();

    let keyword = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        keyword_text,
        range(source_id, start, keyword_end),
    );
    let binder = builder.add_token(
        SurfaceTokenKind::Identifier,
        spelling,
        range(source_id, binder_start, binder_end),
    );
    let being = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "being",
        range(source_id, being_start, being_end),
    );
    let object = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "object",
        range(source_id, object_start, object_end),
    );
    let type_head = builder.add_node(
        SurfaceNodeKind::TypeHead,
        range(source_id, object_start, object_end),
        vec![object],
    );
    let type_expression = builder.add_node(
        SurfaceNodeKind::TypeExpression,
        range(source_id, object_start, object_end),
        vec![type_head],
    );
    let segment = builder.add_node(
        SurfaceNodeKind::QuantifierVariableSegment,
        range(source_id, binder_start, segment_end),
        vec![binder, being, type_expression],
    );
    let tail = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        tail_text,
        range(source_id, tail_start, tail_end),
    );
    let left_token = builder.add_token(
        SurfaceTokenKind::Identifier,
        spelling,
        range(source_id, left_start, left_end),
    );
    let left_reference = builder.add_node(
        SurfaceNodeKind::TermReference,
        range(source_id, left_start, left_end),
        vec![left_token],
    );
    let left_term = builder.add_node(
        SurfaceNodeKind::TermExpression,
        range(source_id, left_start, left_end),
        vec![left_reference],
    );
    let equals = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        "=",
        range(source_id, equals_start, equals_end),
    );
    let right_token = builder.add_token(
        SurfaceTokenKind::Identifier,
        spelling,
        range(source_id, right_start, right_end),
    );
    let right_reference = builder.add_node(
        SurfaceNodeKind::TermReference,
        range(source_id, right_start, right_end),
        vec![right_token],
    );
    let right_term = builder.add_node(
        SurfaceNodeKind::TermExpression,
        range(source_id, right_start, right_end),
        vec![right_reference],
    );
    let equality = builder.add_node(
        SurfaceNodeKind::BuiltinPredicateApplication,
        range(source_id, left_start, right_end),
        vec![left_term, equals, right_term],
    );
    let body = builder.add_node(
        SurfaceNodeKind::FormulaExpression,
        range(source_id, left_start, right_end),
        vec![equality],
    );
    let quantified = builder.add_node(
        SurfaceNodeKind::QuantifiedFormula(quantifier),
        range(source_id, start, right_end),
        vec![keyword, segment, tail, body],
    );
    builder.add_node(
        SurfaceNodeKind::TheoremItem,
        range(source_id, start, right_end),
        vec![quantified],
    )
}

fn source_variable_recovered_ast(source_id: SourceId) -> SurfaceAst {
    let mut builder = SurfaceAstBuilder::new(source_id);
    let recovered =
        builder.add_recovered_token(SurfaceTokenKind::Identifier, "x", range(source_id, 0, 1));
    let root = builder.add_node(
        SurfaceNodeKind::Root,
        range(source_id, 0, 1),
        vec![recovered],
    );
    builder.finish(Some(root), None)
}

fn name_candidate(
    source_id: SourceId,
    module: ModuleId,
    ordinal: usize,
    start: usize,
    spelling: &str,
) -> NameReferenceCandidate {
    let (site, origin) = reference_site(source_id, module, start, spelling, ordinal);
    NameReferenceCandidate::unqualified(site, origin, ordinal)
}

fn qualified_name_candidate(
    source_id: SourceId,
    module: ModuleId,
    ordinal: usize,
    start: usize,
    spelling: &str,
    target: ModuleId,
    namespace: NamespacePath,
) -> NameReferenceCandidate {
    let (site, origin) = reference_site(source_id, module, start, spelling, ordinal);
    NameReferenceCandidate::qualified(site, origin, ordinal, target, namespace)
}

fn failed_namespace_candidate(
    source_id: SourceId,
    module: ModuleId,
    ordinal: usize,
    start: usize,
    spelling: &str,
) -> NameReferenceCandidate {
    let (site, origin) = reference_site(source_id, module, start, spelling, ordinal);
    NameReferenceCandidate::failed_namespace(site, origin, ordinal)
}

fn recovered_name_candidate(
    source_id: SourceId,
    module: ModuleId,
    ordinal: usize,
    start: usize,
    spelling: &str,
) -> NameReferenceCandidate {
    let (site, origin) = reference_site(source_id, module, start, spelling, ordinal);
    NameReferenceCandidate::unqualified(site, origin.recovered(), ordinal)
}

fn empty_name_candidate(
    source_id: SourceId,
    module: ModuleId,
    ordinal: usize,
    start: usize,
) -> NameReferenceCandidate {
    name_candidate(source_id, module, ordinal, start, "")
}

fn reference_site(
    source_id: SourceId,
    module: ModuleId,
    start: usize,
    spelling: &str,
    ordinal: usize,
) -> (ReferenceSite, SemanticOrigin) {
    let range = range(source_id, start, start + spelling.len());
    let origin = SemanticOrigin::new(
        source_id,
        module,
        SourceAnchor::Range(range),
        vec![ordinal as u32],
    );
    let mut arena = ResolvedArenaBuilder::new();
    let node = arena
        .push(ResolvedNode::new(
            SurfaceNodeKind::Reference,
            Vec::new(),
            origin.clone(),
        ))
        .unwrap();
    (ReferenceSite::new(node, range, spelling), origin)
}

fn current_public_projection(
    source_id: SourceId,
    module: ModuleId,
    namespace: NamespacePath,
    local: &str,
    fqn: &str,
    declaration_start: usize,
    visible_after_ordinal: usize,
) -> NameSymbolProjection {
    NameSymbolProjection::current_module(
        symbol_id(module, local, fqn),
        namespace,
        primary_spelling(local),
        SymbolKind::Predicate,
        Visibility::Public,
        range(
            source_id,
            declaration_start,
            declaration_start + local.len(),
        ),
        visible_after_ordinal,
    )
}

fn current_private_projection(
    source_id: SourceId,
    module: ModuleId,
    namespace: NamespacePath,
    local: &str,
    fqn: &str,
    declaration_start: usize,
    visible_after_ordinal: usize,
) -> NameSymbolProjection {
    NameSymbolProjection::current_module(
        symbol_id(module, local, fqn),
        namespace,
        primary_spelling(local),
        SymbolKind::Predicate,
        Visibility::Private,
        range(
            source_id,
            declaration_start,
            declaration_start + local.len(),
        ),
        visible_after_ordinal,
    )
}

fn imported_projection(
    source_id: SourceId,
    module: ModuleId,
    namespace: NamespacePath,
    local: &str,
    fqn: &str,
    visibility: Visibility,
    declaration_start: usize,
) -> NameSymbolProjection {
    NameSymbolProjection::imported(
        symbol_id(module, local, fqn),
        namespace,
        primary_spelling(local),
        SymbolKind::Predicate,
        visibility,
        range(
            source_id,
            declaration_start,
            declaration_start + local.len(),
        ),
    )
}

fn primary_spelling(local: &str) -> String {
    local.split('/').next().unwrap_or(local).to_owned()
}

fn assert_resolved_symbol(resolution: &NameReferenceResolution, index: usize, expected_fqn: &str) {
    let entry = resolution.table().get(resolution.ids()[index]).unwrap();
    let NameResolution::Resolved(symbol) = entry.resolution() else {
        panic!("expected resolved symbol at index {index}");
    };
    assert_eq!(symbol.symbol().fqn().as_str(), expected_fqn);
}

fn assert_resolved_builtin(
    resolution: &NameReferenceResolution,
    index: usize,
    expected_builtin: &str,
) {
    let entry = resolution.table().get(resolution.ids()[index]).unwrap();
    let NameResolution::ResolvedBuiltin(builtin) = entry.resolution() else {
        panic!("expected resolved builtin at index {index}");
    };
    assert_eq!(builtin.builtin().as_str(), expected_builtin);
}

fn assert_unresolved(
    resolution: &NameReferenceResolution,
    index: usize,
    expected_lookup: NameLookupClass,
    expected_spelling: &str,
) {
    let entry = resolution.table().get(resolution.ids()[index]).unwrap();
    let NameResolution::Unresolved(unresolved) = entry.resolution() else {
        panic!("expected unresolved name at index {index}");
    };
    assert_eq!(unresolved.lookup(), expected_lookup);
    assert_eq!(unresolved.spelling(), expected_spelling);
}

fn assert_unresolved_entry(
    table: &NameRefTable,
    id: NameRefId,
    expected_lookup: NameLookupClass,
    expected_range: SourceRange,
) {
    let entry = table.get(id).unwrap();
    let NameResolution::Unresolved(unresolved) = entry.resolution() else {
        panic!("expected unresolved name");
    };
    assert_eq!(unresolved.lookup(), expected_lookup);
    assert_eq!(unresolved.range(), expected_range);
}

fn dot_chain_candidate(
    source_id: SourceId,
    module: ModuleId,
    ordinal: usize,
    start: usize,
    spellings: &[&str],
    scope: LocalTermScope,
) -> DotChainCandidate {
    let mut cursor = start;
    let mut segments = Vec::new();
    for spelling in spellings {
        segments.push(DotChainSegment::new(
            *spelling,
            range(source_id, cursor, cursor + spelling.len()),
        ));
        cursor += spelling.len() + 1;
    }
    let chain_range = range(source_id, start, cursor.saturating_sub(1));
    let origin = SemanticOrigin::new(
        source_id,
        module,
        SourceAnchor::Range(chain_range),
        vec![ordinal as u32],
    );
    let mut arena = ResolvedArenaBuilder::new();
    let base_node = arena
        .push(ResolvedNode::new(
            SurfaceNodeKind::TermReference,
            Vec::new(),
            origin.clone(),
        ))
        .unwrap();
    let chain_node = arena
        .push(ResolvedNode::new(
            SurfaceNodeKind::SelectorAccess,
            Vec::new(),
            origin.clone(),
        ))
        .unwrap();
    DotChainCandidate::new(
        segments,
        ReferenceSite::new(chain_node, chain_range, spellings.join(".")),
        origin,
        base_node,
        scope,
        ordinal,
    )
}

fn unresolved_namespace_fixture(
    source_id: SourceId,
    ordinal: usize,
    start: usize,
    spelling: &str,
    class: NamespaceFailureClass,
    matched_prefix: &[&str],
) -> UnresolvedNamespacePath {
    let candidate = candidate(source_id, ordinal, start, &[spelling]);
    let partial = NamespacePartialCandidate::new(
        NamespacePartialOrigin::ImportAlias,
        matched_prefix
            .iter()
            .map(|part| (*part).to_owned())
            .collect(),
        None,
        Vec::new(),
    );
    UnresolvedNamespacePath::from_candidate(
        &candidate,
        class,
        candidate.segments().first().cloned(),
        Some(partial),
        Vec::new(),
        Vec::new(),
    )
}

fn primary_root_ranges(report: &NameDiagnosticReport) -> Vec<(NameDiagnosticRootId, SourceRange)> {
    report
        .primary()
        .map(|diagnostic| (diagnostic.root(), diagnostic.root_range()))
        .collect()
}

fn insert_unresolved_name_entry(
    table: &mut NameRefTable,
    source_id: SourceId,
    module: ModuleId,
    ordinal: usize,
    start: usize,
    spelling: &str,
) {
    let candidate = name_candidate(source_id, module, ordinal, start, spelling);
    table.insert(NameRefEntry::new(
        candidate.site().clone(),
        unresolved_name(&candidate, NameLookupClass::Symbol),
        candidate.origin().clone(),
    ));
}

fn insert_ambiguous_name_entry(
    table: &mut NameRefTable,
    source_id: SourceId,
    module: ModuleId,
    ordinal: usize,
    start: usize,
    spelling: &str,
    candidates: &[(&str, &str, usize)],
) {
    let (site, origin) = reference_site(source_id, module.clone(), start, spelling, ordinal);
    let candidates = candidates
        .iter()
        .map(|(local, fqn, declaration_start)| {
            NameResolutionCandidate::new(
                symbol_id(module.clone(), local, fqn),
                range(
                    source_id,
                    *declaration_start,
                    *declaration_start + local.len(),
                ),
            )
        })
        .collect();
    table.insert(NameRefEntry::new(
        site.clone(),
        NameResolution::Ambiguous(AmbiguousNameRef::new(spelling, site.range(), candidates)),
        origin,
    ));
}

fn candidate(
    source_id: SourceId,
    ordinal: usize,
    start: usize,
    spellings: &[&str],
) -> NamespacePathCandidate {
    let mut cursor = start;
    let mut segments = Vec::new();
    for spelling in spellings {
        segments.push(NamespacePathSegment::new(
            *spelling,
            range(source_id, cursor, cursor + spelling.len()),
        ));
        cursor += spelling.len() + 1;
    }
    NamespacePathCandidate::new(
        segments,
        range(source_id, start, cursor.saturating_sub(1)),
        ordinal,
    )
}

fn fixture_provider() -> WorkspaceStubModuleIndexProvider {
    WorkspaceStubModuleIndexProvider::new(
        vec![
            package("dep"),
            package("app"),
            package("stdpkg"),
            package("pkgdep"),
            package("devdep"),
            package("extdep"),
            package("altdep"),
        ],
        vec![
            namespace(NamespaceRoot::PackageName, &["dep"], "dep"),
            namespace(NamespaceRoot::PackageName, &["dep", "nested"], "altdep"),
            namespace(NamespaceRoot::PackageName, &["app"], "app"),
            namespace(NamespaceRoot::Std, &[], "stdpkg"),
            namespace(NamespaceRoot::Pub, &["math"], "dep"),
            namespace(NamespaceRoot::Pub, &["math", "logic"], "altdep"),
            namespace(NamespaceRoot::Pkg, &["vendor"], "pkgdep"),
            namespace(NamespaceRoot::Dev, &["sandbox"], "devdep"),
            namespace(NamespaceRoot::Ext, &["mirror"], "extdep"),
        ],
        vec![
            workspace_module("app", "main"),
            workspace_module("app", "util"),
            dependency_module("dep", "logic"),
            dependency_module("dep", "algebra.group"),
            dependency_module("stdpkg", "core"),
            dependency_module("pkgdep", "lib"),
            dependency_module("devdep", "tools"),
            dependency_module("extdep", "logic"),
            dependency_module("altdep", "logic"),
            dependency_module("altdep", "core"),
        ],
        vec![
            dependency_summary("dep", "logic", 3),
            dependency_summary("dep", "algebra.group", 4),
            dependency_summary("stdpkg", "core", 5),
            dependency_summary("pkgdep", "lib", 6),
            dependency_summary("devdep", "tools", 7),
            dependency_summary("extdep", "logic", 8),
            dependency_summary("altdep", "logic", 9),
            dependency_summary("altdep", "core", 10),
        ],
    )
}

fn package(package_id: &str) -> PackageIndexEntry {
    PackageIndexEntry {
        package_id: PackageId::new(package_id),
        version: Version::new(0, 1, 0),
        edition: Edition::new("2026"),
        source: PackageIndexSource::Workspace {
            package_root: format!("/workspace/{package_id}"),
            source_root: format!("/workspace/{package_id}/src"),
            manifest_path: format!("/workspace/{package_id}/mizar.toml"),
        },
        dependencies: Vec::new(),
    }
}

fn namespace(root: NamespaceRoot, prefix: &[&str], package_id: &str) -> NamespaceIndexEntry {
    NamespaceIndexEntry {
        root,
        prefix: prefix
            .iter()
            .map(|component| (*component).to_owned())
            .collect(),
        package_id: PackageId::new(package_id),
    }
}

fn workspace_module(package_id: &str, path: &str) -> ModuleIndexEntry {
    ModuleIndexEntry {
        package_id: PackageId::new(package_id),
        module_path: ModulePath::new(path),
        module: IndexedModuleId::new(PackageId::new(package_id), ModulePath::new(path)),
        location: ModuleIndexLocation::WorkspaceFile {
            source_root: format!("/workspace/{package_id}/src"),
            normalized_path: format!("/workspace/{package_id}/src/{}.miz", path.replace('.', "/")),
            source_relative_path: format!("{}.miz", path.replace('.', "/")),
        },
        edition: Edition::new("2026"),
    }
}

fn dependency_module(package_id: &str, path: &str) -> ModuleIndexEntry {
    ModuleIndexEntry {
        package_id: PackageId::new(package_id),
        module_path: ModulePath::new(path),
        module: IndexedModuleId::new(PackageId::new(package_id), ModulePath::new(path)),
        location: ModuleIndexLocation::DependencySummary {
            artifact: format!("{package_id}.{path}.summary"),
            content_hash: Hash::from_bytes([1; Hash::BYTE_LEN]),
        },
        edition: Edition::new("2026"),
    }
}

fn dependency_summary(package_id: &str, path: &str, byte: u8) -> DependencyModuleSummaryRef {
    DependencyModuleSummaryRef {
        module: IndexedModuleId::new(PackageId::new(package_id), ModulePath::new(path)),
        artifact: format!("{package_id}.{path}.summary"),
        content_hash: Hash::from_bytes([byte; Hash::BYTE_LEN]),
    }
}

fn module_id(package_id: &str, path: &str) -> ModuleId {
    ModuleId::new(PackageId::new(package_id), ModulePath::new(path))
}

fn symbol_id(module: ModuleId, local: &str, fqn: &str) -> SymbolId {
    SymbolId::new(
        module,
        LocalSymbolId::new(local),
        FullyQualifiedName::new(fqn),
    )
}

fn task277r2_identity_ast(source_id: SourceId) -> SurfaceAst {
    let mut builder = SurfaceAstBuilder::new(source_id);
    let definition = task277r2_definition(&mut builder, source_id, 0, Task277r2Shape::Exact);
    let root = builder.add_node(
        SurfaceNodeKind::Root,
        range(source_id, 0, 120),
        vec![definition],
    );
    builder.finish(Some(root), None)
}

fn task277r2_rejected_shapes_ast(source_id: SourceId) -> SurfaceAst {
    let mut builder = SurfaceAstBuilder::new(source_id);
    let definitions = [
        task277r2_definition(&mut builder, source_id, 0, Task277r2Shape::Recovered),
        task277r2_definition(
            &mut builder,
            source_id,
            200,
            Task277r2Shape::MultipleSegments,
        ),
        task277r2_definition(&mut builder, source_id, 400, Task277r2Shape::ExtraBinder),
        task277r2_definition(
            &mut builder,
            source_id,
            600,
            Task277r2Shape::DifferentConditionSpelling,
        ),
        task277r2_definition(
            &mut builder,
            source_id,
            800,
            Task277r2Shape::SpoofedTypeExpression,
        ),
        task277r2_definition(
            &mut builder,
            source_id,
            1_000,
            Task277r2Shape::SpoofedConditionTermExpression,
        ),
        task277r2_definition(
            &mut builder,
            source_id,
            1_200,
            Task277r2Shape::NestedComprehension,
        ),
        task277r2_definition(&mut builder, source_id, 1_400, Task277r2Shape::NestedBinder),
        task277r2_definition(
            &mut builder,
            source_id,
            1_600,
            Task277r2Shape::AmbiguousSameSpelling,
        ),
    ];
    let root = builder.add_node(
        SurfaceNodeKind::Root,
        range(source_id, 0, 1_720),
        definitions.to_vec(),
    );
    builder.finish(Some(root), None)
}

fn task277r2_ordering_ast(source_id: SourceId) -> SurfaceAst {
    let mut builder = SurfaceAstBuilder::new(source_id);
    let late = task277r2_definition(&mut builder, source_id, 200, Task277r2Shape::Exact);
    let first_early = task277r2_definition(&mut builder, source_id, 0, Task277r2Shape::Exact);
    let second_early = task277r2_definition(&mut builder, source_id, 0, Task277r2Shape::Exact);
    let root = builder.add_node(
        SurfaceNodeKind::Root,
        range(source_id, 0, 320),
        vec![late, first_early, second_early],
    );
    builder.finish(Some(root), None)
}

fn task277r2_mixed_shapes_ast(source_id: SourceId) -> SurfaceAst {
    let mut builder = SurfaceAstBuilder::new(source_id);
    let rejected = task277r2_definition(
        &mut builder,
        source_id,
        200,
        Task277r2Shape::NestedComprehension,
    );
    let accepted = task277r2_definition(&mut builder, source_id, 0, Task277r2Shape::Exact);
    let root = builder.add_node(
        SurfaceNodeKind::Root,
        range(source_id, 0, 320),
        vec![rejected, accepted],
    );
    builder.finish(Some(root), None)
}

#[derive(Clone, Copy)]
enum Task277r2Shape {
    Exact,
    Recovered,
    MultipleSegments,
    ExtraBinder,
    DifferentConditionSpelling,
    SpoofedTypeExpression,
    SpoofedConditionTermExpression,
    NestedComprehension,
    NestedBinder,
    AmbiguousSameSpelling,
}

fn task277r2_definition(
    builder: &mut SurfaceAstBuilder,
    source_id: SourceId,
    start: usize,
    shape: Task277r2Shape,
) -> mizar_syntax::SurfaceBuilderNodeId {
    let definition = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "definition",
        range(source_id, start, start + 10),
    );
    let func = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "func",
        range(source_id, start + 20, start + 24),
    );
    let open = if matches!(shape, Task277r2Shape::Recovered) {
        builder.add_recovered_token(
            SurfaceTokenKind::ReservedSymbol,
            "{",
            range(source_id, start + 60, start + 61),
        )
    } else {
        builder.add_token(
            SurfaceTokenKind::ReservedSymbol,
            "{",
            range(source_id, start + 60, start + 61),
        )
    };
    let mapper = if matches!(shape, Task277r2Shape::NestedComprehension) {
        let nested_binder = builder.add_token(
            SurfaceTokenKind::Identifier,
            "x",
            range(source_id, start + 62, start + 63),
        );
        let nested_segment = builder.add_node(
            SurfaceNodeKind::ComprehensionVariableSegment,
            range(source_id, start + 62, start + 63),
            vec![nested_binder],
        );
        let nested = builder.add_node(
            SurfaceNodeKind::SetComprehension,
            range(source_id, start + 62, start + 63),
            vec![nested_segment],
        );
        builder.add_node(
            SurfaceNodeKind::TermExpression,
            range(source_id, start + 62, start + 63),
            vec![nested],
        )
    } else {
        let mapper_identifier = builder.add_token(
            SurfaceTokenKind::Identifier,
            "x",
            range(source_id, start + 62, start + 63),
        );
        let mapper_reference = builder.add_node(
            SurfaceNodeKind::TermReference,
            range(source_id, start + 62, start + 63),
            vec![mapper_identifier],
        );
        builder.add_node(
            SurfaceNodeKind::TermExpression,
            range(source_id, start + 62, start + 63),
            vec![mapper_reference],
        )
    };
    let where_keyword = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "where",
        range(source_id, start + 64, start + 69),
    );
    let binder = builder.add_token(
        SurfaceTokenKind::Identifier,
        "x",
        range(source_id, start + 70, start + 71),
    );
    let is_keyword = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "is",
        range(source_id, start + 72, start + 74),
    );
    let type_identifier = builder.add_token(
        SurfaceTokenKind::Identifier,
        "T",
        range(source_id, start + 75, start + 76),
    );
    let segment_type = if matches!(shape, Task277r2Shape::SpoofedTypeExpression) {
        builder.add_node(
            SurfaceNodeKind::TypeHead,
            range(source_id, start + 75, start + 76),
            vec![type_identifier],
        )
    } else if matches!(shape, Task277r2Shape::NestedBinder) {
        let nested_identifier = builder.add_token(
            SurfaceTokenKind::Identifier,
            "x",
            range(source_id, start + 76, start + 77),
        );
        let nested_segment = builder.add_node(
            SurfaceNodeKind::ComprehensionVariableSegment,
            range(source_id, start + 76, start + 77),
            vec![nested_identifier],
        );
        let type_head = builder.add_node(
            SurfaceNodeKind::TypeHead,
            range(source_id, start + 75, start + 77),
            vec![type_identifier, nested_segment],
        );
        builder.add_node(
            SurfaceNodeKind::TypeExpression,
            range(source_id, start + 75, start + 77),
            vec![type_head],
        )
    } else {
        let type_head = builder.add_node(
            SurfaceNodeKind::TypeHead,
            range(source_id, start + 75, start + 76),
            vec![type_identifier],
        );
        builder.add_node(
            SurfaceNodeKind::TypeExpression,
            range(source_id, start + 75, start + 76),
            vec![type_head],
        )
    };
    let mut segment_children = vec![binder, is_keyword, segment_type];
    if matches!(shape, Task277r2Shape::ExtraBinder) {
        segment_children.push(builder.add_token(
            SurfaceTokenKind::Identifier,
            "y",
            range(source_id, start + 76, start + 77),
        ));
    }
    let segment = builder.add_node(
        SurfaceNodeKind::ComprehensionVariableSegment,
        range(source_id, start + 70, start + 76),
        segment_children,
    );
    let colon = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        ":",
        range(source_id, start + 77, start + 78),
    );
    let not_keyword = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "not",
        range(source_id, start + 79, start + 82),
    );
    let first_condition_identifier = builder.add_token(
        SurfaceTokenKind::Identifier,
        "x",
        range(source_id, start + 83, start + 84),
    );
    let first_condition_reference = builder.add_node(
        SurfaceNodeKind::TermReference,
        range(source_id, start + 83, start + 84),
        vec![first_condition_identifier],
    );
    let first_condition_owner = if matches!(shape, Task277r2Shape::SpoofedConditionTermExpression) {
        first_condition_reference
    } else {
        builder.add_node(
            SurfaceNodeKind::TermExpression,
            range(source_id, start + 83, start + 84),
            vec![first_condition_reference],
        )
    };
    let membership = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "in",
        range(source_id, start + 85, start + 87),
    );
    let second_spelling = if matches!(shape, Task277r2Shape::DifferentConditionSpelling) {
        "y"
    } else {
        "x"
    };
    let second_condition_identifier = builder.add_token(
        SurfaceTokenKind::Identifier,
        second_spelling,
        range(source_id, start + 88, start + 89),
    );
    let second_condition_reference = builder.add_node(
        SurfaceNodeKind::TermReference,
        range(source_id, start + 88, start + 89),
        vec![second_condition_identifier],
    );
    let second_condition = builder.add_node(
        SurfaceNodeKind::TermExpression,
        range(source_id, start + 88, start + 89),
        vec![second_condition_reference],
    );
    let predicate = builder.add_node(
        SurfaceNodeKind::BuiltinPredicateApplication,
        range(source_id, start + 83, start + 89),
        vec![first_condition_owner, membership, second_condition],
    );
    let prefix = builder.add_node(
        SurfaceNodeKind::PrefixFormula(SurfaceFormulaPrefixOperator::Not),
        range(source_id, start + 79, start + 89),
        vec![not_keyword, predicate],
    );
    let condition = builder.add_node(
        SurfaceNodeKind::FormulaExpression,
        range(source_id, start + 79, start + 89),
        vec![prefix],
    );
    let close = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        "}",
        range(source_id, start + 99, start + 100),
    );
    let mut comprehension_children = vec![
        open,
        mapper,
        where_keyword,
        segment,
        colon,
        condition,
        close,
    ];
    if matches!(
        shape,
        Task277r2Shape::MultipleSegments | Task277r2Shape::AmbiguousSameSpelling
    ) {
        let spelling = if matches!(shape, Task277r2Shape::AmbiguousSameSpelling) {
            "x"
        } else {
            "z"
        };
        let extra_binder = builder.add_token(
            SurfaceTokenKind::Identifier,
            spelling,
            range(source_id, start + 101, start + 102),
        );
        let extra_segment = builder.add_node(
            SurfaceNodeKind::ComprehensionVariableSegment,
            range(source_id, start + 101, start + 102),
            vec![extra_binder],
        );
        comprehension_children.push(extra_segment);
    }
    let comprehension = builder.add_node(
        SurfaceNodeKind::SetComprehension,
        range(source_id, start + 60, start + 100),
        comprehension_children,
    );
    let definiens_expression = builder.add_node(
        SurfaceNodeKind::TermExpression,
        range(source_id, start + 60, start + 100),
        vec![comprehension],
    );
    let definiens = builder.add_node(
        SurfaceNodeKind::TermDefiniens,
        range(source_id, start + 60, start + 100),
        vec![definiens_expression],
    );
    let functor = builder.add_node(
        SurfaceNodeKind::FunctorDefinition,
        range(source_id, start + 20, start + 105),
        vec![func, definiens],
    );
    builder.add_node(
        SurfaceNodeKind::DefinitionBlockItem,
        range(source_id, start, start + 120),
        vec![definition, functor],
    )
}

#[derive(Debug, Clone, Copy)]
enum Task257c4c2Shape {
    Exact,
    InnerAlternateType,
    OuterAlternateType,
    EqualBinders,
    WrongMapper,
    Recovered,
    ConditionBearing,
    ExtraGenerator,
    MissingGenerator,
    ReorderedGenerator,
    AdditionalMapperIdentifierRefs,
    ExtraNesting,
    NonExactWrapper,
}

fn task257c4c2_ast(source_id: SourceId, shape: Task257c4c2Shape) -> SurfaceAst {
    let mut builder = SurfaceAstBuilder::new(source_id);
    let definition = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "definition",
        range(source_id, 39, 49),
    );
    let func = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "func",
        range(source_id, 52, 56),
    );
    let outer_open = if matches!(shape, Task257c4c2Shape::Recovered) {
        builder.add_recovered_token(
            SurfaceTokenKind::ReservedSymbol,
            "{",
            range(source_id, 90, 91),
        )
    } else {
        builder.add_token(
            SurfaceTokenKind::ReservedSymbol,
            "{",
            range(source_id, 90, 91),
        )
    };
    let inner_open = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        "{",
        range(source_id, 92, 93),
    );
    let mapper_spelling = if matches!(shape, Task257c4c2Shape::WrongMapper) {
        "z"
    } else {
        "x"
    };
    let mapper_identifier = builder.add_token(
        SurfaceTokenKind::Identifier,
        mapper_spelling,
        range(source_id, 94, 95),
    );
    let mapper_reference = builder.add_node(
        SurfaceNodeKind::TermReference,
        range(source_id, 94, 95),
        vec![mapper_identifier],
    );
    let mut inner_mapper_children = vec![mapper_reference];
    if matches!(shape, Task257c4c2Shape::AdditionalMapperIdentifierRefs) {
        let extra_identifier =
            builder.add_token(SurfaceTokenKind::Identifier, "x", range(source_id, 96, 97));
        let extra_reference = builder.add_node(
            SurfaceNodeKind::TermReference,
            range(source_id, 96, 97),
            vec![extra_identifier],
        );
        let application = builder.add_node(
            SurfaceNodeKind::ApplicationTerm,
            range(source_id, 94, 97),
            vec![mapper_reference, extra_reference],
        );
        inner_mapper_children = vec![application];
    }
    if matches!(shape, Task257c4c2Shape::ExtraNesting) {
        inner_mapper_children = vec![task257c4c2_extra_nested_comprehension(
            &mut builder,
            source_id,
        )];
    }
    let inner_mapper = builder.add_node(
        SurfaceNodeKind::TermExpression,
        range(source_id, 94, 95),
        inner_mapper_children,
    );
    let inner_where = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "where",
        range(source_id, 96, 101),
    );
    let inner_binder_spelling = if matches!(shape, Task257c4c2Shape::EqualBinders) {
        "x"
    } else {
        "y"
    };
    let inner_binder = builder.add_token(
        SurfaceTokenKind::Identifier,
        inner_binder_spelling,
        range(source_id, 102, 103),
    );
    let inner_is = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "is",
        range(source_id, 104, 106),
    );
    let inner_type = task257c4c2_element_of_nat_type(
        &mut builder,
        source_id,
        107,
        matches!(shape, Task257c4c2Shape::InnerAlternateType),
    );
    let inner_segment = builder.add_node(
        SurfaceNodeKind::ComprehensionVariableSegment,
        range(source_id, 102, 121),
        vec![inner_binder, inner_is, inner_type],
    );
    let inner_close = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        "}",
        range(source_id, 122, 123),
    );
    let mut inner_children = vec![
        inner_open,
        inner_mapper,
        inner_where,
        inner_segment,
        inner_close,
    ];
    if matches!(shape, Task257c4c2Shape::ConditionBearing) {
        let colon = builder.add_token(
            SurfaceTokenKind::ReservedSymbol,
            ":",
            range(source_id, 124, 125),
        );
        inner_children.insert(4, colon);
        inner_children.insert(5, task257c4c2_condition(&mut builder, source_id, 126));
    }
    if matches!(shape, Task257c4c2Shape::ReorderedGenerator) {
        inner_children.swap(2, 3);
    }
    let inner = builder.add_node(
        SurfaceNodeKind::SetComprehension,
        range(source_id, 92, 123),
        inner_children,
    );
    let mut outer_mapper_children = vec![inner];
    if matches!(shape, Task257c4c2Shape::NonExactWrapper) {
        let open = builder.add_token(
            SurfaceTokenKind::ReservedSymbol,
            "(",
            range(source_id, 91, 92),
        );
        let close = builder.add_token(
            SurfaceTokenKind::ReservedSymbol,
            ")",
            range(source_id, 123, 124),
        );
        let wrapper = builder.add_node(
            SurfaceNodeKind::ParenthesizedTerm,
            range(source_id, 91, 124),
            vec![open, inner, close],
        );
        outer_mapper_children = vec![wrapper];
    }
    let outer_mapper = builder.add_node(
        SurfaceNodeKind::TermExpression,
        range(source_id, 92, 123),
        outer_mapper_children,
    );
    let outer_where = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "where",
        range(source_id, 130, 135),
    );
    let outer_binder = builder.add_token(
        SurfaceTokenKind::Identifier,
        "x",
        range(source_id, 136, 137),
    );
    let outer_is = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "is",
        range(source_id, 138, 140),
    );
    let outer_type = task257c4c2_element_of_nat_type(
        &mut builder,
        source_id,
        141,
        matches!(shape, Task257c4c2Shape::OuterAlternateType),
    );
    let outer_segment = builder.add_node(
        SurfaceNodeKind::ComprehensionVariableSegment,
        range(source_id, 136, 155),
        vec![outer_binder, outer_is, outer_type],
    );
    let outer_close = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        "}",
        range(source_id, 156, 157),
    );
    let mut outer_children = vec![
        outer_open,
        outer_mapper,
        outer_where,
        outer_segment,
        outer_close,
    ];
    if matches!(shape, Task257c4c2Shape::MissingGenerator) {
        outer_children.remove(3);
    }
    if matches!(shape, Task257c4c2Shape::ExtraGenerator) {
        outer_children.insert(
            4,
            task257c4c2_extra_generator_segment(&mut builder, source_id),
        );
    }
    let outer = builder.add_node(
        SurfaceNodeKind::SetComprehension,
        range(source_id, 90, 157),
        outer_children,
    );
    let definiens_expression = builder.add_node(
        SurfaceNodeKind::TermExpression,
        range(source_id, 90, 157),
        vec![outer],
    );
    let definiens = builder.add_node(
        SurfaceNodeKind::TermDefiniens,
        range(source_id, 90, 157),
        vec![definiens_expression],
    );
    let functor = builder.add_node(
        SurfaceNodeKind::FunctorDefinition,
        range(source_id, 52, 158),
        vec![func, definiens],
    );
    let block = builder.add_node(
        SurfaceNodeKind::DefinitionBlockItem,
        range(source_id, 39, 164),
        vec![definition, functor],
    );
    let root = builder.add_node(SurfaceNodeKind::Root, range(source_id, 0, 164), vec![block]);
    builder.finish(Some(root), None)
}

#[derive(Debug, Clone, Copy)]
enum Task257c4c8rShape {
    Exact,
    StaleDefinitionSpelling,
    InnerAlternateType,
    OuterXAlternateType,
    OuterYAlternateType,
    EqualOuterBinders,
    WrongMapper,
    MissingMapperArgument,
    AdditionalMapperIdentifierRefs,
    Recovered,
    ConditionBearing,
    ExtraGenerator,
    MissingGenerator,
    ReorderedGenerator,
    ExtraNesting,
    NonExactWrapper,
}

fn task257c4c8r_ast(source_id: SourceId, shape: Task257c4c8rShape) -> SurfaceAst {
    let mut builder = SurfaceAstBuilder::new(source_id);
    let definition = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        if matches!(shape, Task257c4c8rShape::StaleDefinitionSpelling) {
            "Definition"
        } else {
            "definition"
        },
        range(source_id, 39, 49),
    );
    let func = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "func",
        range(source_id, 52, 56),
    );
    let outer_open = if matches!(shape, Task257c4c8rShape::Recovered) {
        builder.add_recovered_token(
            SurfaceTokenKind::ReservedSymbol,
            "{",
            range(source_id, 93, 94),
        )
    } else {
        builder.add_token(
            SurfaceTokenKind::ReservedSymbol,
            "{",
            range(source_id, 93, 94),
        )
    };

    let inner_open = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        "{",
        range(source_id, 95, 96),
    );
    let mapper_x_spelling = if matches!(shape, Task257c4c8rShape::WrongMapper) {
        "z"
    } else {
        "x"
    };
    let mapper_x = task257c4c8r_identifier_term(&mut builder, source_id, mapper_x_spelling, 98);
    let mapper_y = task257c4c8r_identifier_term(&mut builder, source_id, "y", 101);
    let application_open = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        "[",
        range(source_id, 97, 98),
    );
    let application_comma = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        ",",
        range(source_id, 100, 101),
    );
    let application_close = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        "]",
        range(source_id, 102, 103),
    );
    let mut application_children = vec![
        application_open,
        mapper_x,
        application_comma,
        mapper_y,
        application_close,
    ];
    if matches!(shape, Task257c4c8rShape::MissingMapperArgument) {
        application_children.remove(3);
    }
    if matches!(shape, Task257c4c8rShape::AdditionalMapperIdentifierRefs) {
        let extra_mapper = task257c4c8r_identifier_term(&mut builder, source_id, "x", 104);
        let extra_comma = builder.add_token(
            SurfaceTokenKind::ReservedSymbol,
            ",",
            range(source_id, 103, 104),
        );
        application_children.insert(4, extra_comma);
        application_children.insert(5, extra_mapper);
    }
    if matches!(shape, Task257c4c8rShape::ExtraNesting) {
        application_children = vec![task257c4c2_extra_nested_comprehension(
            &mut builder,
            source_id,
        )];
    }
    let application = builder.add_node(
        SurfaceNodeKind::ApplicationTerm,
        range(source_id, 97, 103),
        application_children,
    );
    let inner_mapper = builder.add_node(
        SurfaceNodeKind::TermExpression,
        range(source_id, 97, 103),
        vec![application],
    );
    let inner_where = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "where",
        range(source_id, 104, 109),
    );
    let inner_binder = builder.add_token(
        SurfaceTokenKind::Identifier,
        "z",
        range(source_id, 110, 111),
    );
    let inner_is = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "is",
        range(source_id, 112, 114),
    );
    let inner_type = task257c4c2_element_of_nat_type(
        &mut builder,
        source_id,
        115,
        matches!(shape, Task257c4c8rShape::InnerAlternateType),
    );
    let inner_segment = builder.add_node(
        SurfaceNodeKind::ComprehensionVariableSegment,
        range(source_id, 110, 129),
        vec![inner_binder, inner_is, inner_type],
    );
    let inner_close = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        "}",
        range(source_id, 130, 131),
    );
    let mut inner_children = vec![
        inner_open,
        inner_mapper,
        inner_where,
        inner_segment,
        inner_close,
    ];
    if matches!(shape, Task257c4c8rShape::ConditionBearing) {
        let colon = builder.add_token(
            SurfaceTokenKind::ReservedSymbol,
            ":",
            range(source_id, 131, 132),
        );
        inner_children.insert(4, colon);
        inner_children.insert(5, task257c4c2_condition(&mut builder, source_id, 132));
    }
    let inner = builder.add_node(
        SurfaceNodeKind::SetComprehension,
        range(source_id, 95, 131),
        inner_children,
    );

    let mut outer_mapper_children = vec![inner];
    if matches!(shape, Task257c4c8rShape::NonExactWrapper) {
        let wrapper_open = builder.add_token(
            SurfaceTokenKind::ReservedSymbol,
            "(",
            range(source_id, 94, 95),
        );
        let wrapper_close = builder.add_token(
            SurfaceTokenKind::ReservedSymbol,
            ")",
            range(source_id, 131, 132),
        );
        let wrapper = builder.add_node(
            SurfaceNodeKind::ParenthesizedTerm,
            range(source_id, 94, 132),
            vec![wrapper_open, inner, wrapper_close],
        );
        outer_mapper_children = vec![wrapper];
    }
    let outer_mapper = builder.add_node(
        SurfaceNodeKind::TermExpression,
        range(source_id, 95, 131),
        outer_mapper_children,
    );
    let outer_where = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "where",
        range(source_id, 132, 137),
    );
    let outer_x_binder = builder.add_token(
        SurfaceTokenKind::Identifier,
        "x",
        range(source_id, 144, 145),
    );
    let outer_x_is = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "is",
        range(source_id, 146, 148),
    );
    let outer_x_type = task257c4c2_element_of_nat_type(
        &mut builder,
        source_id,
        149,
        matches!(shape, Task257c4c8rShape::OuterXAlternateType),
    );
    let outer_x_segment = builder.add_node(
        SurfaceNodeKind::ComprehensionVariableSegment,
        range(source_id, 144, 163),
        vec![outer_x_binder, outer_x_is, outer_x_type],
    );
    let outer_comma = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        ",",
        range(source_id, 164, 165),
    );
    let outer_y_binder = builder.add_token(
        SurfaceTokenKind::Identifier,
        if matches!(shape, Task257c4c8rShape::EqualOuterBinders) {
            "x"
        } else {
            "y"
        },
        range(source_id, 165, 166),
    );
    let outer_y_is = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "is",
        range(source_id, 167, 169),
    );
    let outer_y_type = task257c4c2_element_of_nat_type(
        &mut builder,
        source_id,
        170,
        matches!(shape, Task257c4c8rShape::OuterYAlternateType),
    );
    let outer_y_segment = builder.add_node(
        SurfaceNodeKind::ComprehensionVariableSegment,
        range(source_id, 165, 184),
        vec![outer_y_binder, outer_y_is, outer_y_type],
    );
    let outer_close = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        "}",
        range(source_id, 185, 186),
    );
    let mut outer_children = vec![
        outer_open,
        outer_mapper,
        outer_where,
        outer_x_segment,
        outer_comma,
        outer_y_segment,
        outer_close,
    ];
    if matches!(shape, Task257c4c8rShape::MissingGenerator) {
        outer_children.remove(5);
    }
    if matches!(shape, Task257c4c8rShape::ExtraGenerator) {
        outer_children.insert(
            6,
            task257c4c2_extra_generator_segment(&mut builder, source_id),
        );
    }
    if matches!(shape, Task257c4c8rShape::ReorderedGenerator) {
        outer_children.swap(3, 5);
    }
    let outer = builder.add_node(
        SurfaceNodeKind::SetComprehension,
        range(source_id, 93, 186),
        outer_children,
    );
    let definiens_expression = builder.add_node(
        SurfaceNodeKind::TermExpression,
        range(source_id, 93, 186),
        vec![outer],
    );
    let definiens = builder.add_node(
        SurfaceNodeKind::TermDefiniens,
        range(source_id, 93, 186),
        vec![definiens_expression],
    );
    let functor = builder.add_node(
        SurfaceNodeKind::FunctorDefinition,
        range(source_id, 52, 188),
        vec![func, definiens],
    );
    let block = builder.add_node(
        SurfaceNodeKind::DefinitionBlockItem,
        range(source_id, 39, 191),
        vec![definition, functor],
    );
    let root = builder.add_node(SurfaceNodeKind::Root, range(source_id, 0, 193), vec![block]);
    builder.finish(Some(root), None)
}

fn task257c4c8r_identifier_term(
    builder: &mut SurfaceAstBuilder,
    source_id: SourceId,
    spelling: &str,
    start: usize,
) -> mizar_syntax::SurfaceBuilderNodeId {
    let identifier = builder.add_token(
        SurfaceTokenKind::Identifier,
        spelling,
        range(source_id, start, start + 1),
    );
    let reference = builder.add_node(
        SurfaceNodeKind::TermReference,
        range(source_id, start, start + 1),
        vec![identifier],
    );
    builder.add_node(
        SurfaceNodeKind::TermExpression,
        range(source_id, start, start + 1),
        vec![reference],
    )
}

fn task257c4c2_element_of_nat_type(
    builder: &mut SurfaceAstBuilder,
    source_id: SourceId,
    start: usize,
    alternate: bool,
) -> mizar_syntax::SurfaceBuilderNodeId {
    let element = builder.add_token(
        SurfaceTokenKind::UserSymbol,
        if alternate { "Other" } else { "Element" },
        range(source_id, start, start + 7),
    );
    let element_segment = builder.add_node(
        SurfaceNodeKind::PathSegment,
        range(source_id, start, start + 7),
        vec![element],
    );
    let element_symbol = builder.add_node(
        SurfaceNodeKind::QualifiedSymbol,
        range(source_id, start, start + 7),
        vec![element_segment],
    );
    let of = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "of",
        range(source_id, start + 8, start + 10),
    );
    let nat = builder.add_token(
        SurfaceTokenKind::UserSymbol,
        "NAT",
        range(source_id, start + 11, start + 14),
    );
    let nat_segment = builder.add_node(
        SurfaceNodeKind::PathSegment,
        range(source_id, start + 11, start + 14),
        vec![nat],
    );
    let nat_symbol = builder.add_node(
        SurfaceNodeKind::QualifiedSymbol,
        range(source_id, start + 11, start + 14),
        vec![nat_segment],
    );
    let nat_reference = builder.add_node(
        SurfaceNodeKind::TermReference,
        range(source_id, start + 11, start + 14),
        vec![nat_symbol],
    );
    let nat_expression = builder.add_node(
        SurfaceNodeKind::TermExpression,
        range(source_id, start + 11, start + 14),
        vec![nat_reference],
    );
    let arguments = builder.add_node(
        SurfaceNodeKind::TypeArguments,
        range(source_id, start + 8, start + 14),
        vec![of, nat_expression],
    );
    let head = builder.add_node(
        SurfaceNodeKind::TypeHead,
        range(source_id, start, start + 14),
        vec![element_symbol, arguments],
    );
    builder.add_node(
        SurfaceNodeKind::TypeExpression,
        range(source_id, start, start + 14),
        vec![head],
    )
}

fn task257c4c2_condition(
    builder: &mut SurfaceAstBuilder,
    source_id: SourceId,
    start: usize,
) -> mizar_syntax::SurfaceBuilderNodeId {
    let not = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "not",
        range(source_id, start, start + 3),
    );
    let left_identifier = builder.add_token(
        SurfaceTokenKind::Identifier,
        "x",
        range(source_id, start + 4, start + 5),
    );
    let left_reference = builder.add_node(
        SurfaceNodeKind::TermReference,
        range(source_id, start + 4, start + 5),
        vec![left_identifier],
    );
    let left = builder.add_node(
        SurfaceNodeKind::TermExpression,
        range(source_id, start + 4, start + 5),
        vec![left_reference],
    );
    let membership = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "in",
        range(source_id, start + 6, start + 8),
    );
    let right_identifier = builder.add_token(
        SurfaceTokenKind::Identifier,
        "x",
        range(source_id, start + 9, start + 10),
    );
    let right_reference = builder.add_node(
        SurfaceNodeKind::TermReference,
        range(source_id, start + 9, start + 10),
        vec![right_identifier],
    );
    let right = builder.add_node(
        SurfaceNodeKind::TermExpression,
        range(source_id, start + 9, start + 10),
        vec![right_reference],
    );
    let predicate = builder.add_node(
        SurfaceNodeKind::BuiltinPredicateApplication,
        range(source_id, start + 4, start + 10),
        vec![left, membership, right],
    );
    let prefix = builder.add_node(
        SurfaceNodeKind::PrefixFormula(SurfaceFormulaPrefixOperator::Not),
        range(source_id, start, start + 10),
        vec![not, predicate],
    );
    builder.add_node(
        SurfaceNodeKind::FormulaExpression,
        range(source_id, start, start + 10),
        vec![prefix],
    )
}

fn task257c4c2_extra_generator_segment(
    builder: &mut SurfaceAstBuilder,
    source_id: SourceId,
) -> mizar_syntax::SurfaceBuilderNodeId {
    let binder = builder.add_token(
        SurfaceTokenKind::Identifier,
        "z",
        range(source_id, 160, 161),
    );
    let is_keyword = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "is",
        range(source_id, 162, 164),
    );
    let type_expression = task257c4c2_element_of_nat_type(builder, source_id, 165, false);
    builder.add_node(
        SurfaceNodeKind::ComprehensionVariableSegment,
        range(source_id, 160, 179),
        vec![binder, is_keyword, type_expression],
    )
}

fn task257c4c2_extra_nested_comprehension(
    builder: &mut SurfaceAstBuilder,
    source_id: SourceId,
) -> mizar_syntax::SurfaceBuilderNodeId {
    let open = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        "{",
        range(source_id, 60, 61),
    );
    let mapper_identifier =
        builder.add_token(SurfaceTokenKind::Identifier, "q", range(source_id, 62, 63));
    let mapper_reference = builder.add_node(
        SurfaceNodeKind::TermReference,
        range(source_id, 62, 63),
        vec![mapper_identifier],
    );
    let mapper = builder.add_node(
        SurfaceNodeKind::TermExpression,
        range(source_id, 62, 63),
        vec![mapper_reference],
    );
    let where_keyword = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "where",
        range(source_id, 64, 69),
    );
    let binder = builder.add_token(SurfaceTokenKind::Identifier, "q", range(source_id, 70, 71));
    let is_keyword = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "is",
        range(source_id, 72, 74),
    );
    let type_expression = task257c4c2_element_of_nat_type(builder, source_id, 75, false);
    let segment = builder.add_node(
        SurfaceNodeKind::ComprehensionVariableSegment,
        range(source_id, 70, 89),
        vec![binder, is_keyword, type_expression],
    );
    let close = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        "}",
        range(source_id, 89, 90),
    );
    builder.add_node(
        SurfaceNodeKind::SetComprehension,
        range(source_id, 60, 90),
        vec![open, mapper, where_keyword, segment, close],
    )
}

fn task277r1_identity_ast(source_id: SourceId) -> SurfaceAst {
    let mut builder = SurfaceAstBuilder::new(source_id);
    let definition = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "definition",
        range(source_id, 0, 10),
    );
    let parameter = task277r1_direct_type_parameter(&mut builder, source_id, 11, "T");
    let generator = task277r1_generator(&mut builder, source_id, 30, 48, "T");
    let functor = builder.add_node(
        SurfaceNodeKind::FunctorDefinition,
        range(source_id, 30, 60),
        vec![generator],
    );
    let definition_block = builder.add_node(
        SurfaceNodeKind::DefinitionBlockItem,
        range(source_id, 0, 62),
        vec![definition, parameter, functor],
    );
    let root = builder.add_node(
        SurfaceNodeKind::Root,
        range(source_id, 0, 62),
        vec![definition_block],
    );
    builder.finish(Some(root), None)
}

fn task277r1_scoped_ast(source_id: SourceId) -> SurfaceAst {
    let mut builder = SurfaceAstBuilder::new(source_id);
    let definition = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "definition",
        range(source_id, 0, 10),
    );
    let outer_parameter = task277r1_direct_type_parameter(&mut builder, source_id, 11, "T");
    let duplicate_outer_parameter =
        task277r1_direct_type_parameter(&mut builder, source_id, 26, "T");
    let unique_outer_parameter = task277r1_direct_type_parameter(&mut builder, source_id, 41, "V");
    let non_generator_parameter = task277r1_direct_type_parameter(&mut builder, source_id, 56, "N");
    let cross_owner_parameter = task277r1_direct_type_parameter(&mut builder, source_id, 71, "X");
    let non_generator_identifier =
        builder.add_token(SurfaceTokenKind::Identifier, "N", range(source_id, 87, 88));
    let non_generator_head = builder.add_node(
        SurfaceNodeKind::TypeHead,
        range(source_id, 87, 88),
        vec![non_generator_identifier],
    );
    let non_generator_type = builder.add_node(
        SurfaceNodeKind::TypeExpression,
        range(source_id, 87, 88),
        vec![non_generator_head],
    );
    let ambiguous_generator = task277r1_generator(&mut builder, source_id, 90, 108, "T");
    let first_unique_generator = task277r1_generator(&mut builder, source_id, 120, 138, "V");

    let inner_definition = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "definition",
        range(source_id, 150, 160),
    );
    let inner_parameter = task277r1_direct_type_parameter(&mut builder, source_id, 161, "U");
    let inner_generator = task277r1_generator(&mut builder, source_id, 180, 198, "U");
    let cross_owner_generator = task277r1_generator(&mut builder, source_id, 205, 223, "X");
    let inner_functor = builder.add_node(
        SurfaceNodeKind::FunctorDefinition,
        range(source_id, 180, 235),
        vec![inner_generator, cross_owner_generator],
    );
    let nested_definition = builder.add_node(
        SurfaceNodeKind::DefinitionBlockItem,
        range(source_id, 150, 240),
        vec![inner_definition, inner_parameter, inner_functor],
    );
    let second_unique_generator = task277r1_generator(&mut builder, source_id, 250, 268, "V");
    let outer_functor = builder.add_node(
        SurfaceNodeKind::FunctorDefinition,
        range(source_id, 86, 280),
        vec![
            non_generator_type,
            ambiguous_generator,
            first_unique_generator,
            nested_definition,
            second_unique_generator,
        ],
    );
    let outer_definition = builder.add_node(
        SurfaceNodeKind::DefinitionBlockItem,
        range(source_id, 0, 290),
        vec![
            definition,
            outer_parameter,
            duplicate_outer_parameter,
            unique_outer_parameter,
            non_generator_parameter,
            cross_owner_parameter,
            outer_functor,
        ],
    );
    let root = builder.add_node(
        SurfaceNodeKind::Root,
        range(source_id, 0, 290),
        vec![outer_definition],
    );
    builder.finish(Some(root), None)
}

fn task277r1_rejected_shapes_ast(source_id: SourceId) -> SurfaceAst {
    let mut builder = SurfaceAstBuilder::new(source_id);
    let definition = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "definition",
        range(source_id, 0, 10),
    );

    let bound_let = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "let",
        range(source_id, 11, 14),
    );
    let bound_name = builder.add_token(SurfaceTokenKind::Identifier, "T", range(source_id, 15, 16));
    let bound_be = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "be",
        range(source_id, 17, 19),
    );
    let bound_type = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "type",
        range(source_id, 20, 24),
    );
    let extends = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "extends",
        range(source_id, 25, 32),
    );
    let bound = builder.add_token(SurfaceTokenKind::Identifier, "M", range(source_id, 33, 34));
    let bound_semicolon = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        ";",
        range(source_id, 34, 35),
    );
    let bounded_parameter = builder.add_node(
        SurfaceNodeKind::TemplateParameter,
        range(source_id, 11, 35),
        vec![
            bound_let,
            bound_name,
            bound_be,
            bound_type,
            extends,
            bound,
            bound_semicolon,
        ],
    );

    let multi_let = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "let",
        range(source_id, 36, 39),
    );
    let first_binder =
        builder.add_token(SurfaceTokenKind::Identifier, "T", range(source_id, 40, 41));
    let comma = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        ",",
        range(source_id, 41, 42),
    );
    let second_binder =
        builder.add_token(SurfaceTokenKind::Identifier, "U", range(source_id, 43, 44));
    let multi_be = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "be",
        range(source_id, 45, 47),
    );
    let multi_type = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "type",
        range(source_id, 48, 52),
    );
    let multi_semicolon = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        ";",
        range(source_id, 52, 53),
    );
    let multiple_binders = builder.add_node(
        SurfaceNodeKind::TemplateParameter,
        range(source_id, 36, 53),
        vec![
            multi_let,
            first_binder,
            comma,
            second_binder,
            multi_be,
            multi_type,
            multi_semicolon,
        ],
    );

    let pred_let = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "let",
        range(source_id, 54, 57),
    );
    let pred_name = builder.add_token(SurfaceTokenKind::Identifier, "P", range(source_id, 58, 59));
    let pred_be = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "be",
        range(source_id, 60, 62),
    );
    let pred = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "pred",
        range(source_id, 63, 67),
    );
    let pred_semicolon = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        ";",
        range(source_id, 67, 68),
    );
    let predicate_parameter = builder.add_node(
        SurfaceNodeKind::TemplateParameter,
        range(source_id, 54, 68),
        vec![pred_let, pred_name, pred_be, pred, pred_semicolon],
    );

    let recovery_let = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "let",
        range(source_id, 69, 72),
    );
    let recovery_name =
        builder.add_recovered_token(SurfaceTokenKind::Identifier, "R", range(source_id, 73, 74));
    let recovery_be = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "be",
        range(source_id, 75, 77),
    );
    let recovery_type = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "type",
        range(source_id, 78, 82),
    );
    let recovery_semicolon = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        ";",
        range(source_id, 82, 83),
    );
    let recovered_parameter = builder.add_node(
        SurfaceNodeKind::TemplateParameter,
        range(source_id, 69, 83),
        vec![
            recovery_let,
            recovery_name,
            recovery_be,
            recovery_type,
            recovery_semicolon,
        ],
    );

    let nested_parameter = task277r1_direct_type_parameter(&mut builder, source_id, 84, "T");
    let wrapper = builder.add_node(
        SurfaceNodeKind::DefinitionParameter,
        range(source_id, 84, 98),
        vec![nested_parameter],
    );
    let ordinary_parameter = builder.add_node(
        SurfaceNodeKind::DefinitionParameter,
        range(source_id, 99, 100),
        Vec::new(),
    );
    let generator = task277r1_generator(&mut builder, source_id, 110, 128, "T");
    let functor = builder.add_node(
        SurfaceNodeKind::FunctorDefinition,
        range(source_id, 110, 145),
        vec![generator],
    );

    let constraint_let = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "let",
        range(source_id, 150, 153),
    );
    let constraint_name = builder.add_token(
        SurfaceTokenKind::Identifier,
        "C",
        range(source_id, 154, 155),
    );
    let constraint_be = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "be",
        range(source_id, 156, 158),
    );
    let constraint_type = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "type",
        range(source_id, 159, 163),
    );
    let such = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "such",
        range(source_id, 164, 168),
    );
    let condition = builder.add_token(
        SurfaceTokenKind::Identifier,
        "Q",
        range(source_id, 169, 170),
    );
    let constraint_semicolon = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        ";",
        range(source_id, 170, 171),
    );
    let constrained_parameter = builder.add_node(
        SurfaceNodeKind::TemplateParameter,
        range(source_id, 150, 171),
        vec![
            constraint_let,
            constraint_name,
            constraint_be,
            constraint_type,
            such,
            condition,
            constraint_semicolon,
        ],
    );

    let func_let = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "let",
        range(source_id, 172, 175),
    );
    let func_name = builder.add_token(
        SurfaceTokenKind::Identifier,
        "F",
        range(source_id, 176, 177),
    );
    let func_be = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "be",
        range(source_id, 178, 180),
    );
    let func = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "func",
        range(source_id, 181, 185),
    );
    let func_semicolon = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        ";",
        range(source_id, 185, 186),
    );
    let functor_parameter = builder.add_node(
        SurfaceNodeKind::TemplateParameter,
        range(source_id, 172, 186),
        vec![func_let, func_name, func_be, func, func_semicolon],
    );
    let valid_parameter = task277r1_direct_type_parameter(&mut builder, source_id, 190, "Z");
    let recovered_sibling_generator = task277r1_generator_with_shape(
        &mut builder,
        source_id,
        210,
        228,
        "Z",
        Task277r1GeneratorShape::RecoveredSibling,
    );
    let malformed_generator = task277r1_generator_with_shape(
        &mut builder,
        source_id,
        240,
        258,
        "Z",
        Task277r1GeneratorShape::MalformedTypeHead,
    );
    let rejected_generators = builder.add_node(
        SurfaceNodeKind::FunctorDefinition,
        range(source_id, 210, 275),
        vec![recovered_sibling_generator, malformed_generator],
    );
    let definition_block = builder.add_node(
        SurfaceNodeKind::DefinitionBlockItem,
        range(source_id, 0, 280),
        vec![
            definition,
            bounded_parameter,
            multiple_binders,
            predicate_parameter,
            recovered_parameter,
            wrapper,
            ordinary_parameter,
            functor,
            constrained_parameter,
            functor_parameter,
            valid_parameter,
            rejected_generators,
        ],
    );
    let root = builder.add_node(
        SurfaceNodeKind::Root,
        range(source_id, 0, 280),
        vec![definition_block],
    );
    builder.finish(Some(root), None)
}

fn task277r1_direct_type_parameter(
    builder: &mut SurfaceAstBuilder,
    source_id: SourceId,
    start: usize,
    spelling: &str,
) -> mizar_syntax::SurfaceBuilderNodeId {
    let let_keyword = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "let",
        range(source_id, start, start + 3),
    );
    let binder_start = start + 4;
    let binder = builder.add_token(
        SurfaceTokenKind::Identifier,
        spelling,
        range(source_id, binder_start, binder_start + spelling.len()),
    );
    let be_start = binder_start + spelling.len() + 1;
    let be_keyword = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "be",
        range(source_id, be_start, be_start + 2),
    );
    let type_start = be_start + 3;
    let type_keyword = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "type",
        range(source_id, type_start, type_start + 4),
    );
    let semicolon = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        ";",
        range(source_id, type_start + 4, type_start + 5),
    );
    builder.add_node(
        SurfaceNodeKind::TemplateParameter,
        range(source_id, start, type_start + 5),
        vec![let_keyword, binder, be_keyword, type_keyword, semicolon],
    )
}

fn task277r1_generator(
    builder: &mut SurfaceAstBuilder,
    source_id: SourceId,
    start: usize,
    type_start: usize,
    spelling: &str,
) -> mizar_syntax::SurfaceBuilderNodeId {
    task277r1_generator_with_shape(
        builder,
        source_id,
        start,
        type_start,
        spelling,
        Task277r1GeneratorShape::Exact,
    )
}

#[derive(Clone, Copy)]
enum Task277r1GeneratorShape {
    Exact,
    RecoveredSibling,
    MalformedTypeHead,
}

fn task277r1_generator_with_shape(
    builder: &mut SurfaceAstBuilder,
    source_id: SourceId,
    start: usize,
    type_start: usize,
    spelling: &str,
    shape: Task277r1GeneratorShape,
) -> mizar_syntax::SurfaceBuilderNodeId {
    let opener = if matches!(shape, Task277r1GeneratorShape::RecoveredSibling) {
        builder.add_recovered_token(
            SurfaceTokenKind::ReservedSymbol,
            "{",
            range(source_id, start, start + 1),
        )
    } else {
        builder.add_token(
            SurfaceTokenKind::ReservedSymbol,
            "{",
            range(source_id, start, start + 1),
        )
    };
    let mapper = builder.add_token(
        SurfaceTokenKind::Identifier,
        "x",
        range(source_id, start + 2, start + 3),
    );
    let where_keyword = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "where",
        range(source_id, start + 4, start + 9),
    );
    let generator = builder.add_token(
        SurfaceTokenKind::Identifier,
        "x",
        range(source_id, type_start - 8, type_start - 7),
    );
    let is_keyword = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "is",
        range(source_id, type_start - 6, type_start - 4),
    );
    let identifier = builder.add_token(
        SurfaceTokenKind::Identifier,
        spelling,
        range(source_id, type_start, type_start + spelling.len()),
    );
    let mut type_head_children = vec![identifier];
    if matches!(shape, Task277r1GeneratorShape::MalformedTypeHead) {
        type_head_children.push(builder.add_token(
            SurfaceTokenKind::ReservedSymbol,
            "[",
            range(
                source_id,
                type_start + spelling.len(),
                type_start + spelling.len() + 1,
            ),
        ));
    }
    let type_head = builder.add_node(
        SurfaceNodeKind::TypeHead,
        range(source_id, type_start, type_start + spelling.len()),
        type_head_children,
    );
    let type_expression = builder.add_node(
        SurfaceNodeKind::TypeExpression,
        range(source_id, type_start, type_start + spelling.len()),
        vec![type_head],
    );
    let segment = builder.add_node(
        SurfaceNodeKind::ComprehensionVariableSegment,
        range(source_id, type_start - 8, type_start + spelling.len()),
        vec![generator, is_keyword, type_expression],
    );
    let closer = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        "}",
        range(
            source_id,
            type_start + spelling.len() + 1,
            type_start + spelling.len() + 2,
        ),
    );
    builder.add_node(
        SurfaceNodeKind::SetComprehension,
        range(source_id, start, type_start + spelling.len() + 2),
        vec![opener, mapper, where_keyword, segment, closer],
    )
}

fn resolved_node(
    ast: &SurfaceAst,
    resolved: &SurfaceResolvedArena,
    start: usize,
    end: usize,
    matches_kind: impl Fn(&SurfaceNodeKind) -> bool,
) -> ResolvedNodeId {
    let source = ast
        .node_views()
        .find(|node| node.range() == range(ast.source_id, start, end) && matches_kind(node.kind()))
        .map(|node| node.id())
        .unwrap();
    resolved.resolved_node_for(source).unwrap()
}

fn source_id() -> SourceId {
    let snapshot_id = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        "05".repeat(Hash::BYTE_LEN)
    ))
    .unwrap();
    InMemorySessionIdAllocator::new()
        .next_source_id(snapshot_id)
        .unwrap()
}

const fn range(source_id: SourceId, start: usize, end: usize) -> SourceRange {
    SourceRange {
        source_id,
        start,
        end,
    }
}

#[test]
fn task257b4_binary_prefix_formals_authenticate_roles_and_declaration_order() {
    use mizar_syntax::{SurfaceBuilderNodeId, SurfaceNodeId};
    const TEXT: &str = "definition\n  let x be set;\n  let y be set;\n  func Binary: guarded_choice(x, y) -> set equals x;\nend;\n";
    let source = source_id();
    let module = module_id("pkg", "binary_prefix_formals");
    let ast = proof_binding_source_ast(source, TEXT);
    let pattern_children = |ast: &SurfaceAst| {
        ast.node_views()
            .find(|row| row.kind() == &SurfaceNodeKind::FunctorPattern)
            .unwrap()
            .children()
            .to_vec()
    };
    let children = pattern_children(&ast);
    assert_eq!(children.len(), 6);
    assert_eq!(
        children
            .iter()
            .map(|id| match &ast.node(*id).unwrap().kind {
                SurfaceNodeKind::Token(token) => token.text.as_ref(),
                _ => panic!("binary prefix loci and punctuation are actual tokens"),
            })
            .collect::<Vec<_>>(),
        ["guarded_choice", "(", "x", ",", "y", ")"]
    );
    let mutate = |ast: &SurfaceAst, target: SurfaceNodeId, kind, text: &str| {
        let mut builder = SurfaceAstBuilder::new(source);
        let mut ids: Vec<SurfaceBuilderNodeId> = Vec::new();
        for (index, row) in ast.nodes().iter().enumerate() {
            ids.push(match &row.kind {
                SurfaceNodeKind::Token(token) => builder.add_token(
                    if index == target.index() {
                        kind
                    } else {
                        token.kind
                    },
                    if index == target.index() {
                        text
                    } else {
                        token.text.as_ref()
                    },
                    row.range,
                ),
                node_kind => builder.add_node(
                    node_kind.clone(),
                    row.range,
                    row.children
                        .iter()
                        .map(|child| ids[child.index()])
                        .collect(),
                ),
            });
        }
        builder.finish(ast.root().map(|root| ids[root.index()]), None)
    };
    let lookup = |ast: &SurfaceAst, position: usize| {
        let native = SurfaceResolvedArena::lower(ast, &module).unwrap();
        resolve_template_formal(
            &native,
            native
                .resolved_node_for(pattern_children(ast)[position])
                .unwrap(),
        )
    };
    let binder = |ast: &SurfaceAst, name: &str| {
        let declaration = ast
            .node_views()
            .filter(|row| row.kind() == &SurfaceNodeKind::QualifiedVariableSegment)
            .find(|row| {
                matches!(&ast.node(row.children()[0]).unwrap().kind,
                SurfaceNodeKind::Token(token) if token.text.as_ref() == name)
            })
            .unwrap();
        SurfaceResolvedArena::lower(ast, &module)
            .unwrap()
            .resolved_node_for(declaration.children()[0])
            .unwrap()
    };
    for kind in [SurfaceTokenKind::Identifier, SurfaceTokenKind::UserSymbol] {
        let valid = mutate(&ast, children[0], kind, "guarded_choice");
        let native = SurfaceResolvedArena::lower(&valid, &module).unwrap();
        let term = valid
            .node_views()
            .find(|row| row.kind() == &SurfaceNodeKind::TermReference)
            .unwrap();
        assert_eq!(
            resolve_template_formal(
                &native,
                native.resolved_node_for(term.children()[0]).unwrap()
            ),
            Ok(binder(&valid, "x"))
        );
        assert!(lookup(&valid, 0).is_err(), "the head is not a formal use");
        assert_eq!(lookup(&valid, 2), Ok(binder(&valid, "x")));
        assert_eq!(lookup(&valid, 4), Ok(binder(&valid, "y")));
    }
    for (position, spelling, wrong) in [(1, "(", "["), (3, ",", ";"), (5, ")", "]")] {
        for (kind, text) in [
            (SurfaceTokenKind::Identifier, spelling),
            (SurfaceTokenKind::ReservedSymbol, wrong),
        ] {
            let invalid = mutate(&ast, children[position], kind, text);
            assert!(
                lookup(&invalid, 2).is_err(),
                "left: {position} {kind:?} {text}"
            );
            assert!(
                lookup(&invalid, 4).is_err(),
                "right: {position} {kind:?} {text}"
            );
        }
    }
    for (position, kind, text) in [
        (0, SurfaceTokenKind::ReservedWord, "guarded_choice"),
        (0, SurfaceTokenKind::Identifier, "x"),
        (0, SurfaceTokenKind::Identifier, "y"),
        (2, SurfaceTokenKind::UserSymbol, "x"),
        (4, SurfaceTokenKind::UserSymbol, "y"),
        (4, SurfaceTokenKind::Identifier, "x"),
    ] {
        let invalid = mutate(&ast, children[position], kind, text);
        assert!(lookup(&invalid, 2).is_err());
        assert!(lookup(&invalid, 4).is_err());
    }
    let unbound = mutate(&ast, children[4], SurfaceTokenKind::Identifier, "z");
    assert_eq!(lookup(&unbound, 2), Ok(binder(&unbound, "x")));
    assert!(lookup(&unbound, 4).is_err());
    for text in [
        TEXT.replace("  let y be set;\n", ""),
        TEXT.replace("  let y be set;\n", "")
            .replace("end;", "  let y be set;\nend;"),
    ] {
        let invalid = proof_binding_source_ast(source, &text);
        assert_eq!(lookup(&invalid, 2), Ok(binder(&invalid, "x")));
        assert!(lookup(&invalid, 4).is_err(), "missing or forward y: {text}");
    }
}

#[test]
fn fresh_function_binder_replay_rejects_changed_receipts_and_coherent_sources() {
    use crate::{
        declarations::DeclarationShellCollector,
        symbols::{
            SignatureProjectionExtractor, source_proof_scope_maps,
            validate_source_proof_occurrences,
        },
    };
    let source = source_id();
    let module = module_id("pkg", "fresh_replay");
    let text = "reserve x for set; reserve y for set; theorem B: (x,y) |-> {x,y} = x;";
    let ast = proof_binding_source_ast(source, text);
    let arena = SurfaceResolvedArena::lower(&ast, &module).unwrap();
    let shells = DeclarationShellCollector::new(&ast, &module).collect();
    let symbols =
        SignatureProjectionExtractor::new(&ast, &shells, NamespacePath::new("fresh_replay"))
            .collect(&module)
            .into_env();
    let actual = SourceVariableScopeResolver::resolve_proof_occurrences(
        SourceVariableScopeInput::new(&ast, &module, &symbols),
    )
    .unwrap();
    assert_eq!(
        actual.bindings.len(),
        4,
        "fresh source declarations precede mutation probes"
    );
    validate_source_proof_occurrences(&arena, &symbols, &actual).unwrap();
    let mut type_nodes = ast
        .node_views()
        .filter(|node| node.kind() == &SurfaceNodeKind::TypeExpression)
        .collect::<Vec<_>>();
    type_nodes.sort_by_key(|node| node.range().start);
    assert_eq!(type_nodes.len(), 2);
    assert_ne!(type_nodes[0].id(), type_nodes[1].id());
    assert_eq!(
        &text[type_nodes[0].range().start..type_nodes[0].range().end],
        &text[type_nodes[1].range().start..type_nodes[1].range().end]
    );
    assert_eq!(
        actual.bindings[2].function_binder_source(),
        Some((actual.bindings[0].id, type_nodes[0].id()))
    );
    for mutation in 0..20 {
        let mut changed = actual.clone();
        match mutation {
            0 => changed.references[0].binding = changed.bindings[0].id,
            1 => changed.bindings[2].node = changed.bindings[0].node,
            2 => changed.bindings[2].scope = LocalTermScope::default(),
            3 => {
                changed.bindings[2].declared_type.as_mut().unwrap().radix =
                    SourceVariableTypeRadix::Object
            }
            4 => changed.bindings[2].spelling = "foreign".to_owned(),
            5 => changed.references[0].scope = LocalTermScope::default(),
            6 => changed.bindings.swap(2, 3),
            7 => changed.bindings[2].range.start += 1,
            8 => changed.module_id = module_id("pkg", "foreign"),
            9 => changed.function_binders[0].node = changed.function_binders[0].body,
            10 => changed.function_binders[0].body = changed.function_binders[0].node,
            11 => changed.function_binders[0].heads.swap(0, 1),
            12 => changed.function_binders[0].incoming_scope = changed.bindings[2].scope.clone(),
            13 => {
                changed.bindings[2]
                    .function_binder_source
                    .as_mut()
                    .unwrap()
                    .0 = changed.bindings[1].id
            }
            14 => {
                changed.bindings[2]
                    .function_binder_source
                    .as_mut()
                    .unwrap()
                    .1 = type_nodes[1].id()
            }
            15 => changed.bindings[2].function_binder_source = None,
            16 => changed.function_binders.clear(),
            17 => changed.source_id = distinct_source_ids().1,
            18 => changed.function_binders[0].position = SourceFunctionBinderPosition::Unsupported,
            19 => {
                changed.function_binders[0].position = SourceFunctionBinderPosition::Pattern {
                    case: changed.function_binders[0].node,
                    pattern: changed.function_binders[0].node,
                    branch: changed.function_binders[0].body,
                    names: changed.function_binders[0].heads.clone(),
                }
            }
            _ => unreachable!(),
        }
        assert!(
            source_proof_scope_maps(&arena, &symbols, &changed).is_err(),
            "mutation {mutation}"
        );
        validate_source_proof_occurrences(&arena, &symbols, &actual).unwrap();
    }
    for text in [
        text.replace("(x,y)", "(y,x)"),
        text.replace("{x,y}", "{y,x}"),
        text.replace("for set", "for object"),
        text.replace("(x,y) |-> {x,y}", "x |-> y |-> {x,y}"),
        text.replace('x', "z"),
        text.replace(
            "reserve x for set; reserve y for set",
            "reserve y for set; reserve x for set",
        ),
    ] {
        let changed_ast = proof_binding_source_ast(source, &text);
        let changed_arena = SurfaceResolvedArena::lower(&changed_ast, &module).unwrap();
        let changed_shells = DeclarationShellCollector::new(&changed_ast, &module).collect();
        let changed_symbols = SignatureProjectionExtractor::new(
            &changed_ast,
            &changed_shells,
            NamespacePath::new("fresh_replay"),
        )
        .collect(&module)
        .into_env();
        let changed = SourceVariableScopeResolver::resolve_proof_occurrences(
            SourceVariableScopeInput::new(&changed_ast, &module, &changed_symbols),
        )
        .unwrap();
        validate_source_proof_occurrences(&changed_arena, &changed_symbols, &changed).unwrap();
        assert!(
            validate_source_proof_occurrences(&arena, &symbols, &changed).is_err(),
            "coherent source {text}"
        );
        assert!(
            validate_source_proof_occurrences(&changed_arena, &changed_symbols, &actual).is_err()
        );
    }
    // Equal copied payloads cannot authenticate either the immediate lexical
    // declaration or the physical type source selected through it.
    for declaration in ["let x;", "let x be set;"] {
        let text = format!(
            "reserve x for set; theorem B: x = x proof {declaration} thus x |-> x |-> x = x; end;"
        );
        let ast = proof_binding_source_ast(source, &text);
        let arena = SurfaceResolvedArena::lower(&ast, &module).unwrap();
        let shells = DeclarationShellCollector::new(&ast, &module).collect();
        let symbols =
            SignatureProjectionExtractor::new(&ast, &shells, NamespacePath::new("fresh_replay"))
                .collect(&module)
                .into_env();
        let actual = SourceVariableScopeResolver::resolve_proof_occurrences(
            SourceVariableScopeInput::new(&ast, &module, &symbols),
        )
        .unwrap();
        validate_source_proof_occurrences(&arena, &symbols, &actual).unwrap();
        assert_eq!(actual.bindings.len(), 4);
        let physical = actual.bindings[3].function_binder_source.unwrap().1;
        assert_eq!(
            actual.bindings[3].function_binder_source,
            Some((actual.bindings[2].id, physical))
        );
        let mut changed = actual.clone();
        changed.bindings[3]
            .function_binder_source
            .as_mut()
            .unwrap()
            .0 = actual.bindings[1].id;
        assert!(source_proof_scope_maps(&arena, &symbols, &changed).is_err());
        if declaration == "let x be set;" {
            let reserve_type = ast
                .node_views()
                .filter(|node| node.kind() == &SurfaceNodeKind::TypeExpression)
                .min_by_key(|node| node.range().start)
                .unwrap();
            assert_ne!(physical, reserve_type.id());
            changed = actual.clone();
            changed.bindings[3]
                .function_binder_source
                .as_mut()
                .unwrap()
                .1 = reserve_type.id();
            assert!(source_proof_scope_maps(&arena, &symbols, &changed).is_err());
        }
        validate_source_proof_occurrences(&arena, &symbols, &actual).unwrap();
    }
    for mutation in 0..3 {
        let mut builder = SurfaceAstBuilder::new(source);
        let mut nodes = Vec::new();
        for node in ast.node_views() {
            let children = node
                .children()
                .iter()
                .map(|child| nodes[child.index()])
                .collect();
            let next = if let Some(token) = node.as_token() {
                if mutation == 0 && node.id() == actual.bindings[2].node {
                    builder.add_recovered_token(token.kind, token.text.clone(), node.range())
                } else if (mutation == 1 && node.id() == actual.bindings[3].node)
                    || (mutation == 2 && node.id() == actual.bindings[1].node)
                {
                    builder.add_token(token.kind, "x", node.range())
                } else {
                    builder.add_token(token.kind, token.text.clone(), node.range())
                }
            } else {
                builder.add_node(node.kind().clone(), node.range(), children)
            };
            nodes.push(next);
        }
        let recovered = builder.finish(ast.root().map(|root| nodes[root.index()]), None);
        assert_eq!(
            SourceVariableScopeResolver::resolve_occurrences(SourceVariableScopeInput::new(
                &recovered, &module, &symbols
            )),
            Err(if mutation == 0 {
                SourceVariableScopeError::RecoveredSyntax
            } else {
                SourceVariableScopeError::InvalidShape
            })
        );
    }
    assert_eq!(
        SourceVariableScopeResolver::resolve_occurrences(SourceVariableScopeInput::new(
            &ast,
            &module_id("pkg", "foreign"),
            &symbols
        )),
        Err(SourceVariableScopeError::ModuleMismatch)
    );
    validate_source_proof_occurrences(&arena, &symbols, &actual).unwrap();
}

#[test]
fn omitted_witness_candidates_ignore_later_and_different_name_declarations() {
    let source = source_id();
    let module = module_id("pkg", "witness_controls");
    let symbols = SymbolEnv::new(module.clone(), SymbolEnvIndexes::default());
    for declaration in [
        "given NAME be set such that NAME = NAME;",
        "consider NAME be set such that NAME = NAME by B;",
        "take NAME = 0;",
    ] {
        for later in [false, true] {
            let declaration = declaration.replace("NAME", if later { "y" } else { "z" });
            let binder = "thus x |-> y = 0;";
            let body = if later {
                format!("{binder} {declaration}")
            } else {
                format!("{declaration} {binder}")
            };
            let text = format!("reserve x,y,z for set; theorem B: 0 = 0 proof {body} end;");
            let ast = proof_binding_source_ast(source, &text);
            let reference_start = text.find("|-> y").unwrap() + 4;
            for resolve in [
                SourceVariableScopeResolver::resolve_occurrences,
                SourceVariableScopeResolver::resolve_proof_occurrences,
                SourceVariableScopeResolver::resolve_proof_bindings,
            ] {
                let actual =
                    resolve(SourceVariableScopeInput::new(&ast, &module, &symbols)).unwrap();
                let reference = actual
                    .references()
                    .iter()
                    .find(|row| row.range().start == reference_start)
                    .unwrap();
                assert_eq!(reference.binding().index(), 1, "{text}");
                assert_eq!(
                    actual.bindings()[1].kind(),
                    SourceVariableBindingKind::Reserve
                );
                assert_eq!(actual.bindings()[1].spelling(), "y");
            }
        }
    }
}
