//! Trace raw tokens back to one file. From the workspace root, run
//! ```text
//! cargo run --frozen -p mizar-lexer --example original_positions -- crates/mizar-lexer/examples/fixtures/tide.miz --at 55
//! ```
//! Omit `--at BYTE` for the whole file. The cursor is an original byte offset.
//! Both sides of a seam qualify. A hit shows the entire projection, including
//! other fragments and alternative anchors. Anchors need not spell the token.
//! Byte 55 selects the second CRLF of one two-fragment layout token. Byte 50
//! is inside the removed comment. Byte 74 selects an opaque run after errors.
//! A successful exit means inspection completed. Only a diagnostic-free
//! preprocess and raw scan feed the import and scope hints. No grammar,
//! module identity or name resolution decisions are made here.

use mizar_lexer::{
    RawTokenStream, SourceLineIndex, SourceLoadingMapSegment, SourcePreprocessMapSegment,
    SourceRange, build_scope_skeleton, load_source_text_from_bytes, preprocess_source_for_lexing,
    scan_import_prelude, scan_raw_recoverable,
};
use std::{collections::BTreeSet, env, fs};

fn main() -> Result<(), String> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let usage = "usage: original_positions FILE [--at ORIGINAL_BYTE]";
    let (path, at) = match args.as_slice() {
        [path] => (path, None),
        [path, flag, byte] if flag == "--at" => {
            let offset = byte
                .to_str()
                .and_then(|s| s.parse::<usize>().ok())
                .ok_or(usage)?;
            (path, Some(offset))
        }
        _ => return Err(usage.into()),
    };
    let bytes = fs::read(path).map_err(|e| format!("read {path:?}: {e}"))?;
    let loaded = load_source_text_from_bytes(&bytes).map_err(|e| format!("load {e:?}: {e}"))?;
    if at.is_some_and(|byte| byte > bytes.len()) {
        return Err(format!("original byte outside 0..={}", bytes.len()));
    }

    let original = str::from_utf8(&bytes).expect("loader validated UTF-8");
    let pre = preprocess_source_for_lexing(&loaded.text);
    let raw = scan_raw_recoverable(&pre.lexical_text);
    let file_lines = SourceLineIndex::new(original);
    let lex_lines = SourceLineIndex::new(&pre.lexical_text);
    let project = |span: SourceRange| {
        let Some(map) = &loaded.loading_map else {
            return Some(span);
        };
        SourceRange::try_new(
            map.original_offset_for_loaded(span.start)?,
            map.original_offset_for_loaded(span.end)?,
        )
    };
    let touches = |span: SourceRange| at.is_none_or(|p| span.start <= p && p <= span.end);
    println!("file={path:?} half-open bytes, zero-based line:byte:utf16");
    if let Some(p) = at {
        println!(
            "cursor original={p} utf8_boundary={}",
            original.is_char_boundary(p)
        );
    }
    if let Some(map) = &loaded.loading_map {
        for segment in &map.segments {
            if let SourceLoadingMapSegment::RemovedLeadingBom { original: span } = *segment
                && touches(span)
            {
                println!(
                    "removed BOM original={}",
                    position(original, &file_lines, span)
                );
            }
        }
    }

    let show = |label: &str, lexical: Option<SourceRange>, ranges: Option<Vec<SourceRange>>| {
        let ranges = ranges.unwrap_or_default();
        let fragments: Vec<_> = ranges.iter().copied().map(project).collect();
        let hit = fragments.iter().flatten().copied().any(touches);
        if !hit && !fragments.is_empty() && fragments.iter().all(Option::is_some) {
            return false;
        }
        print!("{label}");
        if let Some(span) = lexical {
            print!(
                " preprocessed={}",
                position(&pre.lexical_text, &lex_lines, span)
            );
            if span.is_empty() && ranges.len() > 1 {
                print!(" ambiguous");
            }
        }
        if ranges.is_empty() {
            print!(" original=unknown");
        }
        println!();
        for (span, mapped) in ranges.iter().zip(fragments) {
            let location = mapped.map_or_else(
                || "unknown".to_owned(),
                |r| position(original, &file_lines, r),
            );
            let relation = match (at, mapped) {
                (Some(_), Some(r)) if !touches(r) => " (elsewhere)",
                (Some(_), Some(r)) if r.is_empty() => " (point)",
                (Some(p), Some(r)) if p == r.start => " (start)",
                (Some(p), Some(r)) if p == r.end => " (end)",
                (Some(_), Some(_)) => " (inside)",
                _ => "",
            };
            println!(
                "  loaded=[{},{}) original={location}{relation}",
                span.start, span.end
            );
        }
        hit
    };
    let lexical = |label: &str, span| {
        show(
            label,
            Some(span),
            pre.preprocess_map.source_ranges_for_lexical(span),
        )
    };

    for diagnostic in &pre.diagnostics {
        show(
            &format!("preprocess {:?} {:?}", diagnostic.code, diagnostic.message),
            None,
            Some(vec![diagnostic.span]),
        );
    }
    for diagnostic in &raw.diagnostics {
        lexical(
            &format!("raw {:?} {:?}", diagnostic.code, diagnostic.message),
            diagnostic.span,
        );
    }
    let mut boundaries = BTreeSet::from([0, pre.lexical_text.len()]);
    for segment in &pre.preprocess_map.segments {
        match *segment {
            SourcePreprocessMapSegment::RemovedComment { source, kind } => {
                show(&format!("removed {kind:?}"), None, Some(vec![source]));
            }
            SourcePreprocessMapSegment::SyntheticWhitespace { lexical: span, .. } => {
                lexical("synthetic layout", span);
                boundaries.extend([span.start, span.end]);
            }
            SourcePreprocessMapSegment::Original { lexical: span, .. } => {
                boundaries.extend([span.start, span.end]);
            }
            _ => {}
        }
    }
    let mut hits = 0;
    for token in &raw.tokens {
        let label = format!("token {:?} {:?}", token.kind, token.lexeme);
        if lexical(&label, token.span) {
            hits += 1;
        }
        boundaries.extend([token.span.start, token.span.end]);
    }
    if at.is_some() {
        let note = if hits > 1 { " ambiguous" } else { "" };
        println!("cursor raw_candidates={hits}{note}");
    }
    for byte in boundaries {
        lexical("boundary candidates", SourceRange::new(byte, byte));
    }

    if pre.diagnostics.is_empty() && raw.diagnostics.is_empty() {
        let stream = RawTokenStream::new(raw.tokens);
        let prelude = scan_import_prelude(&stream);
        for import in prelude.imports {
            for segment in import.path.source_segments {
                lexical(
                    &format!("prescan path segment {:?}", import.path.spelling),
                    segment,
                );
            }
            if let Some(alias) = import.alias {
                lexical(&format!("prescan alias {:?}", alias.spelling), alias.span);
            }
        }
        for d in prelude.diagnostics {
            lexical(&format!("prescan {:?} {:?}", d.code, d.message), d.span);
        }
        let skeleton = build_scope_skeleton(&stream);
        for block in skeleton.blocks {
            lexical(&format!("skeleton block {:?}", block.kind), block.range);
        }
        for frame in skeleton.frames {
            for b in frame.bindings {
                lexical(
                    &format!("skeleton {:?} {:?}", b.kind, b.spelling),
                    b.introduced_at,
                );
            }
        }
        for d in skeleton.diagnostics {
            lexical(&format!("skeleton {:?} {:?}", d.code, d.message), d.span);
        }
    }
    Ok(())
}

fn position(text: &str, index: &SourceLineIndex, span: SourceRange) -> String {
    let point = |offset| {
        let Some(loc) = index.location(offset) else {
            return "unknown".to_owned();
        };
        let utf16 = text[offset - loc.column..offset].encode_utf16().count();
        format!("{}:{}:{utf16}", loc.line, loc.column)
    };
    format!(
        "[{},{}) {}..{}",
        span.start,
        span.end,
        point(span.start),
        point(span.end)
    )
}
