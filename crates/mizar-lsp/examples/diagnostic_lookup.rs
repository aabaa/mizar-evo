//! Inspect primary diagnostics in a saved editor buffer.
//!
//! From the repository root, the first two queries select Cove v12 row 1
//! and Skiff v12 rows 3 and 4, respectively.
//!
//! ```sh
//! cargo run --offline --locked -p mizar-lsp --example diagnostic_lookup -- \
//!   examples/cove.jsonl ab6fced050057c46ce453cf54fc46a7147ea8932a95c7202b92d2765378ea6b8 12 raw 42
//! cargo run --offline --locked -p mizar-lsp --example diagnostic_lookup -- \
//!   examples/skiff.jsonl 4b8369e818de9c97ef3dd157a8d8abd5c4bf71370ea60bf8cd26e24e7c6bfc49 12 utf16 3 4
//! cargo run --offline --locked -p mizar-lsp --example diagnostic_lookup -- \
//!   examples/skiff.jsonl 4b8369e818de9c97ef3dd157a8d8abd5c4bf71370ea60bf8cd26e24e7c6bfc49 12 overlaps
//! cargo run --offline --locked -p mizar-lsp --example diagnostic_lookup -- \
//!   examples/skiff.jsonl 4b8369e818de9c97ef3dd157a8d8abd5c4bf71370ea60bf8cd26e24e7c6bfc49 12 edits 29 31 47 47
//! cargo run --offline --locked -p mizar-lsp --example diagnostic_lookup -- \
//!   examples/atoll.jsonl 9fd8f0e1e90a8368db849ea435173139920587d6a6d737eb5f634ea6cd891376 12 project 13 14 35 14 35
//! ```
//!
//! Use zero-based raw UTF-8 bytes or LSP line and UTF-16 character. Try
//! `12 utf16 1 25` for the first query, `12 raw 52` for its exclusive end,
//! or `13 raw 63` for the replacement buffer. Rows start at one in the
//! original publication. A range matches within `[start, end)`. An empty
//! wire range matches exactly at its point, without inferring producer intent.
//! Exclusive ends are listed separately even when another row matches.
//! Two empty lists mean a valid position outside every diagnostic. An
//! inexact or unavailable position fails without printing a result.
//!
//! `overlaps` lists all rows of one publication in order. Each overlap pair
//! gives the two row numbers and their shared raw bytes. Skiff v12 has two
//! pairs at `[30, 31)` and `[47, 48)`. Groups bound rows connected by one or
//! more overlaps. Touching nonempty ranges and zero-width rows are listed
//! separately and never connect groups. Group membership alone cannot establish
//! a common intersection, diagnostic identity, shared cause or successful edit.
//!
//! `edits` takes raw start/end pairs in one version, in input order. Each
//! pair reports every related row. A zero-width edit is an insertion at
//! that byte. Points belong at the start and touch the exclusive end.
//! Each row distinguishes equality, containment in either direction,
//! partial intersection and touching. Disjoint rows are omitted.
//! `ambiguous_pairs` lists overlapping edits by one-based index, including
//! coincident insertions. Edits are inspected independently and never applied.
//!
//! `project` takes the new version and two raw start/end pairs, old then new.
//! Both must delimit the same nonempty bytes occurring once in each buffer.
//! Only old rows strictly inside the interval receive new coordinates.
//! `reported` lists the actual new publication separately. Even coincident
//! Atoll rows establish no correspondence between versions.
//!
//! Use a small trusted five-body full-sync capture like Cove or Skiff,
//! one compact, key-sorted JSON body per line. Each publication uses the
//! basic diagnostic fields alone or adds snapshot data and an empty list
//! of related locations throughout. Keep the BLAKE3 separately at capture.
//! It detects changed bytes but cannot authenticate the pairing or producer.
//! Skiff's first publication has no diagnostic handles. Neither handles nor
//! codes select rows. This reads only the capture and never opens a URI.

use mizar_lsp::lsp_range_from_open_buffer;
use mizar_session::{BuildSnapshotId, SourceOriginInput, SourceRange, source::open_buffer_maps};
use serde_json::{Value, json};
use std::{cmp::Ordering, fs};

