// Installed as a temporary example in an archive of #194.
use mizar_build::planner::read_cargo_workspace;
use mizar_checker::source_sequent::{
    check_assertion_instance, check_module_references, s3_collect,
};
use mizar_kernel::checker::check_definitions;
use mizar_proof::{policy::VerifierPolicy, status};
use mizar_resolve::{
    imports::ModuleResolver,
    resolved_ast::{ModuleId, NameResolution},
};
use mizar_session::{
    BuildSnapshotId, InMemorySessionIdAllocator, ModulePath, SourceAnchor, WorkspaceRoot, hash_text,
};
use mizar_syntax::SurfaceNodeKind;
use serde_json::json;

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let name = args.next().unwrap();
    let root = std::env::current_dir().unwrap();
    let workspace = WorkspaceRoot::new(root.to_str().unwrap());
    let packages = read_cargo_workspace(&workspace, &"0.1.0".parse().unwrap())?;
    let package = packages.values().find(|p| p.workspace_member).unwrap();
    let entry = ModuleId::new(package.package_id.clone(), ModulePath::new(&name));
    let text = std::fs::read_to_string(format!("src/{}.miz", name.replace('.', "/"))).unwrap();
    // Same fixture ID as Formal's imports.rs.
    let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{:064x}",
        3
    ))
    .unwrap();
    let graph = ModuleResolver::load(
        &workspace,
        &entry,
        hash_text(&text),
        snapshot,
        &InMemorySessionIdAllocator::new(),
        &Default::default(),
    )
    .map_err(|e| format!("load: {e}"))?;
    let (source, _) = graph.source(&entry).unwrap();
    let references = check_module_references(&graph);
    for arg in args {
        let start = arg.parse::<usize>().unwrap();
        let mut sites = source.arena().iter().filter_map(|(id, node)| {
            let SourceAnchor::Range(range) = node.origin().anchor() else {
                return None;
            };
            (node.kind() == &SurfaceNodeKind::AssertStatement && range.start == start)
                .then_some((id, range.end))
        });
        let (site, end) = sites.next().expect("missing site");
        assert!(sites.next().is_none());
        let statement = &text[start..end];
        let base = check_assertion_instance(&graph, site);
        let release =
            status::check_assertion_instance(&graph, snapshot, &VerifierPolicy::release(), site);
        let mut row = json!({
            "start": start, "end": end, "source": statement,
            "refs": references.as_ref().ok().map(|r| r.iter().count()),
            "base": base.as_ref().err(), "release": release.as_ref().err(),
        });
        // Cross-check the selected occurrences even if local collection stops early.
        let labels = statement
            .trim_end_matches(';')
            .split_once("by ")
            .map_or(vec![], |(_, s)| {
                s.split(',').map(str::trim).collect::<Vec<_>>()
            });
        if let (Ok(table), Some(offset)) = (&references, statement.find("by ")) {
            let mut names = table
                .iter()
                .filter_map(|(_, entry)| {
                    let r = entry.site().range();
                    if r.start < start + offset || r.end > end {
                        return None;
                    }
                    let NameResolution::Resolved(target) = entry.resolution() else {
                        panic!("unresolved at {}", r.start);
                    };
                    let symbol = target.symbol();
                    let (_, env) = graph.source(symbol.module()).unwrap();
                    let origin = env.symbols().get(symbol).unwrap();
                    Some((
                        r.start,
                        &text[r.start..r.end],
                        symbol.module().path().as_str(),
                        origin.kind(),
                        origin.visibility(),
                    ))
                })
                .collect::<Vec<_>>();
            names.sort_by_key(|n| n.0);
            assert_eq!(names.iter().map(|n| n.1).collect::<Vec<_>>(), labels);
            row["names"] = json!(
                names
                    .iter()
                    .map(|(pos, label, module, kind, access)| format!(
                        "{label}@{pos}={module}:{kind:?}:{access:?}"
                    ))
                    .collect::<Vec<_>>()
            );
        }
        let candidate = if labels.len() >= 2 {
            s3_collect(&graph, site)
        } else {
            base
        };
        match candidate {
            Err(reason) => row["collection"] = json!(reason),
            Ok(sequence) => {
                let n = sequence.items().len();
                let uses = sequence.assertion_citations();
                if labels.len() >= 2 {
                    assert!(sequence.proof(n).is_some());
                    if start == 31953 {
                        check_state(&sequence, source, &text);
                    }
                    assert_eq!(uses.len(), labels.len());
                    for ((at, entry, i), label) in uses.iter().zip(labels) {
                        assert_eq!(&text[at.range().start..at.range().end], label);
                        assert_eq!(at.spelling(), label);
                        assert_eq!(entry.symbol(), &sequence.items()[*i].symbol);
                    }
                }
                row["prefix_len"] = json!(n);
                row["citations"] = json!(
                    uses.iter()
                        .map(|(at, entry, i)| {
                            let symbol = entry.symbol();
                            format!(
                                "{}@{}={}#{}:{:?}",
                                at.spelling(),
                                at.range().start,
                                symbol.module().path().as_str(),
                                i,
                                sequence.items()[*i].kind
                            )
                        })
                        .collect::<Vec<_>>()
                );
                row["goal"] = json!(format!("{:?}", sequence.assertion().unwrap().1));
                row["steps"] = json!(format!("{:?}", sequence.proof(n)));
                let result = check_definitions(&sequence).err();
                let prefix = check_definitions(&sequence.s3_prefix()).err();
                if prefix.is_some() {
                    assert_eq!(prefix, result);
                }
                row["prefix"] = json!(prefix);
                row["kernel"] = json!(result);
            }
        }
        println!("{row}");
    }
    Ok(())
}

