//! Parser input assembly and parser seam integration.
//!
//! Canonical behavior is specified in the
//! [parsing design spec](../../../../doc/design/mizar-frontend/en/parsing.md).

use crate::lexical_env::{
    ActiveLexicalEnvironment, ExportedOperatorAssociativity, ExportedOperatorFixity,
    LocalLexicalDeclarations,
};
use crate::lexing::{ParserLexContext, ParserLexingPlan, TokenKind, TokenStream};
use mizar_session::Edition;
use std::convert::Infallible;
use std::sync::Arc;

/// Default cache-key version for custom parser seam implementations.
pub const DEFAULT_PARSER_CACHE_KEY_VERSION: &str = "mizar-frontend/parser-seam/custom-v1";
/// Cache-key version used by the stub parser seam.
pub const STUB_PARSER_CACHE_KEY_VERSION: &str = "mizar-frontend/stub-parser/no-ast-v1";
/// Cache-key version used by the real Mizar parser seam.
pub const MIZAR_PARSER_CACHE_KEY_VERSION: &str = "mizar-parser/surface-ast-v38";

/// Parser request containing a token stream and parser inputs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseRequest<'a> {
    /// Token stream to parse.
    pub tokens: &'a TokenStream,
    /// Parser inputs derived from the active lexical environment.
    pub parser_inputs: ParserInputs,
}

impl<'a> ParseRequest<'a> {
    /// Creates a parser request.
    pub fn new(tokens: &'a TokenStream, parser_inputs: ParserInputs) -> Self {
        Self {
            tokens,
            parser_inputs,
        }
    }
}

/// Inputs assembled for a parser seam.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParserInputs {
    /// Edition of the source being parsed.
    pub edition: Edition,
    /// Operator fixity table visible to the parser.
    pub operator_fixity: OperatorFixityTable,
    /// String-literal context requirements for parser-assisted lexing.
    pub string_required_positions: StringRequiredContext,
}

impl ParserInputs {
    /// Creates parser inputs explicitly.
    pub fn new(
        edition: Edition,
        operator_fixity: OperatorFixityTable,
        string_required_positions: StringRequiredContext,
    ) -> Self {
        Self {
            edition,
            operator_fixity,
            string_required_positions,
        }
    }

    /// Derives parser inputs from the active lexical environment.
    pub fn from_active_environment(
        edition: Edition,
        environment: &ActiveLexicalEnvironment,
    ) -> Self {
        Self::from_active_environment_and_local_declarations(
            edition,
            environment,
            &LocalLexicalDeclarations::empty(),
        )
    }

    /// Derives parser inputs from the active lexical environment and local declarations.
    pub fn from_active_environment_and_local_declarations(
        edition: Edition,
        environment: &ActiveLexicalEnvironment,
        local_declarations: &LocalLexicalDeclarations,
    ) -> Self {
        match Self::try_from_active_environment_and_local_declarations(
            edition,
            environment,
            local_declarations,
            Ok::<usize, Infallible>,
        ) {
            Ok(inputs) => inputs,
            Err(error) => match error {},
        }
    }

    /// Derives parser inputs while mapping lexer activation offsets to parser coordinates.
    pub fn try_from_active_environment_and_local_declarations<E>(
        edition: Edition,
        environment: &ActiveLexicalEnvironment,
        local_declarations: &LocalLexicalDeclarations,
        map_active_from: impl FnMut(usize) -> Result<usize, E>,
    ) -> Result<Self, E> {
        Ok(Self {
            edition,
            operator_fixity:
                OperatorFixityTable::try_from_active_environment_and_local_declarations(
                    environment,
                    local_declarations,
                    map_active_from,
                )?,
            string_required_positions: StringRequiredContext::PositionSensitive,
        })
    }
}

/// Operator fixity entries supplied to the parser.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OperatorFixityTable {
    /// Operator fixity entries in deterministic order.
    pub entries: Vec<OperatorFixityEntry>,
}

impl OperatorFixityTable {
    /// Returns an empty fixity table.
    pub fn empty() -> Self {
        Self::default()
    }

    /// Returns whether the table has no entries.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Builds fixity entries from imported and local lexer metadata.
    ///
    /// `map_active_from` converts lexer lexical-text byte offsets into the
    /// source-coordinate byte offsets carried by parser tokens.
    pub fn try_from_active_environment_and_local_declarations<E>(
        environment: &ActiveLexicalEnvironment,
        local_declarations: &LocalLexicalDeclarations,
        mut map_active_from: impl FnMut(usize) -> Result<usize, E>,
    ) -> Result<Self, E> {
        let mut entries = Vec::new();
        for metadata in environment.visible_operator_metadata_at(usize::MAX, local_declarations) {
            let active_from = map_active_from(metadata.activation_start)?;
            entries.push(OperatorFixityEntry {
                spelling: Arc::from(metadata.spelling.as_str()),
                fixity: frontend_operator_fixity(metadata.operator.fixity),
                precedence: metadata.operator.precedence,
                active_from,
            });
        }
        sort_operator_fixity_entries(&mut entries);
        dedup_operator_fixity_entries(&mut entries);
        Ok(Self { entries })
    }
}

/// One operator fixity entry supplied to the parser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperatorFixityEntry {
    /// Operator spelling.
    pub spelling: Arc<str>,
    /// Operator fixity kind.
    pub fixity: OperatorFixity,
    /// Pratt precedence assigned to the operator.
    pub precedence: u8,
    /// Source-coordinate byte offset where this metadata becomes active.
    pub active_from: usize,
}

/// Operator fixity used by parser fixity entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperatorFixity {
    /// Prefix operator.
    Prefix,
    /// Infix operator with associativity.
    Infix(OperatorAssociativity),
    /// Postfix operator.
    Postfix,
}

/// Operator associativity used by parser fixity entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperatorAssociativity {
    /// Left-associative operator.
    Left,
    /// Right-associative operator.
    Right,
    /// Non-associative operator.
    NonAssociative,
}

/// String-literal context policy used for parser-assisted lexing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StringRequiredContext {
    /// No string-required lexing contexts are requested.
    #[default]
    None,
    /// String-required ranges are discovered from lexical text positions.
    PositionSensitive,
    /// A uniform string-required context used by tests.
    UniformForTest,
}

impl StringRequiredContext {
    /// Returns the default parser lexing context for this policy.
    pub fn parser_lex_context(self) -> ParserLexContext {
        match self {
            Self::None | Self::PositionSensitive => ParserLexContext::general(),
            Self::UniformForTest => ParserLexContext::string_required(),
        }
    }

    /// Builds the parser lexing plan for this policy and lexical text.
    pub fn parser_lexing_plan(self, lexical_text: &str) -> ParserLexingPlan {
        match self {
            Self::None => ParserLexingPlan::uniform(ParserLexContext::general()),
            Self::PositionSensitive => ParserLexingPlan::for_lexical_text(lexical_text),
            Self::UniformForTest => ParserLexingPlan::uniform(ParserLexContext::string_required()),
        }
    }
}

/// Parser output with optional AST and parser diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseOutput<A, D> {
    /// Parsed AST, absent for unrecoverable parse failures or stub seams.
    pub ast: Option<A>,
    /// Parser diagnostics in parser emission order.
    pub diagnostics: Vec<D>,
}

impl<A, D> ParseOutput<A, D> {
    /// Creates parser output from an optional AST and diagnostics.
    pub fn new(ast: Option<A>, diagnostics: Vec<D>) -> Self {
        Self { ast, diagnostics }
    }
}

pub(crate) mod pipeline {
    /// Carries orchestration’s freshly tokenized input through the generic parser seam.
    pub struct LexedRequest<'a>(pub(crate) super::ParseRequest<'a>);
}

/// Parser seam consumed by frontend orchestration.
pub trait ParserSeam {
    /// AST type returned by the parser seam.
    type Ast;
    /// Diagnostic type returned by the parser seam.
    type Diagnostic;

    /// Returns the parser cache-key version for this seam.
    fn cache_key_version(&self) -> ParserCacheKeyVersion {
        ParserCacheKeyVersion::new(DEFAULT_PARSER_CACHE_KEY_VERSION)
    }

    /// Parses a caller-supplied token stream without assuming lexer provenance.
    fn parse(&self, request: ParseRequest<'_>) -> ParseOutput<Self::Ast, Self::Diagnostic>;

    #[doc(hidden)]
    fn parse_from_lexer(
        &self,
        request: pipeline::LexedRequest<'_>,
    ) -> ParseOutput<Self::Ast, Self::Diagnostic> {
        self.parse(request.0)
    }
}

/// Version tag included in surface-AST cache keys for parser outputs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParserCacheKeyVersion {
    /// Parser cache-key version string.
    pub version: Arc<str>,
}

impl ParserCacheKeyVersion {
    /// Creates a parser cache-key version.
    pub fn new(version: impl Into<Arc<str>>) -> Self {
        Self {
            version: version.into(),
        }
    }
}

/// Parser seam that never produces an AST or diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StubParserSeam;

