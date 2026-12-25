use super::common::*;
use crate::{
    BindingShapeKind, LexicalBlockRange, LexicalScopeFrame, LexicalStatementKind,
    LexicalStatementRange,
};

#[test]
fn scope_skeleton_handles_empty_stream() {
    let raw = scan_raw("").expect("empty input should raw scan");
    let skeleton = build_scope_skeleton(&raw);

    assert!(skeleton.frames.is_empty());
    assert!(skeleton.diagnostics.is_empty());
}

#[test]
fn scope_skeleton_records_simple_and_comma_separated_let_binders() {
    let source = "let x, y be set;";
    let raw = scan_raw(source).expect("source should raw scan");
    let skeleton = build_scope_skeleton(&raw);

    assert_eq!(skeleton.frames.len(), 1);
    assert_eq!(skeleton.frames[0].range, SourceSpan { start: 0, end: 16 });
    assert_eq!(
        skeleton.frames[0]
            .bindings
            .iter()
            .map(|binding| binding.spelling.as_str())
            .collect::<Vec<_>>(),
        vec!["x", "y"]
    );
    assert!(skeleton.binding_overrides_symbol("x", 6));
    assert!(skeleton.binding_overrides_symbol("y", 9));
    assert!(!skeleton.binding_overrides_symbol("x", 4));
    assert!(!skeleton.binding_overrides_symbol("z", 6));
    assert!(skeleton.diagnostics.is_empty());
}

#[test]
fn scope_skeleton_records_supported_for_reserve_and_given_binders() {
    let source = "reserve A, B for set;\ngiven c being object;";
    let raw = scan_raw(source).expect("source should raw scan");
    let skeleton = build_scope_skeleton(&raw);

    assert_eq!(skeleton.frames.len(), 2);
    assert_eq!(
        skeleton.frames[0]
            .bindings
            .iter()
            .map(|binding| binding.spelling.as_str())
            .collect::<Vec<_>>(),
        vec!["A", "B"]
    );
    assert_eq!(
        skeleton.frames[1]
            .bindings
            .iter()
            .map(|binding| binding.spelling.as_str())
            .collect::<Vec<_>>(),
        vec!["c"]
    );
    assert!(skeleton.binding_overrides_symbol("A", source.len() - 1));
    assert!(skeleton.binding_overrides_symbol("c", source.len() - 1));
    assert!(skeleton.diagnostics.is_empty());
}

#[test]
fn scope_skeleton_records_consider_and_reconsider_item_lists() {
    let source = "\
proof
consider x, y being set such that thesis by A;
reconsider br = [a, b], setterm = {c, d}, u, v = f(a, b), z as set by A;
end;";
    let raw = scan_raw(source).expect("source should raw scan");
    let skeleton = build_scope_skeleton(&raw);

    assert_eq!(skeleton.frames.len(), 1);
    assert_eq!(
        skeleton.frames[0]
            .bindings
            .iter()
            .map(|binding| (binding.spelling.as_str(), binding.kind))
            .collect::<Vec<_>>(),
        vec![
            ("x", BindingShapeKind::Consider),
            ("y", BindingShapeKind::Consider),
            ("br", BindingShapeKind::Reconsider),
            ("setterm", BindingShapeKind::Reconsider),
            ("v", BindingShapeKind::Reconsider),
        ]
    );
    assert!(skeleton.binding_overrides_symbol("x", nth_index(source, "reconsider", 0)));
    assert!(!skeleton.binding_overrides_symbol("u", nth_index(source, "set by A", 0)));
    assert!(!skeleton.binding_overrides_symbol("z", nth_index(source, "set by A", 0)));
    assert!(skeleton.diagnostics.is_empty());
}

#[test]
fn scope_skeleton_reconsider_bare_items_keep_statement_without_introducing_names() {
    let source = "reconsider u, z as set;";
    let skeleton = build_scope_skeleton(&scan_raw(source).unwrap());

    assert!(skeleton.frames.is_empty());
    assert!(skeleton.diagnostics.is_empty());
    assert_eq!(
        skeleton.statements,
        vec![LexicalStatementRange {
            kind: LexicalStatementKind::Binder,
            range: SourceSpan {
                start: 0,
                end: source.len()
            },
        }]
    );
    assert!(!skeleton.binding_overrides_symbol("u", source.len() - 1));
    assert!(!skeleton.binding_overrides_symbol("z", source.len() - 1));
}