// Derive write versions from the source nodes, independently of the sequent.
fn check_state(
    sequence: &mizar_checker::source_sequent::DefinitionSequence<'_>,
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    text: &str,
) {
    use mizar_checker::source_sequent::DefinitionExpr::*;
    let node_at = |kind: SurfaceNodeKind, offset| {
        let mut matches = source.arena().iter().filter(|(_, node)| {
            node.kind() == &kind
                && matches!(node.origin().anchor(), SourceAnchor::Range(r) if r.start == offset)
        });
        let node = matches.next().unwrap();
        assert!(matches.next().is_none());
        node
    };
    let written = |stmt: &str| {
        Var(node_at(
            SurfaceNodeKind::AssignmentStatement,
            text.find(stmt).unwrap(),
        )
        .0
        .index())
    };
    let p = written("p := o;");
    let self_read = text.contains("row := pilot_open_row(g, a, t, row);");
    let write = if self_read {
        "row := pilot_open_row(g, a, t, row);"
    } else {
        "row := pilot_open_row(g, a, t, p);"
    };
    let row = written(write);
    let mut goal = sequence.assertion().unwrap().1;
    let mut guards = vec![];
    while let Implies(guard, tail) = goal {
        guards.push(guard.as_ref());
        goal = tail;
    }
    let Member(subject, set) = goal else { panic!() };
    let App(head, args) = set.as_ref() else {
        panic!()
    };
    let [g, a, t, tag, o, s, serial, last] = args.as_slice() else {
        panic!()
    };
    assert!(
        sequence
            .assertion_citations()
            .iter()
            .any(|(site, _, i)| site.spelling() == "PilotChosenDef" && i == head)
    );
    assert_eq!(&p, serial);
    assert_eq!(subject.as_ref(), last);
    if text.contains("row := fol_zero; :: reset") {
        let reset = written("row := fol_zero; :: reset");
        assert_ne!(row, reset);
        assert_eq!(last, &reset);
        assert!(
            matches!(guards.pop(), Some(Eq(v, zero)) if **v == reset && matches!(**zero, App(_, ref xs) if xs.is_empty()))
        );
    } else {
        assert_eq!(last, &row);
    }
    let [
        _,
        Eq(bound_tag, _),
        Eq(old_p, init),
        Or(yes, no),
        Eq(dest, value),
    ] = guards.as_slice()
    else {
        panic!()
    };
    assert_eq!(bound_tag.as_ref(), tag);
    assert_eq!(init.as_ref(), s);
    assert_ne!(**old_p, p);
    let (And(test, take), And(other, keep)) = (yes.as_ref(), no.as_ref()) else {
        panic!()
    };
    assert!(matches!(test.as_ref(), Eq(k, _) if k.as_ref() == tag));
    assert_eq!(**other, Not(test.clone()));
    assert_eq!(**take, Eq(p.clone().into(), o.clone().into()));
    assert_eq!(**keep, Eq(p.clone().into(), old_p.clone()));
    assert_eq!(**dest, row);
    let App(_, operands) = value.as_ref() else {
        panic!()
    };
    let [x, y, z, before] = operands.as_slice() else {
        panic!()
    };
    assert_eq!([x, y, z], [g, a, t]);
    if self_read {
        let offset = text.find(write).unwrap() + write.rfind("row").unwrap();
        let (_, read) = node_at(SurfaceNodeKind::TermReference, offset);
        assert_eq!(*before, Var(read.children()[0].index()));
        assert_ne!(before, &row);
        assert_ne!(before, serial);
    } else {
        assert_eq!(before, serial);
    }
}
