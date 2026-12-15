//! Outer Cargo staging prototype for a local Boolean computation module.
use mizar_build::{
    cancel::CancellationSignal,
    planner::{default_runtime_hash, read_cargo_workspace},
};
use mizar_checker::{
    type_checker::check_source_boolean_algorithm_types,
    typed_ast::{TypedArena, TypedNode, TypedNodeId},
};
use mizar_driver::{cli::CliExitCode, runtime::BooleanRuntime};
use mizar_proof::policy::VerifierPolicy;
use mizar_resolve::{
    imports::ModuleResolver,
    resolved_ast::{ModuleId, SurfaceResolvedArena, TgDeclarationIdentity, builtin_tg_interface},
};
use mizar_session::{
    DiskSourceLoader, InMemorySessionIdAllocator, ModulePath, SessionIdAllocator, SnapshotRegistry,
    SourceInput, SourceOriginInput, ToolchainInfo, WorkspaceRoot, hash_text, normalize_source_path,
};
use mizar_vc::generator::{check_source_boolean_algorithm, check_source_boolean_foundation};
use std::{
    env, fs,
    os::unix::fs::DirBuilderExt,
    process::{self, Command, ExitCode},
};

const GENERATED: &str = "MIZAR_GENERATED_RS";

fn main() -> ExitCode {
    let args = env::args_os().skip(1).collect::<Vec<_>>();
    let code = match args.as_slice() {
        [prefix, command, flags @ ..]
            if prefix == "mizar"
                && (command == "check" || command == "build")
                && flags.iter().all(|f| f == "--locked" || f == "--offline")
                && flags.len() <= 2
                && flags.windows(2).all(|pair| pair[0] != pair[1])
                && env::var_os("OUT_DIR").is_none()
                && env::var_os(GENERATED).is_none() =>
        {
            match stage(command == "build") {
                Ok(()) => CliExitCode::Success,
                Err(error) => {
                    eprintln!("cargo mizar: {error}");
                    CliExitCode::BuildFailed
                }
            }
        }
        _ => {
            eprintln!(
                "usage: cargo mizar <check|build> [--locked] [--offline] outside a build script"
            );
            CliExitCode::Usage
        }
    };
    ExitCode::from(code.process_code() as u8)
}

