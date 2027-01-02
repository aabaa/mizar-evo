//! cargo run --frozen -p mizar-frontend --example proof_navigation -- src/file.miz [START..END] > proof.html
//!
//! One dependency-free source. Select original UTF-8 bytes (N..N for a
//! cursor). The innermost case/suppose containing the whole selection wins.
//! Use FILE --siblings POSITION to start at a branch and follow previous
//! and next introductions and bodies within its own per cases group.
//! Use FILE --diff LEFT RIGHT to jump to two sibling introductions and
//! the differing body ranges. Strip matching lines (characters for two
//! single-line bodies), prefix first. Only original source is compared.
//! Use FILE --map POSITION OTHER to map a character position in one body
//! to the sibling containing OTHER. Shared prefixes and suffixes give exact
//! positions. A difference gives the whole candidate interval, possibly empty.
//! Use FILE --map START..END OTHER for a nonempty selection in one body.
//! Exact prefix and suffix links work in both directions. Any selected
//! part of the difference points to the whole candidate interval.
//! Use FILE --common START..END START..END for two nonempty sibling body
//! selections. Only exact pairs selected on both sides are shared. Unmatched
//! bytes include any selected differences. No semantic equivalence is inferred.
//! Use FILE --blocks START..END START..END to copy maximal shared excerpts
//! continuous in both selections. Gaps stay separate and neither range grows.
//! Use FILE --context START..END START..END BYTES to copy each full body
//! difference with up to BYTES of adjacent shared text before and after.
//! Both selections bound the context. Keep only whole UTF-8 characters.
//! Use FILE --budget START..END START..END LEFT_BYTES RIGHT_BYTES to fit
//! each full difference in its own budget and maximize shared context.
//! List all best (before, after) byte splits and show the first pair.
//! Use FILE --minimum START..END START..END LEFT_BYTES RIGHT_BYTES BEFORE AFTER [AFTER ...]
//! to find the smallest budgets for at least BEFORE and AFTER shared bytes.
//! Round out to whole characters. Compare trailing minima under the same budgets.
//! Use FILE --transfer START..END START..END BEFORE LEFT_BYTES RIGHT_BYTES AFTER
//! to move the fewest budget bytes while retaining both minimum excerpts.
//! Repeat LEFT_BYTES RIGHT_BYTES AFTER for independent comparisons.
//! Use FILE --extend START..END START..END to grow the second selection
//! just enough to cover all exact matches of the first. Swap the ranges
//! to change direction. Additions can include unmatched bytes.
//! Use FILE --compare LEFT RIGHT with two original byte offsets in the
//! same innermost proof to jump to their shared case/suppose path and
//! first distinct introductions. This says nothing about proof success.
//! Select an introduction to list the written introductions through it on
//! the enclosing path in the same proof. No premise availability is inferred.
//! Select inside a chain, then, set or compact statement to jump to its
//! containing syntax and ordered parts. No previous statement is inferred.
//! Select a citation to see its position in the written `by` list or group.
//! Citations are neither resolved nor expanded.
//! Explicit computations link to their owner, calls, inputs and options.
//! This includes direct theorem and lemma justifications. Nothing is run.
//! In proof blocks a parent proposition is the written
//! statement introducing the proof, never an inferred goal.
mod surface;

use mizar_frontend::source::SourceUnit;
use mizar_syntax::{SurfaceNodeKind as Kind, SurfaceNodeView as Node};
use std::cmp::Reverse;
use std::collections::BTreeSet;
use std::error::Error;
use std::ops::Range;

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn differences(left: &str, right: &str) -> [Range<usize>; 2] {
    fn common<T: Eq>(pairs: impl Iterator<Item = (T, T)>, bytes: fn(T) -> usize) -> usize {
        pairs
            .take_while(|(x, y)| x == y)
            .map(|(x, _)| bytes(x))
            .sum()
    }

    let (prefix, suffix) = if !left.contains('\n') && !right.contains('\n') {
        let prefix = common(left.chars().zip(right.chars()), char::len_utf8);
        let [a, b] = [left, right].map(|s| s[prefix..].chars().rev());
        (prefix, common(a.zip(b), char::len_utf8))
    } else {
        // Keep terminators in the comparison, including the CR in CRLF.
        let [a, b] = [left, right].map(|s| s.split_inclusive('\n'));
        let prefix = common(a.zip(b), str::len);
        let [a, b] = [left, right].map(|s| s[prefix..].split_inclusive('\n').rev());
        (prefix, common(a.zip(b), str::len))
    };
    [left, right].map(|text| prefix..text.len() - suffix)
}

#[test]
fn original_body_ranges() {
    assert_eq!(differences("a\r\nx\r\nz", "a\r\ny\nz"), [3..6, 3..5]);
    assert_eq!(differences("a\r\nz", "a\nz"), [0..3, 0..2]);
    assert_eq!(differences("x\nx\nz", "x\nz"), [2..4, 2..2]);
    assert_eq!(differences("αé;", "αê;"), [2..4, 2..4]);
    assert_eq!(differences("aa", "aaa"), [2..2, 2..3]);
    assert_eq!(differences("x\nz", "x\nz"), [3..3, 3..3]);
    assert_eq!(differences("", "x"), [0..0, 0..1]);
}

// Offsets are relative to each body. An empty candidate is still a range,
// even though its source link looks like a cursor.
fn correspondence(offset: usize, [from, to]: &[Range<usize>; 2]) -> (&'static str, Range<usize>) {
    let target = if offset < from.start {
        offset
    } else if offset >= from.end {
        to.end + (offset - from.end)
    } else {
        return ("candidate interval", to.clone());
    };
    ("exact position", target..target)
}

fn selection_correspondence(
    selection: Range<usize>,
    [from, to]: &[Range<usize>; 2],
) -> Vec<(Range<usize>, &'static str, Range<usize>)> {
    let mut parts = Vec::new();
    let prefix = selection.start..selection.end.min(from.start);
    if !prefix.is_empty() {
        parts.push((prefix.clone(), "exact prefix", prefix));
    }
    let changed = selection.start.max(from.start)..selection.end.min(from.end);
    if !changed.is_empty() {
        parts.push((changed, "candidate interval", to.clone()));
    }
    let suffix = selection.start.max(from.end)..selection.end;
    if !suffix.is_empty() {
        let start = to.end + (suffix.start - from.end);
        let target = start..start + suffix.len();
        parts.push((suffix, "exact suffix", target));
    }
    parts
}

fn common_source(
    original: &str,
    selections: &[Range<usize>; 2],
    bodies: [&Range<usize>; 2],
    changes: &[Range<usize>; 2],
    extend: bool,
) -> Result<Vec<[Range<usize>; 2]>, &'static str> {
    for (span, body) in selections.iter().zip(bodies) {
        if span.is_empty() || original.get(span.clone()).is_none() {
            return Err("expected a nonempty original UTF-8 byte range");
        }
        if span.start < body.start || span.end > body.end {
            return Err("selection outside its sibling branch body");
        }
    }
    let [left, right] = selections;
    // Validate the existing selection before looking beyond it for matches.
    let right = if extend { bodies[1] } else { right };
    let [a, b] = bodies.map(|body| body.start);
    let mut pairs = Vec::new();
    for (part, _, target) in selection_correspondence(left.start - a..left.end - a, changes) {
        // A candidate interval has no exact offset, even when lengths match.
        if changes[0].contains(&part.start) {
            continue;
        }
        let start = b + target.start;
        let shared = right.start.max(start)..right.end.min(b + target.end);
        if !shared.is_empty() {
            let from = a + part.start + (shared.start - start);
            pairs.push([from..from + shared.len(), shared]);
        }
    }
    Ok(pairs)
}

