//! Inspect a zero-based UTF-8 byte in the original stdin buffer. Ranges exclude the end.
//! Run from the workspace root with the development toolchain.
//!
//!     printf '%s' '"bell" @latex("bell")' | cargo run -q -p mizar-frontend --example explain_lexer_diagnostics -- 0
//!
//! Compare 0 (rejected string candidate), 5 (no valid candidate) and 14 (planned
//! string). To inspect a bad escape, try the backslash at byte 9 below.
//!
//!     printf '%s' '@latex("x\q")' | cargo run -q -p mizar-frontend --example explain_lexer_diagnostics -- 9
//!
//! Only primary disambiguator spans select a diagnostic. This single-buffer
//! example uses local declarations without resolving imports or checking proofs.

use mizar_frontend::{
    lexing::{LexingDiagnosticKind, LexingDiagnosticPayload, TokenizeRequest, tokenize},
    parsing::ParserInputs,
    preprocess::preprocess_loaded,
    span_bridge::{LexerByteSpan, SpanBridge},
};
use mizar_lexer::{SourcePreprocessMapSegment, build_lexical_environment};
use mizar_session::{
    Edition, LoadingMapSegment, SourceAnchor, SourceOriginInput, SourceRange, TextRange,
    source::open_buffer_maps,
};
use std::{error::Error, fmt::Write, io};

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let (Some(byte), None) = (args.next(), args.next()) else {
        return Err("usage: explain_lexer_diagnostics ORIGINAL_BYTE < input.miz".into());
    };
    let byte = byte.parse()?;
    print!("{}", explain(&io::read_to_string(io::stdin())?, byte)?);
    Ok(())
}