#[derive(Clone, Copy)]
enum Query<'a> {
    Raw(usize),
    Utf16(u32, u32),
    Overlaps,
    Edits(&'a [(usize, usize)]),
    Project(u32, (usize, usize), (usize, usize)),
}

fn main() -> Result<(), &'static str> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let usage = "diagnostic_lookup CAPTURE BLAKE3 VERSION (raw BYTE | utf16 LINE CHARACTER | \
        overlaps | edits START END ... | project NEW_VERSION OLD_START OLD_END NEW_START NEW_END)";
    let [path, digest, version, mode, rest @ ..] = args.as_slice() else {
        return Err(usage);
    };
    let byte = |s: &str| s.parse::<usize>().map_err(|_| usage);
    let edits;
    let query = match (mode.as_str(), rest) {
        ("raw", [offset]) => Query::Raw(byte(offset)?),
        ("overlaps", []) => Query::Overlaps,
        ("utf16", [line, character]) => Query::Utf16(
            line.parse().map_err(|_| usage)?,
            character.parse().map_err(|_| usage)?,
        ),
        ("edits", pairs) if !pairs.is_empty() && pairs.len().is_multiple_of(2) => {
            edits = pairs
                .chunks_exact(2)
                .map(|p| Ok((byte(&p[0])?, byte(&p[1])?)))
                .collect::<Result<Vec<_>, &'static str>>()?;
            Query::Edits(&edits)
        }
        ("project", [new, a, b, c, d]) => Query::Project(
            new.parse().map_err(|_| usage)?,
            (byte(a)?, byte(b)?),
            (byte(c)?, byte(d)?),
        ),
        _ => return Err(usage),
    };
    let capture = fs::read_to_string(path).map_err(|_| "cannot read UTF-8 capture")?;
    if blake3::hash(capture.as_bytes()).to_hex().as_str() != digest {
        return Err("capture changed");
    }
    let version = version.parse().map_err(|_| usage)?;
    let result = lookup(&capture, version, query).ok_or(match query {
        Query::Overlaps => "invalid capture or unavailable version",
        Query::Edits(_) => "invalid capture, version or edit interval",
        Query::Project(..) => "projection requires valid versions and unique identical intervals",
        _ => "invalid capture, unavailable version or inexact position",
    })?;
    println!("{result}");
    Ok(())
}

fn relation((a, b): (usize, usize), (s, e): (usize, usize)) -> Option<&'static str> {
    // Equal starts include points, even though empty intervals share no bytes.
    if a == s || (a < e && s < b) {
        Some(if (a, b) == (s, e) {
            "equal"
        } else if a <= s && e <= b {
            "edit_contains"
        } else if s <= a && b <= e {
            "diagnostic_contains"
        } else {
            "intersects"
        })
    } else {
        (b == s || e == a).then_some("touch")
    }
}

fn overlap_report(spans: &[(usize, usize)]) -> Value {
    let mut pairs = Vec::new();
    let mut touches = Vec::new();
    let mut points = Vec::new();
    let mut component: Vec<_> = (0..spans.len()).collect();
    for (i, &(a, b)) in spans.iter().enumerate() {
        if a == b {
            points.push(i + 1);
            continue;
        }
        for (j, &(s, e)) in spans.iter().enumerate().skip(i + 1) {
            if s == e {
                continue;
            }
            let rows = [i + 1, j + 1];
            let start = a.max(s);
            let end = b.min(e);
            if start == end {
                touches.push(rows);
            } else if start < end {
                pairs.push(json!({"rows": rows, "raw_start": start, "raw_end": end}));
                // Label each connected component by its earliest publication row.
                let (left, right) = (component[i], component[j]);
                if left != right {
                    for label in &mut component {
                        if *label == left.max(right) {
                            *label = left.min(right);
                        }
                    }
                }
            }
        }
    }
    let mut groups = Vec::new();
    for (i, &(mut start, mut end)) in spans.iter().enumerate() {
        if component[i] != i {
            continue;
        }
        let mut members = vec![i + 1];
        for (j, &(s, e)) in spans.iter().enumerate().skip(i + 1) {
            if component[j] == i {
                members.push(j + 1);
                start = start.min(s);
                end = end.max(e);
            }
        }
        if members.len() > 1 {
            groups.push(json!({"rows": members, "raw_start": start, "raw_end": end}));
        }
    }
    json!({"overlap_pairs": pairs, "groups": groups, "touching_pairs": touches, "point_rows": points})
}

