//! Real locked Cargo inputs for EN §§11.2–4, 12.1–6 and 23.2–5.
use mizar_artifact::{
    claim::{claim_closure_json, read_claim_closure},
    module_summary::module_summary_json,
    store::{CanonicalJson, PublishedArtifactPath, read_published_artifact},
};
use mizar_build::planner::read_cargo_workspace;
use mizar_checker::source_sequent::{check_imported_source_sequent, check_module_references};
use mizar_driver::driver::prove_imported_source_sequent;
use mizar_proof::{
    claim::{evaluate_imported_source_sequent, publish_predicate_contract, source_claim_identity},
    policy::VerifierPolicy,
    status::{check_imported_registration_views, check_source_definitions},
};
use mizar_resolve::{
    imports::ModuleResolver,
    resolved_ast::{BuiltinId, ModuleId, NameResolution, SymbolId},
};
use mizar_session::{
    BuildSnapshotId, InMemorySessionIdAllocator, ModulePath, WorkspaceRoot, hash_text,
};
use std::{collections::BTreeMap, fs, path::PathBuf, process::Command};

const SUBSET: &str = include_str!("../../../tests/fixtures/x-base2026/foundation/src/subset.miz");
const CLIENT: &str = "import old.subset;
theorem Refl: for X being set holds X c= X by SubsetDef;";

struct Workspace {
    root: PathBuf,
    entry: ModuleId,
}

impl Workspace {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "mizar-imports-{}-{}",
            std::process::id(),
            std::thread::current().name().unwrap()
        ));
        fs::create_dir(&root).unwrap();
        for (dir, name, version) in [
            ("app", "app", "1.0.0"),
            ("v1", "base", "1.0.0"),
            ("v2", "base", "2.0.0"),
        ] {
            let path = root.join(dir);
            fs::create_dir_all(path.join("src")).unwrap();
            let dependencies = if dir == "app" {
                r#"[dependencies]
old = { package="base", path="../v1" }
modern = { package="base", path="../v2" }"#
            } else {
                ""
            };
            fs::write(
                path.join("Cargo.toml"),
                format!(
                    r#"[package]
name="{name}"
version="{version}"
edition="2021"
[package.metadata.mizar]
edition="2026"
{dependencies}
"#
                ),
            )
            .unwrap();
            fs::write(path.join("src/lib.rs"), "").unwrap();
            if dir != "app" {
                fs::write(path.join("src/subset.miz"), SUBSET).unwrap();
            }
        }
        fs::write(root.join("app/src/client.miz"), CLIENT).unwrap();
        assert!(
            Command::new(env!("CARGO"))
                .current_dir(root.join("app"))
                .args(["generate-lockfile", "--offline"])
                .status()
                .unwrap()
                .success()
        );
        let packages = read_cargo_workspace(
            &WorkspaceRoot::new(root.join("app").to_str().unwrap()),
            &"0.1.0".parse().unwrap(),
        )
        .unwrap();
        let app = packages.values().find(|p| p.workspace_member).unwrap();
        let entry = ModuleId::new(app.package_id.clone(), ModulePath::new("client"));
        Self { root, entry }
    }

    fn write(&self, path: &str, text: &str) {
        fs::write(self.root.join(path), text).unwrap();
    }

    fn check(&self, text: &str) -> Result<Vec<SymbolId>, String> {
        self.write("app/src/client.miz", text);
        let resolver = self.load(text, &BTreeMap::new())?;
        check_module_references(&resolver)?
            .iter()
            .map(|(_, entry)| match entry.resolution() {
                NameResolution::Resolved(symbol) => Ok(symbol.symbol().clone()),
                other => panic!("{other:?}"),
            })
            .collect()
    }

    fn load(
        &self,
        expected: &str,
        summaries: &BTreeMap<ModuleId, CanonicalJson>,
    ) -> Result<ModuleResolver, String> {
        self.load_entry(&self.entry, expected, summaries)
    }

    fn load_entry(
        &self,
        entry: &ModuleId,
        expected: &str,
        summaries: &BTreeMap<ModuleId, CanonicalJson>,
    ) -> Result<ModuleResolver, String> {
        ModuleResolver::load(
            &WorkspaceRoot::new(self.root.join("app").to_str().unwrap()),
            entry,
            hash_text(expected),
            snapshot(),
            &InMemorySessionIdAllocator::new(),
            summaries,
        )
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}

#[test]
fn di_private_definition_obligations() {
    use mizar_checker::source_sequent::{
        DefinitionExpr::{All, App, Exists, Iff, Member, True, Var},
        DefinitionRole::{Predicate, Theorem},
        DefinitionStep::{Claim, Let, Take, Thus},
        check_comparative_predicates_with_location as collect,
    };
    use mizar_resolve::env::{
        ExportStatus::{Exported, LocalOnly},
        Visibility::{Private, Public},
    };
    use mizar_resolve::imports::{ComparisonModule, compare_original_predicate_arguments};
    use mizar_session::{SourceAnchor, SourceRange, TextRange};
    use mizar_syntax::SurfaceNodeKind as K;

    const SHELF: &str = "definition let a,b be set; pred ShelfRule: stowed(a,b) means a in b; end;";
    const OWNER: &str = ":: 棚
import .shelf as Rack;
definition let v,u be set; private pred BinRule: binned(u,v) means u in v; end;
public theorem Restow: for x,y being set holds ex z being set st (stowed(z,y) iff x in y)
proof
  let x,y be set;
  take x;
  Link: (binned(x,y) iff stowed(x,y)) proof thus thesis by BinRule, Rack.ShelfRule; end;
  thus thesis by Link, BinRule;
end;";
    // Git tree of just client.miz and shelf.miz, with the exact bytes above.
    let tree = "de181da31f45a1a1ecccc897ec497064e655cabb";
    let root = std::env::temp_dir().join(format!("mizar-di-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let app = root.join("app");
    fs::create_dir_all(app.join("src")).unwrap();
    fs::write(app.join("src/lib.rs"), "").unwrap();
    fs::write(
        app.join("Cargo.toml"),
        "[package]\nname='shelves'\nversion='0.1.0'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n",
    )
    .unwrap();
    fs::write(
        app.join("Cargo.lock"),
        "version = 4\n[[package]]\nname='shelves'\nversion='0.1.0'\n",
    )
    .unwrap();
    let packages = read_cargo_workspace(
        &WorkspaceRoot::new(app.to_str().unwrap()),
        &"0.1.0".parse().unwrap(),
    )
    .unwrap();
    let package = packages.values().next().unwrap().package_id.clone();
    let w = Workspace {
        root,
        entry: ModuleId::new(package.clone(), ModulePath::new("client")),
    };
    w.write("app/src/shelf.miz", SHELF);
    let graph = predicate_client(&w, OWNER);
    let shelf = ModuleId::new(package, ModulePath::new("shelf"));
    let imported = graph.source(&shelf).unwrap().0;
    let owner = graph.source(&w.entry).unwrap().0;
    let span = |text: &str, part: &str| {
        let start = text.find(part).unwrap();
        TextRange::new(start, start + part.len())
    };
    let [edge] = graph.imports().resolution().resolved() else {
        panic!("direct import")
    };
    assert_eq!(edge.target(), &shelf);
    assert_eq!(edge.explicit_alias(), Some("Rack"));
    let calls = compare_original_predicate_arguments(
        tree,
        &BTreeMap::from([
            ("shelf.miz", (imported.source_id(), SHELF)),
            ("client.miz", (owner.source_id(), OWNER)),
        ]),
        &[
            ComparisonModule {
                tree,
                path: "client.miz",
                text_hash: hash_text(OWNER),
                imports: &[(
                    span(OWNER, ".shelf as Rack"),
                    ".shelf",
                    Some("Rack"),
                    "shelf.miz",
                )],
            },
            ComparisonModule {
                tree,
                path: "shelf.miz",
                text_hash: hash_text(SHELF),
                imports: &[],
            },
        ],
        ("shelf.miz", "ShelfRule", span(SHELF, "stowed(a,b)")),
        &[("client.miz", span(OWNER, "stowed(z,y)"))],
    )
    .unwrap();
    let [args] = calls.as_slice() else {
        panic!("statement call")
    };
    assert_eq!(args.len(), 2);
    let site = |source_id, start| SourceRange {
        source_id,
        start,
        end: start + 1,
    };
    for (slot, arg) in args.iter().enumerate() {
        assert_eq!(arg.slot, slot);
        assert_eq!(arg.domain, None);
        let formal = SHELF.find("a,b be").unwrap() + 2 * slot;
        let actual = OWNER.find("z,y").unwrap() + 2 * slot;
        let binder = OWNER.find(["z being", "y being"][slot]).unwrap();
        assert_eq!(arg.formal, site(imported.source_id(), formal));
        assert_eq!(arg.actual, site(owner.source_id(), actual));
        assert_eq!(arg.binding, site(owner.source_id(), binder));
    }

    // Only locked replay supplies the private definition and the two proof goals.
    let sequence = collect(&graph, |_, _, _, _| ()).unwrap();
    let [stored, bin, restow] = sequence.items() else {
        panic!("ordered owners")
    };
    let rule = "pred ShelfRule: stowed(a,b) means a in b;";
    let private = "pred BinRule: binned(u,v) means u in v;";
    let theorem = &OWNER[OWNER.find("theorem Restow").unwrap()..];
    for (item, module, kind, visibility, export, source, declaration) in [
        (stored, &shelf, Predicate, Public, Exported, SHELF, rule),
        (bin, &w.entry, Predicate, Private, LocalOnly, OWNER, private),
        (restow, &w.entry, Theorem, Public, Exported, OWNER, theorem),
    ] {
        let (arena, env) = graph.source(module).unwrap();
        assert_eq!(arena.source_context().unwrap().source_text.as_ref(), source);
        let entry = env.symbols().get(&item.symbol).unwrap();
        assert_eq!(item.symbol.module(), module);
        assert_eq!(
            (item.kind, entry.visibility(), entry.export_status()),
            (kind, visibility, export)
        );
        let SourceAnchor::Range(r) = entry.origin().anchor() else {
            panic!("source owner")
        };
        assert_eq!(r.source_id, arena.source_id());
        assert_eq!(&source[r.start..r.end], declaration);
    }
    let labels = &graph.summary().exported_labels;
    assert_eq!(labels.len(), 1);
    assert_eq!(labels[0].label, "Restow");
    assert_eq!(labels[0].origin_id, restow.symbol.local().as_str());
    // The proof splits local facts from declaration slots. Keep the mixed order at source.
    let written = owner
        .arena()
        .iter()
        .filter(|(_, n)| n.kind() == &K::JustificationClause)
        .map(|(_, n)| {
            let SourceAnchor::Range(r) = n.origin().anchor() else {
                panic!("citation list")
            };
            assert_eq!(r.source_id, owner.source_id());
            &OWNER[r.start..r.end]
        })
        .collect::<Vec<_>>();
    assert_eq!(written, ["by BinRule, Rack.ShelfRule", "by Link, BinRule"]);
    let references = graph.references().unwrap();
    let uses = references
        .iter()
        .filter_map(|(_, reference)| {
            let NameResolution::Resolved(target) = reference.resolution() else {
                return None;
            };
            let r = reference.site().range();
            assert_eq!(r.source_id, owner.source_id());
            Some((&OWNER[r.start..r.end], target.symbol()))
        })
        .collect::<Vec<_>>();
    assert_eq!(
        uses,
        [
            ("stowed(z,y)", &stored.symbol),
            ("binned(x,y)", &bin.symbol),
            ("stowed(x,y)", &stored.symbol),
            ("BinRule", &bin.symbol),
            ("Rack.ShelfRule", &stored.symbol),
            ("BinRule", &bin.symbol),
        ]
    );
    let member = |a, b| Member(Var(a).into(), Var(b).into());
    assert_eq!(stored.cases, [(True, member(0, 1))]);
    assert_eq!(bin.cases, [(True, member(1, 0))]);
    let [(True, All(x, tail))] = restow.cases.as_slice() else {
        panic!("outer goal")
    };
    let All(y, tail) = tail.as_ref() else {
        panic!("second binder")
    };
    let Exists(z, goal) = tail.as_ref() else {
        panic!("witness")
    };
    let stowed = |t| App(0, vec![Var(t), Var(*y)]);
    assert_eq!(**goal, Iff(stowed(*z).into(), member(*x, *y).into()));
    let [
        Let,
        Let,
        Take(Var(witness)),
        Claim(link, proof),
        Thus { citations, facts },
    ] = sequence.proof(2).unwrap()
    else {
        panic!("Restow proof")
    };
    assert_eq!(witness, x);
    assert_eq!(
        *link,
        Iff(App(1, vec![Var(*y), Var(*x)]).into(), stowed(*x).into())
    );
    assert!(
        matches!(proof.as_slice(), [Thus { citations, facts }] if citations == &[1, 0] && facts.is_empty())
    );
    assert_eq!(facts, &[0]); // Link
    assert_eq!(citations, &[1]); // BinRule

    // Never submit the complete candidate. Only omissions enter the Kernel.
    let child = "BinRule, Rack.ShelfRule";
    let finish = "Link, BinRule";
    for (before, after, inner, outer, local) in [
        (child, "Rack.ShelfRule", &[0][..], &[1][..], &[0][..]),
        (child, "BinRule", &[1], &[1], &[0]),
        (finish, "BinRule", &[1, 0], &[1], &[]),
        (finish, "Link", &[1, 0], &[], &[0]),
    ] {
        assert_eq!(OWNER.matches(before).count(), 1);
        let changed = predicate_client(&w, &OWNER.replace(before, after));
        let candidate = collect(&changed, |_, _, _, _| ()).unwrap();
        let [.., Claim(_, steps), Thus { citations, facts }] = candidate.proof(2).unwrap() else {
            panic!("citation mutation")
        };
        assert!(
            matches!(steps.as_slice(), [Thus { citations, facts }] if citations == inner && facts.is_empty())
        );
        assert_eq!(citations, outer);
        assert_eq!(facts, local);
        assert_eq!(
            mizar_kernel::checker::check_definitions(&candidate).unwrap_err(),
            "kernel.theorem.unproved",
            "{before} -> {after}"
        );
    }
    for wrong in ["Rack.BinRule", "Link"] {
        let changed = predicate_client(
            &w,
            &OWNER.replace(child, &format!("{wrong}, Rack.ShelfRule")),
        );
        assert_eq!(
            collect(&changed, |_, _, _, _| ()).unwrap_err(),
            "checker.definition.citation"
        );
    }
}

#[test]
fn imported_predicate_and_label_share_the_original_declaration() {
    let workspace = Workspace::new();
    let resolver = workspace.load(CLIENT, &BTreeMap::new()).unwrap();
    let checked = check_module_references(&resolver).unwrap();
    let references = checked
        .iter()
        .map(|(_, r)| match r.resolution() {
            NameResolution::Resolved(symbol) => symbol.symbol(),
            other => panic!("{other:?}"),
        })
        .collect::<Vec<_>>();
    assert_eq!(references.len(), 2);
    assert_eq!(references[0], references[1]);
    assert_ne!(references[0].module().package(), workspace.entry.package());
    assert_eq!(
        workspace
            .check(&CLIENT.replace("X c= X by SubsetDef", "Missing(X)"))
            .unwrap_err(),
        "name.unsupported-application"
    );
}

fn predicate_client(w: &Workspace, text: &str) -> ModuleResolver {
    w.write("app/src/client.miz", text);
    w.load(text, &BTreeMap::new()).unwrap()
}

fn reject_predicate(w: &Workspace, text: &str, reference: &str, replay: &str) {
    let graph = predicate_client(w, text);
    assert_eq!(check_module_references(&graph).unwrap_err(), reference);
    assert_eq!(
        check_imported_registration_views(&graph, snapshot(), &VerifierPolicy::release())
            .unwrap_err(),
        replay
    );
}

// EN §§9.3, 12.3–6, 16.5. Formal #83's two modules, including its repeated actual.
#[test]
fn imported_prefix_predicate_checks_the_cited_definition() {
    use mizar_checker::source_sequent::{
        DefinitionExpr::*, DefinitionStep::Thus, check_imported_definitions,
    };
    let w = Workspace::new();
    let sub = "definition
  let A, B be set;
  pred FolSubsetDef: fol_subset(A, B) means
    for x being object st x in A holds x in B;
end;";
    let client = "import .sub;
theorem Test: for A being set holds fol_subset(A,A) by FolSubsetDef;";
    let check = |graph: &ModuleResolver| {
        check_imported_registration_views(graph, snapshot(), &VerifierPolicy::release())
    };
    w.write("app/src/sub.miz", sub);
    w.write("app/src/facade.miz", "import .sub; export sub;");
    for text in [
        client.to_owned(),
        client
            .replace(".sub;", ".facade as F, .sub;")
            .replace("fol_subset", "F.fol_subset")
            .replace("by ", "by F."),
    ] {
        let cold = predicate_client(&w, &text);
        let warm = w.load(&text, &saved_summaries(&cold)).unwrap();
        for graph in [&cold, &warm] {
            let refs = check_module_references(graph).unwrap();
            let sequence = check_imported_definitions(graph).unwrap();
            let [predicate, theorem] = sequence.items() else {
                panic!("one original and one client")
            };
            assert_eq!(predicate.symbol.module().path().as_str(), "sub");
            assert_eq!(refs.iter().count(), 2);
            for (_, row) in refs.iter() {
                assert!(
                    matches!(row.resolution(), NameResolution::Resolved(target) if target.symbol() == &predicate.symbol)
                );
            }
            assert_eq!(theorem.citations, [0]);
            let [(True, All(x, body))] = theorem.cases.as_slice() else {
                panic!("quantified client")
            };
            assert_eq!(**body, App(0, vec![Var(*x), Var(*x)]));
            assert!(check(graph).unwrap().is_empty());
        }
    }

    reject_predicate(
        &w,
        &client.replace("FolSubsetDef", "Missing"),
        "name.unresolved: Missing",
        "checker.definition.citation",
    );
    for text in [
        client.replace(" by FolSubsetDef", ""),
        client.replace("holds fol_subset", "holds not fol_subset"),
    ] {
        let graph = predicate_client(&w, &text);
        check_module_references(&graph).unwrap();
        assert_eq!(check(&graph).unwrap_err(), "kernel.theorem.unproved");
    }

    // A visible theorem competes for the label even though it contributes no
    // definition slot. Qualification must remove just that competitor.
    w.write(
        "app/src/other.miz",
        "theorem FolSubsetDef: for x being set holds x = x;",
    );
    let collision = client.replace(".sub;", ".sub, .other;");
    reject_predicate(
        &w,
        &collision,
        "name.ambiguous: FolSubsetDef",
        "checker.definition.ambiguous",
    );
    let graph = predicate_client(&w, &collision.replace("by ", "by sub."));
    check_module_references(&graph).unwrap();
    assert!(check(&graph).unwrap().is_empty());

    // EN §§9.3, 14.2.1. A different operand pattern needs its own notation.
    let infix = client.replace("fol_subset(A,A)", "A fol_subset A");
    reject_predicate(
        &w,
        &infix,
        "checker.unsupported-application",
        "checker.definition.unknown",
    );
    w.write(
        "app/src/sub.miz",
        &sub.replace("fol_subset(A, B)", "A fol_subset B"),
    );
    reject_predicate(
        &w,
        client,
        "checker.unsupported-application",
        "checker.definition.unknown",
    );
    let graph = predicate_client(&w, &infix);
    check_module_references(&graph).unwrap();
    assert!(check(&graph).unwrap().is_empty());
    w.write("app/src/sub.miz", sub);

    // A proof-local label is never a candidate for a qualified citation.
    let proof = "import .sub as F;
        theorem Scoped: for x being set st x = x holds ex y being set st fol_subset(x,y)
        proof let x be set; assume Fact: x = x; take x; thus thesis by Fact, F.FolSubsetDef; end;";
    let graph = predicate_client(&w, proof);
    let sequence = check_imported_definitions(&graph).unwrap();
    let Some([.., Thus { citations, facts }]) = sequence.proof(1) else {
        panic!("scoped conclusion")
    };
    assert_eq!(facts, &[0]);
    assert_eq!(citations, &[0]);
    assert!(check(&graph).unwrap().is_empty());
    let escaped = predicate_client(&w, &proof.replace("F.FolSubsetDef", "F.Fact"));
    assert_eq!(check(&escaped).unwrap_err(), "checker.definition.citation");
    let shadowed = predicate_client(&w, &proof.replace("as F", "as x").replace("F.", "x."));
    assert_eq!(
        check(&shadowed).unwrap_err(),
        "checker.definition.hidden_qualifier"
    );

    // Keep the token visible via D. Neither a private declaration nor an ordinary
    // dependency of F may be selected through F or retried under D.
    w.write("app/src/direct.miz", sub);
    let text = client.replace(".sub;", ".facade as F, .direct as D;");
    for (producer, facade, error) in [
        (
            sub.replace("pred ", "private pred "),
            "import .sub; export sub;",
            "name.private: ",
        ),
        (sub.to_owned(), "import .sub;", "name.unresolved: F."),
    ] {
        w.write("app/src/sub.miz", &producer);
        w.write("app/src/facade.miz", facade);
        let head = text
            .replace("fol_subset", "F.fol_subset")
            .replace("by ", "by D.");
        let label = text
            .replace("fol_subset", "D.fol_subset")
            .replace("by ", "by F.");
        reject_predicate(
            &w,
            &head,
            &format!("{error}fol_subset"),
            "checker.definition.unknown",
        );
        reject_predicate(
            &w,
            &label,
            &format!("{error}FolSubsetDef"),
            "checker.definition.citation",
        );
    }

    // #83 through a producer whose own dependency is not re-exported (#84).
    w.write(
        "app/src/hidden.miz",
        "definition func ZeroDef: zero -> set equals {}; end;
         definition struct Record where field data -> set; end; end;",
    );
    w.write("app/src/sub.miz", &format!("import .hidden; {sub}"));
    let cold = predicate_client(&w, client);
    let warm = w.load(client, &saved_summaries(&cold)).unwrap();
    for graph in [&cold, &warm] {
        let sequence = check_imported_definitions(graph).unwrap();
        let [_, record, predicate, theorem] = sequence.items() else {
            panic!("keep hidden slots before the predicate")
        };
        assert_eq!(record.symbol.module().path().as_str(), "hidden");
        assert!(sequence.structure(&record.symbol).is_some());
        assert_eq!(predicate.symbol.module().path().as_str(), "sub");
        assert_eq!(theorem.citations, [2]);
        let [(True, All(x, body))] = theorem.cases.as_slice() else {
            panic!("quantified client")
        };
        assert_eq!(**body, App(2, vec![Var(*x), Var(*x)]));
        assert!(check(graph).unwrap().is_empty());
    }
    let false_goal = predicate_client(
        &w,
        &client.replace("holds fol_subset", "holds not fol_subset"),
    );
    assert_eq!(check(&false_goal).unwrap_err(), "kernel.theorem.unproved");
    reject_predicate(
        &w,
        &client.replace("FolSubsetDef", "ZeroDef"),
        "name.unresolved: ZeroDef",
        "checker.definition.citation",
    );
}

// T2: ordinary theorem closures are isolated correspondence experiments.
// They do not translate or accept an Algorithm assertion.
#[test]
fn t2_structure_argument_correspondence_isolated() {
    use mizar_checker::source_sequent::{DefinitionExpr as E, check_imported_definitions};
    use sha2::Digest;
    let w = Workspace::new();
    let records = "definition struct Input where field value -> set; field other -> set; end; end;
        definition struct Other where field value -> set; field other -> set; end; end;
        definition let I be Input; pred Semantic: semantic(I) means I.value = I.other; end;";
    w.write("app/src/records.miz", records);
    let local = "definition let I be Input; let x be set;
        pred Stored: stored(I,x) means I.value = x; end;";
    w.write(
        "app/src/predicates.miz",
        &format!("import .records; {local}"),
    );
    w.write(
        "app/src/functors.miz",
        "import .records;
        definition let I be Input; let x be set;
        func Read: read(I,x) -> set equals I.value; end;",
    );
    w.write(
        "app/src/foreign.miz",
        "definition struct Input where
        field value -> set; field other -> set; end; end;",
    );
    w.write(
        "app/src/envelope.miz",
        "import .foreign;
        definition struct ForeignBox where field leaf -> Input; end; end;",
    );
    let experiment = std::env::var("MIZAR_T2_FUNCTOR_EXPERIMENT").as_deref() == Ok("1");
    for (family, imports, declaration, atom, label, owner) in [
        (
            "local",
            ".records",
            local,
            "(stored I,x)",
            "Stored",
            "client",
        ),
        (
            "import-predicate",
            ".records, .predicates",
            "",
            "(stored I,x)",
            "Stored",
            "predicates",
        ),
        (
            "import-functor",
            ".records, .functors",
            "",
            "read(I,x) = x",
            "Read",
            "functors",
        ),
    ] {
        let text = format!(
            "import {imports}; {declaration}
          theorem Bridge: for I being Input holds for x being set st
          (semantic I) & I.value = x holds (semantic I) & {atom} by Semantic, {label};"
        );
        let cold = predicate_client(&w, &text);
        assert!(check_module_references(&cold).is_ok());
        if family == "import-functor" && !experiment {
            assert_eq!(
                check_imported_definitions(&cold).unwrap_err(),
                "subset.source.unsupported_or_inconsistent"
            );
            println!("T2 {family} baseline: references=ok collection=refused auxiliary=unreached");
            continue;
        }
        let warm = w.load(&text, &saved_summaries(&cold)).unwrap();
        for graph in [&cold, &warm] {
            let sequence = check_imported_definitions(graph).unwrap();
            let [input, _, semantic, stored, theorem] = sequence.items() else {
                panic!("T2 source fixture");
            };
            assert_eq!(input.symbol.module().path().as_str(), "records");
            assert_eq!(stored.symbol.module().path().as_str(), owner);
            assert_eq!(stored.parameters, [E::App(0, vec![E::Var(0)]), E::True]);
            assert_eq!(semantic.parameters, [E::App(0, vec![E::Var(0)])]);
            let [(E::True, E::All(v, body))] = theorem.cases.as_slice() else {
                panic!("T2 closed Structure guard");
            };
            let E::Implies(guard, _) = body.as_ref() else {
                panic!("T2 full guard")
            };
            assert_eq!(**guard, E::App(0, vec![E::Var(*v)]));
            assert!(sequence.structure(&input.symbol).is_some());
            assert!(
                check_imported_registration_views(graph, snapshot(), &VerifierPolicy::release())
                    .unwrap()
                    .is_empty()
            );
        }
        let prefix = text.split_once("theorem Bridge:").unwrap().0;
        let dependencies = predicate_client(&w, &format!("{prefix} theorem Prefix: {{}} = {{}};"));
        assert!(
            check_imported_registration_views(
                &dependencies,
                snapshot(),
                &VerifierPolicy::release()
            )
            .unwrap()
            .is_empty()
        );
        println!(
            "T2CASE {family} positive collection=ok premises=ok auxiliary=ok selected=unrun sha256={}",
            mizar_session::lower_hex(&sha2::Sha256::digest(text.as_bytes()))
        );
        let proof = |case: &str, source: &str, expected: Result<(), &str>| {
            let graph = predicate_client(&w, source);
            check_imported_definitions(&graph).unwrap();
            let result =
                check_imported_registration_views(&graph, snapshot(), &VerifierPolicy::release())
                    .map(|_| ());
            println!(
                "T2CASE {family} {case} collection=ok premises=ok auxiliary={result:?} selected=unrun sha256={}",
                mizar_session::lower_hex(&sha2::Sha256::digest(source.as_bytes()))
            );
            assert_eq!(
                result,
                expected.map_err(str::to_owned),
                "{family}/{case}: {source}"
            );
        };
        let field_only = text.replace("(semantic I) & ", "");
        proof("field-only", &field_only, Ok(()));
        let two = text.replace("for I being Input", "for I,J being Input");
        for (case, source) in [
            (
                "different-binding",
                two.replace(atom, &atom.replace('I', "J")),
            ),
            (
                "old-J-current-I",
                two.replace("I.value = x holds", "J.value = x holds"),
            ),
            (
                "missing-semantic",
                text.replacen("(semantic I) & I.value", "I.value", 1),
            ),
            (
                "wrong-field",
                field_only.replace("I.value = x holds", "I.other = x holds"),
            ),
        ] {
            proof(case, &source, Err("kernel.theorem.unproved"));
        }
        let owner_control = format!(
            "import {imports}, .envelope; {declaration}
            theorem Bridge: for I being Input holds for J being ForeignBox holds
            for x being set st I.value = x holds {atom} & J.leaf = J.leaf by {label};"
        );
        let control = predicate_client(&w, &owner_control);
        assert!(check_module_references(&control).is_ok(), "{owner_control}");
        println!(
            "T2CASE {family} owner-control collection=references-ok premises=unrun auxiliary=unrun selected=unrun sha256={}",
            mizar_session::lower_hex(&sha2::Sha256::digest(owner_control.as_bytes()))
        );
        let foreign = owner_control.replace(atom, &atom.replace('I', "J.leaf"));
        for (case, source) in [
            (
                "different-type",
                field_only.replace("I being Input", "I being Other"),
            ),
            ("same-name-foreign-owner", foreign),
            (
                "missing-type-guard",
                field_only.replace("I being Input", "I being object"),
            ),
            (
                "record-as-set",
                text.replace(atom, &atom.replace(",x", ",I")),
            ),
            (
                "projection-as-record",
                text.replace(atom, &atom.replace('I', "I.value")),
            ),
        ] {
            let graph = predicate_client(&w, &source);
            assert_eq!(
                check_module_references(&graph).unwrap_err(),
                "checker.operand-type",
                "{family}/{case}: {source}"
            );
            println!(
                "T2CASE {family} {case} collection=static-refusal premises=unreached auxiliary=unreached selected=unrun sha256={}",
                mizar_session::lower_hex(&sha2::Sha256::digest(source.as_bytes()))
            );
        }
        let program = format!(
            "import {imports}; {declaration}
          definition let I be Input; let x be set; algorithm point(I,x) -> set do
          assert for y being set st y = x holds {} by {label}; return x; end; end;",
            atom.replace('x', "y")
        );
        let graph = predicate_client(&w, &program);
        let (source, _) = graph.source(graph.entry()).unwrap();
        let site = source
            .arena()
            .iter()
            .find(|(_, n)| n.kind() == &mizar_syntax::SurfaceNodeKind::AssertStatement)
            .unwrap()
            .0;
        assert_eq!(
            mizar_checker::source_sequent::check_assertion_instance(&graph, site).unwrap_err(),
            "checker.operand-type"
        );
        println!(
            "T2CASE {family} algorithm collection=refused premises=unreached auxiliary=unreached selected=unreached sha256={}",
            mizar_session::lower_hex(&sha2::Sha256::digest(program.as_bytes()))
        );
    }
}

// T2 result-stage probes keep Structure-formal admission separate from the
// unchanged all-set Algorithm profile and from declaration proof admission.
#[test]
fn t2_structure_functor_result_boundaries_isolated() {
    use mizar_checker::source_sequent::{check_assertion_instance, check_imported_definitions};
    use sha2::Digest;
    let w = Workspace::new();
    w.write(
        "app/src/records.miz",
        "definition struct Input where field value -> set; end; end;",
    );
    let experiment = std::env::var("MIZAR_T2_FUNCTOR_EXPERIMENT").as_deref() == Ok("1");
    let functor = "import .records; definition let I be Input; let x be set;
        func Read: read(I,x) -> set equals I.value; end;";
    for (case, declaration) in [
        ("object-result", functor.replace("-> set", "-> object")),
        (
            "structure-result",
            functor.replace("-> set equals I.value", "-> Input equals I"),
        ),
    ] {
        let graph = predicate_client(&w, &declaration);
        let expected = if experiment {
            "checker.definition.result_type"
        } else {
            "subset.source.unsupported_or_inconsistent"
        };
        assert_eq!(check_imported_definitions(&graph).unwrap_err(), expected);
        println!(
            "T2CASE functor {case} collection={expected} premises=unreached auxiliary=unreached selected=unrun sha256={}",
            mizar_session::lower_hex(&sha2::Sha256::digest(declaration.as_bytes()))
        );
    }
    let broken = functor.replace("equals I.value", "means it <> it");
    w.write("app/src/broken.miz", &broken);
    for tail in [
        "theorem Prefix: {} = {};",
        "theorem Bridge: for I being Input holds for x being set holds read(I,x) = x by Read;",
    ] {
        let source = format!("import .records, .broken; {tail}");
        let graph = predicate_client(&w, &source);
        if experiment {
            check_imported_definitions(&graph).unwrap();
        }
        assert_eq!(
            check_imported_registration_views(&graph, snapshot(), &VerifierPolicy::release())
                .unwrap_err(),
            if experiment {
                "kernel.definition.existence"
            } else {
                "subset.source.unsupported_or_inconsistent"
            }
        );
    }
    println!(
        "T2CASE functor broken-import collection={} premises={} auxiliary=unreached selected=unrun sha256={}",
        if experiment { "ok" } else { "refused" },
        if experiment { "refused" } else { "unreached" },
        mizar_session::lower_hex(&sha2::Sha256::digest(broken.as_bytes()))
    );
    for (result, value, expected) in [
        ("set", "x", "checker.definition.citation"),
        ("object", "x", "checker.operand-type"),
        (
            "Input",
            "Input(value: x)",
            "checker.unsupported-application",
        ),
    ] {
        let source = format!(
            "import .records; definition let x be set;
            func Value: get_value(x) -> {result} equals {value}; end;
            definition let x be set; algorithm point(x) -> set do
            assert for y being set st y = x holds get_value(x) = y by Value;
            return x; end; end;"
        );
        let graph = predicate_client(&w, &source);
        let (arena, _) = graph.source(graph.entry()).unwrap();
        let site = arena
            .arena()
            .iter()
            .find(|(_, n)| n.kind() == &mizar_syntax::SurfaceNodeKind::AssertStatement)
            .unwrap()
            .0;
        assert_eq!(
            check_assertion_instance(&graph, site).unwrap_err(),
            expected,
            "{source}"
        );
        println!(
            "T2CASE all-set-formals {result} collection={expected} premises=unreached auxiliary=unreached selected=unreached sha256={}",
            mizar_session::lower_hex(&sha2::Sha256::digest(source.as_bytes()))
        );
    }
}

// EN §§5.7–8, 9.9.3–5, 16.5. A selector keeps both its owner and its receiver.
#[test]
fn cited_structure_predicates_keep_their_guards_and_fields() {
    let w = Workspace::new();
    let check = |text: &str| {
        let graph = predicate_client(&w, text);
        check_imported_registration_views(&graph, snapshot(), &VerifierPolicy::release())
    };
    let source = "definition struct Entry where field value -> set; field other -> set; end; end;
        definition let I be Entry; let x be set;
          pred StoredDef: stored(I, x) means I.value = x; end;
        theorem Read: for I being Entry holds for x being set st
          (stored I, x) holds I.value = x by StoredDef;";
    let plain = source
        .replace("let I be Entry", "let I be set")
        .replace("means I.value", "means I");
    for text in [
        source.to_owned(),
        plain
            .replace("I being Entry", "I being set")
            .replace("holds I.value", "holds I"),
        plain.replace("stored I,", "stored I.value,"),
        source
            .replace(
                "I being Entry holds for x being set",
                "x being set holds for I being Entry",
            )
            .replace(
                "(stored I, x) holds I.value = x",
                "I.value = x holds (stored I, x)",
            ),
    ] {
        assert!(check(&text).unwrap().is_empty());
    }
    for text in [
        source.replace("holds I.value", "holds I.other"),
        source
            .replace("I being Entry", "I,J being Entry")
            .replace("holds I.value", "holds J.value"),
        source.replace(" by StoredDef", ""),
        source.replace(" st\n          (stored I, x)", ""),
    ] {
        assert_eq!(
            check(&text).unwrap_err(),
            "kernel.theorem.unproved",
            "{text}"
        );
    }
}

// EN §§12.3–6, 16.6.1. The notation activates after the entire correctness suffix.
#[test]
fn imported_means_rechecks_the_original_before_activation() {
    let w = Workspace::new();
    w.write(
        "app/src/relation.miz",
        "definition let a,r be set; pred Value: value(a,r) means r = a; end;",
    );
    let law = "import .relation;
        theorem SomeValue: for a being set holds ex r being set st value(a,r)
        proof let a be set; take a; thus thesis by Value; end;";
    let client = "import .relation, .laws as L;
        definition let x be set;
          func Select: choose(x) -> set means value(x,it);
          existence by L.SomeValue;
          uniqueness proof let u,v be set;
            assume Both: value(x,u) & value(x,v);
            thus thesis by Both, Value;
          end;
          func Later: later(x) -> set equals choose(x);
        end;
        theorem Use: for x being set holds value(x,choose(x)) by Select;";
    let check = |producer: &str, text: &str| {
        w.write("app/src/laws.miz", producer);
        let graph = predicate_client(&w, text);
        check_imported_registration_views(&graph, snapshot(), &VerifierPolicy::release())
    };
    check(law, client).unwrap();
    let quantified = "import .relation;
        definition let z be set;
          func IdDef: ident(z) -> set means value(z,it) & (ex a being set st a = z);
          existence proof take z; thus thesis by Value; end;
          uniqueness proof let x,y be set;
            assume Both: (value(z,x) & (ex b being set st b = z)) &
                         (value(z,y) & (ex c being set st c = z));
            thus thesis by Both, Value;
          end;
        end;
        theorem Use: for z being set holds value(z,ident(z)) by IdDef;";
    check(law, quantified).unwrap();
    assert_eq!(
        check(law, &quantified.replace("c = z", "c = c")).unwrap_err(),
        "subset.source.unsupported_or_inconsistent"
    );
    assert_eq!(
        check(law, &quantified.replace("Both, Value", "Value")).unwrap_err(),
        "kernel.definition.uniqueness"
    );
    assert_eq!(
        check(&law.replace("take a", "take {}"), client).unwrap_err(),
        "kernel.theorem.unproved"
    );
    for status in ["private", "open"] {
        let hidden = law.replace("theorem", &format!("{status} theorem"));
        assert_eq!(
            check(&hidden, client).unwrap_err(),
            "checker.definition.citation",
            "{status}"
        );
    }
    assert_eq!(
        check(
            law,
            &client.replace(
                "existence by L.SomeValue",
                "existence proof take {}; thus thesis by Value; end"
            )
        )
        .unwrap_err(),
        "kernel.definition.existence"
    );
}

#[test]
fn definition_guard_shadowing() {
    use mizar_checker::source_sequent::{
        self,
        DefinitionExpr::{All, And, Eq, Var},
        DefinitionStep::{Claim, Let, Thus},
    };

    let w = Workspace::new();
    w.write("app/src/basis.miz", SUBSET);
    let policy = VerifierPolicy::release();
    fn collect(
        graph: &ModuleResolver,
        linked: bool,
    ) -> Result<source_sequent::DefinitionSequence<'_>, String> {
        if !linked {
            let (source, symbols) = graph.source(graph.entry()).unwrap();
            source_sequent::check_source_definitions(source, symbols)
        } else {
            source_sequent::check_imported_definitions(graph)
        }
    }
    for prefix in ["", "import .basis;"] {
        let linked = !prefix.is_empty();
        let pair = "(p = z & (for z being set holds z = z)) &
                    (q = z & (for c being set holds c = c))";
        let assumption = format!("assume Pair: {pair}; thus thesis by Pair;");
        let text = format!(
            "{prefix} definition let z,w be set;
            func Choice: choice(z,w) -> set means it = z & (for a being set holds a = a);
            existence proof take z; thus thesis; end;
            uniqueness proof let p,q be set;
              {assumption}
            end;
          end;
          theorem UseChoice: for z,w being set holds choice(z,w) = z by Choice;"
        );
        // The second guard must be read even when the first shadows z.
        let missing = predicate_client(&w, &text.replace("c = c", "c = missing"));
        assert_eq!(
            collect(&missing, linked).unwrap_err(),
            "checker.definition.unknown"
        );

        // Retain the same formula as a claim to inspect both sides before Kernel replay.
        let claim = text.replace(
            &assumption,
            &format!("Pair: {pair} proof thus thesis; end; thus thesis;"),
        );
        for input in [
            claim.clone(),
            claim.replace("for z being set holds z = z", "for b being set holds b = b"),
            // The defining p expires before let p. Each sibling shadows z independently.
            claim
                .replace("for a being set holds a = a", "for p being set holds p = p")
                .replace("for c being set holds c = c", "for z being set holds z = z"),
            claim
                .replace("for z being set holds z = z", "for p being set holds p = p")
                .replace("for c being set holds c = c", "for q being set holds q = q"),
        ] {
            let graph = predicate_client(&w, &input);
            let sequence = collect(&graph, linked).unwrap();
            let items = sequence.items();
            let choice = &items[items.len() - 2];
            let [(_, And(_, original))] = choice.cases.as_slice() else {
                panic!("definition")
            };
            let All(expired, _) = original.as_ref() else {
                panic!("defining quantifier")
            };
            let [Let, Let, Claim(And(left, right), _), Thus { .. }] =
                choice.correctness[1].as_deref().unwrap()
            else {
                panic!("candidate pair")
            };
            assert!(*expired > 3);
            let mut ids = vec![0, 1, 2, 3, *expired];
            for (guard, candidate) in [(left, 2), (right, 3)] {
                let And(equality, quantified) = guard.as_ref() else {
                    panic!("guard")
                };
                assert_eq!(**equality, Eq(Var(candidate).into(), Var(0).into()));
                let All(inner, body) = quantified.as_ref() else {
                    panic!("universal")
                };
                assert!(!ids.contains(inner));
                ids.push(*inner);
                assert_eq!(**body, Eq(Var(*inner).into(), Var(*inner).into()));
            }
        }
        // Discharge the original goal directly, without comparing a second copy of its binders.
        let direct = text.replace("for a being set holds a = a", "for z being set holds z = z");
        let direct = direct.replace(&assumption, "thus thesis;");
        let check = |input: &str| {
            let graph = predicate_client(&w, input);
            if prefix.is_empty() {
                let (source, symbols) = graph.source(graph.entry()).unwrap();
                check_source_definitions(source, symbols, &policy)
            } else {
                check_imported_registration_views(&graph, snapshot(), &policy)
            }
        };
        check(&direct).unwrap();
        assert_eq!(
            check(&direct.replace("it = z &", "(it = z or it = w) &")).unwrap_err(),
            "kernel.definition.uniqueness"
        );
        assert_eq!(
            check(&direct.replace("choice(z,w) = z by", "choice(z,w) = w by")).unwrap_err(),
            "kernel.theorem.unproved"
        );
    }
}

// EN §§14.7.5, 16.5–6. Check the same proof locally and after a real import.
#[test]
fn quantified_uniqueness_keeps_the_whole_law() {
    let w = Workspace::new();
    w.write("app/src/basis.miz", SUBSET);
    let policy = VerifierPolicy::release();
    let check = |text: &str, expected: Result<(), &str>| {
        for prefix in ["", "import .basis;"] {
            let graph = predicate_client(&w, &format!("{prefix} {text}"));
            let result = if prefix.is_empty() {
                let (source, symbols) = graph.source(graph.entry()).unwrap();
                check_source_definitions(source, symbols, &policy)
            } else {
                check_imported_registration_views(&graph, snapshot(), &policy)
            };
            assert_eq!(
                result.as_ref().map(|_| ()).map_err(String::as_str),
                expected,
                "{prefix} {text}"
            );
        }
    };
    let law = "for x,y being set st (ex a being set st a in z & x in a) &
        (ex b being set st b in z & y in b) holds x = y";
    let left = "(ex c being set st c in z & s in c)";
    let right = "(ex d being set st d in z & t in d)";
    let goal = format!("for s,t being set st {left} & {right} holds s = t");
    let unproved = Err("kernel.theorem.unproved");
    let project = format!("theorem Project: for z,w being set st z = z & ({law}) holds {goal};");
    check(&project.replace("z = z & ", ""), Ok(()));
    check(&project, Ok(()));
    check(&project.replace("z = z", "z in w & z <> w"), Ok(()));
    // The outer goal has one more binder. Keep the law for the inner goal.
    check(
        &project.replace(
            "holds for s,t",
            "holds for r being set st r in w holds for s,t",
        ),
        Ok(()),
    );
    check(
        &project
            .replace("a in z & x in a", "a in x")
            .replace("b in z & y in b", "b in y")
            .replace("c in z & s in c", "c in s")
            .replace("d in z & t in d", "d in t"),
        Ok(()),
    );
    for bad in [
        project
            .replace("c in z", "c in w")
            .replace("d in z", "d in w"),
        project.replace("d in z", "d in s"),
        project.replace("d in z & t in d", "z in d & d in t"),
        project.replace(&format!("{left} & "), ""),
        project.replace(&format!(" & {right}"), ""),
        project.replace(
            law,
            "for x,y being set st (ex a being set st a in z & x in a & y in a) holds x = y",
        ),
        project.replace("z = z &", "z in w or"),
        project.replace("z = z &", "z in w implies"),
        project.replace("z = z &", "for v being set st v in w holds"),
    ] {
        check(&bad, unproved);
    }

    let prefix = "
        definition let z,r be set; pred Value: value(z,r) means r = z; end;
        definition let z be set; pred UniqueDef: unique_value(z) means
          for x,y being set st (ex a being set st value(z,a) & value(a,x)) &
            (ex b being set st value(z,b) & value(b,y)) holds x = y; end;
        theorem Some: for z being set holds ex r being set st
          ex a being set st value(z,a) & value(a,r)
        proof let z be set; take z; take z; thus thesis by Value; end;
        theorem Only: for z being set holds unique_value(z) by UniqueDef, Value;";
    check(prefix, Ok(()));
    check(
        &prefix.replace("take z; take z;", "take {}; take z;"),
        unproved,
    );
    check(
        &prefix.replace("take z; take z;", "take z; take {};"),
        unproved,
    );
    let expanded = format!(
        "{prefix}
        theorem Expanded: for z being set holds for s,t being set st
          (ex c being set st value(z,c) & value(c,s)) &
          (ex d being set st value(z,d) & value(d,t)) holds s = t by Only, UniqueDef;"
    );
    check(&expanded, Ok(()));
    check(&expanded.replace("Only, ", ""), unproved);
    check(&expanded.replace(", UniqueDef", ""), unproved);
    let proof = "proof Law: (unique_value(z)) proof thus thesis by Only; end;
          thus thesis by Law, UniqueDef; end";
    let definition = format!(
        "{prefix}
        definition let z be set;
          func Pick: pick(z) -> set means ex a being set st value(z,a) & value(a,it);
          existence by Some;
          uniqueness {proof};
        end;"
    );
    check(&definition, Ok(()));
    check(
        &format!(
            "{definition}
        theorem Use: for z being set holds pick(z) = z by Pick, Value;"
        ),
        Ok(()),
    );
    for bad in [
        definition.replace("existence by Some;", ""),
        definition
            .replace("by Some", "by Only")
            .replace(proof, "by Some"),
    ] {
        check(&bad, Err("kernel.definition.existence"));
    }
    for bad in [
        definition.replace("by Law, UniqueDef", "by UniqueDef"),
        definition.replace("by Law, UniqueDef", "by Law"),
        definition.replace(proof, "by Only"),
        definition.replace(proof, "by Some"),
        definition.replace(&format!("uniqueness {proof};"), ""),
    ] {
        check(&bad, Err("kernel.definition.uniqueness"));
    }
}

// EN §§11.2–4, 12.3–6, 16.5.1. Replay the original body once, even through a diamond.
#[test]
fn imported_theorems_require_the_public_checked_original() {
    use mizar_checker::source_sequent::check_imported_definitions;
    let w = Workspace::new();
    let path = "app/src/laws.miz";
    let law = "theorem Pick: for x being set holds ex y being set st y = x
        proof let x be set; take x; thus thesis; end;";
    let client = "import .laws, .face as F;
        theorem Copy: for a being set holds ex b being set st b = a by F.Pick;";
    w.write("app/src/face.miz", "import .laws; export laws;");
    let check = |graph: &ModuleResolver| {
        check_imported_registration_views(graph, snapshot(), &VerifierPolicy::release())
    };
    for prefix in ["", "public "] {
        w.write(path, &format!("{prefix}{law}"));
        for text in [client.to_owned(), client.replace("F.Pick", "Pick")] {
            let cold = predicate_client(&w, &text);
            let warm = w.load(&text, &saved_summaries(&cold)).unwrap();
            for graph in [&cold, &warm] {
                check_module_references(graph).unwrap();
                let sequence = check_imported_definitions(graph).unwrap();
                let [producer, goal] = sequence.items() else {
                    panic!("one original")
                };
                assert_eq!(producer.symbol.module().path().as_str(), "laws");
                assert!(sequence.proof(0).is_some());
                assert_eq!(goal.citations, [0]);
                assert!(check(graph).unwrap().is_empty());
            }
        }
    }
    w.write(path, law);
    let graph = predicate_client(&w, client);
    let saved = saved_summaries(&graph);
    w.write(path, &law.replace("take x", "take {}"));
    assert_eq!(check(&graph).unwrap_err(), "proof.registration.stale");
    assert_eq!(w.load(client, &saved).unwrap_err(), "summary.stale-source");
    let trivial = client.replace("ex b being set st b = a", "a = a");
    assert_eq!(
        check(&predicate_client(&w, &trivial)).unwrap_err(),
        "kernel.theorem.unproved"
    );
    for modifier in ["open", "draft", "private"] {
        w.write(path, &format!("{modifier} {law}"));
        assert_eq!(
            check(&predicate_client(&w, client)).unwrap_err(),
            "checker.definition.citation"
        );
    }
    w.write(path, law);
    w.write("app/src/other.miz", law);
    let both = client.replace(".laws,", ".other,");
    assert!(check(&predicate_client(&w, &both)).unwrap().is_empty());
    reject_predicate(
        &w,
        &both.replace("F.Pick", "Pick"),
        "name.ambiguous: Pick",
        "checker.definition.ambiguous",
    );
    let local = format!(
        "import .laws; {law} theorem Here: for a being set holds ex b being set st b = a by Pick;"
    );
    let sequence = predicate_client(&w, &local);
    let seq = check_imported_definitions(&sequence).unwrap();
    assert_eq!(seq.items()[2].citations, [1]);
    assert!(check(&sequence).unwrap().is_empty());
    w.write("app/src/face.miz", "import .laws;");
    assert_eq!(
        check(&predicate_client(&w, &both)).unwrap_err(),
        "checker.definition.citation"
    );
}

// EN §§5.8, 9.9, 16.3–5. A complete instance includes each argument and hypothesis.
#[test]
fn imported_structure_theorem_keeps_the_actual_tuple() {
    let w = Workspace::new();
    let producer = "definition struct Pair where field key -> set; field val -> set; end; end;
        definition let A,B be Pair; let x be set;
        pred AtDef: at_key(A,B,x) means A.key = B.val & B.val = x; end;
        theorem Read: for A,B being Pair holds for x being set st
          (at_key A,B,x) holds A.key = B.val & B.val = x by AtDef;";
    w.write("app/src/laws.miz", producer);
    let claim = "import .laws; theorem Copy: for b,a being Pair holds for y being set st
         (at_key b,a,y) holds b.key = a.val & a.val = y by Read;";
    let check = |text: &str| {
        let graph = predicate_client(&w, text);
        check_module_references(&graph).unwrap();
        check_imported_registration_views(&graph, snapshot(), &VerifierPolicy::release())
    };
    assert!(check(claim).unwrap().is_empty());
    for bad in [
        claim.replace("b.key", "a.key"),
        claim.replace("by Read", ""),
        claim.replace(" st\n         (at_key b,a,y)", ""),
        claim.replace("b,a,y", "a,b,y"),
    ] {
        assert_eq!(check(&bad).unwrap_err(), "kernel.theorem.unproved", "{bad}");
    }
}

// EN §§16.5, 20.4.2, 20.13.3. No path premise or successful execution is required
// for an instance true at every valuation. No enclosing program fact follows.
#[test]
fn algorithm_assertion_replays_one_complete_imported_instance() {
    use mizar_proof::status::check_assertion_instance;
    use mizar_syntax::SurfaceNodeKind as K;
    let w = Workspace::new();
    let producer = "definition func Empty: zero -> set equals {}; end;
        definition let a,b be set; func First: first(a,b) -> set equals a; end;
        definition let a,b be set; func Last: last_of(a,b) -> set equals b; end;
        theorem Same: for x being set holds first(x,x) = last_of(x,x) by First, Last;
        theorem Guarded: for x being set st x = zero holds first(x,x) = zero by First;";
    let path = "app/src/laws.miz";
    w.write(path, producer);
    let client = "import .laws as L;
        definition let x,y be set; algorithm select(x,y) -> set do
        var v := y;
        if x = y do v := x; assert first(v,v) = last_of(v,v) by L.Same; end;
        return v; end; end;";
    let check = |graph: &ModuleResolver| {
        let (entry, _) = graph.source(graph.entry()).unwrap();
        let site = entry
            .arena()
            .iter()
            .find(|(_, n)| n.kind() == &K::AssertStatement)
            .unwrap()
            .0;
        check_assertion_instance(graph, snapshot(), &VerifierPolicy::release(), site)
    };
    let fresh = |text: &str| check(&predicate_client(&w, text));
    fresh(client).unwrap();
    let args = client.replace("v,v", "x,x");
    fresh(&args).unwrap();
    for bad in [
        args.replace("x,x", "x,y"),
        client.replace(" = last_of(v,v)", " <> last_of(v,v)"),
        client.replace(" = last_of(v,v) by L.Same", " = zero by Guarded"),
    ] {
        assert_eq!(fresh(&bad).unwrap_err(), "kernel.theorem.unproved", "{bad}");
    }
    let shape = "subset.source.unsupported_or_inconsistent";
    w.write("app/src/hidden.miz", "import .laws;");
    for (bad, reason) in [
        (client.replace(" by L.Same", ""), shape),
        (client.replace("L.Same", "L.Same, Guarded"), shape),
        (
            client.replace(" = last_of(v,v)", " = last_of(v,v) & x = y"),
            shape,
        ),
        (
            client.replace("L.Same", "L.Missing"),
            "name.unresolved: L.Missing",
        ),
        (
            client.replace(".laws as L", ".laws, .hidden as L"),
            "name.unresolved: L.Same",
        ),
        (
            client.replace("first(v,v)", "first(v,absent)"),
            "checker.operand-type",
        ),
        (
            client
                .replace("first(v,v)", "first(v,future)")
                .replace("L.Same;", "L.Same; var future := y;"),
            "checker.operand-type",
        ),
    ] {
        assert_eq!(fresh(&bad).unwrap_err(), reason, "{bad}");
    }
    let graph = predicate_client(&w, client);
    let warm = w.load(client, &saved_summaries(&graph)).unwrap();
    check(&warm).unwrap();
    w.write("app/src/client.miz", &args);
    assert_eq!(check(&warm).unwrap_err(), "proof.registration.stale");
    w.write("app/src/client.miz", client);
    w.write(
        path,
        &producer.replace("let a,b be set", "let a,b be object"),
    );
    assert_eq!(fresh(client).unwrap_err(), "checker.operand-type");
    w.write(path, &producer.replace("theorem Same", "open theorem Same"));
    assert_eq!(check(&graph).unwrap_err(), "proof.registration.stale");
    assert_eq!(fresh(client).unwrap_err(), "checker.definition.citation");
    w.write(
        path,
        &producer.replace(" = last_of(x,x)", " <> last_of(x,x)"),
    );
    assert_eq!(
        fresh(&client.replace(" = last_of(v,v)", " <> last_of(v,v)")).unwrap_err(),
        "kernel.theorem.unproved"
    );
}

// EN §§14.5.3, 20.1.4, 20.4.2, 20.13.3. Select the final checkpoint only.
#[test]
fn algorithm_assertion_tracks_the_written_value() {
    use mizar_proof::status::check_assertion_instance;
    use mizar_syntax::SurfaceNodeKind as K;
    let w = Workspace::new();
    w.write(
        "app/src/laws.miz",
        "definition func Empty: zero -> set equals {}; end;
         definition let x be set; func BoxDef: boxed(x) -> set equals {x}; end;
         theorem Refl: for x being set holds boxed(x) = boxed(x) by BoxDef;
         theorem Nonzero: for x being set holds boxed(x) <> zero
         proof
           let x be set;
           Entry: (ex r being set st r = boxed(x) & x in r)
           proof
             take {x};
             thus thesis by BoxDef;
           end;
           Void: (boxed(x) = zero implies ex r being set st r = zero & x in r)
           proof
             assume Same: boxed(x) = zero;
             take boxed(x);
             thus thesis by Entry, Same;
           end;
           thus thesis by Void, Empty;
         end;
         definition let x,v be set;
           func Written: written(x,v) -> set means
             for z being object holds z in it iff z = v & v = boxed(x);
         end;
         definition let k,x,y,v be set;
           func Binding: binding(k,x,y,v) -> set means
             for z being object holds z in it iff z = v &
               ((k = zero & v = x) or (k <> zero & v = y));
         end;",
    );
    let check = |body: &str| {
        let client = format!(
            "import .laws;
            definition let k,x,y be set; algorithm select(k,x,y) -> set do
            {body} return x; end; end;"
        );
        let graph = predicate_client(&w, &client);
        check_module_references(&graph).unwrap();
        let (source, _) = graph.source(graph.entry()).unwrap();
        let site = source
            .arena()
            .iter()
            .filter(|(_, n)| n.kind() == &K::AssertStatement)
            .last()
            .unwrap()
            .0;
        check_assertion_instance(&graph, snapshot(), &VerifierPolicy::release(), site)
    };
    let direct = "var v := y; assert boxed(x) <> zero by Nonzero;
        v := boxed(x); assert v <> zero;";
    check(direct).unwrap();
    check(&direct.replace("boxed(x)", "boxed(v)")).unwrap();
    let equality = "var v := y; assert boxed(x) = boxed(x) by Refl;
        v := boxed(x); assert v = boxed(x);";
    check(equality).unwrap();
    let written = "var v := y; v := boxed(x); assert v in written(x,v) by Written;";
    check(written).unwrap();
    check(&direct.replace(
        "assert v <>",
        "assert v in written(x,v) by Written; assert v <>",
    ))
    .unwrap();
    // The input k = zero and x <> y distinguishes the two serials.
    let selection = "var v := y; if k = zero do v := x; end;
        assert v in binding(k,x,y,v) by Binding;";
    check(selection).unwrap();

    for bad in [
        // The right side after this write denotes boxed(boxed(old v)).
        equality.replace("boxed(x)", "boxed(v)"),
        direct.replace("v := boxed(x)", "v := zero"),
        direct.replace("v := boxed(x)", "v := boxed(y)"),
        direct.replace("<> zero", "= zero"),
        direct.replace("assert v <>", "assert v = zero; assert v ="),
        written.replace("v := boxed(x)", "v := zero"),
        written.replace("written(x,v)", "written(y,v)"),
        selection.replace("v := y", "v := x"),
        selection.replace("v := x", "v := y"),
        selection
            .replace("v := y", "v := x")
            .replace("do v := x", "do v := y"),
    ] {
        assert_eq!(check(&bad).unwrap_err(), "kernel.theorem.unproved", "{bad}");
    }
    for bad in [
        direct.replace(" by Nonzero", ""),
        direct.replace("var v", "const v"),
        direct.replace("assert v", "assert x"),
        direct.replace("assert v <>", "v := zero; assert v <>"),
        direct.replace("assert v <>", "if k = x do v := zero; end; assert v <>"),
        written.replace("by Written", "by BoxDef"),
        selection.replace("if k", "v := x; if k"),
    ] {
        assert_eq!(
            check(&bad).unwrap_err(),
            "subset.source.unsupported_or_inconsistent",
            "{bad}"
        );
    }
}

// EN §§14.2–4, 20.1.3–4, 20.4.2, 20.13.3. Collection alone never closes a site.
fn check_last_assertion(w: &Workspace, client: &str, expected: Result<(), &str>) {
    use mizar_checker::source_sequent::check_assertion_instance;
    use mizar_syntax::SurfaceNodeKind as K;
    let graph = predicate_client(w, client);
    let (source, _) = graph.source(graph.entry()).unwrap();
    let site = source
        .arena()
        .iter()
        .filter(|(_, n)| n.kind() == &K::AssertStatement)
        .last()
        .unwrap()
        .0;
    let sequence = check_assertion_instance(&graph, site).unwrap();
    assert!(sequence.assertion().is_some());
    assert_eq!(
        mizar_proof::status::check_assertion_instance(
            &graph,
            snapshot(),
            &VerifierPolicy::release(),
            site
        ),
        expected.map_err(str::to_owned),
        "{client}"
    );
}

#[test]
fn algorithm_assertion_uses_proved_local_facts() {
    let w = Workspace::new();
    w.write(
        "app/src/laws.miz",
        "
        definition let x,y be set; pred Binding: bound(x,y) means x = y; end;
        theorem Same: for x being set holds (bound x,x) by Binding;
        theorem Copy: for x,y being set st x = y holds (bound x,y) by Binding;
        definition let k,x,y be set;
          func Selected: selected(k,x,y) -> set means
            for z being object holds z in it iff (k = x & z = x) or (k <> x & z = y);
        end;
        definition let p,r be set;
          func Written: written(p,r) -> set means
            for z being object holds z in it iff z = r & r = p;
        end;
        definition let k,x,y,r be set;
          pred Linked: linked(k,x,y,r) means ex p being set st
            (bound x,x) & p in selected(k,x,y) & r in written(p,r);
        end;
        theorem Join: for k,x,y,p,r being set st
            (bound x,x) & p in selected(k,x,y) & r in written(p,r)
          holds (linked k,x,y,r)
        proof
          let k,x,y,p,r be set;
          assume Input: (bound x,x) & p in selected(k,x,y) & r in written(p,r);
          Witness: (ex q being set st (bound x,x) & q in selected(k,x,y) & r in written(q,r))
          proof take p; thus thesis by Input; end;
          thus thesis by Witness, Linked;
        end;",
    );
    let check = |body: &str, expected| {
        check_last_assertion(
            &w,
            &format!(
                "import .laws as L;
            definition let k,x,y be set; algorithm decide(k,x,y) -> set do
            {body} return x; end; end;"
            ),
            expected,
        );
    };
    let unproved = Err("kernel.theorem.unproved");
    check("assert (bound x,x) by L.Same;", Ok(()));
    check("assert (bound x,y) by L.Same;", unproved);
    check("assert (bound x,y) by L.Copy;", unproved);
    check(
        "assert x = y by L.Same; assert (bound x,y) by L.Copy;",
        unproved,
    );
    let via = "var row := y; assert (bound x,x) by L.Same;
        var p := y; if k = x do p := x; end;
        assert p in selected(k,x,y) by Selected;
        row := p; assert row in written(p,row) by Written;
        assert (linked k,x,y,row) by L.Join;";
    check(via, Ok(()));
    // A failed, unrelated statement cannot make the local context explode.
    check(
        &via.replace("assert (linked", "assert x = y by L.Same; assert (linked"),
        Ok(()),
    );
    for bad in [
        via.replace("assert (bound x,x) by L.Same;", ""),
        via.replace("assert p in selected(k,x,y) by Selected;", ""),
        via.replace("assert row in written(p,row) by Written;", ""),
        via.replace("row := p;", "row := y;"),
        via.replace("row := p;", "p := y; row := p;"),
        via.replace("assert (linked", "row := y; assert (linked"),
        via.replace("p := x;", "p := y;"),
        via.replace("var p := y", "var p := x"),
    ] {
        check(&bad, unproved);
    }
}

#[test]
fn algorithm_assertion_preserves_captured_fields() {
    let w = Workspace::new();
    w.write(
        "app/src/laws.miz",
        "
        definition struct Input where field nodes -> set; field tokens -> set; end; end;
        definition let x,y be set; func Read: read(x,y) -> set equals {x,{y}}; end;
        definition let x be set; func Tag: tag(x) -> set equals x; end;
        definition let x,y be set; pred Match: same(x,y) means x = y; end;
        theorem Same: for x,y being set st x = y holds (same x,y) by Match;",
    );
    let client = "import .laws;
        definition let I be Input; let x,y be set; algorithm decide(I,x,y) -> set do
        var t := x; const k := tag(read(I.nodes,t));
        assert k = tag(read(I.nodes,t)); return x; end; end;";
    let unproved = Err("kernel.theorem.unproved");
    check_last_assertion(&w, client, Ok(()));
    for bad in [
        client.replacen("I.nodes", "I.tokens", 1),
        client.replacen("read(I.nodes,t)", "read(t,I.nodes)", 1),
        client.replace("assert k", "t := y; assert k"),
    ] {
        check_last_assertion(&w, &bad, unproved);
    }
    let named = client.replace(
        "k = tag(read(I.nodes,t));",
        "(same k,tag(read(I.nodes,t))) by Same;",
    );
    check_last_assertion(&w, &named, Ok(()));
    check_last_assertion(&w, &named.replace("tag(read(I.nodes,t))", "x"), Ok(()));
    check_last_assertion(&w, &named.replacen("I.nodes", "I.tokens", 1), unproved);
}

#[test]
fn algorithm_assertion_checks_quantifier_scope() {
    let w = Workspace::new();
    w.write(
        "app/src/laws.miz",
        "
        definition let x,y be set; pred Match: same(x,y) means x = y; end;
        definition let x be set; algorithm identity(x) -> set do return x; end; end;
        theorem Witness: ex x being set st (same x,x)
        proof take {}; thus thesis by Match; end;
        theorem Guarded: for x,y being set st x = y holds (same x,y) by Match;",
    );
    let check = |claim: &str, expected| {
        check_last_assertion(
            &w,
            &format!(
                "import .laws;
            definition let a be set; algorithm decide(a) -> set do
            assert {claim}; return a; end; end;"
            ),
            expected,
        );
    };
    let unproved = Err("kernel.theorem.unproved");
    check("ex w being set st (same w,w) by Witness", Ok(()));
    // The witness must meet the entire claim at the free input.
    check("ex w being set st (same a,w) & w <> a by Witness", unproved);
    check("for w being set holds (same w,w) by Witness", unproved);
    check("for w being set holds (same w,w) by Match", Ok(()));
    check("for w being set holds (same w,a) by Match", unproved);
    check(
        "for u,v being set st u = v holds (same u,v) by Guarded",
        Ok(()),
    );
    check(
        "for u,v being set st u = a holds (same u,v) by Guarded",
        unproved,
    );
    check("for u,v being set holds (same u,v) by Guarded", unproved);
}

// EN §§12.6.1, 20.4.2. One original, two obligations and two different goals.
#[test]
fn linked_assertions_keep_separate_goals_and_release_checks() {
    use mizar_checker::source_sequent::{DefinitionRole, check_assertion_instance};
    use mizar_syntax::SurfaceNodeKind as K;
    let w = Workspace::new();
    let data = "definition let x,y be set; pred Match: same(x,y) means x = y; end;
        definition let x be set; algorithm identity(x) -> set do
        assert x = x; assert x = x; return x; end; end;";
    w.write("app/src/data.miz", data);
    w.write(
        "app/src/laws.miz",
        "import .data;
        theorem Guarded: for x,y being set st x = y holds (same x,y) by Match;",
    );
    let facade = "import .laws; export laws;";
    w.write("app/src/facade.miz", facade);
    let client = "import .data, .facade as L;
        definition let a be set; algorithm decide(a) -> set do
        assert for u,v being set st u = v holds (same u,v) by L.Guarded;
        assert for u,v being set holds (same u,v) by L.Guarded; return a; end; end;";
    let cold = predicate_client(&w, client);
    let warm = w.load(client, &saved_summaries(&cold)).unwrap();
    let summaries = |graph: &ModuleResolver| {
        std::iter::once(graph.summary())
            .chain(graph.imports().summaries())
            .map(|s| mizar_artifact::module_summary::write_module_summary(s).unwrap())
            .collect::<Vec<_>>()
    };
    let bytes = summaries(&cold);
    assert_eq!(bytes, summaries(&warm));
    for view in cold.import_views() {
        assert_eq!(cold.source(view.module()), warm.source(view.module()));
    }
    let policy = VerifierPolicy::release();
    let check = |graph: &ModuleResolver, index: usize, policy: &VerifierPolicy| {
        let (entry, _) = graph.source(graph.entry()).unwrap();
        let mut sites = entry
            .arena()
            .iter()
            .filter(|(_, n)| n.kind() == &K::AssertStatement)
            .collect::<Vec<_>>();
        sites.sort_by_key(|(_, n)| match n.origin().anchor() {
            mizar_session::SourceAnchor::Range(r) => r.start,
            _ => panic!("missing assertion range"),
        });
        assert_eq!(sites.len(), 2);
        let site = sites[index].0;
        let sequence = check_assertion_instance(graph, site).unwrap();
        assert_eq!(
            sequence
                .items()
                .iter()
                .filter(|row| row.kind == DefinitionRole::Assertion)
                .count(),
            2
        );
        mizar_proof::status::check_assertion_instance(graph, snapshot(), policy, site)
    };
    for (graph, order) in [(&cold, [0, 1, 0]), (&warm, [1, 0, 1])] {
        for index in order {
            let expected = if index == 0 {
                Ok(())
            } else {
                Err("kernel.theorem.unproved".to_owned())
            };
            assert_eq!(check(graph, index, &policy), expected);
        }
        let wrong = policy.clone().with_checker_schema_version(2);
        assert_eq!(
            check(graph, 0, &wrong).unwrap_err(),
            "proof.definition.policy"
        );
        assert_eq!(summaries(graph), bytes);
    }
    let stale = "proof.registration.stale";
    let foreign = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        "05".repeat(32)
    ))
    .unwrap();
    let (entry, _) = cold.source(cold.entry()).unwrap();
    let site = entry
        .arena()
        .iter()
        .find(|(_, n)| n.kind() == &K::AssertStatement)
        .unwrap()
        .0;
    assert_eq!(
        mizar_proof::status::check_assertion_instance(&cold, foreign, &policy, site).unwrap_err(),
        stale
    );
    w.write("app/src/facade.miz", "import .laws;");
    assert_eq!(check(&warm, 0, &policy).unwrap_err(), stale);
    w.write("app/src/facade.miz", facade);
    w.write(
        "app/src/data.miz",
        &data.replace("assert x = x; return", "assert x <> x; return"),
    );
    assert_eq!(check(&cold, 0, &policy).unwrap_err(), stale);
    let edited = w.load(client, &BTreeMap::new()).unwrap();
    assert_eq!(
        cold.summary().interface_hash,
        edited.summary().interface_hash
    );
    for index in [1, 0] {
        assert_eq!(
            check(&edited, index, &policy).unwrap_err(),
            "kernel.assertion.unproved"
        );
    }
    w.write("app/Cargo.toml", "");
    assert_eq!(check(&edited, 0, &policy).unwrap_err(), stale);
}

