//! Dispatch locked workspace checks, native builds and maintenance through Cargo.
use mizar_build::{
    cancel::CancellationSignal,
    planner::{CargoPackage, CargoPackageKey, default_runtime_hash, read_cargo_workspace},
};
use mizar_cache::cache_store::{CacheBlobRef, CacheStoreRoot};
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
    BuildSnapshotId, DiskSourceLoader, InMemorySessionIdAllocator, ModulePath, SessionIdAllocator,
    SnapshotRegistry, SourceInput, SourceOriginInput, ToolchainInfo, WorkspaceRoot, hash_text,
    normalize_source_path,
};
use mizar_vc::generator::{check_source_boolean_algorithm, check_source_boolean_foundation};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    io::Read,
    os::{
        fd::AsRawFd,
        unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    },
    path::{Component, Path, PathBuf},
    process::{self, Command, ExitCode},
};

const GENERATED: &str = "MIZAR_GENERATED_RS";
const USAGE: &str = "usage: cargo mizar <check|verify|watch [--count N]|diagnostics|build|fmt --check|clean> [--workspace | --package NAME] [--locked] [--offline] [--message-format human|json] outside a build script";
const TOOLS: &[(&str, &[&str])] = &[
    ("semver-check", &["--baseline", "--check", "--json"]),
    ("deps", &["--file", "--all", "--json"]),
    ("deps-check", &["--file", "--all", "--json"]),
    ("refine", &["--file", "--dry-run", "--all"]),
    ("minimize", &["--file", "--strategy", "--timeout"]),
    (
        "refine-imports",
        &["--file", "--all", "--dry-run", "--apply", "--json"],
    ),
    (
        "minimize-imports",
        &[
            "--file",
            "--all",
            "--dry-run",
            "--apply",
            "--max-trials",
            "--json",
        ],
    ),
];

