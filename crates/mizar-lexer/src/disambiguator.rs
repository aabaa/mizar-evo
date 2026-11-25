use crate::lexical_environment::{
    ActiveLexicalEnvironment, LocalLexicalDeclarations, LocalSpellingIndex, UserSymbolCandidate,
    UserSymbolKind, UserSymbolKindSet,
};
use crate::raw_lexer::{
    LexError, RawToken, RawTokenKind, RawTokenStream, is_constructor_name_spelling, is_identifier,
    is_identifier_continue, is_identifier_start, scan_raw,
};
use crate::scope_skeleton::ScopeLexView;
use crate::source::{SourcePos, SourceRange, SourceSpan};
use crate::tables::{is_reserved_symbol, is_reserved_word, longest_reserved_symbol_prefix};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub lexeme: String,
    pub span: SourceSpan,
}

impl Token {
    pub fn new(kind: TokenKind, lexeme: impl Into<String>, span: SourceSpan) -> Self {
        Self {
            kind,
            lexeme: lexeme.into(),
            span,
        }
    }

    pub const fn kind(&self) -> TokenKind {
        self.kind
    }

    pub fn lexeme(&self) -> &str {
        &self.lexeme
    }

    pub const fn span(&self) -> SourceSpan {
        self.span
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenStream {
    pub tokens: Vec<Token>,
    pub diagnostics: Vec<LexDiagnostic>,
}

impl TokenStream {
    pub fn new(tokens: Vec<Token>, diagnostics: Vec<LexDiagnostic>) -> Self {
        Self {
            tokens,
            diagnostics,
        }
    }

    pub fn tokens(&self) -> &[Token] {
        &self.tokens
    }

    pub fn diagnostics(&self) -> &[LexDiagnostic] {
        &self.diagnostics
    }

    pub fn into_parts(self) -> (Vec<Token>, Vec<LexDiagnostic>) {
        (self.tokens, self.diagnostics)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexDiagnostic {
    pub code: LexDiagnosticCode,
    pub message: String,
    pub span: SourceRange,
    pub payload: LexDiagnosticPayload,
}

impl LexDiagnostic {
    pub fn new(code: LexDiagnosticCode, message: impl Into<String>, span: SourceRange) -> Self {
        Self::with_payload(code, message, span, LexDiagnosticPayload::None)
    }

    pub fn with_payload(
        code: LexDiagnosticCode,
        message: impl Into<String>,
        span: SourceRange,
        payload: LexDiagnosticPayload,
    ) -> Self {
        Self {
            code,
            message: message.into(),
            span,
            payload,
        }
    }

    pub const fn code(&self) -> LexDiagnosticCode {
        self.code
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub const fn span(&self) -> SourceRange {
        self.span
    }

    pub const fn payload(&self) -> &LexDiagnosticPayload {
        &self.payload
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum LexDiagnosticCode {
    NoValidTokenCandidate,
    ParserContextRejectedCandidate,
    AmbiguousUserSymbol,
    MalformedStringLiteral,
    UnsupportedRawToken,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum LexDiagnosticPayload {
    None,
    NoValidTokenCandidate {
        rejected_lexeme: String,
        recovery: LexRecoveryHint,
    },
    ParserContextRejectedCandidate {
        mode: ParserLexMode,
        rejected_lexeme: String,
        candidates: Vec<RejectedTokenCandidate>,
        recovery: LexRecoveryHint,
    },
    MalformedStringLiteral {
        opening_quote: char,
        reason: MalformedStringLiteralReason,
        recovery: LexRecoveryHint,
    },
    UnsupportedRawToken {
        raw_kind: RawTokenKind,
        raw_lexeme: String,
        recovery: LexRecoveryHint,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum LexRecoveryHint {
    EmitErrorRecoveryToken,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RejectedTokenCandidate {
    pub kind: TokenKind,
    pub lexeme: String,
    pub span: SourceRange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum MalformedStringLiteralReason {
    MissingClosingQuote,
    UnsupportedEscape { escape: char },
    DanglingEscape,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParserLexContext {
    mode: ParserLexMode,
    user_symbol_kinds: UserSymbolKindSet,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParserLexMode {
    General,
    IdentifierRequired,
    Symbolic,
    StringRequired,
    NamespacePath,
    Recovery,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TokenKind {
    Identifier,
    ReservedWord,
    ReservedSymbol,
    Numeral,
    LexemeRun,
    UserSymbol,
    AnnotationMarker,
    StringLiteral,
    ErrorRecovery,
}
pub fn lex(input: &str) -> Result<Vec<Token>, LexError> {
    let raw = scan_raw(input)?;
    disambiguate_reserved_shell(&raw)
}

pub fn disambiguate_reserved_shell(raw: &RawTokenStream) -> Result<Vec<Token>, LexError> {
    let mut tokens = Vec::new();

    for raw_token in &raw.tokens {
        match raw_token.kind {
            RawTokenKind::Layout => {}
            RawTokenKind::NumeralLike => {
                tokens.push(Token {
                    kind: TokenKind::Numeral,
                    lexeme: raw_token.lexeme.clone(),
                    span: raw_token.span,
                });
            }
            RawTokenKind::AnnotationMarker if raw_token.lexeme == "@[" => {
                tokens.push(Token {
                    kind: TokenKind::ReservedSymbol,
                    lexeme: raw_token.lexeme.clone(),
                    span: raw_token.span,
                });
            }
            RawTokenKind::LexemeRun => tokens.push(classify_lexeme_run_shell(raw_token)),
            _ => {
                return Err(LexError::new(format!(
                    "unsupported lexer token at byte {}: {:?}",
                    raw_token.span.start, raw_token.lexeme
                )));
            }
        }
    }

    Ok(tokens)
}
pub fn disambiguate(
    raw: &RawTokenStream,
    lexical_env: &ActiveLexicalEnvironment,
    parser_context: &ParserLexContext,
    scope_view: &dyn ScopeLexView,
) -> TokenStream {
    Disambiguator::new(
        raw,
        lexical_env,
        &LocalLexicalDeclarations::empty(),
        *parser_context,
        scope_view,
    )
    .run()
}
pub fn disambiguate_with_local_declarations(
    raw: &RawTokenStream,
    lexical_env: &ActiveLexicalEnvironment,
    local_declarations: &LocalLexicalDeclarations,
    parser_context: &ParserLexContext,
    scope_view: &dyn ScopeLexView,
) -> TokenStream {
    Disambiguator::new(
        raw,
        lexical_env,
        local_declarations,
        *parser_context,
        scope_view,
    )
    .run()
}
/// Disambiguates each raw token with its own context and independent token history.
/// The callback is called once at every raw token start, including layout.
pub fn disambiguate_with_contexts(
    raw: &RawTokenStream,
    lexical_env: &ActiveLexicalEnvironment,
    local_declarations: &LocalLexicalDeclarations,
    context_at: impl Fn(SourcePos) -> ParserLexContext,
    scope_view: &dyn ScopeLexView,
) -> TokenStream {
    Disambiguator::new(
        raw,
        lexical_env,
        local_declarations,
        ParserLexContext::general(),
        scope_view,
    )
    .run_with_contexts(Some(context_at))
}

impl ParserLexContext {
    pub fn general() -> Self {
        Self {
            mode: ParserLexMode::General,
            user_symbol_kinds: UserSymbolKindSet::all(),
        }
    }

    pub fn identifier_required() -> Self {
        Self {
            mode: ParserLexMode::IdentifierRequired,
            user_symbol_kinds: UserSymbolKindSet::all(),
        }
    }

    pub fn symbolic() -> Self {
        Self {
            mode: ParserLexMode::Symbolic,
            user_symbol_kinds: UserSymbolKindSet::all(),
        }
    }

    pub fn string_required() -> Self {
        Self {
            mode: ParserLexMode::StringRequired,
            user_symbol_kinds: UserSymbolKindSet::all(),
        }
    }

    pub fn namespace_path() -> Self {
        Self {
            mode: ParserLexMode::NamespacePath,
            user_symbol_kinds: UserSymbolKindSet::all(),
        }
    }

    pub fn recovery() -> Self {
        Self {
            mode: ParserLexMode::Recovery,
            user_symbol_kinds: UserSymbolKindSet::all(),
        }
    }

    pub fn mode(&self) -> ParserLexMode {
        self.mode
    }

    pub fn with_user_symbol_kinds(mut self, kinds: UserSymbolKindSet) -> Self {
        self.user_symbol_kinds = kinds;
        self
    }

    pub fn user_symbol_kinds(&self) -> UserSymbolKindSet {
        self.user_symbol_kinds
    }

    fn admits_identifier(self) -> bool {
        matches!(
            self.mode,
            ParserLexMode::General
                | ParserLexMode::IdentifierRequired
                | ParserLexMode::Symbolic
                | ParserLexMode::NamespacePath
                | ParserLexMode::Recovery
        )
    }

    fn admits_reserved_word(self) -> bool {
        matches!(
            self.mode,
            ParserLexMode::General | ParserLexMode::Symbolic | ParserLexMode::Recovery
        )
    }

    fn admits_symbol(self, spelling: &str) -> bool {
        match self.mode {
            ParserLexMode::General | ParserLexMode::Symbolic | ParserLexMode::Recovery => true,
            ParserLexMode::NamespacePath => matches!(spelling, "." | ".."),
            ParserLexMode::IdentifierRequired | ParserLexMode::StringRequired => false,
        }
    }

    fn admits_annotation_marker(self) -> bool {
        matches!(
            self.mode,
            ParserLexMode::General | ParserLexMode::Symbolic | ParserLexMode::Recovery
        )
    }

    fn admits_user_symbol(self, candidates: &[UserSymbolCandidate]) -> bool {
        match self.mode {
            ParserLexMode::General | ParserLexMode::Symbolic | ParserLexMode::Recovery => {
                candidates
                    .iter()
                    .any(|candidate| self.user_symbol_kinds.contains(candidate.kind))
            }
            ParserLexMode::NamespacePath => false,
            ParserLexMode::IdentifierRequired | ParserLexMode::StringRequired => false,
        }
    }

    fn admits_numeral(self) -> bool {
        matches!(
            self.mode,
            ParserLexMode::General | ParserLexMode::Symbolic | ParserLexMode::Recovery
        )
    }

    fn requires_string(self) -> bool {
        self.mode == ParserLexMode::StringRequired
    }
}
fn classify_lexeme_run_shell(raw_token: &RawToken) -> Token {
    let kind = if is_reserved_symbol(&raw_token.lexeme) {
        TokenKind::ReservedSymbol
    } else if is_reserved_word(&raw_token.lexeme) {
        TokenKind::ReservedWord
    } else if is_identifier(&raw_token.lexeme) {
        TokenKind::Identifier
    } else {
        TokenKind::LexemeRun
    };

    Token {
        kind,
        lexeme: raw_token.lexeme.clone(),
        span: raw_token.span,
    }
}

struct Disambiguator<'a> {
    raw: &'a RawTokenStream,
    lexical_env: &'a ActiveLexicalEnvironment,
    local_index: LocalSpellingIndex<'a>,
    parser_context: ParserLexContext,
    scope_view: &'a dyn ScopeLexView,
    tokens: Vec<Token>,
    history_start: usize,
    diagnostics: Vec<LexDiagnostic>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct DisambiguationCandidate {
    kind: TokenKind,
    len: usize,
    priority: u8,
}

impl<'a> Disambiguator<'a> {
    fn new(
        raw: &'a RawTokenStream,
        lexical_env: &'a ActiveLexicalEnvironment,
        local_declarations: &'a LocalLexicalDeclarations,
        parser_context: ParserLexContext,
        scope_view: &'a dyn ScopeLexView,
    ) -> Self {
        Self {
            raw,
            lexical_env,
            local_index: LocalSpellingIndex::new(local_declarations),
            parser_context,
            scope_view,
            tokens: Vec::new(),
            history_start: 0,
            diagnostics: Vec::new(),
        }
    }

    fn run(self) -> TokenStream {
        self.run_with_contexts(None::<fn(SourcePos) -> ParserLexContext>)
    }

    fn run_with_contexts(
        mut self,
        context_at: Option<impl Fn(SourcePos) -> ParserLexContext>,
    ) -> TokenStream {
        for raw_token in &self.raw.tokens {
            if let Some(context_at) = &context_at {
                self.parser_context = context_at(raw_token.span.start);
                self.history_start = self.tokens.len();
            }
            match raw_token.kind {
                RawTokenKind::Layout => {}
                RawTokenKind::NumeralLike => self.disambiguate_numeral_like(raw_token),
                RawTokenKind::LexemeRun => self.disambiguate_lexeme_run(raw_token),
                RawTokenKind::AnnotationMarker if raw_token.lexeme == "@[" => {
                    if self.parser_context.admits_symbol("@[") {
                        self.push_token(
                            TokenKind::ReservedSymbol,
                            &raw_token.lexeme,
                            raw_token.span,
                        );
                    } else {
                        let candidates = vec![RejectedTokenCandidate {
                            kind: TokenKind::ReservedSymbol,
                            lexeme: raw_token.lexeme.clone(),
                            span: raw_token.span,
                        }];
                        self.push_error(
                            LexDiagnosticCode::ParserContextRejectedCandidate,
                            "parser context rejected annotation symbol",
                            raw_token.span,
                            &raw_token.lexeme,
                            LexDiagnosticPayload::ParserContextRejectedCandidate {
                                mode: self.parser_context.mode(),
                                rejected_lexeme: raw_token.lexeme.clone(),
                                candidates,
                                recovery: LexRecoveryHint::EmitErrorRecoveryToken,
                            },
                        );
                    }
                }
                RawTokenKind::AnnotationMarker => {
                    if self.parser_context.admits_annotation_marker() {
                        self.push_token(
                            TokenKind::AnnotationMarker,
                            &raw_token.lexeme,
                            raw_token.span,
                        );
                    } else {
                        let candidates = vec![RejectedTokenCandidate {
                            kind: TokenKind::AnnotationMarker,
                            lexeme: raw_token.lexeme.clone(),
                            span: raw_token.span,
                        }];
                        self.push_error(
                            LexDiagnosticCode::ParserContextRejectedCandidate,
                            "parser context rejected annotation marker",
                            raw_token.span,
                            &raw_token.lexeme,
                            LexDiagnosticPayload::ParserContextRejectedCandidate {
                                mode: self.parser_context.mode(),
                                rejected_lexeme: raw_token.lexeme.clone(),
                                candidates,
                                recovery: LexRecoveryHint::EmitErrorRecoveryToken,
                            },
                        );
                    }
                }
                RawTokenKind::Error => {
                    self.push_error(
                        LexDiagnosticCode::UnsupportedRawToken,
                        "raw token cannot be disambiguated",
                        raw_token.span,
                        &raw_token.lexeme,
                        LexDiagnosticPayload::UnsupportedRawToken {
                            raw_kind: raw_token.kind,
                            raw_lexeme: raw_token.lexeme.clone(),
                            recovery: LexRecoveryHint::EmitErrorRecoveryToken,
                        },
                    );
                }
            }
        }
        TokenStream {
            tokens: self.tokens,
            diagnostics: self.diagnostics,
        }
    }

    fn disambiguate_numeral_like(&mut self, raw_token: &RawToken) {
        if self.parser_context.admits_numeral() {
            self.push_token(TokenKind::Numeral, &raw_token.lexeme, raw_token.span);
        } else {
            self.push_error(
                LexDiagnosticCode::ParserContextRejectedCandidate,
                "parser context rejected numeral",
                raw_token.span,
                &raw_token.lexeme,
                LexDiagnosticPayload::ParserContextRejectedCandidate {
                    mode: self.parser_context.mode(),
                    rejected_lexeme: raw_token.lexeme.clone(),
                    candidates: vec![RejectedTokenCandidate {
                        kind: TokenKind::Numeral,
                        lexeme: raw_token.lexeme.clone(),
                        span: raw_token.span,
                    }],
                    recovery: LexRecoveryHint::EmitErrorRecoveryToken,
                },
            );
        }
    }

    fn disambiguate_lexeme_run(&mut self, raw_token: &RawToken) {
        let mut cursor = 0;
        while cursor < raw_token.lexeme.len() {
            let starts_string = raw_token.lexeme[cursor..]
                .chars()
                .next()
                .is_some_and(|ch| ch == '"' || ch == '\'');
            if self.parser_context.requires_string() && starts_string {
                match string_literal_prefix_result(&raw_token.lexeme[cursor..]) {
                    Ok(len) => {
                        let span = SourceSpan {
                            start: raw_token.span.start + cursor,
                            end: raw_token.span.start + cursor + len,
                        };
                        self.push_token(
                            TokenKind::StringLiteral,
                            &raw_token.lexeme[cursor..cursor + len],
                            span,
                        );
                        cursor += len;
                    }
                    Err(reason) => {
                        let opening_quote = raw_token.lexeme[cursor..]
                            .chars()
                            .next()
                            .expect("starts_string checked a quote");
                        self.push_error(
                            LexDiagnosticCode::MalformedStringLiteral,
                            "malformed string literal",
                            SourceSpan {
                                start: raw_token.span.start + cursor,
                                end: raw_token.span.end,
                            },
                            &raw_token.lexeme[cursor..],
                            LexDiagnosticPayload::MalformedStringLiteral {
                                opening_quote,
                                reason,
                                recovery: LexRecoveryHint::EmitErrorRecoveryToken,
                            },
                        );
                        break;
                    }
                }
                continue;
            }

            match self.best_candidate(raw_token, cursor) {
                Some(candidate) => {
                    let span = SourceSpan {
                        start: raw_token.span.start + cursor,
                        end: raw_token.span.start + cursor + candidate.len,
                    };
                    self.push_token(
                        candidate.kind,
                        &raw_token.lexeme[cursor..cursor + candidate.len],
                        span,
                    );
                    cursor += candidate.len;
                }
                None => {
                    let ch = raw_token.lexeme[cursor..]
                        .chars()
                        .next()
                        .expect("cursor is inside lexeme run");
                    let end = cursor + ch.len_utf8();
                    let code = if self.has_context_rejected_candidate(raw_token, cursor) {
                        LexDiagnosticCode::ParserContextRejectedCandidate
                    } else {
                        LexDiagnosticCode::NoValidTokenCandidate
                    };
                    self.push_error(
                        code,
                        "no valid token candidate",
                        SourceSpan {
                            start: raw_token.span.start + cursor,
                            end: raw_token.span.start + end,
                        },
                        &raw_token.lexeme[cursor..end],
                        self.diagnostic_payload_for_unmatched_lexeme(raw_token, cursor, end, code),
                    );
                    cursor = end;
                }
            }
        }
    }

    fn best_candidate(
        &mut self,
        raw_token: &RawToken,
        cursor: usize,
    ) -> Option<DisambiguationCandidate> {
        let mut candidates = Vec::new();
        self.push_user_symbol_candidates(raw_token, cursor, &mut candidates);
        self.push_reserved_symbol_candidate(raw_token, cursor, &mut candidates);
        self.push_word_candidate(raw_token, cursor, &mut candidates);
        self.push_numeral_candidate(raw_token, cursor, &mut candidates);

        candidates.into_iter().max_by(|left, right| {
            left.len
                .cmp(&right.len)
                .then(left.priority.cmp(&right.priority))
        })
    }

    fn push_user_symbol_candidates(
        &mut self,
        raw_token: &RawToken,
        cursor: usize,
        candidates: &mut Vec<DisambiguationCandidate>,
    ) {
        let user_symbols = self.token_user_symbol_candidates_at(raw_token, cursor);
        if user_symbols.is_empty() {
            return;
        }
        let spelling = &user_symbols[0].spelling;
        let position = raw_token.span.start + cursor;
        if is_identifier(spelling)
            && self.scope_view.binding_overrides_symbol(spelling, position)
            && self.parser_context.admits_identifier()
        {
            candidates.push(DisambiguationCandidate {
                kind: TokenKind::Identifier,
                len: spelling.len(),
                priority: 8,
            });
            return;
        }
        if self.parser_context.admits_user_symbol(&user_symbols) {
            candidates.push(DisambiguationCandidate {
                kind: TokenKind::UserSymbol,
                len: spelling.len(),
                priority: 7,
            });
        }
    }

    fn push_reserved_symbol_candidate(
        &self,
        raw_token: &RawToken,
        cursor: usize,
        candidates: &mut Vec<DisambiguationCandidate>,
    ) {
        if let Some(symbol) = longest_reserved_symbol_prefix(&raw_token.lexeme[cursor..])
            .or_else(|| self.context_admitted_parameter_prefix_hyphen_symbol(raw_token, cursor))
            && self.parser_context.admits_symbol(symbol)
        {
            let priority =
                if self.parser_context.mode() == ParserLexMode::NamespacePath && symbol == "." {
                    9
                } else {
                    6
                };
            candidates.push(DisambiguationCandidate {
                kind: TokenKind::ReservedSymbol,
                len: symbol.len(),
                priority,
            });
        }
    }

    fn push_word_candidate(
        &self,
        raw_token: &RawToken,
        cursor: usize,
        candidates: &mut Vec<DisambiguationCandidate>,
    ) {
        let Some(len) = identifier_prefix_len(&raw_token.lexeme[cursor..]) else {
            return;
        };
        let spelling = &raw_token.lexeme[cursor..cursor + len];
        if is_reserved_word(spelling) {
            if self.parser_context.admits_reserved_word() {
                candidates.push(DisambiguationCandidate {
                    kind: TokenKind::ReservedWord,
                    len,
                    priority: 5,
                });
            }
        } else if self.parser_context.admits_identifier() {
            candidates.push(DisambiguationCandidate {
                kind: TokenKind::Identifier,
                len,
                priority: 4,
            });
        }
    }

    fn push_numeral_candidate(
        &self,
        raw_token: &RawToken,
        cursor: usize,
        candidates: &mut Vec<DisambiguationCandidate>,
    ) {
        let Some(len) = numeral_prefix_len(&raw_token.lexeme[cursor..]) else {
            return;
        };
        if self.parser_context.admits_numeral() {
            candidates.push(DisambiguationCandidate {
                kind: TokenKind::Numeral,
                len,
                priority: 3,
            });
        }
    }

    fn has_context_rejected_candidate(&self, raw_token: &RawToken, cursor: usize) -> bool {
        longest_reserved_symbol_prefix(&raw_token.lexeme[cursor..]).is_some()
            || self
                .parameter_prefix_hyphen_symbol_candidate(raw_token, cursor)
                .is_some()
            || identifier_prefix_len(&raw_token.lexeme[cursor..]).is_some()
            || numeral_prefix_len(&raw_token.lexeme[cursor..]).is_some()
            || string_literal_prefix_len(&raw_token.lexeme[cursor..]).is_some()
            || !self
                .token_user_symbol_candidates_at(raw_token, cursor)
                .is_empty()
    }

    fn diagnostic_payload_for_unmatched_lexeme(
        &self,
        raw_token: &RawToken,
        cursor: usize,
        end: usize,
        code: LexDiagnosticCode,
    ) -> LexDiagnosticPayload {
        let rejected_lexeme = raw_token.lexeme[cursor..end].to_owned();
        if code == LexDiagnosticCode::ParserContextRejectedCandidate {
            return LexDiagnosticPayload::ParserContextRejectedCandidate {
                mode: self.parser_context.mode(),
                rejected_lexeme,
                candidates: self.rejected_candidates_at(raw_token, cursor),
                recovery: LexRecoveryHint::EmitErrorRecoveryToken,
            };
        }

        LexDiagnosticPayload::NoValidTokenCandidate {
            rejected_lexeme,
            recovery: LexRecoveryHint::EmitErrorRecoveryToken,
        }
    }

    fn rejected_candidates_at(
        &self,
        raw_token: &RawToken,
        cursor: usize,
    ) -> Vec<RejectedTokenCandidate> {
        let mut candidates = Vec::new();
        let rest = &raw_token.lexeme[cursor..];
        if let Some(symbol) = longest_reserved_symbol_prefix(rest) {
            candidates.push(rejected_candidate(
                TokenKind::ReservedSymbol,
                symbol,
                raw_token.span.start + cursor,
            ));
        }
        if let Some(symbol) = self.parameter_prefix_hyphen_symbol_candidate(raw_token, cursor) {
            candidates.push(rejected_candidate(
                TokenKind::ReservedSymbol,
                symbol,
                raw_token.span.start + cursor,
            ));
        }
        if let Some(len) = identifier_prefix_len(rest) {
            let spelling = &rest[..len];
            let kind = if is_reserved_word(spelling) {
                TokenKind::ReservedWord
            } else {
                TokenKind::Identifier
            };
            candidates.push(rejected_candidate(
                kind,
                spelling,
                raw_token.span.start + cursor,
            ));
        }
        if let Some(len) = numeral_prefix_len(rest) {
            candidates.push(rejected_candidate(
                TokenKind::Numeral,
                &rest[..len],
                raw_token.span.start + cursor,
            ));
        }
        if let Some(len) = string_literal_prefix_len(rest) {
            candidates.push(rejected_candidate(
                TokenKind::StringLiteral,
                &rest[..len],
                raw_token.span.start + cursor,
            ));
        }
        if let Some(symbol) = self
            .token_user_symbol_candidates_at(raw_token, cursor)
            .first()
            .map(|candidate| candidate.spelling.as_str())
        {
            candidates.push(rejected_candidate(
                TokenKind::UserSymbol,
                symbol,
                raw_token.span.start + cursor,
            ));
        }
        candidates
    }

    fn token_user_symbol_candidates_at(
        &self,
        raw_token: &RawToken,
        cursor: usize,
    ) -> Vec<UserSymbolCandidate> {
        let candidates = self.user_symbol_candidates_at(raw_token, cursor);
        let position = raw_token.span.start + cursor;
        if self.previous_token_is_parameter_prefix_hyphen(position) {
            return merge_same_length_user_symbol_candidates(
                candidates,
                self.declared_attribute_candidates_at(raw_token, cursor),
            );
        }
        candidates
    }

    fn user_symbol_candidates_at(
        &self,
        raw_token: &RawToken,
        cursor: usize,
    ) -> Vec<UserSymbolCandidate> {
        let position = raw_token.span.start + cursor;
        let active =
            self.local_index
                .longest_at(self.lexical_env, &raw_token.lexeme, cursor, position);
        let declaration_site = self
            .local_index
            .declared_at(&raw_token.lexeme, cursor, position)
            .into_iter()
            .filter(|candidate| {
                let admitted_kind = match candidate.kind {
                    UserSymbolKind::Functor | UserSymbolKind::Predicate => true,
                    UserSymbolKind::Mode
                    | UserSymbolKind::Attribute
                    | UserSymbolKind::Structure => {
                        is_constructor_name_spelling(&candidate.spelling)
                    }
                    _ => false,
                };
                admitted_kind && !is_identifier(&candidate.spelling)
            })
            .collect();
        merge_same_length_user_symbol_candidates(active, declaration_site)
    }

    fn declared_attribute_candidates_at(
        &self,
        raw_token: &RawToken,
        cursor: usize,
    ) -> Vec<UserSymbolCandidate> {
        let position = raw_token.span.start + cursor;
        self.local_index
            .declared_at(&raw_token.lexeme, cursor, position)
            .into_iter()
            .filter(|candidate| candidate.kind == UserSymbolKind::Attribute)
            .collect()
    }

    fn context_admitted_parameter_prefix_hyphen_symbol(
        &self,
        raw_token: &RawToken,
        cursor: usize,
    ) -> Option<&'static str> {
        self.parameter_prefix_hyphen_symbol_candidate(raw_token, cursor)
            .filter(|_| {
                self.has_context_admitted_attribute_symbol_candidate_at(
                    raw_token,
                    cursor + '-'.len_utf8(),
                )
            })
    }

    fn parameter_prefix_hyphen_symbol_candidate(
        &self,
        raw_token: &RawToken,
        cursor: usize,
    ) -> Option<&'static str> {
        if !raw_token.lexeme.get(cursor..)?.starts_with('-') {
            return None;
        }
        let position = raw_token.span.start + cursor;
        let previous = self.tokens[self.history_start..].last()?;
        let previous_is_parameter = previous.span.end == position
            && (matches!(previous.kind, TokenKind::Identifier | TokenKind::Numeral)
                || (previous.kind == TokenKind::ReservedSymbol && previous.lexeme == ")"));
        if !previous_is_parameter {
            return None;
        }
        self.has_any_attribute_symbol_candidate_at(raw_token, cursor + '-'.len_utf8())
            .then_some("-")
    }

    fn has_any_attribute_symbol_candidate_at(&self, raw_token: &RawToken, cursor: usize) -> bool {
        !self
            .attribute_symbol_candidates_at(raw_token, cursor)
            .is_empty()
    }

    fn has_context_admitted_attribute_symbol_candidate_at(
        &self,
        raw_token: &RawToken,
        cursor: usize,
    ) -> bool {
        let attribute_candidates = self.attribute_symbol_candidates_at(raw_token, cursor);
        !attribute_candidates.is_empty()
            && self
                .parser_context
                .admits_user_symbol(&attribute_candidates)
    }

    fn attribute_symbol_candidates_at(
        &self,
        raw_token: &RawToken,
        cursor: usize,
    ) -> Vec<UserSymbolCandidate> {
        if cursor >= raw_token.lexeme.len() {
            return Vec::new();
        }
        merge_same_length_user_symbol_candidates(
            self.user_symbol_candidates_at(raw_token, cursor),
            self.declared_attribute_candidates_at(raw_token, cursor),
        )
        .into_iter()
        .filter(|candidate| candidate.kind == UserSymbolKind::Attribute)
        .collect()
    }

    fn previous_token_is_parameter_prefix_hyphen(&self, position: usize) -> bool {
        self.tokens[self.history_start..]
            .last()
            .is_some_and(|token| {
                token.span.end == position
                    && token.kind == TokenKind::ReservedSymbol
                    && token.lexeme == "-"
            })
    }

    fn push_token(&mut self, kind: TokenKind, lexeme: &str, span: SourceRange) {
        self.tokens.push(Token::new(kind, lexeme, span));
    }

    fn push_error(
        &mut self,
        code: LexDiagnosticCode,
        message: impl Into<String>,
        span: SourceRange,
        lexeme: &str,
        payload: LexDiagnosticPayload,
    ) {
        self.diagnostics
            .push(LexDiagnostic::with_payload(code, message, span, payload));
        self.push_token(TokenKind::ErrorRecovery, lexeme, span);
    }
}

fn merge_same_length_user_symbol_candidates(
    left: Vec<UserSymbolCandidate>,
    right: Vec<UserSymbolCandidate>,
) -> Vec<UserSymbolCandidate> {
    match (left.first(), right.first()) {
        (None, None) => Vec::new(),
        (Some(_), None) => left,
        (None, Some(_)) => right,
        (Some(left_candidate), Some(right_candidate)) => {
            match left_candidate
                .spelling
                .len()
                .cmp(&right_candidate.spelling.len())
            {
                std::cmp::Ordering::Greater => left,
                std::cmp::Ordering::Less => right,
                std::cmp::Ordering::Equal => {
                    let mut candidates = left;
                    candidates.extend(right);
                    candidates
                }
            }
        }
    }
}

fn rejected_candidate(kind: TokenKind, lexeme: &str, start: usize) -> RejectedTokenCandidate {
    RejectedTokenCandidate {
        kind,
        lexeme: lexeme.to_owned(),
        span: SourceSpan {
            start,
            end: start + lexeme.len(),
        },
    }
}

fn identifier_prefix_len(value: &str) -> Option<usize> {
    let mut chars = value.char_indices();
    let (_, first) = chars.next()?;
    if !is_identifier_start(first) {
        return None;
    }
    let mut end = first.len_utf8();
    for (index, ch) in chars {
        if !is_identifier_continue(ch) {
            break;
        }
        end = index + ch.len_utf8();
    }
    Some(end)
}

fn numeral_prefix_len(value: &str) -> Option<usize> {
    let mut end = 0;
    for (index, ch) in value.char_indices() {
        if !ch.is_ascii_digit() {
            break;
        }
        end = index + ch.len_utf8();
    }
    (end > 0).then_some(end)
}

fn string_literal_prefix_len(value: &str) -> Option<usize> {
    string_literal_prefix_result(value).ok()
}

fn string_literal_prefix_result(value: &str) -> Result<usize, MalformedStringLiteralReason> {
    let Some(quote) = value.chars().next() else {
        return Err(MalformedStringLiteralReason::MissingClosingQuote);
    };
    if quote != '"' && quote != '\'' {
        return Err(MalformedStringLiteralReason::MissingClosingQuote);
    }
    let mut escaped = false;
    for (index, ch) in value[quote.len_utf8()..].char_indices() {
        if escaped {
            if !matches!(ch, '"' | '\'' | '\\') {
                return Err(MalformedStringLiteralReason::UnsupportedEscape { escape: ch });
            }
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
            continue;
        }
        if ch == quote {
            return Ok(quote.len_utf8() + index + ch.len_utf8());
        }
    }
    if escaped {
        Err(MalformedStringLiteralReason::DanglingEscape)
    } else {
        Err(MalformedStringLiteralReason::MissingClosingQuote)
    }
}