// EN §§12.1, 14.4, 16.5, 20.4.2. Formal #110 and #112, comparison/citations.sh.
#[test]
fn quantified_assertion_combines_public_citations() {
    let w = Workspace::new();
    let same = "definition let x, y be set; pred SameDef: same(x, y) means x = y; end;";
    let full = "for x, y being set st x = y holds (same x, y)";
    let laws = format!("{same} theorem AllSame: {full} by SameDef;");
    w.write("app/src/laws.miz", &laws);
    let client = |goal: &str, refs: &str| {
        format!(
            "import .laws; definition let t be set; algorithm point(t) -> set do
            assert {goal} by {refs}; return t; end; end;"
        )
    };
    check_last_assertion(&w, &client(full, "AllSame"), Ok(()));
    let live = "for x being set st x = t holds (same x, t)";
    let unproved = Err("kernel.theorem.unproved");
    for refs in ["SameDef, AllSame", "AllSame, SameDef"] {
        check_last_assertion(&w, &client(full, refs), Ok(()));
        check_last_assertion(&w, &client(live, refs), Ok(()));
        check_last_assertion(
            &w,
            &client("for x being set holds (same x, t)", refs),
            unproved,
        );
    }
    check_last_assertion(
        &w,
        &client("for x, y being set holds (same x, y)", "AllSame, AllSame"),
        unproved,
    );
    w.write("app/src/laws.miz", &laws.replace("st x = y", "st x <> y"));
    for refs in ["SameDef, AllSame", "AllSame, SameDef"] {
        check_last_assertion(&w, &client(full, refs), unproved);
    }

    w.write(
        "app/src/laws.miz",
        &format!(
            "{same}
        definition let x, y be set; pred TwinDef: twin(x, y) means x = y; end;"
        ),
    );
    let bridge = "for x, y being set st (same x, y) holds (twin x, y)";
    for refs in ["SameDef", "TwinDef"] {
        check_last_assertion(&w, &client(bridge, refs), unproved);
    }
    for refs in ["SameDef, TwinDef", "TwinDef, SameDef"] {
        check_last_assertion(&w, &client(bridge, refs), Ok(()));
    }
}

// EN §§14.7.5, 16.5, 20.4.2. Extra citations must not enable projection.
#[test]
fn quantified_assertion_projects_a_whole_universal_conjunct() {
    let w = Workspace::new();
    let definitions = "definition let z,r be set; pred Value: value(z,r) means r = z; end;
        definition let r be set; pred Zero: iszero(r) means r = {}; end;
        theorem ExtraLaw: for w being set holds w = w by Value;";
    let law = "for x,y being set st (ex a being set st iszero(a) & value(a,x)) &
        (ex b being set st iszero(b) & value(b,y)) holds x = y";
    let left = "(ex c being set st iszero(c) & value(c,s))";
    let right = "(ex d being set st iszero(d) & value(d,r))";
    let client = |guard: &str, refs: &str| {
        format!(
            "import .laws; definition let t be set; algorithm point(t) -> set do
            assert for s,r being set st {guard} holds s = r by {refs}; return t; end; end;"
        )
    };
    let both = format!("{left} & {right}");
    let unproved = Err("kernel.theorem.unproved");
    let producer = |body: &str| {
        w.write(
            "app/src/laws.miz",
            &format!("{definitions} theorem Joint: {body} by Value, Zero;"),
        );
    };
    producer(&format!("(for v being set holds value(v,v)) & ({law})"));
    for refs in [
        "Joint",
        "Joint, Joint",
        "Joint, ExtraLaw",
        "ExtraLaw, Joint",
    ] {
        check_last_assertion(&w, &client(&both, refs), Ok(()));
    }
    check_last_assertion(&w, &client(&both, "ExtraLaw"), unproved);
    for guard in [left, right] {
        check_last_assertion(&w, &client(guard, "Joint"), unproved);
    }
    producer(&format!("(for v being set holds value(v,v)) or ({law})"));
    check_last_assertion(&w, &client(&both, "Joint"), unproved);
}

#[test]
fn quantified_assertion_preserves_public_citation_sites() {
    use mizar_checker::source_sequent::{DefinitionRole, check_assertion_instance};
    use mizar_resolve::env::Visibility;
    use mizar_syntax::SurfaceNodeKind as K;
    let w = Workspace::new();
    w.write(
        "app/src/lefts.miz",
        "definition let x be set; pred LeftDef: leftp(x) means x = x; end;
        theorem Left: for x being set holds (leftp x) by LeftDef;",
    );
    w.write(
        "app/src/rights.miz",
        "definition let x be set; pred RightDef: rightp(x) means x = x; end;
        theorem Right: for x being set holds (rightp x) by RightDef;",
    );
    w.write("app/src/facade.miz", "import .lefts; export lefts;");
    let client = |refs: &str| {
        format!(
            "import .lefts as L, .rights as R, .facade as F;
        definition let t be set; algorithm point(t) -> set do
        assert for w being set holds (leftp w) & (rightp w) by {refs}; return t; end; end;"
        )
    };
    for refs in ["L.LeftDef", "R.RightDef", "L.Left", "R.Right"] {
        check_last_assertion(&w, &client(refs), Err("kernel.theorem.unproved"));
    }
    for (refs, order) in [
        ("L.LeftDef, R.RightDef", &[0, 2][..]),
        ("R.RightDef, L.LeftDef", &[2, 0]),
        ("L.Left, R.Right", &[1, 3]),
        ("R.Right, L.Left", &[3, 1]),
        ("L.LeftDef, R.Right", &[0, 3]),
        ("R.Right, L.LeftDef", &[3, 0]),
        ("F.LeftDef, RightDef, L.LeftDef, F.LeftDef", &[0, 2, 0, 0]),
    ] {
        let text = client(refs);
        let cold = predicate_client(&w, &text);
        let warm = w.load(&text, &saved_summaries(&cold)).unwrap();
        for graph in [&cold, &warm] {
            let (source, _) = graph.source(graph.entry()).unwrap();
            let site = source
                .arena()
                .iter()
                .find(|(_, n)| n.kind() == &K::AssertStatement)
                .unwrap()
                .0;
            let sequence = check_assertion_instance(graph, site).unwrap();
            assert_eq!(sequence.items().len(), 4);
            assert_eq!(sequence.assertion().unwrap().0, order[0]);
            let uses = sequence.assertion_citations();
            assert_eq!(uses.len(), order.len());
            let mut end = 0;
            for (((at, origin, slot), expected), spelling) in
                uses.iter().zip(order).zip(refs.split(", "))
            {
                assert_eq!(slot, expected);
                let row = &sequence.items()[*slot];
                let kind = if spelling.ends_with("Def") {
                    DefinitionRole::Predicate
                } else {
                    DefinitionRole::Theorem
                };
                assert_eq!(row.kind, kind);
                assert_eq!(origin.visibility(), Visibility::Public);
                assert_eq!(origin.symbol(), &row.symbol);
                assert_eq!(row.symbol.module().package(), graph.entry().package());
                assert_eq!(
                    row.symbol.module().path().as_str(),
                    ["lefts", "rights"][*slot / 2]
                );
                assert_eq!(at.spelling(), spelling);
                let range = at.range();
                assert_eq!(range.source_id, source.source_id());
                assert!(range.start > end);
                assert_eq!(&text[range.start..range.end], spelling);
                end = range.end;
            }
            mizar_proof::status::check_assertion_instance(
                graph,
                snapshot(),
                &VerifierPolicy::release(),
                site,
            )
            .unwrap();
        }
    }
}