fn lookup(capture: &str, version: u32, query: Query<'_>) -> Option<Value> {
    let mut lines = capture.lines();
    let mut params = |method: &str| {
        let line = lines.next()?;
        let msg: Value = serde_json::from_str(line).ok()?;
        // Requiring the native compact form also rejects duplicate keys.
        let init = method == "initialize";
        (msg.to_string() == line
            && msg["jsonrpc"] == "2.0"
            && msg["method"] == method
            && msg.as_object()?.len() == 3 + usize::from(init)
            && (!init || msg["id"].is_i64() || msg["id"].is_string()))
        .then(|| msg["params"].clone())
    };
    let init = params("initialize")?;
    let open = params("textDocument/didOpen")?;
    let first = params("textDocument/publishDiagnostics")?;
    let change = params("textDocument/didChange")?;
    let last = params("textDocument/publishDiagnostics")?;
    let doc = &open["textDocument"];
    let uri = doc["uri"].as_str()?;
    let root = init["rootUri"].as_str()?;
    let name = uri
        .strip_prefix(root)?
        .strip_prefix("/src/")?
        .strip_suffix(".miz")?;
    let [replacement] = change["contentChanges"].as_array()?.as_slice() else {
        return None;
    };
    if lines.next().is_some()
        || !init["capabilities"].is_object()
        || init["capabilities"].get("general").is_some_and(|general| {
            !general.is_object()
                || general
                    .get("positionEncodings")
                    .is_some_and(|v| v != &json!(["utf-16"]))
        })
        || doc["languageId"] != "mizar"
        || !root
            .strip_prefix("file:///")?
            .split('/')
            .chain([name])
            .all(|s| {
                !matches!(s, "" | "." | "..")
                    && s.chars().all(|c| c.is_alphanumeric() || "._-".contains(c))
            })
        || open.as_object()?.len() != 1
        || doc.as_object()?.len() != 4
        || change.as_object()?.len() != 2
        || change["textDocument"].as_object()?.len() != 2
        || replacement.as_object()?.len() != 1
    {
        return None;
    }

    let before = doc["text"].as_str()?;
    let after = replacement["text"].as_str()?;
    if let Query::Project(new, (a, b), (c, d)) = query {
        let block = before.get(a..b)?;
        if doc["version"] != version
            || change["textDocument"]["version"] != new
            || block.is_empty()
            || block != after.get(c..d)?
            // Comparing first and last occurrences also catches overlapping copies.
            || before.find(block) != before.rfind(block)
            || after.find(block) != after.rfind(block)
        {
            return None;
        }
    }
    let mut previous = -1;
    let mut prior_snapshot = None;
    let mut result = None;
    let mut old_rows = Vec::new();
    for (source, text, publication) in [
        (doc, before, first),
        (&change["textDocument"], after, last),
    ] {
        let v = source["version"].as_i64()?;
        if v <= previous
            || v > i64::from(i32::MAX)
            || source["uri"] != uri
            || publication.as_object()?.len() != 3
            || publication["uri"] != uri
        {
            return None;
        }
        previous = v;
        let origin = SourceOriginInput::OpenBuffer {
            uri: uri.into(),
            expected_version: v,
            actual_version: publication["version"].as_i64()?,
            text: text.into(),
        };
        let (map, loading) = open_buffer_maps(&origin)?;
        // Both projections increase strictly over loaded scalar boundaries.
        // Search their exact images, including EOF. No inverse normalization
        // or clamping of a removed BOM, split CRLF or partial scalar.
        let offsets: Vec<_> = map
            .source()
            .char_indices()
            .map(|(offset, _)| offset)
            .chain([map.source().len()])
            .collect();
        let locate = |target: Query| {
            let mut candidates = offsets.as_slice();
            while !candidates.is_empty() {
                let mid = candidates.len() / 2;
                let start = candidates[mid];
                let source_id = map.source_id();
                let raw = match &loading {
                    Some(m) => m.original_offset_for_loaded(source_id, start).ok()?,
                    None => start,
                };
                let point = SourceRange {
                    source_id,
                    start,
                    end: start,
                };
                let p = lsp_range_from_open_buffer(&map, loading.as_ref(), &origin, point)
                    .ok()?
                    .start;
                let order = match target {
                    Query::Raw(byte) => raw.cmp(&byte),
                    Query::Utf16(l, c) => (p.line, p.character).cmp(&(l, c)),
                    _ => return None,
                };
                match order {
                    Ordering::Less => candidates = &candidates[mid + 1..],
                    Ordering::Greater => candidates = &candidates[..mid],
                    Ordering::Equal => return Some((raw, p)),
                }
            }
            None
        };
        let selected = v == i64::from(version);
        let exact = |(a, b)| {
            locate(Query::Raw(a))?;
            locate(Query::Raw(b))?;
            (a <= b).then_some(())
        };
        let cursor = match query {
            Query::Project(_, old, new) => {
                exact(if selected { old } else { new })?;
                None
            }
            Query::Overlaps | Query::Edits(_) => None,
            _ if selected => Some(locate(query)?),
            _ => None,
        };
        let mut rows = Vec::new();
        let mut matches = Vec::new();
        let mut ends = Vec::new();
        let mut snapshot = None;
        for (index, d) in publication["diagnostics"].as_array()?.iter().enumerate() {
            if index > 0 && d.get("data").is_some() != snapshot.is_some() {
                return None;
            }
            if let Some(data) = d.get("data") {
                data["id"].as_u64()?;
                let key =
                    BuildSnapshotId::from_published_schema_str(data["snapshot"].as_str()?).ok()?;
                if d.as_object()?.len() != 6
                    || !d["relatedInformation"].as_array()?.is_empty()
                    || data.as_object()?.len() != 2
                    || prior_snapshot == Some(key)
                    || snapshot.replace(key).is_some_and(|old| old != key)
                {
                    return None;
                }
            } else if d.as_object()?.len() != 4 {
                return None;
            }
            let code = d["code"].as_str()?;
            if d["message"].as_str()?.trim().is_empty()
                || code.len() != 5
                || !matches!(
                    (code.as_bytes()[0], d["severity"].as_u64()?),
                    (b'E', 1) | (b'W', 2) | (b'I', 3)
                )
                || !code[1..].bytes().all(|b| b.is_ascii_digit())
                || d["range"].as_object()?.len() != 2
            {
                return None;
            }
            let endpoint = |pos: &Value| {
                if pos.as_object()?.len() != 2 {
                    return None;
                }
                let line = u32::try_from(pos["line"].as_u64()?).ok()?;
                let character = u32::try_from(pos["character"].as_u64()?).ok()?;
                Some(locate(Query::Utf16(line, character))?.0)
            };
            let start = endpoint(&d["range"]["start"])?;
            let end = endpoint(&d["range"]["end"])?;
            if start > end {
                return None;
            }
            let Some((byte, _)) = cursor else {
                if selected || matches!(query, Query::Project(..)) {
                    let row = json!({
                        "row": index + 1, "diagnostic": d, "raw_start": start, "raw_end": end
                    });
                    rows.push(((start, end), row));
                }
                continue;
            };
            let row = index + 1;
            if (start == end && byte == start) || (start..end).contains(&byte) {
                matches.push(json!({
                    "row": row, "diagnostic": d, "raw_start": start, "raw_end": end,
                    "kind": if start == end { "point" } else { "range" }
                }));
            } else if byte == end {
                ends.push(row);
            }
        }
        prior_snapshot = snapshot;
        if selected && matches!(query, Query::Overlaps) {
            let (spans, reported): (Vec<_>, Vec<_>) = rows.into_iter().unzip();
            let mut report = overlap_report(&spans);
            report["version"] = json!(v);
            report["rows"] = Value::Array(reported);
            result = Some(report);
            continue;
        }
        if let Query::Edits(edits) = query {
            if !selected {
                continue;
            }
            let mut intervals = Vec::new();
            let mut ambiguous = Vec::new();
            for (i, &edit) in edits.iter().enumerate() {
                exact(edit)?;
                for (j, &prior) in edits[..i].iter().enumerate() {
                    if relation(edit, prior).is_some_and(|r| r != "touch") {
                        ambiguous.push([j + 1, i + 1]);
                    }
                }
                let mut hits = Vec::new();
                for (span, row) in &rows {
                    if let Some(kind) = relation(edit, *span) {
                        let mut hit = row.clone();
                        hit["relation"] = json!(kind);
                        hits.push(hit);
                    }
                }
                intervals.push(json!({"raw_start": edit.0, "raw_end": edit.1, "rows": hits}));
            }
            result = Some(json!({"version": v, "edits": intervals, "ambiguous_pairs": ambiguous}));
        }
        if let Query::Project(_, (a, b), (c, d)) = query {
            if selected {
                old_rows = rows;
                continue;
            }
            let position = |byte| {
                let p = locate(Query::Raw(byte))?.1;
                Some(json!({"line": p.line, "character": p.character}))
            };
            let mut projected = Vec::new();
            let mut unprojected = Vec::new();
            for ((s, e), row) in old_rows.drain(..) {
                if s <= a || e >= b {
                    unprojected.push(row);
                    continue;
                }
                let start = c + (s - a);
                let end = c + (e - a);
                projected.push(json!({
                    "old": row, "raw_start": start, "raw_end": end,
                    "range": {"start": position(start)?, "end": position(end)?}
                }));
            }
            let reported: Vec<_> = rows.into_iter().map(|(_, row)| row).collect();
            result = Some(json!({
                "old_version": version, "old_interval": [a, b], "new_version": v,
                "new_interval": [c, d], "projected": projected,
                "unprojected": unprojected, "reported": reported
            }));
        }
        if let Some((byte, p)) = cursor {
            result = Some(json!({
                "version": v, "raw_byte": byte, "utf16": {"line": p.line, "character": p.character},
                "matches": matches, "exclusive_end_rows": ends
            }));
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::Query::{Raw, Utf16};
    use super::*;

    const COVE: &str = include_str!("../../../examples/cove.jsonl");
    const SKIFF: &str = include_str!("../../../examples/skiff.jsonl");

    #[test]
    fn cove_returns_the_original_row_within_each_version() {
        for (v, row, byte, pos, start, end) in [
            (12, 1, 42, Utf16(1, 25), 42, 52),
            (12, 1, 51, Utf16(1, 34), 42, 52),
            (12, 2, 73, Utf16(3, 2), 71, 77),
            (13, 1, 63, Utf16(3, 22), 63, 70),
        ] {
            let result = lookup(COVE, v, Raw(byte)).unwrap();
            assert_eq!(lookup(COVE, v, pos).unwrap(), result);
            let line = COVE.lines().nth(if v == 12 { 2 } else { 4 }).unwrap();
            let publication: Value = serde_json::from_str(line).unwrap();
            let d = &publication["params"]["diagnostics"][row - 1];
            assert_eq!(
                result["matches"],
                json!([{"row": row, "diagnostic": d, "kind": "range",
                    "raw_start": start, "raw_end": end}])
            );
            assert_eq!(result["exclusive_end_rows"], json!([]));
        }
        let end = lookup(COVE, 12, Raw(52)).unwrap();
        assert_eq!(end["matches"], json!([]));
        assert_eq!(end["exclusive_end_rows"], json!([1]));
        for (v, byte) in [(12, 41), (12, 63), (13, 73), (12, 125)] {
            let result = lookup(COVE, v, Raw(byte)).unwrap();
            assert_eq!(result["matches"], json!([]));
            assert_eq!(result["exclusive_end_rows"], json!([]));
        }
    }

    #[test]
    fn exact_boundaries_only() {
        for (byte, pos) in [
            (3, Utf16(0, 1)),
            (12, Utf16(0, 10)),
            (14, Utf16(1, 0)),
            (30, Utf16(1, 16)),
            (34, Utf16(1, 18)),
            (35, Utf16(1, 19)),
            (37, Utf16(1, 20)),
            (125, Utf16(5, 0)),
        ] {
            let result = lookup(COVE, 12, pos).unwrap();
            assert_eq!(result["raw_byte"], byte);
            assert_eq!(lookup(COVE, 12, Raw(byte)).unwrap(), result);
        }
        for byte in [0, 1, 2, 13, 31, 32, 33, 36, 58, 126] {
            assert!(lookup(COVE, 12, Raw(byte)).is_none(), "{byte}");
        }
        for (l, c) in [(0, 0), (0, 11), (1, 17), (1, 41), (3, 16), (5, 1), (6, 0)] {
            assert!(lookup(COVE, 12, Utf16(l, c)).is_none(), "{l}:{c}");
        }
        assert!(lookup(COVE, 14, Raw(42)).is_none());
    }

    #[test]
    fn skiff_equal_intervals_keep_both_rows_in_emission_order() {
        for (byte, pos, row) in [(30, Utf16(1, 13), 1), (47, Utf16(3, 4), 3)] {
            let result = lookup(SKIFF, 12, Raw(byte)).unwrap();
            assert_eq!(result, lookup(SKIFF, 12, pos).unwrap());
            let hits = result["matches"].as_array().unwrap();
            assert_eq!(hits.len(), 2);
            for (i, code) in ["E0034", "E0038"].iter().enumerate() {
                assert_eq!(hits[i]["row"], row + i);
                assert_eq!(hits[i]["diagnostic"]["code"], *code);
                assert_eq!(hits[i]["raw_start"], byte);
                assert_eq!(hits[i]["raw_end"], byte + 1);
            }
            let end = lookup(SKIFF, 12, Raw(byte + 1)).unwrap();
            assert_eq!(end["matches"], json!([]));
            assert_eq!(end["exclusive_end_rows"], json!([row, row + 1]));
        }
    }

    #[test]
    fn synthetic_points_and_duplicates_at_a_shared_boundary() {
        // Neither archive emits a point. Exercise the wire rule separately.
        let mut lines: Vec<_> = COVE.lines().map(str::to_owned).collect();
        let mut publication: Value = serde_json::from_str(&lines[2]).unwrap();
        let d = &mut publication["params"]["diagnostics"];
        let range = d[0].clone();
        let mut point = range.clone();
        point["range"]["start"] = range["range"]["end"].clone();
        let mut next = point.clone();
        next["range"]["end"] = json!({"line": 2, "character": 0});
        *d = json!([range, point, next, point]);
        lines[2] = publication.to_string();
        let capture = lines.join("\n");
        let result = lookup(&capture, 12, Utf16(1, 35)).unwrap();
        assert_eq!(result["exclusive_end_rows"], json!([1]));
        let hits = result["matches"].as_array().unwrap();
        assert_eq!(hits.len(), 3);
        for (i, kind) in ["point", "range", "point"].iter().enumerate() {
            assert_eq!(hits[i]["row"], i + 2);
            assert_eq!(hits[i]["kind"], *kind);
        }
        let after = lookup(&capture, 12, Raw(57)).unwrap();
        assert_eq!(after["matches"].as_array().unwrap().len(), 1);
        assert_eq!(after["matches"][0]["row"], 3);
        let end = lookup(&capture, 12, Raw(59)).unwrap();
        assert_eq!(end["exclusive_end_rows"], json!([3]));
        assert_eq!(end["matches"], json!([]));
    }

    #[test]
    fn invalid_later_rows_or_replacements_prevent_partial_results() {
        for (from, to) in [
            (r#""version":13"#, r#""version":12"#),
            (r#""character":6"#, r#""character":16"#),
            (r#""character":29"#, r#""character":21"#),
            (r#""line":3"#, r#""line":3,"line":3"#),
            ("contentChanges", "changes"),
            ("Lagoon.miz", "Elsewhere.miz"),
        ] {
            let bad = COVE.replacen(from, to, 1);
            assert_ne!(bad, COVE);
            assert!(lookup(&bad, 12, Raw(42)).is_none(), "{from}");
        }
    }
}

#[cfg(test)]
mod intervals {
    use super::*;

    const ATOLL: &str = include_str!("../../../examples/atoll.jsonl");
    const COVE: &str = include_str!("../../../examples/cove.jsonl");
    const SKIFF: &str = include_str!("../../../examples/skiff.jsonl");

    #[test]
    fn ds1_chain_keeps_only_direct_pairs_and_bounds_the_component() {
        let report = overlap_report(&[(6, 9), (1, 4), (3, 7), (12, 13)]);
        assert_eq!(
            report["overlap_pairs"],
            json!([
                {"rows": [1, 3], "raw_start": 6, "raw_end": 7},
                {"rows": [2, 3], "raw_start": 3, "raw_end": 4}
            ])
        );
        assert_eq!(
            report["groups"],
            json!([
                {"rows": [1, 2, 3], "raw_start": 1, "raw_end": 9}
            ])
        );
    }

    #[test]
    fn ds1_points_and_touches_never_connect_groups() {
        let report = overlap_report(&[(5, 8), (2, 5), (5, 5), (3, 3), (6, 7), (2, 5)]);
        assert_eq!(report["point_rows"], json!([3, 4]));
        assert_eq!(report["touching_pairs"], json!([[1, 2], [1, 6]]));
        assert_eq!(
            report["overlap_pairs"],
            json!([
                {"rows": [1, 5], "raw_start": 6, "raw_end": 7},
                {"rows": [2, 6], "raw_start": 2, "raw_end": 5}
            ])
        );
        assert_eq!(
            report["groups"],
            json!([
                {"rows": [1, 5], "raw_start": 5, "raw_end": 8},
                {"rows": [2, 6], "raw_start": 2, "raw_end": 5}
            ])
        );
    }

    #[test]
    fn edits_keep_order_and_flag_only_overlapping_pairs() {
        let edits = [(47, 47), (29, 31), (30, 31), (31, 47), (47, 47)];
        let result = lookup(SKIFF, 12, Query::Edits(&edits)).unwrap();
        assert_eq!(result["version"], 12);
        assert_eq!(result["ambiguous_pairs"], json!([[2, 3], [1, 5]]));
        for (i, (first, count, kind)) in [
            (3, 2, "diagnostic_contains"),
            (1, 2, "edit_contains"),
            (1, 2, "equal"),
            (1, 4, "touch"),
            (3, 2, "diagnostic_contains"),
        ]
        .into_iter()
        .enumerate()
        {
            let rows = result["edits"][i]["rows"].as_array().unwrap();
            assert_eq!(rows.len(), count);
            for (j, row) in rows.iter().enumerate() {
                assert_eq!(row["row"], first + j);
                assert_eq!(row["relation"], kind);
            }
        }
    }

    #[test]
    fn partial_crossings_insertions_and_exclusive_ends() {
        let edits = [(40, 43), (50, 54), (45, 45), (42, 42), (52, 52), (53, 54)];
        let result = lookup(COVE, 12, Query::Edits(&edits)).unwrap();
        assert_eq!(result["ambiguous_pairs"], json!([[1, 4], [2, 5], [2, 6]]));
        let hits = &result["edits"];
        for i in [0, 1] {
            assert_eq!(hits[i]["rows"][0]["relation"], "intersects");
        }
        for i in [2, 3] {
            assert_eq!(hits[i]["rows"][0]["relation"], "diagnostic_contains");
        }
        assert_eq!(hits[4]["rows"][0]["relation"], "touch");
        assert_eq!(hits[5]["rows"], json!([]));
        let new = lookup(COVE, 13, Query::Edits(&[(42, 52)])).unwrap();
        assert_eq!(new["edits"][0]["rows"], json!([]));
        for bad in [(0, 3), (12, 13), (31, 34), (52, 42), (52, 126)] {
            assert!(lookup(COVE, 12, Query::Edits(&[(42, 52), bad])).is_none());
        }
    }

    #[test]
    fn atoll_preserves_both_publications() {
        let result = lookup(ATOLL, 12, Query::Project(13, (14, 35), (14, 35))).unwrap();
        let publications = [2, 4].map(|line| {
            let body: Value = serde_json::from_str(ATOLL.lines().nth(line).unwrap()).unwrap();
            body["params"]["diagnostics"].clone()
        });
        assert_eq!(result["old_version"], 12);
        assert_eq!(result["new_version"], 13);
        assert_eq!(result["projected"].as_array().unwrap().len(), 2);
        assert_eq!(result["reported"].as_array().unwrap().len(), 2);
        for i in 0..2 {
            let p = &result["projected"][i];
            assert_eq!(p["old"]["row"], i + 1);
            assert_eq!(p["old"]["diagnostic"], publications[0][i]);
            assert_eq!(p["raw_start"], 30);
            assert_eq!(p["raw_end"], 33);
            assert_eq!(p["range"], publications[0][i]["range"]);
            assert_eq!(result["reported"][i]["row"], i + 1);
            assert_eq!(result["reported"][i]["diagnostic"], publications[1][i]);
        }
    }

    #[test]
    fn cove_shift_is_independent_of_new_reports() {
        let result = lookup(COVE, 12, Query::Project(13, (59, 94), (27, 62))).unwrap();
        assert_eq!(result["unprojected"][0]["row"], 1);
        let p = &result["projected"][0];
        assert_eq!(p["old"]["row"], 2);
        assert_eq!(p["old"]["raw_start"], 71);
        assert_eq!(p["raw_start"], 39);
        assert_eq!(p["raw_end"], 45);
        assert_eq!(result["reported"][0]["raw_start"], 63);
        assert_eq!(result["reported"][0]["raw_end"], 70);
        let skiff = lookup(SKIFF, 12, Query::Project(13, (51, 63), (27, 39))).unwrap();
        assert_eq!(skiff["projected"], json!([]));
        assert_eq!(skiff["unprojected"].as_array().unwrap().len(), 4);
        assert_eq!(skiff["reported"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn projection_requires_unique_exact_bytes_and_strict_interior() {
        for block in [(30, 35), (14, 33), (14, 32), (31, 35)] {
            let result = lookup(ATOLL, 12, Query::Project(13, block, block)).unwrap();
            assert_eq!(result["projected"], json!([]));
            assert_eq!(result["unprojected"].as_array().unwrap().len(), 2);
        }
        for block in [(0, 35), (13, 35), (19, 35), (30, 33), (35, 35), (35, 14)] {
            assert!(lookup(ATOLL, 12, Query::Project(13, block, block)).is_none());
        }
        for (old, new) in [(12, 12), (13, 12), (11, 13), (12, 14)] {
            assert!(lookup(ATOLL, old, Query::Project(new, (14, 35), (14, 35))).is_none());
        }
        // Extending the real Cove block by one byte compares a space to a tab.
        assert!(lookup(COVE, 12, Query::Project(13, (59, 95), (27, 63))).is_none());
    }

    #[test]
    fn synthetic_point_at_edit_and_projection_boundaries() {
        let mut lines: Vec<_> = ATOLL.lines().map(str::to_owned).collect();
        let mut body: Value = serde_json::from_str(&lines[2]).unwrap();
        body["params"]["diagnostics"][0]["range"]["end"]["character"] = json!(13);
        lines[2] = body.to_string();
        let capture = lines.join("\n");
        let edits = [(29, 30), (30, 30), (30, 31)];
        let result = lookup(&capture, 12, Query::Edits(&edits)).unwrap();
        assert_eq!(result["ambiguous_pairs"], json!([[2, 3]]));
        for (i, kind) in ["touch", "equal", "edit_contains"].iter().enumerate() {
            assert_eq!(result["edits"][i]["rows"][0]["relation"], *kind);
        }
        let project = |block| lookup(&capture, 12, Query::Project(13, block, block)).unwrap();
        let result = project((14, 35));
        assert_eq!(result["projected"][0]["raw_start"], 30);
        assert_eq!(result["projected"][0]["raw_end"], 30);
        assert_eq!(result["reported"][0]["raw_end"], 33);
        for block in [(14, 30), (30, 35)] {
            assert_eq!(project(block)["projected"], json!([]));
        }
    }
}
