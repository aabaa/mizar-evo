use crate::{
    OperatorFixity, OperatorFixityEntry, ParseOutput, ParseRequest, ParserToken, ParserTokenKind,
    cursor::TokenCursor, event::SyntaxEvent, event::SyntaxEventSink, recovery,
};
use mizar_session::SourceRange;
use mizar_syntax::{
    SurfaceBuilderNodeId, SurfaceNodeKind, SurfaceTokenKind, SurfaceTriviaBuilder,
    SyntaxDiagnostic, SyntaxDiagnosticCode, SyntaxRecoveryKind,
};
use std::{collections::BTreeMap, sync::Arc};

pub(crate) struct Parser {
    pub(super) request: ParseRequest,
    pub(super) events: SyntaxEventSink,
    pub(super) token_node_ids: Vec<SurfaceBuilderNodeId>,
    pub(super) diagnostics: Vec<SyntaxDiagnostic>,
    pub(super) fixity: BTreeMap<Arc<str>, Vec<OperatorFixityEntry>>,
    pub(super) trivia: SurfaceTriviaBuilder,
    pub(super) template_definition_depth: usize,
    pub(super) in_algorithm_parameter: bool,
    // Some during signature types, true only for positional inputs.
    pub(super) signature_inputs: Option<bool>,
    // Declaration token and whether it supplies an assertion type head.
    pub(super) assertion_bindings: Vec<(usize, bool)>,
    pub(super) assertion_head: Option<usize>,
    pub(super) predicate_templates: BTreeMap<Arc<str>, bool>,
    pub(super) formula_closing_parens: Option<Vec<Option<usize>>>,
    pub(super) predicate_parentheses: Option<Vec<Option<(usize, bool)>>>,
}

impl Parser {
    pub(crate) fn new(request: ParseRequest) -> Self {
        let source_id = request.source_id;
        let mut fixity: BTreeMap<Arc<str>, Vec<OperatorFixityEntry>> = BTreeMap::new();
        for entry in request.operator_fixity.iter().cloned() {
            fixity
                .entry(entry.spelling.clone())
                .or_default()
                .push(entry);
        }
        for entries in fixity.values_mut() {
            sort_operator_fixity_entries(entries);
        }
        Self {
            events: SyntaxEventSink::new(request.source_id),
            request,
            token_node_ids: Vec::new(),
            diagnostics: Vec::new(),
            fixity,
            trivia: SurfaceTriviaBuilder::new(source_id),
            template_definition_depth: 0,
            in_algorithm_parameter: false,
            signature_inputs: None,
            assertion_bindings: Vec::new(),
            assertion_head: None,
            predicate_templates: BTreeMap::new(),
            formula_closing_parens: None,
            predicate_parentheses: None,
        }
    }

    pub(crate) fn parse(mut self) -> ParseOutput {
        self.add_token_nodes();
        if self.recover_syntax() == recovery::RecoveryOutcome::Unrecoverable {
            return ParseOutput {
                ast: None,
                diagnostics: self.diagnostics,
            };
        }
        let expression_root = self.parse_expression();
        let module = self.parse_compilation_unit();
        let root = self.add_root(expression_root, module.id, &module.recovery_nodes);
        let events = self.events;
        let trivia = self.trivia.finish();
        ParseOutput {
            ast: Some(
                events
                    .finish(Some(root), expression_root)
                    .with_trivia(trivia),
            ),
            diagnostics: self.diagnostics,
        }
    }

    pub(super) fn add_token_nodes(&mut self) {
        let tokens = self.request.tokens.clone();
        let mut cursor = TokenCursor::new(self.request.source_id, &tokens);
        while let Some(token) = cursor.advance() {
            let id = if token.kind == ParserTokenKind::ErrorRecovery {
                self.diagnostics.push(SyntaxDiagnostic::new(
                    SyntaxDiagnosticCode::UnexpectedErrorToken,
                    "error-recovery token reached the parser",
                    token.span,
                ));
                self.events.emit(SyntaxEvent::Token {
                    kind: surface_token_kind(token.kind),
                    text: token.text.clone(),
                    range: token.span,
                    recovered: true,
                })
            } else {
                self.events.emit(SyntaxEvent::Token {
                    kind: surface_token_kind(token.kind),
                    text: token.text.clone(),
                    range: token.span,
                    recovered: false,
                })
            };
            self.token_node_ids.push(id);
        }
    }

    pub(super) fn add_recovery_node(
        &mut self,
        recovery_kind: SyntaxRecoveryKind,
        range: SourceRange,
        children: Vec<SurfaceBuilderNodeId>,
    ) -> SurfaceBuilderNodeId {
        self.events.emit(SyntaxEvent::Recovery {
            kind: recovery_kind,
            range,
            children,
        })
    }