#[test]
fn scope_skeleton_reconsider_repeated_bare_items_preserve_original_let() {
    let source =
        "proof\nlet x be set;\nreconsider x as object;\nreconsider x, y = f(x, x) as set;\nend;";
    let skeleton = build_scope_skeleton(&scan_raw(source).unwrap());

    assert!(
        skeleton.diagnostics.is_empty(),
        "{:?}",
        skeleton.diagnostics
    );
    assert_eq!(skeleton.frames.len(), 1);
    assert_eq!(
        skeleton.frames[0]
            .bindings
            .iter()
            .map(|binding| (
                binding.spelling.as_str(),
                binding.kind,
                binding.introduced_at
            ))
            .collect::<Vec<_>>(),
        vec![
            (
                "x",
                BindingShapeKind::Let,
                SourceSpan {
                    start: nth_index(source, "x be", 0),
                    end: nth_index(source, "x be", 0) + 1,
                }
            ),
            (
                "y",
                BindingShapeKind::Reconsider,
                SourceSpan {
                    start: nth_index(source, "y =", 0),
                    end: nth_index(source, "y =", 0) + 1,
                }
            ),
        ]
    );
    assert!(skeleton.binding_overrides_symbol("x", nth_index(source, "end;", 0)));
}

#[test]
fn scope_skeleton_reconsider_bare_items_preserve_true_duplicate_and_malformed_controls() {
    let source =
        "proof\nreconsider x = y as set;\nreconsider x as object;\nreconsider x = z as set;\nend;";
    let skeleton = build_scope_skeleton(&scan_raw(source).unwrap());
    assert_eq!(skeleton.frames[0].bindings.len(), 1);
    assert_eq!(
        skeleton.frames[0].bindings[0].kind,
        BindingShapeKind::Reconsider
    );
    assert_eq!(
        skeleton.frames[0].bindings[0].introduced_at.start,
        nth_index(source, "x = y", 0)
    );
    assert_eq!(skeleton.diagnostics.len(), 1);
    assert_eq!(
        skeleton.diagnostics[0].code,
        ScopeSkeletonDiagnosticCode::DuplicateBindingName
    );
    assert_eq!(
        skeleton.diagnostics[0].span,
        SourceSpan {
            start: nth_index(source, "x = z", 0),
            end: nth_index(source, "x = z", 0) + 1,
        }
    );

    for (source, malformed) in [
        ("reconsider , as set;", true),
        ("reconsider , u as set;", false),
    ] {
        let skeleton = build_scope_skeleton(&scan_raw(source).unwrap());
        assert_eq!(skeleton.diagnostics.len(), usize::from(malformed));
        if malformed {
            assert_eq!(
                skeleton.diagnostics[0].code,
                ScopeSkeletonDiagnosticCode::MalformedBinderList
            );
        }
    }
}