#[test]
fn quantified_assertion_checks_even_unused_public_citations() {
    use mizar_checker::source_sequent::check_assertion_instance;
    use mizar_syntax::SurfaceNodeKind as K;
    let w = Workspace::new();
    let laws = "definition let x, y be set; pred SameDef: same(x, y) means x = y; end;
        theorem AllSame: for x, y being set st x = y holds (same x, y) by SameDef;";
    let peer = laws
        .replace("SameDef", "OtherDef")
        .replace("same(", "twin(")
        .replace("(same ", "(twin ");
    w.write("app/src/laws.miz", laws);
    let client = "import .laws as L, .peer as O;
        definition let t be set; algorithm point(t) -> set do
        assert for x, y being set st x = y holds (same x, y) by REFS; return t; end; end;";
    let check = |producer: &str, caller: &str, extra: &str, expected: Result<(), &str>| {
        w.write("app/src/peer.miz", producer);
        for refs in [format!("L.AllSame, {extra}"), format!("{extra}, L.AllSame")] {
            let text = caller.replace("REFS", &refs);
            let graph = predicate_client(&w, &text);
            let (source, _) = graph.source(graph.entry()).unwrap();
            let site = source
                .arena()
                .iter()
                .find(|(_, n)| n.kind() == &K::AssertStatement)
                .unwrap()
                .0;
            if expected.is_ok() {
                assert_eq!(
                    mizar_core::elaborator::lower_set_module(&graph, &[]).unwrap_err(),
                    "algorithms.unsupported_source_types"
                );
            }
            let result = check_assertion_instance(&graph, site).map(|sequence| {
                assert_eq!(sequence.source().module().path().as_str(), "laws");
                let uses = sequence.assertion_citations();
                assert_eq!(uses.len(), 2);
                for ((at, origin, _), spelling) in uses.iter().zip(refs.split(", ")) {
                    assert_eq!(at.spelling(), spelling);
                    let owner = if spelling == "L.AllSame" {
                        "laws"
                    } else {
                        "peer"
                    };
                    assert_eq!(origin.symbol().module().path().as_str(), owner);
                }
            });
            let collection = expected.or_else(|reason| {
                if reason.starts_with("kernel.")
                    || reason == "checker.registration.unsupported_view"
                {
                    Ok(())
                } else {
                    Err(reason)
                }
            });
            assert_eq!(result, collection.map_err(str::to_owned), "{text}");
            assert_eq!(
                mizar_proof::status::check_assertion_instance(
                    &graph,
                    snapshot(),
                    &VerifierPolicy::release(),
                    site
                ),
                expected.map_err(str::to_owned),
                "{text}"
            );
        }
    };
    check(&peer, client, "O.AllSame", Ok(()));
    for refs in ["O.AllSame, O.OtherDef", "O.OtherDef, O.AllSame"] {
        check_last_assertion(
            &w,
            &client.replace("REFS", refs),
            Err("kernel.theorem.unproved"),
        );
    }
    let citation = Err("checker.definition.citation");
    check(&peer, client, "AllSame", Err("name.ambiguous: AllSame"));
    check(&peer, client, "O.Lost", Err("name.unresolved: O.Lost"));
    check(
        &peer.replace("theorem", "private theorem"),
        client,
        "O.AllSame",
        Err("name.private: AllSame"),
    );
    check(
        &peer.replace(" by OtherDef", ""),
        client,
        "O.AllSame",
        citation,
    );
    check(
        "definition let x be set; func IdDef: copy(x) -> set equals x; end;",
        client,
        "O.IdDef",
        citation,
    );
    check(
        &peer,
        &client.replace(
            "definition let t",
            "definition let u be set; pred LocalDef: here(u) means u = u; end; definition let t",
        ),
        "LocalDef",
        citation,
    );
    check(
        &peer.replace("st x = y", "st x <> y"),
        client,
        "O.AllSame",
        Err("kernel.theorem.unproved"),
    );
    for (condition, error) in [
        ("it <> it", "kernel.definition.existence"),
        ("it = it", "kernel.definition.uniqueness"),
    ] {
        check(
            &format!(
                "definition let t be set; func Unchecked: uncheck(t) -> set means {condition}; end; {peer}"
            ),
            client,
            "O.AllSame",
            Err(error),
        );
    }

    let partial = client.replace(
        "x, y being set st x = y holds (same x, y)",
        "x being set st x = t holds (same x, t)",
    );
    check(
        &peer.replace(" by OtherDef", ""),
        &partial,
        "O.AllSame",
        citation,
    );

    let data = "definition let x be set; algorithm identity(x) -> set do assert x = x; return x; end; end;";
    let unsupported = Err("algorithms.unsupported_source_types");
    // D2 keeps executable staging separate from an individual checkpoint.
    // Only the dependency moves behind an import. Both citation orders must
    // check it before attempting the guarded or unguarded goal.
    let split = format!("import .data; {peer}");
    let unguarded = client.replace(" st x = y", "");
    for (body, caller, expected) in [
        ("assert x = x;", client, Ok(())),
        ("assert x <> x;", client, Err("kernel.assertion.unproved")),
        ("if x = x do assert x <> x; end;", client, unsupported),
        ("assert x = x; const y := x; y := x;", client, unsupported),
        ("assert x = x;", &unguarded, Err("kernel.theorem.unproved")),
        (
            "assert x <> x;",
            &unguarded,
            Err("kernel.assertion.unproved"),
        ),
    ] {
        let algorithm = data.replace("assert x = x;", body);
        check(
            &format!("{peer} {algorithm}"),
            caller,
            "O.AllSame",
            expected,
        );
        w.write(
            "app/src/data.miz",
            &format!("definition let x be set; pred Extra: extra(x) means x = x; end; {algorithm}"),
        );
        check(&split, caller, "O.AllSame", expected);
    }

    // EN §17.8.4. The forwarded peer owns a visible registration. Its rule
    // must not become available to the independently imported laws module.
    let (attrs, rule) = REGISTRATION_RULES.split_once("registration").unwrap();
    w.write("app/src/attrs.miz", attrs);
    w.write("app/src/facade.miz", "import .peer as P; export P;");
    let registered = format!("import .attrs; {peer} registration{rule} {data}");
    let forwarded = client.replace(".peer as O", ".facade as O");
    // Preserve single-citation replay of a source with a private witness.
    w.write("app/src/peer.miz", &peer);
    let local =
        format!("{attrs} definition private cluster Exists: warm set; existence by Warm; end;");
    w.write("app/src/laws.miz", &format!("{laws} {local}"));
    check_last_assertion(&w, &client.replace("REFS", "L.AllSame"), Ok(()));
    w.write("app/src/laws.miz", &format!("{laws} {REGISTRATION_RULES}"));
    check(&format!("{peer} {data}"), &forwarded, "O.AllSame", Ok(()));
    w.write("app/src/laws.miz", laws);
    check(&registered, &forwarded, "O.AllSame", Ok(()));
    let view = "theorem Use: for x being warm set holds x qua lit set = x;";
    w.write("app/src/laws.miz", &format!("import .attrs; {laws} {view}"));
    check(
        &registered,
        &forwarded,
        "O.AllSame",
        Err("checker.registration.unsupported_view"),
    );
    w.write(
        "app/src/laws.miz",
        &format!("import .attrs, .peer; {laws} {view}"),
    );
    check(&registered, &forwarded, "O.AllSame", Ok(()));
}

#[test]
fn quantified_assertion_keeps_versions_branches_and_structures_distinct() {
    let w = Workspace::new();
    w.write(
        "app/src/laws.miz",
        "definition let x, y be set; pred SameDef: same(x, y) means x = y; end;
        theorem AllSame: for x, y being set st x = y holds (same x, y) by SameDef;
        definition struct Input where field value -> set; end; end;
        definition struct Output where field value -> set; end; end;",
    );
    let client = "import .laws;
        definition let I be Input; let J be Output; let t,u be set;
        algorithm point(I,J,t,u) -> set do var v := t;
        assert for x being set st x = v holds (same x, v) by SameDef, AllSame;
        return t; end; end;";
    check_last_assertion(&w, client, Ok(()));
    let fields = client
        .replace("x = v", "x = I.value")
        .replace("x, v", "x, I.value");
    check_last_assertion(&w, &fields, Ok(()));
    let stale = client.replace("st x = v", "st x = t");
    for bad in [
        stale.replace("assert", "v := u; assert"),
        stale.replace("v := t;", "v := u; if u = t do v := t; end;"),
        fields.replace("x, I.value", "x, J.value"),
    ] {
        check_last_assertion(&w, &bad, Err("kernel.theorem.unproved"));
    }
}

// EN §§14.4, 14.7.5, 16.5, 20.4.2. Formal #110, citations.sh.
#[test]
fn algorithm_assertion_partially_specializes_a_universal_theorem() {
    use mizar_syntax::SurfaceNodeKind as K;

    let w = Workspace::new();
    let laws = "definition let x, y be set; pred SameDef: same(x, y) means x = y; end;
        theorem AllSame: for x, y being set st x = y holds (same x, y) by SameDef;
        theorem Chain: for x,y,z being set st x = y & y = z
            holds (same x,y) & (same y,z) by SameDef;
        theorem Nested: for x,y being set st (ex z being set st z = y) & x = y
            holds (same x,y) by SameDef;";
    w.write("app/src/laws.miz", laws);
    let client = |claim: &str| {
        format!(
            "import .laws; definition let t be set; algorithm point(t) -> set do
            assert {claim}; return t; end; end;"
        )
    };
    let live = "for x being set st x = t holds (same x,t) by AllSame";
    let chain = "for u,v being set st u = t & t = v holds (same u,t) & (same t,v) by Chain";
    let nested = "for u being set st (ex w being set st w = t) & u = t holds (same u,t) by Nested";
    for claim in [
        live,
        "for v being set st t = v holds (same t,v) by AllSame",
        chain,
        nested,
    ] {
        check_last_assertion(&w, &client(claim), Ok(()));
    }
    let unproved = Err("kernel.theorem.unproved");
    for claim in [
        live.replace(" st x = t", ""),
        live.replace("x = t", "x <> t"),
        live.replace("for x being set st x = t holds", "ex x being set st"),
        chain.replace(" & t = v", ""),
        chain.replace("same t,v", "same t,u"),
        nested.replace("w = t", "w = w"),
    ] {
        check_last_assertion(&w, &client(&claim), unproved);
    }
    let other = client(live)
        .replace("let t", "let t,s")
        .replace("point(t)", "point(t,s)");
    check_last_assertion(&w, &other.replace("same x,t", "same x,s"), unproved);

    let bad_type = client(live).replace("let t be set", "let t be object");
    let graph = predicate_client(&w, &bad_type);
    let (source, _) = graph.source(graph.entry()).unwrap();
    let (site, _) = source
        .arena()
        .iter()
        .find(|(_, n)| n.kind() == &K::AssertStatement)
        .unwrap();
    assert_eq!(
        mizar_checker::source_sequent::check_assertion_instance(&graph, site).unwrap_err(),
        "checker.operand-type"
    );

    // ExtraLaw does not define same. Each successful pair needs the
    // partially specialized theorem, including inside the nested guard.
    w.write(
        "app/src/laws.miz",
        &format!(
            "{laws} definition let z be set; pred ExtraDef: extra(z) means z = z; end;
            theorem ExtraLaw: for z being set holds (extra z) by ExtraDef;"
        ),
    );
    for (claim, bad) in [
        (live, live.replace(" st x = t", "")),
        (chain, chain.replace(" & t = v", "")),
        (nested, nested.replace("w = t", "w = w")),
    ] {
        let (goal, law) = claim.split_once(" by ").unwrap();
        check_last_assertion(&w, &client(claim), Ok(()));
        check_last_assertion(&w, &client(&format!("{goal} by ExtraLaw")), unproved);
        for refs in [format!("{law}, ExtraLaw"), format!("ExtraLaw, {law}")] {
            check_last_assertion(&w, &client(&claim.replace(law, &refs)), Ok(()));
            check_last_assertion(&w, &client(&bad.replace(law, &refs)), unproved);
        }
    }
    w.write("app/src/laws.miz", laws);

    // Replaying the same instance after the refusals must still succeed.
    check_last_assertion(&w, &client(live), Ok(()));
    w.write(
        "app/src/laws.miz",
        &laws.replacen("st x = y", "st x <> y", 1),
    );
    check_last_assertion(&w, &client(live), unproved);
}

// EN §§14.4, 20.4.2, 20.13.3. Reach the same dependency through a
// predicate or a theorem in a separate module before checking the goal.
#[test]
fn quantified_assertion_checks_mixed_dependencies_before_the_goal() {
    let w = Workspace::new();
    let data = "definition let x,y be set; pred Match: same(x,y) means x = y; end;
        definition let x be set; algorithm identity(x) -> set do
        assert x = x; return x; end; end;";
    w.write("app/src/data.miz", data);
    w.write(
        "app/src/laws.miz",
        "import .data;
        theorem Guarded: for x,y being set st x = y holds (same x,y) by Match;",
    );
    let client = "import .data, .laws;
        definition let a be set; algorithm decide(a) -> set do
        assert for u,v being set st u = v holds (same u,v) by Guarded; return a; end; end;";
    use mizar_checker::source_sequent::{DefinitionRole, check_assertion_instance};
    use mizar_syntax::SurfaceNodeKind as K;
    let collect = |graph: &ModuleResolver| {
        let (source, _) = graph.source(graph.entry()).unwrap();
        let site = source
            .arena()
            .iter()
            .find(|(_, node)| node.kind() == &K::AssertStatement)
            .unwrap()
            .0;
        let rows = check_assertion_instance(graph, site).map(|sequence| {
            assert!(sequence.assertion().is_some());
            sequence
                .items()
                .iter()
                .filter(|row| row.kind == DefinitionRole::Assertion)
                .count()
        });
        let proof = mizar_proof::status::check_assertion_instance(
            graph,
            snapshot(),
            &VerifierPolicy::release(),
            site,
        );
        (rows, proof)
    };
    let check =
        |source: &str, target: &str, rows: Result<usize, &str>, result: Result<(), &str>| {
            w.write("app/src/data.miz", source);
            for target in [target, &target.replace("by Guarded", "by Match")] {
                assert_eq!(
                    collect(&predicate_client(&w, target)),
                    (rows.map_err(str::to_owned), result.map_err(str::to_owned)),
                    "{source}\n{target}"
                );
            }
        };
    let body = |steps: &str| data.replace("assert x = x;", steps);
    let unsupported = "algorithms.unsupported_source_types";
    let reject = |source: &str, reason| check(source, client, Err(reason), Err(reason));
    let unguarded = client.replace(" st u = v", "");
    for (steps, count, result) in [
        ("", 0, Ok(())),
        ("assert x = x;", 1, Ok(())),
        ("assert x <> x;", 1, Err("kernel.assertion.unproved")),
        ("assert x = x; assert x = x;", 2, Ok(())),
        ("var t := x; t := x; assert t = x;", 1, Ok(())),
        (
            "assert x = x; assert x <> x;",
            2,
            Err("kernel.assertion.unproved"),
        ),
    ] {
        check(&body(steps), client, Ok(count), result);
        check(
            &body(steps),
            &unguarded,
            Ok(count),
            result.and(Err("kernel.theorem.unproved")),
        );
    }
    let extra = client.replace(
        "definition let a",
        "definition let z be object; algorithm unrelated(z) -> object do return z; end; end;
        definition let a",
    );
    check(data, &extra, Ok(1), Ok(()));
    check(
        data,
        &extra.replace("st u = v", "st u = a"),
        Ok(1),
        Err("kernel.theorem.unproved"),
    );
    let current = client
        .replace("algorithm decide(a)", "let b be set; algorithm decide(a,b)")
        .replace("assert", "var t := a; t := b; assert");
    check(data, &current, Ok(1), Ok(()));
    check(
        data,
        &current
            .replace("st u = v", "st u = t")
            .replace("same u,v", "same u,a"),
        Ok(1),
        Err("kernel.theorem.unproved"),
    );
    let invalid = "subset.source.unsupported_or_inconsistent";
    for loop_header in [
        "for t in {a} do",
        "for t = 1 to 2 do",
        "for i in {a} processed t do",
        "for t in {a} do while a <> a do",
        "for i in {a} do while a <> a do",
    ] {
        let tail = if loop_header.contains("while") {
            "end; end; return"
        } else {
            "end; return"
        };
        let loop_client = client
            .replace("assert", &format!("var t := a; {loop_header} assert"))
            .replace("return", tail);
        for (target, result) in [
            (loop_client.replace("assert", "t := a; assert"), Ok(())),
            (loop_client.replacen("end;", "t := a; end;", 1), Ok(())),
            (
                loop_client.replace("u = v", "u = t"),
                Err("kernel.theorem.unproved"),
            ),
            (loop_client.replace("assert", "var s := t; assert"), Ok(())),
        ] {
            if loop_header == "for i in {a} do while a <> a do" {
                check(data, &target, Ok(1), result);
                check(
                    data,
                    &target.replace(" st u = v", ""),
                    Ok(1),
                    Err("kernel.theorem.unproved"),
                );
            } else {
                check(data, &target, Err(invalid), Err(invalid));
                check(
                    data,
                    &target.replace(" st u = v", ""),
                    Err(invalid),
                    Err(invalid),
                );
            }
        }
    }
    for (bad, reason) in [
        (current.replace("var t", "const t"), invalid),
        (client.replace("assert", "a := a; assert"), invalid),
        (
            client
                .replace("assert", "while a <> a do assert")
                .replace("return", "a := a; end; return"),
            invalid,
        ),
        (
            extra.replace("return z", "return missing(z)"),
            "name.unresolved: missing",
        ),
        (
            current.replace("b be set", "b be object"),
            "checker.operand-type",
        ),
        (
            client
                .replace("a be set", "a be object")
                .replace("u = v", "u = a"),
            "checker.operand-type",
        ),
    ] {
        check(data, &bad, Err(reason), Err(reason));
    }
    let nested = "if x = x do assert x <> x; end;";
    for steps in [
        nested,
        "if x = x do assert x = x; end;",
        "assert x = x; if x = x do assert x <> x; end;",
        "if x = x do assert x <> x; end; assert x = x;",
        "while x <> x do assert x = x; end;",
        "const t := x; t := x; assert t = x;",
        "assert x = x; const t := x; t := x;",
        "assert x = x; x := x;",
        "assert x = x; return x;",
    ] {
        reject(&body(steps), unsupported);
    }
    check(
        &body(nested),
        &unguarded,
        Err(unsupported),
        Err(unsupported),
    );
    reject(&data.replace("identity(x)", "identity(x,y)"), unsupported);
    let second = "definition let x be set; algorithm nextone(x) -> set do return x; end; end;";
    reject(
        &format!(
            "{data} {}",
            second.replace("return", &format!("{nested} return"))
        ),
        unsupported,
    );
    let call = data.replace("return x", "return nextone(x)");
    reject(&format!("{call} {second}"), "name.unresolved: nextone");
    check(
        &format!("{second} {call} theorem Tail: for x being set holds x = x;"),
        client,
        Ok(1),
        Ok(()),
    );
    w.write("app/src/helper.miz", second);
    let imported = format!("import .helper; {call}");
    check(&imported, client, Ok(1), Ok(()));
    w.write(
        "app/src/helper.miz",
        &second.replace("return", "assert x <> x; return"),
    );
    check(&imported, client, Ok(2), Err("kernel.assertion.unproved"));

    w.write(
        "app/src/support.miz",
        "definition let x be set; func IdDef: copy(x) -> set equals x; end;
        theorem Echo: for x being set holds copy(x) = x by IdDef;",
    );
    let echo = format!(
        "import .support as S; {}",
        body("assert copy(x) = x by S.Echo;")
    );
    check(&echo, client, Ok(1), Ok(()));
    let false_echo = echo.replace("copy(x) =", "copy(x) <>");
    for target in [client, &client.replace("by Guarded", "by Match")] {
        w.write("app/src/data.miz", &echo);
        let stale = predicate_client(&w, target);
        w.write("app/src/data.miz", &false_echo);
        assert_eq!(collect(&stale).1.unwrap_err(), "proof.registration.stale");
    }
    check(&false_echo, client, Ok(1), Err("kernel.assertion.unproved"));
    reject(&echo.replace("S.Echo", "S.Lost"), "name.unresolved: S.Lost");
    let caller = client.replace(".laws;", ".laws, .support as Caller;");
    check(
        &echo.replace("S.Echo", "Caller.Echo"),
        &caller,
        Err("name.unresolved: Caller.Echo"),
        Err("name.unresolved: Caller.Echo"),
    );
}

// EN §§12.6.1, 16.5. A dependency can occur outside the selected citation.
#[test]
fn assertion_checks_origins_of_expressions_and_prior_claims() {
    let w = Workspace::new();
    w.write(
        "app/src/laws.miz",
        "definition let x be set; pred Same: same(x) means x = x; end;
        theorem Always: for x being set holds (same x) by Same;",
    );
    let support = "definition let x be set; func IdDef: copy(x) -> set equals x; end;
        theorem Echo: for x being set holds copy(x) = x by IdDef;";
    for steps in [
        "assert for u being set holds (same copy(u)) by Same;",
        "assert copy(x) = x by Echo; assert (same x) by Always;",
    ] {
        let client = format!(
            "import .laws, .support;
            definition let x be set; algorithm checkit(x) -> set do {steps} return x; end; end;"
        );
        w.write("app/src/support.miz", support);
        check_last_assertion(&w, &client, Ok(()));
        w.write(
            "app/src/support.miz",
            &support.replace("copy(x) =", "copy(x) <>"),
        );
        check_last_assertion(&w, &client, Err("kernel.theorem.unproved"));
    }
}

// EN §§11.2–4, 12.3–6, 16.5.1. The competing theorem has no definition slot.
#[test]
fn definition_labels_compete_with_visible_theorems() {
    use mizar_checker::source_sequent::check_imported_definitions;
    let w = Workspace::new();
    let theorem = "theorem Shared: for x being set holds x = x;";
    let claim = "theorem Test: for x being set holds x = x by Shared;";
    w.write("app/src/face.miz", "import .defs; export defs;");
    w.write("app/src/hidden.miz", "import .other;");
    let check = |text: &str, owner: &str| {
        let graph = predicate_client(&w, text);
        let refs = check_module_references(&graph).unwrap();
        let sequence = check_imported_definitions(&graph).unwrap();
        let [definition, goal] = sequence.items() else {
            panic!("one definition and one client")
        };
        assert_eq!(definition.symbol.module().path().as_str(), owner);
        assert_eq!(goal.citations, [0]);
        assert_eq!(refs.iter().count(), 1);
        for (_, row) in refs.iter() {
            assert!(matches!(row.resolution(), NameResolution::Resolved(target)
                if target.symbol() == &definition.symbol));
        }
    };
    for def in [
        "definition func Shared: empty_value -> set equals {}; end;",
        "definition mode Shared: Bag is set; end;",
        "definition let x be set; attr Shared: x is plain means x = x; end;",
    ] {
        w.write("app/src/defs.miz", def);
        w.write("app/src/other.miz", theorem);
        for imports in [".defs, .other", ".other, .defs"] {
            let graph = predicate_client(&w, &format!("import {imports}; {claim}"));
            assert_eq!(graph.references().unwrap_err(), "name.ambiguous: Shared");
            assert_eq!(
                check_imported_definitions(&graph).unwrap_err(),
                "checker.definition.ambiguous"
            );
        }
        check(&format!("import .other; {def} {claim}"), "client");
        check(&format!("import .face, .defs, .hidden; {claim}"), "defs");
        let collision = format!("import .face as F, .other; {claim}");
        check(&collision.replace("by ", "by F."), "defs");
        let graph = predicate_client(&w, &collision.replace("by ", "by other."));
        check_module_references(&graph).unwrap();
        assert_eq!(
            check_imported_definitions(&graph).unwrap_err(),
            "checker.definition.citation"
        );
        w.write("app/src/other.miz", &format!("private {theorem}"));
        check(&collision, "defs");
    }
}

// EN §§9.3–5, 11.2–4, 12.3–6. The same spelling in another locked
// package cannot supply a defining fact for this application.
#[test]
fn prefix_predicate_uses_the_selected_package_and_ordered_header() {
    use mizar_checker::source_sequent::check_imported_definitions;
    let w = registration_workspace(); // Includes a lockfile for each producer.
    let source = "definition let z be object; let B be set;
        public pred InsideDef: inside(z,B) means z in B; end;";
    for version in ["v1", "v2"] {
        w.write(&format!("{version}/src/member.miz"), source);
    }
    let client = "import old.member as L, modern.member as R;
        theorem Test: for x being object holds for S being set holds L.inside(x,S) iff x in S by L.InsideDef;";
    let check = |graph: &ModuleResolver| {
        check_imported_registration_views(graph, snapshot(), &VerifierPolicy::release())
    };
    for (label, expected) in [("L", 0), ("R", 1)] {
        let graph = predicate_client(&w, &client.replace("by L.", &format!("by {label}.")));
        let refs = check_module_references(&graph).unwrap();
        let sequence = check_imported_definitions(&graph).unwrap();
        let [left, right, goal] = sequence.items() else {
            panic!("two packages and client")
        };
        let bindings = graph.imports().resolution().resolved();
        assert_eq!(left.symbol.module(), bindings[0].target());
        assert_eq!(right.symbol.module(), bindings[1].target());
        assert_ne!(
            left.symbol.module().package(),
            right.symbol.module().package()
        );
        let sites: Vec<_> = refs
            .iter()
            .filter_map(|(_, r)| match r.resolution() {
                NameResolution::Resolved(target) => Some(target.symbol()),
                _ => None,
            })
            .collect();
        assert_eq!(sites, [&left.symbol, &sequence.items()[expected].symbol]);
        assert_eq!(goal.citations, [expected]);
        if expected == 0 {
            assert!(check(&graph).unwrap().is_empty());
        } else {
            assert_eq!(check(&graph).unwrap_err(), "kernel.theorem.unproved");
        }
    }
    for (text, name, definition) in [
        (
            client.replace("L.inside", "inside"),
            "name.ambiguous: inside",
            "checker.definition.ambiguous",
        ),
        (
            client.replace("L.InsideDef", "InsideDef"),
            "name.ambiguous: InsideDef",
            "checker.definition.ambiguous",
        ),
        (
            client
                .replace("S being", "L being")
                .replace(",S)", ",L)")
                .replace("in S", "in L"),
            "name.hidden-qualifier: L",
            "checker.definition.hidden_qualifier",
        ),
        (
            client.replace("(x,S)", "(S,x)"),
            "checker.operand-type",
            "checker.definition.operand_type",
        ),
        (
            client.replace("(x,S)", "(S)"),
            "checker.arity",
            "checker.definition.unknown",
        ),
    ] {
        reject_predicate(&w, &text, name, definition);
    }
}

#[test]
fn versioned_keys_qualification_and_ambiguity_are_independent_of_order() {
    let w = Workspace::new();
    let one = w.check(CLIENT).unwrap();
    let two = w.check(&CLIENT.replace("old.", "modern.")).unwrap();
    assert_ne!(one[0].module().package(), two[0].module().package());
    assert_eq!(one[0].module().path(), two[0].module().path());
    for (input, expected, symbol) in [
        (CLIENT.to_owned(), "1.0.0", &one[0]),
        (CLIENT.replace("old.", "modern."), "2.0.0", &two[0]),
    ] {
        w.write("app/src/client.miz", &input);
        let graph = w.load(&input, &BTreeMap::new()).unwrap();
        let [producer] = graph.imports().summaries() else {
            panic!("expected one producer")
        };
        assert_eq!(producer.module.package_version.as_deref(), Some(expected));
        assert_eq!(
            producer.module.package_id,
            symbol.module().package().as_str()
        );
    }
    for imports in [
        "import old.subset as A; import modern.subset as B;",
        "import modern.subset as B; import old.subset as A;",
    ] {
        let qualified = format!(
            "{imports}
theorem T: for X being set holds X A.c= X & X B.c= X by A.SubsetDef,B.SubsetDef;"
        );
        assert_eq!(
            w.check(&qualified).unwrap(),
            [
                one[0].clone(),
                two[0].clone(),
                one[0].clone(),
                two[0].clone()
            ]
        );
        let cold = w.load(&qualified, &BTreeMap::new()).unwrap();
        let warm = w.load(&qualified, &saved_summaries(&cold)).unwrap();
        assert_eq!(
            check_module_references(&warm).unwrap(),
            check_module_references(&cold).unwrap()
        );
        assert_eq!(
            w.check(&qualified.replace("A.c=", "c=")).unwrap_err(),
            "name.ambiguous: c="
        );
        assert_eq!(
            w.check(&qualified.replace("A.SubsetDef", "SubsetDef"))
                .unwrap_err(),
            "name.ambiguous: SubsetDef"
        );
    }
}

// EN §§11.2, 12.3–6, 16.1–2. A visible label does not establish its proposition.
#[test]
fn lemma_interfaces_preserve_status_and_citation_identity_without_proof() {
    let w = Workspace::new();
    let producer = "v1/src/facts.miz";
    let client = "import .facade as F; import old.facts as D;
        theorem Client: thesis by F.Fact, D.Fact, Fact;";
    w.write("app/src/facade.miz", "import old.facts; export facts;");
    for prefix in ["", "public ", "draft ", "open ", "assumed "] {
        let text = format!("{prefix}lemma Fact: for x being set holds x = x;");
        w.write(producer, &text);
        let ids = w.check(client).unwrap();
        assert_eq!(ids.len(), 3);
        assert!(ids.iter().all(|id| id == &ids[0]));
        let graph = w.load(client, &BTreeMap::new()).unwrap();
        let facts = graph
            .imports()
            .summaries()
            .iter()
            .find(|s| s.module.module_path == "facts")
            .unwrap();
        let [row] = facts.exported_symbols.as_slice() else {
            panic!()
        };
        assert_eq!(row.declaration_kind, "lemma");
        assert_eq!(row.origin_id, ids[0].local().as_str());
        assert_eq!(
            row.rendered_signature,
            format!(
                "{}lemma Fact : for x being set holds x = x",
                prefix.trim_start_matches("public ")
            )
        );
        assert!(row.proof_status.is_none());
        assert_eq!(facts.exported_labels[0].origin_id, row.origin_id);
        assert_eq!(facts.exported_labels[0].target_kind, "lemma");
        let saved = saved_summaries(&graph);
        let warm = w.load(client, &saved).unwrap();
        assert_eq!(
            check_module_references(&warm).unwrap(),
            check_module_references(&graph).unwrap()
        );
        assert!(mizar_checker::source_sequent::check_imported_definitions(&warm).is_err());
        w.write(producer, &text.replace("x = x", "x in x"));
        assert_eq!(w.load(client, &saved).unwrap_err(), "summary.stale-source");
    }
    for kind in ["lemma", "theorem"] {
        w.write(
            producer,
            &format!("open {kind} Fact: for i being set holds i in i;"),
        );
        let claim = "import old.facts; theorem Client: for i being set holds i in i by Fact;";
        w.write("app/src/client.miz", claim);
        let graph = w.load(claim, &BTreeMap::new()).unwrap();
        assert_eq!(check_module_references(&graph).unwrap().iter().count(), 2);
        assert_eq!(
            mizar_checker::source_sequent::check_imported_definitions(&graph).unwrap_err(),
            "checker.definition.citation"
        );
        let proof = format!(
            "open {kind} Test: for i being set holds i = i
            proof let i be set; A1: i = i; thus thesis by Lost; end;"
        );
        assert_eq!(w.check(&proof).unwrap_err(), "name.unresolved: Lost");
        w.write(producer, &proof);
        assert_eq!(
            w.check("import old.facts as F; theorem Client: thesis by F.A1;")
                .unwrap_err(),
            "name.unresolved: F.A1"
        );
    }
    w.write(producer, "private lemma Fact: thesis;");
    assert_eq!(w.check(client).unwrap_err(), "name.private: Fact");
    w.write(producer, "open lemma Fact: thesis;");
    w.write("app/src/facade.miz", "import old.facts;");
    assert_eq!(
        w.check("import .facade as F; theorem T: thesis by F.Fact;")
            .unwrap_err(),
        "name.unresolved: F.Fact"
    );
    w.write("v2/src/facts.miz", "theorem Fact: thesis;");
    assert_eq!(
        w.check("import old.facts as A, modern.facts as B; theorem T: thesis by Fact;")
            .unwrap_err(),
        "name.ambiguous: Fact"
    );
}

#[test]
fn forwarding_and_ordinary_dependencies_have_distinct_visibility() {
    let w = Workspace::new();
    let direct = w.check(CLIENT).unwrap();
    w.write(
        "v1/src/laws.miz",
        "import base.subset;
theorem Reflexive: for X being set holds X c= X proof let X be set; thus X c= X; end;",
    );
    w.write(
        "app/src/facade.miz",
        "import old.{subset,laws}; export subset, laws;",
    );
    w.write("app/src/forward.miz", "import .facade as F; export F;");
    let client = "import .forward as G; import old.subset as D;
theorem Trans: for X,Y,Z being set st X c= Y & Y c= Z holds X G.c= Z by G.SubsetDef,G.Reflexive;";
    let references = w.check(client).unwrap();
    assert_eq!(references.len(), 5);
    assert!(references[..4].iter().all(|id| id == &direct[0]));
    assert_eq!(references[4].module().path().as_str(), "laws");
    let resolver = w.load(client, &BTreeMap::new()).unwrap();
    assert_eq!(resolver.summary().dependency_interfaces.len(), 4);
    assert!(
        resolver
            .imports()
            .summaries()
            .iter()
            .flat_map(|s| &s.exported_symbols)
            .all(|row| row.proof_status.is_none()
                && !row.rendered_signature.contains("proof")
                && !row.rendered_signature.contains("thus"))
    );
    let citation = "import .forward as G; theorem Test: thesis by G.Reflexive;";
    assert_eq!(w.check(citation).unwrap(), references[4..]);
    w.write(
        "app/src/facade.miz",
        "import old.{subset,laws}; export subset;",
    );
    assert_eq!(
        w.check(citation).unwrap_err(),
        "name.unresolved: G.Reflexive"
    );
}

#[test]
fn imported_nullary_functor_respects_visibility() {
    let w = Workspace::new();
    let client = "import .zero as FolSyntax;";
    w.write("app/src/client.miz", client);
    let zero = "definition func FolZeroDef: fol_zero -> set equals {}; end;";
    for public in [zero.to_owned(), zero.replace("func", "public func")] {
        w.write("app/src/zero.miz", &public);
        let graph = w.load(client, &BTreeMap::new()).unwrap();
        let visible = graph.imports().visible_symbols().unwrap();
        let [(binding, owner, row, path)] = visible.as_slice() else {
            panic!("expected one visible functor")
        };
        assert_eq!(owner.package_id, w.entry.package().as_str());
        assert_eq!(owner.module_path, "zero");
        assert_eq!(path, &["FolSyntax", "fol_zero"]);
        assert_eq!(row.declaration_kind, "functor");
        assert!(row.proof_status.is_none());
        let (_, source) = graph.source(binding.target()).unwrap();
        let zero_symbol = source
            .symbols()
            .iter()
            .find(|s| s.primary_spelling() == "fol_zero")
            .unwrap();
        assert_eq!(row.origin_id, zero_symbol.symbol().local().as_str());

        let saved = saved_summaries(&graph);
        let warm = w.load(client, &saved).unwrap();
        assert_eq!(warm.imports().visible_symbols().unwrap(), visible);
        w.write("app/src/zero.miz", &zero.replace("func", "private func"));
        assert_eq!(w.load(client, &saved).unwrap_err(), "summary.stale-source");
        let private = w.load(client, &BTreeMap::new()).unwrap();
        assert!(private.imports().visible_symbols().unwrap().is_empty());
    }
}

#[test]
fn imported_nullary_functor_checks_returned_terms() {
    let w = Workspace::new();
    let zero = "definition func FolZeroDef: fol_zero -> set equals {}; end;";
    let client = "import .zero as F;
        definition algorithm read_value() -> set do return fol_zero; end; end;";
    for term in ["fol_zero", "F.fol_zero"] {
        let source = client.replace("fol_zero", term);
        w.write("app/src/client.miz", &source);
        for public in [zero.to_owned(), zero.replace("func", "public func")] {
            w.write("app/src/zero.miz", &public);
            let cold = w.load(&source, &BTreeMap::new()).unwrap();
            let checked = check_module_references(&cold).unwrap();
            let mut sites = checked.iter();
            let (_, reference) = sites.next().expect("one returned functor");
            assert!(sites.next().is_none());
            let range = reference.site().range();
            assert_eq!(&source[range.start..range.end], term);
            let NameResolution::Resolved(target) = reference.resolution() else {
                panic!("expected a resolved functor")
            };
            assert_eq!(target.symbol().module().package(), w.entry.package());
            assert_eq!(target.symbol().module().path().as_str(), "zero");
            assert_eq!(
                target.symbol().local().as_str(),
                cold.imports().summaries()[0].exported_symbols[0].origin_id
            );
            let warm = w.load(&source, &saved_summaries(&cold)).unwrap();
            assert_eq!(check_module_references(&warm).unwrap(), checked);
        }
        w.write("app/src/zero.miz", &zero.replace("func", "private func"));
        let private = w.load(&source, &BTreeMap::new()).unwrap();
        let warm = w.load(&source, &saved_summaries(&private)).unwrap();
        for graph in [&private, &warm] {
            assert_eq!(
                check_module_references(graph).unwrap_err(),
                "name.private: fol_zero"
            );
        }
    }
}

#[test]
fn nullary_functor_lookup_respects_scope_and_role() {
    let w = Workspace::new();
    let zero = "definition func ZeroDef: zero_value -> set equals {}; end;";
    w.write("v1/src/z.miz", zero);
    w.write("v2/src/z.miz", &zero.replace("set", "object"));
    let claim = "theorem T: zero_value = Z.zero_value;";
    let source = format!("import old.z as Z; {claim}");
    let one = w.check(&source).unwrap();
    assert_eq!(one.len(), 2);
    assert_eq!(one[0], one[1]);
    let graph = w.load(&source, &BTreeMap::new()).unwrap();
    assert_eq!(
        check_imported_source_sequent(&graph).unwrap_err(),
        "subset.source.unsupported_or_inconsistent"
    );
    for imports in [
        "import old.z as Z; import modern.z as N;",
        "import modern.z as N; import old.z as Z;",
    ] {
        assert_eq!(
            w.check(&format!("{imports} {claim}")).unwrap_err(),
            "name.ambiguous: zero_value"
        );
        let both = w
            .check(&format!(
                "{imports} theorem T: N.zero_value = Z.zero_value;"
            ))
            .unwrap();
        assert_eq!(both[1], one[0]);
        assert_ne!(both[0].module().package(), both[1].module().package());
    }
    let local = w
        .check(&format!("import modern.z as Z; {zero} {claim}"))
        .unwrap();
    assert_eq!(local[0].module(), &w.entry);
    assert_ne!(local[1].module(), &w.entry);
    let client = "import old.z as Z; definition algorithm read_value() -> set do return zero_value; end; end;";
    assert_eq!(w.check(client).unwrap(), one[..1]);
    for (term, error) in [
        ("Q.zero_value", "name.unresolved: Q.zero_value"),
        ("ZeroDef", "name.unresolved: ZeroDef"),
        ("zero_value()", "name.unresolved: zero_value"),
    ] {
        assert_eq!(
            w.check(&client.replace("zero_value", term)).unwrap_err(),
            error
        );
    }
    let shadow = client.replace("return zero_value", "var Z := {}; return Z.zero_value");
    assert_eq!(w.check(&shadow).unwrap_err(), "name.hidden-qualifier: Z");
    w.write("v1/src/z.miz", &zero.replace("func", "private func"));
    let bound = client.replace("return", "var zero_value := {}; return");
    assert!(w.check(&bound).unwrap().is_empty());
    w.write(
        "v1/src/z.miz",
        "definition private func R: result -> set equals {}; end;",
    );
    let reserved = client.replace("do return zero_value", "ensures result = {} do return {}");
    assert!(w.check(&reserved).unwrap().is_empty());
    w.write("v1/src/z.miz", &zero.replace("set", "Missing"));
    assert_eq!(w.check(client).unwrap_err(), "checker.alias.unresolved");
    w.write(
        "v1/src/z.miz",
        "definition let x be set; func ZeroDef: zero_value(x) -> set equals x; end;",
    );
    assert_eq!(w.check(client).unwrap_err(), "name.unresolved: zero_value");
}

