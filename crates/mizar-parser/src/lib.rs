mod cursor;
mod diagnostic;
mod event;
mod grammar;
mod module;
mod path;
mod pratt;
mod recovery;
mod sync;

use mizar_session::{Edition, SourceId, SourceRange};
use mizar_syntax::{SurfaceAst, SyntaxDiagnostic};
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseRequest {
    pub source_id: SourceId,
    pub edition: Edition,
    pub tokens: Vec<ParserToken>,
    pub operator_fixity: Vec<OperatorFixityEntry>,
    pub string_required_context: StringRequiredContext,
}

impl ParseRequest {
    pub fn new(
        source_id: SourceId,
        edition: Edition,
        tokens: Vec<ParserToken>,
        operator_fixity: Vec<OperatorFixityEntry>,
    ) -> Self {
        Self {
            source_id,
            edition,
            tokens,
            operator_fixity,
            string_required_context: StringRequiredContext::None,
        }
    }

    pub fn with_string_required_context(mut self, context: StringRequiredContext) -> Self {
        self.string_required_context = context;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParserToken {
    pub kind: ParserTokenKind,
    pub text: Arc<str>,
    pub span: SourceRange,
}

impl ParserToken {
    pub fn new(kind: ParserTokenKind, text: impl Into<Arc<str>>, span: SourceRange) -> Self {
        Self {
            kind,
            text: text.into(),
            span,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParserTokenKind {
    Identifier,
    ReservedWord,
    ReservedSymbol,
    Numeral,
    LexemeRun,
    UserSymbol,
    AnnotationMarker,
    StringLiteral,
    ErrorRecovery,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperatorFixityEntry {
    pub spelling: Arc<str>,
    pub fixity: OperatorFixity,
    pub precedence: u8,
    pub active_from: usize,
}

impl OperatorFixityEntry {
    pub fn new(
        spelling: impl Into<Arc<str>>,
        precedence: u8,
        associativity: OperatorAssociativity,
    ) -> Self {
        Self::infix(spelling, precedence, associativity)
    }

    pub fn prefix(spelling: impl Into<Arc<str>>, precedence: u8) -> Self {
        Self {
            spelling: spelling.into(),
            fixity: OperatorFixity::Prefix,
            precedence,
            active_from: 0,
        }
    }

    pub fn infix(
        spelling: impl Into<Arc<str>>,
        precedence: u8,
        associativity: OperatorAssociativity,
    ) -> Self {
        Self {
            spelling: spelling.into(),
            fixity: OperatorFixity::Infix(associativity),
            precedence,
            active_from: 0,
        }
    }

    pub fn postfix(spelling: impl Into<Arc<str>>, precedence: u8) -> Self {
        Self {
            spelling: spelling.into(),
            fixity: OperatorFixity::Postfix,
            precedence,
            active_from: 0,
        }
    }

    pub fn with_active_from(mut self, active_from: usize) -> Self {
        self.active_from = active_from;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperatorFixity {
    Prefix,
    Infix(OperatorAssociativity),
    Postfix,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperatorAssociativity {
    Left,
    Right,
    NonAssociative,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum StringRequiredContext {
    #[default]
    None,
    UniformForTest,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseOutput {
    pub ast: Option<SurfaceAst>,
    pub diagnostics: Vec<SyntaxDiagnostic>,
}

impl ParseOutput {
    pub fn new(ast: Option<SurfaceAst>, diagnostics: Vec<SyntaxDiagnostic>) -> Self {
        Self { ast, diagnostics }
    }
}

/// Parse supplied tokens without assuming their text matches the source ranges.
pub fn parse(request: ParseRequest) -> ParseOutput {
    grammar::Parser::new(request).parse()
}

/// Parse frontend lexer output, enabling source-specific modifier recovery.
/// Checks source identity, ordered non-overlapping byte ranges, token kinds
/// and spellings, maximal matches at touching boundaries, and whether the
/// frontend can emit each recovery token in context. Any violation sends
/// the entire original request to [`parse`]. Gaps and the active lexicon
/// cannot be authenticated here. Use [`parse`] for independent constructions.
pub fn parse_lexed(request: ParseRequest) -> ParseOutput {
    if !lexer_stream(&request) {
        return parse(request);
    }
    let mut parser = grammar::Parser::new(request);
    parser.lexed = true;
    parser.parse()
}

fn lexer_stream(request: &ParseRequest) -> bool {
    use ParserTokenKind::*;
    use mizar_lexer as lexer;

    let mut end = 0;
    for token in &request.tokens {
        let span = token.span;
        if span.source_id != request.source_id
            || span.start < end
            || span.end.checked_sub(span.start) != Some(token.text.len())
            || token.text.is_empty()
        {
            return false;
        }
        end = span.end;
    }

    // A reserved prefix can span three tokens (|, -, >). Never fill gaps.
    let mut buffer = String::new();
    for run in request.tokens.chunk_by(|a, b| a.span.end == b.span.start) {
        buffer.clear();
        buffer.extend(run.iter().map(|t| t.text.as_ref()));
        if request.string_required_context == StringRequiredContext::UniformForTest {
            // This mode rejects even ordinary words and punctuation. It
            // admits no user symbols, so the lexer can replay it exactly.
            let raw = lexer::RawTokenStream::new(lexer::scan_raw_recoverable(&buffer).tokens);
            let replay = lexer::disambiguate(
                &raw,
                &lexer::build_lexical_environment(&[], &[]).unwrap(),
                &lexer::ParserLexContext::string_required(),
                &lexer::build_scope_skeleton(&raw),
            );
            if replay.tokens.len() != run.len()
                || replay.tokens.iter().zip(run).any(|(actual, supplied)| {
                    actual.lexeme != supplied.text.as_ref()
                        || !matches!(
                            (actual.kind, supplied.kind),
                            (lexer::TokenKind::StringLiteral, StringLiteral)
                                | (lexer::TokenKind::ErrorRecovery, ErrorRecovery)
                        )
                })
            {
                return false;
            }
            continue;
        }
        for (i, token) in run.iter().enumerate() {
            let previous = run[..i].last();
            let next = run.get(i + 1);
            let text = token.text.as_ref();
            let rest = &buffer[token.span.start - run[0].span.start..];
            let after = &rest[text.len()..];
            let first = text.chars().next().unwrap();
            if (text.ends_with(':') && after.starts_with(':'))
                || lexer::longest_reserved_symbol_prefix(rest).is_some_and(|s| s.len() > text.len())
                || ((lexer::is_identifier(text)
                    || lexer::is_reserved_word(text)
                    || token.kind == AnnotationMarker)
                    && after.starts_with(lexer::is_identifier_continue))
                || (lexer::is_numeral(text) && after.starts_with(|c: char| c.is_ascii_digit()))
            {
                return false;
            }

            // A quoted argument after '(' or ',' is cut out before raw
            // scanning. The planner skips escaped characters even when
            // the disambiguator later rejects the escape.
            let quoted = token.kind == StringLiteral
                || (token.kind == ErrorRecovery && text.len() > first.len_utf8());
            if quoted || text.contains(['\'', '"']) {
                let mut prior = previous.and_then(|p| p.text.chars().next_back());
                let mut planned = false;
                for (start, ch) in text.char_indices() {
                    if matches!(ch, '\'' | '"')
                        && (matches!(prior, Some('(' | ','))
                            || (prior.is_none() && quoted && token.span.start > 0))
                    {
                        let mut escaped = false;
                        for (offset, c) in rest[start + 1..].char_indices() {
                            if matches!(c, '\r' | '\n') {
                                break;
                            }
                            if escaped {
                                escaped = false;
                            } else if c == '\\' {
                                escaped = true;
                            } else if c == ch {
                                if start != 0 || offset + 2 != text.len() {
                                    return false;
                                }
                                planned = true;
                                break;
                            }
                        }
                        if planned {
                            break;
                        }
                    }
                    prior = Some(ch);
                }
                if planned != quoted {
                    return false;
                }
            }

            let valid = match token.kind {
                Identifier => lexer::is_identifier(text),
                ReservedWord => lexer::is_reserved_word(text),
                // A parameter prefix must touch both the hyphen and the
                // start of an attribute candidate in the same raw run.
                ReservedSymbol if text == "-" => {
                    previous.is_some_and(|prev| {
                        matches!(prev.kind, Identifier | Numeral)
                            || (prev.kind == ReservedSymbol && prev.text.as_ref() == ")")
                    }) && next.is_some_and(|t| {
                        // A longer word can beat an attribute prefix (e in
                        // x-end). A winning symbol shares its full spelling.
                        matches!(t.kind, Identifier | ReservedWord)
                            || (t.kind == UserSymbol
                                && lexer::is_constructor_name_spelling(&t.text))
                    })
                }
                ReservedSymbol => lexer::is_reserved_symbol(text),
                Numeral => lexer::is_numeral(text),
                UserSymbol => {
                    lexer::is_user_symbol_spelling(text)
                        && !lexer::is_reserved_word(text)
                        && (text == "." || !lexer::is_reserved_symbol(text))
                        // A digits-only raw run bypasses symbol lookup.
                        && (!lexer::is_numeral(text)
                            || previous.is_some_and(|p| !matches!(p.kind, AnnotationMarker | StringLiteral)
                                && p.text.as_ref() != "@["
                                && !(p.kind == ErrorRecovery && p.text.len() > 1)
                                && p.text.ends_with(lexer::is_lexeme_run_char))
                            || after.starts_with(lexer::is_lexeme_run_char))
                }
                AnnotationMarker => text.strip_prefix('@').is_some_and(|name| {
                    let mut chars = name.chars();
                    chars.next().is_some_and(lexer::is_identifier_start)
                        && chars.all(lexer::is_identifier_continue)
                }),
                StringLiteral | ErrorRecovery if quoted => {
                    lexer::is_string_literal_spelling(text) == (token.kind == StringLiteral)
                }
                ErrorRecovery => {
                    // Raw unsupported input or no candidate in general mode.
                    text.len() == first.len_utf8()
                        && !lexer::is_layout(first)
                        && !lexer::is_identifier_start(first)
                        && !first.is_ascii_digit()
                        && !lexer::is_reserved_symbol(text)
                        && !(first == '@' && after.starts_with(lexer::is_identifier_start))
                }
                StringLiteral | LexemeRun | Unknown => false,
            };
            if !valid {
                return false;
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::{
        OperatorAssociativity, OperatorFixityEntry, ParseRequest, ParserToken, ParserTokenKind,
        StringRequiredContext, parse,
    };
    use mizar_session::{
        BuildSnapshotId, Edition, Hash, InMemorySessionIdAllocator, SessionIdAllocator, SourceId,
        SourceRange,
    };
    use mizar_syntax::{
        SurfaceNodeKind, SurfaceOperatorAssociativity, SyntaxDiagnosticCode, SyntaxRecoveryKind,
    };

    // PR #221 re-audit 6, probe.rs. C1/touch and C1/errsemi are the two
    // recorded witness requests. Cgap and Cword are the two controls.
    #[test]
    fn parse_lexed_audit_mutations() {
        use ParserTokenKind::*;
        use mizar_lexer as lexer;

        let ids = InMemorySessionIdAllocator::new();
        let id = ids.next_source_id(snapshot_id(1)).unwrap();
        let foreign = ids.next_source_id(snapshot_id(1)).unwrap();
        let env = lexer::build_lexical_environment(&[], &[]).unwrap();
        let mut failures = Vec::new();
        for seed in 0..27 {
            let name = match seed {
                24 => "Cutf".into(),
                25 => "Cgap".into(),
                26 => "Cword".into(),
                _ => format!("C{seed}"),
            };
            let import = if seed == 1 || seed >= 24 {
                ""
            } else {
                "import names; "
            };
            let visibility = ["", "public ", "private "][if seed < 24 { seed % 6 / 2 } else { 0 }];
            let role = if seed < 24 && seed % 2 == 0 {
                "theorem"
            } else {
                "lemma"
            };
            let prefix = match seed {
                25 => "conditional x",
                26 => "alternative",
                _ => "conditional",
            };
            let source = format!(
                "{import}definition {visibility}{prefix} {role} A: 0 = 0; lemma Good: 1 = 1; end;"
            );
            let offset = if seed == 24 { ":: π\n".len() } else { 0 };
            let raw = lexer::scan_raw(&source).unwrap();
            let stream = lexer::disambiguate(
                &raw,
                &env,
                &lexer::ParserLexContext::general(),
                &lexer::build_scope_skeleton(&raw),
            );
            let tokens = stream
                .tokens
                .iter()
                .map(|t| {
                    let kind = match t.kind {
                        lexer::TokenKind::Identifier
                            if t.lexeme == "conditional" && (6..24).contains(&seed) =>
                        {
                            UserSymbol
                        }
                        lexer::TokenKind::Identifier => Identifier,
                        lexer::TokenKind::ReservedWord => ReservedWord,
                        lexer::TokenKind::ReservedSymbol => ReservedSymbol,
                        lexer::TokenKind::Numeral => Numeral,
                        _ => panic!("{t:?}"),
                    };
                    token(
                        id,
                        kind,
                        &t.lexeme,
                        offset + t.span.start,
                        offset + t.span.end,
                    )
                })
                .collect();
            let fixity = if (12..18).contains(&seed) {
                vec![OperatorFixityEntry::prefix("conditional", 90)]
            } else {
                vec![]
            };
            let original = ParseRequest::new(id, Edition::new("2026"), tokens, fixity);
            let p = original
                .tokens
                .iter()
                .position(|a| matches!(a.text.as_ref(), "conditional" | "alternative"))
                .unwrap();
            let r = p + 1;
            let n = original.tokens.len() - 1;
            let labels = "unaligned exactOverlap zero short overlap far empty unknown uniform
                wrongsource wrongrequest reversed wrongrole reserved numeral run bogussym
                errletter errsemi merged split omit extra dup touch tailtouch later hide
                compete utf fake swap opposite wrongenv badmarker badstring hyphen emptyvec
                suffix junk otherword shortname duprole gap pre post";
            for label in labels.split_whitespace() {
                let mut request = original.clone();
                let v = &mut request.tokens;
                match label {
                    "unaligned" => {
                        v[0].span.start = 4;
                        v[0].span.end = 4 + v[0].text.len();
                    }
                    "unknown" => v[n].kind = Unknown,
                    "zero" => v[p].span.end = v[p].span.start,
                    "short" => v[r].span.end -= 1,
                    "exactOverlap" | "overlap" => v[n].span.start -= 2,
                    "far" => v[n].span.end += 100,
                    "empty" => v[n].text = "".into(),
                    "uniform" => {
                        request.string_required_context = StringRequiredContext::UniformForTest
                    }
                    "wrongsource" => v[n].span.source_id = foreign,
                    "wrongrequest" => request.source_id = foreign,
                    "reversed" => v[p].span.end = v[p].span.start - 1,
                    "wrongrole" => v[r].kind = Identifier,
                    "reserved" => v[p].kind = ReservedWord,
                    "numeral" => v[p].kind = Numeral,
                    "run" => v[0].kind = LexemeRun,
                    "bogussym" => v[r].kind = UserSymbol,
                    "errletter" => v[r + 1].kind = ErrorRecovery,
                    "errsemi" => v[n].kind = ErrorRecovery,
                    "merged" => {
                        v[p].text = format!("conditional{}", v[r].text).into();
                        v[p].span.end = v[r].span.end;
                        v.remove(r);
                    }
                    "split" => {
                        v[p].text = "cond".into();
                        v[p].span.end -= 7;
                        let mut a = v[p].clone();
                        a.text = "itional".into();
                        a.span.start += 4;
                        a.span.end += 7;
                        v.insert(r, a);
                    }
                    "omit" => {
                        v.remove(r + 1);
                    }
                    "extra" => {
                        let mut a = v[r + 1].clone();
                        a.span.start = v[r].span.end;
                        a.span.end = a.span.start + 1;
                        v.insert(r + 1, a);
                    }
                    "dup" => v.push(v[n].clone()),
                    "touch" => {
                        let d = v[r].span.start - v[p].span.end;
                        for a in &mut v[r..] {
                            a.span.start -= d;
                            a.span.end -= d;
                        }
                    }
                    "tailtouch" => {
                        v[r + 1].span.start -= 1;
                        v[r + 1].span.end -= 1;
                    }
                    "later" => {
                        v[n].span.start -= 1;
                        v[n].span.end -= 1;
                    }
                    "hide" => {
                        v.remove(r);
                    }
                    "compete" => {
                        v.remove(r);
                        v.last_mut().unwrap().span.source_id = foreign;
                    }
                    "utf" => {
                        v[0].span.start += 1;
                        v[0].span.end += 1;
                    }
                    "fake" => v[p].kind = UserSymbol,
                    "swap" => v.swap(0, 1),
                    "opposite" => v[p].kind = Identifier,
                    "wrongenv" => request.operator_fixity.clear(),
                    "badmarker" => v[n].kind = AnnotationMarker,
                    "badstring" => v[r + 1].kind = StringLiteral,
                    "hyphen" => {
                        v[n].text = "-".into();
                        v[n].kind = ReservedSymbol;
                    }
                    "emptyvec" => v.clear(),
                    "suffix" => {
                        v.pop();
                    }
                    "junk" => {
                        let mut a = v[n].clone();
                        a.span.start += 1;
                        a.span.end += 1;
                        v.push(a);
                    }
                    "otherword" => v[p].text = "conditional".into(),
                    "shortname" => v[p].text = "else".into(),
                    "duprole" => v.insert(r, v[r].clone()),
                    "gap" => {
                        let d = v[r].span.start - v[p].span.end;
                        v[p].span.start += d;
                        v[p].span.end += d;
                    }
                    "pre" => v[0].span.source_id = foreign,
                    "post" => v[n].kind = Identifier,
                    _ => unreachable!(),
                }
                let accepted = match label {
                    "unaligned" => seed == 24,
                    "wrongrole" | "bogussym" => seed == 25,
                    "omit" | "hide" | "fake" | "opposite" | "wrongenv" | "emptyvec" | "suffix"
                    | "junk" | "otherword" => true,
                    _ => false,
                };
                assert_eq!(super::lexer_stream(&request), accepted, "{name}/{label}");
                let lexed = super::parse_lexed(request.clone());
                let direct = parse(request);
                let differs = match label {
                    "unaligned" => seed == 24,
                    "hide" => seed == 25,
                    "otherword" => seed != 25,
                    "omit" | "fake" | "opposite" | "wrongenv" | "suffix" | "junk" => seed < 25,
                    _ => false,
                };
                if (lexed != direct) != differs {
                    failures.push(format!("{name}/{label}"));
                }
            }
        }
        assert!(failures.is_empty(), "{failures:?}");
    }

    #[test]
    fn parse_lexed_checks_touching_runs_and_error_origins() {
        use ParserTokenKind::{
            AnnotationMarker as A, ErrorRecovery as E, Identifier as I, Numeral as N,
            ReservedSymbol as S, ReservedWord as W, StringLiteral as L, UserSymbol as U,
        };
        let id = source_id(1);
        let check = |parts: &[(ParserTokenKind, &str)], valid: bool, uniform: bool| {
            let mut end = 0;
            let tokens = parts
                .iter()
                .map(|&(kind, text)| {
                    let start = end;
                    end += text.len();
                    token(id, kind, text, start, end)
                })
                .collect();
            let mut request = ParseRequest::new(id, Edition::new("2026"), tokens, vec![]);
            if uniform {
                request.string_required_context = StringRequiredContext::UniformForTest;
            }
            assert_eq!(super::lexer_stream(&request), valid, "{parts:?}");
        };
        for left in [(I, "x"), (W, "lemma"), (U, "word"), (A, "@name")] {
            for right in [(I, "x"), (W, "end"), (U, "word"), (N, "2"), (E, "'")] {
                check(&[left, right], false, false);
            }
            check(&[left, (S, ";")], true, false);
        }
        for right in [(I, "x"), (W, "lemma"), (U, "word"), (A, "@name")] {
            check(&[(N, "1"), right], true, false);
        }
        for parts in [
            &[(N, "1"), (N, "2")][..],
            &[(N, "1"), (U, "2-x")],
            &[(U, "1")],
            &[(S, ":"), (S, "=")],
            &[(S, "."), (S, "..")],
            &[(U, "."), (S, "=")],
            &[(S, ":"), (S, ":")],
            &[(S, ";;")],
            &[(E, "|"), (E, "-"), (E, ">")],
            &[(E, "<"), (E, ">")],
            &[(E, "@"), (S, "[")],
            &[(E, "@"), (I, "a")],
            &[(I, "x"), (S, "-"), (S, ";")],
            &[(I, "x"), (S, "-"), (U, "adj+")],
            &[(I, "x"), (L, "\"a\"")],
            &[(S, "("), (L, "'a''b'")],
            &[(S, "("), (E, "\""), (I, "x"), (E, "\"")],
            &[(S, ","), (E, "'x'")],
            &[(S, "("), (E, "'bad")],
        ] {
            check(parts, false, false);
        }
        for text in [
            ";", "lemma", "x", "abc", "0", "12", "@[", "@name", " ", "\n", "??",
        ] {
            check(&[(E, text)], false, false);
        }
        for parts in [
            &[(I, "x"), (S, "-"), (U, "adj")][..],
            &[(I, "x"), (S, "-"), (W, "end")],
            &[(U, "+x"), (W, "end")],
            &[(S, ";"), (U, "1")],
            &[(S, ":="), (S, "=")],
            &[(U, "."), (S, ";")],
            &[(S, "@["), (I, "x"), (S, "]")],
            &[(E, "@"), (N, "1")],
            &[(I, "a"), (E, "π"), (I, "b")],
            &[(N, "1"), (E, "?"), (N, "2")],
            &[(S, "("), (L, "'a\\':: π'"), (S, ")")],
            &[(S, ","), (E, "\"a\\q\""), (I, "b")],
        ] {
            check(parts, true, false);
        }
        check(&[(E, ";"), (E, "a"), (L, "'x'")], true, true);
        check(
            &[(E, "12"), (E, "@name"), (E, "@["), (E, "'bad")],
            true,
            true,
        );
        check(&[(E, "'bad"), (E, ";")], false, true);
    }

    #[test]
    fn well_formed_token_stream_parses_to_surface_ast_preserving_order_and_ranges() {
        let source_id = source_id(1);
        let tokens = vec![
            token(source_id, ParserTokenKind::Identifier, "alpha", 0, 5),
            token(source_id, ParserTokenKind::ReservedSymbol, ";", 5, 6),
            token(source_id, ParserTokenKind::Identifier, "beta", 7, 11),
        ];

        let output = parse(ParseRequest::new(
            source_id,
            Edition::new("2026"),
            tokens,
            Vec::new(),
        ));

        assert!(output.diagnostics.is_empty());
        let ast = output.ast.expect("well-formed token stream should parse");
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
    fn operator_fixity_drives_pratt_precedence() {
        let source_id = source_id(2);
        let tokens = vec![
            token(source_id, ParserTokenKind::Identifier, "a", 0, 1),
            token(source_id, ParserTokenKind::UserSymbol, "++", 2, 4),
            token(source_id, ParserTokenKind::Identifier, "b", 5, 6),
            token(source_id, ParserTokenKind::UserSymbol, "**", 7, 9),
            token(source_id, ParserTokenKind::Identifier, "c", 10, 11),
        ];

        let output = parse(ParseRequest::new(
            source_id,
            Edition::new("2026"),
            tokens,
            vec![
                OperatorFixityEntry::new("++", 10, OperatorAssociativity::Left),
                OperatorFixityEntry::new("**", 20, OperatorAssociativity::Right),
            ],
        ));

        assert!(output.diagnostics.is_empty());
        let ast = output.ast.expect("expression should parse");
        let root = ast
            .expression_root()
            .expect("fixity input should build an expression");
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
    fn operator_fixity_is_ignored_before_active_from() {
        let source_id = source_id(2);
        let tokens = vec![
            token(source_id, ParserTokenKind::Identifier, "a", 0, 1),
            token(source_id, ParserTokenKind::UserSymbol, "++", 2, 4),
            token(source_id, ParserTokenKind::Identifier, "b", 5, 6),
        ];

        let output = parse(ParseRequest::new(
            source_id,
            Edition::new("2026"),
            tokens,
            vec![
                OperatorFixityEntry::new("++", 10, OperatorAssociativity::Left).with_active_from(5),
            ],
        ));

        let ast = output.ast.expect("parser should still return an AST");
        assert!(
            ast.expression_root().is_none(),
            "future operator metadata must not parse an earlier token as infix"
        );
    }

    #[test]
    fn latest_active_operator_fixity_wins_for_same_spelling() {
        let source_id = source_id(2);
        let tokens = vec![
            token(source_id, ParserTokenKind::Identifier, "a", 0, 1),
            token(source_id, ParserTokenKind::UserSymbol, "++", 2, 4),
            token(source_id, ParserTokenKind::Identifier, "b", 5, 6),
        ];

        let output = parse(ParseRequest::new(
            source_id,
            Edition::new("2026"),
            tokens,
            vec![
                OperatorFixityEntry::new("++", 10, OperatorAssociativity::Left),
                OperatorFixityEntry::new("++", 80, OperatorAssociativity::Right)
                    .with_active_from(2),
            ],
        ));

        let ast = output.ast.expect("expression should parse");
        let root = ast.expression_root().expect("expression should have root");
        let SurfaceNodeKind::InfixExpression(root_operator) = &ast.node(root).unwrap().kind else {
            panic!("expected infix expression root");
        };
        assert_eq!(root_operator.precedence, 80);
        assert_eq!(
            root_operator.associativity,
            SurfaceOperatorAssociativity::Right
        );
    }

    #[test]
    fn latest_active_operator_fixity_shadows_older_different_fixity() {
        let source_id = source_id(2);
        let tokens = vec![
            token(source_id, ParserTokenKind::Identifier, "a", 0, 1),
            token(source_id, ParserTokenKind::UserSymbol, "++", 2, 4),
            token(source_id, ParserTokenKind::Identifier, "b", 5, 6),
        ];

        let output = parse(ParseRequest::new(
            source_id,
            Edition::new("2026"),
            tokens,
            vec![
                OperatorFixityEntry::new("++", 10, OperatorAssociativity::Left),
                OperatorFixityEntry::prefix("++", 80).with_active_from(2),
            ],
        ));

        let ast = output.ast.expect("parser should still return an AST");
        assert_eq!(
            ast.expression_root(),
            None,
            "newer prefix metadata should prevent older infix metadata from parsing the token"
        );
    }

    #[test]
    fn right_associative_operator_groups_to_the_right() {
        let source_id = source_id(3);
        let tokens = vec![
            token(source_id, ParserTokenKind::Identifier, "a", 0, 1),
            token(source_id, ParserTokenKind::UserSymbol, "**", 2, 4),
            token(source_id, ParserTokenKind::Identifier, "b", 5, 6),
            token(source_id, ParserTokenKind::UserSymbol, "**", 7, 9),
            token(source_id, ParserTokenKind::Identifier, "c", 10, 11),
        ];

        let output = parse(ParseRequest::new(
            source_id,
            Edition::new("2026"),
            tokens,
            vec![OperatorFixityEntry::new(
                "**",
                20,
                OperatorAssociativity::Right,
            )],
        ));

        assert!(output.diagnostics.is_empty());
        let ast = output.ast.expect("expression should parse");
        let root = ast.expression_root().expect("expression should have root");
        let SurfaceNodeKind::InfixExpression(root_operator) = &ast.node(root).unwrap().kind else {
            panic!("expected infix expression root");
        };
        assert_eq!(root_operator.spelling.as_ref(), "**");
        assert_eq!(root_operator.precedence, 20);
        assert_eq!(
            root_operator.associativity,
            SurfaceOperatorAssociativity::Right
        );
        let right_child = ast.node(root).unwrap().children[2];
        let SurfaceNodeKind::InfixExpression(right_operator) = &ast.node(right_child).unwrap().kind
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
    fn error_recovery_tokens_preserve_original_text_and_emit_diagnostic() {
        let source_id = source_id(4);
        let tokens = vec![token(source_id, ParserTokenKind::ErrorRecovery, "@", 4, 5)];

        let output = parse(ParseRequest::new(
            source_id,
            Edition::new("2026"),
            tokens,
            Vec::new(),
        ));

        assert_eq!(output.diagnostics.len(), 1);
        assert_eq!(
            output.diagnostics[0].code,
            SyntaxDiagnosticCode::UnexpectedErrorToken
        );
        let ast = output.ast.expect("recovered token should preserve AST");
        assert_eq!(ast.token_texts(), vec!["@"]);
        let node = ast.node(ast.token_nodes()[0]).unwrap();
        assert!(node.recovered);
        let SurfaceNodeKind::Token(token) = &node.kind else {
            panic!("expected recovered token node");
        };
        assert_eq!(token.kind, mizar_syntax::SurfaceTokenKind::ErrorRecovery);
    }

    #[test]
    fn missing_end_recovers_at_eof_with_error_node() {
        let source_id = source_id(5);
        let tokens = vec![
            token(
                source_id,
                ParserTokenKind::ReservedWord,
                "definition",
                0,
                10,
            ),
            token(source_id, ParserTokenKind::ReservedWord, "theorem", 11, 18),
        ];

        let output = parse(ParseRequest::new(
            source_id,
            Edition::new("2026"),
            tokens,
            Vec::new(),
        ));

        assert_eq!(output.diagnostics.len(), 2);
        assert_eq!(output.diagnostics[0].code, SyntaxDiagnosticCode::MissingEnd);
        assert_eq!(
            output.diagnostics[1].code,
            SyntaxDiagnosticCode::MissingSemicolon
        );
        assert_eq!(
            output.diagnostics[0].primary,
            SourceRange {
                source_id,
                start: 18,
                end: 18,
            }
        );
        assert_eq!(
            output.diagnostics[0].secondary,
            vec![mizar_session::SourceAnchor::Range(SourceRange {
                source_id,
                start: 0,
                end: 10,
            })]
        );
        let ast = output
            .ast
            .expect("missing end should recover a surface AST");
        let recovery_node = ast
            .nodes()
            .iter()
            .enumerate()
            .find(|node| {
                matches!(
                    &node.1.kind,
                    SurfaceNodeKind::ErrorRecovery(SyntaxRecoveryKind::MissingEnd)
                )
            })
            .expect("missing end should create an explicit recovery node");
        assert!(recovery_node.1.recovered);
        assert_eq!(
            recovery_node.1.range,
            SourceRange {
                source_id,
                start: 18,
                end: 18,
            }
        );
        assert!(recovery_node.1.children.is_empty());
        let root = ast.root().expect("recovered AST should have a root");
        assert!(
            ast.node(root)
                .unwrap()
                .children
                .iter()
                .any(|child| child.index() == recovery_node.0),
            "recovery node should be reachable from the root"
        );
    }

    #[test]
    fn block_content_keywords_do_not_trigger_missing_end_recovery() {
        let source_id = source_id(13);
        let tokens = vec![
            token(
                source_id,
                ParserTokenKind::ReservedWord,
                "definition",
                0,
                10,
            ),
            token(source_id, ParserTokenKind::ReservedWord, "property", 11, 19),
            token(source_id, ParserTokenKind::ReservedWord, "end", 20, 23),
            token(source_id, ParserTokenKind::ReservedSymbol, ";", 23, 24),
        ];

        let output = parse(ParseRequest::new(
            source_id,
            Edition::new("2026"),
            tokens,
            Vec::new(),
        ));

        assert!(
            !output.diagnostics.is_empty(),
            "incomplete direct property syntax should use Task-48 recovery"
        );
        assert!(
            output
                .diagnostics
                .iter()
                .all(|diagnostic| diagnostic.code != SyntaxDiagnosticCode::MissingEnd)
        );
        assert!(
            output.ast.is_some(),
            "matching end should keep the minimal surface AST recoverable"
        );
    }

    #[test]
    fn algorithm_do_body_does_not_make_outer_end_unrecoverable() {
        let source_id = source_id(14);
        let tokens = vec![
            token(
                source_id,
                ParserTokenKind::ReservedWord,
                "definition",
                0,
                10,
            ),
            token(
                source_id,
                ParserTokenKind::ReservedWord,
                "algorithm",
                11,
                20,
            ),
            token(source_id, ParserTokenKind::ReservedWord, "do", 21, 23),
            token(source_id, ParserTokenKind::ReservedWord, "end", 24, 27),
            token(source_id, ParserTokenKind::ReservedWord, "end", 28, 31),
            token(source_id, ParserTokenKind::ReservedSymbol, ";", 31, 32),
        ];

        let output = parse(ParseRequest::new(
            source_id,
            Edition::new("2026"),
            tokens,
            Vec::new(),
        ));

        assert!(output.diagnostics.is_empty());
        assert!(
            output.ast.is_some(),
            "nested algorithm/do ends should not make the outer end stray"
        );
    }

    #[test]
    fn algorithm_control_blocks_match_their_own_end_before_outer_algorithm_end() {
        let source_id = source_id(15);
        for (block_tokens, block_end_start, outer_end_start) in [
            (vec![("if", ParserTokenKind::ReservedWord)], 21, 25),
            (vec![("while", ParserTokenKind::ReservedWord)], 24, 28),
            (
                vec![
                    ("for", ParserTokenKind::ReservedWord),
                    ("i", ParserTokenKind::Identifier),
                    ("=", ParserTokenKind::ReservedSymbol),
                ],
                26,
                30,
            ),
            (
                vec![
                    ("for", ParserTokenKind::ReservedWord),
                    ("x", ParserTokenKind::Identifier),
                    ("in", ParserTokenKind::ReservedWord),
                ],
                27,
                31,
            ),
            (vec![("match", ParserTokenKind::ReservedWord)], 24, 28),
            (vec![("claim", ParserTokenKind::ReservedWord)], 24, 28),
        ] {
            let block_name = block_tokens[0].0;
            let mut tokens = vec![token(
                source_id,
                ParserTokenKind::ReservedWord,
                "algorithm",
                0,
                9,
            )];
            let mut offset = 10;
            for (text, kind) in block_tokens {
                tokens.push(token(source_id, kind, text, offset, offset + text.len()));
                offset += text.len() + 1;
            }
            tokens.extend([
                token(
                    source_id,
                    ParserTokenKind::ReservedWord,
                    "end",
                    block_end_start,
                    block_end_start + 3,
                ),
                token(
                    source_id,
                    ParserTokenKind::ReservedWord,
                    "end",
                    outer_end_start,
                    outer_end_start + 3,
                ),
            ]);

            let output = parse(ParseRequest::new(
                source_id,
                Edition::new("2026"),
                tokens,
                Vec::new(),
            ));

            assert!(
                output.diagnostics.is_empty(),
                "{block_name} should consume the inner end without making the outer end stray"
            );
            assert!(
                output.ast.is_some(),
                "{block_name} nested inside algorithm should remain recoverable"
            );
        }
    }

    #[test]
    fn quantifier_for_does_not_open_recovery_block() {
        let source_id = source_id(16);
        let tokens = vec![
            token(
                source_id,
                ParserTokenKind::ReservedWord,
                "definition",
                0,
                10,
            ),
            token(source_id, ParserTokenKind::ReservedWord, "pred", 11, 15),
            token(source_id, ParserTokenKind::Identifier, "P", 16, 17),
            token(source_id, ParserTokenKind::ReservedSymbol, ":", 18, 19),
            token(source_id, ParserTokenKind::Identifier, "R", 20, 21),
            token(source_id, ParserTokenKind::ReservedWord, "means", 22, 27),
            token(source_id, ParserTokenKind::ReservedWord, "for", 28, 31),
            token(source_id, ParserTokenKind::Identifier, "x", 32, 33),
            token(source_id, ParserTokenKind::ReservedWord, "being", 34, 39),
            token(source_id, ParserTokenKind::ReservedWord, "set", 40, 43),
            token(source_id, ParserTokenKind::ReservedWord, "holds", 44, 49),
            token(source_id, ParserTokenKind::ReservedWord, "thesis", 50, 56),
            token(source_id, ParserTokenKind::ReservedSymbol, ";", 56, 57),
            token(source_id, ParserTokenKind::ReservedWord, "end", 58, 61),
            token(source_id, ParserTokenKind::ReservedSymbol, ";", 61, 62),
        ];

        let output = parse(ParseRequest::new(
            source_id,
            Edition::new("2026"),
            tokens,
            Vec::new(),
        ));

        assert!(
            output.diagnostics.is_empty(),
            "formula quantifiers must not consume a surrounding block end"
        );
        assert!(output.ast.is_some());
    }

    #[test]
    fn match_otherwise_branch_matches_its_own_end() {
        let source_id = source_id(17);
        let tokens = vec![
            token(source_id, ParserTokenKind::ReservedWord, "algorithm", 0, 9),
            token(source_id, ParserTokenKind::ReservedWord, "match", 10, 15),
            token(source_id, ParserTokenKind::ReservedWord, "case", 20, 24),
            token(source_id, ParserTokenKind::ReservedWord, "end", 30, 33),
            token(source_id, ParserTokenKind::ReservedSymbol, ";", 33, 34),
            token(
                source_id,
                ParserTokenKind::ReservedWord,
                "otherwise",
                35,
                44,
            ),
            token(source_id, ParserTokenKind::ReservedWord, "end", 50, 53),
            token(source_id, ParserTokenKind::ReservedSymbol, ";", 53, 54),
            token(source_id, ParserTokenKind::ReservedWord, "end", 55, 58),
            token(source_id, ParserTokenKind::ReservedSymbol, ";", 58, 59),
            token(source_id, ParserTokenKind::ReservedWord, "end", 60, 63),
        ];

        let output = parse(ParseRequest::new(
            source_id,
            Edition::new("2026"),
            tokens,
            Vec::new(),
        ));

        assert!(output.diagnostics.is_empty());
        assert!(output.ast.is_some());
    }

    #[test]
    fn algorithm_if_after_statement_separator_matches_its_own_end() {
        let source_id = source_id(21);
        let tokens = vec![
            token(source_id, ParserTokenKind::ReservedWord, "algorithm", 0, 9),
            token(source_id, ParserTokenKind::Identifier, "x", 10, 11),
            token(source_id, ParserTokenKind::ReservedSymbol, ";", 11, 12),
            token(source_id, ParserTokenKind::ReservedWord, "if", 13, 15),
            token(source_id, ParserTokenKind::Identifier, "P", 16, 17),
            token(source_id, ParserTokenKind::ReservedWord, "do", 18, 20),
            token(source_id, ParserTokenKind::ReservedWord, "end", 21, 24),
            token(source_id, ParserTokenKind::ReservedSymbol, ";", 24, 25),
            token(source_id, ParserTokenKind::ReservedWord, "end", 26, 29),
        ];

        let output = parse(ParseRequest::new(
            source_id,
            Edition::new("2026"),
            tokens,
            Vec::new(),
        ));

        assert!(output.diagnostics.is_empty());
        assert!(output.ast.is_some());
    }

    #[test]
    fn else_if_chain_uses_one_recovery_block_for_the_if_chain() {
        let source_id = source_id(18);
        let tokens = vec![
            token(source_id, ParserTokenKind::ReservedWord, "algorithm", 0, 9),
            token(source_id, ParserTokenKind::ReservedWord, "if", 10, 12),
            token(source_id, ParserTokenKind::ReservedWord, "else", 18, 22),
            token(source_id, ParserTokenKind::ReservedWord, "if", 23, 25),
            token(source_id, ParserTokenKind::ReservedWord, "end", 31, 34),
            token(source_id, ParserTokenKind::ReservedWord, "end", 35, 38),
        ];

        let output = parse(ParseRequest::new(
            source_id,
            Edition::new("2026"),
            tokens,
            Vec::new(),
        ));

        assert!(output.diagnostics.is_empty());
        assert!(output.ast.is_some());
    }

    #[test]
    fn partially_closed_nested_blocks_recover_missing_outer_end() {
        let source_id = source_id(19);
        let tokens = vec![
            token(
                source_id,
                ParserTokenKind::ReservedWord,
                "definition",
                0,
                10,
            ),
            token(
                source_id,
                ParserTokenKind::ReservedWord,
                "algorithm",
                11,
                20,
            ),
            token(source_id, ParserTokenKind::ReservedWord, "end", 21, 24),
        ];

        let output = parse(ParseRequest::new(
            source_id,
            Edition::new("2026"),
            tokens,
            Vec::new(),
        ));

        assert_eq!(output.diagnostics.len(), 2);
        assert_eq!(output.diagnostics[0].code, SyntaxDiagnosticCode::MissingEnd);
        assert_eq!(
            output.diagnostics[1].code,
            SyntaxDiagnosticCode::MissingSemicolon
        );
        assert_eq!(
            output.diagnostics[0].primary,
            SourceRange {
                source_id,
                start: 24,
                end: 24,
            }
        );
        assert_eq!(
            output.diagnostics[0].secondary,
            vec![mizar_session::SourceAnchor::Range(SourceRange {
                source_id,
                start: 0,
                end: 10,
            })]
        );
        let ast = output
            .ast
            .expect("partially closed nested blocks should recover");
        let recovery_node = ast
            .nodes()
            .iter()
            .find(|node| {
                matches!(
                    &node.kind,
                    SurfaceNodeKind::ErrorRecovery(SyntaxRecoveryKind::MissingEnd)
                )
            })
            .expect("outer missing end should create an explicit recovery node");
        assert!(recovery_node.children.is_empty());
    }

    #[test]
    fn unrecoverable_stream_returns_no_ast_with_diagnostic() {
        let source_id = source_id(6);
        let tokens = vec![token(source_id, ParserTokenKind::ReservedWord, "end", 0, 3)];

        let output = parse(ParseRequest::new(
            source_id,
            Edition::new("2026"),
            tokens,
            Vec::new(),
        ));

        assert!(output.ast.is_none());
        assert_eq!(output.diagnostics.len(), 1);
        assert_eq!(
            output.diagnostics[0].code,
            SyntaxDiagnosticCode::UnrecoverableInput
        );
        assert_eq!(
            output.diagnostics[0].primary,
            SourceRange {
                source_id,
                start: 0,
                end: 3,
            }
        );
    }

    #[test]
    fn stray_end_after_closed_block_is_unrecoverable() {
        let source_id = source_id(20);
        let tokens = vec![
            token(
                source_id,
                ParserTokenKind::ReservedWord,
                "definition",
                0,
                10,
            ),
            token(source_id, ParserTokenKind::ReservedWord, "end", 11, 14),
            token(source_id, ParserTokenKind::ReservedWord, "end", 15, 18),
        ];

        let output = parse(ParseRequest::new(
            source_id,
            Edition::new("2026"),
            tokens,
            Vec::new(),
        ));

        assert!(output.ast.is_none());
        assert_eq!(output.diagnostics.len(), 1);
        assert_eq!(
            output.diagnostics[0].code,
            SyntaxDiagnosticCode::UnrecoverableInput
        );
        assert_eq!(
            output.diagnostics[0].primary,
            SourceRange {
                source_id,
                start: 15,
                end: 18,
            }
        );
    }

    #[test]
    fn missing_string_literal_in_string_required_context_emits_diagnostic() {
        let source_id = source_id(7);
        let tokens = vec![token(
            source_id,
            ParserTokenKind::Identifier,
            "not_a_string",
            0,
            12,
        )];

        let output = parse(
            ParseRequest::new(source_id, Edition::new("2026"), tokens, Vec::new())
                .with_string_required_context(StringRequiredContext::UniformForTest),
        );

        assert_eq!(output.diagnostics.len(), 1);
        assert_eq!(
            output.diagnostics[0].code,
            SyntaxDiagnosticCode::MissingStringLiteral
        );
        assert_eq!(
            output.diagnostics[0].primary,
            SourceRange {
                source_id,
                start: 0,
                end: 12,
            }
        );
        let ast = output
            .ast
            .expect("missing string literal should recover a surface AST");
        let recovery_node = ast
            .nodes()
            .iter()
            .enumerate()
            .find(|node| {
                matches!(
                    &node.1.kind,
                    SurfaceNodeKind::ErrorRecovery(SyntaxRecoveryKind::MissingStringLiteral)
                )
            })
            .expect("missing string literal should create an explicit recovery node");
        assert!(recovery_node.1.recovered);
        assert_eq!(
            recovery_node.1.range,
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
                .any(|child| child.index() == recovery_node.0),
            "recovery node should be reachable from the root"
        );
    }

    #[test]
    fn non_associative_operator_chains_emit_diagnostic() {
        let source_id = source_id(8);
        let tokens = vec![
            token(source_id, ParserTokenKind::Identifier, "a", 0, 1),
            token(source_id, ParserTokenKind::ReservedSymbol, "=", 2, 3),
            token(source_id, ParserTokenKind::Identifier, "b", 4, 5),
            token(source_id, ParserTokenKind::ReservedSymbol, "=", 6, 7),
            token(source_id, ParserTokenKind::Identifier, "c", 8, 9),
        ];

        let output = parse(ParseRequest::new(
            source_id,
            Edition::new("2026"),
            tokens,
            vec![OperatorFixityEntry::new(
                "=",
                10,
                OperatorAssociativity::NonAssociative,
            )],
        ));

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
        let ast = output.ast.expect("expression should parse");
        let root = ast.expression_root().expect("expression should have root");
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
    fn different_non_associative_operators_at_same_precedence_do_not_chain_diagnose() {
        let source_id = source_id(9);
        let tokens = vec![
            token(source_id, ParserTokenKind::Identifier, "a", 0, 1),
            token(source_id, ParserTokenKind::ReservedSymbol, "=", 2, 3),
            token(source_id, ParserTokenKind::Identifier, "b", 4, 5),
            token(source_id, ParserTokenKind::ReservedSymbol, "<>", 6, 8),
            token(source_id, ParserTokenKind::Identifier, "c", 9, 10),
        ];

        let output = parse(ParseRequest::new(
            source_id,
            Edition::new("2026"),
            tokens,
            vec![
                OperatorFixityEntry::new("=", 10, OperatorAssociativity::NonAssociative),
                OperatorFixityEntry::new("<>", 10, OperatorAssociativity::NonAssociative),
            ],
        ));

        assert!(output.diagnostics.is_empty());
    }

    #[test]
    fn recovered_and_unknown_tokens_do_not_become_infix_operators() {
        let source_id = source_id(10);
        for kind in [ParserTokenKind::ErrorRecovery, ParserTokenKind::Unknown] {
            let tokens = vec![
                token(source_id, ParserTokenKind::Identifier, "a", 0, 1),
                token(source_id, kind, "++", 2, 4),
                token(source_id, ParserTokenKind::Identifier, "b", 5, 6),
            ];

            let output = parse(ParseRequest::new(
                source_id,
                Edition::new("2026"),
                tokens,
                vec![OperatorFixityEntry::new(
                    "++",
                    10,
                    OperatorAssociativity::Left,
                )],
            ));

            let ast = output.ast.expect("parser should preserve token stream");
            assert_eq!(ast.expression_root(), None);
            assert_eq!(ast.token_texts(), vec!["a", "++", "b"]);
        }
    }

    #[test]
    fn separator_and_unknown_tokens_do_not_satisfy_right_operand() {
        let source_id = source_id(11);
        for kind in [
            ParserTokenKind::ReservedSymbol,
            ParserTokenKind::ReservedWord,
            ParserTokenKind::Unknown,
        ] {
            let tokens = vec![
                token(source_id, ParserTokenKind::Identifier, "a", 0, 1),
                token(source_id, ParserTokenKind::UserSymbol, "++", 2, 4),
                token(source_id, kind, ";", 5, 6),
            ];

            let output = parse(ParseRequest::new(
                source_id,
                Edition::new("2026"),
                tokens,
                vec![OperatorFixityEntry::new(
                    "++",
                    10,
                    OperatorAssociativity::Left,
                )],
            ));

            assert_eq!(output.diagnostics.len(), 1);
            assert_eq!(
                output.diagnostics[0].code,
                SyntaxDiagnosticCode::DanglingOperator
            );
            assert_eq!(
                output.diagnostics[0].primary,
                SourceRange {
                    source_id,
                    start: 2,
                    end: 4,
                }
            );
        }
    }

    #[test]
    fn max_precedence_left_and_non_associative_operators_keep_binding_shape() {
        let source_id = source_id(12);
        let tokens = vec![
            token(source_id, ParserTokenKind::Identifier, "a", 0, 1),
            token(source_id, ParserTokenKind::UserSymbol, "++", 2, 4),
            token(source_id, ParserTokenKind::Identifier, "b", 5, 6),
            token(source_id, ParserTokenKind::UserSymbol, "++", 7, 9),
            token(source_id, ParserTokenKind::Identifier, "c", 10, 11),
        ];

        let left_output = parse(ParseRequest::new(
            source_id,
            Edition::new("2026"),
            tokens.clone(),
            vec![OperatorFixityEntry::new(
                "++",
                u8::MAX,
                OperatorAssociativity::Left,
            )],
        ));
        assert!(left_output.diagnostics.is_empty());
        let left_ast = left_output.ast.expect("left expression should parse");
        let left_root = left_ast.expression_root().unwrap();
        let SurfaceNodeKind::InfixExpression(_) = &left_ast.node(left_root).unwrap().kind else {
            panic!("expected infix expression root");
        };
        let left_child = left_ast.node(left_root).unwrap().children[0];
        let SurfaceNodeKind::InfixExpression(_) = &left_ast.node(left_child).unwrap().kind else {
            panic!("expected max-precedence left operator to associate left");
        };

        let non_associative_output = parse(ParseRequest::new(
            source_id,
            Edition::new("2026"),
            tokens,
            vec![OperatorFixityEntry::new(
                "++",
                u8::MAX,
                OperatorAssociativity::NonAssociative,
            )],
        ));
        assert_eq!(non_associative_output.diagnostics.len(), 1);
        assert_eq!(
            non_associative_output.diagnostics[0].code,
            SyntaxDiagnosticCode::NonAssociativeOperatorChain
        );
    }

    fn token(
        source_id: SourceId,
        kind: ParserTokenKind,
        text: &str,
        start: usize,
        end: usize,
    ) -> ParserToken {
        ParserToken::new(
            kind,
            text,
            SourceRange {
                source_id,
                start,
                end,
            },
        )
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
}
