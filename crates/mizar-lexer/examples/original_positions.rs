//! Trace raw tokens back to one file. From the workspace root, run
//! ```text
//! cargo run --frozen -p mizar-lexer --example original_positions -- crates/mizar-lexer/examples/fixtures/tide.miz --at 55
//! ```
//! Omit the option for the whole file. The cursor is an original byte offset.
//! Use `--neighbors 50 54 55` to navigate gaps in one scan. It uses
//! half-open fragments. At 50 the neighbors are different tokens,
//! at 54 they share a stream index, and 55 is covered by the second fragment.
//! Use `--select 46 63` to split a nonempty original byte range. Read the
//! escaped raw bytes once per part, in order. Each candidate shows its full
//! fragment and the token's other pieces, even outside the selection.
//! A hole means only that no fragment directly covers those bytes.
//! Use `--close-tokens 55 56` to expand until every directly overlapping
//! token's fragments fit. This includes both CRLFs of #13 and the hole
//! between them. Selecting just the hole (`54 55`) leaves it unchanged.
//! Use `--close-disjoint 53 54 62 63` for two separated byte ranges.
//! Only the two CRLFs of #13 and the spelling of #14 are selected.
//! Gaps between or within the requests stay outside the fragment set.
//! Use `--interference 52 54 55 57` to close each range separately. Each
//! CRLF brings in #13, so both closures contain both fragments. Neither
//! contains the intervening byte or #14. This does not establish edit safety.
//! Use `--split-tokens 52 73` to check internal UTF-8 boundaries. A cut is
//! allowed if no directly projected token occurs on both sides within the
//! selection. Even 54 and 55 split #13. Cuts 57 through 61 separate it
//! from #14. Separator anchors or missing projections prevent a decision.
//! This check makes no claim about edit safety.
//! Use `--expand-tokens 54 55` to move each endpoint outward to the nearest
//! UTF-8 boundary that keeps every raw token together. Even this hole
//! expands to 52..57 because #13 has a CRLF on each side. With `54 63`,
//! #13 forces the left end to 52 and #14 forces the right end to 65.
//! Use `--shrink-tokens 54 63 54 55` to find the largest nonempty subrange
//! of each pair without splitting a token. The first keeps 57..61. The
//! second lies between pieces of #13, so it has no nonempty solution.
//! Use `--nearest-tokens 54 63` to find all intact ranges with positive
//! overlap that minimize total endpoint movement in original bytes.
//! Both 52..61 and 52..65 move the endpoints by four bytes in total.
//! Use `--fixed-tokens 55 63 55 57` to require a nonempty subrange of
//! the selection. Keeping the second CRLF of #13 gives 52..61 and 52..65
//! at five bytes each. Without it, both nearest ranges start at 57.
//! Repeat groups of four to check several selections in one scan.
//! Use `--joint-tokens 52 54 52 54 55 57 55 57` to correct two ordered,
//! nonoverlapping selections together. Each group of eight gives two
//! fixed requests. No legal cut separates these pieces of #13. Replacing
//! the second request with `61 65 61 65` keeps #13 and #14 separately.
//! All pairs with minimum total byte movement are shown. Ends may touch.
//! Separator anchors and incomplete projections prevent a decision.
//! These endpoint checks make no claim about edit safety.
//!
//! With `--at`, the cursor selects a single point.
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
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
};

