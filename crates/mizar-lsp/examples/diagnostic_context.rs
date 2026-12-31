//! Inspect one primary range in a trusted, saved Mizar LSP exchange.
//!
//! From the repository root, with dependencies cached, run
//!
//! ```sh
//! cargo run --offline --locked -p mizar-lsp --example diagnostic_context -- \
//!   examples/cove.jsonl ab6fced050057c46ce453cf54fc46a7147ea8932a95c7202b92d2765378ea6b8 12 1
//! ```
//!
//! Version 12, row 1 selects `definition`. Try 12 2 for `export` or 13 1 for
//! `theorem`. Row numbers start at one within the version. A diagnostic ID
//! can recur at a different location. Ranges exclude the end. Both byte
//! offsets start at zero. Loaded bytes and scalar columns use Session's
//! text after leading BOM removal and CRLF normalization. Raw bytes and
//! UTF-16 positions use the original buffer. The quoted lines preserve
//! their terminators and escape controls.
//!
//! For your own private capture, keep the five UTF-8 JSON-RPC bodies shown
//! in examples/cove.jsonl, one per line, from one uninterrupted single-file
//! native session with full sync and UTF-16. Use a simple file:/// root,
//! src/NAME.miz, versioned diagnostics with snapshot IDs and no related
//! locations, and a single full replacement. Keep the BLAKE3 of those bytes
//! separately at capture time (b3sum). Only use correctly paired records
//! from a trusted client. The checksum detects later changes. It cannot
//! authenticate the producer or prove that a file is still current.
//! This reads only the capture, never a URI, and offers no edits or jumps.

use mizar_lsp::{LspPosition, LspRange, lsp_range_from_open_buffer};
use mizar_session::{
    BuildSnapshotId, SourceOriginInput, SourceRange, TextRange, normalize_source_text,
    source::open_buffer_maps,
};
use serde_json::Value;
use std::{collections::HashSet, fmt::Write, fs};

fn main() -> Result<(), &'static str> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let [path, digest, version, row] = args.as_slice() else {
        return Err("usage: diagnostic_context CAPTURE BLAKE3 VERSION ROW");
    };
    let bytes = fs::read(path).map_err(|_| "cannot read capture")?;
    if blake3::hash(&bytes).to_hex().as_str() != digest {
        return Err("capture changed");
    }
    let output = inspect(
        std::str::from_utf8(&bytes).map_err(|_| "invalid UTF-8")?,
        version.parse().map_err(|_| "invalid version")?,
        row.parse().map_err(|_| "invalid row")?,
    )
    .ok_or("diagnostic or original context unavailable")?;
    print!("{output}");
    Ok(())
}

// serde_json collapses duplicate names. Each object member contributes one
// colon outside a string, so any collapse changes this count.
fn fields(text: &str) -> usize {
    let mut quoted = false;
    let mut bytes = text.bytes();
    let mut count = 0;
    while let Some(b) = bytes.next() {
        match b {
            b'"' => quoted = !quoted,
            b'\\' => {
                bytes.next();
            }
            b':' if !quoted => count += 1,
            _ => {}
        }
    }
    count
}

