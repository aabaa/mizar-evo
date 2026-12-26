"""Test post-lowering read redirects and clause swaps without a Core mutation API.

Run python3 tests/isolated/algorithm_core_reads.py [git-tree] from the repo.
"""
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile


MUTATOR = """
impl CoreIr {
    pub fn change_declaration(&mut self, change: &str, foreign: &Self) {
        let alg = self.algorithms.get_mut(CoreAlgorithmId::new(0)).unwrap();
        match change {
            "owner" => {
                let other = &foreign.algorithms.iter().next().unwrap().1.symbol;
                assert_ne!(&alg.symbol, other);
                alg.symbol = other.clone();
                self.items.get_mut(alg.item).unwrap().symbol = other.clone();
            }
            "termination" => alg.declared_terminating = !alg.declared_terminating,
            "ghost" | "role" => {
                let CoreAlgorithmStmtKind::Let { ghost, binder, .. } =
                    &mut self.algorithm_statements.get_mut(alg.statements[0]).unwrap().kind
                    else { panic!() };
                if change == "ghost" { *ghost = !*ghost; }
                else { binder.role = if binder.role.as_str() == "local:var" {
                    "local:const"
                } else { "local:var" }.into(); }
            }
            text => {
                let tree = self.algorithm_source.as_ref().unwrap();
                let mut nodes = tree.iter().map(|(_, n)| n.clone()).collect::<Vec<_>>();
                let fragment = format!("text: {text:?}");
                let token = nodes.iter_mut().rev().find(|n| n.kind.as_str().contains(&fragment)).unwrap();
                let replacement = match text { "0" => "1", "object" => "set", _ => "other" };
                token.kind = token.kind.as_str().replace(&fragment, &format!("text: {replacement:?}")).into();
                self.algorithm_source = Some(mizar_checker::typed_ast::TypedArena::try_new(tree.root(), nodes).unwrap());
            }
        }
    }

    pub fn redirect_read(&mut self, index: usize, offset: usize) {
        let row = self.terms.get_mut(CoreTermId::new(index)).unwrap();
        assert!(matches!(row.source.anchor, CoreSourceAnchor::SourceRange(r) if r.start == offset));
        assert_eq!(row.kind, CoreTermKind::Var(CoreVarId::new(1)));
        row.kind = CoreTermKind::Var(CoreVarId::new(0));
    }

    pub fn swap_ensures(&mut self) {
        self.algorithms.get_mut(CoreAlgorithmId::new(0)).unwrap().contracts.ensures.swap(0, 1);
    }

    pub fn strip_statement_not(&mut self) {
        let first = self.algorithms.get(CoreAlgorithmId::new(0)).unwrap().statements[0];
        let root = match &mut self.algorithm_statements.get_mut(first).unwrap().kind {
            CoreAlgorithmStmtKind::Assert { formula } => formula,
            CoreAlgorithmStmtKind::If { condition, .. } => condition,
            _ => panic!(),
        };
        let CoreFormulaKind::Not(inner) = self.formulas.get(*root).unwrap().kind else { panic!() };
        assert_eq!(root.index() + 1, self.formulas.len());
        Arc::make_mut(&mut self.formulas.entries).pop();
        self.source_map.formula_sources.remove(root).unwrap();
        *root = inner;
    }

    pub fn swap_return_keys(&mut self) {
        let returns = self.algorithm_statements.iter()
            .filter(|(_, s)| matches!(s.kind, CoreAlgorithmStmtKind::Return(_)))
            .map(|(id, s)| (id, s.source.provenance.clone())).collect::<Vec<_>>();
        let [(a, left), (b, right)] = returns.as_slice() else { panic!() };
        assert_ne!(left, right);
        for (id, keys) in [(*a, right), (*b, left)] {
            let row = self.algorithm_statements.get_mut(id).unwrap();
            row.source.provenance = keys.clone();
            self.source_map.algorithm_sources.insert(id, row.source.clone());
        }
    }

    pub fn change_edges(&mut self, change: &str) {
        use mizar_checker::typed_ast::TypedArena;
        let tree = self.algorithm_source.as_ref().unwrap();
        let mut nodes = tree.iter().map(|(_, n)| n.clone()).collect::<Vec<_>>();
        let owner = nodes.iter_mut().find(|n| n.kind.as_str() == "AlgorithmDefinition").unwrap();
        let edges = &mut owner.children;
        let first = edges.iter().position(|id| tree.node(*id).unwrap().kind.as_str()
            == "AlgorithmEnsuresClause").unwrap();
        match change {
            "swap" => edges.swap(first, first + 1),
            "detach" => { edges.remove(first + 1); }
            "duplicate" => edges[first + 1] = edges[first],
            "reverse" => nodes.iter_mut().find(|n| n.kind.as_str()
                == "BuiltinPredicateApplication").unwrap().children.reverse(),
            _ => panic!(),
        }
        self.algorithm_source = Some(TypedArena::try_new(tree.root(), nodes).unwrap());
    }
}
"""