fn stage(build: bool) -> Result<(), Box<dyn std::error::Error>> {
    let root = env::current_dir()?;
    let workspace = WorkspaceRoot::new(root.to_str().ok_or("non-Unicode workspace")?);
    let version = env!("CARGO_PKG_VERSION");
    let toolchain = version.parse()?;
    let inputs = default_runtime_hash(&root, None).ok_or("expected Cargo.toml and Cargo.lock")?;
    let packages = read_cargo_workspace(&workspace, &toolchain)?;
    let mut members = packages.iter().filter(|(_, p)| p.workspace_member);
    let (key, client) = members.next().ok_or("missing Mizar workspace member")?;
    let [file] = client.files.as_slice() else {
        return Err("expected one Mizar source".into());
    };
    if members.next().is_some() || client.root != root || file.source_relative_path.contains('/') {
        return Err("expected one root member and a top-level module".into());
    }
    let dependency = client
        .dependencies
        .get("base")
        .ok_or("missing base dependency")?;
    let base = packages.get(dependency).ok_or("missing base package")?;
    let policy = VerifierPolicy::development();
    let mut sources = Vec::new();
    let module = file
        .source_relative_path
        .strip_suffix(".miz")
        .ok_or("invalid module")?;
    let entry = ModuleId::new(client.package_id.clone(), ModulePath::new(module));
    let boolean = ModuleId::new(base.package_id.clone(), ModulePath::new("boolean"));
    for (package, id) in [(client, &entry), (base, &boolean)] {
        let path = package.root.join(format!("src/{}.miz", id.path().as_str()));
        sources.push((
            DiskSourceLoader::new(&package.root),
            SourceInput {
                package_id: package.package_id.clone(),
                module_path: id.path().clone(),
                normalized_path: normalize_source_path(&package.root, &path)?,
                edition: package.edition.clone(),
                origin: SourceOriginInput::Disk { path },
            },
        ));
    }
    let ids = InMemorySessionIdAllocator::new();
    let registry = SnapshotRegistry::new();
    let (snapshot, _lease, loaded) = registry.load_snapshot(
        ids.next_request_id()?,
        (
            workspace.clone(),
            Vec::new(),
            hash_text(&fs::read_to_string(root.join("Cargo.lock"))?),
            ToolchainInfo::new(version),
            policy.policy_fingerprint().hash(),
        ),
        sources,
    )?;
    let graph = ModuleResolver::load(
        &workspace,
        &entry,
        loaded[0].0.source_hash,
        snapshot.id,
        &ids,
        &Default::default(),
    )?;
    let (library, symbols) = graph
        .source(&boolean)
        .ok_or("missing base.boolean import")?;
    let context = library.source_context().ok_or("missing Base source")?;
    if context.source_hash != loaded[1].0.source_hash {
        return Err("Base source changed".into());
    }
    let project = |source: &SurfaceResolvedArena| {
        TypedArena::try_new(
            Some(TypedNodeId::new(source.arena().root().index())),
            source
                .arena()
                .iter()
                .map(|(id, node)| {
                    TypedNode::new(format!("{:?}", node.kind()), node.origin().anchor().clone())
                        .with_resolved_node(id)
                        .with_children(
                            node.children()
                                .iter()
                                .map(|id| TypedNodeId::new(id.index()))
                                .collect(),
                        )
                })
                .collect(),
        )
        .map_err(|_| "invalid source projection")
    };
    let (_, tg) = builtin_tg_interface().ok_or("missing core")?;
    let member = TgDeclarationIdentity::from_builtin("2026", tg, "core", "in")
        .ok_or("missing membership")?;
    let foundation =
        check_source_boolean_foundation(library, &project(library)?, symbols, &boolean, member)?;
    let (source, symbols) = graph.source(&entry).ok_or("missing entry")?;
    let typed = project(source)?;
    let check = check_source_boolean_algorithm_types(
        source,
        &typed,
        symbols,
        foundation.symbols(),
        foundation.mode(),
    )?;
    let core = mizar_core::elaborator::lower_source_algorithms(&check)?;
    let flow = mizar_core::control_flow::build_control_flow_ir(&core);
    let checked = check_source_boolean_algorithm(
        source,
        &typed,
        symbols,
        &foundation,
        &core,
        &flow,
        snapshot.id,
    )?;
    let current = || -> Result<(), Box<dyn std::error::Error>> {
        if read_cargo_workspace(&workspace, &toolchain)? != packages
            || default_runtime_hash(&root, Some(client)) != Some(inputs)
            || graph.current_interface(snapshot.id).is_none()
            || checked.runtime_context().is_none()
        {
            return Err("stale staging inputs".into());
        }
        Ok(())
    };
    current()?;
    if checked.boolean_theorems().is_empty() {
        return Err("expected computation theorems".into());
    }

    // The caller's Cargo build never holds a target lock during proof-time staging.
    let scratch = env::temp_dir().join(format!("mizar-stage-{}", process::id()));
    fs::DirBuilder::new().mode(0o700).create(&scratch)?;
    let cancel = CancellationSignal::default();
    let staged = BooleanRuntime::stage(&checked, &policy, &scratch, &cancel)
        .map_err(|error| format!("staging failed: {error:?}"))
        .and_then(|runtime| {
            runtime.publish_computations(&checked, &policy, &cancel)?;
            Ok(runtime)
        });
    fs::remove_dir_all(scratch)?;
    let runtime = staged?;
    current()?;
    if build {
        let status = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
            .args([
                "build",
                "--frozen",
                "--package",
                &key.name,
                "--lib",
                "--target",
                "x86_64-unknown-linux-gnu",
            ])
            .env(GENERATED, runtime.export().0)
            .status()?;
        if !status.success() {
            return Err("native Cargo build failed".into());
        }
        current()?;
    }
    Ok(())
}
