use super::{
    SurfaceNode, SurfaceNodeId, SurfaceNodeKind, SurfaceTokenKind, SyntaxKind, contains_range,
};

pub(super) fn build_green_tree(
    nodes: &[SurfaceNode],
    root: Option<SurfaceNodeId>,
    token_nodes: &[SurfaceNodeId],
    has_expression_root: bool,
) -> rowan::GreenNode {
    let mut builder = rowan::GreenNodeBuilder::new();
    builder.start_node(rowan::SyntaxKind(SyntaxKind::Root as u16));
    if let Some(root) = root.and_then(|root| nodes.get(root.index())) {
        if let Some(unit) = single_unit(nodes, root, token_nodes, has_expression_root) {
            append_green_node(&mut builder, nodes, unit);
        } else {
            append_root_contents(&mut builder, nodes, root);
        }
    }
    builder.finish_node();
    builder.finish()
}

// Both callers have checked topology. With exactly this listing the general
// projection emits the unit at its first token (or at the empty unit itself).
pub(super) fn single_unit(
    nodes: &[SurfaceNode],
    root: &SurfaceNode,
    token_nodes: &[SurfaceNodeId],
    has_expression_root: bool,
) -> Option<SurfaceNodeId> {
    let (&unit, listed) = root.children.split_last()?;
    if has_expression_root
        || root.recovered
        || !matches!(root.kind, SurfaceNodeKind::Root)
        || listed != token_nodes
        || !matches!(nodes[unit.index()].kind, SurfaceNodeKind::CompilationUnit)
    {
        return None;
    }
    let mut expected = listed.iter();
    let mut pending = vec![unit];
    while let Some(id) = pending.pop() {
        let node = &nodes[id.index()];
        if node.recovered {
            return None;
        }
        match &node.kind {
            SurfaceNodeKind::Root | SurfaceNodeKind::ErrorRecovery(_) => return None,
            SurfaceNodeKind::CompilationUnit if id != unit => return None,
            SurfaceNodeKind::Token(token) => {
                if token.kind == SurfaceTokenKind::ErrorRecovery || expected.next() != Some(&id) {
                    return None;
                }
            }
            _ => pending.extend(node.children.iter().rev().copied()),
        }
    }
    expected.next().is_none().then_some(unit)
}

fn append_root_contents(
    builder: &mut rowan::GreenNodeBuilder<'_>,
    nodes: &[SurfaceNode],
    root: &SurfaceNode,
) {
    let structural_children = root
        .children
        .iter()
        .copied()
        .filter(|child| {
            node_kind(nodes, *child).is_some_and(|kind| {
                !matches!(
                    kind,
                    SurfaceNodeKind::Token(_) | SurfaceNodeKind::ErrorRecovery(_)
                )
            })
        })
        .collect::<Vec<_>>();
    let mut structural_tokens = Vec::new();
    let mut structural_first_tokens = Vec::with_capacity(structural_children.len());
    for structure in &structural_children {
        let tokens = collect_token_descendants(nodes, *structure);
        structural_first_tokens.push(tokens.first().copied());
        structural_tokens.extend(tokens);
    }
    let mut appended_structural = Vec::new();

    for child in root.children.iter().copied() {
        if structural_tokens.contains(&child) {
            let containing_structural = structural_first_tokens
                .iter()
                .position(|first| *first == Some(child))
                .map(|index| structural_children[index]);
            if let Some(structure) = containing_structural {
                append_green_node(builder, nodes, structure);
                appended_structural.push(structure);
            }
            continue;
        }
        if structural_children.contains(&child) {
            if !appended_structural.contains(&child) {
                append_green_node(builder, nodes, child);
                appended_structural.push(child);
            }
            continue;
        }
        append_green_node(builder, nodes, child);
    }
}

fn append_green_node(
    builder: &mut rowan::GreenNodeBuilder<'_>,
    nodes: &[SurfaceNode],
    id: SurfaceNodeId,
) {
    let Some(node) = nodes.get(id.index()) else {
        return;
    };
    builder.start_node(rowan::SyntaxKind(node.kind.syntax_kind() as u16));
    if let SurfaceNodeKind::Token(token) = &node.kind {
        builder.token(
            rowan::SyntaxKind(token.kind.syntax_kind() as u16),
            token.text.as_ref(),
        );
    }
    for child in children_to_append(nodes, node) {
        append_green_node(builder, nodes, child);
    }
    builder.finish_node();
}

fn children_to_append(nodes: &[SurfaceNode], node: &SurfaceNode) -> Vec<SurfaceNodeId> {
    if matches!(node.kind, SurfaceNodeKind::ErrorRecovery(_)) {
        node.children
            .iter()
            .copied()
            .filter(|child| {
                nodes
                    .get(child.index())
                    .is_some_and(|child| contains_range(node.range, child.range))
            })
            .collect()
    } else {
        node.children.clone()
    }
}

fn collect_token_descendants(nodes: &[SurfaceNode], id: SurfaceNodeId) -> Vec<SurfaceNodeId> {
    let Some(node) = nodes.get(id.index()) else {
        return Vec::new();
    };
    if matches!(node.kind, SurfaceNodeKind::Token(_)) {
        return vec![id];
    }
    node.children
        .iter()
        .flat_map(|child| collect_token_descendants(nodes, *child))
        .collect()
}

fn node_kind(nodes: &[SurfaceNode], id: SurfaceNodeId) -> Option<&SurfaceNodeKind> {
    nodes.get(id.index()).map(|node| &node.kind)
}
