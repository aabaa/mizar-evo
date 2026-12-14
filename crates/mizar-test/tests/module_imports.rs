//! Real locked Cargo inputs for EN §§11.2–4, 12.1–6 and 23.2–5.
use mizar_artifact::{module_summary::module_summary_json, store::CanonicalJson};
use mizar_build::planner::read_cargo_workspace;
use mizar_checker::source_sequent::check_module_references;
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
        ModuleResolver::load(
            &WorkspaceRoot::new(self.root.join("app").to_str().unwrap()),
            &self.entry,
            hash_text(expected),
            BuildSnapshotId::from_published_schema_str(&format!(
                "mizar-session-build-snapshot-v1:{}",
                "04".repeat(32)
            ))
            .unwrap(),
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