fn coalesce_blocks(pairs: &mut Vec<[Range<usize>; 2]>) {
    // The producer emits exact fragments in source order on both sides.
    pairs.dedup_by(|[a, b], [left, right]| {
        if left.end != a.start || right.end != b.start {
            return false;
        }
        left.end = a.end;
        right.end = b.end;
        true
    });
}

fn difference_excerpts(
    original: &str,
    deltas: &[Range<usize>; 2],
    blocks: &[[Range<usize>; 2]],
    limit: usize,
) -> [Range<usize>; 2] {
    let [a, b] = deltas;
    let (mut before, mut after) = (0, 0);
    for [left, right] in blocks {
        // Exact pairs have identical UTF-8 boundaries relative to either end.
        if left.end == a.start && right.end == b.start {
            let start = left.end - limit.min(left.len());
            before = left.end - original.ceil_char_boundary(start);
        }
        if left.start == a.end && right.start == b.end {
            let end = left.start + limit.min(left.len());
            after = original.floor_char_boundary(end) - left.start;
        }
    }
    deltas.each_ref().map(|d| d.start - before..d.end + after)
}

fn budgeted_context(
    original: &str,
    [a, b]: &[Range<usize>; 2],
    left_excerpt: &Range<usize>,
    [left, right]: [usize; 2],
) -> Vec<(usize, usize)> {
    let (Some(l), Some(r)) = (left.checked_sub(a.len()), right.checked_sub(b.len())) else {
        return Vec::new();
    };
    let room = l.min(r);
    let mut best = 0;
    let mut splits = Vec::new();
    // For each legal start, only the longest fitting suffix can be optimal.
    // The paired flanks have identical bytes and character boundaries.
    for before in 0..=room.min(a.start - left_excerpt.start) {
        if !original.is_char_boundary(a.start - before) {
            continue;
        }
        let end = a.end + (room - before).min(left_excerpt.end - a.end);
        let after = original.floor_char_boundary(end) - a.end;
        if before + after > best {
            splits.clear();
            best = before + after;
        }
        if before + after == best {
            splits.push((before, after));
        }
    }
    splits
}

fn minimum_context(
    original: &str,
    deltas: &[Range<usize>; 2],
    left_excerpt: &Range<usize>,
    [before, after]: [usize; 2],
    budgets: [usize; 2],
) -> Option<([Range<usize>; 2], [usize; 2])> {
    let a = &deltas[0];
    if before > a.start - left_excerpt.start || after > left_excerpt.end - a.end {
        return None;
    }
    // The nearest outward boundaries are shared by both exact flanks.
    let before = a.start - original.floor_char_boundary(a.start - before);
    let after = original.ceil_char_boundary(a.end + after) - a.end;
    let excerpts = deltas.each_ref().map(|d| d.start - before..d.end + after);
    let deficits = [0, 1].map(|i| excerpts[i].len().saturating_sub(budgets[i]));
    Some((excerpts, deficits))
}

fn transfer_budgets(
    [left, right]: [usize; 2],
    excerpts: &[Range<usize>; 2],
) -> Result<(&'static str, usize, [usize; 2]), usize> {
    // The excerpts are disjoint in one source. The budgets could overflow if summed.
    let [a, b] = excerpts.each_ref().map(Range::len);
    let missing = (a + b).saturating_sub(left).saturating_sub(right);
    if missing > 0 {
        return Err(missing);
    }
    // At most one side is short. Its deficit is both necessary and sufficient.
    if left < a {
        let amount = a - left;
        Ok(("right → left", amount, [a, right - amount]))
    } else if right < b {
        let amount = b - right;
        Ok(("left → right", amount, [left - amount, b]))
    } else {
        Ok(("none", 0, [left, right]))
    }
}

fn extended_selection(existing: &Range<usize>, pairs: &[[Range<usize>; 2]]) -> Range<usize> {
    pairs.iter().fold(existing.clone(), |span, [_, target]| {
        span.start.min(target.start)..span.end.max(target.end)
    })
}

// Keep gaps as text: a selection or addition can cut across a difference link.
fn unmatched(
    original: &str,
    span: &Range<usize>,
    pairs: &[[Range<usize>; 2]],
    side: usize,
) -> String {
    let mut gaps = String::new();
    let mut cursor = span.start;
    for part in pairs
        .iter()
        .map(|p| &p[side])
        .chain([&(span.end..span.end)])
    {
        let gap = cursor..part.start.min(span.end);
        if !gap.is_empty() {
            let snippet = escape(&original[gap.clone()]);
            gaps.push_str(&format!(" {gap:?} <code>{snippet}</code>"));
        }
        cursor = cursor.max(part.end);
    }
    if gaps.is_empty() {
        gaps.push_str(" none");
    }
    gaps
}

#[test]
fn sibling_context_transfer() {
    let text = "zαxβq|zαYYβq";
    let deltas = [3..4, 11..13];
    let plan = |budgets, after| {
        minimum_context(text, &deltas, &(1..6), [1, after], budgets)
            .map(|(excerpts, _)| transfer_budgets(budgets, &excerpts))
    };
    // One requested byte on either flank requires both bytes of α and β.
    assert_eq!(plan([4, 8], 1), Some(Ok(("right → left", 1, [5, 7]))));
    assert_eq!(plan([7, 4], 1), Some(Ok(("left → right", 2, [5, 6]))));
    assert_eq!(plan([5, 6], 1), Some(Ok(("none", 0, [5, 6]))));
    assert_eq!(plan([6, 8], 1), Some(Ok(("none", 0, [6, 8]))));
    assert_eq!(plan([3, 7], 1), Some(Err(1)));
    assert_eq!(plan([0, 0], 1), Some(Err(11)));
    assert_eq!(plan([0, 0], 3), None);
    assert_eq!(
        plan([usize::MAX, 5], 1),
        Some(Ok(("left → right", 1, [usize::MAX - 1, 6])))
    );
}

#[test]
fn sibling_minimum_context() {
    let text = "zαxβq|zαYYβq";
    let (a, b) = (0..7, 8..16);
    let changes = differences(&text[a.clone()], &text[b.clone()]);
    let deltas = [3..4, 11..13];
    let pairs = common_source(text, &[0..7, 9..15], [&a, &b], &changes, false).unwrap();
    let bounds = difference_excerpts(text, &deltas, &pairs, usize::MAX);
    let plan =
        |pre, post, budgets| minimum_context(text, &deltas, &bounds[0], [pre, post], budgets);
    assert_eq!(plan(0, 0, [0, 2]), Some((deltas.clone(), [1, 0])));
    assert_eq!(plan(1, 0, [1, 5]), Some(([1..4, 9..13], [2, 0])));
    assert_eq!(plan(1, 1, [6, 4]), Some(([1..6, 9..15], [0, 2])));
    assert_eq!(plan(2, 2, [5, 6]), Some(([1..6, 9..15], [0, 0])));
    assert_eq!(plan(3, 1, [99, 99]), None);
    assert_eq!(plan(0, 3, [99, 99]), None);
    assert_eq!(plan(0, usize::MAX, [0, 0]), None);
    assert_eq!(
        minimum_context(text, &[11..13, 3..4], &bounds[1], [1, 1], [4, 6]),
        Some(([9..15, 1..6], [2, 0]))
    );

    let text = "xα;|xα&;";
    assert_eq!(
        minimum_context(text, &[3..3, 8..9], &(0..4), [1, 1], [0, 1]),
        Some(([1..4, 6..10], [3, 3]))
    );
}