fn inspect(capture: &str, version: u32, row: usize) -> Option<String> {
    let mut lines = capture.lines();
    let mut params = |method: &str| {
        let line = lines.next()?;
        let msg: Value = serde_json::from_str(line).ok()?;
        let init = method == "initialize";
        (fields(line) == fields(&msg.to_string())
            && msg.as_object()?.len() == 3 + usize::from(init)
            && msg["jsonrpc"] == "2.0"
            && msg["method"] == method
            && (!init || msg["id"].is_i64() || msg["id"].is_string()))
        .then(|| msg["params"].clone())
    };
    let init = params("initialize")?;
    let open = params("textDocument/didOpen")?;
    let first = params("textDocument/publishDiagnostics")?;
    let change = params("textDocument/didChange")?;
    let last = params("textDocument/publishDiagnostics")?;
    let doc = &open["textDocument"];
    let root = init["rootUri"].as_str()?;
    let uri = doc["uri"].as_str()?;
    let name = uri
        .strip_prefix(root)?
        .strip_prefix("/src/")?
        .strip_suffix(".miz")?;
    let [replacement] = change["contentChanges"].as_array()?.as_slice() else {
        return None;
    };
    if lines.next().is_some()
        || open.as_object()?.len() != 1
        || doc.as_object()?.len() != 4
        || change.as_object()?.len() != 2
        || change["textDocument"].as_object()?.len() != 2
        || doc["languageId"] != "mizar"
        || !root
            .strip_prefix("file:///")?
            .split('/')
            .chain([name])
            .all(|s| {
                !matches!(s, "" | "." | "..")
                    && s.chars().all(|c| c.is_alphanumeric() || "._-".contains(c))
            })
        || !init["capabilities"].is_object()
        || init["capabilities"].get("general").is_some_and(|general| {
            !general.is_object()
                || general
                    .get("positionEncodings")
                    .is_some_and(|v| v != &serde_json::json!(["utf-16"]))
        })
        || replacement.as_object()?.len() != 1
    {
        return None;
    }

    let mut previous = -1;
    let mut prior_snapshot = None;
    let mut output = None;
    for (source, text, publication) in [
        (doc, doc["text"].as_str()?, first),
        (&change["textDocument"], replacement["text"].as_str()?, last),
    ] {
        let v = source["version"].as_i64()?;
        if v <= previous
            || v > i64::from(i32::MAX)
            || source["uri"] != uri
            || publication.as_object()?.len() != 3
            || publication["uri"] != uri
            || publication["version"].as_i64()? != v
        {
            return None;
        }
        previous = v;
        let mut snapshot = None;
        let mut ids = HashSet::new();
        for (index, d) in publication["diagnostics"].as_array()?.iter().enumerate() {
            let data = &d["data"];
            let id = data["id"].as_u64()?;
            let key = data["snapshot"].as_str()?;
            let current = BuildSnapshotId::from_published_schema_str(key).ok()?;
            let code = d["code"].as_str()?;
            let message = d["message"].as_str()?;
            if d.as_object()?.len() != 6
                || data.as_object()?.len() != 2
                || !d["relatedInformation"].as_array()?.is_empty()
                || !ids.insert(id)
                || prior_snapshot == Some(current)
                || snapshot.replace(current).is_some_and(|old| old != current)
                || message.trim().is_empty()
                || code.len() != 5
                || !matches!(
                    (code.as_bytes()[0], d["severity"].as_u64()?),
                    (b'E', 1) | (b'W', 2) | (b'I', 3)
                )
                || !code[1..].bytes().all(|b| b.is_ascii_digit())
            {
                return None;
            }
            let position = |p: &Value| {
                let line = p["line"].as_u64()?;
                let character = p["character"].as_u64()?;
                (p.as_object()?.len() == 2 && line.max(character) <= i32::MAX as u64).then_some(
                    LspPosition {
                        line: line as u32,
                        character: character as u32,
                    },
                )
            };
            let range = &d["range"];
            if range.as_object()?.len() != 2 {
                return None;
            }
            let span = LspRange {
                start: position(&range["start"])?,
                end: position(&range["end"])?,
            };
            if i64::from(version) == v && index + 1 == row {
                let context = project(
                    &SourceOriginInput::OpenBuffer {
                        uri: uri.into(),
                        expected_version: v,
                        actual_version: publication["version"].as_i64()?,
                        text: text.into(),
                    },
                    span,
                )?;
                output = Some(format!(
                    "{name}.miz saved v{v} row {row} {code} {message:?}\n{context}"
                ));
            }
        }
        prior_snapshot = snapshot;
    }
    output
}