fn main() -> Result<(), String> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let usage = "usage: original_positions FILE [--at ORIGINAL_BYTE | --neighbors ORIGINAL_BYTE... | --select START END | --close-tokens START END | --split-tokens START END | --expand-tokens START END | --shrink-tokens START END [START END ...] | --nearest-tokens START END [START END ...] | --fixed-tokens START END KEEP_START KEEP_END [...] | --joint-tokens START END KEEP_START KEEP_END START END KEEP_START KEEP_END [...] | --close-disjoint START END START END | --interference START END START END]";
    let interference = args.get(1).is_some_and(|flag| flag == "--interference");
    let split = args.get(1).is_some_and(|flag| flag == "--split-tokens");
    let expand = args.get(1).is_some_and(|flag| flag == "--expand-tokens");
    let nearest = args.get(1).is_some_and(|flag| flag == "--nearest-tokens");
    let joint = args.get(1).is_some_and(|flag| flag == "--joint-tokens");
    let offset = |byte: &std::ffi::OsString| {
        byte.to_str()
            .and_then(|s| s.parse::<usize>().ok())
            .ok_or(usage)
    };
    let mut ranges = Vec::new();
    let (path, at, neighbors, selection) = match args.as_slice() {
        [path] => (path, None, vec![], None),
        [path, flag, byte] if flag == "--at" => (path, Some(offset(byte)?), vec![], None),
        [path, flag, bytes @ ..] if flag == "--neighbors" && !bytes.is_empty() => (
            path,
            None,
            bytes.iter().map(offset).collect::<Result<Vec<_>, _>>()?,
            None,
        ),
        [path, flag, bytes @ ..] if (flag == "--fixed-tokens" || joint) && !bytes.is_empty() => {
            let (groups, []) = bytes.as_chunks::<4>() else {
                return Err(usage.into());
            };
            for [start, end, a, b] in groups {
                let (start, end, a, b) = (offset(start)?, offset(end)?, offset(a)?, offset(b)?);
                if !(start <= a && a < b && b <= end) {
                    return Err("need START <= KEEP_START < KEEP_END <= END".into());
                }
                ranges.push((
                    SourceRange::new(start, end),
                    true,
                    Some(SourceRange::new(a, b)),
                ));
            }
            if joint {
                let (pairs, []) = ranges.as_chunks::<2>() else {
                    return Err(usage.into());
                };
                if pairs.iter().any(|[a, b]| a.0.end > b.0.start) {
                    return Err("need two nonoverlapping selections in source order".into());
                }
            }
            (path, None, vec![], None)
        }
        [path, flag, bytes @ ..] if (flag == "--shrink-tokens" || nearest) && !bytes.is_empty() => {
            let (pairs, []) = bytes.as_chunks::<2>() else {
                return Err(usage.into());
            };
            for [start, end] in pairs {
                let (start, end) = (offset(start)?, offset(end)?);
                if start >= end {
                    return Err("selection requires START < END".into());
                }
                ranges.push((SourceRange::new(start, end), true, None));
            }
            (path, None, vec![], None)
        }
        [path, flag, start, end]
            if flag == "--select" || flag == "--close-tokens" || split || expand =>
        {
            let (start, end) = (offset(start)?, offset(end)?);
            if start >= end {
                return Err("selection requires START < END".into());
            }
            let range = SourceRange::new(start, end);
            (
                path,
                None,
                vec![],
                Some((range, flag == "--close-tokens" || split || expand, None)),
            )
        }
        [path, flag, a, b, c, d] if flag == "--close-disjoint" || interference => {
            let (a, b, c, d) = (offset(a)?, offset(b)?, offset(c)?, offset(d)?);
            if !(a < b && b < c && c < d) {
                return Err("need two nonempty, separated ranges in source order".into());
            }
            let first = SourceRange::new(a, b);
            let second = SourceRange::new(c, d);
            (path, None, vec![], Some((first, true, Some(second))))
        }
        _ => return Err(usage.into()),
    };
    let batch = !ranges.is_empty();
    let endpoints = expand || batch;
    let bytes = fs::read(path).map_err(|e| format!("read {path:?}: {e}"))?;
    let loaded = load_source_text_from_bytes(&bytes).map_err(|e| format!("load {e:?}: {e}"))?;
    if at.iter().chain(&neighbors).any(|&byte| byte > bytes.len())
        || ranges.iter().any(|(range, _, _)| range.end > bytes.len())
        || selection.is_some_and(|(first, _, second)| second.unwrap_or(first).end > bytes.len())
    {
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
    println!("file={path:?} half-open bytes, zero-based line:byte:utf16");
    if !neighbors.is_empty() || selection.is_some() || batch {
        struct Fragment {
            token: usize,
            lexical: SourceRange,
            original: SourceRange,
        }
        let map = &pre.preprocess_map;
        let mut fragments = Vec::new();
        let mut separators = Vec::new();
        let mut removed = Vec::new();
        let overlaps = |a: SourceRange, b: SourceRange| a.start.max(b.start) < a.end.min(b.end);
        // Project each piece separately. A whole-token projection can include
        // a removed comment that subsumes its preserved newline anchors.
        for segment in &map.segments {
            let lexical = match *segment {
                SourcePreprocessMapSegment::Original { lexical, .. } => lexical,
                SourcePreprocessMapSegment::SyntheticWhitespace { lexical, anchor } => {
                    // Inserted separators point to a comment, retained LFs to real bytes.
                    if loaded.text[anchor.start..anchor.end]
                        != pre.lexical_text[lexical.start..lexical.end]
                    {
                        if batch {
                            separators.push(project(anchor).ok_or("unprojectable anchor")?);
                        }
                        if (interference || split || expand)
                            && let Some((left, _, right)) = selection
                        {
                            let span = project(anchor).ok_or("unprojectable anchor")?;
                            if overlaps(span, left) || right.is_some_and(|r| overlaps(span, r)) {
                                return Err(
                                    "selection overlaps a synthetic separator anchor".into()
                                );
                            }
                        }
                        continue;
                    }
                    lexical
                }
                SourcePreprocessMapSegment::RemovedComment { source, kind } => {
                    removed.push((kind, project(source).ok_or("unprojectable comment")?));
                    continue;
                }
                _ => return Err("unprojectable preprocess segment".into()),
            };
            let first = raw.tokens.partition_point(|t| t.span.end <= lexical.start);
            for (id, token) in raw.tokens.iter().enumerate().skip(first) {
                if token.span.start >= lexical.end {
                    break;
                }
                let piece = SourceRange::new(
                    token.span.start.max(lexical.start),
                    token.span.end.min(lexical.end),
                );
                let ranges = map
                    .source_ranges_for_lexical(piece)
                    .ok_or("unprojectable token")?;
                let [source] = ranges.as_slice() else {
                    return Err(format!("unprojectable token #{id} piece {piece:?}"));
                };
                fragments.push(Fragment {
                    token: id,
                    lexical: piece,
                    original: project(*source).ok_or("unprojectable fragment")?,
                });
            }
        }
        let location = |span| position(original, &file_lines, span);
        if batch {
            // Every lexical byte must be projected or be an inserted single space.
            let direct: usize = fragments.iter().map(|p| p.lexical.len()).sum();
            if direct + separators.len() != pre.lexical_text.len()
                || fragments.iter().any(|p| p.original.is_empty())
            {
                return Err("unknown: incomplete direct projection".into());
            }
        }
        let show_fragment = |side: &str, fragment: &Fragment| {
            let id = fragment.token;
            let token = &raw.tokens[id];
            println!(
                "{side} original={} token=#{id} {:?} {:?} preprocessed={}",
                location(fragment.original),
                token.kind,
                token.lexeme,
                position(&pre.lexical_text, &lex_lines, token.span)
            );
            let first = fragments.partition_point(|f| f.token < id);
            for part in fragments[first..].iter().take_while(|f| f.token == id) {
                println!(
                    "  token=#{id} fragment original={}",
                    location(part.original)
                );
            }
        };
        let mut first_choices = None;
        for (i, (requested, close, other)) in selection.into_iter().chain(ranges).enumerate() {
            let (second, keep) = if batch { (None, other) } else { (other, None) };
            if endpoints && original.get(requested.start..requested.end).is_none() {
                return Err("selection endpoints must be UTF-8 boundaries".into());
            }
            println!("selection original={}", location(requested));
            if let Some(span) = keep {
                if original.get(span.start..span.end).is_none() {
                    return Err("fixed endpoints must be UTF-8 boundaries".into());
                }
                println!("fixed original={}", location(span));
            }
            // Report a blocked pair once, after checking both requests.
            let first_of_pair = joint && i.is_multiple_of(2);
            if separators.iter().any(|&span| overlaps(span, requested))
                || (joint && !first_of_pair && first_choices.is_none())
            {
                first_choices = None;
                if !first_of_pair {
                    println!("unknown: selection overlaps a synthetic separator anchor");
                }
                continue;
            }
            let mut selection = requested;
            let mut triggers = BTreeMap::new();
            if close {
                loop {
                    let before = selection;
                    for parts in fragments.chunk_by(|a, b| a.token == b.token) {
                        // A cut can split a token even between its direct pieces.
                        // Only endpoint queries treat the whole span as a hit.
                        let hit = if endpoints {
                            let span = SourceRange::new(
                                parts[0].original.start,
                                parts[parts.len() - 1].original.end,
                            );
                            overlaps(span, before).then_some(span)
                        } else {
                            parts.iter().map(|p| p.original).find(|&span| {
                                overlaps(span, before) || second.is_some_and(|r| overlaps(span, r))
                            })
                        };
                        let Some(hit) = hit else {
                            continue;
                        };
                        let id = parts[0].token;
                        // The producer partitions lexical bytes. An omitted separator
                        // has no direct spelling and cannot complete a touched token.
                        let direct_len: usize = parts.iter().map(|p| p.lexical.len()).sum();
                        if direct_len != raw.tokens[id].span.len()
                            || parts.iter().any(|p| p.original.is_empty())
                        {
                            return Err(format!("incomplete direct projection for token #{id}"));
                        }
                        triggers.entry(id).or_insert((hit, parts));
                        // Direct pieces partition the surviving original bytes.
                        // Adding siblings cannot touch another token unless we
                        // also fill the gaps, as the continuous mode does.
                        if second.is_some() || split || batch {
                            continue;
                        }
                        for part in parts {
                            selection.start = selection.start.min(part.original.start);
                            selection.end = selection.end.max(part.original.end);
                        }
                    }
                    // Ordered token spans cannot interleave, so their outer
                    // edges are already valid cuts after one expansion pass.
                    if expand || selection == before {
                        break;
                    }
                }
                if batch {
                    // Ordered spans cannot interleave. Moving inward past the
                    // token split at each end gives the two extreme legal cuts.
                    let [left_hit, right_hit] = [requested.start, requested.end].map(|cut| {
                        triggers.iter().find_map(|(&id, &(span, _))| {
                            (span.start < cut && cut < span.end).then_some((id, span))
                        })
                    });
                    let start = left_hit.map_or(requested.start, |(_, span)| span.end);
                    let end = right_hit.map_or(requested.end, |(_, span)| span.start);
                    let [left, right] = [left_hit, right_hit].map(|cause| match cause {
                        Some((id, _)) => format!("#{id}"),
                        None => "none".to_owned(),
                    });
                    if nearest || keep.is_some() {
                        // Only the closest legal cut in each direction can win.
                        // Moving a farther cut back preserves overlap and any
                        // required bytes inside the requested interval.
                        let starts = left_hit
                            .map(|(_, span)| span.start)
                            .into_iter()
                            .chain([start]);
                        let ends = [end].into_iter().chain(right_hit.map(|(_, span)| span.end));
                        let mut choices = Vec::new();
                        for a in starts {
                            for b in ends.clone() {
                                if let Some(range) = SourceRange::try_new(a, b)
                                    && overlaps(range, requested)
                                    && keep.is_none_or(|span| a <= span.start && span.end <= b)
                                {
                                    let cost =
                                        a.abs_diff(requested.start) + b.abs_diff(requested.end);
                                    choices.push((cost, range));
                                }
                            }
                        }
                        if first_of_pair {
                            first_choices = Some(choices);
                            continue;
                        }
                        if let Some(first) = first_choices.take() {
                            // Rounding the inner cuts apart or both in the same
                            // direction preserves order. If rounding toward each
                            // other crosses, moving farther that way cannot help.
                            // Either request may have to give up its own minimum.
                            let mut pairs = Vec::new();
                            for (cost, a) in first {
                                for &(other_cost, b) in &choices {
                                    if a.end <= b.start {
                                        pairs.push((cost + other_cost, a, b));
                                    }
                                }
                            }
                            let Some(minimum) = pairs.iter().map(|p| p.0).min() else {
                                println!("no nonoverlapping solution");
                                continue;
                            };
                            for (cost, a, b) in pairs {
                                if cost == minimum {
                                    println!(
                                        "joint first={} second={} moved-bytes={cost}",
                                        location(a),
                                        location(b)
                                    );
                                }
                            }
                            continue;
                        }
                        let minimum = choices
                            .iter()
                            .map(|&(cost, _)| cost)
                            .min()
                            .ok_or("no overlapping token interval")?;
                        for (cost, range) in choices {
                            if cost == minimum {
                                println!(
                                    "nearest original={} moved-bytes={cost} left-token={left} right-token={right}",
                                    location(range)
                                );
                            }
                        }
                        continue;
                    }
                    if start >= end {
                        // The same token can exclude both ends. Count those bytes once.
                        println!(
                            "no nonempty solution removed-bytes={} left-token={left} right-token={right}",
                            requested.len()
                        );
                        continue;
                    }
                    let kept = SourceRange::new(start, end);
                    println!("shrunken original={}", location(kept));
                    println!(
                        "left removed-bytes={} token={left}",
                        start - requested.start
                    );
                    println!("right removed-bytes={} token={right}", requested.end - end);
                    continue;
                }
                if expand {
                    println!("expanded original={}", location(selection));
                    for (side, cut, added) in [
                        ("left", requested.start, requested.start - selection.start),
                        ("right", requested.end, selection.end - requested.end),
                    ] {
                        let reason = triggers
                            .iter()
                            .find(|(_, (span, _))| span.start < cut && cut < span.end);
                        if let Some((id, _)) = reason {
                            println!("{side} added-bytes={added} token=#{id}");
                        } else {
                            println!("{side} added-bytes={added} token=none");
                        }
                    }
                    return Ok(());
                }
                if split {
                    let text = original
                        .get(requested.start..requested.end)
                        .ok_or("selection endpoints must be UTF-8 boundaries")?;
                    let mut cuts = text
                        .char_indices()
                        .skip(1)
                        .map(|(i, _)| requested.start + i)
                        .peekable();
                    // Direct pieces stay in stream order. A token spans every
                    // cut after its first selected piece starts and before
                    // its last selected piece ends, including cuts in holes.
                    for (id, (first, parts)) in triggers {
                        let last = parts
                            .iter()
                            .rfind(|p| overlaps(p.original, requested))
                            .expect("selected token has a trigger");
                        while let Some(cut) = cuts.next_if(|&cut| cut < last.original.end) {
                            if first.start < cut {
                                println!("cut original={cut} splits token=#{id}");
                            } else {
                                println!("cut original={cut} allowed");
                            }
                        }
                    }
                    for cut in cuts {
                        println!("cut original={cut} allowed");
                    }
                    return Ok(());
                }
                if let Some(other) = second {
                    println!("selection original={}", location(other));
                    println!("distinct tokens={}", triggers.len());
                    for (&id, &(trigger, parts)) in &triggers {
                        let token = &raw.tokens[id];
                        if interference {
                            // Only the original requests can trigger a token. Each
                            // matching side then owns every piece printed below.
                            let [mut left, mut right] = [requested, other].map(|range| {
                                parts
                                    .iter()
                                    .filter(move |p| overlaps(p.original, range))
                                    .peekable()
                            });
                            let class = match (left.peek(), right.peek()) {
                                (Some(_), Some(_)) => "shared",
                                (Some(_), None) => "left-only",
                                (None, Some(_)) => "right-only",
                                (None, None) => unreachable!("selected token has a trigger"),
                            };
                            println!("{class} token=#{id} {:?} {:?}", token.kind, token.lexeme);
                            for (side, hits) in [("left", left), ("right", right)] {
                                for part in hits {
                                    println!(
                                        "  {side} token=#{id} triggered-by={}",
                                        location(part.original)
                                    );
                                }
                            }
                            continue;
                        }
                        println!(
                            "token=#{id} {:?} {:?} triggered-by={}",
                            token.kind,
                            token.lexeme,
                            location(trigger)
                        );
                    }
                    let gap = |start, end| {
                        if start < end {
                            println!(
                                "excluded gap original={}",
                                location(SourceRange::new(start, end))
                            );
                        }
                    };
                    let mut cursor = requested.start;
                    for part in fragments.iter().filter(|p| triggers.contains_key(&p.token)) {
                        let span = part.original;
                        gap(cursor, span.start);
                        println!(
                            "fragment token=#{} original={} preprocessed={} raw=\"{}\"",
                            part.token,
                            location(span),
                            position(&pre.lexical_text, &lex_lines, part.lexical),
                            bytes[span.start..span.end].escape_ascii()
                        );
                        cursor = span.end;
                    }
                    gap(cursor, other.end);
                    return Ok(());
                }
                println!("direct closure original={}", location(selection));
            }
            // Sweep clipped fragment edges, keeping fragment identities even
            // when several candidates cover exactly the same bytes.
            let mut edges = BTreeMap::<_, Vec<_>>::new();
            edges.entry(selection.end).or_default();
            edges.entry(requested.start).or_default();
            edges.entry(requested.end).or_default();
            for (i, fragment) in fragments.iter().enumerate() {
                let start = selection.start.max(fragment.original.start);
                let end = selection.end.min(fragment.original.end);
                if start < end {
                    edges.entry(start).or_default().push((i, true));
                    edges.entry(end).or_default().push((i, false));
                }
            }
            let mut active = BTreeSet::<usize>::new();
            let mut start = selection.start;
            for (end, changes) in edges {
                if start < end {
                    let kind = if active.is_empty() { "hole" } else { "covered" };
                    let side = if end <= requested.start {
                        " added-left"
                    } else if start >= requested.end {
                        " added-right"
                    } else {
                        ""
                    };
                    println!(
                        "part {kind}{side} original=[{start},{end}) raw=\"{}\"",
                        bytes[start..end].escape_ascii()
                    );
                    for &i in &active {
                        let part = &fragments[i];
                        if close {
                            let id = part.token;
                            let (trigger, _) = triggers[&id];
                            let reason = if side.is_empty() {
                                "requested"
                            } else if part.original == trigger {
                                "complete-fragment"
                            } else {
                                "same-token"
                            };
                            println!(
                                "  token=#{id} fragment original={} reason={reason} triggered-by={}",
                                location(part.original),
                                location(trigger)
                            );
                        } else {
                            show_fragment("  candidate", part);
                        }
                    }
                }
                for (i, entering) in changes {
                    if entering {
                        active.insert(i);
                    } else {
                        active.remove(&i);
                    }
                }
                start = end;
            }
            return Ok(());
        }
        for byte in neighbors {
            println!("neighbors original={byte}");
            let i = fragments.partition_point(|f| f.original.end <= byte);
            let left = fragments[..i].last();
            let right = fragments.get(i);
            if let Some(f) = right
                && f.original.contains(byte)
            {
                show_fragment("covered", f);
                continue;
            }
            for &(kind, span) in &removed {
                if span.contains(byte) {
                    println!("removed {kind:?} original={}", location(span));
                }
            }
            for (side, fragment) in [("left", left), ("right", right)] {
                match fragment {
                    Some(f) => show_fragment(side, f),
                    None => println!("{side} absent"),
                }
            }
            if let (Some(l), Some(r)) = (left, right) {
                let relation = if l.token == r.token {
                    "same-token"
                } else {
                    "distinct-tokens"
                };
                println!("relation={relation}");
            }
            let seams: BTreeSet<_> = [left.map(|f| f.lexical.end), right.map(|f| f.lexical.start)]
                .into_iter()
                .flatten()
                .collect();
            for seam in seams {
                let anchors = map
                    .source_ranges_for_lexical(SourceRange::new(seam, seam))
                    .ok_or("unprojectable boundary")?;
                if anchors.len() > 1 {
                    for anchor in anchors {
                        let span = project(anchor).ok_or("unprojectable anchor")?;
                        println!(
                            "alternative anchor preprocessed={seam} original={}",
                            location(span)
                        );
                    }
                }
            }
        }
        return Ok(());
    }
    let touches = |span: SourceRange| at.is_none_or(|p| span.start <= p && p <= span.end);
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