impl ParserSeam for StubParserSeam {
    type Ast = ();
    type Diagnostic = ();

    fn cache_key_version(&self) -> ParserCacheKeyVersion {
        ParserCacheKeyVersion::new(STUB_PARSER_CACHE_KEY_VERSION)
    }

    fn parse(&self, _request: ParseRequest<'_>) -> ParseOutput<Self::Ast, Self::Diagnostic> {
        ParseOutput {
            ast: None,
            diagnostics: Vec::new(),
        }
    }
}

/// Parser seam that adapts frontend tokens into `mizar-parser`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MizarParserSeam;

impl ParserSeam for MizarParserSeam {
    type Ast = mizar_syntax::SurfaceAst;
    type Diagnostic = mizar_syntax::SyntaxDiagnostic;

    fn cache_key_version(&self) -> ParserCacheKeyVersion {
        ParserCacheKeyVersion::new(MIZAR_PARSER_CACHE_KEY_VERSION)
    }

    fn parse(&self, request: ParseRequest<'_>) -> ParseOutput<Self::Ast, Self::Diagnostic> {
        Self::parse_with(request, mizar_parser::parse)
    }

    fn parse_from_lexer(
        &self,
        request: pipeline::LexedRequest<'_>,
    ) -> ParseOutput<Self::Ast, Self::Diagnostic> {
        Self::parse_with(request.0, mizar_parser::parse_lexed)
    }
}

impl MizarParserSeam {
    fn parse_with(
        request: ParseRequest<'_>,
        parse: fn(mizar_parser::ParseRequest) -> mizar_parser::ParseOutput,
    ) -> ParseOutput<mizar_syntax::SurfaceAst, mizar_syntax::SyntaxDiagnostic> {
        let parser_request = mizar_parser::ParseRequest::new(
            request.tokens.source_id,
            request.parser_inputs.edition,
            request
                .tokens
                .tokens
                .iter()
                .map(parser_token)
                .collect::<Vec<_>>(),
            request
                .parser_inputs
                .operator_fixity
                .entries
                .into_iter()
                .map(parser_fixity)
                .collect(),
        )
        .with_string_required_context(parser_string_required_context(
            request.parser_inputs.string_required_positions,
        ));
        let output = parse(parser_request);
        ParseOutput::new(output.ast, output.diagnostics)
    }
}

fn parser_token(token: &crate::lexing::Token) -> mizar_parser::ParserToken {
    mizar_parser::ParserToken::new(
        parser_token_kind(token.kind),
        token.text.clone(),
        token.span,
    )
}

fn parser_token_kind(kind: TokenKind) -> mizar_parser::ParserTokenKind {
    match kind {
        TokenKind::Identifier => mizar_parser::ParserTokenKind::Identifier,
        TokenKind::ReservedWord => mizar_parser::ParserTokenKind::ReservedWord,
        TokenKind::ReservedSymbol => mizar_parser::ParserTokenKind::ReservedSymbol,
        TokenKind::Numeral => mizar_parser::ParserTokenKind::Numeral,
        TokenKind::LexemeRun => mizar_parser::ParserTokenKind::LexemeRun,
        TokenKind::UserSymbol => mizar_parser::ParserTokenKind::UserSymbol,
        TokenKind::AnnotationMarker => mizar_parser::ParserTokenKind::AnnotationMarker,
        TokenKind::StringLiteral => mizar_parser::ParserTokenKind::StringLiteral,
        TokenKind::ErrorRecovery => mizar_parser::ParserTokenKind::ErrorRecovery,
        _ => mizar_parser::ParserTokenKind::Unknown,
    }
}

fn parser_fixity(entry: OperatorFixityEntry) -> mizar_parser::OperatorFixityEntry {
    let fixity = match entry.fixity {
        OperatorFixity::Prefix => mizar_parser::OperatorFixity::Prefix,
        OperatorFixity::Infix(associativity) => {
            mizar_parser::OperatorFixity::Infix(parser_associativity(associativity))
        }
        OperatorFixity::Postfix => mizar_parser::OperatorFixity::Postfix,
    };
    mizar_parser::OperatorFixityEntry {
        spelling: entry.spelling,
        fixity,
        precedence: entry.precedence,
        active_from: entry.active_from,
    }
}

fn sort_operator_fixity_entries(entries: &mut [OperatorFixityEntry]) {
    entries.sort_by(|left, right| {
        right
            .active_from
            .cmp(&left.active_from)
            .then_with(|| left.spelling.cmp(&right.spelling))
            .then_with(|| {
                operator_fixity_sort_key(left.fixity).cmp(&operator_fixity_sort_key(right.fixity))
            })
            .then_with(|| left.precedence.cmp(&right.precedence))
    });
}

fn dedup_operator_fixity_entries(entries: &mut Vec<OperatorFixityEntry>) {
    entries.dedup_by(|left, right| {
        left.spelling == right.spelling
            && left.fixity == right.fixity
            && left.precedence == right.precedence
            && left.active_from == right.active_from
    });
}

fn operator_fixity_sort_key(fixity: OperatorFixity) -> (u8, u8) {
    match fixity {
        OperatorFixity::Prefix => (0, 0),
        OperatorFixity::Infix(associativity) => (1, operator_associativity_sort_key(associativity)),
        OperatorFixity::Postfix => (2, 0),
    }
}

fn operator_associativity_sort_key(associativity: OperatorAssociativity) -> u8 {
    match associativity {
        OperatorAssociativity::Left => 0,
        OperatorAssociativity::Right => 1,
        OperatorAssociativity::NonAssociative => 2,
    }
}

fn parser_associativity(
    associativity: OperatorAssociativity,
) -> mizar_parser::OperatorAssociativity {
    match associativity {
        OperatorAssociativity::Left => mizar_parser::OperatorAssociativity::Left,
        OperatorAssociativity::Right => mizar_parser::OperatorAssociativity::Right,
        OperatorAssociativity::NonAssociative => {
            mizar_parser::OperatorAssociativity::NonAssociative
        }
    }
}

fn frontend_operator_fixity(fixity: ExportedOperatorFixity) -> OperatorFixity {
    match fixity {
        ExportedOperatorFixity::Prefix => OperatorFixity::Prefix,
        ExportedOperatorFixity::Infix(associativity) => {
            OperatorFixity::Infix(frontend_operator_associativity(associativity))
        }
        ExportedOperatorFixity::Postfix => OperatorFixity::Postfix,
    }
}

fn frontend_operator_associativity(
    associativity: ExportedOperatorAssociativity,
) -> OperatorAssociativity {
    match associativity {
        ExportedOperatorAssociativity::Left => OperatorAssociativity::Left,
        ExportedOperatorAssociativity::Right => OperatorAssociativity::Right,
        ExportedOperatorAssociativity::NonAssociative => OperatorAssociativity::NonAssociative,
    }
}