#[test]
fn sibling_budgeted_context() {
    let text = "X by A1;|X by A2;";
    let splits = |l, r| budgeted_context(text, &[6..7, 15..16], &(0..8), [l, r]);
    assert!(splits(8, 0).is_empty());
    assert_eq!(splits(7, 8), [(5, 1), (6, 0)]);
    assert_eq!(splits(8, 10), [(6, 1)]);

    let text = "zαxβq|zαYYβq";
    let (a, b) = (0..7, 8..16);
    let changes = differences(&text[a.clone()], &text[b.clone()]);
    let deltas = [3..4, 11..13];
    let pairs = common_source(text, &[0..7, 8..16], [&a, &b], &changes, false).unwrap();
    let bounds = difference_excerpts(text, &deltas, &pairs, usize::MAX);
    let splits = |l, r| budgeted_context(text, &deltas, &bounds[0], [l, r]);
    assert!(splits(0, 9).is_empty());
    assert!(splits(9, 1).is_empty());
    assert_eq!(splits(1, 2), [(0, 0)]);
    assert_eq!(splits(2, 9), [(0, 0)]);
    assert_eq!(splits(9, 4), [(0, 2), (2, 0)]);
    assert_eq!(splits(4, 9), [(0, 3), (3, 0)]);
    assert_eq!(splits(5, 6), [(2, 2)]);
    assert_eq!(splits(usize::MAX, usize::MAX), [(3, 3)]);
    let clipped = difference_excerpts(text, &deltas, &pairs[..1], usize::MAX);
    assert_eq!(
        budgeted_context(text, &deltas, &clipped[0], [7, 8]),
        [(3, 0)]
    );

    let text = "xα;|xα&;";
    let deltas = [3..3, 8..9];
    assert_eq!(budgeted_context(text, &deltas, &(0..4), [0, 1]), [(0, 0)]);
    assert_eq!(budgeted_context(text, &deltas, &(0..4), [2, 3]), [(2, 0)]);
    assert_eq!(
        budgeted_context(text, &[8..9, 3..3], &(5..10), [3, 2]),
        [(2, 0)]
    );
}

#[test]
fn sibling_difference_context() {
    let text = "zαxβq|zαYYβq";
    let (a, b) = (0..7, 8..16);
    let changes = differences(&text[a.clone()], &text[b.clone()]);
    let deltas = [3..4, 11..13];
    let excerpts = |left, right, limit| {
        let mut pairs = common_source(text, &[left, right], [&a, &b], &changes, false).unwrap();
        coalesce_blocks(&mut pairs);
        difference_excerpts(text, &deltas, &pairs, limit)
    };
    assert_eq!(excerpts(0..7, 8..16, 0), deltas);
    assert_eq!(excerpts(0..7, 8..16, 1), deltas);
    assert_eq!(excerpts(0..7, 8..16, 2), [1..6, 9..15]);
    assert_eq!(excerpts(0..6, 9..16, usize::MAX), [1..6, 9..15]);
    assert_eq!(excerpts(0..7, 8..9, 3), deltas);
    assert_eq!(excerpts(6..7, 8..16, 3), deltas);
    assert_eq!(excerpts(3..4, 11..13, 3), deltas);

    let text = "xα;|xα&;";
    let blocks = [[0..3, 5..8], [3..4, 9..10]];
    let spans = difference_excerpts(text, &[3..3, 8..9], &blocks, 2);
    assert_eq!(spans.map(|r| &text[r]), ["α;", "α&;"]);
    let reverse = blocks.map(|[l, r]| [r, l]);
    let spans = difference_excerpts(text, &[8..9, 3..3], &reverse, 2);
    assert_eq!(spans.map(|r| &text[r]), ["α&;", "α;"]);
}

#[test]
fn sibling_excerpt_blocks() {
    let text = "xα;|xα&;";
    let (a, b) = (0..4, 5..10);
    let blocks = |left, right, from: &Range<usize>, to: &Range<usize>| {
        let changes = differences(&text[from.clone()], &text[to.clone()]);
        let mut pairs = common_source(text, &[left, right], [from, to], &changes, false).unwrap();
        coalesce_blocks(&mut pairs);
        pairs
    };
    let mut parts = blocks(0..1, 5..10, &a, &b);
    parts.extend(blocks(1..4, 5..10, &a, &b));
    coalesce_blocks(&mut parts);
    assert_eq!(parts, [[0..3, 5..8], [3..4, 9..10]]);

    let pairs = blocks(0..4, 6..10, &a, &b);
    assert_eq!(pairs, [[1..3, 6..8], [3..4, 9..10]]);
    assert_eq!(unmatched(text, &a, &pairs, 0), " 0..1 <code>x</code>");
    assert_eq!(
        unmatched(text, &(6..10), &pairs, 1),
        " 8..9 <code>&amp;</code>"
    );
    assert_eq!(blocks(6..10, 0..4, &b, &a), [[6..8, 1..3], [9..10, 3..4]]);
    assert!(blocks(0..4, 8..9, &a, &b).is_empty());
    let changes = differences(&text[a.clone()], &text[b.clone()]);
    let all = common_source(text, &[0..4, 6..10], [&a, &b], &changes, true).unwrap();
    assert_eq!(extended_selection(&(6..10), &all), b);
}

#[test]
fn sibling_extension() {
    let text = "aαXYβz|aαê!xβz";
    let (a, b) = (0..8, 9..19);
    let changes = differences(&text[a.clone()], &text[b.clone()]);
    let expand = |left, right| {
        let selections = [left, right];
        common_source(text, &selections, [&a, &b], &changes, true)
            .map(|pairs| (extended_selection(&selections[1], &pairs), pairs))
    };
    let (span, pairs) = expand(1..7, 12..14).unwrap();
    assert_eq!(span, 10..18);
    assert_eq!(pairs, [[1..3, 10..12], [5..7, 16..18]]);
    assert_eq!(unmatched(text, &(10..12), &pairs, 1), " none");
    assert_eq!(
        unmatched(text, &(14..18), &pairs, 1),
        " 14..16 <code>!x</code>"
    );
    assert_eq!(expand(1..7, 9..19).unwrap(), (9..19, pairs));
    assert_eq!(expand(3..5, 10..12).unwrap(), (10..12, vec![]));
    assert_eq!(expand(0..1, 16..18).unwrap().0, 9..18);
    assert_eq!(expand(7..8, 9..10).unwrap().0, 9..19);
    assert!(expand(1..7, 11..12).is_err());
    assert!(expand(1..7, 9..20).is_err());
    assert!(expand(1..7, 12..12).is_err());
    let reverse = differences(&text[b.clone()], &text[a.clone()]);
    let pairs = common_source(text, &[16..19, 0..1], [&b, &a], &reverse, true).unwrap();
    assert_eq!(pairs, [[16..19, 5..8]]);
    assert_eq!(extended_selection(&(0..1), &pairs), 0..8);
    assert_eq!(
        unmatched(text, &(1..8), &pairs, 1),
        " 1..5 <code>αXY</code>"
    );
}