fn main() -> ExitCode {
    let args = env::args_os().skip(1).collect::<Vec<_>>();
    let mut args = args.iter().map(|arg| arg.to_str());
    let mut package = None;
    let mut format = None;
    let mut count = None;
    let mut workspace = false;
    let mut locked = false;
    let mut offline = false;
    let mut check = false;
    let usage = || {
        eprintln!("{USAGE}\nSee cargo mizar --help for analysis and refinement tools.");
        ExitCode::from(CliExitCode::Usage.process_code() as u8)
    };
    let (Some(Some("mizar")), Some(Some(command))) = (args.next(), args.next()) else {
        return usage();
    };
    if env::var_os("OUT_DIR").is_some() || env::var_os(GENERATED).is_some() {
        return usage();
    }
    let tool = TOOLS.iter().find(|(name, _)| *name == command);
    let list = command == "--help" && args.len() == 0;
    if list || tool.is_some() && args.clone().eq([Some("--help")]) {
        if list {
            println!("{USAGE}");
        }
        println!("Analysis and refinement (services unavailable):");
        for (name, flags) in TOOLS {
            if !list && *name != command {
                continue;
            }
            print!("  cargo mizar {name}");
            for flag in *flags {
                match *flag {
                    "--baseline" => print!(" [--baseline <git-ref|version>]"),
                    "--file" if flags.contains(&"--all") => print!(" [--file <path> | --all]"),
                    "--file" => print!(" [--file <path>]"),
                    "--strategy" => print!(" [--strategy <greedy|delta>]"),
                    "--timeout" => print!(" [--timeout <sec>]"),
                    "--max-trials" => print!(" [--max-trials <n>]"),
                    "--dry-run" if flags.contains(&"--apply") => print!(" [--dry-run | --apply]"),
                    "--apply" | "--all" => {}
                    _ => print!(" [{flag}]"),
                }
            }
            println!();
        }
        return ExitCode::SUCCESS;
    }
    let mut seen = BTreeSet::new();
    while let Some(flag) = args.next() {
        if let Some((_, flags)) = tool {
            let Some(flag) = flag else { return usage() };
            if !flags.contains(&flag) || !seen.insert(flag) {
                return usage();
            }
            let valid = match flag {
                "--file" | "--baseline" => args
                    .next()
                    .flatten()
                    .is_some_and(|s| !s.is_empty() && !s.starts_with('-')),
                "--strategy" => matches!(args.next(), Some(Some("greedy" | "delta"))),
                "--timeout" | "--max-trials" => args
                    .next()
                    .flatten()
                    .is_some_and(|n| n.parse::<std::num::NonZeroU64>().is_ok()),
                _ => true,
            };
            if !valid {
                return usage();
            }
            continue;
        }
        match flag {
            Some("--workspace") if !workspace => workspace = true,
            Some("--locked") if !locked => locked = true,
            Some("--offline") if !offline => offline = true,
            Some("--check") if !check => check = true,
            Some("--count") if command == "watch" && count.is_none() => {
                let Some(Some(n)) = args.next() else {
                    return usage();
                };
                count = n.parse::<usize>().ok().filter(|n| *n > 0);
                if count.is_none() {
                    return usage();
                }
            }
            Some("--package") if package.is_none() => match args.next() {
                Some(Some(name)) if !name.is_empty() && !name.starts_with('-') => {
                    package = Some(name)
                }
                _ => return usage(),
            },
            Some("--message-format") if format.is_none() => match args.next() {
                Some(Some(value @ ("json" | "human"))) => format = Some(value),
                _ => return usage(),
            },
            _ => return usage(),
        }
    }
    if tool.is_none()
        && !matches!(
            command,
            "check" | "verify" | "watch" | "diagnostics" | "build" | "fmt" | "clean"
        )
        || seen.contains("--file") && seen.contains("--all")
        || seen.contains("--apply") && seen.contains("--dry-run")
        || workspace && package.is_some()
        || check != (command == "fmt")
        || command == "clean" && package.is_none()
    {
        return usage();
    }

    let watch = command == "watch";
    // Build's inventory includes paths, but not source contents. Follow its
    // dependency edges even when verification failed before loading an import.
    let observe = || {
        let root = env::current_dir().map_err(|e| e.to_string())?;
        let workspace = WorkspaceRoot::new(root.to_str().ok_or("non-Unicode workspace")?);
        let toolchain = env!("CARGO_PKG_VERSION")
            .parse()
            .map_err(|_| "invalid version")?;
        let inputs =
            default_runtime_hash(&root, None).ok_or("expected Cargo.toml and Cargo.lock")?;
        let packages = read_cargo_workspace(&workspace, &toolchain)?;
        let mut pending = packages
            .iter()
            .filter(|(k, p)| p.workspace_member && package.is_none_or(|name| name == k.name))
            .map(|(k, _)| k)
            .collect::<Vec<_>>();
        let mut seen = BTreeSet::new();
        let mut manifests = Vec::new();
        let mut sources = Vec::new();
        while let Some(key) = pending.pop() {
            if !seen.insert(key) {
                continue;
            }
            let p = &packages[key];
            pending.extend(p.dependencies.values());
            manifests.push(default_runtime_hash(&p.root, None));
            for file in &p.files {
                let path = p.root.join(&file.normalized_path);
                sources.push(
                    fs::read(path)
                        .map(|bytes| blake3::hash(&bytes))
                        .map_err(|e| e.kind()),
                );
            }
        }
        Ok::<_, String>((inputs, packages, manifests, sources))
    };
    let mut previous = None;
    let result = loop {
        let before = watch.then(observe);
        if watch && before == previous {
            std::thread::sleep(std::time::Duration::from_millis(250));
            continue;
        }
        let result = match &before {
            _ if tool.is_some() => Err(format!("{command} service unavailable").into()),
            Some(Err(error)) => Err(error.clone().into()),
            _ => dispatch(if watch { "check" } else { command }, package),
        };
        if watch && before != Some(observe()) {
            continue;
        }
        if format == Some("json") || seen.contains("--json") {
            println!(
                "{}",
                serde_json::json!({
                    "schema_version": 1, "kind": "command_finished", "command": command,
                    "success": result.is_ok(), "error": result.as_ref().err().map(ToString::to_string),
                })
            );
        } else if let Err(error) = &result {
            eprintln!("cargo mizar: {error}");
        } else if watch {
            eprintln!("cargo mizar: check passed");
        }
        if !watch || count == Some(1) {
            break result;
        }
        count = count.map(|n| n - 1);
        previous = before;
    };
    let code = if result.is_ok() {
        CliExitCode::Success
    } else if tool.is_some() {
        CliExitCode::UnavailableOwner
    } else {
        CliExitCode::BuildFailed
    };
    ExitCode::from(code.process_code() as u8)
}