#[test]
fn scope_skeleton_ignores_set_type_words_inside_set_comprehensions() {
    let source = "\
theorem T: { x where x is set : thesis } = y;
set s = y;
theorem U: IsSmall({ x where x is set);";
    let raw = scan_raw(source).expect("source should raw scan");
    let skeleton = build_scope_skeleton(&raw);

    assert!(skeleton.diagnostics.is_empty());
    assert!(
        skeleton
            .frames
            .iter()
            .any(|frame| { frame.bindings.iter().any(|binding| binding.spelling == "s") })
    );
}

#[test]
fn scope_skeleton_limits_for_and_given_binders_to_statement_ranges() {
    let source = "for x holds thesis;\nx;\ngiven y being object;\ny;";
    let raw = scan_raw(source).expect("source should raw scan");
    let skeleton = build_scope_skeleton(&raw);

    assert_eq!(skeleton.frames.len(), 2);
    assert!(skeleton.binding_overrides_symbol("x", 6));
    assert!(!skeleton.binding_overrides_symbol("x", 21));
    assert!(skeleton.binding_overrides_symbol("y", 41));
    assert!(!skeleton.binding_overrides_symbol("y", source.len() - 1));
}

#[test]
fn scope_skeleton_separates_let_reserve_and_statement_lifetimes() {
    let source = "\
reserve R for set;
definition
let x be set;
now
let y be set;
for z holds y = z;
y;
end;
y;
end;
x;
R;";
    let raw = scan_raw(source).expect("source should raw scan");
    let skeleton = build_scope_skeleton(&raw);

    let r_declaration = nth_index(source, "R", 0);
    let r_after_definition = nth_index(source, "R", 1);
    let x_inside_definition = nth_index(source, "x", 0) + 1;
    let x_after_definition = nth_index(source, "x", 1);
    let y_inside_now = nth_index(source, "y", 1);
    let y_after_now = nth_index(source, "y", 3);
    let z_inside_for = nth_index(source, "z", 1);
    let y_before_for = nth_index(source, "y", 0);

    assert!(!skeleton.binding_overrides_symbol("R", r_declaration));
    assert!(skeleton.binding_overrides_symbol("R", r_after_definition));
    assert!(skeleton.binding_overrides_symbol("x", x_inside_definition));
    assert!(!skeleton.binding_overrides_symbol("x", x_after_definition));
    assert!(skeleton.binding_overrides_symbol("y", y_inside_now));
    assert!(!skeleton.binding_overrides_symbol("y", y_after_now));
    assert!(skeleton.binding_overrides_symbol("z", z_inside_for));
    assert!(!skeleton.binding_overrides_symbol("z", y_before_for));
    assert!(skeleton.diagnostics.is_empty());
}

#[test]
fn scope_skeleton_records_registration_blocks_without_binding_target_for_types() {
    let source = "\
registration
let x be set;
cluster C: empty -> empty for set;
coherence
proof
  thus thesis;
end;
cluster D: empty -> empty for T;
coherence by Ref;
reduce R: x to x;
reducibility by Ref;
T;
end;
x;";
    let raw = scan_raw(source).expect("source should raw scan");
    let skeleton = build_scope_skeleton(&raw);

    assert_eq!(
        skeleton
            .blocks
            .iter()
            .map(|block| block.kind)
            .collect::<Vec<_>>(),
        vec![LexicalBlockKind::Registration, LexicalBlockKind::Proof]
    );
    assert!(skeleton.binding_overrides_symbol("x", nth_index(source, "x to x", 0)));
    assert!(!skeleton.binding_overrides_symbol("x", source.len() - 1));
    assert!(!skeleton.binding_overrides_symbol("set", nth_index(source, "coherence", 0)));
    assert!(!skeleton.binding_overrides_symbol("T", nth_index(source, "T;\nend", 0)));
    assert!(skeleton.diagnostics.is_empty());
}

#[test]
fn scope_skeleton_under_approximates_block_local_reserve() {
    let source = "definition\nreserve R for set;\nR;\nend;\nR;";
    let raw = scan_raw(source).expect("source should raw scan");
    let skeleton = build_scope_skeleton(&raw);

    assert!(!skeleton.binding_overrides_symbol("R", nth_index(source, "R", 1)));
    assert!(!skeleton.binding_overrides_symbol("R", nth_index(source, "R", 2)));
    assert_eq!(
        skeleton
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.code)
            .collect::<Vec<_>>(),
        vec![ScopeSkeletonDiagnosticCode::UnsupportedBinderShape]
    );
}

#[test]
fn scope_skeleton_pairs_nested_block_ranges() {
    let source = "definition\nlet x be set;\nproof\nnow\nlet y be set;\nend;\nend;\nend;";
    let raw = scan_raw(source).expect("source should raw scan");
    let skeleton = build_scope_skeleton(&raw);

    assert_eq!(skeleton.frames.len(), 3);
    assert_eq!(
        skeleton
            .frames
            .iter()
            .map(|frame| frame.range)
            .collect::<Vec<_>>(),
        vec![
            SourceSpan { start: 0, end: 62 },
            SourceSpan { start: 25, end: 57 },
            SourceSpan { start: 31, end: 52 },
        ]
    );
    assert!(skeleton.binding_overrides_symbol("x", 25));
    assert!(skeleton.binding_overrides_symbol("x", 61));
    assert!(skeleton.binding_overrides_symbol("y", 51));
    assert!(!skeleton.binding_overrides_symbol("y", 52));
    assert!(skeleton.diagnostics.is_empty());
}