#[test]
fn imported_relations_keep_properties_on_their_functors() {
    let w = Workspace::new();
    let relations = include_str!("../../../tests/fixtures/x-rel/foundation/src/relations.miz");
    w.write("v1/src/relations.miz", relations);
    w.write(
        "app/src/facade.miz",
        "import old.relations; export relations;",
    );
    let client = "import .facade as Rel;";
    w.write("app/src/client.miz", client);
    let graph = w.load(client, &BTreeMap::new()).unwrap();
    let mut visible = graph.imports().visible_symbols().unwrap();
    assert_eq!(visible.len(), 23);
    assert!(visible.iter().all(|(_, owner, row, path)| {
        owner.module_path == "relations"
            && row.proof_status.is_none()
            && !matches!(
                path.last().unwrap().as_str(),
                "commutativity" | "idempotence"
            )
    }));
    let saved = saved_summaries(&graph);
    let module = saved
        .keys()
        .find(|id| id.path().as_str() == "relations")
        .unwrap();
    let (source, symbols) = graph.source(module).unwrap();
    let checked =
        check_source_definitions(source, symbols, &VerifierPolicy::development()).unwrap();
    assert_eq!(checked.len(), 23);
    for name in ["set_union", "set_intersection", "graph_range"] {
        let (_, _, row, _) = visible
            .iter()
            .find(|(_, _, _, path)| path == &["Rel", name])
            .unwrap();
        assert_eq!(row.declaration_kind, "functor");
        let original = symbols
            .symbols()
            .iter()
            .find(|s| s.primary_spelling().split_whitespace().next() == Some(name))
            .unwrap();
        assert_eq!(row.origin_id, original.symbol().local().as_str());
        assert!(checked.contains(original.symbol()));
    }
    let warm = w.load(client, &saved).unwrap();
    assert_eq!(saved_summaries(&warm), saved);
    let mut reloaded = warm.imports().visible_symbols().unwrap();
    visible.sort_by_key(|row| &row.2.origin_id);
    reloaded.sort_by_key(|row| &row.2.origin_id);
    assert_eq!(reloaded, visible);
    let producer = "v1/src/relations.miz";
    w.write(
        producer,
        &relations.replace("func SetUnionDef", "private func SetUnionDef"),
    );
    assert_eq!(w.load(client, &saved).unwrap_err(), "summary.stale-source");
    let private = w.load(client, &BTreeMap::new()).unwrap();
    let remaining = private.imports().visible_symbols().unwrap();
    assert_eq!(remaining.len(), 22);
    assert!(
        remaining
            .iter()
            .all(|(_, _, _, path)| path != &["Rel", "set_union"])
    );
    for (suffix, error) in [
        (
            "let c be set; commutativity;",
            "declaration.unsupported-notation",
        ),
        ("commutativity; commutativity;", "declaration.conflict"),
    ] {
        w.write(producer, &relations.replacen("commutativity;", suffix, 1));
        assert_eq!(w.load(client, &BTreeMap::new()).unwrap_err(), error);
    }
}

#[test]
fn private_and_hidden_names_do_not_retry() {
    let w = Workspace::new();
    let client = "import old.facts as F; theorem Client: thesis by F.Fact;";
    w.write("v1/src/facts.miz", "public theorem Fact: thesis;");
    assert_eq!(w.check(client).unwrap().len(), 1);
    w.write("v1/src/facts.miz", "private theorem Fact: thesis;");
    assert_eq!(w.check(client).unwrap_err(), "name.private: Fact");
    w.write("app/src/facade.miz", "import old.facts; export facts;");
    assert_eq!(
        w.check(&client.replace("old.facts", ".facade"))
            .unwrap_err(),
        "name.private: Fact"
    );
    let qualified = "import old.subset as A; theorem Test: for X being set holds X A.c= X;";
    let imported = w.check(qualified).unwrap();
    assert_eq!(
        w.check(&qualified.replace("as A", "as X")).unwrap_err(),
        "name.unresolved: A.c="
    );
    assert_eq!(
        w.check(&qualified.replace('A', "X")).unwrap_err(),
        "name.hidden-qualifier: X"
    );
    let local = format!(
        "import old.subset as A; {} theorem Test: for X being set holds X c= X & X A.c= X;",
        SUBSET.replace("SubsetDef", "LocalDef")
    );
    w.write("app/src/client.miz", &local);
    let selected = check_module_references(&w.load(&local, &BTreeMap::new()).unwrap()).unwrap();
    let sites = selected
        .iter()
        .map(|(_, row)| row.resolution())
        .collect::<Vec<_>>();
    assert!(
        matches!(sites.as_slice(), [NameResolution::ResolvedBuiltin(_),NameResolution::ResolvedBuiltin(_),NameResolution::Resolved(local),NameResolution::Resolved(foreign)] if local.symbol().module() == &w.entry && foreign.symbol()==&imported[0])
    );
    assert_eq!(
        w.check(&local.replace("Y be set", "Y be object"))
            .unwrap_err(),
        "name.ambiguous: c="
    );
}

fn saved_summaries(cold: &ModuleResolver) -> BTreeMap<ModuleId, CanonicalJson> {
    cold.imports()
        .summaries()
        .iter()
        .map(|summary| {
            let id = ModuleId::new(
                mizar_session::PackageId::new(&summary.module.package_id),
                ModulePath::new(&summary.module.module_path),
            );
            (id, module_summary_json(summary).unwrap())
        })
        .collect::<BTreeMap<_, _>>()
}

#[test]
fn core_qualification_requires_a_visible_unshadowed_alias() {
    let w = Workspace::new();
    let valid =
        "import core as C; theorem T: for X being set holds X C.in X & X core.in X & X in X;";
    w.write("app/src/prelude.miz", "import core as P; export P;");
    let core = ModuleId::language_core().unwrap();
    for input in [
        valid.to_owned(),
        valid.replace("import core", "import .prelude"),
    ] {
        w.write("app/src/client.miz", &input);
        let resolver = w.load(&input, &BTreeMap::new()).unwrap();
        let checked = check_module_references(&resolver).unwrap();
        assert_eq!(checked.iter().count(), 3);
        for (_, entry) in checked.iter() {
            assert!(
                matches!(entry.resolution(), NameResolution::ResolvedBuiltin(id) if id.builtin()==&BuiltinId::language_core("in").unwrap())
            );
        }
        let mut saved = saved_summaries(&resolver);
        let warm = w.load(&input, &saved).unwrap();
        assert_eq!(check_module_references(&warm).unwrap(), checked);
        let mut altered = resolver
            .imports()
            .summaries()
            .iter()
            .find(|row| row.module.package_id == core.package().as_str())
            .unwrap()
            .clone();
        altered.source_hash = hash_text("other prelude");
        altered.refresh_interface_hash().unwrap();
        saved.insert(core.clone(), module_summary_json(&altered).unwrap());
        assert_eq!(
            w.load(&input, &saved).unwrap_err(),
            "summary.interface-mismatch"
        );
    }
    for (input, error) in [
        (
            "import core as C; theorem T: for C being set holds C C.in C;",
            "name.hidden-qualifier: C",
        ),
        (
            "theorem T: for core being set holds core core.in core;",
            "name.hidden-qualifier: core",
        ),
        (
            "theorem T: for X being set holds X Bad.in X;",
            "name.unresolved: Bad.in",
        ),
        (
            "import old.subset as core; theorem T: thesis;",
            "path.AliasRootConflict",
        ),
        (
            "import core.unknown as C; theorem T: thesis;",
            "path.UnknownNamespaceOrPackage",
        ),
        (
            "import core as C; theorem T: for X being object holds X C.in X;",
            "checker.operand-type",
        ),
    ] {
        assert_eq!(w.check(input).unwrap_err(), error, "{input}");
    }
}

#[test]
fn graph_and_prelude_rejections_precede_interface_use() {
    let w = Workspace::new();
    w.write("app/src/peer.miz", "import old.subset as A; export A;");
    assert_eq!(
        w.check(&CLIENT.replace("old.subset", ".peer")).unwrap(),
        w.check(CLIENT).unwrap()
    );
    for (input, error) in [
        ("import app.client;", "graph.cycle"),
        ("import ..peer;", "path.RelativePathEscapesPackage"),
        ("import base.subset;", "path.UnknownNamespaceOrPackage"),
        ("import old.peer;", "path.UnknownModule"),
        (
            "import old.subset as X; import modern.subset as X;",
            "path.DuplicateAlias",
        ),
        (
            "import old.subset; export modern.subset;",
            "export.not-imported",
        ),
    ] {
        assert_eq!(
            w.check(&format!("{input} theorem T: thesis;")).unwrap_err(),
            error,
            "{input}"
        );
    }
    w.write("app/src/peer.miz", "import .client; export client;");
    assert_eq!(
        w.check("import .peer; export peer;").unwrap_err(),
        "graph.cycle"
    );
}

// Formal #60. Preserve both same-spelled origins, branch order and the
// separation between an imported mathematical operation and executable code.
#[test]
fn locked_set_algorithm_compiles_with_explicit_comparison_operations() {
    use mizar_core::{
        core_ir::{CoreFormulaKind as F, CoreTermKind as T},
        elaborator::lower_module_set_algorithm as lower,
    };
    let w = Workspace::new();
    let provider = "definition let a,b be set; func Pick: pick(a,b) -> set equals {a}; end;";
    w.write("v1/src/ops.miz", provider);
    w.write(
        "v2/src/ops.miz",
        &provider.replace("equals {a}", "equals b"),
    );
    w.write("app/src/facade.miz", "import old.ops; export ops;");
    let client = "import .facade as A, modern.ops as B;
        definition let x be set;
          algorithm select_value(x) -> set
            requires x = x
            ensures (result = x iff x = x) & result = x
          do
            var t := x;
            t := A.pick(t, x);
            const saved := B.pick(t, A.pick(x, t));
            if x in saved do return B.pick(t, x); end;
            return saved;
          end;
        end;";
    let full = format!("{client} open lemma Later: thesis by Missing;");
    w.write("app/src/client.miz", &full);
    let graph = w.load(&full, &BTreeMap::new()).unwrap();
    assert_eq!(
        check_module_references(&graph).unwrap_err(),
        "name.unresolved: Missing"
    );
    let (typed, origins) =
        mizar_checker::source_sequent::check_module_set_algorithm(&graph).unwrap();
    assert_eq!(origins.len(), 5);
    assert_eq!(origins[&typed.root().unwrap()].module(), graph.entry());
    let core = lower(&graph).unwrap();
    let warm = w.load(&full, &saved_summaries(&graph)).unwrap();
    assert_eq!(lower(&warm).unwrap(), core);
    let (_, entry) = core.algorithms().iter().next().unwrap();
    assert!(core.proofs().is_empty() && core.obligation_seeds().is_empty());
    assert_eq!(entry.contracts.requires.len(), 1);
    let [post] = entry.contracts.ensures.as_slice() else {
        panic!()
    };
    let F::And(parts) = &core.formulas().get(*post).unwrap().kind else {
        panic!()
    };
    assert!(matches!(
        core.formulas().get(parts[0]).unwrap().kind,
        F::Iff { .. }
    ));
    let F::Equals { left, right } = core.formulas().get(parts[1]).unwrap().kind else {
        panic!()
    };
    assert_eq!(
        core.terms().get(left).unwrap().kind,
        T::Var(entry.result.as_ref().unwrap().var)
    );
    assert_eq!(
        core.terms().get(right).unwrap().kind,
        T::Var(entry.params[0].var)
    );
    let cfg = mizar_core::control_flow::build_control_flow_ir(&core);
    let (_, flow) = cfg.flows.iter().next().unwrap();
    assert!(flow.diagnostics.is_empty());
    assert_eq!(flow.locals.len(), 4);
    for (_, local) in flow.locals.iter() {
        let F::TypePred { subject, ty } = &core
            .formulas()
            .get(local.binder.ty_guard.unwrap())
            .unwrap()
            .kind
        else {
            panic!()
        };
        assert_eq!(ty.as_str(), "set");
        assert_eq!(
            core.terms().get(*subject).unwrap().kind,
            T::Var(local.binder.var)
        );
    }
    let (rust, slots) = mizar_codegen::emit_set_comparison(&core).unwrap();
    assert_eq!(slots.len(), 2);
    for (&id, version) in slots.iter().zip(["1.0.0", "2.0.0"]) {
        let T::Apply { functor, args } = &core.terms().get(id).unwrap().kind else {
            panic!()
        };
        assert_eq!(functor.module().path().as_str(), "ops");
        assert!(functor.module().package().as_str().ends_with(version));
        assert_eq!(args.len(), 2);
    }
    w.write("app/src/client.miz", client);
    let prefix = lower(&w.load(client, &BTreeMap::new()).unwrap()).unwrap();
    assert_eq!(mizar_codegen::emit_set_comparison(&prefix).unwrap().0, rust);
    let compile = |unit: &str| {
        w.write("program.rs", unit);
        Command::new("rustc")
            .current_dir(&w.root)
            .args(["--edition=2024", "program.rs"])
            .output()
            .unwrap()
    };
    let host = r#"
        fn op0(x:Set,_:Set)->Set {Set([x].into_iter().collect())}
        fn op1(_:Set,y:Set)->Set {y}
        fn main(){
            let z=Set(Default::default());
            assert_eq!(evaluate(z.clone()),Ok(z));
        }"#;
    let missing = compile(&format!("{rust}{}", host.replace("fn op1", "fn other")));
    assert!(!missing.status.success());
    assert!(String::from_utf8_lossy(&missing.stderr).contains("cannot find function `op1`"));
    let ok = compile(&format!("{rust}{host}"));
    assert!(
        ok.status.success(),
        "{}",
        String::from_utf8_lossy(&ok.stderr)
    );
    assert!(
        Command::new(w.root.join("program"))
            .status()
            .unwrap()
            .success()
    );
}

#[test]
fn locked_set_algorithm_refuses_bad_bindings_and_unimplemented_branches() {
    use mizar_core::elaborator::lower_module_set_algorithm as lower;
    let w = Workspace::new();
    let identity = "definition let x be set; func IdDef: my_id(x) -> set equals x; end;";
    let client = "import .identity;
        definition let a be set; algorithm use_identity(a) -> set ensures result = a
        do if a in a do return my_id(a); end; return a; end; end;";
    let check = |text: &str| {
        w.write("app/src/client.miz", text);
        lower(&w.load(text, &BTreeMap::new())?)
    };
    w.write("app/src/identity.miz", identity);
    let core = check(client).unwrap();
    let (rust, slots) = mizar_codegen::emit_set_comparison(&core).unwrap();
    assert_eq!(slots.len(), 1);
    w.write("dead.rs", &rust);
    let failed = Command::new("rustc")
        .current_dir(&w.root)
        .args(["--crate-type", "lib", "dead.rs"])
        .output()
        .unwrap();
    assert!(!failed.status.success());
    assert!(String::from_utf8_lossy(&failed.stderr).contains("cannot find function `op0`"));
    let invalid = "algorithms.unsupported_source_types";
    for (from, to, error) in [
        ("my_id(a)", "my_id(a,a)", "checker.arity"),
        ("my_id(a)", "lost(a)", "name.unresolved: lost"),
        ("return a;", "return b;", "name.unresolved: b"),
        ("use_identity(a)", "use_identity(b)", invalid),
        ("a be set", "a be object", invalid),
        ("-> set", "-> object", invalid),
        ("do if", "do a := a; if", invalid),
        ("do if", "do const t := a; t := a; if", invalid),
        ("do if", "do t := a; var t := a; if", invalid),
        ("result = a", "result = b", invalid),
        ("do if", "do var t := a = a; if", invalid),
    ] {
        assert_eq!(check(&client.replace(from, to)).unwrap_err(), error, "{to}");
    }
    w.write(
        "app/src/identity.miz",
        &identity.replace("-> set", "-> object"),
    );
    assert_eq!(check(client).unwrap_err(), "checker.operand-type");
    w.write(
        "app/src/identity.miz",
        &identity.replace("func", "private func"),
    );
    assert_eq!(check(client).unwrap_err(), "name.private: my_id");
    w.write(
        "app/src/identity.miz",
        "definition let x be set; algorithm my_id(x) -> set do return x; end; end;",
    );
    assert_eq!(
        check(client).unwrap_err(),
        "checker.unsupported-application"
    );
    let closed = check(&client.replace("my_id(a)", "a")).unwrap();
    let (rust, slots) = mizar_codegen::emit_set_comparison(&closed).unwrap();
    assert!(slots.is_empty());
    let host = "fn main(){let z=Set(Default::default());assert_eq!(evaluate(z.clone()),Ok(z));}";
    w.write("closed.rs", &format!("{rust}{host}"));
    assert!(
        Command::new("rustc")
            .current_dir(&w.root)
            .arg("closed.rs")
            .status()
            .unwrap()
            .success()
    );
    assert!(
        Command::new(w.root.join("closed"))
            .status()
            .unwrap()
            .success()
    );
    let record = "definition struct Leaf where field payload -> set; end; end;
        definition let x be Leaf; algorithm my_id(x) -> Leaf do return x; end; end;";
    w.write("app/src/identity.miz", record);
    let call = "import .identity; definition let a be Leaf;
        algorithm use_identity(a) -> Leaf do return my_id(a); end; end;";
    // EN §§5.0 and 20.1.2. The reference preserves the original
    // result owner. This does not provide an executable callee.
    let imported = w.check(call).unwrap();
    assert_eq!(imported.len(), 1);
    assert_eq!(imported[0].module().path().as_str(), "identity");
    assert_eq!(check(call).unwrap_err(), invalid);
    let local = w.check(&call.replace("import .identity;", record)).unwrap();
    assert_eq!(local.len(), 1);
    assert_eq!(local[0].module(), &w.entry);
    assert_eq!(
        w.check(&call.replace("a be Leaf", "a be set")).unwrap_err(),
        "checker.operand-type"
    );
}

#[test]
fn imported_functors_check_nested_operands_at_their_original_headers() {
    let w = Workspace::new();
    let provider = "definition func EmptyDef: blank -> set equals {}; end;
        definition let a be object; let s be set;
          func JoinDef: join_pair(s,a) -> set equals s;
        end;
        definition let s be set; func WrapDef: wrap_row(s) -> set equals s; end;
        definition let s,t be set; pred HoldsDef: both(s,t) means s = t; end;";
    w.write("v1/src/rows.miz", provider);
    w.write("app/src/facade.miz", "import old.rows; export rows;");
    let client = "import .facade as F;
        definition let i be set;
          algorithm read_row(i) -> set
            requires i in F.blank
            ensures (both wrap_row(blank), result)
          do
            var r := blank;
            r := F.join_pair(r, wrap_row(i));
            const raw := join_pair(r,r);
            if i in wrap_row(r) do return wrap_row(raw); end;
            return blank;
          end;
        end;";
    w.write("app/src/client.miz", client);
    let cold = w.load(client, &BTreeMap::new()).unwrap();
    let refs = check_module_references(&cold).unwrap();
    let warm = w.load(client, &saved_summaries(&cold)).unwrap();
    assert_eq!(check_module_references(&warm).unwrap(), refs);
    let rows = cold
        .imports()
        .summaries()
        .iter()
        .find(|s| s.module.module_path == "rows")
        .unwrap();
    let expected = "in blank both wrap_row blank blank join_pair wrap_row join_pair in wrap_row wrap_row blank";
    assert_eq!(refs.len(), expected.split_whitespace().count());
    for ((_, reference), name) in refs.iter().zip(expected.split_whitespace()) {
        assert_eq!(reference.site().spelling(), name);
        if name == "in" {
            assert!(matches!(
                reference.resolution(),
                NameResolution::ResolvedBuiltin(_)
            ));
            continue;
        }
        let NameResolution::Resolved(target) = reference.resolution() else {
            panic!("expected an original declaration");
        };
        let symbol = target.symbol();
        assert_eq!(symbol.module().path().as_str(), "rows");
        assert_eq!(rows.module.package_id, symbol.module().package().as_str());
        assert!(
            rows.exported_symbols
                .iter()
                .any(|s| s.origin_id == symbol.local().as_str()
                    && s.fully_qualified_name.rsplit("::").next() == Some(name))
        );
    }
    assert_eq!(
        check_imported_source_sequent(&cold).unwrap_err(),
        "subset.source.unsupported_or_inconsistent"
    );

    for (from, to, error) in [
        ("wrap_row(i)", "wrap_row(i,i)", "checker.arity"),
        ("wrap_row(raw)", "wrap_row(later)", "checker.operand-type"),
        ("wrap_row(raw)", "wrap_row(result)", "checker.operand-type"),
        ("blank), result", "blank), raw", "checker.operand-type"),
        ("-> set", "-> object", "checker.operand-type"),
        (
            "var r := blank",
            "var F := blank; var r := blank",
            "name.hidden-qualifier: F",
        ),
    ] {
        let text = client.replace(from, to);
        w.write("app/src/client.miz", &text);
        let graph = w.load(&text, &BTreeMap::new()).unwrap();
        assert_eq!(check_module_references(&graph).unwrap_err(), error, "{to}");
    }
    w.write("app/src/client.miz", client);
    for from in ["blank", "wrap_row(s)", "join_pair(s,a)"] {
        let header = format!("{from} -> set");
        w.write(
            "v1/src/rows.miz",
            &provider.replace(&header, &format!("{from} -> object")),
        );
        let edited = w.load(client, &BTreeMap::new()).unwrap();
        assert_eq!(
            check_module_references(&edited).unwrap_err(),
            "checker.operand-type",
            "{from}"
        );
        assert_eq!(
            w.load(client, &saved_summaries(&cold)).unwrap_err(),
            "summary.stale-source"
        );
    }
}

#[test]
fn prefix_functor_calls_preserve_qualification_scope_and_operand_order() {
    let w = Workspace::new();
    let provider = "definition let x be object; let y be set;
        func PickDef: pick_row(y,x) -> set equals y; end;";
    let body = "definition let a be object; let b be set;
        algorithm read_row(a,b) -> set do return pick_row(b,a); end; end;";
    let client = format!("import old.rows as R; {body}");
    w.write("v1/src/rows.miz", provider);
    w.write("v2/src/rows.miz", provider);
    let original = w.check(&client).unwrap();
    assert_eq!(original.len(), 1);
    assert_eq!(
        w.check(&client.replace("pick_row", "R.pick_row")).unwrap(),
        original
    );
    assert_eq!(
        w.check(&client.replace("pick_row(b,a)", "pick_row(a,b)"))
            .unwrap_err(),
        "checker.operand-type"
    );
    for imports in [
        "old.rows as R, modern.rows as M",
        "modern.rows as M, old.rows as R",
    ] {
        let text = format!("import {imports}; {body}");
        assert_eq!(w.check(&text).unwrap_err(), "name.ambiguous: pick_row");
        assert_eq!(
            w.check(&text.replace("pick_row", "R.pick_row")).unwrap(),
            original
        );
        assert_ne!(
            w.check(&text.replace("pick_row", "M.pick_row")).unwrap()[0]
                .module()
                .package(),
            original[0].module().package()
        );
    }
    let local = format!(
        "import old.rows as R; {} {body}",
        provider.replace("-> set", "-> object")
    );
    assert_eq!(w.check(&local).unwrap()[0].module(), &w.entry);
    w.write(
        "v1/src/rows.miz",
        &provider.replace("pick_row(y,x)", "y pick_row x"),
    );
    assert_eq!(w.check(&client).unwrap_err(), "name.unresolved: pick_row");
    w.write("v1/src/rows.miz", &provider.replace("func", "private func"));
    assert_eq!(w.check(&client).unwrap_err(), "name.private: pick_row");
}

#[test]
fn imported_algorithm_uses_original_ordered_header() {
    let w = Workspace::new();
    let callee = "definition let x be object; let S be set;
terminating algorithm chooseval(S,x) -> object ensures result = x do return x; end;
end;";
    w.write("v1/src/helper.miz", callee);
    let client = "import old.helper as H;
definition let a be object; let B be set;
terminating algorithm caller(a,B) -> object ensures result = a do return chooseval(B,a); end;
end;";
    let call = w.check(client).unwrap();
    assert_eq!(call.len(), 1);
    assert_eq!(call[0].module().path().as_str(), "helper");
    assert_eq!(
        w.check(&client.replace("chooseval(", "H.chooseval("))
            .unwrap(),
        call
    );
    assert_eq!(
        w.check(&client.replace("chooseval(B,a)", "chooseval(B,B)"))
            .unwrap(),
        call
    );
    assert_eq!(
        w.check(&client.replace("chooseval(B,a)", "chooseval(a,B)"))
            .unwrap_err(),
        "checker.operand-type"
    );
    assert_eq!(
        w.check(&client.replace("chooseval(B,a)", "chooseval(B)"))
            .unwrap_err(),
        "checker.arity"
    );
    assert_eq!(
        w.check(&client.replace("chooseval(B,a)", "chooseval((B),a)"))
            .unwrap_err(),
        "checker.unsupported-application"
    );
    for (name, target, error) in [
        ("H", "H.chooseval", "name.hidden-qualifier: H"),
        ("chooseval", "chooseval", "name.hidden-callee: chooseval"),
    ] {
        let hidden = client.replace(
            "return chooseval",
            &format!("var {name} := a; return {target}"),
        );
        assert_eq!(w.check(&hidden).unwrap_err(), error);
    }
    w.write(
        "v1/src/helper.miz",
        &callee.replace("terminating", "private terminating"),
    );
    assert_eq!(w.check(client).unwrap_err(), "name.private: chooseval");
}

// EN §§16.3–5. The ordered local slots are H, Extra and Step.
#[test]
fn local_proposition_reuse_checks_citations_before_the_terminal_goal() {
    use mizar_checker::source_sequent::{
        self,
        DefinitionStep::{Claim, Thus},
    };
    let w = Workspace::new();
    for (fact, target, mutations) in [
        (
            "((x in z & z in w) implies x in w)",
            "((t in z & z in w) implies t in w)",
            [
                "(z in w implies t in w)",
                "(t in z implies t in w)",
                "((t in z & z in w) implies w in t)",
                "t in w",
            ],
        ),
        (
            "(x in z or z in w)",
            "(t in z or z in w)",
            [
                "t in z",
                "z in w",
                "(t in z or w in z)",
                "(t in z & z in w)",
            ],
        ),
    ] {
        let check = |goal: &str, child: &str, finish: &str, slots: &[usize], expected| {
            let text = format!(
                "theorem Replay: for x,z,w being set st {fact} holds ex t being set st {goal}
                 proof let x,z,w be set; assume H: {fact}; take x;
                 Extra: x = x proof thus thesis; end;
                 Step: {fact} proof thus thesis by {child}; end;
                 thus thesis{finish}; end;"
            );
            let graph = predicate_client(&w, &text);
            let (arena, symbols) = graph.source(&w.entry).unwrap();
            for sequence in [
                source_sequent::check_source_definitions(arena, symbols),
                source_sequent::check_imported_definitions(&graph),
            ] {
                if expected == Err("checker.definition.citation") {
                    assert_eq!(
                        sequence.unwrap_err(),
                        "checker.definition.citation",
                        "{text}"
                    );
                    continue;
                }
                let sequence = sequence.unwrap();
                assert_eq!(sequence.items().len(), 1);
                let [.., Claim(_, proof), Thus { citations, facts }] = sequence.proof(0).unwrap()
                else {
                    panic!("{text}")
                };
                assert!(matches!(proof.as_slice(), [Thus { citations, facts }]
                    if citations.is_empty() && facts == &[usize::from(child == "Extra")]));
                assert!(citations.is_empty());
                assert_eq!(facts, slots, "{text}");
                let result = mizar_kernel::checker::check_definitions(&sequence);
                assert_eq!(
                    result.as_ref().map(|_| ()).map_err(String::as_str),
                    expected,
                    "{text}"
                );
            }
        };
        for (finish, slots) in [
            (" by Step", &[2][..]),
            (" by Step, Step", &[2, 2]),
            (" by Step, Extra", &[2, 1]),
            (" by Extra, Step", &[1, 2]),
        ] {
            check(target, "H", finish, slots, Ok(()));
        }
        let unproved = Err("kernel.theorem.unproved");
        check(target, "H", "", &[], unproved);
        check(target, "H", " by Extra", &[1], unproved);
        for goal in mutations {
            check(goal, "H", " by Step", &[2], unproved);
        }
        for finish in [
            " by Step, Lost",
            " by Lost, Step",
            " by Step, x",
            " by x, Step",
        ] {
            check(target, "H", finish, &[], Err("checker.definition.citation"));
        }
        // H alone suffices at the finish, but cannot repair a failed child.
        check(target, "H", " by Step, H", &[2, 0], Ok(()));
        check(target, "Extra", " by Step, H", &[2, 0], unproved);
    }
}

#[test]
fn proof_labels_are_visible_only_after_their_step_in_their_own_block() {
    let w = Workspace::new();
    let keep = "theorem Keep: for x,y being set st x in y holds ex u,v being set st u in v
        proof let x,y be set; assume Length: x in y; take x,y; thus thesis by Length; end;";
    for label in ["Length", "Rows", "A1", "x"] {
        let text = keep.replace("Length", label);
        w.write("app/src/client.miz", &text);
        let graph = w.load(&text, &BTreeMap::new()).unwrap();
        let refs = check_module_references(&graph).unwrap();
        assert_eq!(refs.iter().count(), 3);
        assert!(
            refs.iter()
                .all(|(_, r)| matches!(r.resolution(), NameResolution::ResolvedBuiltin(_)))
        );
        let (arena, symbols) = graph.source(&w.entry).unwrap();
        assert_eq!(
            check_source_definitions(arena, symbols, &VerifierPolicy::release())
                .unwrap()
                .len(),
            1
        );
    }
    let conditions = include_str!(
        "../../../tests/miz/pass/formulas/pass_formula_statement_nested_quantifier_st_holds_001.miz"
    );
    w.write("app/src/client.miz", conditions);
    let graph = w.load(conditions, &BTreeMap::new()).unwrap();
    assert_eq!(check_module_references(&graph).unwrap().iter().count(), 4);
    let nested = "theorem Test: for x being set st x = x holds x = x
        proof let x be set; assume A: x = x;
        B: x = x proof C: x = x by A; thus thesis by C; end;
        D: x = x proof C: x = x by B; thus thesis by C; end;
        thus thesis by D; end;";
    assert!(w.check(nested).unwrap().is_empty());
    let consider = "theorem Pick: for x being set holds x = x proof let x be set;
        Init: x = x; consider y being set such that Row: y = x by Init; thus thesis by Row; end;";
    assert!(w.check(consider).unwrap().is_empty());
    for (bad, reason) in [
        (
            keep.replace("by Length", "by Lost"),
            "name.unresolved: Lost",
        ),
        (nested.replace("by A", "by B"), "name.unresolved: B"),
        (nested.replace("by A", "by D"), "name.unresolved: D"),
        (nested.replace("by D", "by C"), "name.unresolved: C"),
        (nested.replace("C: x = x by B;", ""), "name.unresolved: C"),
        (nested.replace("by D", "by M.D"), "name.unresolved: M.D"),
        (
            nested.replace("C: x = x by A", "A: x = x by A"),
            "name.ambiguous: A",
        ),
        (nested.replace("D: x = x", "B: x = x"), "name.ambiguous: B"),
        (
            format!("{nested} theorem Leak: for x being set holds x = x by A;"),
            "name.unresolved: A",
        ),
        (
            consider.replace("by Init", "by Row"),
            "name.unresolved: Row",
        ),
    ] {
        assert_eq!(w.check(&bad).unwrap_err(), reason, "{bad}");
    }
    w.write(
        "app/src/liblabel.miz",
        "theorem A: for x being set holds x = x;",
    );
    assert_eq!(
        w.check(&format!("import .liblabel; {nested}")).unwrap_err(),
        "name.ambiguous: A"
    );
}

#[test]
fn structure_results_and_nested_fields_retain_original_domains() {
    let w = Workspace::new();
    let record = "definition struct Leaf where field payload -> set; end; end;";
    w.write("v1/src/records.miz", record);
    let provider = "import old.records; export records;
        definition struct Box where field leaf -> Leaf; end; end;
        definition let a be Leaf; algorithm pick(a) -> Leaf do return a; end; end;";
    w.write("app/src/provider.miz", provider);
    let client = "import .provider as P;
        definition let x be set; pred Same: same(x) means x = x; end;
        definition let b be Box; algorithm outer(b) -> set ensures (same b.leaf.payload)
        do const a := P.pick(b.leaf); if (same a.payload) do return a.payload; end; return b.leaf.payload; end; end;";
    let ids = w.check(client).unwrap();
    assert_eq!(ids.len(), 3);
    assert_eq!(ids[1].module().path().as_str(), "provider");
    let cold = w.load(client, &BTreeMap::new()).unwrap();
    let warm = w.load(client, &saved_summaries(&cold)).unwrap();
    assert_eq!(
        check_module_references(&cold).unwrap(),
        check_module_references(&warm).unwrap()
    );
    for (from, to) in [
        ("a.payload", "a.lost"),
        ("same b.leaf.payload", "same b.leaf"),
        ("same b.leaf.payload", "same b.leaf.payload.lost"),
        ("P.pick(b.leaf)", "P.pick(b)"),
        ("P.pick(b.leaf)", "P.pick(b.leaf.payload)"),
    ] {
        let bad = client.replace(from, to);
        assert_eq!(w.check(&bad).unwrap_err(), "checker.operand-type", "{bad}");
    }
    let hidden = client
        .replace("const a", "const P")
        .replace("a.payload", "P.payload");
    assert_eq!(w.check(&hidden).unwrap(), ids);
    for bad in [
        hidden.replace("same P.payload", "same P.lost"),
        hidden.replace("return P.payload", "return P.lost"),
    ] {
        assert_eq!(w.check(&bad).unwrap_err(), "checker.operand-type");
    }
    let post = client
        .replace(
            "outer(b) -> set ensures (same b.leaf.payload)",
            "outer(b) -> Leaf ensures (same result.payload)",
        )
        .replace("return a.payload", "return a")
        .replace("return b.leaf.payload", "return b.leaf");
    assert_eq!(w.check(&post).unwrap(), ids);
    assert_eq!(
        w.check(&post.replace("result.payload", "result.lost"))
            .unwrap_err(),
        "checker.operand-type"
    );
    let collision = client.replace("definition let x", &format!("{record} definition let x"));
    assert_eq!(w.check(&collision).unwrap()[1], ids[1]);
    assert_eq!(
        w.check(
            &collision
                .replace("b be Box", "b be Leaf")
                .replace("b.leaf", "b")
        )
        .unwrap_err(),
        "checker.operand-type"
    );
    // Identical node numbers in two source arenas must not join their fields.
    w.write(
        "app/src/helper.miz",
        "definition func Zero: void -> set equals {}; end;",
    );
    let local = format!(
        "import .helper; {record} definition let x be Leaf; algorithm project(x) -> set do return x.payload; end; end;"
    );
    w.write("app/src/original.miz", &local);
    let foreign = local
        .replace(".helper", ".original")
        .replace("struct Leaf", "struct Other");
    for (text, ok) in [(&local, true), (&foreign, false)] {
        w.write("app/src/client.miz", text);
        let graph = w.load(text, &BTreeMap::new()).unwrap();
        let core = mizar_core::elaborator::lower_linked_set_algorithm(&graph, &[], true);
        if ok {
            core.unwrap();
        } else {
            assert_eq!(core.unwrap_err(), "algorithms.unsupported_source_types");
        }
    }
}

#[test]
fn structure_domain_and_field_references_keep_the_original_owner() {
    let w = Workspace::new();
    let leaf = "definition struct Leaf where field payload -> set; end; end;";
    let read = "definition let x be Leaf; func Read: read_field(x) -> set equals x.payload; end;";
    let test = "definition let r be Leaf; pred Test: test(r) means r = r; end;";
    let client = "import old.records as R; import .bridge as B;
        definition let x be set; pred Same: same(x) means x = x; end;
        definition let x be object; pred Seen: seen(x) means x = x; end;
        definition let r be Leaf; pred Use: apply(r) means
          (test r) & (same r.payload) & (same read_field(r)) & (seen r); end;";
    w.write("v1/src/records.miz", leaf);
    w.write(
        "app/src/bridge.miz",
        &format!("import old.records; export records; {read} {test}"),
    );
    let ids = w.check(client).unwrap();
    assert_eq!(ids.len(), 5);
    assert_eq!(ids[0].module().path().as_str(), "bridge");
    assert_eq!(ids[3].module(), ids[0].module());
    let cold = w.load(client, &BTreeMap::new()).unwrap();
    let saved = saved_summaries(&cold);
    let warm = w.load(client, &saved).unwrap();
    assert_eq!(
        check_module_references(&warm).unwrap(),
        check_module_references(&cold).unwrap()
    );
    w.write("v1/src/records.miz", &leaf.replace("-> set", "-> object"));
    assert!(warm.current_interface(snapshot()).is_none());
    assert_eq!(w.load(client, &saved).unwrap_err(), "summary.stale-source");
    assert_eq!(w.check(client).unwrap_err(), "checker.operand-type");
    w.write("v1/src/records.miz", leaf);

    for (bad, reason) in [
        (
            client.replace("r.payload", "r.missing"),
            "checker.operand-type",
        ),
        (client.replace("r.payload", "r"), "checker.operand-type"),
        (
            client.replace("test r", "test r.payload"),
            "checker.operand-type",
        ),
        (client.replace("test r", "test r,r"), "checker.arity"),
        (
            client.replace("read_field(r)", "read_field(r.payload)"),
            "checker.operand-type",
        ),
        (
            client.replace("r be Leaf", "r be set"),
            "checker.operand-type",
        ),
    ] {
        assert_eq!(w.check(&bad).unwrap_err(), reason, "{bad}");
    }

    let use_leaf = "definition let r be Leaf; pred Use: apply(r) means (test r); end;";
    let local = format!("{leaf} {test} {use_leaf}");
    assert_eq!(w.check(&local).unwrap()[0].module(), &w.entry);
    let forward = w.check(&format!("{test} {leaf} {use_leaf}")).unwrap_err();
    assert!(
        forward.starts_with("frontend.")
            && forward.contains("unexpected token in definition parameter")
    );
    let imports = "import .bridge as B;";
    let same = format!("{imports} {test} {use_leaf}");
    assert_eq!(w.check(&same).unwrap()[0].module(), &w.entry);
    let other = format!("{imports} {local}");
    assert_eq!(w.check(&other).unwrap_err(), "name.ambiguous: test");
    assert_eq!(
        w.check(&other.replace("(test r)", "(B.test r)"))
            .unwrap_err(),
        "checker.operand-type"
    );
    w.write("v2/src/records.miz", leaf);
    assert_eq!(
        w.check(&format!("import modern.records; {client}"))
            .unwrap_err(),
        "name.unsupported-signature"
    );
    assert_eq!(
        w.check("import old.records as R; import modern.records as S; theorem T: for r being Leaf holds r = r;")
            .unwrap_err(), "name.unsupported-signature"
    );
    w.write(
        "v2/src/records.miz",
        &leaf.replace("struct", "private struct"),
    );
    assert_eq!(
        w.check("import modern.records; theorem T: for r being Leaf holds r = r;")
            .unwrap_err(),
        "checker.alias.unresolved"
    );
}

