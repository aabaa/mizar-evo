use mizar_session::SourceRange;
use mizar_syntax::{
    SurfaceAst, SurfaceNodeView, SurfaceTokenKind, SyntaxKind as K, SyntaxRecoveryKind,
};
use std::ops::Range;

pub(super) fn inspect(
    ast: &SurfaceAst,
    target: Option<&Range<usize>>,
    overlaps: impl Fn(SourceRange, &Range<usize>) -> Result<bool, String>,
    show: impl Fn(SourceRange) -> Result<String, String>,
    bytes: impl Fn(SourceRange) -> Result<Range<usize>, String>,
) -> Result<(), String> {
    let mut matches = 0;
    for declaration in ast
        .node_views()
        .filter_map(SurfaceNodeView::as_algorithm_definition)
    {
        let mut rows = Vec::new();
        let mut matched = target.is_none();
        let mut recovered = false;
        let mut has_body = false;
        let mut has_do = false;
        let mut has_terminator = false;

        // Follow child edges even beyond the last real token. A missing end
        // may sit there, and a nested statement can have its own missing end.
        let mut pending = vec![(declaration, declaration)];
        while let Some((parent, node)) = pending.pop() {
            for &id in node.children().iter().rev() {
                pending.push((node, ast.node_view(id).ok_or("missing AST child")?));
            }
            let direct = parent.id() == declaration.id();
            let role = if node.id() == declaration.id() {
                "algorithm_definition"
            } else if let Some(kind) = node.as_recovery() {
                recovered = true;
                match kind {
                    SyntaxRecoveryKind::MissingTypeExpression if direct => "result unavailable",
                    SyntaxRecoveryKind::MissingTerm
                        if parent.as_algorithm_parameters().is_some() =>
                    {
                        "  parameter unavailable"
                    }
                    SyntaxRecoveryKind::MissingEnd if parent.as_algorithm_body().is_some() => {
                        "  end unavailable"
                    }
                    _ => "  recovery",
                }
            } else if direct {
                if node.as_algorithm_parameters().is_some() {
                    "parameters"
                } else if node.as_algorithm_termination_clause().is_some() {
                    "termination_clause"
                } else if node.as_type_expression().is_some() {
                    "result"
                } else if node.as_algorithm_requires_clause().is_some() {
                    "requires"
                } else if node.as_algorithm_ensures_clause().is_some() {
                    "ensures"
                } else if node.as_algorithm_decreasing_clause().is_some() {
                    "decreasing"
                } else if node.as_algorithm_body().is_some() {
                    has_body = true;
                    "body"
                } else if node.as_template_loci().is_some() {
                    "template parameters"
                } else if let Some(token) = node.as_token() {
                    match token.text.as_ref() {
                        "->" => "result arrow",
                        ";" => {
                            has_terminator = true;
                            "terminator"
                        }
                        _ if token.kind == SurfaceTokenKind::Identifier => "header identifier",
                        _ => "header",
                    }
                } else {
                    continue;
                }
            } else if parent.as_algorithm_parameters().is_some()
                && node
                    .as_token()
                    .is_some_and(|t| t.kind == SurfaceTokenKind::Identifier)
            {
                "  parameter"
            } else if parent.as_algorithm_body().is_some() {
                if let Some(list) = node.as_algorithm_statement_list() {
                    if list.children().is_empty() {
                        "  statements (empty)"
                    } else {
                        "  statements"
                    }
                } else if node.as_token().is_some_and(|t| t.text.as_ref() == "do") {
                    has_do = true;
                    "  do"
                } else if node.as_token().is_some_and(|t| t.text.as_ref() == "end") {
                    "  end"
                } else {
                    continue;
                }
            } else {
                continue;
            };
            let hit = match target {
                Some(span) => overlaps(node.range(), span)?,
                None => false,
            };
            matched |= hit;
            rows.push((node, role, hit));
        }

        if !matched {
            continue;
        }
        matches += 1;
        for (node, role, hit) in rows {
            let mark = if hit { '*' } else { ' ' };
            let indent = if node.id() == declaration.id() {
                ""
            } else {
                "  "
            };
            let span = show(node.range())?;
            if let Some(kind) = node.as_recovery() {
                println!("{indent}{mark} {role} {kind:?} {span}");
            } else {
                println!("{indent}{mark} {role} {span}");
            }
        }
        if !has_body {
            if recovered {
                println!("    body unavailable (recovered header)");
            } else {
                println!("    body omitted");
            }
        } else if !has_do {
            println!("    do unavailable");
        }
        if !has_terminator {
            println!("    terminator unavailable");
        }
        if !has_do || !has_terminator {
            continue;
        }

        println!("    syntax only (source order, no CFG or reachability)");
        let mut labels = Vec::new();
        let mut pending = vec![(declaration, 0, "", None::<(SurfaceNodeView, usize)>)];
        while let Some((node, depth, role, position)) = pending.pop() {
            labels.truncate(depth);
            let kind = node.syntax_kind();
            let label = format!("{role}{kind:?} {:?}", bytes(node.range())?);
            let indent = "  ".repeat(depth + 2);
            // An open block supplies no reliable list boundary. In particular,
            // never extend it to the next sibling or search for another end.
            if missing_end(node) {
                println!("{indent}  {role}{kind:?} unavailable (missing end)");
                continue;
            }
            let hit = match target {
                Some(span) => overlaps(node.range(), span)?,
                None => false,
            };
            let mark = if hit { '*' } else { ' ' };
            println!("{indent}{mark} {label}");
            if hit
                && let Some((list, slot)) = position
                && matches!(
                    kind,
                    K::BreakStatement
                        | K::ContinueStatement
                        | K::ReturnStatement
                        | K::FailStatement
                )
            {
                println!("{indent}    parents {}", labels.join(" > "));
                let children = list.children();
                for (side, id) in [
                    ("previous", children[..slot].last()),
                    ("next", children.get(slot + 1)),
                ] {
                    let Some(&id) = id else {
                        println!("{indent}    {side} none");
                        continue;
                    };
                    let sibling = ast.node_view(id).ok_or("missing AST sibling")?;
                    if sibling.is_recovered()
                        || sibling.as_token().is_some()
                        || missing_end(sibling)
                    {
                        println!("{indent}    {side} unavailable");
                    } else {
                        println!(
                            "{indent}    {side} {:?} {}",
                            sibling.syntax_kind(),
                            show(sibling.range())?
                        );
                    }
                }
            }
            labels.push(label);
            for (i, &id) in node.children().iter().enumerate().rev() {
                let child = ast.node_view(id).ok_or("missing AST child")?;
                let role = match (kind, child.syntax_kind()) {
                    (K::IfStatement, K::AlgorithmStatementList) => {
                        if node
                            .child_views()
                            .take(i)
                            .any(|c| c.as_algorithm_statement_list().is_some())
                        {
                            "else "
                        } else {
                            "then "
                        }
                    }
                    (K::IfStatement, K::IfStatement) => "else ",
                    (K::MatchStatement, K::MatchEnding) => "otherwise ",
                    (K::AlgorithmDefinition, K::AlgorithmBody)
                    | (K::MatchStatement, K::MatchCase)
                    | (_, K::AlgorithmStatementList) => "",
                    (K::AlgorithmStatementList | K::AnnotatedAlgorithmStatement, _)
                        if child.as_token().is_none()
                            && child.as_annotation().is_none()
                            && !child.is_recovered() =>
                    {
                        ""
                    }
                    _ => continue,
                };
                // Keep a wrapped jump's slot in its immediate statement list.
                let slot = match kind {
                    K::AlgorithmStatementList => Some((node, i)),
                    K::AnnotatedAlgorithmStatement => position,
                    _ => None,
                };
                pending.push((child, depth + 1, role, slot));
            }
        }
    }
    println!("matching algorithms {matches}");
    Ok(())
}

fn missing_end(node: SurfaceNodeView<'_>) -> bool {
    node.child_views()
        .any(|c| c.as_recovery() == Some(SyntaxRecoveryKind::MissingEnd))
}