TEST = """
#[test]
fn native_algorithm_rejects_post_lowering_redirects() {
    use mizar_core::core_ir::{CoreTermKind::Var, CoreVarId};
    use mizar_vc::{
        generator::{ALGORITHM_GENERATION_V2, ALGORITHM_VC_V2, generate_source_algorithm_postconditions},
        vc_ir::{GenerationSchemaVersion, PremiseRef, VcFormulaRef, VcGeneratedFormulaShape as Shape,
                VcProgramValue, VcSchemaVersion, VcStatus},
    };
    for (case, offset, index, text) in [
        ("diff", 93, 4, "definition let x,y be object; algorithm project(x,y) -> object ensures result = x do  return y; end; end;"),
        ("clause", 80, 3, "definition let x,y be object; algorithm project(x,y) -> object ensures result = y do  return x; end; end;"),
        ("init", 94, 4, "definition let x,y be object; algorithm project(x,y) -> object ensures result = x do var z := y; return z; end; end;"),
    ] {
        let fixture = Fixture::new(text.as_bytes());
        let ids = InMemorySessionIdAllocator::new();
        let snapshots = SnapshotRegistry::new();
        let (_, submission, adapter, handle, _) =
            native_disk_frontend_record_submission(&fixture, &ids, &snapshots, 0);
        let (_, source) = native_disk_lookup_context(&submission, &ids);
        let retained = adapter.publisher().storage().get(&handle).unwrap();
        let ast = retained.ast.as_ref().unwrap();
        let module = ResolverModuleId::new(PackageId::new("alpha"), ModulePath::new("main"));
        let core = genuine_algorithm_core(ast, &module);
        let generate = |c| generate_source_algorithm_postconditions(c, source.snapshot,
            &GenerationSchemaVersion::new(ALGORITHM_GENERATION_V2), &VcSchemaVersion::new(ALGORITHM_VC_V2));
        let set = generate(&core).unwrap();
        let [vc] = set.vcs() else { panic!() };
        assert_eq!(vc.status, VcStatus::Open);
        let entries = vc.local_context.entries();
        let (_, algorithm) = core.algorithms().iter().next().unwrap();
        assert_eq!(vc.premises.len(), if case == "init" { 4 } else { 2 });
        for (i, param) in algorithm.params.iter().enumerate() {
            assert_eq!(param.var.index(), i);
            assert_eq!(entries[i].formula, param.ty_guard.map(VcFormulaRef::Core));
            assert_eq!(vc.premises[i], PremiseRef::LocalContext(entries[i].id));
        }
        let shape = |formula| {
            let VcFormulaRef::Generated(id) = formula else { panic!() };
            &set.generated_formulas()[id.index()].shape
        };
        let mut altered = genuine_algorithm_core(ast, &module);
        assert_eq!(altered, core);
        altered.redirect_read(index, offset);
        let (x, y) = (CoreVarId::new(0), CoreVarId::new(1));
        if case == "init" {
            let z = VcProgramValue { var: CoreVarId::new(3), definition: Some(algorithm.statements[0]) };
            let equality = |var| Shape::ProgramEquals { left: z, right: VcProgramValue { var, definition: None } };
            assert_eq!(*shape(entries[2].formula.unwrap()), equality(y));
            assert_eq!(*shape(vc.goal), equality(x));
        } else {
            let Shape::Equals { left, right } = *shape(vc.goal) else { panic!() };
            let operands = |c: &mizar_core::core_ir::CoreIr| {
                [left, right].map(|id| c.terms().get(id).unwrap().kind.clone())
            };
            assert_eq!(operands(&core), if case == "diff" { [Var(y), Var(x)] } else { [Var(x), Var(y)] });
            // In particular, the very same clause term ID now denotes x.
            assert_eq!(operands(&altered), [Var(x), Var(x)]);
        }
        assert_eq!(generate(&altered).unwrap_err(), "algorithms.postcondition.unsupported_core");
        let save = |c| mizar_driver::native_algorithm_core_storage_bytes(ast, &module, c).unwrap();
        assert!(save(&core).is_some());
        assert!(save(&altered).is_none());
        eprintln!("{case} offset={offset} term={index}: intact Open, redirect refused by generation and replay");
    }
    let mut foreign = None;
    for (owner, params, clause, declaration, seeds) in [
        ("grain", "x,y", "x", "", 2),
        ("shore", "x,y", "x", "ghost var t := y;", 3),
        ("shore", "x,y", "x", "var t := y;", 2),
        ("shore", "x,y", "x", "const t := y;", 2),
        ("shore", "", "0", "", 2),
    ] {
        let inputs = if params.is_empty() { "" } else { "let x,y be object;" };
        let text = format!("definition {inputs} algorithm {owner}({params}) -> object ensures result = {clause} do {declaration} return {clause}; end; end;");
        let fixture = Fixture::new(text.as_bytes());
        let ids = InMemorySessionIdAllocator::new();
        let snapshots = SnapshotRegistry::new();
        let (_, submission, adapter, handle, _) =
            native_disk_frontend_record_submission(&fixture, &ids, &snapshots, 0);
        let (_, source) = native_disk_lookup_context(&submission, &ids);
        let retained = adapter.publisher().storage().get(&handle).unwrap();
        let module = ResolverModuleId::new(PackageId::new("alpha"), ModulePath::new("main"));
        let core = genuine_algorithm_core(retained.ast.as_ref().unwrap(), &module);
        let generate = |c: &mizar_core::core_ir::CoreIr| generate_source_algorithm_postconditions(c, source.snapshot,
            &GenerationSchemaVersion::new(ALGORITHM_GENERATION_V2), &VcSchemaVersion::new(ALGORITHM_VC_V2));
        let set = generate(&core).unwrap();
        assert_eq!(set.vcs().len(), 1);
        assert_eq!(set.seed_accounting().len(), seeds);
        if owner == "grain" { foreign = Some(core); continue; }
        let mut changes = vec!["owner", "termination", "object", "return", "ensures", "shore"];
        if params.is_empty() { changes.push("0"); }
        else { changes.extend(["role", "ghost", "t", ":="]); }
        for change in changes {
            let mut altered = core.clone();
            altered.change_declaration(change, foreign.as_ref().unwrap());
            assert_eq!(generate(&altered).unwrap_err(), "algorithms.postcondition.unsupported_core", "{change} {text}");
        }
    }
    for body in ["assert not x = x; return y;", "if not x = y do return x; else return y; end;"] {
        let text = format!("definition let x,y be object; algorithm ridge(x,y) -> object ensures result = x do {body} end; end;");
        let fixture = Fixture::new(text.as_bytes());
        let ids = InMemorySessionIdAllocator::new();
        let snapshots = SnapshotRegistry::new();
        let (_, submission, adapter, handle, _) =
            native_disk_frontend_record_submission(&fixture, &ids, &snapshots, 0);
        let (_, source) = native_disk_lookup_context(&submission, &ids);
        let retained = adapter.publisher().storage().get(&handle).unwrap();
        let module = ResolverModuleId::new(PackageId::new("alpha"), ModulePath::new("main"));
        let mut core = genuine_algorithm_core(retained.ast.as_ref().unwrap(), &module);
        let generate = |c: &mizar_core::core_ir::CoreIr| generate_source_algorithm_postconditions(c, source.snapshot,
            &GenerationSchemaVersion::new(ALGORITHM_GENERATION_V2), &VcSchemaVersion::new(ALGORITHM_VC_V2));
        let set = generate(&core).unwrap();
        assert_eq!(set.vcs().len(), 2);
        assert!(set.vcs().iter().all(|v| v.status == VcStatus::Open));
        core.strip_statement_not();
        assert_eq!(generate(&core).unwrap_err(), "algorithms.postcondition.unsupported_core", "{body}");
    }
    for second in ["y", "x"] {
        let text = format!("definition let x,y be object; algorithm probe(x,y) -> object ensures result = x ensures result = {second} do if x = y do return x; else return y; end; end; end;");
        let fixture = Fixture::new(text.as_bytes());
        let ids = InMemorySessionIdAllocator::new();
        let snapshots = SnapshotRegistry::new();
        let (_, submission, adapter, handle, _) =
            native_disk_frontend_record_submission(&fixture, &ids, &snapshots, 0);
        let (_, source) = native_disk_lookup_context(&submission, &ids);
        let retained = adapter.publisher().storage().get(&handle).unwrap();
        let module = ResolverModuleId::new(PackageId::new("alpha"), ModulePath::new("main"));
        let core = genuine_algorithm_core(retained.ast.as_ref().unwrap(), &module);
        let generate = |c: &mizar_core::core_ir::CoreIr| generate_source_algorithm_postconditions(c, source.snapshot,
            &GenerationSchemaVersion::new(ALGORITHM_GENERATION_V2), &VcSchemaVersion::new(ALGORITHM_VC_V2));
        let set = generate(&core).unwrap();
        assert_eq!(set.vcs().len(), 4);
        for (vc, ordinal) in set.vcs().iter().zip([0, 2, 1, 3]) {
            assert_eq!(vc.status, VcStatus::Open);
            assert_eq!(vc.source.primary.provenance.last().unwrap().key.as_str(),
                       format!("flow-handoff:ensures:{ordinal}"));
        }
        let mut altered = core.clone();
        altered.swap_ensures();
        assert_eq!(generate(&altered).unwrap_err(), "algorithms.postcondition.unsupported_core");
        for change in ["swap", "detach", "duplicate", "reverse", "return-keys"] {
            let mut altered = core.clone();
            if change == "return-keys" {
                altered.swap_return_keys();
            } else {
                altered.change_edges(change);
            }
            assert_eq!(generate(&altered).unwrap_err(), "algorithms.postcondition.unsupported_core", "{change}");
        }
    }
}
"""


if __name__ == "__main__":
    tree = sys.argv[1] if len(sys.argv) > 1 else "HEAD"
    with tempfile.TemporaryDirectory() as directory, tempfile.TemporaryFile() as archive:
        root = Path(directory)
        subprocess.run(["git", "archive", tree], stdout=archive, check=True)
        archive.seek(0)
        with tarfile.open(fileobj=archive) as files:
            files.extractall(root, members=(f for f in files if f.name != "target"), filter="data")
        with (root / "crates/mizar-core/src/core_ir.rs").open("a") as core:
            core.write(MUTATOR)
        with (root / "crates/mizar-driver/tests/source_load/native_algorithm.rs").open("a") as driver:
            driver.write(TEST)
        subprocess.run(["cargo", "test", "--locked", "-p", "mizar-driver", "--test", "source_load",
                        "native_algorithm_rejects_post_lowering_redirects", "--", "--nocapture"],
                       cwd=root, check=True)