#[test]
fn imported_membership_keeps_the_callers_variable_free() {
    use mizar_checker::source_sequent::{DefinitionExpr::*, check_imported_definitions};
    let w = Workspace::new();
    // The redundant conjunct and parentheses align arena-local binder IDs.
    let producer = "definition let B be set;
        func WrapDef: wrap(B) -> set means for z being object holds z in it iff (((z = B & B = B))); end;";
    let client = "import .producer as P;
        theorem Bad: for A,B,h being set st (for x being object holds x in A iff x in wrap(B))
        holds h in A by WrapDef;";
    w.write("app/src/producer.miz", producer);
    let bad = predicate_client(&w, client);
    let seq = check_imported_definitions(&bad).unwrap();
    let All(z, _) = &seq.items()[0].cases[0].1 else {
        panic!()
    };
    let All(_, a) = &seq.items()[1].cases[0].1 else {
        panic!()
    };
    let All(b, _) = &**a else { panic!() };
    assert_eq!(z, b);
    let check = |g: &ModuleResolver| {
        check_imported_registration_views(g, snapshot(), &VerifierPolicy::release())
    };
    assert_eq!(check(&bad).unwrap_err(), "kernel.theorem.unproved");
    let good = predicate_client(
        &w,
        &client.replace("holds h in A", "holds h in A iff h = B"),
    );
    check(&good).unwrap();
}

#[test]
fn structure_receiver_hides_a_module_qualifier() {
    let w = Workspace::new();
    w.write(
        "app/src/constants.miz",
        "definition func Missing: missing -> set equals {}; end;",
    );
    let client = "import .constants as R;
        definition struct Leaf where field payload -> set; end; end;
        definition let x be set; pred Same: same(x) means x = x; end;
        definition let R be Leaf; pred Use: apply(R) means (same R.payload); end;";
    assert_eq!(w.check(client).unwrap().len(), 1);
    w.write(
        "app/src/records.miz",
        "definition struct Leaf where field payload -> set; end; end;",
    );
    w.write(
        "app/src/constants.miz",
        "definition func Missing: missing -> set equals {}; end;
         definition func Payload: payload -> set equals {}; end;",
    );
    let client = &client.replace(
        "definition struct Leaf where field payload -> set; end; end;",
        "import .records;",
    );
    assert_eq!(w.check(client).unwrap().len(), 1);
    // Both spellings can parse as qualified references, but R binds a receiver.
    assert_eq!(
        w.check(&client.replace("R.payload", "R.missing"))
            .unwrap_err(),
        "name.hidden-qualifier: R"
    );
    assert_eq!(
        w.check(&client.replace("R be Leaf", "R be set"))
            .unwrap_err(),
        "name.hidden-qualifier: R"
    );
}

#[test]
fn structure_set_result_calls_and_enumerations_only_check_references() {
    let w = Workspace::new();
    let record = "definition struct Leaf where field payload -> set; end; end;";
    let helper = "definition let r be Leaf;
        algorithm project(r) -> set do return r.payload; end; end;";
    let body = "definition let r be Leaf;
        algorithm relay(r) -> set ensures result in {{}, {r, r.payload}} do return project(r); end; end;";
    w.write("app/src/provider.miz", &format!("{record} {helper}"));
    for head in [format!("{record} {helper}"), "import .provider;".to_owned()] {
        let client = format!("{head} {body}");
        w.write("app/src/client.miz", &client);
        let checked = w.load(&client, &BTreeMap::new()).unwrap();
        assert_eq!(check_module_references(&checked).unwrap().iter().count(), 2);
        assert_eq!(
            mizar_checker::source_sequent::check_module_set_algorithm(&checked).unwrap_err(),
            "algorithms.unsupported_source_types"
        );
        for (from, to, why) in [
            ("{r, r.payload}", "{r, unknown}", "checker.operand-type"),
            (
                "{r, r.payload}",
                "{r, project(r)}",
                "checker.unsupported-application",
            ),
            (
                "do return",
                "do assert r.payload in {project(r)}; return",
                "checker.unsupported-application",
            ),
            (
                "do return",
                "do while r = r do invariant project(r) in {r.payload}; break; end; return",
                "checker.unsupported-application",
            ),
            (
                "return project(r);",
                "return r.payload proof thus project(r) in {r.payload}; end;",
                "checker.unsupported-application",
            ),
            ("project(r)", "project(r,r)", "checker.arity"),
            ("project(r)", "project({r})", "checker.operand-type"),
            ("project(r)", "project(r.payload)", "checker.operand-type"),
        ] {
            let bad = format!("{head} {}", body.replace(from, to));
            assert_eq!(w.check(&bad).unwrap_err(), why, "{bad}");
        }
    }
    let object = format!("{record} {}", helper.replace("-> set", "-> object"));
    w.write("app/src/objects.miz", &object);
    assert_eq!(
        w.check(&format!("{object} {body}")).unwrap_err(),
        "name.unsupported-signature"
    );
    assert_eq!(
        w.check(&format!("import .objects; {body}")).unwrap_err(),
        "checker.unsupported-application"
    );
    let different = format!("import .provider; {record} {body}");
    assert_eq!(w.check(&different).unwrap_err(), "checker.operand-type");
}

#[test]
fn means_result_operand_is_bound_only_in_its_own_formula() {
    let w = Workspace::new();
    let test = "definition let x be set; pred Seen: seen(x) means x = x; end;";
    let choose = "definition let x be set;
        func Choose: choose(x) -> set means (seen it) & it = x; end;";
    let source = format!("{test} {choose}");
    assert_eq!(w.check(&source).unwrap().len(), 1);
    assert_eq!(
        w.check(&source.replace("x be set; pred", "x be object; pred"))
            .unwrap()
            .len(),
        1
    );
    for bad in [
        source.replace("-> set", "-> object"),
        source.replace("(seen it) & it = x", "it = x if (seen it) otherwise it = x"),
        format!("{source} definition let x be set; pred Wrong: wrong(x) means (seen it); end;"),
        format!(
            "{source} definition let x be set; func Wrong: wrong(x) -> set equals choose(it); end;"
        ),
    ] {
        assert_eq!(w.check(&bad).unwrap_err(), "checker.operand-type", "{bad}");
    }
}

#[test]
fn structure_import_keeps_fields_on_the_public_owner() {
    let w = Workspace::new();
    let client = "import old.records;";
    w.write("app/src/client.miz", client);
    let leaf = "struct Leaf where field payload -> set; end;";
    w.write("v1/src/records.miz", &format!("definition {leaf} end;"));
    let graph = w.load(client, &BTreeMap::new()).unwrap();
    let [summary] = graph.imports().summaries() else {
        panic!("expected one imported module")
    };
    let [row] = summary.exported_symbols.as_slice() else {
        panic!("only the structure is a module symbol")
    };
    assert_eq!(row.declaration_kind, "structure");
    assert_eq!(
        row.rendered_signature,
        "struct Leaf where field payload -> set ; end ;"
    );
    assert!(row.proof_status.is_none());
    assert_eq!(summary.lexical_summary.contributions.len(), 1);
    assert_eq!(summary.lexical_summary.contributions[0].key, row.origin_id);
    assert_eq!(
        w.check("import old.records; theorem Test: thesis by records.payload;")
            .unwrap_err(),
        "name.unresolved: records.payload"
    );
    w.write("app/src/client.miz", client);
    w.write(
        "v1/src/records.miz",
        &format!("definition private {leaf} end;"),
    );
    let private = w.load(client, &BTreeMap::new()).unwrap();
    assert!(private.imports().visible_symbols().unwrap().is_empty());
    assert!(
        private.imports().summaries()[0]
            .lexical_summary
            .contributions
            .is_empty()
    );

    for unsupported in [
        leaf.replace("Leaf", "Leaf[X]"),
        format!("let X be set; public {}", leaf.replace("Leaf", "Leaf[X]")),
        format!("let X be set; {leaf}"),
        format!("let T be type; {leaf}"),
        leaf.replace("set;", "set := x;"),
        leaf.replace("field", "property"),
    ] {
        w.write(
            "v1/src/records.miz",
            &format!("definition {unsupported} end;"),
        );
        assert_eq!(
            w.load(client, &BTreeMap::new()).unwrap_err(),
            "declaration.unsupported-interface",
            "{unsupported}"
        );
    }
}

// Formal #84. A producer slot can survive even when its name is out of scope.
#[test]
fn unused_structure_preserves_the_importing_theorem() {
    use mizar_checker::source_sequent::{DefinitionRole, check_imported_definitions};
    let w = Workspace::new();
    let zero = "definition func FolZeroDef: fol_zero -> set equals {}; end;";
    let signature = "definition
        struct FolSignature where
            field functions -> set;
            field predicates -> set;
            field function_arities -> set;
            field predicate_arities -> set;
        end;
    end;";
    let client = "import .producer;
theorem Test: for x being set holds x = x;";
    let policy = VerifierPolicy::release();
    let local = |text: &str| {
        w.write("app/src/client.miz", text);
        let graph = w.load(text, &BTreeMap::new()).unwrap();
        let (source, symbols) = graph.source(graph.entry()).unwrap();
        check_source_definitions(source, symbols, &policy)
    };
    let joined = client.replace("import .producer;", &format!("{zero} {signature}"));
    assert_eq!(local(&joined).unwrap().len(), 3);
    // Real head and label conflicts and conflicting modifiers remain invalid.
    for invalid in [
        format!("{signature} {}", zero.replace("fol_zero", "FolSignature")),
        joined.replace("FolSignature", "FolZeroDef"),
        joined.replace("struct ", "private public struct "),
    ] {
        assert_eq!(
            local(&invalid).unwrap_err(),
            "subset.source.unsupported_or_inconsistent"
        );
    }

    let check =
        |graph: &ModuleResolver| check_imported_registration_views(graph, snapshot(), &policy);
    let typed = client.replace("being set", "being FolSignature");
    for (extra, visible) in [
        (String::new(), false),
        (signature.to_owned(), true),
        (signature.replace("struct ", "public struct "), true),
        (signature.replace("struct ", "private struct "), false),
    ] {
        w.write("app/src/producer.miz", &format!("{zero} {extra}"));
        let graph = predicate_client(&w, client);
        let sequence = check_imported_definitions(&graph).unwrap();
        let [functor, middle @ .., theorem] = sequence.items() else {
            panic!("missing producer or client")
        };
        assert_eq!(functor.symbol.module().path().as_str(), "producer");
        assert_eq!(theorem.symbol.module(), graph.entry());
        assert_eq!(theorem.kind, DefinitionRole::Theorem);
        assert!(theorem.citations.is_empty());
        assert!(check(&graph).unwrap().is_empty());
        if extra.is_empty() {
            assert!(middle.is_empty());
            continue;
        }
        let [record] = middle else {
            panic!("one structure slot")
        };
        assert_eq!(record.symbol.module(), functor.symbol.module());
        assert!(sequence.structure(&record.symbol).is_some());
        let typed = predicate_client(&w, &typed);
        if visible {
            check_module_references(&typed).unwrap();
            assert!(check(&typed).unwrap().is_empty());
        } else {
            // Without a public lexical contribution the type remains a bare identifier.
            assert_eq!(
                check_module_references(&typed).unwrap_err(),
                "checker.alias.unresolved"
            );
            assert_eq!(
                check(&typed).unwrap_err(),
                "subset.source.unsupported_or_inconsistent"
            );
        }
    }
}

#[test]
fn forwarded_structure_binds_the_entire_field_list() {
    let w = Workspace::new();
    let source = "definition
        public struct FolSignature where
            field functions -> set;
            field predicates -> set;
            field function_arities -> set;
            field predicate_arities -> set;
        end;
    end;";
    let client = "import .facade as F;";
    w.write("v1/src/fol.miz", source);
    assert!(
        Command::new(env!("CARGO"))
            .current_dir(w.root.join("v1"))
            .args(["generate-lockfile", "--offline"])
            .status()
            .unwrap()
            .success()
    );
    w.write("app/src/facade.miz", "import old.fol; export fol;");
    w.write("app/src/client.miz", client);
    let cold = w.load(client, &BTreeMap::new()).unwrap();
    let saved = saved_summaries(&cold);
    let warm = w.load(client, &saved).unwrap();
    assert_eq!(saved_summaries(&warm), saved);
    let visible = warm.imports().visible_symbols().unwrap();
    let [(_, owner, row, path)] = visible.as_slice() else {
        panic!("expected one forwarded structure")
    };
    assert_eq!(path.join("."), "F.FolSignature");
    assert!(warm.current_interface(snapshot()).is_some());
    assert_eq!(owner.module_path, "fol");
    assert_eq!(owner.package_version.as_deref(), Some("1.0.0"));
    assert_eq!(
        row.rendered_signature,
        "struct FolSignature where field functions -> set ; field predicates -> set ; \
         field function_arities -> set ; field predicate_arities -> set ; end ;"
    );
    w.write(
        "v1/src/fol.miz",
        &source.replace("predicate_arities -> set", "predicate_arities -> object"),
    );
    assert!(warm.current_interface(snapshot()).is_none());
    let facade = ModuleId::new(w.entry.package().clone(), ModulePath::new("facade"));
    let stale = BTreeMap::from([(facade.clone(), saved[&facade].clone())]);
    assert_eq!(
        w.load(client, &stale).unwrap_err(),
        "summary.interface-mismatch"
    );
    let changed = w.load(client, &BTreeMap::new()).unwrap();
    assert_ne!(
        changed.imports().visible_symbols().unwrap()[0]
            .2
            .interface_fingerprint,
        row.interface_fingerprint
    );
}

#[test]
fn canonical_reload_is_bound_to_the_entire_source_closure() {
    let w = Workspace::new();
    let original = w.check(CLIENT).unwrap();
    let facade = "import old.subset; export subset;";
    w.write("app/src/facade.miz", facade);
    let client = CLIENT.replace("old.subset", ".facade");
    assert_eq!(w.check(&client).unwrap(), original);
    let cold = w.load(&client, &BTreeMap::new()).unwrap();
    let saved = saved_summaries(&cold);
    let warm = w.load(&client, &saved).unwrap();
    assert_eq!(cold.summary(), warm.summary());
    assert_eq!(
        check_module_references(&cold).unwrap(),
        check_module_references(&warm).unwrap()
    );
    assert_eq!(
        w.load(CLIENT, &saved).unwrap_err(),
        "intake.source-mismatch"
    );
    let mut foreign = saved.clone();
    let leaf = original[0].module();
    let direct = ModuleId::new(w.entry.package().clone(), ModulePath::new("facade"));
    foreign.insert(leaf.clone(), saved[&direct].clone());
    assert_eq!(
        w.load(&client, &foreign).unwrap_err(),
        "summary.foreign-module"
    );
    for id in [leaf, &direct] {
        let mut altered = cold
            .imports()
            .summaries()
            .iter()
            .find(|s| s.module.module_path == id.path().as_str())
            .unwrap()
            .clone();
        if id == leaf {
            altered.exported_symbols[0]
                .rendered_signature
                .push_str(" bogus");
        } else {
            altered.reexports.clear();
        }
        altered.refresh_interface_hash().unwrap();
        let mut replaced = saved.clone();
        replaced.insert(id.clone(), module_summary_json(&altered).unwrap());
        assert_eq!(
            w.load(&client, &replaced).unwrap_err(),
            "summary.interface-mismatch"
        );
    }
    w.write("v1/src/subset.miz", &SUBSET.replace("SubsetDef", "Changed"));
    let facade_only = BTreeMap::from([(direct.clone(), saved[&direct].clone())]);
    assert_eq!(
        w.load(&client, &facade_only).unwrap_err(),
        "summary.interface-mismatch"
    );
    w.write("v1/src/subset.miz", &format!("\n{SUBSET}"));
    assert_eq!(w.load(&client, &saved).unwrap_err(), "summary.stale-source");
    assert_eq!(
        w.check(&client.replace("import .facade;", "import .facade as Renamed;"))
            .unwrap(),
        original
    );
    w.write("app/src/client.miz", &client);
    w.write("app/src/facade.miz", &format!("\n{facade}"));
    assert_eq!(
        w.load(
            &client,
            &BTreeMap::from([(direct.clone(), saved[&direct].clone())])
        )
        .unwrap_err(),
        "summary.stale-source"
    );
}

// Saved ordered RUP witness for the M1a encoding. Its validity is checked anew.
const RUP: &[u8] = b"63 0 16 32 48 62 53 49 50 3 15 51 19 31 35 47 60 57 54 13 55 29 58 45 37 11 27 41 38 9 25 39 0\n";
// Exact text LRAT from the pinned isolated CLI for the two premise counts.
const TRANSITIVE_LRAT: &[u8] =
    b"63 27 0 62 53 0\n64 -28 0 62 60 0\n65 4 0 63 49 0\n66 5 0 63 50 0\n\
    67 6 0 63 51 0\n68 29 0 64 57 0\n69 -2 0 64 58 0\n70 12 0 66 65 3 0\n\
    71 17 0 67 66 19 0\n72 22 0 67 65 35 0\n73 1 0 68 54 0\n74 3 0 68 55 0\n\
    75 13 0 70 16 15 0\n76 18 0 71 32 31 0\n77 23 0 72 48 47 0\n78 14 0 75 73 13 0\n\
    79 19 0 76 74 29 0\n80 -24 0 77 69 45 0\n81 7 0 80 37 0\n82 -25 0 80 41 0\n\
    83 15 0 81 78 11 0\n84 20 0 81 79 27 0\n85 8 0 82 38 0\n86 -10 0 82 39 0\n\
    87 9 0 85 83 9 0\n88 0 87 86 84 25 0\n";
const SINGLE_LRAT: &[u8] = b"43 d 40 0\n44 19 0 43 37 0\n45 -20 0 43 41 0\n46 2 0 44 33 0\n\
    47 3 0 44 34 0\n48 4 0 44 35 0\n49 1 0 45 38 0\n50 0 49 45 39 0\n";
const STALE: &str = "claim closure differs from current source, evidence or policy";
const TRANSITIVITY: &str = "import old.subset;
theorem SubsetTrans: for X, Y, Z being set st X c= Y & Y c= Z holds X c= Z by SubsetDef;";

fn snapshot() -> BuildSnapshotId {
    BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        "04".repeat(32)
    ))
    .unwrap()
}

fn publish_policy() -> VerifierPolicy {
    VerifierPolicy::release()
        .with_profile_id("publish")
        .with_instance_search_limits(Some([4, 3, 0, 1]))
}

impl Workspace {
    fn published(&self) -> (ModuleId, CanonicalJson) {
        let producer = self.check(CLIENT).unwrap()[0].module().clone();
        let module = self
            .load_entry(&producer, SUBSET, &BTreeMap::new())
            .unwrap();
        let path = PublishedArtifactPath::new("subset.contract").unwrap();
        publish_predicate_contract(&module, &self.root, &path).unwrap();
        let export = read_published_artifact(&self.root, &path, Default::default())
            .unwrap()
            .value;
        (producer, export)
    }

    fn projection<'a>(
        &'a self,
        text: &str,
        contract: &'a CanonicalJson,
    ) -> mizar_driver::driver::ImportedSourceSequent<'a> {
        mizar_driver::driver::ImportedSourceSequent {
            workspace: WorkspaceRoot::new(self.root.join("app").to_str().unwrap()),
            entry: &self.entry,
            expected_source: hash_text(text),
            snapshot: snapshot(),
            contract,
        }
    }

    fn reload(
        &self,
        text: &str,
        producer: &ModuleId,
        export: &CanonicalJson,
    ) -> Result<ModuleResolver, String> {
        let CanonicalJson::Object(fields) = export else {
            panic!("expected contract")
        };
        self.write("app/src/client.miz", text);
        self.load(
            text,
            &BTreeMap::from([(producer.clone(), fields["summary"].clone())]),
        )
    }
}

fn verify_import(
    resolver: &ModuleResolver,
    export: &CanonicalJson,
    proof: &[u8],
) -> mizar_proof::claim::SequentEvidence {
    let policy = publish_policy();
    let saved = evaluate_imported_source_sequent(resolver, export, snapshot(), &policy, |_| {
        Ok(proof.to_vec())
    })
    .unwrap();
    if let Some(path) = std::env::var_os("MIZAR_SAT_CHECK_CADICAL") {
        let (live, wire, problem) = prove_imported_source_sequent(
            resolver,
            export,
            snapshot(),
            &policy,
            path.as_ref(),
            &Default::default(),
        )
        .unwrap();
        assert_eq!(wire, saved.1);
        assert_eq!(problem, saved.2);
        live.validate_stored(saved.0.record()).unwrap();
    }
    saved
}

#[test]
fn strict_import_checks_the_citing_theorem() {
    use mizar_atp::{
        backend::EncodedBackendProblem,
        problem::{ConcreteFormat, LogicProfile},
        translator::translate_source_sequent,
    };
    use mizar_kernel::sat_encoding::EncodedSatProblem;
    use mizar_vc::vc_ir::{PremiseRef, VcFormulaRef, VcStatus};

    let w = Workspace::new();
    let (producer, export) = w.published();
    let resolver = w.reload(TRANSITIVITY, &producer, &export).unwrap();
    let check = check_imported_source_sequent(&resolver).unwrap();
    let (predicate, theorem) = check.symbols();
    assert_eq!(predicate.module(), &producer);
    assert_eq!(theorem.module(), &w.entry);
    assert_ne!(check.ranges().0.source_id, check.ranges().1.source_id);
    let target = source_claim_identity(theorem);
    let dependency = source_claim_identity(predicate);
    let (core, vcs) = mizar_vc::generator::generate_source_sequent(&check, snapshot()).unwrap();
    assert_eq!(vcs.vcs().len(), 1);
    assert_eq!(vcs.vcs()[0].premises.len(), 1);
    let origin = &core.definitions().iter().next().unwrap().1.source;
    assert_eq!(
        origin.anchor,
        mizar_core::core_ir::CoreSourceAnchor::SourceRange(check.citation().unwrap())
    );
    assert!(format!("{origin:?}").contains(&format!("{:?}", check.ranges().0)));

    // Compare the open production obligation with both fresh strict evaluations.
    let translation = translate_source_sequent(
        &check,
        &core,
        &vcs,
        LogicProfile::source_sequent().unwrap(),
        None,
    )
    .unwrap();
    let binding = translation.target_binding().fingerprint();
    let input = EncodedBackendProblem::encode(&translation, ConcreteFormat::Tptp).unwrap();
    let row = &vcs.vcs()[0];
    assert_eq!(row.status, VcStatus::Open);
    let [premise] = row.local_context.entries() else {
        panic!("expected only the imported definition")
    };
    assert_eq!(row.premises, [PremiseRef::LocalContext(premise.id)]);
    let (definition, goal) = check.roots();
    let formula = |id| VcFormulaRef::Core(mizar_core::core_ir::CoreFormulaId::new(id));
    assert_eq!(premise.formula, Some(formula(definition)));
    assert_eq!(row.goal, formula(goal));
    assert_eq!(
        mizar_proof::claim::evaluate_source_sequent_with_evidence(
            &check,
            snapshot(),
            &publish_policy()
        )
        .unwrap_err(),
        "source sequent requires an exact publish policy"
    );
    assert_eq!(
        mizar_proof::claim::evaluate_source_sequent_claim(
            &check,
            snapshot(),
            &VerifierPolicy::development()
        )
        .unwrap_err(),
        "source sequent requires an exact publish policy"
    );
    let (other, wire, problem) = verify_import(&resolver, &export, TRANSITIVE_LRAT);
    let (sat, proposal, checked) =
        evaluate_imported_source_sequent(&resolver, &export, snapshot(), &publish_policy(), |_| {
            Ok(RUP.to_vec())
        })
        .unwrap();
    assert_eq!(wire, proposal);
    assert_eq!(problem, checked);
    assert_eq!(problem.target_vc().algorithm_id, binding.algorithm_id());
    assert_eq!(problem.target_vc().digest, binding.digest());
    assert_eq!(
        problem,
        EncodedSatProblem::from_source_sequent(&check, &vcs.debug_text(), &wire).unwrap()
    );
    assert_ne!(other.record(), sat.record());
    for claim in [&sat, &other] {
        let record = claim.record();
        assert!(record.proof_evidence);
        assert_eq!(record.profile, "publish");
        assert_eq!(record.targets, std::slice::from_ref(&target));
        let decision = &record.decisions[0];
        assert_eq!(decision.disposition, "independent");
        assert!(decision.assumptions.is_empty() && decision.unfinished.is_empty());
        for root in ["set", "object", "in"] {
            let builtin = BuiltinId::language_core(root).unwrap();
            assert!(decision.paths.contains(&vec![
                target.clone(),
                dependency.clone(),
                builtin.as_str().into()
            ]));
        }
        let result = record
            .records
            .iter()
            .find(|r| r.identity == target)
            .unwrap();
        assert_eq!(result.authority, "dependency");
        let evidence = result.evidence_target.as_ref().unwrap();
        assert!(evidence.contains("text-lrat/ordered-rup/v1"));
        assert!(evidence.contains(&format!(
            "input={} provenance={}",
            input.input_hash().to_lower_hex(),
            input.provenance_hash().to_lower_hex()
        )));
        assert!(result.evidence_hash.is_some());
    }
    let saved = read_claim_closure(&claim_closure_json(sat.record()).unwrap()).unwrap();
    let fresh = w.reload(TRANSITIVITY, &producer, &export).unwrap();
    evaluate_imported_source_sequent(&fresh, &export, snapshot(), &publish_policy(), |_| {
        Ok(RUP.to_vec())
    })
    .unwrap()
    .0
    .validate_stored(&saved)
    .unwrap();
    assert_eq!(other.validate_stored(&saved).unwrap_err(), STALE);
    let another = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        "05".repeat(32)
    ))
    .unwrap();
    for (id, policy) in [
        (another, publish_policy()),
        (
            snapshot(),
            publish_policy().with_instance_search_limits(Some([5, 3, 0, 1])),
        ),
    ] {
        let claim =
            evaluate_imported_source_sequent(&fresh, &export, id, &policy, |_| Ok(RUP.to_vec()))
                .unwrap()
                .0;
        assert_eq!(claim.validate_stored(&saved).unwrap_err(), STALE);
    }
}

#[test]
fn strict_import_formal_export() {
    use mizar_artifact::store::canonical_json_bytes;
    use mizar_atp::{
        backend::EncodedBackendProblem,
        problem::{ConcreteFormat, LogicProfile},
        translator::translate_source_sequent,
    };
    use mizar_resolve::resolved_ast::{SurfaceResolvedArena, SurfaceResolvedArenaError};
    use mizar_syntax::{
        SurfaceAst, SurfaceAstBuilder, SurfaceFormulaConnective, SurfaceNodeKind as N,
        SyntaxKind as K,
    };
    use serde_json::{Value, json};

    let w = Workspace::new();
    let (producer, contract) = w.published();
    let resolver = w.reload(TRANSITIVITY, &producer, &contract).unwrap();
    let check = check_imported_source_sequent(&resolver).unwrap();
    let request = w.projection(TRANSITIVITY, &contract);
    let bytes = request.export().unwrap();
    assert_eq!(bytes, request.export().unwrap());
    let data: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(data["schema"], "imported-source-sequent/v1");
    assert_eq!(data["observations"], json!({"seed":"Active","vc":"Open"}));
    assert_eq!(
        data["gaps"],
        json!([
            "Checker: no independent definition introduction license or staged background",
            "Formal: source correspondence and reference coverage unchecked"
        ])
    );
    for key in ["claim", "candidate", "sat_problem", "lrat", "validity"] {
        assert!(data.get(key).is_none());
    }
    for (role, text, source) in [
        ("definition", SUBSET, check.definition_source()),
        ("theorem", TRANSITIVITY, check.source()),
    ] {
        let syntax = &data["syntax"][role];
        assert_eq!(syntax["original"], json!(text.as_bytes()));
        assert_eq!(
            syntax["source_unit"],
            json!(
                source
                    .source_context()
                    .unwrap()
                    .canonical_disk_bytes()
                    .unwrap()
            )
        );
        let ast = SurfaceAst::from_canonical_bytes(
            &serde_json::from_value::<Vec<u8>>(syntax["ast"].clone()).unwrap(),
            source.source_id(),
        )
        .unwrap();
        source.validate_against(&ast, source.module()).unwrap();

        // Check the direct grammar slots before a syntax consumer removes wrappers.
        let mut slots = Vec::new();
        for parent in ast.node_views() {
            let kind = parent.syntax_kind();
            let expected = match kind {
                K::DefinitionParameter => K::QualifiedVariableSegment,
                K::QuantifiedFormula => K::QuantifierVariableSegment,
                K::PredicatePattern | K::BuiltinPredicateApplication | K::BinaryFormula => K::Token,
                K::PredicateSegment => K::PredicateHead,
                K::JustificationClause => K::ReferenceList,
                _ => continue,
            };
            let child = ast.node_view(parent.children()[1]).unwrap();
            assert_eq!(child.syntax_kind(), expected);
            let span = child.range();
            slots.push((span.start, kind, &text[span.start..span.end]));
        }
        slots.sort_by_key(|slot| slot.0);
        let expected: &[_] = if role == "definition" {
            &[
                (17, K::DefinitionParameter, "X, Y be set"),
                (50, K::PredicatePattern, "c="),
                (69, K::QuantifiedFormula, "x being object"),
                (89, K::BuiltinPredicateApplication, "in"),
                (102, K::BuiltinPredicateApplication, "in"),
            ]
        } else {
            &[
                (44, K::QuantifiedFormula, "X, Y, Z being set"),
                (67, K::PredicateSegment, "c="),
                (72, K::BinaryFormula, "&"),
                (76, K::PredicateSegment, "c="),
                (89, K::PredicateSegment, "c="),
                (97, K::JustificationClause, "SubsetDef"),
            ]
        };
        assert_eq!(slots, expected);

        // These two pilot trees have unqualified heads and one ordinary conjunction.
        let misplaced = |tree: &SurfaceAst| {
            let mut errors = Vec::new();
            for parent in tree.nodes() {
                let expected: &[K] = match &parent.kind {
                    N::PredicatePattern => &[K::Token, K::Token, K::Token],
                    N::TheoremItem => &[
                        K::Token,
                        K::Token,
                        K::Token,
                        K::FormulaExpression,
                        K::JustificationClause,
                        K::Token,
                    ],
                    N::JustificationClause => &[K::Token, K::ReferenceList],
                    N::ReferenceList => &[K::Reference],
                    N::Reference => &[K::Token],
                    N::PredicateApplication => &[K::PredicateSegment],
                    N::PredicateSegment => {
                        &[K::TermExpression, K::PredicateHead, K::TermExpression]
                    }
                    N::PredicateHead => &[K::QualifiedSymbol],
                    N::QualifiedSymbol => &[K::PathSegment],
                    N::PathSegment => &[K::Token],
                    N::BinaryFormula(op) => {
                        assert_eq!(op.connective, SurfaceFormulaConnective::And);
                        assert!(!op.repeated);
                        &[K::PredicateApplication, K::Token, K::PredicateApplication]
                    }
                    _ => continue,
                };
                let children = parent.children.iter().map(|id| tree.node(*id).unwrap());
                if !children
                    .map(|node| node.kind.syntax_kind())
                    .eq(expected.iter().copied())
                {
                    errors.push(parent.kind.syntax_kind());
                } else if let [child] = parent.children[..] {
                    assert_eq!(tree.node(child).unwrap().range, parent.range);
                }
            }
            errors
        };
        assert_eq!(misplaced(&ast), []);

        // Move a wrapper to punctuation, or change only storage IDs (Formal #60).
        let reject = |bypass: Option<K>, wrap: Option<K>, errors: &[K]| {
            let mut order: Vec<_> = ast.node_views().collect();
            let reindex = bypass.is_none() && wrap.is_none();
            if reindex {
                // Exchange both operand subtrees of the first application in storage.
                // Follow the original child IDs so their written order is unchanged.
                let mut terms = ast
                    .node_views()
                    .filter(|n| n.syntax_kind() == K::TermExpression);
                let left = terms.next().unwrap();
                let right = terms.next().unwrap();
                order.swap(left.children()[0].index(), right.children()[0].index());
                order.swap(left.id().index(), right.id().index());
            }
            let start = text
                .find(match bypass {
                    Some(K::ReferenceList) => "SubsetDef",
                    Some(K::FormulaExpression) => "for",
                    _ => "c=",
                })
                .unwrap();
            let mut builder = SurfaceAstBuilder::new(ast.source_id);
            let mut ids = BTreeMap::new();
            for node in order {
                let mut children: Vec<_> = node.children().iter().map(|id| ids[id]).collect();
                let id = if let Some(token) = node.as_token() {
                    builder.add_token(token.kind, token.text.clone(), node.range())
                } else if Some(node.syntax_kind()) == bypass && node.range().start == start {
                    let [child] = children[..] else { panic!() };
                    child
                } else {
                    if Some(node.syntax_kind()) == wrap {
                        let slot = match node.syntax_kind() {
                            K::JustificationClause => 0,
                            K::TheoremItem => 5,
                            _ => 1,
                        };
                        let span = ast.node_view(node.children()[slot]).unwrap().range();
                        children[slot] =
                            builder.add_node(N::PathSegment, span, vec![children[slot]]);
                    }
                    builder.add_node(node.kind().clone(), node.range(), children)
                };
                ids.insert(node.id(), id);
            }
            let altered = builder.finish(Some(ids[&ast.root().unwrap()]), None);
            let encoded = altered.canonical_bytes().unwrap();
            assert_ne!(encoded, ast.canonical_bytes().unwrap());
            let decoded = SurfaceAst::from_canonical_bytes(&encoded, ast.source_id).unwrap();
            assert_eq!(decoded.token_nodes(), ast.token_nodes());
            for id in ast.token_nodes() {
                assert_eq!(decoded.node(*id), ast.node(*id));
            }
            assert_eq!(
                decoded.green_node().to_string(),
                ast.green_node().to_string()
            );
            assert_eq!(misplaced(&decoded), errors);
            if reindex {
                assert_eq!(decoded.green_node(), ast.green_node());
                SurfaceResolvedArena::lower(&decoded, source.module()).unwrap();
                assert!(matches!(
                    source.validate_against(&decoded, source.module()),
                    Err(SurfaceResolvedArenaError::ChildListMismatch { .. })
                ));
            }
            let mut foreign = data.clone();
            foreign["syntax"][role]["ast"] = json!(encoded);
            let bytes = serde_json::to_vec(&foreign).unwrap();
            assert_eq!(
                request
                    .validity_receipt(&publish_policy(), &bytes, &[], None)
                    .unwrap_err(),
                "source-sequent.export.inventory_mismatch"
            );
        };
        reject(None, None, &[]);
        if role == "definition" {
            reject(None, Some(K::PredicatePattern), &[K::PredicatePattern]);
        } else {
            reject(
                Some(K::FormulaExpression),
                Some(K::TheoremItem),
                &[K::TheoremItem],
            );
            reject(
                Some(K::ReferenceList),
                Some(K::JustificationClause),
                &[K::JustificationClause],
            );
            reject(Some(K::PathSegment), None, &[K::QualifiedSymbol]);
            reject(Some(K::QualifiedSymbol), None, &[K::PredicateHead]);
            reject(Some(K::PredicateHead), None, &[K::PredicateSegment]);
            reject(None, Some(K::BinaryFormula), &[K::BinaryFormula]);
            reject(
                Some(K::PredicateHead),
                Some(K::BinaryFormula),
                &[K::PredicateSegment, K::BinaryFormula],
            );
        }
    }
    let p = &data["production"];
    let [row] = p["rows"].as_array().unwrap().as_slice() else {
        panic!()
    };
    let predicate = source_claim_identity(check.symbols().0);
    let theorem = source_claim_identity(check.symbols().1);
    let citation = check.citation().unwrap();
    let site = json!(["theorem", citation.start, citation.end]);
    assert_eq!(row["citation"], json!({"predicate":predicate,"span":site}));
    assert_eq!(row["theorem"], theorem);
    assert_eq!(p["definition"]["predicate"], predicate);
    // Follow each written operand through its own term to its lexical binding.
    // The two middle Y occurrences in the antecedent share only the binding.
    let membership = BuiltinId::language_core("in").unwrap();
    let mut applications = p["formulas"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| matches!(f["node"][0].as_str(), Some("in" | "atom")));
    for (unit, source, text, first, left, right) in [
        ("definition", SUBSET, "x in X", 0, 2, 0),
        ("definition", SUBSET, "x in Y", 2, 2, 1),
        ("definition", SUBSET, "X c= Y", 5, 0, 1),
        ("theorem", TRANSITIVITY, "X c= Y", 9, 3, 4),
        ("theorem", TRANSITIVITY, "Y c= Z", 11, 4, 5),
        ("theorem", TRANSITIVITY, "X c= Z", 13, 3, 5),
    ] {
        let formula = applications.next().unwrap();
        let start = source.find(text).unwrap();
        let end = start + text.len();
        assert_eq!(formula["origin"], json!([unit, start, end]));
        let node = if text.contains(" in ") {
            json!(["in", membership.as_str(), first, first + 1])
        } else {
            json!(["atom", predicate, [first, first + 1]])
        };
        assert_eq!(formula["node"], node);
        for (id, binding, at) in [(first, left, start), (first + 1, right, end - 1)] {
            assert_eq!(
                p["terms"][id],
                json!({"id":id, "binding":binding, "span":[unit, at, at + 1]})
            );
            assert_eq!(p["bindings"][binding]["name"], &source[at..at + 1]);
            assert_eq!(p["bindings"][binding]["span"][0], unit);
        }
    }
    assert!(applications.next().is_none());
    assert_eq!(p["formulas"][2]["node"], json!(["implies", 0, 1]));
    assert_eq!(
        p["definition"]["contract"],
        json!(canonical_json_bytes(&contract))
    );
    let def = check.ranges().0;
    assert_eq!(
        p["definition"]["span"],
        json!(["definition", def.start, def.end])
    );
    for (id, _, range, _, _) in check.formulas() {
        let formula = &p["formulas"][id];
        let imported = range.source_id == def.source_id;
        let origin = json!([
            if imported { "definition" } else { "theorem" },
            range.start,
            range.end
        ]);
        assert_eq!(formula["origin"], origin);
        assert_eq!(&formula["span"], if imported { &site } else { &origin });
    }
    let (core, vcs) = mizar_vc::generator::generate_source_sequent(&check, snapshot()).unwrap();
    let seed = core.obligation_seeds().iter().next().unwrap().1;
    assert_eq!(row["context"].as_array().unwrap().len(), 1);
    assert_eq!(row["context"][0]["formula"], seed.context[0].index());
    assert_eq!(row["context"][0]["role"], "positive_cited_definition");
    assert_eq!(row["goal"], seed.goal.unwrap().index());
    assert_eq!(row["polarity"], "assert_false_for_refutation");
    let translation = translate_source_sequent(
        &check,
        &core,
        &vcs,
        LogicProfile::source_sequent().unwrap(),
        None,
    )
    .unwrap();
    let input = EncodedBackendProblem::encode(&translation, ConcreteFormat::Tptp).unwrap();
    assert_eq!(row["translation"]["fof"], json!(input.input_text()));
    assert_eq!(
        row["translation"]["provenance"],
        input.provenance_hash().to_lower_hex()
    );

    let (claim, candidate, problem) = verify_import(&resolver, &contract, TRANSITIVE_LRAT);
    let receipt =
        |stored| request.validity_receipt(&publish_policy(), &bytes, TRANSITIVE_LRAT, stored);
    let first = receipt(None).unwrap();
    assert_eq!(receipt(Some(&first)).unwrap(), first);
    let record: Value = serde_json::from_slice(&first).unwrap();
    let mut hash = mizar_session::domain_hasher("mizar-driver/imported-source-sequent/v1");
    hash.update(&bytes);
    assert_eq!(record["schema"], "imported-source-sequent-validity/v1");
    assert_eq!(record["export"], hash.finalize().to_hex().as_str());
    assert_eq!(record["target"], row["target"]);
    assert_eq!(record["candidate"], json!(candidate));
    assert_eq!(record["sat_problem"], json!(problem.canonical_bytes()));
    assert_eq!(record["lrat"], json!(TRANSITIVE_LRAT));
    assert_eq!(
        record["claim"],
        json!(canonical_json_bytes(
            &claim_closure_json(claim.record()).unwrap()
        ))
    );
    assert_eq!(claim.record().decisions[0].disposition, "independent");
    for (id, dependencies) in [
        (predicate, &p["definition"]["prerequisites"]),
        (theorem, &row["prerequisites"]),
    ] {
        let declared = claim
            .record()
            .records
            .iter()
            .find(|r| r.identity == id)
            .unwrap();
        assert_eq!(*dependencies, json!(declared.dependencies));
    }
    println!("strict export {}", std::str::from_utf8(&bytes).unwrap());
    println!("strict receipt {}", std::str::from_utf8(&first).unwrap());
}