#[test]
fn scope_skeleton_records_proof_case_suppose_and_algorithm_shapes() {
    let source = "\
definition
proof
given g being object;
consider c being object such that c = c;
set s = c;
reconsider rc = c as object;
take tk = c;
deffunc F(object) = c;
defpred P[object] means c = c;
case
let k be set;
end;
suppose c = c;
let sp be set;
end;
end;
end;
algorithm f()
do
var a, b = (c, d);
const n = 1;
ghost var gv;
ghost const gc = 2;
ghost gv := gc;
case Choice do
var branch;
end;
match Choice do
case Pattern do
var matched;
end;
otherwise
var fallback;
end;
end;
for i = 0 to 2 do
var inner;
end;
for item in Items processed Seen do
var consumed;
end;
end;";
    let raw = scan_raw(source).expect("source should raw scan");
    let skeleton = build_scope_skeleton(&raw);

    assert_eq!(
        skeleton
            .blocks
            .iter()
            .map(|block| block.kind)
            .collect::<Vec<_>>(),
        vec![
            LexicalBlockKind::Definition,
            LexicalBlockKind::Proof,
            LexicalBlockKind::Case,
            LexicalBlockKind::Suppose,
            LexicalBlockKind::Algorithm,
            LexicalBlockKind::Do,
            LexicalBlockKind::Do,
            LexicalBlockKind::Do,
            LexicalBlockKind::Do,
            LexicalBlockKind::Do,
            LexicalBlockKind::Do,
        ]
    );
    assert!(skeleton.binding_overrides_symbol("g", nth_index(source, "object", 0)));
    assert!(!skeleton.binding_overrides_symbol("g", nth_index(source, "consider", 0)));
    assert!(skeleton.binding_overrides_symbol("c", nth_index(source, "deffunc", 0)));
    assert!(skeleton.binding_overrides_symbol("F", nth_index(source, "defpred", 0)));
    assert!(skeleton.binding_overrides_symbol("a", nth_index(source, "const", 0)));
    assert!(skeleton.binding_overrides_symbol("gv", nth_index(source, "for i", 0)));
    assert!(
        skeleton.binding_overrides_symbol("branch", nth_index(source, "end;\nmatch Choice", 0))
    );
    assert!(!skeleton.binding_overrides_symbol("branch", nth_index(source, "match Choice", 0)));
    assert!(skeleton.binding_overrides_symbol("matched", nth_index(source, "end;\notherwise", 0)));
    assert!(!skeleton.binding_overrides_symbol("matched", nth_index(source, "otherwise", 0)));
    assert!(
        skeleton.binding_overrides_symbol("fallback", nth_index(source, "end;\nend;\nfor i", 0))
    );
    assert!(!skeleton.binding_overrides_symbol("fallback", nth_index(source, "for i", 0)));
    assert!(skeleton.binding_overrides_symbol("i", nth_index(source, "inner", 0)));
    assert!(!skeleton.binding_overrides_symbol("i", nth_index(source, "for item", 0)));
    assert!(skeleton.binding_overrides_symbol("Seen", nth_index(source, "consumed", 0)));
    assert!(!skeleton.binding_overrides_symbol("Seen", source.len()));
    assert!(skeleton.diagnostics.is_empty());
}

#[test]
fn scope_skeleton_bare_algorithm_end_closes_inner_scope() {
    for source in [
        "definition algorithm end",
        "definition algorithm end;",
        "definition\nalgorithm\nend",
        "definition\nalgorithm\nend;",
    ] {
        let raw = scan_raw(source).expect("source should raw scan");
        let skeleton = build_scope_skeleton(&raw);

        assert_eq!(
            skeleton.blocks,
            vec![
                LexicalBlockRange {
                    kind: LexicalBlockKind::Definition,
                    range: SourceSpan {
                        start: 0,
                        end: source.len(),
                    },
                },
                LexicalBlockRange {
                    kind: LexicalBlockKind::Algorithm,
                    range: SourceSpan {
                        start: nth_index(source, "algorithm", 0),
                        end: nth_index(source, "end", 0) + 3,
                    },
                },
            ],
            "{source}"
        );
        assert_eq!(skeleton.frames.len(), 2);
        for (frame, block) in skeleton.frames.iter().zip(&skeleton.blocks) {
            assert_eq!(frame.range, block.range);
        }
        assert_eq!(skeleton.diagnostics.len(), 1, "{source}");
        assert_eq!(
            skeleton.diagnostics[0].code,
            ScopeSkeletonDiagnosticCode::MissingEnd
        );
        assert_eq!(
            skeleton.diagnostics[0].span,
            SourceSpan { start: 0, end: 0 }
        );
    }
}