fn dispatch(command: &str, package: Option<&str>) -> Result<(), Box<dyn std::error::Error>> {
    let root = env::current_dir()?;
    let workspace = WorkspaceRoot::new(root.to_str().ok_or("non-Unicode workspace")?);
    let toolchain = env!("CARGO_PKG_VERSION").parse()?;
    let inputs = default_runtime_hash(&root, None).ok_or("expected Cargo.toml and Cargo.lock")?;
    let packages = read_cargo_workspace(&workspace, &toolchain)?;
    let members = packages
        .iter()
        .filter(|(k, p)| p.workspace_member && package.is_none_or(|name| name == k.name))
        .collect::<Vec<_>>();
    if members.is_empty() || package.is_some() && members.len() != 1 {
        return Err("expected a matching Mizar workspace member".into());
    }

    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut formatting = None;
    let mut sources = Vec::new();
    let mut manifests = Vec::new();
    for (key, member) in &members {
        let hash = default_runtime_hash(&member.root, None).ok_or("missing member inputs")?;
        manifests.push((*member, hash));
        if command == "clean" {
            continue;
        }
        for file in &member.files {
            let path = member.root.join(&file.normalized_path);
            let text = fs::read_to_string(&path)
                .map_err(|e| format!("{} {}: {e}", key.name, file.normalized_path))?;
            if command == "fmt"
                && formatting.is_none()
                && ((!text.is_empty() && !text.ends_with('\n'))
                    || mizar_session::normalize_source_text(&text).1.is_some())
            {
                formatting = Some(format!(
                    "{} {}: formatting required",
                    key.name, file.normalized_path
                ));
            }
            sources.push((path, text));
        }
    }
    let current = || -> Result<(), Box<dyn std::error::Error>> {
        if read_cargo_workspace(&workspace, &toolchain).as_ref() != Ok(&packages)
            || default_runtime_hash(&root, None) != Some(inputs)
            || manifests
                .iter()
                .any(|(p, h)| default_runtime_hash(&p.root, None) != Some(*h))
            || sources
                .iter()
                .any(|(path, text)| fs::read(path).ok().as_deref() != Some(text.as_bytes()))
        {
            return Err("stale staging inputs".into());
        }
        Ok(())
    };
    if command == "fmt" {
        current()?;
        return formatting.map_or(Ok(()), |reason| Err(reason.into()));
    }
    if command == "clean" {
        // Ask Cargo for its effective output root, including config and environment overrides.
        let target_directory = || -> Result<PathBuf, Box<dyn std::error::Error>> {
            let output = Command::new(&cargo)
                .args([
                    "metadata",
                    "--format-version",
                    "1",
                    "--locked",
                    "--offline",
                    "--no-deps",
                ])
                .output()?;
            if !output.status.success() {
                return Err("Cargo target lookup failed".into());
            }
            let metadata: serde_json::Value = serde_json::from_slice(&output.stdout)?;
            Ok(metadata["target_directory"]
                .as_str()
                .ok_or("missing Cargo target")?
                .into())
        };
        let target = target_directory()?;
        let id = members[0].1.package_id.as_str();
        let store = CacheStoreRoot::new(target.join("mizar").join(hash_text(id).to_lower_hex()));
        let blob = store.blob_path(&CacheBlobRef::for_output(&[]));
        let directory = blob.parent().ok_or("missing cache directory")?;

        // Pin each directory as we descend. Never traverse a user-controlled symlink
        // or resolve the original path again to unlink a file.
        let mut dir = fs::File::open("/")?;
        let pinned = |dir: &fs::File| PathBuf::from(format!("/proc/self/fd/{}", dir.as_raw_fd()));
        for part in directory.strip_prefix("/")?.components() {
            let Component::Normal(name) = part else {
                return Err("invalid cache path".into());
            };
            dir = match fs::OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
                .open(pinned(&dir).join(name))
            {
                Ok(dir) => dir,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => return current(),
                Err(error) => return Err(format!("unsafe cache directory: {error}").into()),
            };
        }
        let mut files = Vec::new();
        for entry in fs::read_dir(pinned(&dir))? {
            let entry = entry?;
            if !entry.file_type()?.is_file() {
                return Err("unexpected cache entry".into());
            }
            let mut file = fs::OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
                .open(entry.path())?;
            let stat = file.metadata()?;
            let mut data = Vec::new();
            if !stat.is_file() || stat.nlink() != 1 {
                return Err("unexpected cache entry".into());
            }
            file.read_to_end(&mut data)?;
            if store.blob_path(&CacheBlobRef::for_output(&data))
                != directory.join(entry.file_name())
            {
                return Err("invalid cache blob".into());
            }
            files.push((entry.path(), stat));
        }
        current()?;
        if target_directory()? != target || fs::read_link(pinned(&dir))? != directory {
            return Err("stale cache directory".into());
        }
        for (path, stat) in files {
            let now = fs::symlink_metadata(&path)?;
            if (now.dev(), now.ino(), now.ctime(), now.ctime_nsec())
                != (stat.dev(), stat.ino(), stat.ctime(), stat.ctime_nsec())
            {
                return Err("stale cache entry".into());
            }
            fs::remove_file(path)?;
        }
        return Ok(());
    }

    // Keep every resolved import graph, including one whose later proof fails.
    // No result (even a failure diagnostic) may outlive its inputs.
    let fresh =
        |graphs: &[(ModuleResolver, BuildSnapshotId)]| -> Result<(), Box<dyn std::error::Error>> {
            current()?;
            if graphs
                .iter()
                .any(|(graph, id)| graph.current_interface(*id).is_none())
            {
                return Err("stale staging inputs".into());
            }
            Ok(())
        };
    let mut graphs = Vec::new();
    let mut exports = Vec::new();
    for (key, member) in members {
        let result = stage(&workspace, &packages, member, &mut graphs);
        fresh(&graphs)?;
        if let Some(rust) = result.map_err(|error| match member.files.as_slice() {
            [file] => format!("{} {}: {error}", key.name, file.normalized_path),
            _ => format!("{}: {error}", key.name),
        })? {
            exports.push((key, rust));
        }
    }
    if command == "build" {
        for (key, rust) in exports {
            let status = Command::new(&cargo)
                .args([
                    "build",
                    "--frozen",
                    "--package",
                    &key.name,
                    "--lib",
                    "--target",
                    "x86_64-unknown-linux-gnu",
                ])
                .env(GENERATED, rust)
                .status()?;
            fresh(&graphs)?;
            if !status.success() {
                return Err(format!("{}: native Cargo build failed", key.name).into());
            }
        }
    }
    Ok(())
}