#[test]
fn sibling_common_source() {
    let text = "aαXYβz|aαê!xβz|";
    let (a, b) = (0..8, 9..19);
    let changes = differences(&text[a.clone()], &text[b.clone()]);
    let shared = |left, right| common_source(text, &[left, right], [&a, &b], &changes, false);
    let pairs = shared(0..8, 10..18).unwrap();
    assert_eq!(pairs, [[1..3, 10..12], [5..7, 16..18]]);
    let reverse = differences(&text[b.clone()], &text[a.clone()]);
    assert_eq!(
        common_source(text, &[10..18, 0..8], [&b, &a], &reverse, false).unwrap(),
        [[10..12, 1..3], [16..18, 5..7]]
    );
    assert!(shared(3..5, 12..16).unwrap().is_empty());
    assert!(shared(0..1, 10..12).unwrap().is_empty());
    assert!(shared(0..8, 10..10).is_err());
    assert!(shared(0..8, 9..11).is_err());
    assert!(shared(0..8, 8..12).is_err());
    assert!(shared(0..8, 9..20).is_err());
    assert!(shared(1..9, 9..19).is_err());
    assert_eq!(
        common_source(
            "ab|aβb",
            &[0..2, 4..7],
            [&(0..2), &(3..7)],
            &differences("ab", "aβb"),
            false
        )
        .unwrap(),
        [[1..2, 6..7]]
    );
}

#[test]
fn sibling_selection() {
    let changes = differences("aαXYβz", "aαê!xβz");
    let parts = selection_correspondence(1..7, &changes);
    assert_eq!(
        parts,
        [
            (1..3, "exact prefix", 1..3),
            (3..5, "candidate interval", 3..7),
            (5..7, "exact suffix", 7..9),
        ]
    );
    let reverse = differences("aαê!xβz", "aαXYβz");
    for (source, label, target) in [&parts[0], &parts[2]] {
        assert_eq!(
            selection_correspondence(target.clone(), &reverse),
            [(target.clone(), *label, source.clone())]
        );
    }
    assert_eq!(
        selection_correspondence(4..5, &changes),
        [(4..5, "candidate interval", 3..7)]
    );
    assert_eq!(
        selection_correspondence(1..3, &differences("aβz", "az")),
        [(1..3, "candidate interval", 1..1)]
    );
    assert_eq!(
        selection_correspondence(0..2, &differences("az", "aβz")),
        [(0..1, "exact prefix", 0..1), (1..2, "exact suffix", 3..4)]
    );
}

#[test]
fn sibling_correspondence() {
    let changes = differences("αé;", "αê;");
    assert_eq!(correspondence(0, &changes), ("exact position", 0..0));
    assert_eq!(correspondence(2, &changes), ("candidate interval", 2..4));
    assert_eq!(correspondence(4, &changes), ("exact position", 4..4));

    let lines = differences("a\nx1\nz", "a\nx22\nz");
    assert_eq!(correspondence(3, &lines), ("candidate interval", 2..6));
    assert_eq!(correspondence(5, &lines), ("exact position", 6..6));

    let deletion = differences("aβγ;z", "a;z");
    assert_eq!(correspondence(3, &deletion), ("candidate interval", 1..1));
    assert_eq!(correspondence(6, &deletion), ("exact position", 2..2));
    let insertion = differences("a;z", "aβγ;z");
    assert_eq!(correspondence(1, &insertion), ("exact position", 5..5));
    assert_eq!(correspondence(2, &insertion), ("exact position", 6..6));
}