#[test]
fn strict_import_formal_export_rejects_substitutions() {
    use serde_json::{Value, json};
    let w = Workspace::new();
    let (_, contract) = w.published();
    w.write("app/src/client.miz", TRANSITIVITY);
    let request = w.projection(TRANSITIVITY, &contract);
    let bytes = request.export().unwrap();
    let data: Value = serde_json::from_slice(&bytes).unwrap();
    for (path, value) in [
        ("/syntax/definition", data["syntax"]["theorem"].clone()),
        ("/production/definition/contract", json!([])),
        ("/production/rows/0/citation/span/0", json!("definition")),
        ("/production/formulas/0/origin/0", json!("theorem")),
        (
            "/production/formulas/0/node/1",
            data["production"]["definition"]["predicate"].clone(),
        ),
        ("/production/formulas/2/node", json!(["implies", 1, 0])),
        ("/production/formulas/14/node/2", json!([12, 11])),
        ("/production/terms/11/binding", json!(1)),
        (
            "/production/terms/11/span",
            data["production"]["terms"][10]["span"].clone(),
        ),
        ("/production/formulas/23/node/1/1/1", json!(18)),
        (
            "/production/rows/0/prerequisites/0",
            data["production"]["definition"]["prerequisites"][0].clone(),
        ),
        ("/production/rows/0/context", json!([])),
        (
            "/production/rows/0/goal",
            data["production"]["definition"]["formula"].clone(),
        ),
    ] {
        let mut changed = data.clone();
        *changed.pointer_mut(path).unwrap() = value;
        let foreign = serde_json::to_vec(&changed).unwrap();
        assert_eq!(
            request
                .validity_receipt(&publish_policy(), &foreign, RUP, None)
                .unwrap_err(),
            "source-sequent.export.inventory_mismatch",
            "{path}"
        );
    }
    assert_eq!(
        request
            .validity_receipt(&VerifierPolicy::development(), &bytes, RUP, None)
            .unwrap_err(),
        "source sequent requires an exact publish policy"
    );
    let replay = |lrat, stored| request.validity_receipt(&publish_policy(), &bytes, lrat, stored);
    assert_eq!(replay(SINGLE_LRAT, None).unwrap_err(), "invalid LRAT proof");
    let saved = replay(TRANSITIVE_LRAT, None).unwrap();
    // Different valid refutations of this CNF still have distinct evidence hashes.
    assert_eq!(
        replay(RUP, Some(&saved)).unwrap_err(),
        "source-sequent.export.validity_mismatch"
    );
    w.write("v1/src/subset.miz", &format!("\n{SUBSET}"));
    assert_eq!(
        request.export().unwrap_err(),
        "source-sequent.export.contract_mismatch"
    );
}

#[test]
fn strict_import_requires_the_exact_witness_and_policy() {
    use mizar_proof::policy::{
        PortfolioEarlyStopClass, PortfolioEarlyStopInput, PortfolioEarlyStopReason,
        ProofPolicyEvaluator,
    };
    let w = Workspace::new();
    let (producer, export) = w.published();
    let single = TRANSITIVITY.replace("X c= Y & Y c= Z holds X c= Z", "X c= Y holds X c= Y");
    let other = w.reload(&single, &producer, &export).unwrap();
    verify_import(&other, &export, SINGLE_LRAT);
    let resolver = w.reload(TRANSITIVITY, &producer, &export).unwrap();
    assert_eq!(
        read_claim_closure(&export).unwrap_err(),
        "$: unknown field `definition`"
    );
    let policy = publish_policy();
    let early = ProofPolicyEvaluator::new(policy.clone()).portfolio_early_stop_decision(
        &PortfolioEarlyStopInput::new(
            Some(PortfolioEarlyStopClass::KernelVerified),
            [PortfolioEarlyStopClass::KernelVerified],
        ),
    );
    assert!(!early.may_stop());
    assert_eq!(
        early.reason(),
        PortfolioEarlyStopReason::ObservedClassNotSelectable
    );
    let verify = |policy: &VerifierPolicy, proof: &[u8]| {
        evaluate_imported_source_sequent(&resolver, &export, snapshot(), policy, |_| {
            Ok(proof.to_vec())
        })
    };
    for unsupported in [
        VerifierPolicy::development(),
        policy.clone().with_checker_schema_version(2),
        policy.clone().with_kernel_evidence_formats([]),
    ] {
        assert_eq!(
            verify(&unsupported, RUP).unwrap_err(),
            "source sequent requires an exact publish policy"
        );
    }
    let foreign =
        policy
            .clone()
            .with_effective_context(hash_text("other"), vec!["other".into()], true, None);
    assert_eq!(
        verify(&foreign, RUP).unwrap_err(),
        "source-sequent.import.policy_context"
    );
    for proof in [
        b"1 0 0\n".as_slice(),
        &RUP[..RUP.len() - 3],
        b"",
        SINGLE_LRAT,
    ] {
        assert_eq!(verify(&policy, proof).unwrap_err(), "invalid LRAT proof");
    }
    let oversized = vec![b' '; mizar_kernel::sat_checker::MAX_LRAT_BYTES + 1];
    for proof in [oversized.as_slice(), b"5000001 0 1 2 0\n"] {
        assert_eq!(
            verify(&policy, proof).unwrap_err(),
            "LRAT resource limit exceeded"
        );
    }
    assert_eq!(
        evaluate_imported_source_sequent(&resolver, &export, snapshot(), &policy, |_| {
            Err("LRAT producer failed".into())
        })
        .unwrap_err(),
        "LRAT producer failed"
    );
    // The live positive above establishes that isolation is available.
    if std::env::var_os("MIZAR_SAT_CHECK_CADICAL").is_some() {
        assert_eq!(
            prove_imported_source_sequent(
                &resolver,
                &export,
                snapshot(),
                &policy,
                &w.root,
                &Default::default(),
            )
            .unwrap_err(),
            "registration producer must be a regular file"
        );
    }
    let current = verify(&policy, RUP).unwrap().0;
    for fault in 0..4 {
        let mut saved = current.record().clone();
        let result = saved
            .records
            .iter_mut()
            .find(|r| r.identity == saved.targets[0])
            .unwrap();
        match fault {
            0 => result.authority = "solver_trusted_batsat".into(),
            1 => result.dependencies.clear(),
            2 => result.evidence_hash = Some(hash_text("foreign").to_lower_hex()),
            _ => {
                let target = result.evidence_target.as_mut().unwrap();
                *target = target.replace("text-lrat/ordered-rup/v1", "signed-elimination/v1");
            }
        }
        let stored = read_claim_closure(&claim_closure_json(&saved).unwrap()).unwrap();
        assert_eq!(current.validate_stored(&stored).unwrap_err(), STALE);
    }
}

#[test]
fn strict_import_keeps_the_missing_inclusion_unproved() {
    let w = Workspace::new();
    let (producer, export) = w.published();
    let client = TRANSITIVITY.replace(" & Y c= Z", "");
    let resolver = w.reload(&client, &producer, &export).unwrap();
    let check = check_imported_source_sequent(&resolver).unwrap();
    let (core, vcs) = mizar_vc::generator::generate_source_sequent(&check, snapshot()).unwrap();
    assert_eq!(vcs.vcs()[0].premises.len(), 1);
    assert_eq!(
        evaluate_imported_source_sequent(
            &resolver,
            &export,
            snapshot(),
            &publish_policy(),
            |_| panic!("unexpected SAT production")
        )
        .unwrap_err(),
        "no guarded Vampire candidate for source sequent"
    );
    let request = w.projection(&client, &export);
    let bytes = request.export().unwrap();
    assert_eq!(
        request
            .validity_receipt(&publish_policy(), &bytes, TRANSITIVE_LRAT, None)
            .unwrap_err(),
        "no guarded Vampire candidate for source sequent"
    );
    // Check the same nonproof at the Kernel boundary despite the failed search.
    let digest = mizar_session::bridge_fingerprint_hash(
        "mizar-atp/source-sequent/v1",
        format!("{}\n{}", core.debug_text(), vcs.debug_text()).as_bytes(),
    );
    let (def, goal) = check.roots();
    let wire = format!(
        "refute-v1 {} {def} {goal}\nfresh 3 6\nfresh 4 7\nfresh 5 8\nfresh 2 9\n+ 13 6 7 9\n- 14 6 8 9\n",
        digest.to_lower_hex()
    );
    let problem = mizar_kernel::sat_encoding::EncodedSatProblem::from_source_sequent(
        &check,
        &vcs.debug_text(),
        wire.as_bytes(),
    )
    .unwrap();
    for proof in [RUP, TRANSITIVE_LRAT, SINGLE_LRAT] {
        assert_eq!(
            mizar_kernel::sat_checker::check_lrat(&problem, proof).unwrap_err(),
            "invalid LRAT proof"
        );
    }
}

#[test]
fn strict_import_binds_the_locked_dependency_even_with_equal_clauses() {
    use mizar_frontend::cache_key::FrontendCacheKeys;
    use serde_json::Value;

    let w = Workspace::new();
    let (old, export) = w.published();
    let before = w.reload(TRANSITIVITY, &old, &export).unwrap();
    let (saved, candidate, original) = verify_import(&before, &export, TRANSITIVE_LRAT);
    let request = w.projection(TRANSITIVITY, &export);
    let bytes = request.export().unwrap();
    let receipt = request
        .validity_receipt(&publish_policy(), &bytes, TRANSITIVE_LRAT, None)
        .unwrap();
    let manifest = fs::read_to_string(w.root.join("app/Cargo.toml")).unwrap();
    w.write(
        "app/Cargo.toml",
        &manifest
            .replace("../v1", "../swap")
            .replace("../v2", "../v1")
            .replace("../swap", "../v2"),
    );
    let (new, updated) = w.published();
    assert_ne!(old.package(), new.package());
    assert_eq!(
        w.reload(TRANSITIVITY, &new, &export).unwrap_err(),
        "summary.foreign-module"
    );
    let after = w.reload(TRANSITIVITY, &new, &updated).unwrap();
    assert_eq!(before.summary().source_hash, after.summary().source_hash);
    assert_eq!(
        request.export().unwrap_err(),
        "source-sequent.export.contract_mismatch"
    );
    let new_request = w.projection(TRANSITIVITY, &updated);
    assert_eq!(
        new_request
            .validity_receipt(&publish_policy(), &bytes, TRANSITIVE_LRAT, None)
            .unwrap_err(),
        "source-sequent.export.inventory_mismatch"
    );
    let new_bytes = new_request.export().unwrap();
    // Same written trees, different provider for the client's imported notation.
    let previous: Value = serde_json::from_slice(&bytes).unwrap();
    let mut mixed: Value = serde_json::from_slice(&new_bytes).unwrap();
    assert_eq!(serde_json::to_vec(&mixed).unwrap(), new_bytes);
    let old_syntax = &previous["syntax"];
    let new_syntax = &mixed["syntax"];
    for role in ["definition", "theorem"] {
        for field in ["original", "preprocessing", "tokens", "ast"] {
            assert_eq!(old_syntax[role][field], new_syntax[role][field]);
        }
    }
    let check = check_imported_source_sequent(&after).unwrap();
    let path = &check.source().source_context().unwrap().normalized_path;
    let [prior, fresh] = [old_syntax, new_syntax].map(|syntax| {
        let raw = syntax["theorem"]["cache_keys"].clone();
        let bytes = serde_json::from_value::<Vec<u8>>(raw).unwrap();
        let keys = FrontendCacheKeys::from_canonical_bytes(&bytes, path).unwrap();
        assert_eq!(
            keys.tokens.active_lexical_environment,
            keys.active_lexical_environment.fingerprint
        );
        keys
    });
    assert_eq!(prior.source, fresh.source);
    assert_ne!(
        prior.tokens.active_lexical_environment,
        fresh.tokens.active_lexical_environment
    );
    mixed["syntax"]["theorem"]["cache_keys"] = old_syntax["theorem"]["cache_keys"].clone();
    let stale = serde_json::to_vec(&mixed).unwrap();
    assert_eq!(
        new_request
            .validity_receipt(&publish_policy(), &stale, TRANSITIVE_LRAT, None)
            .unwrap_err(),
        "source-sequent.export.inventory_mismatch"
    );
    assert_eq!(
        new_request
            .validity_receipt(
                &publish_policy(),
                &new_bytes,
                TRANSITIVE_LRAT,
                Some(&receipt)
            )
            .unwrap_err(),
        "source-sequent.export.validity_mismatch"
    );
    let (current, _, problem) = verify_import(&after, &updated, TRANSITIVE_LRAT);
    assert_ne!(
        current.record().policy_fingerprint,
        saved.record().policy_fingerprint
    );
    assert_eq!(original.clauses(), problem.clauses());
    assert_ne!(original.target_vc(), problem.target_vc());
    assert_eq!(current.validate_stored(saved.record()).unwrap_err(), STALE);
    let (_, vcs) = mizar_vc::generator::generate_source_sequent(&check, snapshot()).unwrap();
    assert_eq!(
        mizar_kernel::sat_encoding::EncodedSatProblem::from_source_sequent(
            &check,
            &vcs.debug_text(),
            &candidate
        )
        .unwrap_err(),
        "source-sequent.kernel.invalid_instance"
    );
}

#[test]
fn strict_import_rejects_unavailable_and_uncited_contracts() {
    let w = Workspace::new();
    let (producer, export) = w.published();
    w.write("v1/src/secrets.miz", "private theorem Secret: thesis;");
    for (client, expected) in [
        (
            TRANSITIVITY.replace(" by SubsetDef", ""),
            "subset.import.missing_citation",
        ),
        (
            TRANSITIVITY.replace("SubsetDef", "Unknown"),
            "name.unresolved: Unknown",
        ),
        (
            format!(
                "import old.secrets; {}",
                TRANSITIVITY.replace("SubsetDef", "Secret")
            ),
            "name.private: Secret",
        ),
        (
            format!("import modern.subset as B; {TRANSITIVITY}"),
            "name.ambiguous: c=",
        ),
    ] {
        let graph = w.reload(&client, &producer, &export).unwrap();
        assert_eq!(
            evaluate_imported_source_sequent(
                &graph,
                &export,
                snapshot(),
                &publish_policy(),
                |_| panic!("unexpected SAT production")
            )
            .unwrap_err(),
            expected
        );
    }
    w.write("app/src/peer.miz", "import .client;");
    assert_eq!(
        w.reload(&format!("import .peer; {TRANSITIVITY}"), &producer, &export)
            .unwrap_err(),
        "graph.cycle"
    );
}

#[test]
fn strict_import_reconstructs_the_exact_export_before_search() {
    let w = Workspace::new();
    let (producer, export) = w.published();
    let resolver = w.reload(TRANSITIVITY, &producer, &export).unwrap();
    let mut summary = resolver.imports().summaries()[0].clone();
    summary.exported_symbols[0]
        .rendered_signature
        .push_str(" stale");
    summary.refresh_interface_hash().unwrap();
    let altered = module_summary_json(&summary).unwrap();
    for (field, replacement) in [
        (
            "schema",
            CanonicalJson::string("mizar-proof/predicate-contract/v2"),
        ),
        (
            "definition",
            CanonicalJson::string(SUBSET.replace("x in Y", "x in X")),
        ),
        (
            "tg_digest",
            CanonicalJson::string(hash_text("another core").to_lower_hex()),
        ),
        ("summary", altered.clone()),
    ] {
        let CanonicalJson::Object(mut fields) = export.clone() else {
            unreachable!()
        };
        fields.insert(field.into(), replacement);
        let changed = CanonicalJson::Object(fields);
        assert_eq!(
            w.projection(TRANSITIVITY, &changed).export().unwrap_err(),
            "source-sequent.export.contract_mismatch"
        );
        assert_eq!(
            evaluate_imported_source_sequent(
                &resolver,
                &changed,
                snapshot(),
                &publish_policy(),
                |_| panic!("unexpected SAT production")
            )
            .unwrap_err(),
            "source-sequent.export.contract_mismatch"
        );
    }
    let summaries = BTreeMap::from([(producer.clone(), altered)]);
    assert_eq!(
        w.load(TRANSITIVITY, &summaries).unwrap_err(),
        "summary.interface-mismatch"
    );
    w.write("v1/src/subset.miz", &format!("\n{SUBSET}"));
    assert_eq!(
        w.reload(TRANSITIVITY, &producer, &export).unwrap_err(),
        "summary.stale-source"
    );
}

#[test]
fn strict_import_does_not_observe_an_interrupted_replacement() {
    let w = Workspace::new();
    let (producer, export) = w.published();
    let path = PublishedArtifactPath::new("subset.contract").unwrap();
    let changed = SUBSET.replace("x in Y", "x in X");
    w.write("v1/src/subset.miz", &changed);
    let module = w.load_entry(&producer, &changed, &BTreeMap::new()).unwrap();
    assert_eq!(
        publish_predicate_contract(&module, &w.root, &path).unwrap_err(),
        "subset.source.unsupported_or_inconsistent"
    );
    w.write(".mizar-artifact-tmp-partial-subset.contract", "incomplete");
    let read = read_published_artifact(&w.root, &path, Default::default())
        .unwrap()
        .value;
    assert_eq!(read, export);
    assert_eq!(
        w.reload(TRANSITIVITY, &producer, &read).unwrap_err(),
        "summary.stale-source"
    );
    w.write("v1/src/subset.miz", SUBSET);
    let restored = w.reload(TRANSITIVITY, &producer, &read).unwrap();
    let claim = verify_import(&restored, &read, TRANSITIVE_LRAT).0;
    assert_eq!(claim.record().decisions[0].disposition, "independent");
}

// EN 3.3, 18.12. Erasing the tag keeps its formation obligation.
const ALIASES: &str = include_str!("../../../tests/fixtures/m-alias/types.miz");
const ALIAS_CLIENT: &str = include_str!("../../../tests/fixtures/m-alias/client.miz");

#[test]
fn transparent_alias_matches_its_expansion_on_import() {
    let w = Workspace::new();
    w.write("v1/src/types.miz", ALIASES);
    w.write("app/src/client.miz", ALIAS_CLIENT);
    let cold = w.load(ALIAS_CLIENT, &BTreeMap::new()).unwrap();
    let checked = check_module_references(&cold).unwrap();
    let [producer] = cold.imports().summaries() else {
        panic!("one imported module")
    };
    let [alias] = producer.exported_symbols.as_slice() else {
        panic!("one public alias")
    };
    assert_eq!(alias.declaration_kind, "type-alias");
    assert_eq!(alias.rendered_signature, "type [type,$0] = $0");
    assert_eq!(alias.proof_status, None);
    let warm = w.load(ALIAS_CLIENT, &saved_summaries(&cold)).unwrap();
    assert_eq!(check_module_references(&warm).unwrap(), checked);
    assert_eq!(checked.iter().count(), 2);
    assert!(checked.iter().all(|(_, occurrence)| matches!(
        occurrence.resolution(), NameResolution::ResolvedBuiltin(id)
        if id.builtin() == &BuiltinId::language_core("in").unwrap()
    )));
}

fn check_alias(w: &Workspace, producer: &str, client: &str) -> Result<usize, String> {
    w.write("v1/src/types.miz", producer);
    w.write("app/src/client.miz", client);
    let graph = w
        .load(client, &BTreeMap::new())
        .expect("clean intake, parser and import graph");
    check_module_references(&graph).map(|references| references.iter().count())
}

#[test]
fn transparent_alias_respects_reserves_in_source_order() {
    let w = Workspace::new();
    let check =
        |items: &str| check_alias(&w, "type Bag = set;", &format!("import old.types; {items}"));
    let reserve = "reserve Bag for set;";
    let other = "theorem Other: for Bag being set holds Bag in Bag; reserve x for object;";
    let site = "theorem Use: for x being Bag holds x in x;";
    assert_eq!(check(&format!("{other} {site} {reserve}")), Ok(2));
    assert_eq!(
        check(&format!("{reserve} {other} {site}")).unwrap_err(),
        "checker.alias.role"
    );
}

#[test]
fn transparent_alias_checks_roles_and_erased_actuals() {
    let w = Workspace::new();
    let client = |ty: &str| ALIAS_CLIENT.replace("lib.Tagged[set,x]", ty);
    assert_eq!(check_alias(&w, ALIASES, ALIAS_CLIENT), Ok(2));
    let shadow = ALIAS_CLIENT.replace("for a being", "for Tagged being object for a being");
    assert_eq!(check_alias(&w, ALIASES, &shadow), Ok(2));
    assert_eq!(
        check_alias(&w, ALIASES, &shadow.replace("lib.Tagged", "Tagged")).unwrap_err(),
        "checker.alias.role"
    );
    let inner = ALIAS_CLIENT.replace("theorem Compare:", "definition let x be type; type Local = object; let X, Y be set; pred SubsetDef: X c= Y means") + "end;";
    assert_eq!(check_alias(&w, ALIASES, &inner), Ok(2));
    let masked = inner.replace("let x be type", "let lib be type");
    assert_eq!(
        check_alias(&w, ALIASES, &masked).unwrap_err(),
        "checker.alias.uninstantiated"
    );
    let sibling = ALIAS_CLIENT.replace(
        "theorem",
        "definition let lib be type; type Local = object; end; theorem",
    );
    assert_eq!(check_alias(&w, ALIASES, &sibling), Ok(2));
    let open = inner.replace("for x being set", "for y being set");
    assert_eq!(
        check_alias(&w, ALIASES, &open).unwrap_err(),
        "checker.alias.uninstantiated"
    );
    let hidden = ALIAS_CLIENT.replace("for a being", "for lib being object for a being");
    assert_eq!(
        check_alias(&w, ALIASES, &hidden).unwrap_err(),
        "checker.alias.hidden-qualifier"
    );
    for radix in ["set", "object"] {
        let actual =
            client("lib.Tagged[S,x]").replace("theorem", &format!("type S = {radix}; theorem"));
        let direct = client(&format!("lib.Tagged[{radix},x]"));
        assert_eq!(
            check_alias(&w, ALIASES, &actual),
            check_alias(&w, ALIASES, &direct)
        );
    }
    assert_eq!(
        check_alias(&w, ALIASES, &client("lib.Tagged[lib.Tagged[set,x],x]")),
        Ok(2)
    );
    let unused = client("lib.Tagged[set]").replace("x in a", "x in b");
    assert_eq!(
        check_alias(&w, ALIASES, &unused).unwrap_err(),
        "checker.alias.arity"
    );
    for (application, reason) in [
        ("lib.Tagged", "checker.alias.arity"),
        ("lib.Tagged[set]", "checker.alias.arity"),
        ("lib.Tagged[set,x,x]", "checker.alias.arity"),
        ("lib.Tagged[x,set]", "checker.alias.role"),
        ("lib.Tagged[set,set]", "checker.alias.role"),
        ("lib.Tagged[set,missing]", "checker.alias.value"),
        ("lib.Tagged[object,x]", "checker.operand-type"),
    ] {
        assert_eq!(
            check_alias(&w, ALIASES, &client(application)).unwrap_err(),
            reason,
            "{application}"
        );
    }
    let widened = client("lib.Tagged[object,x]").replace("x in a", "a in b");
    assert_eq!(check_alias(&w, ALIASES, &widened), Ok(2));
    let narrowed = ALIAS_CLIENT.replace("x being set", "x being object");
    assert_eq!(
        check_alias(&w, ALIASES, &narrowed).unwrap_err(),
        "checker.alias.domain"
    );
    assert_eq!(
        check_alias(&w, ALIASES, &narrowed.replace("lib.Tagged[set,x]", "set")),
        Ok(2)
    );
}

#[test]
fn transparent_alias_binds_lexically_and_rejects_escaping_dependencies() {
    let w = Workspace::new();
    let header = "definition let A be type; let B be type; let y be A;";
    let client = ALIAS_CLIENT
        .replace("lib.Tagged[set,x]", "lib.Pick[set,object,x]")
        .replace("theorem", "type Saved = object; theorem");
    for body in [
        "type Saved = A; public type Pick[A,B,y] = Saved;",
        "type First[A,B] = A; public type Pick[A,B,y] = First[A,B];",
        "type Id[A] = A; public type Pick[A,B,y] = Id[Id[A]];",
        "type Second[A,B] = B; public type Pick[A,B,y] = Second[B,A];",
    ] {
        let producer = format!("{header} {body} end;");
        assert_eq!(check_alias(&w, &producer, &client), Ok(2), "{producer}");
        assert_eq!(
            check_alias(
                &w,
                &producer,
                &client.replace("[set,object,x]", "[object,set,x]")
            )
            .unwrap_err(),
            "checker.operand-type"
        );
    }
    for (body, reason) in [
        ("public type Pick[B] = A;", "checker.alias.capture"),
        (
            "type Saved = A; public type Pick[B] = Saved;",
            "checker.alias.capture",
        ),
        ("public type Pick[y] = set;", "checker.alias.capture"),
        ("public type Pick[A,y] = y;", "checker.alias.role"),
        ("public type Pick[A,A] = A;", "checker.alias.duplicate"),
        ("public type Pick[C] = set;", "checker.alias.formals"),
        (
            "type Erase[A,y] = set; public type Pick[A] = Erase[A,y];",
            "checker.alias.capture",
        ),
    ] {
        let producer = format!("{header} {body} end;");
        assert_eq!(
            check_alias(&w, &producer, &client).unwrap_err(),
            reason,
            "{body}"
        );
    }
}

#[test]
fn transparent_alias_cycles_visibility_and_source_order() {
    let w = Workspace::new();
    let client = ALIAS_CLIENT.replace("lib.Tagged[set,x]", "lib.Exposed");
    let local_use =
        "definition type S = set; let X, Y be S; pred SubsetDef: X c= Y means X = Y; end;";
    let use_site = CLIENT.replace("old.subset", "old.types");
    assert_eq!(check_alias(&w, local_use, &use_site), Ok(2));
    assert_eq!(
        check_alias(
            &w,
            &local_use.replace("S = set", "S = object"),
            &use_site.replace("X being set", "X being object")
        ),
        Ok(2)
    );
    assert_eq!(
        check_alias(
            &w,
            local_use,
            &use_site.replace("X being set", "X being object")
        )
        .unwrap_err(),
        "checker.operand-type"
    );
    let outer = local_use.replace("definition type S = set;", "type S = set; definition");
    assert_eq!(check_alias(&w, &outer, &use_site), Ok(2));
    let closed = outer.replace(
        "definition",
        "definition let T be type; type Local = object;",
    );
    assert_eq!(check_alias(&w, &closed, &use_site), Ok(2));
    let shadow = closed.replace("let T be type", "let S be type");
    assert_eq!(
        check_alias(&w, &shadow, &use_site).unwrap_err(),
        "checker.alias.uninstantiated"
    );
    let escaped = format!("{local_use} theorem Leak: for z being S holds z in z;");
    w.write("app/src/client.miz", &escaped);
    let graph = w.load(&escaped, &BTreeMap::new()).unwrap();
    assert_eq!(
        check_module_references(&graph).unwrap_err(),
        "checker.alias.unresolved"
    );
    let valid = "private type Hidden = set; type Exposed = Hidden;";
    assert_eq!(check_alias(&w, valid, &client), Ok(2));
    assert_eq!(
        check_alias(&w, valid, &client.replace("lib.Exposed", "lib.Hidden")).unwrap_err(),
        "checker.alias.unresolved"
    );
    let local = "definition let T be type; type Hidden = set; public type Exposed = Hidden; end;";
    assert_eq!(check_alias(&w, local, &client), Ok(2));
    assert_eq!(
        check_alias(&w, local, &client.replace("lib.Exposed", "lib.Hidden")).unwrap_err(),
        "checker.alias.unresolved"
    );
    for (producer, reason) in [
        ("type Exposed = Exposed;", "checker.alias.cycle"),
        (
            "type Exposed = Other; type Other = Exposed;",
            "checker.alias.cycle",
        ),
        (
            "type Exposed = Other; type Other = set;",
            "checker.alias.forward",
        ),
        ("type Exposed = Absent;", "checker.alias.unresolved"),
        (
            "type Exposed = set; type Exposed = object;",
            "checker.alias.duplicate",
        ),
    ] {
        assert_eq!(
            check_alias(&w, producer, &client).unwrap_err(),
            reason,
            "{producer}"
        );
    }
}

#[test]
fn transparent_alias_interfaces_are_versioned_and_reproduced() {
    let w = Workspace::new();
    let original = "type First = set; type Other = object;";
    let client = ALIAS_CLIENT.replace("lib.Tagged[set,x]", "lib.First");
    w.write("v2/src/types.miz", "type First = object;");
    assert_eq!(check_alias(&w, original, &client), Ok(2));
    let cold = w.load(&client, &BTreeMap::new()).unwrap();
    let saved = saved_summaries(&cold);
    let warm = w.load(&client, &saved).unwrap();
    assert_eq!(saved, saved_summaries(&warm));
    assert_eq!(
        check_module_references(&cold).unwrap(),
        check_module_references(&warm).unwrap()
    );
    let mut altered = cold.imports().summaries()[0].clone();
    let hash = altered.interface_hash;
    altered.exported_symbols[0].rendered_signature = "type [] = object".into();
    altered.refresh_interface_hash().unwrap();
    assert_ne!(altered.interface_hash, hash);
    let forged = BTreeMap::from([(
        saved.keys().next().unwrap().clone(),
        module_summary_json(&altered).unwrap(),
    )]);
    assert_eq!(
        w.load(&client, &forged).unwrap_err(),
        "summary.interface-mismatch"
    );
    w.write(
        "v1/src/types.miz",
        "type First = object; type Other = object;",
    );
    assert_eq!(w.load(&client, &saved).unwrap_err(), "summary.stale-source");
    let edited = w.load(&client, &BTreeMap::new()).unwrap();
    assert_eq!(
        check_module_references(&edited).unwrap_err(),
        "checker.operand-type"
    );
    let reordered = "type Other = object;\n type First  =  set;";
    assert_eq!(check_alias(&w, reordered, &client), Ok(2));
    assert_eq!(
        w.load(&client, &BTreeMap::new())
            .unwrap()
            .imports()
            .summaries()[0]
            .interface_hash,
        hash
    );
    assert_eq!(
        check_alias(&w, original, &client.replace("lib", "renamed")),
        Ok(2)
    );
    for imports in [
        "import modern.types as alt; import old.types as lib;",
        "import old.types as lib; import modern.types as alt;",
    ] {
        let pair = client.replace("import old.types as lib;", imports);
        assert_eq!(check_alias(&w, original, &pair), Ok(2));
        assert_eq!(
            check_alias(&w, original, &pair.replace("lib.First", "alt.First")).unwrap_err(),
            "checker.operand-type"
        );
        assert_eq!(
            check_alias(&w, original, &pair.replace("lib.First", "First")).unwrap_err(),
            "checker.alias.ambiguous"
        );
    }
}

const REGISTRATION_RULES: &str = "definition let x be set;
        attr Warm: x is warm means x = x;
        attr Lit: x is lit means x = x; end;
    registration cluster Rule: warm -> lit for set; coherence by Lit; end;";

// §17.8.4. A visible registration header cannot stand in for its proof.
#[test]
fn registration_import_preserves_identity_without_activating_a_header() {
    let w = Workspace::new();
    let client = "import old.rules;
        theorem Use: for x being warm set holds x qua lit set = x;";
    w.write("v1/src/rules.miz", REGISTRATION_RULES);
    w.write("app/src/client.miz", client);
    let cold = w.load(client, &BTreeMap::new()).unwrap();
    let saved = saved_summaries(&cold);
    let resolver = w.load(client, &saved).unwrap();
    let (id, _) = saved
        .iter()
        .find(|(id, _)| id.path().as_str() == "rules")
        .unwrap();
    let (source, symbols) = resolver.source(id).unwrap();
    let policy = VerifierPolicy::development();
    let proved = check_source_definitions(source, symbols, &policy).unwrap();
    let header = resolver
        .imports()
        .summaries()
        .iter()
        .flat_map(|s| &s.exported_symbols)
        .find(|row| row.declaration_kind == "registration")
        .unwrap();
    assert_eq!(header.origin_id, proved.last().unwrap().local().as_str());
    assert!(header.proof_status.is_none());
    let (source, symbols) = resolver.source(resolver.entry()).unwrap();
    assert!(symbols.registrations().is_empty());
    assert_eq!(
        check_source_definitions(source, symbols, &policy).unwrap_err(),
        "checker.definition.context"
    );
    w.write(
        "v1/src/rules.miz",
        &REGISTRATION_RULES.replace("by Lit", "by Warm"),
    );
    assert_eq!(w.load(client, &saved).unwrap_err(), "summary.stale-source");
    let changed = w.load(client, &BTreeMap::new()).unwrap();
    let (source, symbols) = changed.source(id).unwrap();
    assert_eq!(
        check_source_definitions(source, symbols, &policy).unwrap_err(),
        "kernel.theorem.unproved"
    );
}

#[test]
fn registration_paths_preserve_the_proved_versioned_origin() {
    let w = Workspace::new();
    w.write("v1/src/rules.miz", REGISTRATION_RULES);
    w.write("v2/src/rules.miz", REGISTRATION_RULES);
    w.write("app/src/forward.miz", "import old.rules as R; export R;");
    w.write(
        "app/src/facade.miz",
        "import .forward; import old.rules as R; import modern.rules as Other;
         export forward, R;
         definition private cluster Secret: warm -> lit for set; coherence by Lit; end;",
    );
    let client = "import old.rules as A; import .facade as F; import modern.rules as B;";
    w.write("app/src/client.miz", client);
    let cold = w.load(client, &BTreeMap::new()).unwrap();
    let warm = w.load(client, &saved_summaries(&cold)).unwrap();
    let check = |resolver: &ModuleResolver| {
        let imports = resolver.imports();
        let [a, f, b] = imports.resolution().resolved() else {
            panic!("expected both versions and the facade")
        };
        let prove = |id| {
            let (source, symbols) = resolver.source(id).unwrap();
            check_source_definitions(source, symbols, &VerifierPolicy::development())
                .unwrap()
                .pop()
                .unwrap()
        };
        let old = prove(a.target());
        let modern = prove(b.target());
        assert_ne!(old.module().package(), modern.module().package());
        assert_eq!(old.local(), modern.local());
        let (_, facade) = resolver.source(f.target()).unwrap();
        assert_eq!(facade.registrations().iter().count(), 1);

        // Both arms of F forward A. F's ordinary dependency B and private rule stay hidden.
        let mut paths = Vec::new();
        for (_, module, row, path) in imports.visible_symbols().unwrap() {
            if row.declaration_kind != "registration" {
                continue;
            }
            let (origin, version) = if path[0] == "B" {
                (&modern, "2.0.0")
            } else {
                (&old, "1.0.0")
            };
            assert_eq!(module.package_version.as_deref(), Some(version));
            assert_eq!(module.package_id, origin.module().package().as_str());
            assert_eq!(module.module_path, origin.module().path().as_str());
            assert_eq!(row.origin_id, origin.local().as_str());
            assert!(row.proof_status.is_none());
            paths.push(path.join("."));
        }
        paths.sort();
        assert_eq!(paths, ["A.Rule", "B.Rule", "F.Rule"]);
        (old, modern)
    };
    assert_eq!(check(&cold), check(&warm));
}

