use mizar_session::TextRange;

/// Select source trivia only at a public theorem or lemma supplied by Resolver.
/// This never constructs an Artifact attachment or a verified target.
pub(crate) fn source_lines<'a>(
    graph: &'a mizar_resolve::imports::ModuleResolver,
    module: &mizar_resolve::resolved_ast::ModuleId,
    range: TextRange,
) -> Option<&'a [mizar_lexer::CommentTrivia]> {
    let witness = graph.source_comments(module)?;
    let loaded = witness.loaded_text();
    let boundaries = witness.boundaries();
    // Frontend orders landmarks by start, then decreasing end, with parents
    // before children on ties. Equal ranges are contiguous and still ambiguous.
    let key = |r: TextRange| (r.start, std::cmp::Reverse(r.end));
    let index = boundaries.partition_point(|b| key(b.range()) < key(range));
    let item = boundaries.get(index)?;
    if item.range() != range
        || boundaries
            .get(index + 1)
            .is_some_and(|b| b.range() == range)
    {
        return None;
    }
    // An explicit visibility marker wraps the theorem's own source range.
    let mut start = range.start;
    if let Some(parent) = item.parent() {
        let wrapper = &boundaries[parent];
        let marker = boundaries[parent + 1..=index]
            .iter()
            .find(|b| b.parent() == Some(parent))?;
        if wrapper.parent().is_some()
            || wrapper.range().end != range.end
            || marker.range().start != wrapper.range().start
            || !annotation_gap(loaded, marker.range().end, start)
        {
            return None;
        }
        start = wrapper.range().start;
    }
    let comments = witness.comments();
    // A theorem or lemma can start with attached annotations inside its range.
    // Only follow direct children at the head, never annotations in the proof.
    let mut head = range.start;
    for child in &boundaries[index + 1..] {
        if child.parent() != Some(index) || child.range().start != head {
            break;
        }
        let end = child.range().end;
        head = end
            + loaded
                .get(end..range.end)?
                .find(|ch: char| !ch.is_whitespace())?;
        if !annotation_gap(loaded, end, head)
            || comments
                .binary_search_by_key(&head, |c| c.span.start)
                .is_ok()
        {
            return None;
        }
    }
    let end = comments.partition_point(|line| line.span.end <= start);
    let mut first = end;
    while first > 0 {
        let line = &comments[first - 1];
        if line.kind != mizar_lexer::CommentKind::Documentation
            || !adjacent(loaded, line.span.end, start)
        {
            break;
        }
        start = line.span.start;
        first -= 1;
    }
    // The entire trivia prefix is module-only, even across ordinary comments.
    (first < end
        && boundaries
            .iter()
            .take_while(|b| b.range().start <= start)
            .any(|b| b.range().end <= start))
    .then_some(&comments[first..end])
}

pub(super) fn adjacent(loaded: &str, start: usize, end: usize) -> bool {
    let gap = &loaded[start..end];
    gap.chars().all(|ch| matches!(ch, ' ' | '\t' | '\n'))
        && gap.bytes().filter(|&byte| byte == b'\n').count()
            + usize::from(loaded[..start].ends_with('\n'))
            == 1
}

pub(super) fn annotation_gap(loaded: &str, start: usize, end: usize) -> bool {
    loaded.get(start..end).is_some_and(|gap| {
        gap.chars().all(|ch| matches!(ch, ' ' | '\t' | '\n'))
            && gap.bytes().filter(|&byte| byte == b'\n').count()
                + usize::from(loaded[..start].ends_with('\n'))
                <= 1
    })
}
