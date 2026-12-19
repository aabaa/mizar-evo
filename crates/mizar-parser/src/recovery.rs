use crate::{
    ParserTokenKind, StringRequiredContext,
    cursor::TokenCursor,
    diagnostic::{ExpectedToken, expected_token_diagnostic},
    grammar::Parser,
    sync::{self, SynchronizationBoundary, SynchronizationSet},
};
use mizar_session::{SourceAnchor, SourceRange};
use mizar_syntax::{SyntaxDiagnostic, SyntaxDiagnosticCode, SyntaxRecoveryKind};

impl Parser {
    pub(super) fn recover_syntax(&mut self) -> RecoveryOutcome {
        self.recover_missing_string_literal();
        let block_outcome = self.recover_block_ends();
        if block_outcome == RecoveryOutcome::Unrecoverable {
            RecoveryOutcome::Unrecoverable
        } else {
            RecoveryOutcome::Recovered
        }
    }

    fn recover_missing_string_literal(&mut self) {
        match self.request.string_required_context {
            StringRequiredContext::None => return,
            StringRequiredContext::UniformForTest => {}
        }

        let tokens = self.request.tokens.clone();
        let mut cursor = TokenCursor::new(self.request.source_id, &tokens);
        while cursor
            .current()
            .is_some_and(|token| token.kind == ParserTokenKind::StringLiteral)
        {
            cursor.advance();
        }

        if cursor.is_eof() && !tokens.is_empty() {
            return;
        }

        let span = cursor.current().map_or_else(
            || cursor.eof_range(),
            |token| SourceRange {
                source_id: token.span.source_id,
                start: token.span.start,
                end: token.span.start,
            },
        );
        let mut sync_cursor = TokenCursor::at(self.request.source_id, &tokens, cursor.position());
        let sync = sync::synchronize(&mut sync_cursor, SynchronizationSet::item_boundary());
        let _boundary = sync.boundary;
        let _skipped_range = sync.skipped_range;

        self.diagnostics.push(
            expected_token_diagnostic(
                SyntaxDiagnosticCode::MissingStringLiteral,
                ExpectedToken::new("string literal"),
                cursor.current(),
                cursor.eof_range(),
                "expected string literal at this grammar position",
            )
            .with_recovery_note("insert a string literal before continuing"),
        );
        self.add_recovery_node(SyntaxRecoveryKind::MissingStringLiteral, span, Vec::new());
    }

    pub(super) fn opens_recovery_block_at(&self, position: usize) -> bool {
        self.block_ends.get(position).is_some_and(Option::is_some)
    }

    fn recover_block_ends(&mut self) -> RecoveryOutcome {
        let tokens = self.request.tokens.clone();
        let mut stack = Vec::new();
        let mut cursor = TokenCursor::new(self.request.source_id, &tokens);
        let sync_set = SynchronizationSet::item_boundary();

        while let Some(token) = cursor.current() {
            let boundary = sync::boundary_at(&cursor, sync_set);
            if self.opens_recovery_block_at(cursor.position()) {
                stack.push(cursor.position());
            } else if boundary == Some(SynchronizationBoundary::EndKeyword) {
                if let Some(opener) = stack.pop() {
                    self.block_ends[opener] = Some(cursor.position());
                    cursor.advance();
                    continue;
                }
                self.diagnostics.push(
                    SyntaxDiagnostic::new(
                        SyntaxDiagnosticCode::UnrecoverableInput,
                        "`end` has no matching block opener",
                        token.span,
                    )
                    .with_recovery_note(
                        "remove the stray `end` or add a matching block opener before it",
                    ),
                );
                return RecoveryOutcome::Unrecoverable;
            }
            cursor.advance();
        }

        self.first_unclosed = stack.first().copied();
        for opener in stack.into_iter().rev() {
            let block = &tokens[opener];
            let span = cursor.eof_range();
            self.diagnostics.push(
                SyntaxDiagnostic::new(
                    SyntaxDiagnosticCode::MissingEnd,
                    format!("missing `end` for `{}` block", block.text),
                    span,
                )
                .with_secondary([SourceAnchor::Range(block.span)])
                .with_recovery_note("insert `end` before this synchronization point"),
            );
            self.add_recovery_node(SyntaxRecoveryKind::MissingEnd, span, Vec::new());
        }
        RecoveryOutcome::Recovered
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RecoveryOutcome {
    Recovered,
    Unrecoverable,
}