#[test]
fn ac2_r1_algorithm_sibling_scope() {
    for (source, broken) in [
        (
            "definition let a be set; algorithm f(a) -> set do var z := a; return a; algorithm h(a) -> set; end;",
            true,
        ),
        (
            "definition let a be set; algorithm f(a) -> set do var z := a; return a; end; algorithm h(a) -> set; end;",
            false,
        ),
    ] {
        let skeleton = build_scope_skeleton(&scan_raw(source).unwrap());
        let sibling = nth_index(source, "algorithm h", 0);
        let first_end = if broken {
            sibling
        } else {
            nth_index(source, "end;", 0) + 3
        };
        let sibling_end = sibling + source[sibling..].find(';').unwrap() + 1;

        assert!(skeleton.binding_overrides_symbol("z", nth_index(source, "return a", 0)));
        assert!(!skeleton.binding_overrides_symbol("z", sibling));
        assert!(!skeleton.binding_overrides_symbol("z", nth_index(source, "h(a)", 0) + 2));
        assert!(skeleton.binding_overrides_symbol("a", nth_index(source, "h(a)", 0) + 2));
        assert_eq!(
            skeleton.blocks,
            vec![
                LexicalBlockRange {
                    kind: LexicalBlockKind::Definition,
                    range: SourceSpan {
                        start: 0,
                        end: source.len() - 1
                    },
                },
                LexicalBlockRange {
                    kind: LexicalBlockKind::Algorithm,
                    range: SourceSpan {
                        start: nth_index(source, "algorithm f", 0),
                        end: first_end,
                    },
                },
                LexicalBlockRange {
                    kind: LexicalBlockKind::Algorithm,
                    range: SourceSpan {
                        start: sibling,
                        end: sibling_end
                    },
                },
            ]
        );
        assert_eq!(skeleton.frames.len(), 3);
        for (frame, block) in skeleton.frames.iter().zip(&skeleton.blocks) {
            assert_eq!(frame.range, block.range);
        }
        if broken {
            assert_eq!(skeleton.diagnostics.len(), 1);
            assert_eq!(
                skeleton.diagnostics[0].code,
                ScopeSkeletonDiagnosticCode::MissingEnd
            );
            assert_eq!(
                skeleton.diagnostics[0].span,
                SourceSpan {
                    start: sibling,
                    end: sibling
                }
            );
        } else {
            assert!(
                skeleton.diagnostics.is_empty(),
                "{:?}",
                skeleton.diagnostics
            );
        }
    }
}

#[test]
fn scope_skeleton_pairs_shared_end_else_if_chain_without_binding_leaks() {
    let source = "\
algorithm choose(n: set) -> set
do
if n = 0 do
var first := n;
return first;
else if n = 1 do
var second := n;
return second;
else if n = 2 do
var third := n;
return third;
else
var last := n;
return last;
end;
return n;
end;";
    let skeleton = build_scope_skeleton(&scan_raw(source).unwrap());

    assert!(
        skeleton.diagnostics.is_empty(),
        "{:?}",
        skeleton.diagnostics
    );
    assert_eq!(skeleton.blocks.len(), 5);
    for (name, use_text, boundary) in [
        ("first", "return first", "else if n = 1"),
        ("second", "return second", "else if n = 2"),
        ("third", "return third", "else\n"),
        ("last", "return last", "return n"),
    ] {
        assert!(skeleton.binding_overrides_symbol(name, nth_index(source, use_text, 0)));
        assert!(!skeleton.binding_overrides_symbol(name, nth_index(source, boundary, 0)));
    }
    for name in ["first", "second", "third"] {
        assert!(!skeleton.binding_overrides_symbol(name, nth_index(source, "return n", 0)));
    }
    assert_eq!(skeleton.blocks[0].range.end, source.len() - 1);
}

#[test]
fn scope_skeleton_keeps_independent_nested_if_and_while_end_scopes() {
    let source = "\
algorithm choose(n: set) -> set
do
if n = 0 do
if n = 1 do
var nested := n;
return nested;
end;
while n = 2 do
var loop_local := n;
end;
var outer := n;
return outer;
else if n = 3 do
return n;
end;
return n;
end;";
    let skeleton = build_scope_skeleton(&scan_raw(source).unwrap());

    assert!(
        skeleton.diagnostics.is_empty(),
        "{:?}",
        skeleton.diagnostics
    );
    assert_eq!(skeleton.blocks.len(), 5);
    assert!(skeleton.binding_overrides_symbol("nested", nth_index(source, "return nested", 0)));
    assert!(!skeleton.binding_overrides_symbol("nested", nth_index(source, "while", 0)));
    assert!(skeleton.binding_overrides_symbol("loop_local", nth_index(source, "end;", 1)));
    assert!(!skeleton.binding_overrides_symbol("loop_local", nth_index(source, "var outer", 0)));
    assert!(skeleton.binding_overrides_symbol("outer", nth_index(source, "return outer", 0)));
    assert!(!skeleton.binding_overrides_symbol("outer", nth_index(source, "else if", 0)));
    assert_eq!(skeleton.blocks[0].range.end, source.len() - 1);
}