fn explain(text: &str, byte: usize) -> Result<String, Box<dyn Error>> {
    if byte >= text.len() || !text.is_char_boundary(byte) {
        return Err("select the first byte of a UTF-8 character in the input".into());
    }
    let (lines, loading) = open_buffer_maps(&SourceOriginInput::OpenBuffer {
        uri: "stdin:///input.miz".into(),
        expected_version: 1,
        actual_version: 1,
        text: text.into(),
    })
    .ok_or("cannot map input")?;
    let id = lines.source_id();
    // Invert only authored segments. Never snap a removed byte to a nearby token.
    let loaded = if let Some(map) = &loading {
        map.segments
            .iter()
            .find_map(|segment| match segment {
                LoadingMapSegment::Original { loaded, original }
                    if (original.start..original.end).contains(&byte) =>
                {
                    Some(loaded.start + (byte - original.start))
                }
                _ => None,
            })
            .ok_or("byte is in a removed BOM or normalized newline")?
    } else {
        byte
    };
    let mut bridge = SpanBridge::new();
    bridge.register_source(id, lines.clone(), loading)?;
    let input = preprocess_loaded(id, lines.source(), &mut bridge)?;
    let lexical = input
        .source_map
        .preprocess_map
        .segments
        .iter()
        .find_map(|segment| match segment {
            SourcePreprocessMapSegment::Original { source, lexical }
                if (source.start..source.end).contains(&loaded) =>
            {
                Some(lexical.start + (loaded - source.start))
            }
            _ => None,
        })
        .ok_or("byte has no authored lexical position")?;
    let env = build_lexical_environment(&[], &[])?;
    let plan = ParserInputs::from_active_environment(Edition::new("2026"), &env)
        .string_required_positions
        .parser_lexing_plan(input.lexical_text.as_str());
    let stream = tokenize(TokenizeRequest::with_plan(&input, &env, plan), &bridge)?;

    let location =
        |range: SourceRange, secondary: &[SourceAnchor]| -> Result<String, Box<dyn Error>> {
            let SourceRange {
                source_id,
                start,
                end,
            } = range;
            let mapped = bridge.loaded_mapping(source_id, LexerByteSpan { start, end })?;
            let raw = mapped.original_input.unwrap_or(TextRange::new(start, end));
            let snippet = text.get(raw.start..raw.end).ok_or("invalid input range")?;
            let mut result = format!(
                "loaded {start}..{end} -> stdin {}..{} {snippet:?}",
                raw.start, raw.end
            );
            if !secondary.is_empty() {
                write!(result, " secondary (loaded) {secondary:?}")?;
            }
            Ok(result)
        };
    let plan = &stream.parser_lexing_plan;
    let mode = plan.context_at(lexical).mode();
    let mut report = format!("stdin byte {byte} -> loaded {loaded} -> lexical {lexical}\n");
    if let Some(entry) = plan
        .contexts
        .iter()
        .find(|entry| entry.range.contains(lexical))
    {
        let start = entry.range.start;
        let end = entry.range.end;
        let mapped = bridge.lexical_span(id, LexerByteSpan { start, end })?;
        let origin = location(mapped.primary, &mapped.secondary)?;
        writeln!(
            report,
            "plan {mode:?} at lexical {start}..{end} -> {origin}"
        )?;
    } else {
        writeln!(report, "plan {mode:?} (default)")?;
    }
    let mut found = false;
    for diagnostic in stream.diagnostics() {
        let LexingDiagnosticKind::Lexer(code) = diagnostic.kind else {
            continue;
        };
        let span = diagnostic.primary;
        if span.source_id != id || !(span.start..span.end).contains(&loaded) {
            continue;
        }
        found = true;
        writeln!(report, "{code:?} — {}", diagnostic.message)?;
        let primary = location(span, &diagnostic.secondary)?;
        writeln!(report, "  primary {primary}")?;
        match &diagnostic.payload {
            LexingDiagnosticPayload::ParserContextRejectedCandidate {
                mode,
                rejected_lexeme,
                candidates,
                recovery,
            } => {
                writeln!(
                    report,
                    "  rejected {rejected_lexeme:?} in {mode:?}, recovery {recovery:?}"
                )?;
                for candidate in candidates {
                    let origin = location(candidate.span, &candidate.secondary)?;
                    let (kind, text) = (candidate.kind, &candidate.text);
                    writeln!(report, "  candidate {kind:?} {text:?} at {origin}")?;
                }
            }
            LexingDiagnosticPayload::MalformedStringLiteral {
                opening_quote,
                reason,
                recovery,
            } => {
                writeln!(
                    report,
                    "  quote {opening_quote:?}, reason {reason:?}, recovery {recovery:?}"
                )?;
            }
            LexingDiagnosticPayload::NoValidTokenCandidate {
                rejected_lexeme,
                recovery,
            } => {
                writeln!(
                    report,
                    "  rejected {rejected_lexeme:?}, recovery {recovery:?}"
                )?;
            }
            payload => writeln!(report, "  {payload:?}")?,
        }
    }
    if !found {
        writeln!(report, "No disambiguator diagnostic at this byte.")?;
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "\u{feff}:: π\r\n\"bell\" @latex(\"bell\") @latex(\"π\\q\")";

    #[test]
    fn quote_rejection_preserves_distinct_primary_and_candidate() {
        let report = explain(INPUT, 10).unwrap();
        assert!(report.contains("plan General (default)"));
        assert!(report.contains("ParserContextRejectedCandidate"));
        assert!(report.contains(r#"primary loaded 6..7 -> stdin 10..11 "\"""#));
        assert!(report.contains(r#"rejected "\"" in General, recovery EmitErrorRecoveryToken"#));
        let candidate =
            r#"candidate StringLiteral "\"bell\"" at loaded 6..12 -> stdin 10..16 "\"bell\"""#;
        assert!(report.contains(candidate));
    }

    #[test]
    fn candidate_extent_does_not_expand_the_rejection() {
        assert!(
            explain(INPUT, 11)
                .unwrap()
                .contains("No disambiguator diagnostic")
        );
        let closing = explain(INPUT, 15).unwrap();
        assert!(closing.contains("NoValidTokenCandidate"));
        assert!(closing.contains("recovery EmitErrorRecoveryToken"));
        assert!(!closing.contains("candidate StringLiteral"));
        let planned = explain(INPUT, 24).unwrap();
        assert!(
            planned.contains("StringRequired at lexical 15..21 -> loaded 20..26 -> stdin 24..30")
        );
        assert!(planned.contains("No disambiguator diagnostic"));
    }

    #[test]
    fn bad_escape_inside_planned_unicode_argument_reports_recovery() {
        let report = explain(INPUT, 42).unwrap();
        assert!(report.contains("stdin byte 42 -> loaded 38 -> lexical 33"));
        assert!(report.contains("StringRequired at lexical 30..36"));
        assert!(report.contains("MalformedStringLiteral"));
        assert!(report.contains(r#"primary loaded 35..41 -> stdin 39..45 "\"π\\q\"""#));
        assert!(
            report.contains("UnsupportedEscape { escape: 'q' }, recovery EmitErrorRecoveryToken")
        );
        assert!(!report.contains("candidate StringLiteral"));
    }

    #[test]
    fn removed_or_invalid_positions_do_not_snap_to_a_quote() {
        for byte in [0, 3, 7, 8, 9, 41, INPUT.len(), usize::MAX] {
            assert!(explain(INPUT, byte).is_err(), "byte {byte}");
        }
    }
}