fn stage(
    workspace: &WorkspaceRoot,
    packages: &BTreeMap<CargoPackageKey, CargoPackage>,
    client: &CargoPackage,
    graphs: &mut Vec<(ModuleResolver, BuildSnapshotId)>,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let version = env!("CARGO_PKG_VERSION");
    let toolchain = version.parse()?;
    // The runtime owner locates the nearest manifest/lock pair. It must bind
    // the same lock as Cargo even when a former standalone member kept a lock.
    if client
        .root
        .ancestors()
        .find(|p| p.join("Cargo.toml").is_file() && p.join("Cargo.lock").is_file())
        != Some(Path::new(workspace.as_str()))
    {
        return Err("member lock shadows workspace inputs".into());
    }
    let inputs = default_runtime_hash(&client.root, Some(client)).ok_or("invalid member inputs")?;
    let [file] = client.files.as_slice() else {
        return Err("expected one Mizar source".into());
    };
    if file.source_relative_path.contains('/') || client.edition.as_str() != "2026" {
        return Err("expected a top-level 2026 module".into());
    }
    let module = file
        .source_relative_path
        .strip_suffix(".miz")
        .ok_or("invalid module")?;
    let entry = ModuleId::new(client.package_id.clone(), ModulePath::new(module));
    let mut policy = VerifierPolicy::development();
    let boolean = if client.dependencies.is_empty() {
        let mut minimum = false;
        let mut optional = false;
        for scope in [&client.workspace_policy, &client.policy] {
            for settings in std::iter::once(&scope.base).chain(scope.profiles.get("dev")) {
                if !settings.allow.is_empty() {
                    return Err("unsupported theorem assumption allowance".into());
                }
                minimum |= settings.proof_evidence;
                optional = settings.optional_checks.unwrap_or(optional);
            }
        }
        policy = policy
            .with_profile_id("dev")
            .with_require_kernel_certificates(minimum)
            .with_optional_checks(Some(optional))
            .with_instance_search_limits(Some([4, 3, 0, 1]));
        None
    } else {
        let dependency = client
            .dependencies
            .get("base")
            .ok_or("missing base dependency")?;
        let base = packages.get(dependency).ok_or("missing base package")?;
        let boolean = ModuleId::new(base.package_id.clone(), ModulePath::new("boolean"));
        Some((base, boolean))
    };
    let mut sources = Vec::new();
    let modules =
        std::iter::once((client, &entry)).chain(boolean.as_ref().map(|(base, id)| (*base, id)));
    for (package, id) in modules {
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
            hash_text(&fs::read_to_string(
                Path::new(workspace.as_str()).join("Cargo.lock"),
            )?),
            ToolchainInfo::new(version),
            policy.policy_fingerprint().hash(),
        ),
        sources,
    )?;
    let graph = ModuleResolver::load(
        workspace,
        &entry,
        loaded[0].0.source_hash,
        snapshot.id,
        &ids,
        &Default::default(),
    )?;
    let (graph, _) = graphs.push_mut((graph, snapshot.id));
    let current_inputs = || -> Result<(), Box<dyn std::error::Error>> {
        if &read_cargo_workspace(workspace, &toolchain)? != packages
            || default_runtime_hash(&client.root, Some(client)) != Some(inputs)
            || graph.current_interface(snapshot.id).is_none()
        {
            return Err("stale staging inputs".into());
        }
        Ok(())
    };
    let (source, symbols) = graph.source(&entry).ok_or("missing entry")?;
    let Some((_, boolean)) = boolean else {
        let checked = mizar_checker::source_sequent::check_source_sequent(source, symbols)?;
        let target = mizar_proof::claim::source_claim_identity(checked.symbols().1);
        let policy = policy.with_effective_context(inputs, vec![target.clone()], false, None);
        current_inputs()?;
        let claim =
            mizar_proof::claim::evaluate_source_sequent_claim(&checked, snapshot.id, &policy)?;
        if !matches!(claim.record().decisions.as_slice(), [decision]
            if decision.target == target && decision.disposition == "development")
        {
            return Err("expected development theorem claim".into());
        }
        current_inputs()?;
        return Ok(None);
    };
    let (library, base_symbols) = graph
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
    let foundation = check_source_boolean_foundation(
        library,
        &project(library)?,
        base_symbols,
        &boolean,
        member,
    )?;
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
        current_inputs()?;
        if checked.runtime_context().is_none() {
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
    Ok(Some(runtime.export().0.to_owned()))
}