#[test]
fn scope_skeleton_reports_one_missing_end_for_shared_end_else_if_chain() {
    let source = "algorithm choose()\ndo\nif x = 0 do\nreturn x;\nelse if x = 1 do\nreturn x;";
    let raw = scan_raw(source).unwrap();
    let skeleton = build_scope_skeleton(&raw);

    assert_eq!(skeleton, build_scope_skeleton(&raw));
    assert_eq!(
        skeleton
            .diagnostics
            .iter()
            .map(|diagnostic| (diagnostic.code, diagnostic.span.start))
            .collect::<Vec<_>>(),
        vec![
            (ScopeSkeletonDiagnosticCode::MissingEnd, 0),
            (
                ScopeSkeletonDiagnosticCode::MissingEnd,
                nth_index(source, "do", 2)
            ),
        ]
    );
}

#[test]
fn scope_skeleton_distinguishes_unnamed_and_named_take_shapes() {
    const NUMERAL_SOURCE: &str = "proof\ntake 101;\nend;\n";
    let raw = scan_raw(NUMERAL_SOURCE).expect("unnamed numeral witness should raw scan");
    let numeral = build_scope_skeleton(&raw);

    assert_eq!(
        numeral.blocks,
        vec![LexicalBlockRange {
            kind: LexicalBlockKind::Proof,
            range: SourceSpan { start: 0, end: 19 },
        }]
    );
    assert_eq!(
        numeral.frames,
        vec![LexicalScopeFrame {
            range: SourceSpan { start: 0, end: 19 },
            bindings: Vec::new(),
        }]
    );
    assert!(numeral.statements.is_empty());
    assert!(numeral.diagnostics.is_empty());

    let identifier_source = "proof\ntake x;\nend;\n";
    let raw = scan_raw(identifier_source).expect("unnamed identifier witness should raw scan");
    let identifier = build_scope_skeleton(&raw);

    assert_eq!(identifier.blocks.len(), 1);
    assert_eq!(identifier.frames.len(), 1);
    assert!(identifier.frames[0].bindings.is_empty());
    assert!(identifier.statements.is_empty());
    assert!(identifier.diagnostics.is_empty());
    assert!(!identifier.binding_overrides_symbol("x", nth_index(identifier_source, "end", 0)));

    let named_source = "proof\ntake k = 101;\nend;\n";
    let raw = scan_raw(named_source).expect("named witness should raw scan");
    let named = build_scope_skeleton(&raw);

    assert_eq!(named.blocks.len(), 1);
    assert_eq!(named.frames.len(), 1);
    assert_eq!(
        named.frames[0]
            .bindings
            .iter()
            .map(|binding| (binding.spelling.as_str(), binding.kind))
            .collect::<Vec<_>>(),
        vec![("k", BindingShapeKind::Take)]
    );
    assert_eq!(
        named.statements,
        vec![LexicalStatementRange {
            kind: LexicalStatementKind::Binder,
            range: SourceSpan {
                start: nth_index(named_source, "take", 0),
                end: nth_index(named_source, ";", 0) + 1,
            },
        }]
    );
    assert!(named.binding_overrides_symbol("k", nth_index(named_source, "end", 0)));
    assert!(named.diagnostics.is_empty());

    let malformed_source = "proof\ntake;\ntake = 101;\nend;\n";
    let raw = scan_raw(malformed_source).expect("malformed witnesses should raw scan");
    let malformed = build_scope_skeleton(&raw);

    assert_eq!(malformed.blocks.len(), 1);
    assert_eq!(malformed.frames.len(), 1);
    assert!(malformed.frames[0].bindings.is_empty());
    assert!(malformed.statements.is_empty());
    assert_eq!(
        malformed
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.code)
            .collect::<Vec<_>>(),
        vec![
            ScopeSkeletonDiagnosticCode::UnsupportedBinderShape,
            ScopeSkeletonDiagnosticCode::UnsupportedBinderShape,
        ]
    );
}