#[test]
fn forwarded_registration_requires_current_visibility_proof_and_policy() {
    let w = Workspace::new();
    let facade = "import old.rules; export rules;";
    // Keep the client parseable when the facade stops exporting the attribute notation.
    let client = "import .facade;";
    w.write("v1/src/rules.miz", REGISTRATION_RULES);
    // Currentness checks each package's enclosing workspace, including the sibling producer.
    assert!(
        Command::new(env!("CARGO"))
            .current_dir(w.root.join("v1"))
            .args(["generate-lockfile", "--offline"])
            .status()
            .unwrap()
            .success()
    );
    w.write("app/src/facade.miz", facade);
    w.write("app/src/client.miz", client);
    let resolver = w.load(client, &BTreeMap::new()).unwrap();
    let saved = saved_summaries(&resolver);
    let id = saved
        .keys()
        .find(|id| id.path().as_str() == "rules")
        .unwrap();
    let visible = |graph: &ModuleResolver| {
        graph
            .imports()
            .visible_symbols()
            .unwrap()
            .into_iter()
            .filter(|(_, _, row, _)| row.declaration_kind == "registration")
            .map(|(_, _, row, _)| {
                assert!(row.proof_status.is_none());
                (row.origin_id.clone(), row.interface_fingerprint)
            })
            .collect::<Vec<_>>()
    };
    let headers = visible(&resolver);
    assert_eq!(headers.len(), 1);
    let policy = VerifierPolicy::development();
    let (source, symbols) = resolver.source(id).unwrap();
    let proved = check_source_definitions(source, symbols, &policy).unwrap();
    assert_eq!(headers[0].0, proved.last().unwrap().local().as_str());
    let incompatible = policy.clone().with_checker_schema_version(2);
    assert_eq!(
        check_source_definitions(source, symbols, &incompatible).unwrap_err(),
        "proof.definition.policy"
    );
    let (source, symbols) = resolver.source(resolver.entry()).unwrap();
    assert!(symbols.registrations().is_empty());
    assert_eq!(
        check_source_definitions(source, symbols, &policy).unwrap_err(),
        "checker.definition.context"
    );

    let current = Some(resolver.summary().interface_hash);
    assert_eq!(resolver.current_interface(snapshot()), current);
    w.write("app/src/facade.miz", "import old.rules;");
    assert_eq!(resolver.current_interface(snapshot()), None);
    assert_eq!(w.load(client, &saved).unwrap_err(), "summary.stale-source");
    let hidden = w.load(client, &BTreeMap::new()).unwrap();
    assert!(hidden.source(id).is_some());
    assert!(visible(&hidden).is_empty());

    // A proof-only edit leaves the public interface unchanged.
    w.write("app/src/facade.miz", facade);
    assert_eq!(resolver.current_interface(snapshot()), current);
    w.write(
        "v1/src/rules.miz",
        &REGISTRATION_RULES.replace("by Lit", "by Warm"),
    );
    assert_eq!(resolver.current_interface(snapshot()), None);
    assert_eq!(w.load(client, &saved).unwrap_err(), "summary.stale-source");
    let changed = w.load(client, &BTreeMap::new()).unwrap();
    assert_eq!(changed.current_interface(snapshot()), current);
    assert_eq!(visible(&changed), headers);
    let (source, symbols) = changed.source(id).unwrap();
    assert_eq!(
        check_source_definitions(source, symbols, &policy).unwrap_err(),
        "kernel.theorem.unproved"
    );
}

fn registration_workspace() -> Workspace {
    let w = Workspace::new();
    for version in ["v1", "v2"] {
        w.write(&format!("{version}/src/rules.miz"), REGISTRATION_RULES);
        assert!(
            Command::new(env!("CARGO"))
                .current_dir(w.root.join(version))
                .args(["generate-lockfile", "--offline"])
                .status()
                .unwrap()
                .success()
        );
    }
    w
}

#[test]
fn imported_registration_uses_one_visible_origin() {
    let w = registration_workspace();
    let policy = VerifierPolicy::development();
    let check = |client: &str| {
        w.write("app/src/client.miz", client);
        let graph = w.load(client, &BTreeMap::new()).unwrap();
        check_imported_registration_views(&graph, snapshot(), &policy)
    };
    let view = "theorem Use: for x being warm set holds x qua lit set = x;";
    let direct = check(&format!("import old.rules; {view}")).unwrap();
    assert_eq!(direct.len(), 1);
    w.write("app/src/forward.miz", "import old.rules as R; export R;");
    w.write(
        "app/src/facade.miz",
        "import .forward; import old.rules as R; export forward, R;",
    );
    for imports in [
        "import old.rules as A; import .facade as F;",
        "import .facade as F; import old.rules as A;",
        "import .facade as F;",
    ] {
        assert_eq!(check(&format!("{imports} {view}")).unwrap(), direct);
    }
    w.write(
        "app/src/facade.miz",
        "import .forward; import old.rules as R;",
    );
    assert!(
        check("import .facade; theorem Empty: for x being set holds x = x;")
            .unwrap()
            .is_empty()
    );

    let mixed = "import old.rules as A; import modern.rules as B;
        theorem Use: for x being A.warm set holds x qua B.lit set = x;";
    let both = check(&mixed.replace("B.lit", "A.lit")).unwrap();
    assert_eq!(both.len(), 2);
    assert_eq!(check(&mixed.replace("A.warm", "B.warm")).unwrap(), both);
    assert_eq!(
        check(&mixed.replace("A.warm", "warm")).unwrap_err(),
        "checker.definition.ambiguous"
    );
    assert_ne!(both[0].module(), both[1].module());
    assert_eq!(both[0].local(), both[1].local());
    assert_eq!(
        check(mixed).unwrap_err(),
        "checker.registration.unsupported_view"
    );

    w.write(
        "v1/src/rules.miz",
        &format!(
            "{} {view}",
            REGISTRATION_RULES.replace("registration cluster", "definition private cluster")
        ),
    );
    assert_eq!(
        check(&format!("import old.rules; {view}")).unwrap_err(),
        "checker.registration.unsupported_view"
    );
}

#[test]
fn imported_registration_rechecks_each_locked_source_and_policy() {
    let w = registration_workspace();
    let policy = VerifierPolicy::development();
    let client = "import .facade; theorem Use: for x being warm set holds x qua lit set = x;";
    w.write("app/src/facade.miz", "import old.rules; export rules;");
    w.write("app/src/client.miz", client);
    let cold = w.load(client, &BTreeMap::new()).unwrap();
    let saved = saved_summaries(&cold);
    let reloaded = w.load(client, &saved).unwrap();
    let check = |graph| check_imported_registration_views(graph, snapshot(), &policy);
    let original = check(&cold).unwrap();
    assert_eq!(original.len(), 1);
    assert_eq!(check(&reloaded).unwrap(), original);
    assert_eq!(
        check_imported_registration_views(
            &reloaded,
            snapshot(),
            &policy.clone().with_checker_schema_version(2)
        )
        .unwrap_err(),
        "proof.definition.policy"
    );
    let changed = REGISTRATION_RULES.replace("by Lit", "by Warm");
    w.write("v1/src/rules.miz", &changed);
    assert_eq!(check(&cold).unwrap_err(), "proof.registration.stale");
    assert_eq!(w.load(client, &saved).unwrap_err(), "summary.stale-source");
    let fresh = w.load(client, &BTreeMap::new()).unwrap();
    assert_eq!(
        cold.summary().interface_hash,
        fresh.summary().interface_hash
    );
    assert_eq!(check(&fresh).unwrap_err(), "kernel.theorem.unproved");

    w.write("v1/src/rules.miz", REGISTRATION_RULES);
    let during = ModuleResolver::load_with_frontends(
        &WorkspaceRoot::new(w.root.join("app").to_str().unwrap()),
        &w.entry,
        hash_text(client),
        snapshot(),
        &InMemorySessionIdAllocator::new(),
        &saved,
        |id, _, _| {
            if id == &w.entry {
                w.write("app/src/facade.miz", "import old.rules;");
            }
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(check(&during).unwrap_err(), "proof.registration.stale");
    w.write("app/src/facade.miz", "import old.rules; export rules;");
    assert_eq!(check(&cold).unwrap(), original);
    w.write("app/Cargo.lock", "");
    assert_eq!(check(&cold).unwrap_err(), "proof.registration.stale");
}

#[test]
fn imported_registration_replays_the_selected_instance_and_prefix() {
    let w = registration_workspace();
    let rules = "definition let p be set;
        mode FamilyDef: Family of p is set;
        mode OtherDef: Other of p is set; end;
        definition let p,x be set;
        attr Marked: x is p-marked means x = x;
        attr Lit: x is p-lit means x = x; end;
        definition let x be set; attr Warm: x is warm means x = x; end;
        definition let x,y be set; func Pick: pick(x,y) -> set equals x; end;
        registration let p be set;
        cluster Rule: warm -> p-lit for Family of p; coherence by Lit; end;
        registration let p,q be set;
        cluster Func: pick(q,p) -> q-lit for p-marked set; coherence by Lit; end;";
    w.write("v1/src/rules.miz", rules);
    let check = |body: &str| {
        let client = format!("import old.rules; {body}");
        w.write("app/src/client.miz", &client);
        let graph = w.load(&client, &BTreeMap::new()).unwrap();
        check_imported_registration_views(&graph, snapshot(), &VerifierPolicy::development())
    };
    let mode = "theorem Use: for a,b being set holds for x being warm Family of a holds x qua a-lit set = x;";
    assert_eq!(check(mode).unwrap().len(), 2);
    for bad in [
        mode.replace("warm", "non warm"),
        mode.replace("Family", "Other"),
        mode.replace("of a", "of b"),
        mode.replace("a-lit", "b-lit"),
    ] {
        assert_eq!(
            check(&bad).unwrap_err(),
            "checker.registration.unsupported_view",
            "{bad}"
        );
    }
    let local = "registration let p,q be set;
        cluster Seed: pick(q,p) -> p-marked for set; coherence by Marked; end;";
    let use_site = "theorem Use: for a,b being set holds pick(b,a) qua b-lit set = pick(b,a);";
    let good = format!("{local} {use_site}");
    assert_eq!(check(&good).unwrap().len(), 2);
    assert_eq!(
        check(&good.replace("by Marked", "by Lit")).unwrap_err(),
        "kernel.theorem.unproved"
    );
    // A valid static view supplies no equality about a different term.
    assert_eq!(
        check(&good.replace("= pick(b,a);", "= pick(a,b);")).unwrap_err(),
        "kernel.theorem.unproved"
    );
    for bad in [
        use_site.to_owned(),
        format!("{use_site} {local}"),
        good.replace("p-marked", "q-marked"),
        good.replace("pick(b,a)", "pick(a,b)"),
        good.replace("b-lit", "non b-lit"),
    ] {
        assert_eq!(
            check(&bad).unwrap_err(),
            "checker.registration.unsupported_view",
            "{bad}"
        );
    }
}

#[test]
fn dependent_registration_separates_entry_replay_from_imported_admission() {
    let w = registration_workspace();
    let policy = VerifierPolicy::development();
    let check =
        |graph: &ModuleResolver| check_imported_registration_views(graph, snapshot(), &policy);
    let producer = ModuleId::new(w.entry.package().clone(), ModulePath::new("producer"));
    let body = "import old.rules;
        definition let x be set; attr Bright: x is bright means x = x; end;
        registration cluster Next: lit -> bright for set; coherence by Bright; end;
        theorem Use: for x being warm set holds x qua bright set = x;";
    let load = |text: &str| {
        w.write("app/src/producer.miz", text);
        w.load_entry(&producer, text, &BTreeMap::new()).unwrap()
    };
    assert_eq!(
        check(&load(&body.replace("being warm", "being non warm"))).unwrap_err(),
        "checker.registration.unsupported_view"
    );
    assert_eq!(
        check(&load(&body.replace("by Bright", "by Lit"))).unwrap_err(),
        "kernel.theorem.unproved"
    );
    let entry = load(body);
    let rules = entry.imports().resolution().resolved()[0].target();
    let registration = |id: &ModuleId| {
        let (_, env) = entry.source(id).unwrap();
        let mut rows = env.registrations().iter();
        let symbol = rows.next().unwrap().symbol().unwrap();
        assert!(rows.next().is_none());
        symbol
    };
    let rule = registration(rules);
    let next = registration(&producer);
    assert_eq!(check(&entry).unwrap(), std::slice::from_ref(rule));

    // An ordinary import retains the dependency without re-exporting its rule.
    for (client, expected) in [
        ("import .producer;", vec![next]),
        (
            "import .producer; import old.rules;
             theorem Client: for x being warm set holds x qua bright set = x;",
            vec![next, rule],
        ),
        (
            "import old.rules as R; import .producer as P;
             theorem Client: for y being R.warm set holds y qua P.bright set = y;",
            vec![next, rule],
        ),
    ] {
        w.write("app/src/client.miz", client);
        let cold = w.load(client, &BTreeMap::new()).unwrap();
        let saved = saved_summaries(&cold);
        assert!(saved.contains_key(rules));
        let reloaded = w.load(client, &saved).unwrap();
        for graph in [&cold, &reloaded] {
            let mut visible = Vec::new();
            for (binding, owner, row, _) in graph.imports().visible_symbols().unwrap() {
                if row.declaration_kind == "registration" {
                    let symbol = registration(binding.target());
                    assert_eq!(owner.package_id, symbol.module().package().as_str());
                    assert_eq!(owner.module_path, symbol.module().path().as_str());
                    assert_eq!(row.origin_id, symbol.local().as_str());
                    assert!(row.proof_status.is_none());
                    visible.push(symbol);
                }
            }
            assert_eq!(visible.len(), expected.len());
            assert!(expected.iter().all(|symbol| visible.contains(symbol)));
            let admitted = check(graph).unwrap();
            assert_eq!(admitted.len(), expected.len());
            assert!(expected.iter().all(|symbol| admitted.contains(symbol)));
        }
        assert_eq!(
            check_imported_registration_views(
                &reloaded,
                snapshot(),
                &policy.clone().with_checker_schema_version(2)
            )
            .unwrap_err(),
            "proof.definition.policy"
        );
        w.write(
            "v1/src/rules.miz",
            &REGISTRATION_RULES.replace("by Lit", "by Warm"),
        );
        assert_eq!(check(&reloaded).unwrap_err(), "proof.registration.stale");
        assert_eq!(w.load(client, &saved).unwrap_err(), "summary.stale-source");
        let fresh = w.load(client, &BTreeMap::new()).unwrap();
        assert_eq!(
            fresh.summary().interface_hash,
            cold.summary().interface_hash
        );
        assert_eq!(check(&fresh).unwrap_err(), "kernel.theorem.unproved");
        w.write("v1/src/rules.miz", REGISTRATION_RULES);
    }

    let mixed = "import modern.rules as M; import .producer;
        theorem Client: for x being M.warm set holds x qua bright set = x;";
    w.write("app/src/client.miz", mixed);
    assert_eq!(
        check(&w.load(mixed, &BTreeMap::new()).unwrap()).unwrap_err(),
        "checker.registration.unsupported_view"
    );
    let client = "import .producer;";
    w.write("app/src/client.miz", client);
    for (bad, reason) in [
        (
            body.replace("being warm", "being non warm"),
            "checker.registration.unsupported_view",
        ),
        (
            body.replace("by Bright", "by Lit"),
            "kernel.theorem.unproved",
        ),
    ] {
        w.write("app/src/producer.miz", &bad);
        assert_eq!(
            check(&w.load(client, &BTreeMap::new()).unwrap()).unwrap_err(),
            reason
        );
    }
}

// §§17.3.4, 17.8.4. A shared attribute identity does not import its evidence.
#[test]
fn dependent_registration_scopes_rules_and_witnesses_per_module() {
    let w = registration_workspace();
    let (attributes, rule) = REGISTRATION_RULES.split_once("registration").unwrap();
    w.write("app/src/attrs.miz", attributes);
    w.write(
        "app/src/support.miz",
        &format!(
            "import .attrs; registration{rule}
            registration cluster Exists: warm set; existence by Warm; end;
            registration let y be set; cluster Param: warm set; existence by Warm; end;"
        ),
    );
    let check = |client: &str| {
        w.write("app/src/client.miz", client);
        let graph = w.load(client, &BTreeMap::new()).unwrap();
        check_imported_registration_views(&graph, snapshot(), &VerifierPolicy::development())
    };
    let view = "theorem Use: for x being warm set holds x qua lit set = x;";
    let direct = check(&format!("import .attrs; import .support; {view}")).unwrap();
    assert_eq!(direct.len(), 3);
    let imports = "import .attrs; import .bridge;";
    let consumer = "import .support; import .producer;";
    for (item, reason) in [
        (view, "checker.registration.unsupported_view"),
        (
            "theorem Cite: for x being set holds x = x by Rule;",
            "checker.definition.citation",
        ),
        (
            "definition let x be warm set; func Id: echo(x) -> set equals x; end;",
            "kernel.definition.inhabitation",
        ),
        (
            "definition let x be set; func Id: echo(x) -> warm set equals x; end;",
            "kernel.definition.inhabitation",
        ),
        (
            "definition mode Hot: HotSet is warm set; end;",
            "kernel.mode.inhabitation",
        ),
    ] {
        // The bridge forces support into the checked prefix in both graphs.
        let client = format!("{imports} {item}");
        w.write(
            "app/src/producer.miz",
            &format!(
                "{imports}
            definition let x be set; attr Extra: x is extra means x = x; end; {item}"
            ),
        );
        for export in ["export support;", ""] {
            w.write(
                "app/src/bridge.miz",
                &format!(
                    "import .support; {export}
                definition let x be set; attr Marker: x is marked means x = x; end;"
                ),
            );
            for source in [client.as_str(), consumer] {
                let result = check(source);
                if export.is_empty() {
                    assert_eq!(result.unwrap_err(), reason, "{source}");
                } else {
                    assert_eq!(result.unwrap(), direct, "{source}");
                }
            }
        }
    }
}

// EN §§11.2–4, 12.3–6, 16.5. The client needs the predicate's original
// definition, including dependencies that it cannot cite itself.
#[test]
fn linked_definitions_keep_each_importers_scope() {
    use mizar_checker::source_sequent::check_imported_definitions;
    let w = Workspace::new();
    let leaf = "definition func Zero: origin -> set equals {}; end;
        definition let x be set; pred Base: base_test(x) means x in x; end;";
    let middle = "import .leaf as L;
        definition private func Secret: hidden -> set equals origin; end;
        definition let x be set; pred Guard: guarded(x) means base_test(x) & x = hidden; end;";
    let claim = "theorem Check: for x being set st not base_test(x) holds not guarded(x) by Guard;";
    w.write("app/src/leaf.miz", leaf);
    w.write("app/src/middle.miz", middle);
    let check = |graph: &ModuleResolver| {
        check_imported_registration_views(graph, snapshot(), &VerifierPolicy::release())
    };
    for imports in ["import .middle, .leaf;", "import .leaf, .middle;"] {
        let client = format!("{imports} {claim}");
        w.write("app/src/client.miz", &client);
        let cold = w.load(&client, &BTreeMap::new()).unwrap();
        let saved = saved_summaries(&cold);
        let warm = w.load(&client, &saved).unwrap();
        for graph in [&cold, &warm] {
            let sequence = check_imported_definitions(graph).unwrap();
            let [zero, base, helper, guard, theorem] = sequence.items() else {
                panic!("one slot per original")
            };
            assert_eq!(zero.symbol.module(), base.symbol.module());
            assert_eq!(base.symbol.module().path().as_str(), "leaf");
            assert_eq!(guard.symbol.module().path().as_str(), "middle");
            assert_eq!(guard.symbol.module(), helper.symbol.module());
            assert_eq!(theorem.citations, [3]);
            assert!(check(graph).unwrap().is_empty());
        }
        w.write("app/src/leaf.miz", &leaf.replace("x in x", "x = x"));
        assert_eq!(check(&warm).unwrap_err(), "proof.registration.stale");
        assert_eq!(w.load(&client, &saved).unwrap_err(), "summary.stale-source");
        w.write("app/src/leaf.miz", leaf);
    }
    let reject = |text: &str, reason: &str| {
        w.write("app/src/client.miz", text);
        let graph = w
            .load(text, &BTreeMap::new())
            .unwrap_or_else(|e| panic!("{text}: {e}"));
        assert_eq!(check(&graph).unwrap_err(), reason, "{text}");
    };
    let client = format!("import .leaf, .middle; {claim}");
    for bad in [
        client.replace("by Guard", "by Base"),
        client.replace("by Guard", ""),
        client.replace("not guarded", "guarded"),
    ] {
        reject(&bad, "kernel.theorem.unproved");
    }
    let isolated = "import .middle; theorem Check: {} = {} by Guard;";
    w.write("app/src/client.miz", isolated);
    assert!(
        check(&w.load(isolated, &BTreeMap::new()).unwrap())
            .unwrap()
            .is_empty()
    );
    w.write("app/src/leaf.miz", &format!("{leaf} {REGISTRATION_RULES}"));
    // A rule used only in the dependency graph is not visible to the client.
    assert!(
        check(&w.load(isolated, &BTreeMap::new()).unwrap())
            .unwrap()
            .is_empty()
    );
    w.write("app/src/leaf.miz", leaf);
    let hidden = "import .middle; theorem Check: {} = {} by Base;";
    reject(hidden, "checker.definition.citation");
    reject(
        &hidden.replace("Base", "Secret"),
        "checker.definition.citation",
    );
    w.write("app/src/facade.miz", "import .leaf; export leaf;");
    let forwarded = client.replace(".leaf", ".facade");
    w.write("app/src/client.miz", &forwarded);
    assert!(
        check(&w.load(&forwarded, &BTreeMap::new()).unwrap())
            .unwrap()
            .is_empty()
    );
    // An earlier sibling of middle is visible only in the client.
    w.write(
        "app/src/another.miz",
        "definition func Extra: extra -> set equals {}; end;",
    );
    w.write("app/src/middle.miz", &middle.replace("origin", "extra"));
    reject(
        &client.replace(".leaf,", ".another, .leaf,"),
        "checker.definition.unknown",
    );
    w.write(
        "app/src/middle.miz",
        &format!("{middle} theorem Bad: origin <> origin;"),
    );
    reject(&client, "kernel.theorem.unproved");
    w.write("app/src/middle.miz", middle);
    w.write(
        "app/src/another.miz",
        "definition let x be set; pred Guard: other(x) means x = x; end;",
    );
    reject(
        &client.replace(".leaf,", ".another, .leaf,"),
        "checker.definition.ambiguous",
    );
}

// EN §§5.5/8, 10.3/6/12. A constructor proves its own result guard
// only after checking every field, including unused fields.
#[test]
fn linked_definitions_preserve_structure_results() {
    use mizar_checker::source_sequent::{
        DefinitionExpr::{App, Constructor, It, True, Var},
        check_imported_definitions,
    };
    let w = Workspace::new();
    let records = "definition struct PairBox where field a -> set; field b -> set; end; end;
        definition struct Other where field a -> set; field b -> set; end; end;";
    let pack = "definition let x,y be set;
        func Pack: pack(x,y) -> PairBox equals PairBox(b: y, a: x); end;";
    let client = "import .records;
        definition func First: first -> PairBox equals PairBox(b: {}, a: {}); end;
        theorem Use: pack({},{}) = first implies first = pack({},{});";
    let other = "definition func Second: second -> Other equals Other(a: {}, b: {}); end;
        definition let q be Other; pred Uses: uses(q) means q = q; end;";
    w.write("app/src/records.miz", &format!("{records} {pack} {other}"));
    w.write("app/src/client.miz", client);
    let cold = w.load(client, &BTreeMap::new()).unwrap();
    let warm = w.load(client, &saved_summaries(&cold)).unwrap();
    let check = |graph: &ModuleResolver| {
        check_imported_registration_views(graph, snapshot(), &VerifierPolicy::release())
    };
    for graph in [&cold, &warm] {
        let sequence = check_imported_definitions(graph).unwrap();
        let [owner, _, function, second, _, first, _] = sequence.items() else {
            panic!("structure sequence")
        };
        assert_eq!(owner.symbol.module().path().as_str(), "records");
        assert_eq!(function.result_guard, App(0, vec![It]));
        assert_eq!(first.result_guard, function.result_guard);
        assert_eq!(second.result_guard, App(1, vec![It]));
        assert_eq!(
            function.cases,
            [(True, Constructor(0, vec![], vec![Var(0), Var(1)]))]
        );
        assert!(check(graph).unwrap().is_empty());
    }
    // Check the static owner of each call separately from Kernel guard discharge.
    for term in ["second", "first", "pack({},{})"] {
        let text = format!("{client} theorem Typed: uses({term});");
        w.write("app/src/client.miz", &text);
        let cold = w.load(&text, &BTreeMap::new()).unwrap();
        let warm = w.load(&text, &saved_summaries(&cold)).unwrap();
        for graph in [&cold, &warm] {
            let result = check_imported_definitions(graph);
            if term == "second" {
                assert_eq!(
                    result.unwrap().items().last().unwrap().cases,
                    [(True, App(4, vec![App(3, vec![])]))]
                );
            } else {
                assert_eq!(result.unwrap_err(), "checker.definition.operand_type");
            }
        }
    }
    let local = |body: &str| {
        let text = format!("{records} {body}");
        w.write("app/src/client.miz", &text);
        let graph = w.load(&text, &BTreeMap::new()).unwrap();
        let (source, symbols) = graph.source(graph.entry()).unwrap();
        check_source_definitions(source, symbols, &VerifierPolicy::release())
    };
    assert_eq!(local(pack).unwrap().len(), 3);
    assert!(
        local(&pack.replace("a: x);", "a: x) if x = y otherwise PairBox(a: y, b: x);")).is_ok()
    );
    for bad in [
        pack.replace("equals PairBox", "equals Other"),
        pack.replace("-> PairBox", "-> set"),
        pack.replace("PairBox(b: y, a: x)", "x"),
        pack.replace("a: x);", "a: x) if x = y otherwise Other(a: x, b: y);"),
        pack.replace("equals", "means it ="),
    ] {
        assert_eq!(
            local(&bad).unwrap_err(),
            "checker.definition.result_type",
            "{bad}"
        );
    }
    let rule = "definition let z be set; attr Tag: z is tagged means z = z; end;
        registration let x,y be set; cluster Rule: pack(x,y) -> tagged for set; coherence by Tag; end;";
    let set_pack = pack.replace("PairBox equals PairBox(b: y, a: x)", "set equals y");
    assert!(local(&format!("{set_pack} {rule}")).is_ok());
    assert_eq!(
        local(&format!("{pack} {rule}")).unwrap_err(),
        "subset.source.unsupported_or_inconsistent"
    );
    let partial =
        "definition let x,y be set; assume x in y; func Pick: pick(x,y) -> set equals y; end;";
    let guarded = pack.replace("b: y", "b: pick(x,y)");
    assert_eq!(
        local(&format!("{partial} {guarded}")).unwrap_err(),
        "kernel.definition.application_guard"
    );
    assert!(
        local(&format!(
            "{partial} {}",
            guarded.replace("func Pack", "assume x in y; func Pack")
        ))
        .is_ok()
    );
    for term in ["first", "pack({},{})"] {
        let text = format!("{client} theorem Wrong: {{}} in {term};");
        w.write("app/src/client.miz", &text);
        let graph = w.load(&text, &BTreeMap::new()).unwrap();
        assert_eq!(
            check(&graph).unwrap_err(),
            "checker.definition.operand_type"
        );
    }
    for conflict in [records, "definition mode BoxType: PairBox is set; end;"] {
        w.write("app/src/other.miz", conflict);
        let text = client.replace(".records", ".records, .other");
        w.write("app/src/client.miz", &text);
        let graph = w.load(&text, &BTreeMap::new()).unwrap();
        assert_eq!(check(&graph).unwrap_err(), "checker.definition.ambiguous");
    }
}

// Formal #94 reduced to two equals constructors and a contract-bearing helper.
// Only the comparison client supplies the explicit constructor correspondence.
#[test]
fn linked_set_comparison_checks_nullary_entry_and_callee_guards() {
    use mizar_checker::source_sequent::check_source_definitions;
    use mizar_codegen::{emit_linked_set_comparison, emit_set_constructors};
    use mizar_core::{core_ir::CoreTermKind, elaborator::lower_linked_set_algorithm as lower};
    let w = Workspace::new();
    let ops = "definition func ZDef: zero_set -> set equals {}; end;
        definition let x be set; func UnitDef: unit_set(x) -> set equals {x}; end;";
    let helper = "import .ops; definition let x be set; algorithm carry(x) -> set
        requires x in unit_set(zero_set) ensures result = x do return x; end; end;";
    let client = "import .ops, .helper as H; definition algorithm cases_run() -> set
        ensures result = unit_set(zero_set) do
        const t := H.carry(zero_set);
        if not t in unit_set(zero_set) or t <> zero_set do return zero_set; end;
        if t = zero_set or H.carry(unit_set(t)) = t do return unit_set(t); end;
        return t; end; end;";
    w.write("app/src/ops.miz", ops);
    w.write("app/src/helper.miz", helper);
    w.write("app/src/client.miz", client);
    let load = |name, source| {
        w.load_entry(
            &ModuleId::new(w.entry.package().clone(), ModulePath::new(name)),
            source,
            &BTreeMap::new(),
        )
        .unwrap()
    };
    let constructors = load("ops", ops);
    let (source, symbols) = constructors.source(constructors.entry()).unwrap();
    let definitions = check_source_definitions(source, symbols).unwrap();
    let expanded = emit_set_constructors(&definitions).unwrap();
    let child = lower(&load("helper", helper), &[], false).unwrap();
    let available = [child.algorithms().iter().next().unwrap().1.symbol.clone()];
    let check = |text: &str, allowed: &[SymbolId]| {
        w.write("app/src/client.miz", text);
        lower(&w.load(text, &BTreeMap::new())?, allowed, false)
    };
    assert_eq!(
        check(client, &[]).unwrap_err(),
        "checker.unsupported-application"
    );
    let clause = client.replace("result = unit_set(zero_set)", "result = H.carry(zero_set)");
    assert_eq!(
        check(&clause, &available).unwrap_err(),
        "checker.unsupported-application"
    );
    let compile = |text: &str, main: &str| {
        let caller = check(text, &available).unwrap();
        assert!(
            caller
                .algorithms()
                .iter()
                .next()
                .unwrap()
                .1
                .params
                .is_empty()
        );
        let programs = [child.clone(), caller];
        let (rust, slots) = emit_linked_set_comparison(&programs).unwrap();
        assert_eq!(slots.len(), 2);
        for (n, (i, id)) in slots.into_iter().enumerate() {
            let CoreTermKind::Apply { functor, .. } = &programs[i].terms().get(id).unwrap().kind
            else {
                panic!()
            };
            assert_eq!(*functor, definitions.items()[n].symbol);
        }
        assert_eq!(rust.matches("helper0(").count(), 3);
        w.write(
            "cases.rs",
            &format!("{rust}{expanded}use {{ctor0 as op0,ctor1 as op1}}; fn main(){{{main}}}"),
        );
        let build = Command::new("rustc")
            .current_dir(&w.root)
            .args(["--edition=2024", "cases.rs"])
            .output()
            .unwrap();
        assert!(
            build.status.success(),
            "{}",
            String::from_utf8_lossy(&build.stderr)
        );
        assert!(
            Command::new(w.root.join("cases"))
                .status()
                .unwrap()
                .success()
        );
    };
    compile(
        client,
        "assert_eq!(evaluate(),Ok(Set([Set(Default::default())].into())));",
    );
    compile(
        &client.replace("if t = zero_set", "if t <> zero_set"),
        r#"assert_eq!(evaluate(),Err("precondition"));"#,
    );
}

#[test]
fn linked_set_comparison_leaves_postconditions_open() {
    use mizar_codegen::{emit_linked_set_comparison, emit_set_transfers};
    use mizar_core::{
        core_ir::{CoreFormulaKind as F, CoreTermKind as T},
        elaborator::{lower_linked_set_algorithm, lower_set_module},
    };
    use mizar_vc::{
        generator::{generate_source_algorithm_postconditions, generate_source_theorem_vcs},
        vc_ir::{GenerationSchemaVersion, VcFormulaRef, VcKind, VcSchemaVersion, VcStatus},
    };

    let w = Workspace::new();
    let generation = GenerationSchemaVersion::new("mizar-vc-generation-step5c14-return-v1");
    let schema = VcSchemaVersion::new("mizar-vc-vcset-step5c14-return-v1");
    for (pre, post) in [("=", "="), ("=", "<>"), ("<>", "=")] {
        let source = format!(
            "definition let x be set; algorithm echo(x) -> set
             requires x {pre} x ensures result {post} x do return x; end; end;"
        );
        w.write("app/src/client.miz", &source);
        let graph = w.load(&source, &BTreeMap::new()).unwrap();
        let core = lower_linked_set_algorithm(&graph, &[], false).unwrap();
        let (_, entry) = core.algorithms().iter().next().unwrap();
        let [clause] = entry.contracts.ensures.as_slice() else {
            panic!("expected one postcondition")
        };
        let formula = |id| &core.formulas().get(id).unwrap().kind;
        let equality = match (post, formula(*clause)) {
            ("<>", F::Not(inner)) => formula(*inner),
            ("=", clause) => clause,
            _ => panic!("lost negation"),
        };
        let F::Equals { left, right } = equality else {
            panic!("expected result equality")
        };
        let term = |id| &core.terms().get(id).unwrap().kind;
        assert_eq!(term(*left), &T::Var(entry.result.as_ref().unwrap().var));
        assert_eq!(term(*right), &T::Var(entry.params[0].var));

        let (rust, slots) = emit_linked_set_comparison(std::slice::from_ref(&core)).unwrap();
        assert!(slots.is_empty());
        let expected = if pre == "=" {
            "Ok(x)"
        } else {
            r#"Err("precondition")"#
        };
        w.write(
            "echo.rs",
            &format!(
                r#"{rust}
                fn main() {{
                    let x = Set(Default::default());
                    let value = evaluate(x.clone());
                    println!("requires x {pre} x, ensures result {post} x => {{value:?}}");
                    assert_eq!(value, {expected});
                }}"#
            ),
        );
        assert!(
            Command::new("rustc")
                .current_dir(&w.root)
                .args(["--edition=2024", "echo.rs"])
                .status()
                .unwrap()
                .success()
        );
        assert!(
            Command::new(w.root.join("echo"))
                .status()
                .unwrap()
                .success()
        );

        // Inspect the raw CFG obligation independently of the authenticated return profile.
        let raw = generate_source_theorem_vcs(&core, snapshot(), &generation, &schema).unwrap();
        let mut posts = raw
            .vcs()
            .iter()
            .filter(|vc| vc.kind == VcKind::AlgorithmPostcondition);
        let vc = posts.next().unwrap();
        assert!(posts.next().is_none());
        assert_eq!(vc.goal, VcFormulaRef::Core(*clause));
        assert_eq!(vc.status, VcStatus::Open);
        let profile =
            generate_source_algorithm_postconditions(&core, snapshot(), &generation, &schema)
                .unwrap_err();
        assert_eq!(profile, "algorithms.postcondition.unsupported_core");

        let (math, mut blocks) = lower_set_module(&graph, &[]).unwrap();
        assert!(!math);
        assert_eq!(blocks.len(), 1);
        let transfer = emit_set_transfers(&[(blocks.pop().unwrap(), "echo")]).unwrap_err();
        assert_eq!(transfer, "unsupported linked verification");
        println!(
            "raw ensures={:?}, return profile={profile}, transfer={transfer}",
            vc.status
        );
    }
}

#[test]
fn comparison_graph_operations_require_explicit_slots_and_exact_rows() {
    use mizar_codegen::{SET_GRAPH_OPERATIONS, emit_set_comparison};
    let w = Workspace::new();
    // Ordinary names, with no mapping from spelling or argument count.
    w.write(
        "app/src/ops.miz",
        "definition let a,b be set;
        func Join: join(a,b) -> set equals a; end;
        definition let a,b be set; func Read: read(a,b) -> set equals b; end;
        definition let a be set; func Size: size(a) -> set equals a; end;",
    );
    let text = "import .ops; definition let a be set; algorithm twice(a) -> set do
        const b := join(a,a); const k := size(a); return read(b,k); end; end;";
    w.write("app/src/client.miz", text);
    let graph = w.load(text, &BTreeMap::new()).unwrap();
    let core = mizar_core::elaborator::lower_module_set_algorithm(&graph).unwrap();
    let (rust, slots) = emit_set_comparison(&core).unwrap();
    assert_eq!(slots.len(), 3);
    let mut host = format!("{rust}{SET_GRAPH_OPERATIONS}");
    for (i, id) in slots.iter().enumerate() {
        let mizar_core::core_ir::CoreTermKind::Apply { functor, .. } =
            &core.terms().get(*id).unwrap().kind
        else {
            panic!()
        };
        assert_eq!(functor.module().path().as_str(), "ops");
        let (source, env) = graph.source(functor.module()).unwrap();
        let declarations =
            mizar_checker::source_sequent::check_source_definitions(source, env).unwrap();
        let index = declarations
            .items()
            .iter()
            .position(|d| &d.symbol == functor)
            .unwrap();
        let operation = ["graph_concat", "graph_get", "graph_length"][index];
        host.push_str(&format!("use {operation} as op{i};\n"));
    }
    host.push_str(
        r#"
fn main() {
    fn set<const N:usize>(xs:[Set;N])->Set { Set(xs.into()) }
    let z = || set([]);
    let one = || set([z()]);
    let two = || set([one(),z()]);
    let row = |k:Set, v:Set| set([set([k.clone()]),set([k,v])]);
    let a = || set([row(z(),two()),row(one(),one())]);
    let b = || set([row(z(),z())]);
    let gap = || set([row(two(),one())]);
    let conflict = || set([row(z(),one()),row(z(),two())]);
    let junk = || set([set([one(),two(),z()]),row(z(),one())]);
    assert_eq!(evaluate(a()),Ok(two()));
    assert_eq!(graph_concat(z(),a()),a());
    assert_eq!(graph_concat(a(),z()),a());
    assert_eq!(graph_length(a()),two());
    assert_eq!(graph_get(a(),one()),one());
    assert_eq!(graph_get(a(),two()),z());
    assert_eq!(graph_get(gap(),two()),one());
    assert_eq!(graph_get(conflict(),z()),z());
    assert_eq!(graph_get(junk(),z()),one());
    assert_eq!(graph_get(set([row(two(),one()),row(z(),z())]),two()),one());
    for bad in [gap(),conflict(),junk(),set([set([one(),set([two(),one()])])])] {
        assert_eq!(graph_length(bad.clone()),z());
        assert_eq!(graph_concat(a(),bad.clone()),z());
        assert_eq!(graph_concat(bad,b()),z());
    }
    assert_eq!(graph_concat(b(),a()),set([row(z(),z()),row(one(),two()),row(two(),one())]));
}
"#,
    );
    w.write("graph.rs", &host);
    assert!(
        Command::new("rustc")
            .current_dir(&w.root)
            .args(["--edition=2024", "graph.rs"])
            .status()
            .unwrap()
            .success()
    );
    assert!(
        Command::new(w.root.join("graph"))
            .status()
            .unwrap()
            .success()
    );
}

#[test]
fn set_comparison_expands_only_unconditional_constructors_in_declaration_order() {
    use mizar_checker::source_sequent::check_source_definitions;
    let w = Workspace::new();
    let expand = |defs: &str| {
        w.write("app/src/client.miz", defs);
        let graph = w.load(defs, &BTreeMap::new()).unwrap();
        let (src, env) = graph.source(graph.entry()).unwrap();
        mizar_codegen::emit_set_constructors(&check_source_definitions(src, env).unwrap())
    };
    let defs = "definition func ZDef: zero_set -> set equals {}; end;
        definition let x,y be set; func PairDef: pair_set(x,y) -> set equals {{x},{x,y}}; end;
        definition func BoxDef: box_set -> set equals pair_set({zero_set},zero_set); end;";
    let rust = expand(defs).unwrap();
    assert_eq!(expand(defs).unwrap(), rust);
    let host = r#"
        #[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd)]
        struct Set(std::collections::BTreeSet<Set>);
        fn main(){
            let zero = Set(Default::default());
            let one = Set([zero.clone()].into());
            let two = Set([zero.clone(),one.clone()].into());
            assert_eq!(ctor2(), Set([Set([one].into()),two].into()));
            assert_eq!(ctor1(zero.clone(),zero.clone()), Set([Set([zero].into())].into()));
        }"#;
    w.write("ctors.rs", &format!("{rust}{host}"));
    assert!(
        Command::new("rustc")
            .current_dir(&w.root)
            .args(["--edition=2024", "ctors.rs"])
            .status()
            .unwrap()
            .success()
    );
    assert!(
        Command::new(w.root.join("ctors"))
            .status()
            .unwrap()
            .success()
    );
    for other in [
        defs.replace("equals {}", "means it = {}"),
        defs.replace("func PairDef", "assume x = y; func PairDef"),
        defs.replace("equals {{x},{x,y}}", "equals x if x = y otherwise y"),
    ] {
        assert_eq!(
            expand(&other).unwrap_err(),
            "algorithms.unsupported_source_types"
        );
    }
}

#[test]
fn staged_functor_calls_keep_public_origins_without_implicit_implementations() {
    let w = Workspace::new();
    // A valid definition and a public forwarding path do not provide §11.1.6.
    let definitions = "definition let a,b be set;
        func Join: join_sets(a,b) -> set equals {a,b}; end;
        definition let s be set;
        func Keys: keys(s) -> set means for x being object holds x in it iff x in s; end;";
    w.write("app/src/ops.miz", definitions);
    w.write("app/src/facade.miz", "import .ops as O; export O;");
    let client = "import .facade as F; definition let a,b be set;
        algorithm run(a,b) -> set do return F.keys(F.join_sets(a,b)); end; end;";
    let ids = w.check(client).unwrap();
    assert_eq!(ids.len(), 2);
    assert!(ids.iter().all(|id| id.module().path().as_str() == "ops"));
    let module = w.load(client, &BTreeMap::new()).unwrap();
    let ops = w
        .load_entry(ids[0].module(), definitions, &BTreeMap::new())
        .unwrap();
    assert!(
        check_imported_registration_views(&ops, snapshot(), &VerifierPolicy::release())
            .unwrap()
            .is_empty()
    );
    for offered in [&[][..], ids.as_slice()] {
        assert_eq!(
            mizar_core::elaborator::lower_set_module(&module, offered).unwrap_err(),
            "algorithms.unsupported_source_types"
        );
    }
    w.write("app/src/facade.miz", "import .ops as O;");
    assert!(module.current_interface(snapshot()).is_none());
    assert!(
        w.check(client)
            .unwrap_err()
            .starts_with("name.unresolved: F.")
    );
}

// EN §§20.4.2–3, 20.9.7. The logical and executable paths share the locked source.
#[test]
fn set_assertions_type_before_proof_and_require_discharge() {
    use mizar_core::{
        core_ir::CoreAlgorithmStmtKind as Stmt,
        elaborator::{lower_module_set_algorithm, lower_set_module},
    };
    let w = Workspace::new();
    for (assertion, expected) in [
        ("", Ok(vec![])),
        ("assert x = x;", Ok(vec![])),
        (
            "assert x <> x;",
            Err("kernel.assertion.unproved".to_owned()),
        ),
    ] {
        let text = format!(
            "definition let x be set; algorithm keep(x) -> set do {assertion} return x; end; end;"
        );
        let graph = predicate_client(&w, &text);
        let core = lower_module_set_algorithm(&graph).unwrap();
        let (_, blocks) = lower_set_module(&graph, &[]).unwrap();
        assert_eq!(blocks, std::slice::from_ref(&core));
        let (_, entry) = core.algorithms().iter().next().unwrap();
        let symbols = std::slice::from_ref(&entry.symbol);
        let count = usize::from(!assertion.is_empty());
        assert_eq!(entry.statements.len(), count + 1);
        if count == 1 {
            assert!(matches!(
                core.algorithm_statements()
                    .get(entry.statements[0])
                    .unwrap()
                    .kind,
                Stmt::Assert { .. }
            ));
            assert!(mizar_codegen::emit_set_transfers(&[(core.clone(), "keep")]).is_err());
            assert!(mizar_codegen::emit_set_comparison(&core).is_err());
        }
        if count == 0 {
            mizar_codegen::emit_set_transfers(&[(core, "keep")]).unwrap();
            continue;
        }
        let sequence =
            mizar_checker::source_sequent::check_staged_definitions(&graph, symbols).unwrap();
        assert_eq!(sequence.items().len(), count);
        assert_eq!(
            mizar_proof::status::check_staged_definitions(
                &graph,
                snapshot(),
                &VerifierPolicy::release(),
                symbols
            ),
            expected
        );
    }
}

#[test]
fn set_assertions_close_only_over_prior_state() {
    use mizar_checker::source_sequent::{DefinitionExpr::*, check_staged_definitions};
    let w = Workspace::new();
    let body = "definition let x,y be set; algorithm keep(x,y) -> set requires x in y
        ensures x = y do var t := x; assert t in y; t := y; assert t = y; return x; end; end;";
    let graph = predicate_client(&w, body);
    let (_, blocks) = mizar_core::elaborator::lower_set_module(&graph, &[]).unwrap();
    let (_, entry) = blocks[0].algorithms().iter().next().unwrap();
    let symbol = std::slice::from_ref(&entry.symbol);
    let sequence = check_staged_definitions(&graph, symbol).unwrap();
    let [first, second] = sequence.items() else {
        panic!("two sites")
    };
    let member = Member(Var(0).into(), Var(1).into());
    let close = |goal| {
        All(
            0,
            All(1, Implies(member.clone().into(), Box::new(goal)).into()).into(),
        )
    };
    assert_eq!(first.cases, [(True, close(member.clone()))]);
    assert_eq!(
        second.cases,
        [(
            True,
            close(Implies(
                member.clone().into(),
                Eq(Var(1).into(), Var(1).into()).into()
            ))
        )]
    );
    mizar_kernel::checker::check_definitions(&sequence).unwrap();
    for text in [
        body.replace("requires x in y", ""),
        body.replace("assert t = y", "assert t in y"),
        body.replace("assert t = y", "assert x = y"),
        body.replace("assert t in y", "assert x = y; assert x = y"),
        format!(
            "{body} definition let a,b be set; algorithm other(a,b) -> set
            do assert a in b; return a; end; end;"
        ),
    ] {
        let graph = predicate_client(&w, &text);
        let (_, blocks) = mizar_core::elaborator::lower_set_module(&graph, &[]).unwrap();
        let ids = blocks
            .iter()
            .map(|c| c.algorithms().iter().next().unwrap().1.symbol.clone())
            .collect::<Vec<_>>();
        let sequence = check_staged_definitions(&graph, &ids).unwrap();
        assert_eq!(
            mizar_kernel::checker::check_definitions(&sequence).unwrap_err(),
            "kernel.assertion.unproved"
        );
    }
}

#[test]
fn set_assertions_replay_the_public_theorem_and_its_original_dependencies() {
    let w = registration_workspace();
    let dep = "definition func Zero: blank -> set equals {}; end;";
    let law = "import .data; theorem Empty: for a being set holds not a in blank by Zero;";
    let client = "import .face as F, old.data, modern.laws as M;
        definition let x be set; algorithm keep(x) -> set do
        assert not x in blank by F.Empty; assert not x in blank; return x; end; end;";
    for version in ["v1", "v2"] {
        w.write(&format!("{version}/src/data.miz"), dep);
        w.write(&format!("{version}/src/laws.miz"), law);
    }
    w.write("app/src/face.miz", "import old.laws; export laws;");
    let check = |g: &ModuleResolver| {
        let (_, cores) = mizar_core::elaborator::lower_set_module(g, &[])?;
        let (_, entry) = cores[0].algorithms().iter().next().unwrap();
        mizar_proof::status::check_staged_definitions(
            g,
            snapshot(),
            &VerifierPolicy::release(),
            std::slice::from_ref(&entry.symbol),
        )
    };
    let cold = predicate_client(&w, client);
    let saved = saved_summaries(&cold);
    let warm = w.load(client, &saved).unwrap();
    for g in [&cold, &warm] {
        check(g).unwrap();
        let (_, cores) = mizar_core::elaborator::lower_set_module(g, &[]).unwrap();
        let (_, entry) = cores[0].algorithms().iter().next().unwrap();
        let seq = mizar_checker::source_sequent::check_staged_definitions(
            g,
            std::slice::from_ref(&entry.symbol),
        )
        .unwrap();
        let [.., first, last] = seq.items() else {
            panic!()
        };
        let [index] = first.citations[..] else {
            panic!()
        };
        assert_eq!(
            &seq.items()[index].symbol,
            check_module_references(g)
                .unwrap()
                .iter()
                .find_map(|(_, r)| match r.resolution() {
                    NameResolution::Resolved(target) if r.site().spelling() == "Empty" =>
                        Some(target.symbol()),
                    _ => None,
                })
                .unwrap()
        );
        assert!(last.citations.is_empty());
    }
    w.write("v1/src/data.miz", &dep.replace("{}", "{{}}"));
    assert!(warm.current_interface(snapshot()).is_none());
    assert_eq!(w.load(client, &saved).unwrap_err(), "summary.stale-source");
    assert_eq!(
        check(&predicate_client(&w, client)).unwrap_err(),
        "kernel.theorem.unproved"
    );
    w.write("v1/src/data.miz", dep);
    for text in [
        client.replace("F.Empty", "M.Empty"),
        client.replace(" by F.Empty", ""),
        client.replace("not x in blank by", "x in blank by"),
    ] {
        assert_eq!(
            check(&predicate_client(&w, &text)).unwrap_err(),
            "kernel.assertion.unproved"
        );
    }
    for (from, to) in [
        ("F.Empty", "Empty"),
        ("F.Empty", "F.Zero"),
        ("F.Empty", "F.Absent"),
    ] {
        assert!(w.check(&client.replace(from, to)).is_err());
    }
    for text in [
        law.replace(" by Zero", ""),
        law.replace("theorem", "open theorem"),
        law.replace("theorem", "assumed theorem")
            .replace(" by Zero", ""),
    ] {
        w.write("v1/src/laws.miz", &text);
        assert!(check(&predicate_client(&w, client)).is_err());
    }
}

#[test]
fn set_assertions_require_application_guards_even_for_reflexivity() {
    let w = Workspace::new();
    let text =
        "definition let a,b be set; assume a in b; func Pick: pick(a,b) -> set equals b; end;
      definition let x,y be set; algorithm keep(x,y) -> set requires x in y
      do assert pick(x,y) = pick(x,y); return x; end; end;";
    for (text, expected) in [
        (text.to_owned(), Ok(vec![])),
        (
            text.replace("requires x in y", ""),
            Err("kernel.definition.application_guard".to_owned()),
        ),
        (
            text.replace("x in y", "y in x"),
            Err("kernel.definition.application_guard".to_owned()),
        ),
    ] {
        let graph = predicate_client(&w, &text);
        let (_, blocks) = mizar_core::elaborator::lower_set_module(&graph, &[]).unwrap();
        let (_, entry) = blocks[0].algorithms().iter().next().unwrap();
        assert_eq!(
            mizar_proof::status::check_staged_definitions(
                &graph,
                snapshot(),
                &VerifierPolicy::release(),
                std::slice::from_ref(&entry.symbol)
            ),
            expected
        );
    }
}

// PR #211 B1; EN §§16.5, 20.4.2. Inspect candidates independently of proof success.
#[test]
fn assertion_collection_preserves_candidate_contents_and_boundaries() {
    use mizar_checker::source_sequent::{
        DefinitionExpr as E, DefinitionStep as S, check_assertion_instance,
    };
    use mizar_session::SourceAnchor;
    use mizar_syntax::SurfaceNodeKind as K;
    let w = Workspace::new();
    w.write(
        "app/src/laws.miz",
        "definition let x,y be set; pred PDef: p(x,y) means x = y; end;
        definition let x,y be set; pred QDef: q(x,y) means y = x; end;
        theorem PTrue: for x,y being set st x = y holds (p x,y) by PDef;
        theorem Bridge: for x,y being set st (p x,y) holds (q x,y) by PDef, QDef;",
    );
    let p = "assert (p v,x) by PTrue;";
    let q = "assert (q v,x) by Bridge;";
    for (label, body, selected, expected, accepted) in [
        (
            "prior",
            format!("const v := x; {p} {q}"),
            1,
            vec![("p", "PTrue")],
            true,
        ),
        ("first", format!("const v := x; {q} {p}"), 0, vec![], false),
        (
            "middle",
            format!("const v := x; {p} {q} {p}"),
            1,
            vec![("p", "PTrue")],
            true,
        ),
        (
            "duplicate",
            format!("const v := x; {p} {p} {q}"),
            2,
            vec![("p", "PTrue"), ("p", "PTrue")],
            true,
        ),
        (
            "ordered",
            format!("const v := x; {p} {q} {p} {q}"),
            3,
            vec![("p", "PTrue"), ("q", "Bridge"), ("p", "PTrue")],
            true,
        ),
        (
            "failed-claim",
            format!("const v := x; assert (p v,x) by Bridge; {q}"),
            1,
            vec![("p", "Bridge")],
            false,
        ),
        (
            "child",
            format!("if x = x do const v := x; {p} end; const v := x; {q}"),
            1,
            vec![],
            false,
        ),
        (
            "child-local",
            format!("if x = x do const v := x; {p} {q} end;"),
            1,
            vec![("p", "PTrue")],
            true,
        ),
        (
            "const-barrier",
            format!("const old := x; assert (p old,x) by PTrue; const v := x; {q}"),
            1,
            vec![],
            false,
        ),
    ] {
        let text = format!(
            "import .laws; definition let x be set; algorithm point(x) -> set do
            {body} return x; end; end;"
        );
        let graph = predicate_client(&w, &text);
        let references = check_module_references(&graph).unwrap();
        let (source, _) = graph.source(graph.entry()).unwrap();
        let range = |node: &mizar_resolve::resolved_ast::ResolvedNode| {
            let SourceAnchor::Range(range) = node.origin().anchor() else {
                panic!()
            };
            range.start..range.end
        };
        let mut sites = source
            .arena()
            .iter()
            .filter(|(_, node)| node.kind() == &K::AssertStatement)
            .collect::<Vec<_>>();
        sites.sort_by_key(|(_, node)| range(node).start);
        let (site, node) = sites[selected];
        let sequence = check_assertion_instance(&graph, site).unwrap();
        let slot = |name: &str| {
            let symbol = references
                .iter()
                .find_map(|(_, entry)| match entry.resolution() {
                    NameResolution::Resolved(target) if entry.site().spelling() == name => {
                        Some(target.symbol())
                    }
                    _ => None,
                })
                .unwrap();
            sequence
                .items()
                .iter()
                .position(|item| &item.symbol == symbol)
                .unwrap()
        };
        // The nearest v initializer supplies the original declaration and first x read.
        let (binding, declaration) = source
            .arena()
            .iter()
            .filter(|(_, n)| {
                n.kind() == &K::VariableBinding
                    && range(n).end < range(node).start
                    && &text[range(n)] == "v := x"
            })
            .max_by_key(|(_, n)| range(n).start)
            .unwrap();
        let x = source
            .arena()
            .iter()
            .find(|(_, n)| {
                n.kind() == &K::TermReference
                    && range(declaration).start <= range(n).start
                    && range(n).end <= range(declaration).end
                    && &text[range(n)] == "x"
            })
            .unwrap()
            .1
            .children()[0]
            .index();
        let args = vec![E::Var(binding.index()), E::Var(x)];
        let replay = sequence.proof(sequence.items().len()).unwrap();
        assert_eq!(
            replay.len(),
            1 + expected.len(),
            "{label}: complete candidate sequence"
        );
        assert!(matches!(replay[0], S::Assume), "{label}: state first");
        for (step, (predicate, law)) in replay[1..].iter().zip(expected) {
            let S::Claim(formula, proof) = step else {
                panic!("{label}: expected claim")
            };
            assert_eq!(
                *formula,
                E::App(slot(predicate), args.clone()),
                "{label}: formula and bindings"
            );
            assert!(
                matches!(proof.as_slice(), [S::Thus { citations, facts }]
                if citations == &[slot(law)] && facts.is_empty()),
                "{label}: claim citation"
            );
        }
        assert_eq!(
            sequence.assertion().unwrap().1,
            &E::Implies(
                E::Eq(args[0].clone().into(), args[1].clone().into()).into(),
                E::App(slot("q"), args).into(),
            ),
            "{label}: complete guarded goal"
        );
        let [(citation, entry, index)] = sequence.assertion_citations() else {
            panic!()
        };
        let original = references
            .iter()
            .find_map(|(_, entry)| {
                (entry.site().spelling() == "Bridge"
                    && range(node).start <= entry.site().range().start
                    && entry.site().range().end <= range(node).end)
                    .then_some(entry)
            })
            .unwrap();
        assert_eq!(citation.node(), original.site().node());
        assert_eq!(citation.range(), original.site().range());
        assert_eq!(citation.spelling(), "Bridge");
        let NameResolution::Resolved(target) = original.resolution() else {
            panic!()
        };
        assert_eq!(entry.symbol(), target.symbol());
        assert_eq!(*index, slot("Bridge"));
        assert_eq!(
            mizar_proof::status::check_assertion_instance(
                &graph,
                snapshot(),
                &VerifierPolicy::release(),
                site,
            ),
            if accepted {
                Ok(())
            } else {
                Err("kernel.theorem.unproved".to_owned())
            },
            "{label}: checked claim required by bridge"
        );
    }
}

// Owner T3; EN §§16.5, 20.4–6. Characterize collection without adopting a new scan.
#[test]
fn assertion_collection_distinguishes_skipped_prefix_from_required_state() {
    use mizar_checker::source_sequent::check_assertion_instance;
    use mizar_syntax::SurfaceNodeKind as K;
    let w = Workspace::new();
    let laws = "definition struct Input where field nodes -> set; end; end;
        definition let x,y be set; pred SameDef: same(x,y) means x = y; end;
        theorem AllSame: for x,y being set st x = y holds (same x,y) by SameDef;
        definition let I be Input; let z be set;
          pred NodesDef: nodes(I,z) means z = z; end;";
    w.write("app/src/laws.miz", laws);
    let client = |steps: &str| {
        format!(
            "import .laws;
            definition let I be Input; let x,y be set;
            algorithm point(I,x,y) -> set do {steps} return x; end; end;"
        )
    };
    let check = |label: &str,
                 text: &str,
                 collected: Result<(), &str>,
                 producer_result: Result<(), &str>,
                 proved: Result<(), &str>| {
        let graph = predicate_client(&w, text);
        check_module_references(&graph).unwrap();
        let module = graph.imports().resolution().resolved()[0].target();
        let (producer, symbols) = graph.source(module).unwrap();
        assert_eq!(
            check_source_definitions(producer, symbols, &VerifierPolicy::release()).map(|_| ()),
            producer_result.map_err(str::to_owned),
            "{label}: independent producer proof"
        );
        let (source, _) = graph.source(graph.entry()).unwrap();
        let site = source
            .arena()
            .iter()
            .filter(|(_, n)| n.kind() == &K::AssertStatement)
            .last()
            .unwrap()
            .0;
        assert_eq!(
            check_assertion_instance(&graph, site).map(|s| assert!(s.assertion().is_some())),
            collected.map_err(str::to_owned),
            "{label}: collection"
        );
        assert_eq!(
            mizar_proof::status::check_assertion_instance(
                &graph,
                snapshot(),
                &VerifierPolicy::release(),
                site
            ),
            proved.map_err(str::to_owned),
            "{label}: proof"
        );
        let producer_text = fs::read_to_string(w.root.join("app/src/laws.miz")).unwrap();
        println!(
            "T3 {label} source={text:?} collection={collected:?} producer={producer_result:?} proof={proved:?}"
        );
        println!("T3 {label} producer_source={producer_text:?}");
    };
    let clean = client("const v := x; assert (same v,v) by AllSame;");
    check("clean", &clean, Ok(()), Ok(()), Ok(()));
    let type_stop = Err("checker.operand-type");
    let unproved = Err("kernel.theorem.unproved");
    let record_prefix = "assert for z being set st (nodes I,z) holds z = z
        by SameDef, AllSame;";
    let set_prefix = "assert for z being set st (same x,z) holds (same z,x)
        by SameDef, AllSame;";
    // Like original 15728: the named target scans a predecessor it cannot replay.
    let with_prefix =
        |prefix: &str, goal: &str| client(&format!("const v := x; {prefix} assert {goal};"));
    check(
        "record-prefix",
        &with_prefix(record_prefix, "(same v,v) by AllSame"),
        type_stop,
        Ok(()),
        type_stop,
    );
    check(
        "set-prefix",
        &with_prefix(set_prefix, "(same v,v) by AllSame"),
        Ok(()),
        Ok(()),
        Ok(()),
    );
    // Like original 12599: this use is in the selected formula itself.
    check(
        "direct-record",
        &client(record_prefix),
        type_stop,
        Ok(()),
        type_stop,
    );
    check(
        "quantified-after-record",
        &with_prefix(
            record_prefix,
            "for z being set holds (same z,z) by SameDef, AllSame",
        ),
        Ok(()),
        Ok(()),
        Ok(()),
    );
    let false_prefix = "assert for z being set holds (same z,x) by SameDef, AllSame;";
    check(
        "false-predecessor-alone",
        &client(false_prefix),
        Ok(()),
        Ok(()),
        unproved,
    );
    check(
        "skipped-false-prefix",
        &with_prefix(false_prefix, "(same v,v) by AllSame"),
        Ok(()),
        Ok(()),
        Ok(()),
    );
    check(
        "skipped-prefix-cannot-prove-target",
        &with_prefix(false_prefix, "(same y,x) by AllSame"),
        Ok(()),
        Ok(()),
        unproved,
    );

    let written = client("var v := y; v := x; assert (same v,x) by AllSame;");
    check("needed-write", &written, Ok(()), Ok(()), Ok(()));
    check(
        "wrong-write",
        &written.replace("v := x;", "v := y;"),
        Ok(()),
        Ok(()),
        unproved,
    );
    check(
        "old-state-prefix",
        &client("var v := y; assert (same v,y) by AllSame;"),
        Ok(()),
        Ok(()),
        Ok(()),
    );
    check(
        "old-state",
        &client(
            "var v := y; assert (same v,y) by AllSame;
            v := x; assert (same v,y) by AllSame;",
        ),
        Ok(()),
        Ok(()),
        unproved,
    );
    let bad_write = Err("subset.source.unsupported_or_inconsistent");
    check(
        "immutable-write",
        &written.replace("var v", "const v"),
        bad_write,
        Ok(()),
        bad_write,
    );
    // Collection still succeeds; the producing theorem fails before the target.
    w.write("app/src/laws.miz", &laws.replace("st x = y ", ""));
    check("corrupt-producer", &clean, Ok(()), unproved, unproved);
    w.write("app/src/laws.miz", laws);

    let unresolved = with_prefix(
        &set_prefix.replace("SameDef, AllSame", "Lost, AllSame"),
        "(same v,v) by AllSame",
    );
    assert_eq!(w.check(&unresolved).unwrap_err(), "name.unresolved: Lost");
    println!("T3 unresolved source={unresolved:?} references=name.unresolved: Lost");
    w.write(
        "app/src/laws.miz",
        &laws.replace("theorem AllSame", "private theorem AllSame"),
    );
    assert_eq!(w.check(&clean).unwrap_err(), "name.private: AllSame");
    println!("T3 private source={clean:?} references=name.private: AllSame");
}

fn algorithm_id<'a>(graph: &'a ModuleResolver, name: &str) -> &'a SymbolId {
    let (_, env) = graph.source(graph.entry()).unwrap();
    env.symbols()
        .iter()
        .find(|s| {
            s.kind() == mizar_resolve::env::SymbolKind::Algorithm && s.primary_spelling() == name
        })
        .unwrap()
        .symbol()
}