fn project(origin: &SourceOriginInput, span: LspRange) -> Option<String> {
    let SourceOriginInput::OpenBuffer { text, .. } = origin else {
        return None;
    };
    let (lines, loading) = open_buffer_maps(origin)?;
    let mut starts = vec![0];
    for (i, ch) in text.match_indices(['\r', '\n']) {
        if ch != "\r" || text.as_bytes().get(i + 1) != Some(&b'\n') {
            starts.push(i + 1);
        }
    }
    let line =
        |n: usize| text.get(*starts.get(n)?..starts.get(n + 1).copied().unwrap_or(text.len()));
    let endpoint = |p: LspPosition| {
        let n = p.line as usize;
        let content = line(n)?.trim_end_matches(['\r', '\n']);
        let mut units = p.character as usize;
        let mut byte = starts[n];
        for ch in content.chars() {
            if units == 0 {
                break;
            }
            units = units.checked_sub(ch.len_utf16())?;
            byte += ch.len_utf8();
        }
        if units != 0 {
            return None;
        }
        // This gives a candidate only. Require both the original byte
        // endpoints and the published positions to round-trip below.
        Some((byte, normalize_source_text(&text[..byte]).0.len()))
    };
    let (left, start) = endpoint(span.start)?;
    let (right, end) = endpoint(span.end)?;
    let range = SourceRange {
        source_id: lines.source_id(),
        start,
        end,
    };
    let scalar = lines.line_column_range(range).ok()?;
    let loaded = TextRange { start, end };
    let raw = match &loading {
        Some(map) => {
            map.original_range_for_loaded(range.source_id, loaded)
                .ok()?
                .original
        }
        None => loaded,
    };
    if (raw.start, raw.end) != (left, right)
        || lsp_range_from_open_buffer(&lines, loading.as_ref(), origin, range).ok()? != span
    {
        return None;
    }
    let mut out = format!(
        "raw bytes {left}..{right}  loaded bytes {start}..{end}\nscalar (1-based) {}:{}..{}:{}  UTF-16 (0-based) {}:{}..{}:{}\nselected {:?}\n",
        scalar.start.line,
        scalar.start.column,
        scalar.end.line,
        scalar.end.column,
        span.start.line,
        span.start.character,
        span.end.line,
        span.end.character,
        text.get(left..right)?
    );
    let first = span.start.line as usize;
    let last = span.end.line as usize;
    // At column zero the exclusive end line is already following context.
    let through = if last > first && span.end.character == 0 {
        last
    } else {
        last + 1
    };
    for n in first.saturating_sub(1)..=through.min(starts.len() - 1) {
        writeln!(out, "LSP {n} {:?}", line(n)?).ok()?;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    const COVE: &str = include_str!("../../../examples/cove.jsonl");

    #[test]
    fn select_by_version_and_row_in_the_saved_exchange() {
        let first = inspect(COVE, 12, 1).unwrap();
        assert!(first.contains("raw bytes 42..52  loaded bytes 38..48\nscalar (1-based) 2:25..2:35  UTF-16 (0-based) 1:25..1:35\nselected \"definition\""));
        assert!(first.contains(r#"LSP 0 "\u{feff}:: Lagoon\r\n""#));
        assert!(first.ends_with("LSP 2 \":: low tide\\n\"\n"));
        assert!(
            inspect(COVE, 12, 2)
                .unwrap()
                .contains("selected \"export\"")
        );
        assert!(
            inspect(COVE, 13, 1)
                .unwrap()
                .contains("selected \"theorem\"")
        );
        for (v, row) in [(11, 1), (12, 0), (12, 3), (13, 2)] {
            assert!(inspect(COVE, v, row).is_none());
        }
    }

    #[test]
    fn refuse_inconsistent_capture_even_after_the_selected_row() {
        for (old, new) in [
            (r#""version":13"#, r#""version":12"#),
            (r#""version":12"#, r#""version":12,"version":12"#),
            ("Lagoon.miz", "Other.miz"),
            ("contentChanges", "changes"),
            ("publishDiagnostics\",\"params", "references\",\"params"),
            ("mizar-session-build-snapshot-v1:", "unknown:"),
            (r#""id":1,"snapshot""#, r#""id":0,"snapshot""#),
            (r#""text":"#, r#""missing":"#),
            (r#""character":25"#, r#""character":17"#),
            (r#""character":35"#, r#""character":41"#),
            (r#""character":35"#, r#""character":24"#),
            (r#""line":1"#, r#""line":6"#),
        ] {
            let changed = COVE.replacen(old, new, 1);
            assert_ne!(changed, COVE);
            assert!(inspect(&changed, 12, 1).is_none(), "{old} -> {new}");
        }
    }

    #[test]
    fn exact_multiline_and_empty_boundaries() {
        // Exercise range arithmetic independently of what the server emitted.
        let open: Value = serde_json::from_str(COVE.lines().nth(1).unwrap()).unwrap();
        let doc = &open["params"]["textDocument"];
        let origin = SourceOriginInput::OpenBuffer {
            uri: doc["uri"].as_str().unwrap().into(),
            expected_version: 12,
            actual_version: 12,
            text: doc["text"].as_str().unwrap().into(),
        };
        let read = |(line, character), (l, c)| {
            project(
                &origin,
                LspRange {
                    start: LspPosition { line, character },
                    end: LspPosition {
                        line: l,
                        character: c,
                    },
                },
            )
        };
        let multi = read((1, 19), (3, 17)).unwrap();
        assert!(
            multi.contains("raw bytes 35..90  loaded bytes 31..85\nscalar (1-based) 2:19..4:17")
        );
        assert!(multi.contains(
            r#"selected "\u{301} =::\tdefinition end;\r\n:: low tide\nexport Bay ::= 🐟""#
        ));
        assert_eq!(multi.lines().filter(|s| s.starts_with("LSP ")).count(), 5);
        assert!(
            read((1, 40), (2, 0))
                .unwrap()
                .contains(r#"selected "\r\n""#)
        );
        assert!(
            read((5, 0), (5, 0))
                .unwrap()
                .contains("raw bytes 125..125  loaded bytes 119..119")
        );
        for (start, end) in [
            ((0, 0), (1, 0)),
            ((1, 17), (3, 17)),
            ((1, 16), (3, 16)),
            ((1, 41), (3, 0)),
            ((1, 40), (5, 1)),
            ((3, 0), (1, 0)),
        ] {
            assert!(read(start, end).is_none());
        }
    }
}