#[test]
fn scope_skeleton_does_not_open_definition_side_otherwise_blocks() {
    let source = "\
definition
case
let branch be set;
end;
otherwise
let fallback be set;
end;";
    let raw = scan_raw(source).expect("source should raw scan");
    let skeleton = build_scope_skeleton(&raw);

    assert!(
        !skeleton
            .blocks
            .iter()
            .any(|block| block.kind == LexicalBlockKind::Do),
        "definition-side `otherwise` must not open a conservative Do block"
    );
    assert!(skeleton.binding_overrides_symbol("branch", nth_index(source, "end;", 0)));
    assert!(!skeleton.binding_overrides_symbol("branch", nth_index(source, "otherwise", 0)));
    assert!(skeleton.binding_overrides_symbol("fallback", nth_index(source, "end;", 1)));
    assert!(skeleton.diagnostics.is_empty());
}

#[test]
fn scope_skeleton_under_approximates_malformed_binders() {
    let raw = scan_raw("let , x be set;\nfor + y holds thesis;").expect("source should scan");
    let skeleton = build_scope_skeleton(&raw);

    assert!(skeleton.frames.is_empty());
    assert_eq!(
        skeleton
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.code)
            .collect::<Vec<_>>(),
        vec![
            ScopeSkeletonDiagnosticCode::MalformedBinderList,
            ScopeSkeletonDiagnosticCode::UnsupportedBinderShape,
        ]
    );
}

#[test]
fn scope_skeleton_reports_recoverable_block_diagnostics_deterministically() {
    let raw = scan_raw("end;\ndefinition\nlet x be set;").expect("source should scan");
    let first = build_scope_skeleton(&raw);
    let second = build_scope_skeleton(&raw);

    assert_eq!(first, second);
    assert_eq!(
        first
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.code)
            .collect::<Vec<_>>(),
        vec![
            ScopeSkeletonDiagnosticCode::UnmatchedEnd,
            ScopeSkeletonDiagnosticCode::MissingEnd,
        ]
    );
    assert!(first.binding_overrides_symbol("x", 27));
}

#[test]
fn scope_skeleton_quantified_algorithm_upstream_has_balanced_blocks() {
    let source = include_str!(
        "../../../../tests/miz/pass/parser/pass_parser_quantified_algorithm_contract_001.miz"
    );
    let preprocessed = preprocess_source_for_lexing(source);
    assert!(preprocessed.diagnostics.is_empty());
    let source = preprocessed.lexical_text.as_str();
    let skeleton = build_scope_skeleton(&scan_raw(source).unwrap());

    assert!(
        skeleton.diagnostics.is_empty(),
        "{:?}",
        skeleton.diagnostics
    );
    assert_eq!(
        skeleton
            .blocks
            .iter()
            .map(|block| block.kind)
            .collect::<Vec<_>>(),
        vec![LexicalBlockKind::Definition, LexicalBlockKind::Algorithm]
    );
    assert_eq!(
        skeleton.blocks[0].range.end,
        source.rfind("end;").unwrap() + 3
    );
    assert_eq!(
        skeleton.blocks[1].range.end,
        nth_index(source, "end;", 0) + 3
    );
    assert!(skeleton.binding_overrides_symbol("x", nth_index(source, "not x", 0)));
    assert!(!skeleton.binding_overrides_symbol("x", nth_index(source, "do", 0)));
}

#[test]
fn scope_skeleton_quantified_algorithm_contracts_stop_at_next_clause() {
    let source = include_str!(
        "../../../../tests/miz/pass/parser/pass_parser_quantified_algorithm_scopes_001.miz"
    );
    let preprocessed = preprocess_source_for_lexing(source);
    assert!(preprocessed.diagnostics.is_empty());
    let source = preprocessed.lexical_text.as_str();
    let skeleton = build_scope_skeleton(&scan_raw(source).unwrap());

    assert!(
        skeleton.diagnostics.is_empty(),
        "{:?}",
        skeleton.diagnostics
    );
    for (name, kind, use_text, boundary) in [
        (
            "required",
            BindingShapeKind::For,
            "witness = required",
            "ensures",
        ),
        (
            "witness",
            BindingShapeKind::Ex,
            "witness = required",
            "ensures",
        ),
        (
            "assured",
            BindingShapeKind::Ex,
            "nested = assured",
            "decreasing",
        ),
        (
            "nested",
            BindingShapeKind::For,
            "nested = assured",
            "decreasing",
        ),
    ] {
        assert!(
            skeleton
                .frames
                .iter()
                .flat_map(|frame| &frame.bindings)
                .any(|binding| binding.spelling == name && binding.kind == kind)
        );
        assert!(
            skeleton.binding_overrides_symbol(name, nth_index(source, use_text, 0)),
            "{name}"
        );
        assert!(
            !skeleton.binding_overrides_symbol(name, nth_index(source, boundary, 0)),
            "{name}"
        );
        assert!(
            !skeleton.binding_overrides_symbol(name, nth_index(source, "do", 0)),
            "{name}"
        );
    }
    assert!(
        skeleton.binding_overrides_symbol("required", nth_index(source, "required = required", 0))
    );
    assert!(
        !skeleton.binding_overrides_symbol("witness", nth_index(source, "required = required", 0))
    );
}

