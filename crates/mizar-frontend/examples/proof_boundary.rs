//! Which `end` closes this `proof`? Run from the repository root.
//!
//!     cargo run --locked -q -p mizar-frontend --example proof_boundary -- examples/proof-boundary/src/Steps.miz 21 38 76 98 135 165
//!
//! Select any byte of either keyword. In Steps.miz (LF) the proof at 21 closes
//! at 165. The earlier occurrences of `end` belong to a comment, a string,
//! an identifier and a nested proof. Select 135 to jump back to that inner
//! opener. The following semicolon belongs to the surrounding statement.
//!
//! To expand each selection just enough to include missing partners, run
//!
//!     cargo run --locked -q -p mizar-frontend --example proof_boundary -- examples/proof-boundary/src/Steps.miz --select 116..138 21..135 113..137
//!
//! The first selection expands to 111..138, the second to 21..168. The
//! third cuts both inner keywords. Partial keywords are reported separately
//! and never trigger expansion on their own.
//!
//! To read the innermost proof at a byte with only its direct subproofs folded, run
//!
//!     cargo run --locked -q -p mizar-frontend --example proof_boundary -- examples/proof-boundary/src/Steps.miz --fold 142
//!
//! The outer proof at 21..168 hides 111..138, leaving the following semicolon
//! visible. The second view expands the marked ranges in memory.
//!
//! Use an import-free edition 2026 file under src/. All positions are
//! zero-based UTF-8 bytes in the saved file, counting BOM and CRLF. Ranges
//! exclude the end. This standalone syntax example does not check proofs.

use mizar_frontend::{
    lexical_env::{
        FrontendLexicalEnvironmentError, LexicalEnvironmentRequest, LexicalSummaryProvider,
        ResolvedImports,
    },
    lexing::TokenKind,
    orchestration::Frontend,
    parsing::MizarParserSeam,
    source::{FrontendSourceLoader, source_unit_from_loaded},
};
use mizar_session::{
    CommentKind, DiskSourceLoader, Edition, InMemorySessionIdAllocator, LoadingMapSegment,
    ModulePath, PackageId, SessionIdAllocator, SnapshotRegistry, SourceInput, SourceOriginInput,
    SourceRange, TextRange, ToolchainInfo, WorkspaceRoot, hash_text, normalize_path,
};
use mizar_syntax::SurfaceTokenKind;
use std::{error::Error, fmt::Write, ops::Range, path::Path};

struct Standalone;