// #245, EN §11.1.6. Original nullary definition from Formal 05252518,
// formal/fol/syntax.miz L8-10. Reduced client, no execution claim.
#[test]
fn nullary_set_use_keeps_each_source_and_provider() {
    use mizar_checker::source_sequent::inspect_nullary_set_use;
    let w = Workspace::new();
    let provider = "definition
  func FolZeroDef: fol_zero -> set equals {};
end;";
    let client = "import .syntax;
definition let V, C0, records, limit be set;
  algorithm ec_rup(V, C0, records, limit) -> set do
    var M := fol_zero;
    var i := fol_zero;
    return M;
  end;
end;";
    w.write("app/src/syntax.miz", provider);
    let graph = predicate_client(&w, client);
    let owner = algorithm_id(&graph, "ec_rup");
    let refs = check_module_references(&graph).unwrap();
    let uses = refs
        .iter()
        .map(|(_, r)| inspect_nullary_set_use(&graph, snapshot(), owner, r.site().node()).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(uses.len(), 2);
    let visible = graph.imports().visible_symbols().unwrap();
    let [(_, _, row, _)] = visible.as_slice() else {
        panic!("expected one visible functor")
    };
    assert_eq!(uses[0].target.symbol().local().as_str(), row.origin_id);
    for (item, (offset, text)) in uses.iter().zip(client.match_indices("fol_zero")) {
        assert_eq!(item.algorithm, owner);
        assert_eq!(item.source_hash, hash_text(client));
        assert_eq!(item.definition_hash, hash_text(provider));
        assert_eq!(item.result, BuiltinId::language_core("set").unwrap());
        assert_eq!(item.target.symbol().module().path().as_str(), "syntax");
        assert_eq!(item.target.kind(), mizar_resolve::env::SymbolKind::Functor);
        assert_eq!(item.site.range().start, offset);
        assert_eq!(item.site.range().end, offset + text.len());
        let def = item.definition_range;
        assert!(provider[def.start..def.end].contains("FolZeroDef"));
    }
    assert_eq!(uses[0].target.symbol(), uses[1].target.symbol());
    assert_ne!(uses[0].site.node(), uses[1].site.node());
}

#[test]
fn nullary_set_use_binds_the_owner_and_rechecks_the_source() {
    use mizar_checker::source_sequent::inspect_nullary_set_use;
    let w = Workspace::new();
    let provider = "definition func Elem: elem -> set equals {}; end;";
    w.write("app/src/provider.miz", provider);
    w.write("app/src/facade.miz", "import .provider as P; export P;");
    let graph = predicate_client(
        &w,
        "import .facade as F;
        definition let x be set; algorithm first(x) -> set do return F.elem; end; end;
        definition let x be set; algorithm second(x) -> set do return F.elem; end; end;",
    );
    let owner = algorithm_id(&graph, "first");
    let refs = check_module_references(&graph).unwrap();
    let sites = refs
        .iter()
        .map(|(_, r)| r.site().node())
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    let inspect = |i: usize| inspect_nullary_set_use(&graph, snapshot(), owner, sites[i]);
    assert_eq!(
        inspect(0).unwrap().target.symbol().module().path().as_str(),
        "provider"
    );
    assert!(inspect(1).is_err());
    w.write("app/src/provider.miz", &provider.replace("{}", "{{}}"));
    assert!(inspect(0).is_err());
}

#[test]
fn nullary_set_use_keeps_lexical_reads_and_execution_separate() {
    use mizar_checker::source_sequent::inspect_nullary_set_use;
    use mizar_syntax::SurfaceNodeKind as K;
    let w = Workspace::new();
    w.write(
        "app/src/ops.miz",
        "definition func Elem: elem -> set equals {}; end;",
    );
    let client = "import .ops as Ops;
        definition let x be set; algorithm run(x) -> set do
        var y := Ops.elem; return x; end; end;";
    let graph = predicate_client(&w, client);
    let (source, _) = graph.source(graph.entry()).unwrap();
    let owner = algorithm_id(&graph, "run");
    let refs = check_module_references(&graph).unwrap();
    let external = refs.iter().next().unwrap().1.site().node();
    let start = client.rfind('x').unwrap();
    let (local, _) = source.arena().iter().find(|(_, n)| {
        n.kind() == &K::TermReference
            && matches!(n.origin().anchor(), mizar_session::SourceAnchor::Range(range) if range.start == start)
    }).unwrap();
    assert!(inspect_nullary_set_use(&graph, snapshot(), owner, local).is_err());
    assert!(inspect_nullary_set_use(&graph, snapshot(), owner, external).is_ok());
    assert_eq!(
        mizar_core::elaborator::lower_set_module(&graph, &[]).unwrap_err(),
        "algorithms.unsupported_source_types"
    );
}

#[test]
fn nullary_set_use_rejects_object_results_and_applications() {
    use mizar_checker::source_sequent::inspect_nullary_set_use;
    let w = Workspace::new();
    w.write(
        "app/src/ops.miz",
        "definition func Obj: obj -> object equals {}; end;
        definition let x be set; func Keep: keep(x) -> set equals x; end;",
    );
    let graph = predicate_client(
        &w,
        "import .ops;
        definition let x be set; algorithm read_both(x) -> object do
        var y := keep(x); return obj; end; end;",
    );
    let owner = algorithm_id(&graph, "read_both");
    let refs = check_module_references(&graph).unwrap();
    assert_eq!(refs.iter().count(), 2);
    for (_, reference) in refs.iter() {
        assert!(
            inspect_nullary_set_use(&graph, snapshot(), owner, reference.site().node()).is_err()
        );
    }
}

const PREFIX: &str = "import .ops;
definition
  let V, C0, records, limit be set;
  algorithm scan(V, C0, records, limit) -> set do
    if C0 = records do return limit; end;
    var M := zero;
    var i := zero;
    while i in limit do
      const C := fetch(C0, i);
      if C = V do return i; end;
      if C = records do return limit; end;
      M := store(M, next_i(i), C);
      i := next_i(i);
    end;
    var high := limit;
    var Z := {fetch(high, M)};
    return Z;
  end;
end;";

// Synthetic signatures. No implementation, proof or runtime is selected.
fn prefix_client(w: &Workspace, text: &str) -> ModuleResolver {
    w.write(
        "app/src/ops.miz",
        "definition func Zero: zero -> set equals {}; end;
    definition let x be set; func Step: next_i(x) -> set equals {x}; end;
    definition let x, y be set; func Fetch: fetch(x,y) -> set equals x; end;
    definition let x, y, z be set; func Store: store(x,y,z) -> set equals z; end;",
    );
    predicate_client(w, text)
}

#[test]
fn prefix_inspection_tracks_order_scopes_and_back_edge() {
    use mizar_checker::source_sequent::prefix::{Exit, inspect};
    use mizar_session::SourceAnchor;
    use mizar_syntax::SurfaceNodeKind as K;
    let w = Workspace::new();
    for reversed in [false, true] {
        let text = if reversed {
            PREFIX.replace(
                "M := store(M, next_i(i), C);\n      i := next_i(i);",
                "i := next_i(i);\n      M := store(M, next_i(i), C);",
            )
        } else {
            PREFIX.to_owned()
        };
        let g = prefix_client(&w, &text);
        let src = g.source(g.entry()).unwrap().0;
        let fragment = |id| {
            let SourceAnchor::Range(r) = src.arena().node(id).unwrap().origin().anchor() else {
                panic!()
            };
            &text[r.start..r.end]
        };
        let next = src
            .arena()
            .iter()
            .find(|(id, n)| {
                n.kind() == &K::ReturnStatement && fragment(*id).starts_with("return Z")
            })
            .unwrap()
            .0;
        let owner = algorithm_id(&g, "scan");
        let flow = inspect(&g, snapshot(), owner, next).unwrap();
        assert_eq!(flow.source_hash, hash_text(&text));
        assert_eq!(
            flow.parameters
                .iter()
                .copied()
                .map(fragment)
                .collect::<Vec<_>>(),
            ["V", "C0", "records", "limit"]
        );
        let blocks = &flow.blocks;
        assert_eq!(blocks.len(), 10);
        for (guard, yes, no) in [(0, 1, 2), (3, 4, 9), (4, 5, 6), (6, 7, 8)] {
            assert!(matches!(blocks[guard].exit,Exit::Branch{yes:y,no:n,..} if y==yes && n==no));
        }
        for ret in [1, 5, 7] {
            assert!(matches!(blocks[ret].exit, Exit::Return(_)));
        }
        assert!(matches!(blocks[2].exit, Exit::Goto(3)));
        assert!(matches!(blocks[8].exit, Exit::Goto(3)));
        assert!(matches!(blocks[9].exit,Exit::ContinueAt(id) if id==next));
        assert_eq!(blocks[8].statements.len(), 2);
        assert_eq!(
            fragment(blocks[8].statements[0]).starts_with("i :="),
            reversed
        );
        let put = flow
            .uses
            .values()
            .find(|u| u.site.spelling() == "store")
            .unwrap();
        assert_eq!(
            put.operands
                .iter()
                .copied()
                .map(fragment)
                .collect::<Vec<_>>(),
            ["M", "next_i(i)", "C"]
        );
        assert_eq!(
            flow.bindings
                .iter()
                .filter(|(id, b)| fragment(**id) == "C" && fragment(**b).starts_with("C :="))
                .count(),
            3
        );
    }
}

#[test]
fn prefix_inspection_rejects_bad_bindings_and_wrong_types() {
    use mizar_checker::source_sequent::prefix::inspect;
    use mizar_syntax::SurfaceNodeKind as K;
    let w = Workspace::new();
    for (from, to) in [
        ("var high := limit", "var high := C"),
        ("i := next_i(i)", "C := next_i(i)"),
        ("var i := zero", "var i := i"),
        ("next_i(i)", "next_i(i,M)"),
        ("scan(V, C0", "scan(C0, V"),
        ("limit be set", "limit be object"),
    ] {
        let text = PREFIX.replace(from, to);
        assert_ne!(text, PREFIX);
        let g = prefix_client(&w, &text);
        let src = g.source(g.entry()).unwrap().0;
        let next=src.arena().iter().find(|(_,n)|n.kind()==&K::ReturnStatement && matches!(n.origin().anchor(),mizar_session::SourceAnchor::Range(r) if text[r.start..].starts_with("return Z"))).unwrap().0;
        assert!(
            inspect(&g, snapshot(), algorithm_id(&g, "scan"), next).is_err(),
            "{to}"
        );
    }
}

fn collection_sites(text: &str) -> Vec<(usize, Option<usize>)> {
    use mizar_session::SourceAnchor;
    use mizar_syntax::SurfaceNodeKind as K;
    let w = Workspace::new();
    let g = predicate_client(&w, text);
    let arena = g.source(g.entry()).unwrap().0.arena();
    let range = |id| {
        let SourceAnchor::Range(r) = arena.node(id).unwrap().origin().anchor() else {
            panic!()
        };
        r.start..r.end
    };
    let mut sites = Vec::new();
    for (id, n) in arena.iter() {
        if n.kind() == &K::TermReference && &text[range(id)] == "l" {
            let binder = g.source_collection_binder(g.entry(), id).unwrap();
            sites.push((
                range(id).start,
                binder.map(|b| {
                    assert_eq!(&text[range(b)], "l");
                    range(b).start
                }),
            ));
        }
    }
    sites.sort();
    sites
}

#[test]
fn source_collection_scope_body_only() {
    let text = "definition let C be set; algorithm scan(C) -> set do for l in C do const x := l; end; return l; end; end;";
    assert_eq!(
        collection_sites(text),
        vec![
            (text.find("l;").unwrap(), Some(text.find("l in C").unwrap())),
            (text.rfind("l;").unwrap(), None)
        ]
    );
}

#[test]
fn source_collection_scope_shadows_outer_only_inside_body() {
    let text = "definition let C be set; algorithm scan(C) -> set do var l := C; const a := l; for l in C do const b := l; end; return l; end; end;";
    let sites = collection_sites(text);
    let offsets = text.match_indices("l;").map(|(i, _)| i).collect::<Vec<_>>();
    assert_eq!(
        sites,
        vec![
            (offsets[0], None),
            (offsets[1], Some(text.find("l in C").unwrap())),
            (offsets[2], None)
        ]
    );
}

#[test]
fn source_collection_scope_nested_same_name_restores_outer() {
    let text = "definition let C be set; algorithm scan(C) -> set do for l in C do const a := l; for l in C do const b := l; end; const c := l; end; return l; end; end;";
    let outer = text.find("l in C").unwrap();
    let inner = text.rfind("l in C").unwrap();
    let uses = text.match_indices("l;").map(|(i, _)| i).collect::<Vec<_>>();
    assert_ne!(outer, inner);
    assert_eq!(
        collection_sites(text),
        vec![
            (uses[0], Some(outer)),
            (uses[1], Some(inner)),
            (uses[2], Some(outer)),
            (uses[3], None),
        ]
    );
}

fn reject_outer_collection_capture(fragment: &str, offset: usize) {
    let text = format!(
        "definition let C be set; algorithm scan(C) -> set do for l in C do {fragment} const keep := l; end; return C; end; end;"
    );
    check_collection_pair(
        &text,
        text.find(fragment).unwrap() + offset,
        text.rfind("l;").unwrap(),
    );
}

fn check_collection_pair(text: &str, rejected: usize, outer: usize) {
    use mizar_session::SourceAnchor;
    use mizar_syntax::SurfaceNodeKind as K;
    let w = Workspace::new();
    let g = predicate_client(&w, text);
    let arena = g.source(g.entry()).unwrap().0.arena();
    let start = |id| {
        let SourceAnchor::Range(r) = arena.node(id).unwrap().origin().anchor() else {
            panic!()
        };
        r.start
    };
    let lookup = |offset| {
        let (id, _) = arena
            .iter()
            .find(|(id, n)| n.kind() == &K::TermReference && start(*id) == offset)
            .unwrap();
        g.source_collection_binder(g.entry(), id)
    };
    assert_eq!(lookup(rejected), Err("name.unsupported-scope".to_owned()));
    assert_eq!(lookup(outer).unwrap().map(start), text.find("l in C"));
}

#[test]
fn source_collection_boundary_inner_invariant() {
    reject_outer_collection_capture(
        "for l in C do invariant l in C; break; end;",
        "for l in C do invariant ".len(),
    );
}

#[test]
fn source_collection_boundary_comprehension() {
    reject_outer_collection_capture("const x := {l where l is set};", "const x := {".len());
}

#[test]
fn source_collection_boundary_binder_body() {
    reject_outer_collection_capture("const f := l |-> l;", "const f := l |-> ".len());
}

#[test]
fn source_collection_boundary_proof_local() {
    reject_outer_collection_capture(
        "assert C = C proof set l = C; thus l = C; end;",
        "assert C = C proof set l = C; thus ".len(),
    );
}

#[test]
fn source_collection_boundary_annotated_prior() {
    use mizar_session::SourceAnchor;
    use mizar_syntax::SurfaceNodeKind as K;
    let text = "definition let C be set; algorithm scan(C) -> set do for l in C do if C = C do @show_thesis const l := l; const x := l; else const y := l; end; const keep := l; end; return C; end; end;";
    let w = Workspace::new();
    let g = predicate_client(&w, text);
    let arena = g.source(g.entry()).unwrap().0.arena();
    assert!(
        arena
            .iter()
            .any(|(_, n)| n.kind() == &K::AnnotatedAlgorithmStatement)
    );
    let start = |id| {
        let SourceAnchor::Range(r) = arena.node(id).unwrap().origin().anchor() else {
            panic!()
        };
        r.start
    };
    let sites = text
        .match_indices("l;")
        .map(|(offset, _)| {
            let (id, _) = arena
                .iter()
                .find(|(id, n)| n.kind() == &K::TermReference && start(*id) == offset)
                .unwrap();
            g.source_collection_binder(g.entry(), id)
                .unwrap()
                .map(start)
        })
        .collect::<Vec<_>>();
    let outer = Some(text.find("l in C").unwrap());
    assert_eq!(sites, [outer, None, outer, outer]);
}