    fn add_root(
        &mut self,
        expression_root: Option<SurfaceBuilderNodeId>,
        compilation_unit: SurfaceBuilderNodeId,
        module_recovery_nodes: &[SurfaceBuilderNodeId],
    ) -> SurfaceBuilderNodeId {
        let children = self
            .token_node_ids
            .iter()
            .copied()
            .chain(expression_root)
            .chain([compilation_unit])
            .chain(
                self.events
                    .recovery_node_ids()
                    .iter()
                    .copied()
                    .filter(|id| !module_recovery_nodes.contains(id)),
            )
            .collect::<Vec<_>>();
        let range = self
            .request
            .tokens
            .first()
            .zip(self.request.tokens.last())
            .map_or_else(
                || SourceRange {
                    source_id: self.request.source_id,
                    start: 0,
                    end: 0,
                },
                |(first, last)| SourceRange {
                    source_id: self.request.source_id,
                    start: first.span.start,
                    end: last.span.end,
                },
            );
        self.events.emit(SyntaxEvent::Node {
            kind: SurfaceNodeKind::Root,
            range,
            children,
        })
    }

    pub(super) fn fixities_for_token(&self, token: &ParserToken) -> Option<&[OperatorFixityEntry]> {
        if !matches!(
            token.kind,
            ParserTokenKind::UserSymbol | ParserTokenKind::ReservedSymbol
        ) {
            return None;
        }
        self.fixity.get(&token.text).map(Vec::as_slice)
    }

    pub(super) fn has_active_fixity_for_token(&self, token: &ParserToken) -> bool {
        self.active_fixity_for_token(token).is_some()
    }

    pub(super) fn infix_fixity_for_token(
        &self,
        token: &ParserToken,
    ) -> Option<&OperatorFixityEntry> {
        self.active_fixity_for_token(token)
            .filter(|entry| matches!(entry.fixity, OperatorFixity::Infix(_)))
    }

    pub(super) fn prefix_fixity_for_token(
        &self,
        token: &ParserToken,
    ) -> Option<&OperatorFixityEntry> {
        self.active_fixity_for_token(token)
            .filter(|entry| matches!(entry.fixity, OperatorFixity::Prefix))
    }

    pub(super) fn postfix_fixity_for_token(
        &self,
        token: &ParserToken,
    ) -> Option<&OperatorFixityEntry> {
        self.active_fixity_for_token(token)
            .filter(|entry| matches!(entry.fixity, OperatorFixity::Postfix))
    }

    fn active_fixity_for_token(&self, token: &ParserToken) -> Option<&OperatorFixityEntry> {
        self.fixities_for_token(token)?
            .iter()
            .find(|entry| operator_fixity_active_at(entry, token))
    }
}

fn operator_fixity_active_at(entry: &OperatorFixityEntry, token: &ParserToken) -> bool {
    entry.active_from <= token.span.start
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

fn operator_fixity_sort_key(fixity: OperatorFixity) -> (u8, u8) {
    match fixity {
        OperatorFixity::Prefix => (0, 0),
        OperatorFixity::Infix(associativity) => (1, operator_associativity_sort_key(associativity)),
        OperatorFixity::Postfix => (2, 0),
    }
}

fn operator_associativity_sort_key(associativity: crate::OperatorAssociativity) -> u8 {
    match associativity {
        crate::OperatorAssociativity::Left => 0,
        crate::OperatorAssociativity::Right => 1,
        crate::OperatorAssociativity::NonAssociative => 2,
    }
}

fn surface_token_kind(kind: ParserTokenKind) -> SurfaceTokenKind {
    match kind {
        ParserTokenKind::Identifier => SurfaceTokenKind::Identifier,
        ParserTokenKind::ReservedWord => SurfaceTokenKind::ReservedWord,
        ParserTokenKind::ReservedSymbol => SurfaceTokenKind::ReservedSymbol,
        ParserTokenKind::Numeral => SurfaceTokenKind::Numeral,
        ParserTokenKind::LexemeRun => SurfaceTokenKind::LexemeRun,
        ParserTokenKind::UserSymbol => SurfaceTokenKind::UserSymbol,
        ParserTokenKind::AnnotationMarker => SurfaceTokenKind::AnnotationMarker,
        ParserTokenKind::StringLiteral => SurfaceTokenKind::StringLiteral,
        ParserTokenKind::ErrorRecovery => SurfaceTokenKind::ErrorRecovery,
        ParserTokenKind::Unknown => SurfaceTokenKind::Unknown,
    }
}