fn parser_string_required_context(
    context: StringRequiredContext,
) -> mizar_parser::StringRequiredContext {
    match context {
        StringRequiredContext::None => mizar_parser::StringRequiredContext::None,
        StringRequiredContext::PositionSensitive => mizar_parser::StringRequiredContext::None,
        StringRequiredContext::UniformForTest => {
            mizar_parser::StringRequiredContext::UniformForTest
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        MizarParserSeam, OperatorAssociativity, OperatorFixity, OperatorFixityEntry,
        OperatorFixityTable, ParseRequest, ParserInputs, ParserSeam, StringRequiredContext,
        StubParserSeam,
    };
    use crate::lexical_env::{
        ActiveLexicalEnvironment, ExportRank, ExportedOperatorAssociativity,
        ExportedOperatorFixity, ExportedOperatorMetadata, ExportedSymbolShape,
    };
    use crate::lexical_env::{
        LexicalSummaryFingerprint, LocalLexicalDeclarations, ModuleId, ModuleLexicalSummary,
        ResolvedImport, SymbolId, UserSymbolArity, UserSymbolKind,
    };
    use crate::lexing::{
        ParserLexContext, ParserLexingPlan, ScopeView, Token, TokenKind, TokenStream,
    };
    use mizar_session::{
        BuildSnapshotId, Edition, Hash, InMemorySessionIdAllocator, SessionIdAllocator,
        SourceAnchor, SourceId, SourceRange,
    };
    use mizar_syntax::{
        SurfaceNodeKind, SurfaceOperatorAssociativity, SurfaceTokenKind, SyntaxDiagnosticCode,
        SyntaxRecoveryKind,
    };
    use std::sync::Arc;

    #[test]
    fn parser_inputs_carry_edition_and_skip_non_operator_symbols() {
        let edition = Edition::new("2026");
        let environment = environment_with_imported_symbol("++");

        let inputs = ParserInputs::from_active_environment(edition.clone(), &environment);

        assert_eq!(inputs.edition, edition);
        assert!(inputs.operator_fixity.is_empty());
        assert_eq!(
            inputs.string_required_positions,
            StringRequiredContext::PositionSensitive
        );
        assert_eq!(
            inputs.string_required_positions.parser_lex_context(),
            ParserLexContext::general()
        );
    }

    #[test]
    fn parser_inputs_copy_operator_fixity_from_active_environment() {
        let environment = environment_with_exported_symbols(vec![
            exported_symbol(
                "++",
                "fixture.plus",
                UserSymbolArity::exact(2),
                Some(ExportedOperatorMetadata {
                    fixity: ExportedOperatorFixity::Infix(ExportedOperatorAssociativity::Left),
                    precedence: 50,
                }),
            ),
            exported_symbol(
                "~",
                "fixture.neg",
                UserSymbolArity::exact(1),
                Some(ExportedOperatorMetadata {
                    fixity: ExportedOperatorFixity::Prefix,
                    precedence: 70,
                }),
            ),
            exported_symbol(
                "!",
                "fixture.factorial",
                UserSymbolArity::exact(1),
                Some(ExportedOperatorMetadata {
                    fixity: ExportedOperatorFixity::Postfix,
                    precedence: 90,
                }),
            ),
            exported_symbol(
                "ignored",
                "fixture.ignored",
                UserSymbolArity::exact(1),
                None,
            ),
        ]);

        let inputs = ParserInputs::from_active_environment(Edition::new("2026"), &environment);

        assert_eq!(
            inputs.operator_fixity.entries,
            vec![
                OperatorFixityEntry {
                    spelling: Arc::<str>::from("!"),
                    fixity: OperatorFixity::Postfix,
                    precedence: 90,
                    active_from: 0,
                },
                OperatorFixityEntry {
                    spelling: Arc::<str>::from("++"),
                    fixity: OperatorFixity::Infix(OperatorAssociativity::Left),
                    precedence: 50,
                    active_from: 0,
                },
                OperatorFixityEntry {
                    spelling: Arc::<str>::from("~"),
                    fixity: OperatorFixity::Prefix,
                    precedence: 70,
                    active_from: 0,
                },
            ]
        );
    }

    #[test]
    fn parser_inputs_copy_local_operator_fixity_with_mapped_activation() {
        let source = concat!(
            "func Plus: +(x, y) -> set;\n",
            "infix_operator(\"+\", left, 80);\n",
            "a + b;\n"
        );
        let raw = mizar_lexer::scan_raw(source).expect("source should raw scan");
        let locals =
            mizar_lexer::collect_local_lexical_declarations(&raw, ModuleId::new("fixture.current"));
        let environment = environment_without_imports();
        let lexical_activation = locals.operator_declarations[0].activation_start;

        let inputs = ParserInputs::try_from_active_environment_and_local_declarations(
            Edition::new("2026"),
            &environment,
            &locals,
            |position| Ok::<usize, ()>(position + 100),
        )
        .expect("activation mapping should succeed");

        assert_eq!(
            inputs.operator_fixity.entries,
            vec![OperatorFixityEntry {
                spelling: Arc::<str>::from("+"),
                fixity: OperatorFixity::Infix(OperatorAssociativity::Left),
                precedence: 80,
                active_from: lexical_activation + 100,
            }]
        );
    }

    #[test]
    fn parser_inputs_map_local_functor_defaults_without_resolver_state() {
        let source = concat!(
            "definition\n",
            "let X, Y be set;\n",
            "func PrefixDef: local_prefix X -> set equals X;\n",
            "func InfixDef: X local_join Y -> set equals X;\n",
            "end;\n"
        );
        let raw = mizar_lexer::scan_raw(source).expect("source should raw scan");
        let locals =
            mizar_lexer::collect_local_lexical_declarations(&raw, ModuleId::new("fixture.current"));
        let environment = environment_without_imports();
        let activation = |spelling: &str| {
            locals
                .user_symbols
                .iter()
                .find(|declaration| declaration.spelling == spelling)
                .expect("local functor declaration")
                .activation_start
        };

        let inputs = ParserInputs::try_from_active_environment_and_local_declarations(
            Edition::new("2026"),
            &environment,
            &locals,
            |position| Ok::<usize, ()>(position + 100),
        )
        .expect("activation mapping should succeed");

        assert_eq!(
            inputs.operator_fixity.entries,
            vec![
                OperatorFixityEntry {
                    spelling: Arc::<str>::from("local_join"),
                    fixity: OperatorFixity::Infix(OperatorAssociativity::NonAssociative),
                    precedence: 64,
                    active_from: activation("local_join") + 100,
                },
                OperatorFixityEntry {
                    spelling: Arc::<str>::from("local_prefix"),
                    fixity: OperatorFixity::Prefix,
                    precedence: 64,
                    active_from: activation("local_prefix") + 100,
                },
            ]
        );
    }

    #[test]
    fn uniform_test_string_context_maps_to_string_required_lexer_context() {
        assert_eq!(
            StringRequiredContext::UniformForTest.parser_lex_context(),
            ParserLexContext::string_required()
        );
    }

    #[test]
    fn position_sensitive_string_context_builds_parser_lexing_plan() {
        let plan = StringRequiredContext::PositionSensitive
            .parser_lexing_plan("@[label(\"name\")]\n\"symbol\"");

        assert_eq!(plan.default_context, ParserLexContext::general());
        assert_eq!(plan.contexts.len(), 1);
        assert_eq!(plan.contexts[0].range.start, "@[label(".len());
        assert_eq!(plan.contexts[0].range.end, "@[label(\"name\"".len());
        assert_eq!(
            plan.contexts[0].context,
            ParserLexContext::string_required()
        );
    }

    #[test]
    fn stub_parser_seam_returns_no_ast_and_no_diagnostics() {
        let environment = environment_without_imports();
        let inputs = ParserInputs::from_active_environment(Edition::new("2026"), &environment);
        let tokens = empty_token_stream(source_id(1));
        let seam = StubParserSeam;

        let output = seam.parse(ParseRequest::new(&tokens, inputs));

        assert_eq!(output.ast, None);
        assert!(output.diagnostics.is_empty());
    }

    fn parse_supplied(
        tokens: Vec<Token>,
    ) -> super::ParseOutput<mizar_syntax::SurfaceAst, mizar_syntax::SyntaxDiagnostic> {
        let stream = token_stream(tokens[0].span.source_id, tokens);
        let inputs = ParserInputs::new(
            Edition::new("2026"),
            OperatorFixityTable::empty(),
            StringRequiredContext::None,
        );
        MizarParserSeam.parse(ParseRequest::new(&stream, inputs))
    }

    fn supplied_lemma(id: SourceId, start: usize, label: &str) -> [Token; 7] {
        use TokenKind::{Identifier, Numeral, ReservedSymbol, ReservedWord};
        let colon = start + 6 + label.len();
        [
            token(id, ReservedWord, "lemma", start, start + 5),
            token(id, Identifier, label, start + 6, colon),
            token(id, ReservedSymbol, ":", colon, colon + 1),
            token(id, Numeral, "0", colon + 2, colon + 3),
            token(id, ReservedSymbol, "=", colon + 4, colon + 5),
            token(id, Numeral, "0", colon + 6, colon + 7),
            token(id, ReservedSymbol, ";", colon + 7, colon + 8),
        ]
    }

    #[test]
    fn supplied_zero_width_name_in_definition_preserves_placeholder_and_lemma() {
        let id = source_id(1);
        let mut tokens = vec![
            token(id, TokenKind::ReservedWord, "definition", 0, 10),
            token(id, TokenKind::Identifier, "conditional", 11, 11),
        ];
        tokens.extend(supplied_lemma(id, 12, "A"));
        tokens.push(token(id, TokenKind::ReservedWord, "end", 28, 31));
        tokens.push(token(id, TokenKind::ReservedSymbol, ";", 31, 32));
        let output = parse_supplied(tokens);
        assert!(output.diagnostics.is_empty());
        let ast = output.ast.unwrap();
        let block = ast
            .nodes()
            .iter()
            .find(|n| n.kind == SurfaceNodeKind::DefinitionBlockItem)
            .unwrap();
        assert_eq!((block.range.start, block.range.end), (0, 32));
        let contents = block
            .children
            .iter()
            .map(|&child| ast.node(child).unwrap())
            .filter(|n| !matches!(n.kind, SurfaceNodeKind::Token(_)))
            .map(|n| (&n.kind, n.range.start, n.range.end))
            .collect::<Vec<_>>();
        assert_eq!(
            contents,
            [
                (&SurfaceNodeKind::PlaceholderItem, 11, 11),
                (&SurfaceNodeKind::LemmaItem, 12, 27)
            ]
        );
    }

    #[test]
    fn supplied_truncated_lemma_preserves_generic_error_and_missing_semicolon() {
        let id = source_id(1);
        let output = parse_supplied(vec![
            token(id, TokenKind::Identifier, "conditional", 0, 0),
            token(id, TokenKind::ReservedWord, "lemma", 1, 6),
        ]);
        assert_eq!(output.diagnostics.len(), 2);
        let first = &output.diagnostics[0];
        assert_eq!(first.code, SyntaxDiagnosticCode::UnexpectedTopLevelToken);
        assert_eq!(
            first.message.as_ref(),
            "unexpected token while parsing top-level module item"
        );
        assert_eq!((first.primary.start, first.primary.end), (0, 0));
        let last = &output.diagnostics[1];
        assert_eq!(last.code, SyntaxDiagnosticCode::MissingSemicolon);
        assert_eq!((last.primary.start, last.primary.end), (6, 6));
    }

    #[test]
    fn supplied_conditional_prefix_preserves_both_lemmas() {
        use TokenKind::{Identifier, ReservedWord, UserSymbol};
        let id = source_id(1);
        for (kind, backing) in [
            (Identifier, "conditioned"),
            (UserSymbol, "conditioned"),
            (Identifier, ""),
            (UserSymbol, ""),
            (ReservedWord, "conditional"),
        ] {
            // Only the range of the illustrative backing text reaches the seam.
            let prefix = token(id, kind, "conditional", 0, backing.len());
            let span = prefix.span;
            let mut tokens = vec![prefix];
            let end = backing.len() + " lemma A: 0 = 0;".len();
            tokens.extend(supplied_lemma(id, backing.len() + 1, "A"));
            tokens.extend(supplied_lemma(id, end + 1, "OK"));
            let output = parse_supplied(tokens);
            let ast = output.ast.unwrap();
            let list = ast
                .nodes()
                .iter()
                .find(|n| n.kind == SurfaceNodeKind::ItemList)
                .unwrap();
            let mut items = list.children.iter().map(|&child| ast.node(child).unwrap());
            let start = if kind == ReservedWord {
                assert!(output.diagnostics.is_empty());
                0
            } else {
                assert_eq!(
                    output.diagnostics,
                    [mizar_syntax::SyntaxDiagnostic::new(
                        SyntaxDiagnosticCode::UnexpectedTopLevelToken,
                        "unexpected token while parsing top-level module item",
                        span,
                    )
                    .with_recovery_note("skip tokens until the next top-level item boundary")]
                );
                let skip = items.next().unwrap();
                assert_eq!(
                    skip.kind,
                    SurfaceNodeKind::ErrorRecovery(SyntaxRecoveryKind::SkippedToken)
                );
                assert_eq!(skip.range, span);
                backing.len() + 1
            };
            let last = end + " lemma OK: 0 = 0;".len();
            for (start, end) in [(start, end), (end + 1, last)] {
                let lemma = items.next().unwrap();
                assert_eq!(lemma.kind, SurfaceNodeKind::LemmaItem);
                assert_eq!((lemma.range.start, lemma.range.end), (start, end));
            }
            assert!(items.next().is_none());
        }
    }

    #[test]
    fn real_parser_seam_returns_surface_ast_with_preserved_token_order_and_ranges() {
        let source_id = source_id(2);
        let tokens = token_stream(
            source_id,
            vec![
                token(source_id, TokenKind::Identifier, "alpha", 0, 5),
                token(source_id, TokenKind::ReservedSymbol, ";", 5, 6),
                token(source_id, TokenKind::Identifier, "beta", 7, 11),
            ],
        );
        let inputs = ParserInputs::new(
            Edition::new("2026"),
            OperatorFixityTable::empty(),
            StringRequiredContext::None,
        );
        let seam = MizarParserSeam;

        let output = seam.parse(ParseRequest::new(&tokens, inputs));

        assert!(output.diagnostics.is_empty());
        let ast = output
            .ast
            .expect("real parser seam should return SurfaceAst");
        assert_eq!(ast.token_texts(), vec!["alpha", ";", "beta"]);
        let ranges = ast
            .token_nodes()
            .iter()
            .map(|id| ast.node(*id).unwrap().range)
            .collect::<Vec<_>>();
        assert_eq!(
            ranges,
            vec![
                SourceRange {
                    source_id,
                    start: 0,
                    end: 5,
                },
                SourceRange {
                    source_id,
                    start: 5,
                    end: 6,
                },
                SourceRange {
                    source_id,
                    start: 7,
                    end: 11,
                },
            ]
        );
    }

    #[test]
    fn real_parser_seam_accepts_then_compact_without_justification_under_v7() {
        let source_id = source_id(34);
        let tokens = token_stream(
            source_id,
            vec![
                token(source_id, TokenKind::ReservedWord, "then", 0, 4),
                token(source_id, TokenKind::Identifier, "A", 5, 6),
                token(source_id, TokenKind::ReservedSymbol, ":", 6, 7),
                token(source_id, TokenKind::Identifier, "x", 8, 9),
                token(source_id, TokenKind::ReservedSymbol, "=", 10, 11),
                token(source_id, TokenKind::Identifier, "x", 12, 13),
                token(source_id, TokenKind::ReservedSymbol, ";", 13, 14),
            ],
        );
        let inputs = ParserInputs::new(
            Edition::new("2026"),
            OperatorFixityTable::empty(),
            StringRequiredContext::None,
        );
        let seam = MizarParserSeam;

        let output = seam.parse(ParseRequest::new(&tokens, inputs));

        assert!(output.diagnostics.is_empty(), "{:#?}", output.diagnostics);
        let ast = output
            .ast
            .expect("then compact statement should keep an AST");
        let then_statement = ast
            .nodes()
            .iter()
            .find(|node| matches!(node.kind, SurfaceNodeKind::ThenStatement))
            .expect("then wrapper should be present");
        let compact = then_statement
            .children
            .iter()
            .filter_map(|child| ast.node(*child))
            .find(|node| matches!(node.kind, SurfaceNodeKind::CompactStatement))
            .expect("then wrapper should own a compact statement");
        assert_eq!(
            then_statement.range,
            SourceRange {
                source_id,
                start: 0,
                end: 14,
            }
        );
        assert_eq!(
            compact.range,
            SourceRange {
                source_id,
                start: 5,
                end: 14,
            }
        );
        assert!(
            compact
                .children
                .iter()
                .filter_map(|child| ast.node(*child))
                .all(|node| !matches!(node.kind, SurfaceNodeKind::JustificationClause))
        );
        assert_eq!(
            seam.cache_key_version().version.as_ref(),
            "mizar-parser/surface-ast-v38"
        );
    }

    #[test]
    fn real_parser_seam_accepts_dependent_mode_follow_under_v7() {
        let source_id = source_id(35);
        let tokens = token_stream(
            source_id,
            vec![
                token(source_id, TokenKind::ReservedWord, "theorem", 0, 7),
                token(source_id, TokenKind::Identifier, "T", 8, 9),
                token(source_id, TokenKind::ReservedSymbol, ":", 9, 10),
                token(source_id, TokenKind::ReservedWord, "for", 11, 14),
                token(source_id, TokenKind::Identifier, "X", 15, 16),
                token(source_id, TokenKind::ReservedWord, "being", 17, 22),
                token(source_id, TokenKind::ReservedWord, "set", 23, 26),
                token(source_id, TokenKind::ReservedWord, "for", 27, 30),
                token(source_id, TokenKind::Identifier, "y", 31, 32),
                token(source_id, TokenKind::ReservedWord, "being", 33, 38),
                token(source_id, TokenKind::UserSymbol, "ParamMode", 39, 48),
                token(source_id, TokenKind::ReservedWord, "of", 49, 51),
                token(source_id, TokenKind::Identifier, "X", 52, 53),
                token(source_id, TokenKind::ReservedWord, "holds", 54, 59),
                token(source_id, TokenKind::Identifier, "y", 60, 61),
                token(source_id, TokenKind::ReservedSymbol, "=", 62, 63),
                token(source_id, TokenKind::Identifier, "y", 64, 65),
                token(source_id, TokenKind::ReservedSymbol, ";", 65, 66),
            ],
        );
        let inputs = ParserInputs::new(
            Edition::new("2026"),
            OperatorFixityTable::empty(),
            StringRequiredContext::None,
        );
        let seam = MizarParserSeam;

        let output = seam.parse(ParseRequest::new(&tokens, inputs));

        assert!(output.diagnostics.is_empty(), "{:#?}", output.diagnostics);
        let ast = output
            .ast
            .expect("dependent-mode use should keep an AST through the real seam");
        assert_eq!(
            ast.nodes()
                .iter()
                .filter(|node| matches!(node.kind, SurfaceNodeKind::TypeArguments))
                .count(),
            1
        );
        assert_eq!(
            seam.cache_key_version().version.as_ref(),
            "mizar-parser/surface-ast-v38"
        );
        assert_ne!(
            seam.cache_key_version().version.as_ref(),
            "mizar-parser/surface-ast-v5",
            "dependent-mode follow semantics must not reuse the historical v5 namespace"
        );
    }

    #[test]
    fn real_parser_seam_exposes_module_skeleton_shape() {
        let source_id = source_id(30);
        let tokens = token_stream(
            source_id,
            vec![
                token(source_id, TokenKind::ReservedWord, "theorem", 0, 7),
                token(source_id, TokenKind::Identifier, "T", 8, 9),
                token(source_id, TokenKind::ReservedSymbol, ";", 9, 10),
            ],
        );
        let inputs = ParserInputs::new(
            Edition::new("2026"),
            OperatorFixityTable::empty(),
            StringRequiredContext::None,
        );
        let seam = MizarParserSeam;

        let output = seam.parse(ParseRequest::new(&tokens, inputs));

        assert!(output.diagnostics.is_empty());
        let ast = output
            .ast
            .expect("real parser seam should return SurfaceAst");
        let compilation_unit = ast
            .nodes()
            .iter()
            .find(|node| matches!(node.kind, SurfaceNodeKind::CompilationUnit))
            .expect("module skeleton should include a compilation unit");
        assert_eq!(compilation_unit.children.len(), 1);
        let item_list = ast.node(compilation_unit.children[0]).unwrap();
        assert!(matches!(item_list.kind, SurfaceNodeKind::ItemList));
        assert_eq!(item_list.children.len(), 1);
        let item = ast.node(item_list.children[0]).unwrap();
        assert!(matches!(item.kind, SurfaceNodeKind::PlaceholderItem));
        assert_eq!(
            item.range,
            SourceRange {
                source_id,
                start: 0,
                end: 10,
            }
        );
    }

    #[test]
    fn real_parser_seam_preserves_token_kind_adaptation() {
        let source_id = source_id(3);
        let tokens = token_stream(
            source_id,
            vec![
                token(source_id, TokenKind::Identifier, "alpha", 0, 5),
                token(source_id, TokenKind::ReservedWord, "and", 6, 9),
                token(source_id, TokenKind::ReservedSymbol, ";", 9, 10),
                token(source_id, TokenKind::Numeral, "42", 11, 13),
                token(source_id, TokenKind::LexemeRun, "raw", 14, 17),
                token(source_id, TokenKind::UserSymbol, "++", 18, 20),
                token(source_id, TokenKind::StringLiteral, "\"x\"", 21, 24),
            ],
        );
        let inputs = ParserInputs::new(
            Edition::new("2026"),
            OperatorFixityTable::empty(),
            StringRequiredContext::None,
        );
        let seam = MizarParserSeam;

        let output = seam.parse(ParseRequest::new(&tokens, inputs));

        assert!(output.diagnostics.is_empty());
        let ast = output
            .ast
            .expect("real parser seam should return SurfaceAst");
        let kinds = ast
            .token_nodes()
            .iter()
            .map(|id| match &ast.node(*id).unwrap().kind {
                SurfaceNodeKind::Token(token) => token.kind,
                other => panic!("expected token node, got {other:?}"),
            })
            .collect::<Vec<_>>();
        assert_eq!(
            kinds,
            vec![
                SurfaceTokenKind::Identifier,
                SurfaceTokenKind::ReservedWord,
                SurfaceTokenKind::ReservedSymbol,
                SurfaceTokenKind::Numeral,
                SurfaceTokenKind::LexemeRun,
                SurfaceTokenKind::UserSymbol,
                SurfaceTokenKind::StringLiteral,
            ]
        );
    }

    #[test]
    fn real_parser_seam_preserves_error_recovery_tokens_and_diagnostics() {
        let source_id = source_id(4);
        let tokens = token_stream(
            source_id,
            vec![token(source_id, TokenKind::ErrorRecovery, "@", 4, 5)],
        );
        let inputs = ParserInputs::new(
            Edition::new("2026"),
            OperatorFixityTable::empty(),
            StringRequiredContext::None,
        );
        let seam = MizarParserSeam;

        let output = seam.parse(ParseRequest::new(&tokens, inputs));

        assert_eq!(output.diagnostics.len(), 1);
        assert_eq!(
            output.diagnostics[0].code,
            SyntaxDiagnosticCode::UnexpectedErrorToken
        );
        assert_eq!(
            output.diagnostics[0].primary,
            SourceRange {
                source_id,
                start: 4,
                end: 5,
            }
        );
        let ast = output
            .ast
            .expect("real parser seam should preserve recovered token streams");
        assert_eq!(ast.token_texts(), vec!["@"]);
        let node = ast.node(ast.token_nodes()[0]).unwrap();
        assert!(node.recovered);
        assert_eq!(
            node.range,
            SourceRange {
                source_id,
                start: 4,
                end: 5,
            }
        );
        let SurfaceNodeKind::Token(token) = &node.kind else {
            panic!("expected recovered token node");
        };
        assert_eq!(token.kind, SurfaceTokenKind::ErrorRecovery);
        assert_eq!(token.text.as_ref(), "@");
    }

    #[test]
    fn real_parser_seam_preserves_missing_end_recovery_nodes() {
        let source_id = source_id(9);
        let tokens = token_stream(
            source_id,
            vec![
                token(source_id, TokenKind::ReservedWord, "definition", 0, 10),
                token(source_id, TokenKind::ReservedWord, "theorem", 11, 18),
            ],
        );
        let inputs = ParserInputs::new(
            Edition::new("2026"),
            OperatorFixityTable::empty(),
            StringRequiredContext::None,
        );
        let seam = MizarParserSeam;

        let output = seam.parse(ParseRequest::new(&tokens, inputs));

        assert_eq!(output.diagnostics.len(), 2);
        let diagnostic = &output.diagnostics[0];
        assert_eq!(diagnostic.code, SyntaxDiagnosticCode::MissingEnd);
        assert_eq!(
            diagnostic.message.as_ref(),
            "missing `end` for `definition` block"
        );
        assert_eq!(
            diagnostic.primary,
            SourceRange {
                source_id,
                start: 18,
                end: 18,
            }
        );
        assert_eq!(
            diagnostic.secondary,
            vec![SourceAnchor::Range(SourceRange {
                source_id,
                start: 0,
                end: 10,
            })]
        );
        assert_eq!(
            diagnostic.recovery_note.as_deref(),
            Some("insert `end` before this synchronization point")
        );
        let semicolon = &output.diagnostics[1];
        assert_eq!(semicolon.code, SyntaxDiagnosticCode::MissingSemicolon);
        assert_eq!(
            semicolon.primary,
            SourceRange {
                source_id,
                start: 18,
                end: 18,
            }
        );
        let ast = output
            .ast
            .expect("real parser seam should preserve recovered AST");
        let (recovery_index, recovery_node) = ast
            .nodes()
            .iter()
            .enumerate()
            .find(|(_, node)| {
                matches!(
                    &node.kind,
                    SurfaceNodeKind::ErrorRecovery(SyntaxRecoveryKind::MissingEnd)
                )
            })
            .expect("missing end recovery node should pass through unchanged");
        assert!(recovery_node.recovered);
        assert_eq!(
            recovery_node.range,
            SourceRange {
                source_id,
                start: 18,
                end: 18,
            }
        );
        assert!(recovery_node.children.is_empty());
        let root = ast.root().expect("recovered AST should have a root");
        assert!(
            ast.node(root)
                .unwrap()
                .children
                .iter()
                .any(|child| child.index() == recovery_index),
            "missing end recovery node should remain root-reachable"
        );
    }

    #[test]
    fn real_parser_seam_preserves_nested_missing_end_recovery_nodes() {
        let source_id = source_id(15);
        let tokens = token_stream(
            source_id,
            vec![
                token(source_id, TokenKind::ReservedWord, "definition", 0, 10),
                token(source_id, TokenKind::ReservedWord, "algorithm", 11, 20),
                token(source_id, TokenKind::ReservedWord, "end", 21, 24),
            ],
        );
        let inputs = ParserInputs::new(
            Edition::new("2026"),
            OperatorFixityTable::empty(),
            StringRequiredContext::None,
        );
        let seam = MizarParserSeam;

        let output = seam.parse(ParseRequest::new(&tokens, inputs));

        assert_eq!(output.diagnostics.len(), 2);
        let diagnostic = &output.diagnostics[0];
        assert_eq!(diagnostic.code, SyntaxDiagnosticCode::MissingEnd);
        assert_eq!(
            diagnostic.primary,
            SourceRange {
                source_id,
                start: 24,
                end: 24,
            }
        );
        assert_eq!(
            diagnostic.secondary,
            vec![SourceAnchor::Range(SourceRange {
                source_id,
                start: 0,
                end: 10,
            })]
        );
        let ast = output
            .ast
            .expect("nested missing end recovery should preserve an AST");
        let semicolon = &output.diagnostics[1];
        assert_eq!(semicolon.code, SyntaxDiagnosticCode::MissingSemicolon);
        assert_eq!(
            semicolon.primary,
            SourceRange {
                source_id,
                start: 24,
                end: 24,
            }
        );
        let (recovery_index, recovery_node) = ast
            .nodes()
            .iter()
            .enumerate()
            .find(|(_, node)| {
                matches!(
                    &node.kind,
                    SurfaceNodeKind::ErrorRecovery(SyntaxRecoveryKind::MissingEnd)
                )
            })
            .expect("nested missing end recovery node should pass through unchanged");
        assert!(recovery_node.recovered);
        assert!(recovery_node.children.is_empty());
        let root = ast.root().expect("recovered AST should have a root");
        assert!(
            ast.node(root)
                .unwrap()
                .children
                .iter()
                .any(|child| child.index() == recovery_index),
            "nested missing end recovery node should remain root-reachable"
        );
    }

    #[test]
    fn real_parser_seam_preserves_unrecoverable_none_ast() {
        let source_id = source_id(10);
        let tokens = token_stream(
            source_id,
            vec![token(source_id, TokenKind::ReservedWord, "end", 0, 3)],
        );
        let inputs = ParserInputs::new(
            Edition::new("2026"),
            OperatorFixityTable::empty(),
            StringRequiredContext::None,
        );
        let seam = MizarParserSeam;

        let output = seam.parse(ParseRequest::new(&tokens, inputs));

        assert!(output.ast.is_none());
        assert_eq!(output.diagnostics.len(), 1);
        let diagnostic = &output.diagnostics[0];
        assert_eq!(diagnostic.code, SyntaxDiagnosticCode::UnrecoverableInput);
        assert_eq!(
            diagnostic.message.as_ref(),
            "`end` has no matching block opener"
        );
        assert_eq!(
            diagnostic.primary,
            SourceRange {
                source_id,
                start: 0,
                end: 3,
            }
        );
        assert_eq!(
            diagnostic.recovery_note.as_deref(),
            Some("remove the stray `end` or add a matching block opener before it")
        );
    }

    #[test]
    fn real_parser_seam_forwards_string_required_context() {
        let source_id = source_id(11);
        let tokens = token_stream(
            source_id,
            vec![token(
                source_id,
                TokenKind::Identifier,
                "not_a_string",
                0,
                12,
            )],
        );
        let inputs = ParserInputs::new(
            Edition::new("2026"),
            OperatorFixityTable::empty(),
            StringRequiredContext::UniformForTest,
        );
        let seam = MizarParserSeam;

        let output = seam.parse(ParseRequest::new(&tokens, inputs));

        assert_eq!(output.diagnostics.len(), 1);
        let diagnostic = &output.diagnostics[0];
        assert_eq!(diagnostic.code, SyntaxDiagnosticCode::MissingStringLiteral);
        assert_eq!(
            diagnostic.message.as_ref(),
            "expected string literal at this grammar position"
        );
        assert_eq!(
            diagnostic.primary,
            SourceRange {
                source_id,
                start: 0,
                end: 12,
            }
        );
        assert_eq!(
            diagnostic.recovery_note.as_deref(),
            Some("insert a string literal before continuing")
        );
        let ast = output
            .ast
            .expect("missing string literal should recover an AST");
        let (recovery_index, recovery_node) = ast
            .nodes()
            .iter()
            .enumerate()
            .find(|(_, node)| {
                matches!(
                    &node.kind,
                    SurfaceNodeKind::ErrorRecovery(SyntaxRecoveryKind::MissingStringLiteral)
                )
            })
            .expect("missing string recovery node should pass through unchanged");
        assert!(recovery_node.recovered);
        assert_eq!(
            recovery_node.range,
            SourceRange {
                source_id,
                start: 0,
                end: 0,
            }
        );
        let root = ast.root().expect("recovered AST should have a root");
        assert!(
            ast.node(root)
                .unwrap()
                .children
                .iter()
                .any(|child| child.index() == recovery_index),
            "missing string recovery node should remain root-reachable"
        );
    }

    #[test]
    fn real_parser_seam_passes_operator_fixity_to_pratt_parser() {
        let source_id = source_id(5);
        let tokens = token_stream(
            source_id,
            vec![
                token(source_id, TokenKind::Identifier, "a", 0, 1),
                token(source_id, TokenKind::UserSymbol, "++", 2, 4),
                token(source_id, TokenKind::Identifier, "b", 5, 6),
                token(source_id, TokenKind::UserSymbol, "**", 7, 9),
                token(source_id, TokenKind::Identifier, "c", 10, 11),
            ],
        );
        let inputs = ParserInputs::new(
            Edition::new("2026"),
            OperatorFixityTable {
                entries: vec![
                    OperatorFixityEntry {
                        spelling: Arc::<str>::from("++"),
                        fixity: OperatorFixity::Infix(OperatorAssociativity::Left),
                        precedence: 10,
                        active_from: 0,
                    },
                    OperatorFixityEntry {
                        spelling: Arc::<str>::from("**"),
                        fixity: OperatorFixity::Infix(OperatorAssociativity::Right),
                        precedence: 20,
                        active_from: 0,
                    },
                ],
            },
            StringRequiredContext::None,
        );
        let seam = MizarParserSeam;

        let output = seam.parse(ParseRequest::new(&tokens, inputs));

        assert!(output.diagnostics.is_empty());
        let ast = output
            .ast
            .expect("real parser seam should return SurfaceAst");
        let root = ast
            .expression_root()
            .expect("fixity should build an expression");
        let SurfaceNodeKind::InfixExpression(root_operator) = &ast.node(root).unwrap().kind else {
            panic!("expected infix expression root");
        };
        assert_eq!(root_operator.spelling.as_ref(), "++");
        assert_eq!(root_operator.precedence, 10);
        assert_eq!(
            root_operator.associativity,
            SurfaceOperatorAssociativity::Left
        );
        let right = ast.node(root).unwrap().children[2];
        let SurfaceNodeKind::InfixExpression(right_operator) = &ast.node(right).unwrap().kind
        else {
            panic!("expected higher-precedence right expression");
        };
        assert_eq!(right_operator.spelling.as_ref(), "**");
        assert_eq!(right_operator.precedence, 20);
        assert_eq!(
            right_operator.associativity,
            SurfaceOperatorAssociativity::Right
        );
    }

    #[test]
    fn real_parser_seam_forwards_operator_fixity_activation() {
        let source_id = source_id(31);
        let tokens = token_stream(
            source_id,
            vec![
                token(source_id, TokenKind::Identifier, "a", 0, 1),
                token(source_id, TokenKind::UserSymbol, "++", 2, 4),
                token(source_id, TokenKind::Identifier, "b", 5, 6),
            ],
        );
        let inputs = ParserInputs::new(
            Edition::new("2026"),
            OperatorFixityTable {
                entries: vec![OperatorFixityEntry {
                    spelling: Arc::<str>::from("++"),
                    fixity: OperatorFixity::Infix(OperatorAssociativity::Left),
                    precedence: 10,
                    active_from: 5,
                }],
            },
            StringRequiredContext::None,
        );
        let seam = MizarParserSeam;

        let output = seam.parse(ParseRequest::new(&tokens, inputs));

        let ast = output
            .ast
            .expect("real parser seam should return SurfaceAst");
        assert!(
            ast.expression_root().is_none(),
            "future operator metadata must not affect an earlier token"
        );
    }

    #[test]
    fn real_parser_seam_forwards_right_associativity() {
        let source_id = source_id(6);
        let tokens = token_stream(
            source_id,
            vec![
                token(source_id, TokenKind::Identifier, "a", 0, 1),
                token(source_id, TokenKind::UserSymbol, "**", 2, 4),
                token(source_id, TokenKind::Identifier, "b", 5, 6),
                token(source_id, TokenKind::UserSymbol, "**", 7, 9),
                token(source_id, TokenKind::Identifier, "c", 10, 11),
            ],
        );
        let inputs = ParserInputs::new(
            Edition::new("2026"),
            OperatorFixityTable {
                entries: vec![OperatorFixityEntry {
                    spelling: Arc::<str>::from("**"),
                    fixity: OperatorFixity::Infix(OperatorAssociativity::Right),
                    precedence: 20,
                    active_from: 0,
                }],
            },
            StringRequiredContext::None,
        );
        let seam = MizarParserSeam;

        let output = seam.parse(ParseRequest::new(&tokens, inputs));

        assert!(output.diagnostics.is_empty());
        let ast = output
            .ast
            .expect("real parser seam should return SurfaceAst");
        let root = ast
            .expression_root()
            .expect("fixity should build an expression");
        let SurfaceNodeKind::InfixExpression(root_operator) = &ast.node(root).unwrap().kind else {
            panic!("expected infix expression root");
        };
        assert_eq!(root_operator.spelling.as_ref(), "**");
        assert_eq!(root_operator.precedence, 20);
        assert_eq!(
            root_operator.associativity,
            SurfaceOperatorAssociativity::Right
        );
        let right = ast.node(root).unwrap().children[2];
        let SurfaceNodeKind::InfixExpression(right_operator) = &ast.node(right).unwrap().kind
        else {
            panic!("expected right-associative child expression");
        };
        assert_eq!(right_operator.spelling.as_ref(), "**");
        assert_eq!(right_operator.precedence, 20);
        assert_eq!(
            right_operator.associativity,
            SurfaceOperatorAssociativity::Right
        );
    }

    #[test]
    fn real_parser_seam_forwards_non_associativity() {
        let source_id = source_id(7);
        let tokens = token_stream(
            source_id,
            vec![
                token(source_id, TokenKind::Identifier, "a", 0, 1),
                token(source_id, TokenKind::ReservedSymbol, "=", 2, 3),
                token(source_id, TokenKind::Identifier, "b", 4, 5),
                token(source_id, TokenKind::ReservedSymbol, "=", 6, 7),
                token(source_id, TokenKind::Identifier, "c", 8, 9),
            ],
        );
        let inputs = ParserInputs::new(
            Edition::new("2026"),
            OperatorFixityTable {
                entries: vec![OperatorFixityEntry {
                    spelling: Arc::<str>::from("="),
                    fixity: OperatorFixity::Infix(OperatorAssociativity::NonAssociative),
                    precedence: 10,
                    active_from: 0,
                }],
            },
            StringRequiredContext::None,
        );
        let seam = MizarParserSeam;

        let output = seam.parse(ParseRequest::new(&tokens, inputs));

        assert_eq!(output.diagnostics.len(), 1);
        assert_eq!(
            output.diagnostics[0].code,
            SyntaxDiagnosticCode::NonAssociativeOperatorChain
        );
        assert_eq!(
            output.diagnostics[0].primary,
            SourceRange {
                source_id,
                start: 6,
                end: 7,
            }
        );
        let ast = output
            .ast
            .expect("real parser seam should return SurfaceAst");
        let root = ast
            .expression_root()
            .expect("fixity should build an expression");
        let SurfaceNodeKind::InfixExpression(root_operator) = &ast.node(root).unwrap().kind else {
            panic!("expected infix expression root");
        };
        assert_eq!(root_operator.spelling.as_ref(), "=");
        assert_eq!(root_operator.precedence, 10);
        assert_eq!(
            root_operator.associativity,
            SurfaceOperatorAssociativity::NonAssociative
        );
    }

    #[test]
    fn real_parser_seam_returns_syntax_diagnostics_unchanged() {
        let source_id = source_id(8);
        let tokens = token_stream(
            source_id,
            vec![
                token(source_id, TokenKind::Identifier, "a", 0, 1),
                token(source_id, TokenKind::UserSymbol, "++", 2, 4),
            ],
        );
        let inputs = ParserInputs::new(
            Edition::new("2026"),
            OperatorFixityTable {
                entries: vec![OperatorFixityEntry {
                    spelling: Arc::<str>::from("++"),
                    fixity: OperatorFixity::Infix(OperatorAssociativity::Left),
                    precedence: 10,
                    active_from: 0,
                }],
            },
            StringRequiredContext::None,
        );
        let seam = MizarParserSeam;

        let output = seam.parse(ParseRequest::new(&tokens, inputs));

        let diagnostic = output
            .diagnostics
            .first()
            .expect("dangling operator should produce a syntax diagnostic");
        assert_eq!(output.diagnostics.len(), 1);
        assert_eq!(diagnostic.code, SyntaxDiagnosticCode::DanglingOperator);
        assert_eq!(diagnostic.message.as_ref(), "operator has no right operand");
        assert_eq!(
            diagnostic.primary,
            SourceRange {
                source_id,
                start: 2,
                end: 4,
            }
        );
        assert!(diagnostic.secondary.is_empty());
        assert_eq!(diagnostic.recovery_note, None);
    }

    fn environment_without_imports() -> ActiveLexicalEnvironment {
        mizar_lexer::build_lexical_environment(&[], &[]).unwrap()
    }

    fn environment_with_imported_symbol(spelling: &str) -> ActiveLexicalEnvironment {
        environment_with_exported_symbols(vec![exported_symbol(
            spelling,
            "fixture.symbol",
            UserSymbolArity::exact(2),
            None,
        )])
    }

    fn environment_with_exported_symbols(
        exported_symbols: Vec<ExportedSymbolShape>,
    ) -> ActiveLexicalEnvironment {
        mizar_lexer::build_lexical_environment(
            &[ResolvedImport {
                module_id: ModuleId::new("fixture"),
            }],
            &[ModuleLexicalSummary {
                module_id: ModuleId::new("fixture"),
                exported_symbols,
                fingerprint: LexicalSummaryFingerprint::new(1),
            }],
        )
        .unwrap()
    }

    fn exported_symbol(
        spelling: &str,
        symbol_id: &str,
        arity: UserSymbolArity,
        operator: Option<ExportedOperatorMetadata>,
    ) -> ExportedSymbolShape {
        ExportedSymbolShape {
            spelling: spelling.to_owned(),
            symbol_id: SymbolId::new(symbol_id),
            source_module: ModuleId::new("fixture"),
            export_rank: ExportRank::new(0),
            kind: UserSymbolKind::Functor,
            arity,
            operator,
        }
    }

    fn empty_token_stream(source_id: SourceId) -> TokenStream {
        token_stream(source_id, Vec::new())
    }

    fn token_stream(source_id: SourceId, tokens: Vec<Token>) -> TokenStream {
        TokenStream {
            source_id,
            parser_context: ParserLexContext::general(),
            parser_lexing_plan: ParserLexingPlan::uniform(ParserLexContext::general()),
            tokens,
            scope_view: ScopeView::empty(source_id),
            local_declarations: LocalLexicalDeclarations::empty(),
            diagnostics: Vec::new(),
        }
    }

    fn token(source_id: SourceId, kind: TokenKind, text: &str, start: usize, end: usize) -> Token {
        Token {
            kind,
            text: Arc::<str>::from(text),
            span: SourceRange {
                source_id,
                start,
                end,
            },
        }
    }

    fn source_id(byte: u8) -> SourceId {
        InMemorySessionIdAllocator::new()
            .next_source_id(snapshot_id(byte))
            .unwrap()
    }

    fn snapshot_id(byte: u8) -> BuildSnapshotId {
        let hex = format!("{byte:02x}").repeat(Hash::BYTE_LEN);
        BuildSnapshotId::from_published_schema_str(&format!(
            "mizar-session-build-snapshot-v1:{hex}"
        ))
        .unwrap()
    }

    #[test]
    fn real_parser_seam_bare_fail_same_tokens_invalidate_v7_cache() {
        let source_id = source_id(36);
        let tokens = token_stream(
            source_id,
            vec![
                token(source_id, TokenKind::ReservedWord, "definition", 0, 10),
                token(source_id, TokenKind::ReservedWord, "algorithm", 11, 20),
                token(source_id, TokenKind::Identifier, "stop", 21, 25),
                token(source_id, TokenKind::ReservedSymbol, "(", 25, 26),
                token(source_id, TokenKind::ReservedSymbol, ")", 26, 27),
                token(source_id, TokenKind::ReservedWord, "do", 28, 30),
                token(source_id, TokenKind::ReservedWord, "fail", 31, 35),
                token(source_id, TokenKind::ReservedSymbol, ";", 35, 36),
                token(source_id, TokenKind::ReservedWord, "end", 37, 40),
                token(source_id, TokenKind::ReservedSymbol, ";", 40, 41),
                token(source_id, TokenKind::ReservedWord, "end", 42, 45),
                token(source_id, TokenKind::ReservedSymbol, ";", 45, 46),
            ],
        );
        let inputs = ParserInputs::new(
            Edition::new("2026"),
            OperatorFixityTable::empty(),
            StringRequiredContext::None,
        );
        let seam = MizarParserSeam;
        let token_hash = Hash::from_bytes([8; Hash::BYTE_LEN]);
        let current = crate::cache_key::SurfaceAstCacheKey::new(
            token_hash,
            seam.cache_key_version(),
            &inputs,
        );
        let retained = crate::cache_key::SurfaceAstCacheKey::new(
            token_hash,
            super::ParserCacheKeyVersion::new("mizar-parser/surface-ast-v7"),
            &inputs,
        );
        let output = seam.parse(ParseRequest::new(&tokens, inputs.clone()));
        eprintln!(
            "BARE_FAIL_SAME_TOKEN_BASELINE:version={:?};tokens={tokens:?};inputs={inputs:?};diagnostics={:?}",
            seam.cache_key_version(),
            output.diagnostics
        );
        let [diagnostic] = output.diagnostics.as_slice() else {
            panic!(
                "expected one bare failure diagnostic: {:?}",
                output.diagnostics
            );
        };
        assert_eq!(
            diagnostic.code,
            SyntaxDiagnosticCode::MalformedTermExpression
        );
        assert_eq!(diagnostic.message.as_ref(), "expected `(` after `fail`");
        assert_eq!(diagnostic.primary, tokens.tokens[7].span);
        let ast = output.ast.expect("bare fail module AST");
        assert!(
            ast.nodes()
                .iter()
                .any(|node| format!("{:?}", node.kind) == "FailStatement")
        );
        assert_eq!(
            current.parser_version.version.as_ref(),
            "mizar-parser/surface-ast-v38"
        );
        assert_eq!(current.token_stream_hash, retained.token_stream_hash);
        assert_eq!(current.parser_inputs_hash, retained.parser_inputs_hash);
        assert_ne!(current.stable_hash(), retained.stable_hash());
    }

    #[test]
    fn real_parser_seam_expr_type_same_tokens_invalidate_v8_cache() {
        let source_id = source_id(37);
        let tokens = token_stream(
            source_id,
            vec![
                token(source_id, TokenKind::ReservedWord, "reserve", 0, 7),
                token(source_id, TokenKind::Identifier, "e", 8, 9),
                token(source_id, TokenKind::ReservedWord, "for", 10, 13),
                token(source_id, TokenKind::ReservedWord, "expr", 14, 18),
                token(source_id, TokenKind::ReservedWord, "of", 19, 21),
                token(source_id, TokenKind::ReservedWord, "object", 22, 28),
                token(source_id, TokenKind::ReservedSymbol, ";", 28, 29),
            ],
        );
        let inputs = ParserInputs::new(
            Edition::new("2026"),
            OperatorFixityTable::empty(),
            StringRequiredContext::None,
        );
        let seam = MizarParserSeam;
        let token_hash = Hash::from_bytes([9; Hash::BYTE_LEN]);
        let current = crate::cache_key::SurfaceAstCacheKey::new(
            token_hash,
            seam.cache_key_version(),
            &inputs,
        );
        let retained = crate::cache_key::SurfaceAstCacheKey::new(
            token_hash,
            super::ParserCacheKeyVersion::new("mizar-parser/surface-ast-v8"),
            &inputs,
        );
        let output = seam.parse(ParseRequest::new(&tokens, inputs.clone()));
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        let ast = output.ast.expect("expr type module AST");
        assert!(
            ast.node_views()
                .filter_map(|v| v.as_type_head())
                .any(|v| v.children().len() == 3)
        );
        assert_eq!(
            current.parser_version.version.as_ref(),
            "mizar-parser/surface-ast-v38"
        );
        assert_eq!(current.token_stream_hash, retained.token_stream_hash);
        assert_eq!(current.parser_inputs_hash, retained.parser_inputs_hash);
        assert_ne!(current.stable_hash(), retained.stable_hash());
    }

    #[test]
    fn real_parser_seam_binder_root_same_tokens_invalidate_v9_cache() {
        let source_id = source_id(38);
        let tokens = token_stream(
            source_id,
            vec![
                token(source_id, TokenKind::ReservedWord, "set", 0, 3),
                token(source_id, TokenKind::Identifier, "f", 4, 5),
                token(source_id, TokenKind::ReservedSymbol, "=", 6, 7),
                token(source_id, TokenKind::Identifier, "x", 8, 9),
                token(source_id, TokenKind::ReservedSymbol, "|->", 10, 13),
                token(source_id, TokenKind::Identifier, "x", 14, 15),
                token(source_id, TokenKind::ReservedSymbol, ";", 15, 16),
            ],
        );
        let inputs = ParserInputs::new(
            Edition::new("2026"),
            OperatorFixityTable::empty(),
            StringRequiredContext::None,
        );
        let seam = MizarParserSeam;
        let token_hash = Hash::from_bytes([10; Hash::BYTE_LEN]);
        let current = crate::cache_key::SurfaceAstCacheKey::new(
            token_hash,
            seam.cache_key_version(),
            &inputs,
        );
        let retained = crate::cache_key::SurfaceAstCacheKey::new(
            token_hash,
            super::ParserCacheKeyVersion::new("mizar-parser/surface-ast-v9"),
            &inputs,
        );
        let output = seam.parse(ParseRequest::new(&tokens, inputs.clone()));
        assert!(
            output.diagnostics.is_empty(),
            "version={:?};tokens={tokens:?};inputs={inputs:?};diagnostics={:?}",
            seam.cache_key_version(),
            output.diagnostics
        );
        let ast = output.ast.expect("Binder root module AST");
        assert!(
            ast.node_views()
                .any(|view| format!("{:?}", view.kind()) == "BinderExpression")
        );
        assert_eq!(
            current.parser_version.version.as_ref(),
            "mizar-parser/surface-ast-v38"
        );
        assert_eq!(
            retained.parser_version.version.as_ref(),
            "mizar-parser/surface-ast-v9"
        );
        assert_eq!(current.token_stream_hash, retained.token_stream_hash);
        assert_eq!(current.parser_inputs_hash, retained.parser_inputs_hash);
        assert_ne!(current.stable_hash(), retained.stable_hash());
    }

    #[test]
    fn real_parser_seam_missing_definiens_otherwise_same_tokens_invalidate_v31_cache() {
        let source_id = source_id(40);
        let mut offset = 0;
        let tokens = token_stream(
            source_id,
            [
                (TokenKind::ReservedWord, "definition"),
                (TokenKind::ReservedWord, "pred"),
                (TokenKind::Identifier, "P"),
                (TokenKind::ReservedSymbol, ":"),
                (TokenKind::Identifier, "p"),
                (TokenKind::Identifier, "x"),
                (TokenKind::ReservedWord, "means"),
                (TokenKind::ReservedWord, "thesis"),
                (TokenKind::ReservedWord, "if"),
                (TokenKind::ReservedWord, "thesis"),
                (TokenKind::ReservedSymbol, ";"),
                (TokenKind::ReservedWord, "end"),
                (TokenKind::ReservedSymbol, ";"),
            ]
            .into_iter()
            .map(|(kind, text)| {
                let start = offset;
                offset += text.len() + 1;
                token(source_id, kind, text, start, start + text.len())
            })
            .collect(),
        );
        let inputs = ParserInputs::new(
            Edition::new("2026"),
            OperatorFixityTable::empty(),
            StringRequiredContext::None,
        );
        let seam = MizarParserSeam;
        let token_hash = Hash::from_bytes([32; Hash::BYTE_LEN]);
        let current = crate::cache_key::SurfaceAstCacheKey::new(
            token_hash,
            seam.cache_key_version(),
            &inputs,
        );
        let retained = crate::cache_key::SurfaceAstCacheKey::new(
            token_hash,
            super::ParserCacheKeyVersion::new("mizar-parser/surface-ast-v31"),
            &inputs,
        );
        let output = seam.parse(ParseRequest::new(&tokens, inputs));
        assert_eq!(output.diagnostics.len(), 1, "{:?}", output.diagnostics);
        assert_eq!(
            output.diagnostics[0].code,
            SyntaxDiagnosticCode::MalformedFormulaExpression
        );
        assert_eq!(
            current.parser_version.version.as_ref(),
            "mizar-parser/surface-ast-v38"
        );
        assert_eq!(current.token_stream_hash, retained.token_stream_hash);
        assert_eq!(current.parser_inputs_hash, retained.parser_inputs_hash);
        assert_ne!(current.stable_hash(), retained.stable_hash());
    }

    #[test]
    fn real_parser_seam_optional_otherwise_same_tokens_invalidate_v12_cache() {
        let source_id = source_id(39);
        let mut offset = 0;
        let tokens = token_stream(
            source_id,
            [
                (TokenKind::ReservedWord, "definition"),
                (TokenKind::ReservedWord, "algorithm"),
                (TokenKind::Identifier, "a"),
                (TokenKind::ReservedSymbol, "("),
                (TokenKind::ReservedSymbol, ")"),
                (TokenKind::ReservedWord, "do"),
                (TokenKind::ReservedWord, "match"),
                (TokenKind::Identifier, "x"),
                (TokenKind::ReservedWord, "do"),
                (TokenKind::ReservedWord, "case"),
                (TokenKind::Identifier, "p"),
                (TokenKind::ReservedWord, "do"),
                (TokenKind::ReservedWord, "return"),
                (TokenKind::ReservedSymbol, ";"),
                (TokenKind::ReservedWord, "end"),
                (TokenKind::ReservedSymbol, ";"),
                (TokenKind::ReservedWord, "end"),
                (TokenKind::ReservedSymbol, ";"),
                (TokenKind::ReservedWord, "end"),
                (TokenKind::ReservedSymbol, ";"),
                (TokenKind::ReservedWord, "end"),
                (TokenKind::ReservedSymbol, ";"),
            ]
            .into_iter()
            .map(|(kind, text)| {
                let start = offset;
                offset += text.len() + 1;
                token(source_id, kind, text, start, start + text.len())
            })
            .collect(),
        );
        let inputs = ParserInputs::new(
            Edition::new("2026"),
            OperatorFixityTable::empty(),
            StringRequiredContext::None,
        );
        let seam = MizarParserSeam;
        let token_hash = Hash::from_bytes([13; Hash::BYTE_LEN]);
        let current = crate::cache_key::SurfaceAstCacheKey::new(
            token_hash,
            seam.cache_key_version(),
            &inputs,
        );
        let retained = crate::cache_key::SurfaceAstCacheKey::new(
            token_hash,
            super::ParserCacheKeyVersion::new("mizar-parser/surface-ast-v12"),
            &inputs,
        );
        let output = seam.parse(ParseRequest::new(&tokens, inputs));
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        let ast = output.ast.unwrap();
        assert!(
            ast.node_views()
                .all(|v| v.kind() != &mizar_syntax::SurfaceNodeKind::MatchEnding)
        );
        assert_eq!(
            current.parser_version.version.as_ref(),
            "mizar-parser/surface-ast-v38"
        );
        assert_eq!(current.token_stream_hash, retained.token_stream_hash);
        assert_eq!(current.parser_inputs_hash, retained.parser_inputs_hash);
        assert_ne!(current.stable_hash(), retained.stable_hash());
    }
}
