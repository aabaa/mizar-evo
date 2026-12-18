//! D8 opt-in probe. Run the compiled bench with NEW_FIXTURE DECLARATIONS ASSERTS MODE.
//! Outputs JSONL; setup/load, split Checker/Kernel, and whole Proof calls are
//! distinct measurements. No ATP, cache, publication or executable admission.
use std::{collections::BTreeMap, fs, path::PathBuf, process::Command, time::Instant};

use mizar_build::planner::read_cargo_workspace;
use mizar_checker::source_sequent::{check_assertion_instance, check_source_definitions};
use mizar_proof::policy::VerifierPolicy;
use mizar_resolve::{imports::ModuleResolver, resolved_ast::ModuleId};
use mizar_session::{
    BuildSnapshotId, InMemorySessionIdAllocator, ModulePath, SourceAnchor, WorkspaceRoot, hash_text,
};
use serde_json::json;

fn main() {
    let mut args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.last().is_some_and(|arg| arg == "--bench") {
        args.pop();
    }
    if args.is_empty() {
        return;
    }
    assert_eq!(args.len(), 4, "NEW_FIXTURE DECLARATIONS ASSERTS MODE");
    let mode = args[3].as_str();
    assert!(["controls", "unchanged", "local", "dependency"].contains(&mode));
    let root = PathBuf::from(&args[0]);
    let declarations = args[1].parse::<usize>().unwrap();
    let assertions = args[2].parse::<usize>().unwrap();
    assert!(declarations >= 3 && assertions > 0 && !root.exists());
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/lib.rs"), "").unwrap();
    fs::write(root.join("Cargo.toml"), "[package]\nname=\"d8\"\nversion=\"0.1.0\"\nedition=\"2024\"\n[package.metadata.mizar]\nedition=\"2026\"\n").unwrap();
    assert!(
        Command::new(env!("CARGO"))
            .current_dir(&root)
            .args(["generate-lockfile", "--offline"])
            .status()
            .unwrap()
            .success()
    );
    let workspace = WorkspaceRoot::new(root.to_str().unwrap());
    let packages = read_cargo_workspace(&workspace, &"0.1.0".parse().unwrap()).unwrap();
    let package = packages.values().find(|p| p.workspace_member).unwrap();
    let entry = ModuleId::new(package.package_id.clone(), ModulePath::new("client"));
    let producer_module = ModuleId::new(package.package_id.clone(), ModulePath::new("laws"));
    let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        "04".repeat(32)
    ))
    .unwrap();
    let policy = VerifierPolicy::release();
    let mut producer = String::from(
        "definition let a,b be set; func First: first(a,b) -> set equals a; func Last: last_of(a,b) -> set equals b; end;\ndefinition let x be set;\n",
    );
    for i in 0..declarations - 3 {
        producer.push_str(&format!("func F{i}: f{i}(x) -> set equals x;\n"));
    }
    producer.push_str(
        "end;\ntheorem Same: for x being set holds first(x,x) = last_of(x,x) by First, Last;\n",
    );
    let mut client = String::from(
        "import .laws as L;\ndefinition let x,y be set; algorithm run(x,y) -> set do\n",
    );
    for _ in 0..assertions {
        client.push_str("assert first(x,x) = last_of(x,x) by L.Same;\n");
    }
    client.push_str("return x; end; end;\n");
    fs::write(root.join("src/laws.miz"), &producer).unwrap();
    fs::write(root.join("src/client.miz"), &client).unwrap();
    let load = |text: &str| {
        ModuleResolver::load(
            &workspace,
            &entry,
            hash_text(text),
            snapshot,
            &InMemorySessionIdAllocator::new(),
            &BTreeMap::new(),
        )
        .unwrap()
    };
    let started = Instant::now();
    let mut graph = load(&client);
    let initial_load_ns = started.elapsed().as_nanos();
    println!(
        "{}",
        json!({"phase":"load", "mode":"cold", "ns":initial_load_ns,
        "declarations":declarations, "assertions":assertions})
    );

    // Each generated assertion occupies one line. Derive its byte range from
    // this client, since the false goal's <> also shifts every later site.
    let sites = |g: &ModuleResolver, text: &str| {
        let mut ranges = BTreeMap::new();
        for (start, _) in text.match_indices("assert ") {
            let end = start + text[start..].find('\n').unwrap();
            ranges.insert((start, end), None);
        }
        assert_eq!(ranges.len(), assertions);
        let (source, _) = g.source(g.entry()).unwrap();
        for (id, node) in source.arena().iter() {
            if let SourceAnchor::Range(r) = node.origin().anchor()
                && let Some(site) = ranges.get_mut(&(r.start, r.end))
            {
                assert!(site.replace(id).is_none(), "ambiguous assertion range");
            }
        }
        ranges
            .into_values()
            .map(|site| site.expect("missing assertion range"))
            .collect::<Vec<_>>()
    };

    // Establish one real positive before growing the matrix. A false selected
    // assertion and a false imported theorem must both fail at the Kernel.
    mizar_proof::status::check_assertion_instance(
        &graph,
        snapshot,
        &policy,
        sites(&graph, &client)[0],
    )
    .unwrap();
    if mode == "controls" {
        let bad = client.replacen(
            "assert first(x,x) = last_of(x,x)",
            "assert first(x,x) <> last_of(x,x)",
            1,
        );
        fs::write(root.join("src/client.miz"), &bad).unwrap();
        let negative = load(&bad);
        assert_eq!(
            mizar_proof::status::check_assertion_instance(
                &negative,
                snapshot,
                &policy,
                sites(&negative, &bad)[0]
            )
            .unwrap_err(),
            "kernel.theorem.unproved"
        );
        fs::write(root.join("src/client.miz"), &client).unwrap();
        fs::write(
            root.join("src/laws.miz"),
            producer.replace(
                "first(x,x) = last_of(x,x) by First, Last",
                "first(x,x) <> last_of(x,x) by First, Last",
            ),
        )
        .unwrap();
        let negative = load(&client);
        assert_eq!(
            mizar_proof::status::check_assertion_instance(
                &negative,
                snapshot,
                &policy,
                sites(&negative, &client)[0]
            )
            .unwrap_err(),
            "kernel.theorem.unproved"
        );
        fs::write(root.join("src/laws.miz"), &producer).unwrap();
        println!(
            "{}",
            json!({"phase":"controls", "positive":true, "false_goal":true, "false_dependency":true})
        );

        return;
    }

    {
        let started = Instant::now();
        if mode != "unchanged" {
            if mode == "local" {
                client = client.replacen(
                    "assert first(x,x) = last_of(x,x)",
                    "assert first(y,y) = last_of(y,y)",
                    1,
                );
                fs::write(root.join("src/client.miz"), &client).unwrap();
            } else {
                // Alpha-rename the cited theorem's binder; preserve its truth.
                producer = producer.replace(
                    "theorem Same: for x being set holds first(x,x) = last_of(x,x) by First, Last;",
                    "theorem Same: for y being set holds first(y,y) = last_of(y,y) by First, Last;",
                );
                fs::write(root.join("src/laws.miz"), &producer).unwrap();
            }
            assert!(
                graph.current_interface(snapshot).is_none(),
                "old graph must be stale"
            );
            graph = load(&client);
        }
        let edit_stale_check_reload_ns = started.elapsed().as_nanos();
        let started = Instant::now();
        let (source, symbols) = graph.source(&producer_module).unwrap();
        let definitions = check_source_definitions(source, symbols).unwrap();
        let definition_ns = started.elapsed().as_nanos();
        assert_eq!(definitions.items().len(), declarations);
        let started = Instant::now();
        mizar_kernel::checker::check_definitions(&definitions).unwrap();
        let definition_kernel_ns = started.elapsed().as_nanos();
        println!(
            "{}",
            json!({"phase":"definitions", "scope":"producer-local", "mode":mode, "edit_stale_check_reload_ns":edit_stale_check_reload_ns,
            "checker_ns":definition_ns, "kernel_ns":definition_kernel_ns, "items":definitions.items().len()})
        );
        for (index, site) in sites(&graph, &client).into_iter().enumerate() {
            let started = Instant::now();
            let sequence = check_assertion_instance(&graph, site).unwrap();
            let checker_ns = started.elapsed().as_nanos();
            let imported_items = sequence
                .items()
                .iter()
                .filter(|i| i.symbol.module() != graph.entry())
                .count();
            let started = Instant::now();
            mizar_kernel::checker::check_definitions(&sequence).unwrap();
            let kernel_ns = started.elapsed().as_nanos();
            let started = Instant::now();
            mizar_proof::status::check_assertion_instance(&graph, snapshot, &policy, site).unwrap();
            let proof_ns = started.elapsed().as_nanos();
            println!(
                "{}",
                json!({"phase":"assertion", "mode":mode, "index":index,
                "checker_ns":checker_ns, "kernel_ns":kernel_ns, "proof_ns":proof_ns,
                "imported_items":imported_items})
            );
        }
    }
}