struct View<'a> {
    source: &'a SourceUnit,
    original: &'a str,
    selection: Option<Range<usize>>,
    sibling_position: Option<usize>,
    contexts: Option<[(usize, Vec<Node<'a>>); 2]>,
    current: Option<usize>,
    path: String,
    introductions: Vec<(Range<usize>, Option<Range<usize>>)>,
    jumps: BTreeSet<(usize, bool, Reverse<usize>)>,
    tree: String,
}

impl<'a> View<'a> {
    fn span(&self, node: Node<'_>) -> Result<Range<usize>, String> {
        surface::bytes(self.source, node.range())
    }

    fn source_link(&mut self, label: &str, span: &Range<usize>) -> String {
        // Close before opening. For shared boundaries open the outer span
        // first (compact statement and proposition) and close it last.
        self.jumps.insert((span.start, true, Reverse(span.end)));
        if !span.is_empty() {
            self.jumps.insert((span.end, false, Reverse(span.start)));
        }
        format!(" <a href='#s{span:?}'>{label} {span:?}</a>")
    }

    fn show_excerpts(&mut self, deltas: &[Range<usize>; 2], excerpts: &[Range<usize>; 2]) {
        for (i, excerpt) in excerpts.iter().enumerate() {
            let delta = &deltas[i];
            let before = excerpt.start..delta.start;
            let after = delta.end..excerpt.end;
            let link = self.source_link(["Left", "Right"][i], excerpt);
            let prefix = self.source_link("before", &before);
            let suffix = self.source_link("after", &after);
            self.tree.push_str(&format!(
                "<h3>{link} ·{prefix} ·{suffix}</h3><code style='user-select:all'>{}<mark>{}</mark>{}</code>",
                escape(&self.original[before]), escape(&self.original[delta.clone()]), escape(&self.original[after])
            ));
        }
    }

    fn link(&mut self, label: &str, node: Node<'_>) -> Result<Range<usize>, String> {
        let span = self.span(node)?;
        let link = self.source_link(label, &span);
        self.tree.push_str(&link);
        Ok(span)
    }

    fn group(
        &mut self,
        node: Node<'_>,
        ordinal: Option<usize>,
        owner: Node<'_>,
    ) -> Result<(), String> {
        let span = self.span(node)?;
        let kind = format!("{:?}", node.syntax_kind());
        // A singleton ReferenceList and its citation share a source span.
        let (id, kind) = match ordinal {
            Some(n) => ('c', format!("{kind} #{n}")),
            None => ('g', kind),
        };
        self.tree.push_str(&format!("<div id='{id}{span:?}'>"));
        self.link(&kind, node)?;
        let selected = self
            .selection
            .as_ref()
            .is_some_and(|s| span.contains(&s.start) && s.end <= span.end);
        if selected {
            self.path
                .push_str(&format!(" <a href='#{id}{span:?}'>{kind} {span:?}</a>"));
        }
        if node.as_computation_justification().is_some() {
            let label = format!("owner {:?}", owner.syntax_kind());
            let range = self.link(&label, owner)?;
            if selected {
                self.path
                    .push_str(&format!(" <a href='#s{range:?}'>{label} {range:?}</a>"));
            }
        }
        // Follow only written group edges. A nested proof still belongs to
        // chapter(), and an equality step never borrows the preceding term.
        if ordinal.is_some()
            || matches!(
                node.kind(),
                Kind::Equating
                    | Kind::Proposition
                    | Kind::TermExpression
                    | Kind::FormulaExpression
                    | Kind::TermReference
                    | Kind::ApplicationTerm
                    | Kind::ComputationOption
                    | Kind::JustificationClause
            )
        {
            let text = escape(&self.original[span]);
            self.tree.push_str(&format!("<code>{text}</code>"));
        }
        let numbered = matches!(node.kind(), Kind::ReferenceList | Kind::GroupedReference);
        if numbered
            || matches!(
                node.kind(),
                Kind::ThenStatement
                    | Kind::SetStatement
                    | Kind::CompactStatement
                    | Kind::IterativeEqualityStatement
                    | Kind::IterativeEqualityStep
                    | Kind::ApplicationTerm
            )
            || node.as_computation_justification().is_some()
                && node.child_views().any(|part| part.as_token().is_none())
        {
            self.tree.push_str(if numbered {
                "<ol style='list-style:none'>"
            } else {
                "<ol>"
            });
            let parts = node.child_views().filter(|part| match node.kind() {
                Kind::ReferenceList => matches!(
                    part.kind(),
                    Kind::Reference
                        | Kind::QualifiedReference
                        | Kind::GroupedReference
                        | Kind::BulkReference
                        | Kind::ComputationJustification
                ),
                Kind::GroupedReference => part.as_grouped_reference_item().is_some(),
                Kind::ComputationJustification => {
                    matches!(part.kind(), Kind::ApplicationTerm | Kind::ComputationOption)
                }
                // Stop at each written input, including a nested call.
                Kind::ApplicationTerm => matches!(
                    part.kind(),
                    Kind::TermReference | Kind::TermExpression | Kind::FormulaExpression
                ),
                _ => part.as_token().is_none(),
            });
            for (i, part) in parts.enumerate() {
                self.tree.push_str("<li>");
                let owner = if part.as_justification_clause().is_some() {
                    node
                } else {
                    owner
                };
                self.group(part, numbered.then_some(i + 1), owner)?;
                self.tree.push_str("</li>");
            }
            self.tree.push_str("</ol>");
        } else if node.as_justification_clause().is_some() {
            // Standalone computation is a direct child, with no list node.
            for part in node.child_views() {
                match part.kind() {
                    Kind::ReferenceList => self.group(part, None, owner)?,
                    Kind::ComputationJustification => self.group(part, Some(1), owner)?,
                    _ => {}
                }
            }
        }
        self.tree.push_str("</div>");
        Ok(())
    }

    fn branch_ranges(&self, branch: Node<'_>) -> Result<[Range<usize>; 2], String> {
        let start = self.span(branch)?.start;
        // The first direct semicolon follows the proposition or condition list.
        let mut parts = branch.child_views();
        let delimiter = parts
            .nth(2)
            .filter(|n| n.as_token().is_some_and(|t| t.text.as_ref() == ";"))
            .ok_or("missing branch introduction boundary")?;
        let end = self.span(delimiter)?.end;
        // Direct statements exclude the closing end and semicolon.
        let mut body = parts.filter(|n| n.as_token().is_none());
        let range = if let Some(first) = body.next() {
            let last = body.last().unwrap_or(first);
            self.span(first)?.start..self.span(last)?.end
        } else {
            end..end
        };
        Ok([start..end, range])
    }

    fn branch_link(&mut self, branch: Node<'_>) -> Result<String, String> {
        let span = self.span(branch)?;
        let start = span.start;
        let [intro, body] = self.branch_ranges(branch)?;
        let introduction = self.source_link("introduction", &intro);
        let text = escape(&self.original[intro]);
        let mut links =
            format!("<a href='#b{start}'>branch {span:?}</a>{introduction} <code>{text}</code>");
        if self.sibling_position.is_some() {
            if body.is_empty() {
                links.push_str(" (empty body)");
            } else {
                links.push_str(&self.source_link("body", &body));
            }
        }
        Ok(links)
    }

    fn comparison(&mut self) -> Result<String, String> {
        let Some([(a, left), (b, right)]) = self.contexts.take() else {
            return Ok(String::new());
        };
        let (Some((proof, left)), Some((other, right))) = (left.split_first(), right.split_first())
        else {
            return Err("both positions must be inside a proof".into());
        };
        if proof.id() != other.id() {
            return Err("positions are in different proofs".into());
        }
        let common = left
            .iter()
            .zip(right)
            .take_while(|(l, r)| l.id() == r.id())
            .count();
        let start = self.span(*proof)?.start;
        let mut html = format!(
            "<h2>Positions {a} and {b} in <a href='#b{start}'>proof at {start}</a></h2><p>Shared branches: {common}</p>"
        );
        for &branch in &left[..common] {
            html.push_str(&format!("<p>{}</p>", self.branch_link(branch)?));
        }
        match (left.get(common), right.get(common)) {
            (Some(l), Some(r)) => html.push_str(&format!(
                "<p>First distinct branches</p><p>{a}: {}</p><p>{b}: {}</p>",
                self.branch_link(*l)?,
                self.branch_link(*r)?
            )),
            (None, None) => html.push_str("<p>Same branch context</p>"),
            (None, Some(child)) | (Some(child), None) => {
                let (ancestor, descendant) = if left.len() == common { (a, b) } else { (b, a) };
                html.push_str(&format!(
                    "<p>The context at {ancestor} is an ancestor of the context at {descendant}.</p><p>Next {}</p>",
                    self.branch_link(*child)?
                ));
            }
        }
        Ok(html)
    }

    fn chapter(
        &mut self,
        node: Node<'a>,
        claim: Option<Node<'a>>,
        previous: Option<Node<'a>>,
        next: Option<Node<'a>>,
    ) -> Result<(), String> {
        let span = self.span(node)?;
        let start = span.start;
        let branch = matches!(node.kind(), Kind::CaseItem | Kind::SupposeItem);
        // A deeper scope containing the cursor supersedes the outer branch,
        // even on a nested proof or per cases header with no branch selected.
        if self.sibling_position.is_some_and(|p| span.contains(&p)) {
            self.current = branch.then_some(start);
        }
        if let Some(contexts) = &mut self.contexts {
            for (position, path) in contexts {
                if !span.contains(position) {
                    continue;
                }
                // Each path starts at the innermost proof, even within a branch.
                if node.as_proof_block().is_some() {
                    path.clear();
                    path.push(node);
                } else if branch && !path.is_empty() {
                    path.push(node);
                }
            }
        }
        let selection = self
            .selection
            .clone()
            .filter(|s| span.contains(&s.start) && s.end <= span.end);
        if branch && selection.is_some() {
            self.current = Some(start);
        }
        if matches!(node.kind(), Kind::ProofBlock) && selection.is_some() {
            self.introductions.clear();
        }

        // Stop the heading at its own condition, formula or opening keyword.
        let head = node.child_views().find(|n| {
            matches!(
                n.kind(),
                Kind::FormulaExpression | Kind::Proposition | Kind::ConditionList
            )
        });
        let last = head
            .or_else(|| {
                node.child_views().find(|n| {
                    matches!(
                        n.as_token().map(|t| t.text.as_ref()),
                        Some("now" | "proof" | "hereby" | "cases")
                    )
                })
            })
            .ok_or("missing proof heading")?;
        let heading = escape(&self.original[start..self.span(last)?.end]);
        self.tree.push_str(&format!(
            "<details open id='b{start}'><summary>{heading}</summary><nav>"
        ));
        self.link("source", node)?;
        if let Some(parent) = claim {
            self.link("parent proposition", parent)?;
        }
        if branch {
            for (label, neighbor) in [("previous", previous), ("next", next)] {
                if self.sibling_position.is_some() {
                    let links = match neighbor {
                        Some(other) => self.branch_link(other)?,
                        None => "none".to_owned(),
                    };
                    self.tree.push_str(&format!("<p>{label}: {links}</p>"));
                    continue;
                }
                if let Some(other) = neighbor {
                    let offset = self.span(other)?.start;
                    self.tree
                        .push_str(&format!(" <a href='#b{offset}'>{label}</a>"));
                }
            }
        }

        // Only transparent wrappers are traversed here. Each nested scope
        // collects its own conclusions, including proofs attached to thus/hence.
        let mut children = Vec::new();
        for statement in node.child_views() {
            let mut child = statement;
            while matches!(child.kind(), Kind::AnnotatedStatement) {
                child = child.child_views().last().ok_or("missing statement")?;
            }
            if matches!(
                child.kind(),
                Kind::ThenStatement
                    | Kind::SetStatement
                    | Kind::CompactStatement
                    | Kind::IterativeEqualityStatement
            ) {
                self.group(child, None, child)?;
            }
            if matches!(child.kind(), Kind::ThenStatement) {
                child = child.child_views().last().ok_or("missing statement")?;
            }
            let introduction = match child.kind() {
                Kind::LetStatement => Some("let"),
                Kind::AssumptionStatement => Some("assume"),
                Kind::GivenStatement => Some("given"),
                Kind::ConsiderStatement => Some("consider"),
                Kind::ReconsiderStatement => Some("reconsider"),
                Kind::SetStatement => Some("set"),
                _ => None,
            };
            if let Some(keyword) = introduction {
                let range = if child.as_set_statement().is_some() && child.id() == statement.id() {
                    self.span(statement)?
                } else {
                    self.link(keyword, statement)?
                };
                // Only ancestors of the selection contribute. Their earlier
                // direct statements precede every record in the selected child.
                if selection.as_ref().is_some_and(|s| range.start <= s.start) {
                    let proof = child
                        .child_views()
                        .find_map(Node::as_proof_block)
                        .map(|p| self.span(p))
                        .transpose()?;
                    self.introductions.push((range, proof));
                }
            }
            let nested = match child.kind() {
                Kind::ConclusionStatement | Kind::CompactStatement | Kind::ReconsiderStatement => {
                    let proposition = child.child_views().find_map(Node::as_proposition);
                    if child.as_conclusion_statement().is_some() {
                        let end = self.span(proposition.ok_or("missing proposition")?)?.end;
                        let label = escape(&self.original[self.span(child)?.start..end]);
                        self.link(&label, child)?;
                    }
                    child
                        .child_views()
                        .find_map(Node::as_proof_block)
                        .map(|proof| (proof, proposition))
                }
                Kind::ProofBlock => {
                    children.push((child, head));
                    continue;
                }
                Kind::NowStatement | Kind::HerebyStatement | Kind::CaseReasoningStatement => {
                    Some((child, claim))
                }
                Kind::CaseItem | Kind::SupposeItem => {
                    children.push((child, claim));
                    continue;
                }
                Kind::JustificationClause => {
                    self.group(child, None, node)?;
                    continue;
                }
                _ => None,
            };
            // Visit nested statements before later citations. The theorem's
            // proof and the sibling branches of per cases are already last.
            if let Some((scope, subject)) = nested {
                self.tree.push_str("</nav>\n");
                self.chapter(scope, subject, None, None)?;
                self.tree.push_str("<nav>");
            } else if matches!(
                child.kind(),
                Kind::LetStatement
                    | Kind::ConsiderStatement
                    | Kind::ReconsiderStatement
                    | Kind::ConclusionStatement
            ) && let Some(clause) =
                child.child_views().find_map(Node::as_justification_clause)
            {
                self.group(clause, None, child)?;
            }
        }
        self.tree.push_str("</nav>\n");
        for (i, &(child, subject)) in children.iter().enumerate() {
            let previous = i.checked_sub(1).map(|j| children[j].0);
            let next = children.get(i + 1).map(|c| c.0);
            self.chapter(child, subject, previous, next)?;
        }
        self.tree.push_str("</details>\n");
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let mut sibling_position = None;
    let mut diff = false;
    let mut map = false;
    let mut map_end = None;
    let mut common = None;
    let mut extend = false;
    let mut blocks = false;
    let mut context = None;
    let mut minimum = None;
    let mut transfer = None;
    let parse_range = |range: &str| -> Result<Range<usize>, Box<dyn Error>> {
        let (start, end) = range.split_once("..").ok_or("expected START..END")?;
        Ok(start.parse()?..end.parse()?)
    };
    let (file, range, positions) = match args.as_slice() {
        [file] => (file, None, None),
        [file, range] => (file, Some(range), None),
        [file, flag, p] if flag == "--siblings" => {
            sibling_position = Some(p.parse::<usize>()?);
            (file, None, None)
        }
        [file, flag, a, b, rest @ ..] if matches!((flag.as_str(), rest),
            ("--common" | "--blocks" | "--extend", []) | ("--context", [_]) | ("--budget", [_, _])
            | ("--minimum" | "--transfer", [_, _, _, _, ..])) => {
            extend = flag == "--extend";
            blocks = flag == "--blocks";
            context = match rest {
                [limit] => Some((limit.parse()?, None)),
                [before, requests @ ..] if flag == "--transfer" => {
                    let (requests, extra) = requests.as_chunks::<3>();
                    if !extra.is_empty() {
                        return Err("expected LEFT_BYTES RIGHT_BYTES AFTER groups".into());
                    }
                    transfer = Some((before.parse::<usize>()?, requests));
                    Some((usize::MAX, None))
                }
                [left, right, rest @ ..] => {
                    if let [before, posts @ ..] = rest {
                        minimum = Some((before.parse::<usize>()?, posts));
                    }
                    Some((usize::MAX, Some([left.parse()?, right.parse()?])))
                }
                _ => None,
            };
            let selections = [parse_range(a)?, parse_range(b)?];
            let starts = [selections[0].start, selections[1].start];
            common = Some(selections);
            diff = true;
            (file, None, Some(starts))
        }
        [file, flag, a, b] if matches!(flag.as_str(), "--compare" | "--diff" | "--map") => {
            map = flag == "--map";
            diff = map || flag == "--diff";
            let a = if let Some((start, end)) = a.split_once("..").filter(|_| map) {
                map_end = Some(end.parse::<usize>()?);
                start
            } else {
                a
            };
            (file, None, Some([a.parse::<usize>()?, b.parse::<usize>()?]))
        }
        _ => return Err("usage: proof_navigation FILE [START..END | --siblings POSITION | --compare LEFT RIGHT | --diff LEFT RIGHT | --map POSITION OTHER | --map START..END OTHER | --common START..END START..END | --blocks START..END START..END | --context START..END START..END BYTES | --budget START..END START..END LEFT_BYTES RIGHT_BYTES | --minimum START..END START..END LEFT_BYTES RIGHT_BYTES BEFORE AFTER [AFTER ...] | --transfer START..END START..END BEFORE LEFT_BYTES RIGHT_BYTES AFTER [LEFT_BYTES RIGHT_BYTES AFTER ...] | --extend START..END START..END]".into()),
    };
    let (output, original) = surface::read(file)?;
    let ast = output.ast.as_ref().ok_or("no SurfaceAst")?;
    if ast.source_id != output.source.source_id
        || !output.diagnostics.is_empty()
        || ast.node_views().any(|n| n.is_recovered())
        || !ast.trivia().skipped_token_ranges().is_empty()
    {
        return Err(
            "expected an unrecovered AST for this source without frontend diagnostics".into(),
        );
    }
    let mut selection = None;
    if let Some(range) = range {
        let span = parse_range(range)?;
        original
            .get(span.clone())
            .ok_or("invalid original UTF-8 byte range")?;
        selection = Some(span);
    }
    if sibling_position.is_some_and(|p| !original.is_char_boundary(p))
        || positions.is_some_and(|pair| pair.iter().any(|&p| !original.is_char_boundary(p)))
    {
        return Err("invalid original UTF-8 byte position".into());
    }
    let mut view = View {
        source: &output.source,
        original: &original,
        selection,
        sibling_position,
        contexts: positions
            .filter(|_| !diff)
            .map(|pair| pair.map(|p| (p, Vec::new()))),
        current: None,
        path: String::new(),
        introductions: Vec::new(),
        jumps: BTreeSet::new(),
        tree: String::new(),
    };
    let mut siblings = [None, None];
    for item in ast
        .node_views()
        .filter(|n| matches!(n.kind(), Kind::TheoremItem | Kind::LemmaItem))
    {
        if let Some(pair) = positions.filter(|_| diff) {
            // Only the innermost scope at each cursor can supply a branch.
            for (position, selected) in pair.into_iter().zip(&mut siblings) {
                let mut pending = vec![item];
                while let Some(node) = pending.pop() {
                    if !view.span(node)?.contains(&position) {
                        continue;
                    }
                    if matches!(
                        node.kind(),
                        Kind::ProofBlock
                            | Kind::NowStatement
                            | Kind::HerebyStatement
                            | Kind::CaseReasoningStatement
                    ) {
                        *selected = None;
                    }
                    for child in node.child_views().filter(|n| n.as_token().is_none()) {
                        if node.as_case_reasoning_statement().is_some()
                            && matches!(child.kind(), Kind::CaseItem | Kind::SupposeItem)
                            && view.span(child)?.contains(&position)
                        {
                            *selected = Some((node.id(), child));
                        }
                        pending.push(child);
                    }
                }
            }
            continue;
        }
        if item.child_views().any(|n| match n.kind() {
            Kind::ProofBlock => true,
            Kind::JustificationClause => n.child_views().any(|part| match part.kind() {
                Kind::ComputationJustification => true,
                Kind::ReferenceList => part
                    .child_views()
                    .any(|r| r.as_computation_justification().is_some()),
                _ => false,
            }),
            _ => false,
        }) {
            view.chapter(item, None, None, None)?;
        }
    }
    let navigation = if let Some(p) = sibling_position {
        let start = view
            .current
            .ok_or("position outside a case or suppose branch")?;
        format!("<a href='#b{start}'>Current branch for position {p}</a>")
    } else if let Some([a, b]) = positions.filter(|_| diff) {
        let [Some((group, left)), Some((other, right))] = siblings else {
            return Err("position outside a case or suppose branch".into());
        };
        if group != other || left.id() == right.id() {
            return Err("expected distinct sibling branches of one per cases".into());
        }
        let [left_intro, left_body] = view.branch_ranges(left)?;
        let [right_intro, right_body] = view.branch_ranges(right)?;
        let changes = differences(&original[left_body.clone()], &original[right_body.clone()]);
        let deltas = [0, 1].map(|i| {
            let start = [left_body.start, right_body.start][i];
            start + changes[i].start..start + changes[i].end
        });
        if let Some(selections) = &common {
            let mut pairs = common_source(
                &original,
                selections,
                [&left_body, &right_body],
                &changes,
                extend,
            )?;
            view.tree.push_str("<div style='white-space:pre-wrap'>");
            let existing = &selections[1];
            let target = extended_selection(existing, &pairs);
            if extend {
                let matched: usize = pairs.iter().map(|p| p[1].len()).sum();
                view.tree.push_str(&format!(
                    "<p>Existing right selection {existing:?} → minimal right selection {target:?} · {matched} matched bytes</p>"
                ));
                if target == *existing {
                    view.tree.push_str("<p>No additions</p>");
                }
                for added in [target.start..existing.start, existing.end..target.end] {
                    if !added.is_empty() {
                        let snippet = escape(&original[added.clone()]);
                        let gaps = unmatched(&original, &added, &pairs, 1);
                        view.tree.push_str(&format!(
                            "<p>Added {added:?} <code>{snippet}</code> · unmatched{gaps}</p>"
                        ));
                    }
                }
            }
            if blocks || context.is_some() {
                coalesce_blocks(&mut pairs);
            }
            if let Some((limit, budgets)) = context {
                let bounds = difference_excerpts(&original, &deltas, &pairs, limit);
                if let Some((before, requests)) = transfer {
                    view.tree.push_str(&format!(
                        "<p>Fixed selections · left {:?}, right {:?}. Full difference sizes in bytes · left {}, right {}.</p>",
                        selections[0], selections[1], deltas[0].len(), deltas[1].len()
                    ));
                    for [left, right, after] in requests {
                        let left = left.parse::<usize>()?;
                        let right = right.parse::<usize>()?;
                        let after = after.parse::<usize>()?;
                        view.tree.push_str(&format!(
                            "<h3>Fixed total · {} bytes (left {left}, right {right}). Required shared bytes · before {before}, after {after}</h3>",
                            left as u128 + right as u128
                        ));
                        let Some((excerpts, _)) = minimum_context(
                            &original,
                            &deltas,
                            &bounds[0],
                            [before, after],
                            [left, right],
                        ) else {
                            view.tree.push_str(&format!(
                                "<p>Insufficient matching context. Available bytes · before {}, after {}. No budget can meet this request.</p>",
                                deltas[0].start - bounds[0].start, bounds[0].end - deltas[0].end
                            ));
                            continue;
                        };
                        view.tree.push_str(&format!(
                            "<p>Whole-character context in bytes · before {}, after {}. Minimum budgets in bytes · left {}, right {}.</p>",
                            deltas[0].start - excerpts[0].start, excerpts[0].end - deltas[0].end,
                            excerpts[0].len(), excerpts[1].len()
                        ));
                        match transfer_budgets([left, right], &excerpts) {
                            Ok((direction, amount, [l, r])) => {
                                view.tree.push_str(&format!(
                                    "<p>Minimum transfer in bytes · {amount} ({direction}). Resulting budgets · left {l}, right {r}.</p>"
                                ));
                                view.show_excerpts(&deltas, &excerpts);
                            }
                            Err(missing) => view.tree.push_str(&format!(
                                "<p>Total budget shortfall in bytes · {missing}.</p>"
                            )),
                        }
                    }
                } else if let Some([left, right]) = budgets {
                    view.tree.push_str(&format!(
                        "<p>Display budgets in bytes · left {:?} ≤ {left}, right {:?} ≤ {right}. Full difference sizes in bytes · left {}, right {}.</p>",
                        selections[0], selections[1], deltas[0].len(), deltas[1].len()
                    ));
                    if let Some((before, posts)) = minimum {
                        for post in posts {
                            let after = post.parse::<usize>()?;
                            view.tree.push_str(&format!(
                                "<h3>Required shared bytes · before {before}, after {after}</h3>"
                            ));
                            let Some((excerpts, [l, r])) = minimum_context(
                                &original,
                                &deltas,
                                &bounds[0],
                                [before, after],
                                [left, right],
                            ) else {
                                view.tree.push_str(&format!(
                                    "<p>Insufficient matching context. Available bytes · before {}, after {}. No budget can meet this request.</p>",
                                    deltas[0].start - bounds[0].start, bounds[0].end - deltas[0].end
                                ));
                                continue;
                            };
                            view.tree.push_str(&format!(
                                "<p>Whole-character context in bytes · before {}, after {}. Minimum budgets in bytes · left {}, right {}. Additional bytes needed · left {l}, right {r}.</p>",
                                deltas[0].start - excerpts[0].start, excerpts[0].end - deltas[0].end,
                                excerpts[0].len(), excerpts[1].len()
                            ));
                            view.show_excerpts(&deltas, &excerpts);
                        }
                    } else {
                        let splits =
                            budgeted_context(&original, &deltas, &bounds[0], [left, right]);
                        if let Some(&(before, after)) = splits.first() {
                            let outcome = if splits.len() == 1 {
                                "Unique optimum"
                            } else {
                                "Tied optima"
                            };
                            view.tree.push_str(&format!(
                                "<p>{outcome} · {} shared bytes · optimal split count {}. Best splits (before, after) {splits:?}. First split shown with full differences highlighted.</p>",
                                before + after, splits.len()
                            ));
                            let excerpts =
                                deltas.each_ref().map(|d| d.start - before..d.end + after);
                            view.show_excerpts(&deltas, &excerpts);
                        } else {
                            view.tree.push_str(&format!(
                                "<p>Insufficient budget for a pair. Additional bytes needed · left {}, right {}.</p>",
                                deltas[0].len().saturating_sub(left), deltas[1].len().saturating_sub(right)
                            ));
                        }
                    }
                } else {
                    view.tree.push_str(&format!(
                        "<p>Full differences highlighted. Shared context from {:?} ↔ {:?}, up to {limit} bytes before and after.</p>",
                        selections[0], selections[1]
                    ));
                    view.show_excerpts(&deltas, &bounds);
                }
            } else if blocks {
                view.tree.push_str(&format!(
                    "<p>Fixed selections {:?} ↔ {:?}. Select a block to copy it separately. Use --extend to grow the right selection just enough to cover all exact matches of the left.</p>",
                    selections[0], selections[1]
                ));
                if pairs.is_empty() {
                    view.tree.push_str("<p>No shared selection</p>");
                }
                let mut cursor = selections.each_ref().map(|s| s.start);
                // A final empty pair flushes trailing gaps, even with no matches.
                let end = selections.each_ref().map(|s| s.end..s.end);
                for (index, pair) in pairs.iter().chain([&end]).enumerate() {
                    for (i, side) in [(0, "Left"), (1, "Right")] {
                        let gap = cursor[i]..pair[i].start;
                        if !gap.is_empty() {
                            let text = escape(&original[gap.clone()]);
                            view.tree.push_str(&format!(
                                "<p>{side} unmatched {gap:?} <code>{text}</code></p>"
                            ));
                        }
                        cursor[i] = pair[i].end;
                    }
                    let [left, right] = pair;
                    if left.is_empty() {
                        break;
                    }
                    let l = view.source_link("left", left);
                    let r = view.source_link("right", right);
                    view.tree.push_str(&format!(
                        "<h3>Block {} ·{l} ↔{r}</h3><code style='user-select:all'>{}</code>",
                        index + 1,
                        escape(&original[left.clone()])
                    ));
                }
            } else {
                view.tree.push_str("<h3>Shared original text only</h3>");
                if pairs.is_empty() {
                    view.tree.push_str("<p>No shared selection</p>");
                }
                for [left, right] in &pairs {
                    let l = view.source_link("left", left);
                    let r = view.source_link("right", right);
                    view.tree.push_str(&format!(
                        "<p>{l} <code>{}</code> ↔{r} <code>{}</code></p>",
                        escape(&original[left.clone()]),
                        escape(&original[right.clone()])
                    ));
                }
                for (i, side, span) in [(0, "Left", &selections[0]), (1, "Right", &target)] {
                    let gaps = unmatched(&original, span, &pairs, i);
                    view.tree.push_str(&format!(
                        "<p>{side} selection {span:?} · unmatched{gaps}</p>"
                    ));
                }
            }
            view.tree
                .push_str("</div><h3>Body difference candidates</h3>");
        } else if let Some(end) = map_end {
            if a >= end || !original.is_char_boundary(end) {
                return Err("expected a nonempty original UTF-8 byte range".into());
            }
            if a < left_body.start || end > left_body.end {
                return Err("selection outside the source branch body".into());
            }
            let selection = a - left_body.start..end - left_body.start;
            for (part, label, target) in selection_correspondence(selection, &changes) {
                let source = left_body.start + part.start..left_body.start + part.end;
                let span = right_body.start + target.start..right_body.start + target.end;
                let source = view.source_link("source selection", &source);
                let target = view.source_link(label, &span);
                view.tree.push_str(&format!("<p>{source} →{target}</p>"));
            }
        } else if map {
            if !left_body.contains(&a) {
                return Err("position outside the source branch body".into());
            }
            let (label, target) = correspondence(a - left_body.start, &changes);
            let span = right_body.start + target.start..right_body.start + target.end;
            let source = view.source_link("source position", &(a..a));
            let target = view.source_link(label, &span);
            view.tree.push_str(&format!("<p>{source} →{target}</p>"));
        }
        for ((p, intro, body), delta) in [(a, left_intro, left_body), (b, right_intro, right_body)]
            .into_iter()
            .zip(deltas)
        {
            let intro_link = view.source_link("introduction", &intro);
            let body_link = view.source_link("body", &body);
            let label = if delta.is_empty() {
                "empty difference"
            } else {
                "difference"
            };
            let delta_link = view.source_link(label, &delta);
            view.tree.push_str(&format!(
                "<p>Position {p}{intro_link} <code>{}</code>{body_link}{delta_link} <code>{}</code></p>",
                escape(&original[intro]), escape(&original[delta])
            ));
        }
        if extend {
            "<h2>Minimal sibling selection extension</h2>".to_owned()
        } else if blocks {
            "<h2>Maximal common excerpt blocks</h2>".to_owned()
        } else if context.is_some() {
            "<h2>Sibling differences in context</h2>".to_owned()
        } else if common.is_some() {
            "<h2>Common source in sibling selections</h2>".to_owned()
        } else {
            "<h2>Sibling body differences</h2>".to_owned()
        }
    } else {
        view.comparison()?
    };
    println!(
        r#"<!doctype html><meta charset="utf-8"><title>Proof navigation</title>
<style>
body{{font:16px/1.6 system-ui;margin:1rem;color:#17324d}}
main{{display:grid;grid-template-columns:1fr 1fr;gap:1rem}}
section,pre{{overflow:auto;max-height:75vh;scroll-padding:1rem}}
details{{margin:.5rem 0 .5rem .6rem;padding-left:.7rem;border-left:2px solid #bdd}}
summary{{cursor:pointer;font-weight:bold}} a{{color:#066;margin-right:1em}}
li code{{white-space:pre-wrap}} body>ol>li:last-child{{background:#ffe699}}
nav ol{{margin:0 0 .5em}} nav :target>a,:target>summary,pre :target{{background:#ffe699}} pre{{padding:1em;background:#f3f6f8;white-space:pre-wrap}}
pre :target:empty{{border-left:2px solid #066}}
@media(max-width:52rem){{main{{display:block}}}}
</style><h1>Proof navigation</h1>
<p>{} · Surface syntax only · Original UTF-8 byte ranges</p>"#,
        escape(file)
    );
    print!("{navigation}");
    if let Some(s) = view.selection {
        match view.current {
            Some(start) => println!("<a href='#b{start}'>Current branch for {s:?}</a>"),
            None => println!("No branch contains {s:?}"),
        }
        if !view.path.is_empty() {
            println!("<p>Containing syntax for {s:?} {}</p>", view.path);
        }
        if view
            .introductions
            .last()
            .is_some_and(|(r, _)| r.contains(&s.start) && s.end <= r.end)
        {
            println!("<h2>Written introductions through the selection</h2><ol>");
            for (range, proof) in view.introductions {
                let start = range.start;
                let end = proof.as_ref().map_or(range.end, |p| p.start);
                let text = escape(&original[start..end]);
                print!("<li><a href='#s{range:?}'>{range:?}</a><code>{text}</code>");
                if let Some(p) = proof {
                    print!("<a href='#s{p:?}'>proof {p:?}</a>");
                }
                println!("</li>");
            }
            println!("</ol>");
        }
    }
    print!("<main><section>{}</section><pre><code>", view.tree);
    let mut cursor = 0;
    for (offset, opens, Reverse(other)) in view.jumps {
        print!("{}", escape(&original[cursor..offset]));
        if offset == other {
            print!("<span id='s{offset}..{other}'></span>");
        } else if opens {
            print!("<span id='s{offset}..{other}'>");
        } else {
            print!("</span>");
        }
        cursor = offset;
    }
    println!("{}</code></pre></main>", escape(&original[cursor..]));
    Ok(())
}