impl LexicalSummaryProvider for Standalone {
    fn resolve_imports(
        &self,
        request: &LexicalEnvironmentRequest<'_>,
    ) -> Result<ResolvedImports, FrontendLexicalEnvironmentError> {
        if !request.import_stubs.is_empty() {
            return Err(FrontendLexicalEnvironmentError::ProviderUnavailable {
                message: "select a source without imports".into(),
            });
        }
        Ok(ResolvedImports {
            imports: vec![],
            summaries: vec![],
            diagnostics: vec![],
        })
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let path = args.next().ok_or("expected a file under src/")?;
    let mut args = args.peekable();
    if args.next_if(|arg| arg == "--fold").is_some() {
        let byte = args.next().ok_or("expected --fold BYTE")?.parse()?;
        if args.next().is_some() {
            return Err("expected --fold BYTE".into());
        }
        print!("{}", inspect(Path::new(&path), &[], &[], Some(byte))?);
        return Ok(());
    }
    if args.next_if(|arg| arg == "--select").is_some() {
        let ranges = args.collect::<Vec<_>>();
        if ranges.is_empty() {
            return Err("expected --select START..END [START..END ...]".into());
        }
        print!("{}", inspect(Path::new(&path), &[], &ranges, None)?);
        return Ok(());
    }
    let bytes = args.map(|arg| arg.parse()).collect::<Result<Vec<_>, _>>()?;
    if bytes.is_empty() {
        return Err("expected BYTE [BYTE ...], --select START..END [...] or --fold BYTE".into());
    }
    print!("{}", navigate(Path::new(&path), &bytes)?);
    Ok(())
}

fn navigate(file: &Path, bytes: &[usize]) -> Result<String, Box<dyn Error>> {
    inspect(file, bytes, &[], None)
}

fn inspect(
    file: &Path,
    bytes: &[usize],
    selections: &[String],
    fold: Option<usize>,
) -> Result<String, Box<dyn Error>> {
    let path = file.canonicalize()?;
    let root = path
        .ancestors()
        .find(|p| p.ends_with("src"))
        .and_then(Path::parent)
        .ok_or("expected a file under src/")?;
    let normalized_path = normalize_path(root, &path)?;
    let module =
        mizar_lexer::module_source_name_from_path("local", &format!("local/{normalized_path}"))?;
    let input = SourceInput {
        package_id: PackageId::new("local"),
        module_path: ModulePath::new(module.namespace_components.join(".")),
        normalized_path,
        edition: Edition::new("2026"),
        origin: SourceOriginInput::Disk { path: path.clone() },
    };
    let loader = DiskSourceLoader::new(root);
    let registry = SnapshotRegistry::new();
    let (_, _lease, mut sources) = registry.load_snapshot(
        InMemorySessionIdAllocator::new().next_request_id()?,
        (
            WorkspaceRoot::new(root.to_string_lossy()),
            vec![],
            hash_text(""),
            ToolchainInfo::new("proof_boundary"),
            hash_text(""),
        ),
        vec![(loader.clone(), input)],
    )?;
    let (loaded, _) = sources.pop().ok_or("missing source")?;
    let source = source_unit_from_loaded(loaded, path);
    let output = Frontend::new(
        FrontendSourceLoader::new(loader),
        Standalone,
        MizarParserSeam,
    )
    .run_loaded(source)?;
    if let Some(diagnostic) = output.diagnostics.first() {
        return Err(format!(
            "cannot navigate source with diagnostics: {}",
            diagnostic.message
        )
        .into());
    }
    let ast = output.ast.as_ref().ok_or("missing syntax tree")?;
    if ast.nodes().iter().any(|node| node.recovered) {
        return Err("cannot navigate recovered syntax".into());
    }
    // A ProofBlock owns its two keywords directly. A nested proof contributes
    // its own pair, even when it is the last statement in the outer proof.
    let keyword = |id, word: &str| {
        let child = ast.node_view(id)?;
        let token = child.as_token()?;
        (token.kind == SurfaceTokenKind::ReservedWord && token.text.as_ref() == word)
            .then_some(child.range())
    };
    let mut pairs = Vec::new();
    for block in ast.node_views().filter_map(|node| node.as_proof_block()) {
        let [first, .., last] = block.children() else {
            return Err("incomplete proof block".into());
        };
        let open = keyword(*first, "proof").ok_or("missing proof opener")?;
        let close = keyword(*last, "end").ok_or("missing proof closer")?;
        pairs.push((open, close, block.range()));
        pairs.push((close, open, block.range()));
    }

    let source = &output.source;
    let original = |span: SourceRange| {
        let loaded = TextRange::new(span.start, span.end);
        let range = match &source.loading_map {
            Some(map) => {
                map.original_range_for_loaded(span.source_id, loaded)
                    .map_err(|_| "unmapped source range")?
                    .original
            }
            None => loaded,
        };
        Ok::<_, &str>(range.start..range.end)
    };
    let mut report = String::new();
    if let Some(byte) = fold {
        let saved = std::fs::read_to_string(&source.file_path)?;
        let (loaded, segments) = mizar_session::normalize_source_text(&saved);
        if loaded != source.source_text.as_ref()
            || segments.as_ref() != source.loading_map.as_ref().map(|map| &map.segments)
        {
            return Err("saved source changed during inspection".into());
        }
        if byte >= saved.len() || !saved.is_char_boundary(byte) {
            return Err(format!("expected a UTF-8 character at byte {byte}").into());
        }

        // Take the forward entry of each bidirectional pair.
        let mut proofs = Vec::new();
        for &(open, close, block) in pairs.iter().step_by(2) {
            let (open, close, block) = (original(open)?, original(close)?, original(block)?);
            if block != (open.start..close.end)
                || open.end > close.start
                || saved.get(open) != Some("proof")
                || saved.get(close) != Some("end")
            {
                return Err("incomplete proof pair".into());
            }
            proofs.push(block);
        }
        proofs.sort_by_key(|proof| proof.start);
        let selected = proofs
            .iter()
            .filter(|proof| proof.contains(&byte))
            .min_by_key(|proof| proof.len())
            .ok_or("no enclosing proof")?;
        let mut folded = String::new();
        let mut ancestors = Vec::<&Range<usize>>::new();
        let mut omissions = Vec::new();
        let mut cursor = 0;
        for proof in &proofs {
            while ancestors.last().is_some_and(|p| p.end <= proof.start) {
                ancestors.pop();
            }
            if let Some(&parent) = ancestors.last() {
                if proof.start == parent.start || proof.end >= parent.end {
                    return Err("overlapping proof boundaries".into());
                }
                if parent == selected {
                    folded.push_str(&saved[cursor..proof.start]);
                    let start = folded.len();
                    write!(folded, "[… {proof:?}]")?;
                    omissions.push((start..folded.len(), proof));
                    cursor = proof.end;
                }
            }
            ancestors.push(proof);
        }
        folded.push_str(&saved[cursor..]);

        // Expand recorded slots, so marker-like text in the source is inert.
        let mut restored = String::with_capacity(saved.len());
        let mut cursor = 0;
        for (slot, proof) in omissions {
            restored.push_str(&folded[cursor..slot.start]);
            restored.push_str(&saved[proof.clone()]);
            cursor = slot.end;
        }
        restored.push_str(&folded[cursor..]);
        if restored != saved {
            return Err("fold expansion changed the saved bytes".into());
        }
        return Ok(format!(
            "byte {byte}  ProofBlock {selected:?}\nfolded\n{folded}\nrestored\n{restored}"
        ));
    }
    if !selections.is_empty() {
        // Validate endpoints in the same snapshot, including EOF and bytes
        // on either side of a normalized line break.
        let boundary = |byte: usize| match &source.loading_map {
            None => source.source_text.is_char_boundary(byte),
            Some(map) => map.segments.iter().any(|segment| match segment {
                LoadingMapSegment::Original { original, loaded } => {
                    (original.start..=original.end).contains(&byte)
                        && source
                            .source_text
                            .is_char_boundary(loaded.start + (byte - original.start))
                }
                LoadingMapSegment::RemovedLeadingBom { original } => {
                    byte == original.start || byte == original.end
                }
                LoadingMapSegment::NormalizedNewline { original, .. } => {
                    (original.start..=original.end).contains(&byte)
                }
                _ => false,
            }),
        };
        let mut keywords = Vec::new();
        for &(side, mate, _) in &pairs {
            let word = &source.source_text[side.start..side.end];
            let partner = &source.source_text[mate.start..mate.end];
            keywords.push((word, original(side)?, partner, original(mate)?));
        }
        keywords.sort_by_key(|(_, side, ..)| side.start);
        for arg in selections {
            let (start, end) = arg.split_once("..").ok_or("expected START..END")?;
            let selected = start.parse::<usize>()?..end.parse::<usize>()?;
            if selected.is_empty() || !boundary(selected.start) || !boundary(selected.end) {
                return Err(format!("expected a nonempty UTF-8 range in the source: {arg}").into());
            }
            writeln!(report, "selection {selected:?}")?;
            let mut expanded = selected.clone();
            loop {
                // Compare every pair against the same interval for this pass:
                // expanding an outer proof must not hide a split inner pair.
                let current = expanded.clone();
                let contains =
                    |span: &Range<usize>| current.start <= span.start && span.end <= current.end;
                for (word, side, partner, mate) in &keywords {
                    if contains(side) {
                        if !contains(mate) {
                            writeln!(report, "  {word} {side:?} -> {partner} {mate:?}")?;
                            expanded.start = expanded.start.min(mate.start);
                            expanded.end = expanded.end.max(mate.end);
                        }
                    } else if current == selected
                        && side.start < current.end
                        && current.start < side.end
                    {
                        writeln!(report, "  partial {word} {side:?}")?;
                    }
                }
                if expanded == current {
                    break;
                }
            }
            writeln!(report, "expanded {expanded:?}")?;
        }
        return Ok(report);
    }
    for &byte in bytes {
        // Never move a cursor in a stripped BOM or a CRLF onto a nearby token.
        let offset = match &source.loading_map {
            None => byte,
            Some(map) => map
                .segments
                .iter()
                .find_map(|segment| match segment {
                    LoadingMapSegment::Original { original, loaded }
                        if (original.start..original.end).contains(&byte) =>
                    {
                        Some(loaded.start + (byte - original.start))
                    }
                    _ => None,
                })
                .ok_or_else(|| format!("byte {byte} is outside the source or was normalized"))?,
        };
        if offset >= source.source_text.len() || !source.source_text.is_char_boundary(offset) {
            return Err(format!("expected a UTF-8 character at byte {byte}").into());
        }
        let contains = |span: SourceRange| (span.start..span.end).contains(&offset);
        let pre = &output.preprocessed;
        let comment = pre
            .comments
            .iter()
            .map(|c| (c.kind, c.source_range))
            .chain(
                pre.doc_comments
                    .iter()
                    .map(|c| (CommentKind::Documentation, c.source_range)),
            )
            .find(|&(_, range)| contains(range));
        write!(report, "byte {byte}  ")?;
        if let Some((kind, span)) = comment {
            writeln!(
                report,
                "{kind:?} comment {:?} (no proof boundary)",
                original(span)?
            )?;
            continue;
        }
        let Some(token) = output.tokens.tokens().iter().find(|t| contains(t.span)) else {
            writeln!(report, "no token")?;
            continue;
        };
        write!(
            report,
            "{:?} {:?} {:?}",
            token.kind,
            token.text,
            original(token.span)?
        )?;
        if let Some(&(.., mate, block)) = pairs
            .iter()
            .find(|(span, _, _)| token.kind == TokenKind::ReservedWord && token.span == *span)
        {
            let word = &source.source_text[mate.start..mate.end];
            writeln!(
                report,
                " -> {word} {:?} (ProofBlock {:?})",
                original(mate)?,
                original(block)?
            )?;
        } else {
            writeln!(report, " (no proof boundary)")?;
        }
    }
    Ok(report)
}

#[test]
fn only_the_selected_proof_owns_its_end() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/proof-boundary/src/Steps.miz");
    assert_eq!(
        navigate(&path, &[21, 38, 76, 98, 113, 135, 167, 168]).unwrap(),
        r#"byte 21  ReservedWord "proof" 21..26 -> end 165..168 (ProofBlock 21..168)
byte 38  SingleLine comment 29..66 (no proof boundary)
byte 76  StringLiteral "\"end; :: proof\"" 75..90 (no proof boundary)
byte 98  Identifier "weekend" 94..101 (no proof boundary)
byte 113  ReservedWord "proof" 111..116 -> end 135..138 (ProofBlock 111..138)
byte 135  ReservedWord "end" 135..138 -> proof 111..116 (ProofBlock 111..138)
byte 167  ReservedWord "end" 165..168 -> proof 21..26 (ProofBlock 21..168)
byte 168  ReservedSymbol ";" 168..169 (no proof boundary)
"#
    );
}

#[test]
fn original_bytes_survive_normalization_and_missing_end_has_no_target() {
    use std::fs;
    let root = std::env::temp_dir().join(format!("proof-boundary-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    fs::create_dir(root.join("src")).unwrap();
    let path = root.join("src/T.miz");
    let text =
        "\u{feff}::: λ end\r\ntheorem T: 1 = 1 proof\r\n  ::= end\r\n  =:: thus 1 = 1;\r\nend;";
    fs::write(&path, text).unwrap();
    assert_eq!(
        navigate(&path, &[10, 32, 45, 69]).unwrap(),
        r#"byte 10  Documentation comment 3..15 (no proof boundary)
byte 32  ReservedWord "proof" 32..37 -> end 69..72 (ProofBlock 32..72)
byte 45  MultiLine comment 41..55 (no proof boundary)
byte 69  ReservedWord "end" 69..72 -> proof 32..37 (ProofBlock 32..72)
"#
    );
    fs::write(&path, &text[..69]).unwrap();
    let error = navigate(&path, &[32]).unwrap_err();
    assert!(error.to_string().contains("source with diagnostics"));
    fs::remove_file(path).unwrap();
    fs::remove_dir(root.join("src")).unwrap();
    fs::remove_dir(root).unwrap();
}