#[test]
fn scope_skeleton_quantified_algorithm_invariants_preserve_only_loop_binders() {
    let source = include_str!(
        "../../../../tests/miz/pass/parser/pass_parser_quantified_algorithm_scopes_001.miz"
    );
    let preprocessed = preprocess_source_for_lexing(source);
    assert!(preprocessed.diagnostics.is_empty());
    let source = preprocessed.lexical_text.as_str();
    let skeleton = build_scope_skeleton(&scan_raw(source).unwrap());

    assert!(
        skeleton.diagnostics.is_empty(),
        "{:?}",
        skeleton.diagnostics
    );
    assert_eq!(
        skeleton
            .blocks
            .iter()
            .map(|block| block.kind)
            .collect::<Vec<_>>(),
        vec![
            LexicalBlockKind::Definition,
            LexicalBlockKind::Algorithm,
            LexicalBlockKind::Do,
            LexicalBlockKind::Do
        ]
    );
    for (name, use_text, after) in [
        ("inv", "inner = inv", "assert i"),
        ("inner", "inner = inv", "assert i"),
        ("member", "member = item", "assert item"),
    ] {
        assert!(
            skeleton.binding_overrides_symbol(name, nth_index(source, use_text, 0)),
            "{name}"
        );
        assert!(
            !skeleton.binding_overrides_symbol(name, nth_index(source, after, 0)),
            "{name}"
        );
    }
    for (name, within, outside) in [
        ("i", "inner = inv", "for item"),
        ("item", "member = item", "return n"),
        ("Seen", "assert item", "return n"),
    ] {
        assert!(
            skeleton.binding_overrides_symbol(name, nth_index(source, within, 0)),
            "{name}"
        );
        assert!(
            !skeleton.binding_overrides_symbol(name, nth_index(source, outside, 0)),
            "{name}"
        );
    }
    assert!(skeleton.binding_overrides_symbol("i", nth_index(source, "assert i", 0)));
    assert!(skeleton.binding_overrides_symbol("item", nth_index(source, "assert item", 0)));
}

#[test]
fn scope_skeleton_quantified_algorithm_nested_formulas_restore_symbols() {
    let environment = build_lexical_environment(
        &[resolved_import("std.names")],
        &[summary(
            "std.names",
            72,
            &[exported("inner", "std.names#inner", "std.names", 0)],
        )],
    )
    .unwrap();
    for formula in [
        "for outer being set holds (ex inner being set st inner = outer) & inner = outer",
        "for outer being set st ex inner being set st inner = outer holds inner = outer",
        "for outer being set st for inner being set for deeper being set holds inner = deeper holds inner = outer",
        "for outer being set st ex inner being set st for a being set for b being set holds inner = outer holds inner = outer",
        "for outer being set st for inner being set st inner = inner for deeper being set holds inner = deeper holds inner = outer",
    ] {
        let source = format!(
            "definition algorithm f() -> set ensures {formula} do return result; end; end;"
        );
        let raw = scan_raw(&source).unwrap();
        let skeleton = build_scope_skeleton(&raw);
        assert!(skeleton.diagnostics.is_empty(), "{formula}");
        let within = source.find("inner =").unwrap();
        let outside = source.rfind("inner =").unwrap();
        assert!(
            skeleton.binding_overrides_symbol("inner", within),
            "{formula}"
        );
        assert!(
            !skeleton.binding_overrides_symbol("inner", outside),
            "{formula}"
        );
        let stream = disambiguate(&raw, &environment, &ParserLexContext::general(), &skeleton);
        for (position, kind) in [
            (within, TokenKind::Identifier),
            (outside, TokenKind::UserSymbol),
        ] {
            assert_eq!(
                stream
                    .tokens
                    .iter()
                    .find(|token| token.span.start == position)
                    .unwrap()
                    .kind,
                kind,
                "{formula}"
            );
        }
    }
}
