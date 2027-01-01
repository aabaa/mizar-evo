//! Dispatch locked workspace checks, native builds and maintenance through Cargo.
use mizar_build::{
    cancel::CancellationSignal,
    planner::{CargoPackage, CargoPackageKey, default_runtime_hash, read_cargo_workspace},
};
use mizar_cache::cache_store::{CacheBlobRef, CacheStoreRoot};
use mizar_checker::{
    type_checker::{check_importing_boolean_algorithm_types, check_source_boolean_algorithm_types},
    typed_ast::{TypedArena, TypedNode, TypedNodeId},
};
use mizar_driver::{cli::CliExitCode, runtime::BooleanRuntime};
use mizar_proof::{claim::EvaluatedClaimClosure, policy::VerifierPolicy};
use mizar_resolve::{
    imports::{LockedWorkspace, ModuleResolver},
    resolved_ast::{ModuleId, SurfaceResolvedArena, TgDeclarationIdentity, builtin_tg_interface},
};
use mizar_session::{
    BuildSnapshotId, DiskSourceLoader, InMemorySessionIdAllocator, ModulePath, SessionIdAllocator,
    SnapshotRegistry, SourceInput, SourceOriginInput, ToolchainInfo, WorkspaceRoot, hash_text,
    normalize_source_path,
};
use mizar_vc::generator::{
    check_importing_boolean_algorithm, check_source_boolean_algorithm,
    check_source_boolean_foundation,
};
use serde_json::{Value, json};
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
const USAGE: &str = "usage: cargo mizar <check|verify|watch [--count N]|diagnostics|build|fmt --check> [--workspace | --package NAME] [--locked] [--offline] [--message-format human|json] outside a build script
       cargo mizar clean --package NAME [--locked] [--offline] [--message-format human|json] outside a build script";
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
    if command == "doc" {
        use std::os::unix::process::CommandExt;
        if !args
            .clone()
            .all(|arg| matches!(arg, Some("--offline" | "--locked")))
        {
            return usage();
        }
        // Only the installed sibling composes Driver with Doc. Never search the
        // client workspace or PATH for a renderer.
        let error = match env::current_exe() {
            Ok(path) => Command::new(path.with_file_name("mizar"))
                .arg("doc")
                .args(args.flatten())
                .exec(),
            Err(error) => error,
        };
        eprintln!("cargo mizar doc: {error}");
        return ExitCode::from(CliExitCode::UnavailableOwner.process_code() as u8);
    }
    let tool = TOOLS.iter().find(|(name, _)| *name == command);
    let deps = matches!(command, "deps" | "deps-check");
    let analysis = deps || command == "semver-check";
    let list = command == "--help" && args.len() == 0;
    if list || tool.is_some() && args.clone().eq([Some("--help")]) {
        if list {
            println!("{USAGE}");
            println!("  cargo mizar doc [--locked] [--offline]");
        }
        println!("Analysis and refinement (invalid usage exits 2):");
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
        if list || analysis {
            println!("\nRead-only analysis");
            println!("  Run at the workspace root with a Mizar package and Cargo.lock.");
            println!("  Missing Cargo.lock makes analysis unavailable (exit 3).");
            println!("  With Cargo.lock present, analysis errors exit 1.");
        }
        if list || deps {
            println!("\nDependency analysis");
            println!("  Select all package modules with --all (default) or one owned source");
            println!("  with --file. Analysis follows dependencies from those modules.");
            println!("  A null footprint metric means unavailable. It neither indicates");
            println!("  zero nor causes analysis to fail.");
        }
        if list || command == "deps" {
            println!("  cargo mizar deps --file src/api.miz --json");
            println!("    Report the graph and public footprint without checking policy.");
            println!("    A completed report exits 0.");
        }
        if list || command == "deps-check" {
            println!("  cargo mizar deps-check --all");
            println!("    Exit 1 on policy violations, 0 if none or no policy is active.");
        }
        if list || command == "semver-check" {
            println!("\nPublic API comparison");
            println!("  cargo mizar semver-check --baseline HEAD --check");
            println!("    Compare the working tree with the same package and its lockfile");
            println!("    at a local Git ref or version. Omitting --baseline exits 1.");
            println!("    A version like 1.2.3 requires a matching package version at tag");
            println!("    1.2.3 or v1.2.3. If both exist they must name the same commit.");
            println!("    Without --check a completed comparison always exits 0.");
            println!("    With --check it exits 1 for an insufficient version bump, else 0.");
        }
        if list || !analysis {
            println!("\nEditing services unavailable (exit 3 before workspace access)");
            if list {
                println!("  refine, minimize, refine-imports and minimize-imports make no edits.");
            }
        }
        return ExitCode::SUCCESS;
    }
    let mut selector = None;
    let mut seen = BTreeSet::new();
    while let Some(flag) = args.next() {
        if let Some((_, flags)) = tool {
            let Some(flag) = flag else { return usage() };
            if !flags.contains(&flag) || !seen.insert(flag) {
                return usage();
            }
            let valid = match flag {
                "--file" | "--baseline" => {
                    selector = args.next().flatten();
                    selector.is_some_and(|s| !s.is_empty() && !s.starts_with('-'))
                }
                "--strategy" => matches!(args.next(), Some(Some("greedy" | "delta"))),
                "--timeout" | "--max-trials" => args
                    .next()
                    .flatten()
                    .is_some_and(|n| n.parse::<std::num::NonZeroU64>().is_ok()),
                _ => true,
            };
            if !valid {
                if analysis {
                    eprintln!(
                        "cargo mizar {command}: expected a non-empty value for {flag} that does not start with '-'"
                    );
                }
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

    if analysis && Path::new("Cargo.lock").exists() {
        let human_semver = command == "semver-check" && !seen.contains("--json");
        let result = (|| -> AnalysisResult<Value> {
            let root = env::current_dir()?;
            let graph =
                Analysis::load(&root, &root, selector.filter(|_| command != "semver-check"))
                    .map_err(|e| semver_error(human_semver, "current", e))?;
            let report = if command == "semver-check" {
                graph.compare(&root, selector, seen.contains("--check"), human_semver)?
            } else {
                graph.dependencies(command == "deps-check")?
            };
            graph
                .current(&root)
                .map_err(|e| semver_error(human_semver, "current", e))?;
            Ok(report)
        })();
        let mut report = result
            .unwrap_or_else(|e| json!({"success":false,"complete":false,"error":e.to_string()}));
        report["schema_version"] = json!(1);
        report["command"] = json!(command);
        if command != "semver-check" {
            report["scope"] = json!(selector.unwrap_or("all"));
        }
        if seen.contains("--json") {
            println!("{report}");
        } else if let Some(error) = report["error"].as_str() {
            eprintln!("cargo mizar: {error}");
            if command == "deps-check" && report["complete"] == false {
                eprintln!("dependency policy result unavailable: incomplete analysis");
            }
        } else if command == "semver-check" {
            let mode = if seen.contains("--check") {
                "--check enabled"
            } else {
                "advisory only"
            };
            eprintln!(
                "cargo mizar {command}: --baseline {:?} ({}), {mode}",
                selector.unwrap(),
                report["commit"].as_str().unwrap()
            );
            print!(
                "{} -> {}: ",
                report["baseline"].as_str().unwrap(),
                report["candidate"].as_str().unwrap()
            );
            if report["required_bump"] == "none" {
                println!("no MAJOR/MINOR bump required");
            } else {
                let status = if report["sufficient"] == true {
                    "sufficient"
                } else {
                    "insufficient"
                };
                println!(
                    "required {}, minimum {} (declared bump {status})",
                    report["required_bump"].as_str().unwrap(),
                    report["minimum_version"].as_str().unwrap()
                );
            }
            for change in report["changes"].as_array().unwrap() {
                println!(
                    "{} {} {} (requires {})",
                    change["code"].as_str().unwrap(),
                    change["change"].as_str().unwrap(),
                    change["element"].as_str().unwrap(),
                    change["bump"].as_str().unwrap()
                );
            }
        } else {
            if report["success"] == true {
                let scope = match selector {
                    Some(file) => format!("--file {file:?}"),
                    None if seen.contains("--all") => "--all".to_owned(),
                    None => "--all (default)".to_owned(),
                };
                let mode = if command == "deps" {
                    "report only (policy not checked)"
                } else if report["policy_active"] == true {
                    "no policy violations"
                } else {
                    "no active policy"
                };
                eprintln!("cargo mizar {command}: {scope}, {mode}");
            }
            if report["policy_active"] == false {
                println!("No active dependency policy.");
            }
            let modules = report["modules"].as_array().unwrap();
            for module in modules {
                println!(
                    "{}: {} direct, {} reachable",
                    module["module"].as_str().unwrap(),
                    module["direct_count"],
                    module["transitive_count"]
                );
                for (target, kinds) in module["direct"].as_object().unwrap() {
                    let kinds = kinds
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|kind| kind.as_str().unwrap())
                        .collect::<Vec<_>>()
                        .join(", ");
                    println!("  Direct ({kinds}): {target}");
                }
                for target in module["reachable"].as_array().unwrap() {
                    println!("  Reachable: {}", target.as_str().unwrap());
                }
                let footprint = &module["footprint"];
                println!(
                    "  Footprint (complete: {}, null = unavailable):",
                    footprint["complete"]
                );
                for (label, field) in [
                    ("Visible public theorems", "visible_theorems"),
                    ("Other public declarations", "other_declarations"),
                    ("Interface bytes", "interface_bytes"),
                    ("Registrations by kind", "registrations_by_kind"),
                    ("Cited theorems", "cited_theorems"),
                    ("Used theorems", "used_theorems"),
                    ("Re-exported items", "reexport_count"),
                ] {
                    println!("    {label}: {}", footprint[field]);
                }
                if let Some(items) = footprint["reexported_items"].as_array() {
                    for item in items {
                        let origin = item[0].as_str().unwrap();
                        let symbol = item[1].as_str().unwrap();
                        println!("      {symbol} from {origin}");
                    }
                }
            }
            println!("Reverse counts in selected closure:");
            for (name, node) in report["nodes"].as_object().unwrap() {
                println!("  {} {name}", node["reverse_count"]);
            }
            let mut extra_routes = Vec::new();
            for violation in report["violations"].as_array().unwrap() {
                let rule = violation["rule"].as_str().unwrap();
                let source = violation["source"].as_str().unwrap();
                eprintln!("dependency policy violation: {rule}\n  source: {source}");
                if let Some(target) = violation["target"].as_str() {
                    eprintln!("  target: {target}");
                }
                if let Some(witness) = violation["witness"].as_array() {
                    let path = witness
                        .iter()
                        .map(|node| node.as_str().unwrap())
                        .collect::<Vec<_>>()
                        .join(" -> ");
                    eprintln!("  witness: {path}");
                    // Other final edges must start inside this source's closure, even under --all.
                    if let [.., last, target] = witness.as_slice() {
                        let target = target.as_str().unwrap();
                        let module = modules.iter().find(|m| m["module"] == source).unwrap();
                        for via in module["reachable"].as_array().unwrap() {
                            if via == last {
                                continue;
                            }
                            let via = via.as_str().unwrap();
                            if report["edges"][via][target].is_array() {
                                extra_routes.push((source, rule, via, target));
                            }
                        }
                    }
                }
            }
            // Keep the original violation and witness lines contiguous.
            for (source, rule, via, target) in extra_routes {
                eprintln!("additional route for {rule} (source: {source}): {via} -> {target}");
            }
        }
        return ExitCode::from(u8::from(report["success"] != true));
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
        let packages = match read_cargo_workspace(&workspace, &toolchain) {
            Ok(packages) => packages,
            // A changed manifest or lock can still produce the same workspace error.
            Err(error) => return Ok((inputs, Err(error))),
        };
        let mut pending = packages
            .iter()
            .filter(|(k, p)| p.workspace_member && package.is_none_or(|name| name == k.name))
            .map(|(k, _)| k)
            .collect::<Vec<_>>();
        let mut selected = BTreeMap::new();
        while let Some(key) = pending.pop() {
            if selected.contains_key(key) {
                continue;
            }
            let p = &packages[key];
            pending.extend(p.dependencies.values());
            let runtime = default_runtime_hash(&p.root, None);
            let digest = |path: &str| {
                fs::read(p.root.join(path))
                    .map(|bytes| blake3::hash(&bytes))
                    .map_err(|e| e.kind())
            };
            let sources = p
                .files
                .iter()
                .map(|f| (f.normalized_path.clone(), digest(&f.normalized_path)))
                .collect::<BTreeMap<_, _>>();
            // External path dependencies can lack a manifest/lock pair.
            // Still observe their manifest bytes without granting runtime authority.
            let manifest = runtime.is_none().then(|| digest("Cargo.toml"));
            selected.insert(key.clone(), ((runtime, manifest), sources));
        }
        Ok::<_, String>((inputs, Ok((packages, selected))))
    };
    let json = format == Some("json") || seen.contains("--json");
    let mut previous = None;
    let result = loop {
        let before = watch.then(observe);
        if watch && before == previous {
            std::thread::sleep(std::time::Duration::from_millis(250));
            continue;
        }
        let result = match &before {
            _ if tool.is_some() => Err(format!("{command} service unavailable").into()),
            Some(Err(error) | Ok((_, Err(error)))) => Err(error.clone().into()),
            _ => dispatch(command, package, json),
        };
        if watch && before != Some(observe()) {
            continue;
        }
        if !json && let (Some(last), Some(Ok((inputs, workspace)))) = (&previous, &before) {
            let mut reasons = Vec::new();
            let mut cargo_changed = last.as_ref().is_ok_and(|(old, _)| old != inputs);
            match (last, workspace) {
                (Ok((_, Ok((_, prior)))), Ok((_, current))) => {
                    if !prior.is_empty() && !current.is_empty() {
                        // Compare full keys before projecting away the Cargo source.
                        let mut transitions = BTreeMap::new();
                        for key in prior.keys().chain(current.keys()) {
                            let (entered, left, shared) = transitions
                                .entry((&key.name, &key.version))
                                .or_insert((0, 0, false));
                            if !prior.contains_key(key) {
                                *entered += 1;
                            } else if !current.contains_key(key) {
                                *left += 1;
                            } else {
                                *shared = true;
                            }
                        }
                        for ((name, version), counts) in transitions {
                            reasons.push(match counts {
                                (0, 0, _) => continue,
                                (1, 0, false) => format!("{name}@{version} entered monitoring"),
                                (0, 1, false) => format!("{name}@{version} left monitoring"),
                                (entered, left, _) => format!(
                                    "{name}@{version} monitoring: {entered} entered, {left} left (identity unknown)"
                                ),
                            });
                        }
                    }
                    for (key, (cargo, files)) in current {
                        // Entering or leaving the selection does not prove a file edit.
                        let Some((old_cargo, old)) = prior.get(key) else {
                            continue;
                        };
                        // Acquisition changes trigger a recheck but do not establish an edit.
                        cargo_changed |= match (old_cargo, cargo) {
                            ((Some(a), _), (Some(b), _)) => a != b,
                            ((None, Some(Ok(a))), (None, Some(Ok(b)))) => a != b,
                            _ => false,
                        };
                        for path in old.keys().chain(files.keys()).collect::<BTreeSet<_>>() {
                            if let Some(reason) =
                                watch_source_reason(key, path, old.get(path), files.get(path))
                            {
                                reasons.push(reason);
                            }
                        }
                    }
                }
                (Err(_) | Ok((_, Err(_))), Ok(_)) => {
                    reasons.push("workspace acquisition recovered".to_owned());
                }
                _ => {}
            }
            if cargo_changed {
                reasons.push("manifest/lock inputs changed".to_owned());
            }
            if !reasons.is_empty() {
                eprintln!("cargo mizar: rechecking ({})", reasons.join(", "));
            }
        }
        let mut sequents = Vec::new();
        let mut summaries = Vec::new();
        if let Ok(claims) = &result {
            for (package, claim) in claims {
                let closure = claim.record();
                for decision in &closure.decisions {
                    let Some(record) = closure
                        .records
                        .iter()
                        .find(|r| r.identity == decision.target)
                    else {
                        continue;
                    };
                    let profile = &closure.profile;
                    let disposition = &decision.disposition;
                    let Some((method, label)) = sequent_method(
                        disposition,
                        &record.authority,
                        record.evidence_target.as_deref(),
                    ) else {
                        continue;
                    };
                    if json {
                        sequents.push(serde_json::json!({
                            "package": package, "target": decision.target, "profile": profile,
                            "disposition": disposition, "method": method,
                        }));
                    } else {
                        summaries.push(format!("{package} [{profile}, {disposition}] {label}"));
                    }
                }
            }
        }
        if json {
            let mut status = serde_json::json!({
                "schema_version": 1, "kind": "command_finished", "command": command,
                "success": result.is_ok(), "error": result.as_ref().err().map(ToString::to_string),
            });
            if !sequents.is_empty() {
                status["sequents"] = sequents.into();
            }
            println!("{status}");
        } else if let Err(error) = &result {
            eprintln!("cargo mizar: {error}");
        } else if !summaries.is_empty() {
            let action = if watch { "check" } else { command };
            eprintln!("cargo mizar: {action} passed ({})", summaries.join(", "));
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

fn watch_source_reason(
    key: &CargoPackageKey,
    path: &str,
    old: Option<&Result<blake3::Hash, std::io::ErrorKind>>,
    current: Option<&Result<blake3::Hash, std::io::ErrorKind>>,
) -> Option<String> {
    let change = match (old, current) {
        (None, Some(_)) => "added",
        (Some(_), None) => "deleted",
        (Some(Ok(a)), Some(Ok(b))) if a != b => "changed",
        (Some(Ok(_)), Some(Err(_))) => "read failed",
        (Some(Err(_)), Some(Ok(_))) => "read recovered",
        _ => return None,
    };
    Some(format!(
        "source {change} {}@{} {path}",
        key.name, key.version
    ))
}

#[test]
fn watch_source_read_transitions() {
    use std::io::ErrorKind;

    let key = CargoPackageKey {
        name: "beacon".into(),
        version: "1.0.0".parse().unwrap(),
        source: "private-origin".into(),
    };
    let read = Some(Ok(blake3::hash(b"before")));
    let failed = Some(Err(ErrorKind::NotFound));
    for (old, current, change) in [
        (read, failed, Some("read failed")),
        (failed, read, Some("read recovered")),
        (None, failed, Some("added")),
        (failed, None, Some("deleted")),
        (read, Some(Ok(blake3::hash(b"after"))), Some("changed")),
        (read, read, None),
        (failed, failed, None),
        (failed, Some(Err(ErrorKind::Interrupted)), None),
    ] {
        assert_eq!(
            watch_source_reason(&key, "src/bay.miz", old.as_ref(), current.as_ref()),
            change.map(|label| format!("source {label} beacon@1.0.0 src/bay.miz"))
        );
    }
}

type AnalysisResult<T> = Result<T, Box<dyn std::error::Error>>;

fn semver_error(
    human: bool,
    side: &str,
    error: Box<dyn std::error::Error>,
) -> Box<dyn std::error::Error> {
    if human {
        format!("compatibility unknown ({side}): {error}").into()
    } else {
        error
    }
}

// One locked selection. Retain the source owners through the last currentness check.
struct Analysis {
    packages: BTreeMap<CargoPackageKey, CargoPackage>,
    owner: CargoPackageKey,
    selected: BTreeSet<ModuleId>,
    graphs: BTreeMap<ModuleId, ModuleResolver>,
    snapshot: BuildSnapshotId,
    inputs: mizar_session::Hash,
}

impl Analysis {
    fn load(root: &Path, member: &Path, file: Option<&str>) -> AnalysisResult<Self> {
        let workspace = WorkspaceRoot::new(root.to_str().ok_or("non-Unicode workspace")?);
        let version = env!("CARGO_PKG_VERSION");
        let inputs = default_runtime_hash(root, None).ok_or("expected locked workspace")?;
        let packages = read_cargo_workspace(&workspace, &version.parse()?)?;
        let (key, package) = packages
            .iter()
            .find(|(_, p)| p.workspace_member && p.root == member)
            .ok_or("expected a Mizar package at the workspace root")?;
        let file = file
            .map(|path| normalize_source_path(member, &member.join(path)))
            .transpose()?;
        let mut sources = Vec::new();
        for f in &package.files {
            if file
                .as_ref()
                .is_some_and(|p| p.as_str() != f.normalized_path)
            {
                continue;
            }
            let path = member.join(&f.normalized_path);
            sources.push((
                DiskSourceLoader::new(member),
                SourceInput {
                    package_id: package.package_id.clone(),
                    module_path: ModulePath::new(
                        f.source_relative_path
                            .strip_suffix(".miz")
                            .ok_or("invalid source")?
                            .replace('/', "."),
                    ),
                    normalized_path: normalize_source_path(member, &path)?,
                    edition: package.edition.clone(),
                    origin: SourceOriginInput::Disk { path },
                },
            ));
        }
        if file.is_some() && sources.len() != 1 {
            return Err("expected one owned source".into());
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
                inputs,
            ),
            sources,
        )?;
        let mut pending = loaded
            .into_iter()
            .map(|(source, input)| {
                (
                    ModuleId::new(input.package_id, input.module_path),
                    source.source_hash,
                )
            })
            .collect::<BTreeMap<_, _>>();
        let selected = pending.keys().cloned().collect();
        let mut graphs = BTreeMap::new();
        let core = ModuleId::language_core()?;
        while let Some((id, hash)) = pending.pop_first() {
            let graph = ModuleResolver::load(
                &workspace,
                &id,
                hash,
                snapshot.id,
                &ids,
                &Default::default(),
            )?;
            for target in graph
                .imports()
                .resolution()
                .resolved()
                .iter()
                .map(|r| r.target())
            {
                if target != &core && !graphs.contains_key(target) {
                    let source = graph
                        .source(target)
                        .and_then(|(s, _)| s.source_context())
                        .ok_or("missing dependency")?;
                    pending.entry(target.clone()).or_insert(source.source_hash);
                }
            }
            graphs.insert(id, graph);
        }
        Ok(Self {
            owner: key.clone(),
            packages,
            selected,
            graphs,
            snapshot: snapshot.id,
            inputs,
        })
    }

    fn current(&self, root: &Path) -> AnalysisResult<()> {
        let workspace = WorkspaceRoot::new(root.to_str().ok_or("non-Unicode workspace")?);
        if read_cargo_workspace(&workspace, &env!("CARGO_PKG_VERSION").parse()?)? != self.packages
            || default_runtime_hash(root, None) != Some(self.inputs)
            || self
                .graphs
                .values()
                .any(|g| g.current_interface(self.snapshot).is_none())
        {
            return Err("stale analysis inputs".into());
        }
        Ok(())
    }

    fn dependencies(&self, check: bool) -> AnalysisResult<Value> {
        let policy = &self.packages[&self.owner].dependency_policy;
        let core = ModuleId::language_core()?;
        let mut names = BTreeMap::from([(core.clone(), "core".to_owned())]);
        let (prelude, digest) = builtin_tg_interface().ok_or("missing virtual core")?;
        let mut nodes = BTreeMap::new();
        for (id, graph) in &self.graphs {
            let (key, _) = self
                .packages
                .iter()
                .find(|(_, p)| &p.package_id == id.package())
                .ok_or("missing package")?;
            let path = format!("{}.{}", key.name, id.path().as_str());
            let name = format!("{path}@{}#{}", key.version, id.package().as_str());
            nodes.insert(name.clone(), json!({"path":path,"package":id.package().as_str(),"version":key.version.to_string(),
                "source_hash": graph.summary().source_hash.to_lower_hex()}));
            names.insert(id.clone(), name);
        }
        let mut edges = BTreeMap::new();
        let mut successors = BTreeMap::new();
        for (id, graph) in &self.graphs {
            let mut direct = BTreeMap::from([(&names[&core], vec!["import"])]);
            let mut aliases = BTreeSet::new();
            for import in graph.imports().resolution().resolved() {
                let target = import.target();
                if target == &core
                    && let Some(alias) = import.explicit_alias()
                {
                    aliases.insert(alias);
                }
                let exported = graph.imports().exports().iter().any(|(_, m)| {
                    m.package_id == target.package().as_str()
                        && m.module_path == target.path().as_str()
                });
                direct.insert(
                    &names[target],
                    if exported {
                        vec!["import", "re-export"]
                    } else {
                        vec!["import"]
                    },
                );
            }
            nodes.get_mut(&names[id]).ok_or("missing node")?["core_aliases"] = json!(aliases);
            nodes.entry("core".into()).or_insert_with(
                || json!({"path":"core","edition":"2026","interface_digest":digest.to_lower_hex()}),
            );
            // The '@' in a display ID can sort a path after its extensions (arc2 before arc).
            // Keep identity order only as a tie-breaker for equal canonical paths.
            let mut targets = direct.keys().copied().collect::<Vec<_>>();
            targets.sort_by_key(|t| nodes[*t]["path"].as_str().unwrap());
            successors.insert(&names[id], targets);
            edges.insert(&names[id], direct);
        }
        let mut violations = Vec::new();
        let mut modules = Vec::new();
        let mut reverse = BTreeMap::new();
        for (id, graph) in &self.graphs {
            let source = &names[id];
            let mut paths = BTreeMap::new();
            let mut queue = std::collections::VecDeque::from([vec![source]]);
            while let Some(path) = queue.pop_front() {
                if let Some(next) = successors.get(path.last().unwrap()) {
                    for &target in next {
                        if let std::collections::btree_map::Entry::Vacant(slot) =
                            paths.entry(target)
                        {
                            let mut chain = path.clone();
                            chain.push(target);
                            queue.push_back(slot.insert(chain).clone());
                            *reverse.entry(target).or_insert(0usize) += 1;
                        }
                    }
                }
            }
            if !self.selected.contains(id) {
                continue;
            }
            let path = |name: &String| nodes[name]["path"].as_str().unwrap();
            let mut targets = paths.keys().copied().collect::<Vec<_>>();
            targets.sort_by_key(|t| path(t));
            if check && let Some(policy) = policy {
                let reachable = targets.iter().map(|t| path(t)).collect::<Vec<_>>();
                for (rule, index) in
                    policy.violations(path(source), edges[source].len(), &reachable)
                {
                    let target = index.map(|i| targets[i]);
                    violations.push(json!({"rule":rule,"source":source,"target":target,"witness":target.map(|t| &paths[t])}));
                }
            }
            let mut visible = BTreeSet::new();
            let mut symbols = BTreeSet::new();
            let mut theorems = 0;
            let mut forwarded = BTreeSet::new();
            let mut bytes = prelude.len();
            let mut complete = true;
            for (binding, surface) in graph
                .imports()
                .visible_surfaces()
                .ok_or("incomplete visibility")?
            {
                let origin = ModuleId::new(
                    mizar_session::PackageId::new(&surface.module.package_id),
                    ModulePath::new(&surface.module.module_path),
                );
                let forwarding = edges[source][&names[binding.target()]].contains(&"re-export");
                if origin == core {
                    if forwarding {
                        forwarded.insert((&names[&core], "in"));
                    }
                    continue;
                }
                for row in &surface.exported_symbols {
                    let item = (&names[&origin], row.origin_id.as_str());
                    if symbols.insert(item)
                        && matches!(row.declaration_kind.as_str(), "theorem" | "lemma")
                    {
                        theorems += 1;
                    }
                    if forwarding {
                        forwarded.insert(item);
                    }
                }
                if visible.insert(&surface.module) {
                    bytes += mizar_artifact::module_summary::write_module_summary(surface)?.len();
                    complete &= self
                        .graphs
                        .get(&origin)
                        .and_then(ModuleResolver::public_inventory)
                        .is_some();
                }
            }
            modules.push(json!({"module":source,"direct":edges[source],"direct_count":edges[source].len(),
                "reachable":targets,"transitive_count":paths.len(),
                "footprint":{"complete":false,"visible_theorems":complete.then_some(theorems),
                    "other_declarations":complete.then(||1+symbols.len()-theorems),
                    "interface_bytes":complete.then_some(bytes),"reexported_items":complete.then_some(&forwarded),
                    "reexport_count":complete.then_some(forwarded.len()),"registrations_by_kind":null,
                    "cited_theorems":null,"used_theorems":null}}));
        }
        for (name, node) in &mut nodes {
            node["reverse_count"] = json!(reverse.get(name).copied().unwrap_or(0));
        }
        let identity = hash_text(
            &json!([self.snapshot.fingerprint().to_lower_hex(), nodes, edges]).to_string(),
        );
        Ok(
            json!({"complete":true,"graph_id":identity.to_lower_hex(),"nodes":nodes,"edges":edges,
            "reverse_scope":"distinct reaching modules in selected closure","modules":modules,
            "units":{"counts":"distinct identities","interface_bytes":"canonical ModuleSummary JSON and authenticated TG record bytes","null":"unavailable"},
            "policy_active":policy.is_some(),"violations":violations,"success":violations.is_empty()}),
        )
    }
}

// Local expressions carry arena-local binder ids. Compare bound positions,
// retaining the checked builtin domains separately. No citation or proof data.
fn formula(
    expr: &mizar_checker::source_sequent::DefinitionExpr,
    scope: &mut Vec<usize>,
    definitions: Option<&[String]>,
) -> AnalysisResult<Value> {
    use mizar_checker::source_sequent::DefinitionExpr as E;
    Ok(match expr {
        E::Var(v) => json!([
            "var",
            scope
                .iter()
                .rposition(|x| x == v)
                .ok_or("unbound interface variable")?
        ]),
        E::It if definitions.is_some() => json!("it"),
        E::App(i, args) => {
            let dependency = definitions
                .and_then(|d| d.get(*i))
                .ok_or("missing definition dependency")?;
            let args = args
                .iter()
                .map(|arg| formula(arg, scope, definitions))
                .collect::<AnalysisResult<Vec<_>>>()?;
            json!(["apply", dependency, args])
        }
        E::Enumeration(terms) if definitions.is_some() => {
            // Local slot order disappears only after applications have been projected.
            let mut values = terms
                .iter()
                .map(|t| formula(t, scope, definitions))
                .collect::<AnalysisResult<Vec<_>>>()?;
            values.sort_by_cached_key(Value::to_string);
            values.dedup();
            json!(["set", values])
        }
        E::EmptySet => json!("empty"),
        E::True => json!("true"),
        E::Not(x) => json!(["not", formula(x, scope, definitions)?]),
        E::All(v, x) | E::Exists(v, x) => {
            scope.push(*v);
            let body = formula(x, scope, definitions)?;
            scope.pop();
            json!([
                if matches!(expr, E::All(..)) {
                    "all"
                } else {
                    "exists"
                },
                body
            ])
        }
        E::Eq(a, b)
        | E::Member(a, b)
        | E::And(a, b)
        | E::Or(a, b)
        | E::Implies(a, b)
        | E::Iff(a, b) => {
            let op = match expr {
                E::Eq(..) => "=",
                E::Member(..) => "in",
                E::And(..) => "&",
                E::Or(..) => "or",
                E::Implies(..) => "=>",
                _ => "<=>",
            };
            json!([
                op,
                formula(a, scope, definitions)?,
                formula(b, scope, definitions)?
            ])
        }
        _ => return Err("incomplete interface semantics".into()),
    })
}

impl Analysis {
    fn surface(
        &self,
        checkout: &Path,
    ) -> AnalysisResult<BTreeMap<(String, &str), mizar_session::Hash>> {
        use mizar_checker::source_sequent::{check_definition_interfaces, check_public_statement};
        use mizar_resolve::env::SymbolKind;
        let package_origin = |id: &ModuleId| -> AnalysisResult<String> {
            let (key, pkg) = self
                .packages
                .iter()
                .find(|(_, p)| &p.package_id == id.package())
                .ok_or("missing API package")?;
            Ok(if key == &self.owner {
                key.name.clone()
            } else {
                let location = if key.source == pkg.package_id.as_str() {
                    pkg.root
                        .strip_prefix(checkout)?
                        .to_str()
                        .ok_or("non-Unicode origin")?
                } else {
                    &key.source
                };
                format!("{}@{}#{location}", key.name, key.version)
            })
        };
        let core = ModuleId::language_core()?;
        let mut api = BTreeMap::new();
        for owner in &self.selected {
            let graph = &self.graphs[owner];
            let owner_name = format!("{}.{}", self.owner.name, owner.path().as_str());
            let mut modules = BTreeSet::from([owner.clone()]);
            let mut membership = None;
            for (binding, summary) in graph
                .imports()
                .visible_surfaces()
                .ok_or("incomplete exports")?
            {
                if graph.imports().exports().iter().any(|(_, target)| {
                    target.package_id == binding.target().package().as_str()
                        && target.module_path == binding.target().path().as_str()
                }) {
                    let origin = ModuleId::new(
                        mizar_session::PackageId::new(&summary.module.package_id),
                        ModulePath::new(&summary.module.module_path),
                    );
                    if origin == core {
                        // Resolve binds the source-free prelude's source_hash to the TG digest.
                        // Authenticate every forwarded route before collapsing aliases.
                        let declaration = TgDeclarationIdentity::from_builtin(
                            &summary.module.language_edition,
                            summary.source_hash,
                            &summary.module.module_path,
                            "in",
                        )
                        .ok_or("invalid virtual core interface")?;
                        membership = Some(declaration);
                    } else {
                        modules.insert(origin);
                    }
                }
            }
            if let Some(declaration) = membership {
                let (edition, digest, module) = declaration.module_key();
                let selector = declaration.selector();
                let prefix = format!("{owner_name} export {module}");
                let element = format!("{prefix} predicate {selector}");
                let value = json!([edition, digest.to_lower_hex(), module, selector]);
                api.insert((prefix, module), hash_text("module"));
                api.insert((element, module), hash_text(&value.to_string()));
            }
            for id in modules {
                let g = self.graphs.get(&id).ok_or("missing re-export source")?;
                let (_, symbols) = g.source(&id).ok_or("missing API source")?;
                // A dotted package directory and a nested module can render identically.
                // Retain the declaring module path separately for pairing.
                let module = g.entry().path().as_str();
                let mut prefix = owner_name.clone();
                if &id != owner {
                    prefix = format!("{prefix} export {}.{module}", package_origin(&id)?);
                    api.insert((prefix.clone(), module), hash_text("module"));
                }
                let inventory = g.public_inventory().ok_or("incomplete public inventory")?;
                let mut definitions = BTreeMap::new();
                if symbols.symbols().iter().any(|s| {
                    matches!(
                        s.kind(),
                        SymbolKind::Predicate
                            | SymbolKind::Functor
                            | SymbolKind::Attribute
                            | SymbolKind::Mode
                    )
                }) {
                    let mut prior = Vec::new();
                    for (item, header) in check_definition_interfaces(g)? {
                        let mut scope = (0..item.parameters.len()).collect();
                        let mut project = |expr| formula(expr, &mut scope, Some(&prior));
                        let parameters = item
                            .parameters
                            .iter()
                            .map(&mut project)
                            .collect::<AnalysisResult<Vec<_>>>()?;
                        let mut cases = Vec::new();
                        for (guard, value) in &item.cases {
                            cases.push((project(guard)?, project(value)?));
                        }
                        let value = json!([
                            package_origin(item.symbol.module())?,
                            item.symbol.module().path().as_str(),
                            header,
                            parameters,
                            project(&item.assumption)?,
                            project(&item.result_guard)?,
                            item.equals,
                            cases,
                            item.properties
                        ]);
                        let fingerprint = hash_text(&value.to_string());
                        prior.push(fingerprint.to_lower_hex());
                        if item.symbol.module() == &id {
                            definitions
                                .insert(item.symbol.local().as_str().to_owned(), fingerprint);
                        }
                    }
                }
                for row in inventory {
                    let name = row
                        .fully_qualified_name
                        .rsplit("::")
                        .next()
                        .ok_or("missing name")?;
                    let element = format!("{prefix} {} {name}", row.declaration_kind);
                    let value = match row.declaration_kind.as_str() {
                        "type-alias" => hash_text(&json!(row.rendered_signature).to_string()),
                        "predicate" | "functor" | "attribute" | "mode" => definitions
                            .remove(&row.origin_id)
                            .ok_or("missing checked definition")?,
                        "theorem" | "lemma" => {
                            let (body, domains) = check_public_statement(g, &row.origin_id)?;
                            hash_text(
                                &json!([domains, formula(&body, &mut Vec::new(), None)?])
                                    .to_string(),
                            )
                        }
                        _ => return Err("incomplete public interface".into()),
                    };
                    if api.insert((element, module), value).is_some() {
                        return Err("ambiguous public identity".into());
                    }
                }
            }
        }
        Ok(api)
    }

    fn compare(
        &self,
        root: &Path,
        baseline: Option<&str>,
        check: bool,
        human: bool,
    ) -> AnalysisResult<Value> {
        let git = |args: &[&str]| -> AnalysisResult<Vec<u8>> {
            let out = Command::new("git").args(args).output()?;
            if !out.status.success() {
                return Err("unavailable Git baseline".into());
            }
            Ok(out.stdout)
        };
        let rev = |args: &[&str]| -> AnalysisResult<String> {
            Ok(String::from_utf8(git(args)?)?.trim_end().to_owned())
        };
        let name = baseline.ok_or("published baseline unknown: specify --baseline")?;
        let requested = name.parse().ok();
        let commit = if requested.is_some() {
            // Only exact version tags can stand in for a local version. Peel
            // annotated tags before checking whether the two spellings agree.
            let tags = rev(&[
                "tag",
                "--list",
                "--format=%(refname)",
                name,
                &format!("v{name}"),
            ])?;
            let mut commits = BTreeSet::new();
            for tag in tags.lines() {
                commits.insert(rev(&[
                    "rev-parse",
                    "--verify",
                    &format!("{tag}^{{commit}}"),
                ])?);
            }
            if commits.len() > 1 {
                return Err("conflicting baseline tags".into());
            }
            commits.pop_first().ok_or("unavailable Git baseline")?
        } else {
            rev(&[
                "rev-parse",
                "--verify",
                "--end-of-options",
                &format!("{name}^{{commit}}"),
            ])?
        };
        let checkout = PathBuf::from(rev(&["rev-parse", "--show-toplevel"])?);
        let tmp = env::temp_dir();
        let scratch = if tmp.is_dir() {
            tmp
        } else {
            PathBuf::from("/tmp")
        }
        .join(format!("mizar-baseline-{}", process::id()));
        fs::DirBuilder::new().mode(0o700).create(&scratch)?;
        let compare = || -> AnalysisResult<Value> {
            // Materialize ordinary input blobs without checkout filters, hooks or client builds.
            let tree = String::from_utf8(git(&["ls-tree", "-rz", "--full-tree", &commit])?)?;
            for row in tree.split_terminator('\0') {
                let (meta, path) = row.split_once('\t').ok_or("invalid Git tree")?;
                let path = Path::new(path);
                if !path.components().all(|c| matches!(c, Component::Normal(_)))
                    || !meta.starts_with("100")
                {
                    return Err("unsupported baseline entry".into());
                }
                if !matches!(
                    path.file_name().and_then(|s| s.to_str()),
                    Some("Cargo.toml" | "Cargo.lock")
                ) && !matches!(
                    path.extension().and_then(|s| s.to_str()),
                    Some("miz" | "rs")
                ) {
                    continue;
                }
                let dest = scratch.join(path);
                fs::create_dir_all(dest.parent().ok_or("missing parent")?)?;
                fs::write(
                    dest,
                    git(&[
                        "cat-file",
                        "blob",
                        meta.split_whitespace().last().ok_or("invalid blob")?,
                    ])?,
                )?;
            }
            let base_root = scratch.join(root.strip_prefix(&checkout)?);
            let baseline_error = |e| semver_error(human, "baseline", e);
            let old = Self::load(&base_root, &base_root, None).map_err(baseline_error)?;
            if old.owner.name != self.owner.name {
                return Err("different baseline package".into());
            }
            if requested.is_some_and(|version| old.owner.version != version) {
                return Err("baseline version mismatch".into());
            }
            let before = old.surface(&scratch).map_err(baseline_error)?;
            let now = self
                .surface(&checkout)
                .map_err(|e| semver_error(human, "current", e))?;
            old.current(&base_root).map_err(baseline_error)?;
            // Schema 1 flattens the package location and declaring module.
            // Equal labels are adjacent in each surface, even across a module move.
            let element = |(label, module): &(String, &str)| {
                let ambiguous = || {
                    [&before, &now].into_iter().any(|surface| {
                        surface
                            .range((label.clone(), "")..)
                            .take_while(|((name, _), _)| name == label)
                            .any(|((_, other), _)| other != module)
                    })
                };
                if human && ambiguous() {
                    format!("{label} (module {module})")
                } else {
                    label.clone()
                }
            };
            let mut changes = Vec::new();
            let mut major = false;
            for (key, hash) in &before {
                if now.get(key) != Some(hash) {
                    major = true;
                    changes.push(json!({"code":"W0301","element":element(key),"change":if now.contains_key(key) {"changed"} else {"removed"},"bump":"MAJOR"}));
                }
            }
            for key in now.keys().filter(|k| !before.contains_key(*k)) {
                changes.push(
                    json!({"code":"W0302","element":element(key),"change":"added","bump":"MINOR"}),
                );
            }
            if self.packages[&self.owner].edition.as_str()
                > old.packages[&old.owner].edition.as_str()
            {
                major = true;
                changes.push(
                    json!({"code":"W0305","element":"edition","change":"increased","bump":"MAJOR"}),
                );
            }
            let version = &old.owner.version;
            let candidate = &self.owner.version;
            let (required, minimum) = if major {
                (
                    "MAJOR",
                    format!(
                        "{}.0.0",
                        version.major.checked_add(1).ok_or("version overflow")?
                    ),
                )
            } else if !changes.is_empty() {
                (
                    "MINOR",
                    format!(
                        "{}.{}.0",
                        version.major,
                        version.minor.checked_add(1).ok_or("version overflow")?
                    ),
                )
            } else {
                ("none", version.to_string())
            };
            let sufficient =
                required == "none" || !candidate.cmp_precedence(&minimum.parse()?).is_lt();
            if !sufficient {
                changes.push(json!({"code":"W0304","element":"Cargo.toml","change":"insufficient","bump":required,"minimum":minimum}));
            }
            Ok(
                json!({"complete":true,"success":!check||sufficient,"baseline":version.to_string(),"commit":commit,"candidate":candidate.to_string(),"required_bump":required,"minimum_version":minimum,"sufficient":sufficient,"changes":changes}),
            )
        };
        let result = compare();
        fs::remove_dir_all(scratch)?;
        result
    }
}

#[test]
fn semver_traces_definition_origins_through_hidden_dependencies() -> AnalysisResult<()> {
    use mizar_checker::source_sequent::{
        DefinitionExpr::*, DefinitionRole, check_definition_interfaces,
    };
    use mizar_resolve::env::Visibility::{Private, Public};

    let root = env::temp_dir()
        .canonicalize()?
        .join(format!("mizar-semver-coffee-{}", process::id()));
    fs::create_dir(&root)?;
    fs::create_dir(root.join("src"))?;
    fs::write(root.join("src/lib.rs"), "")?;
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname='coffee'\nversion='1.0.0'\nedition='2024'
         [package.metadata.mizar]\nedition='2026'",
    )?;
    fs::write(
        root.join("Cargo.lock"),
        "version=4\n[[package]]\nname='coffee'\nversion='1.0.0'",
    )?;
    fs::write(
        root.join("src/farm.miz"),
        "definition let x be set; func BeanDef: bean(x) -> set equals x; end;",
    )?;
    fs::write(
        root.join("src/mill.miz"),
        "import .farm as F;
         definition let x be set;
           private func GrindDef: grind(x) -> set equals F.bean(x);
           public func BrewDef: brew(x) -> set equals grind(x);
         end;",
    )?;
    fs::write(
        root.join("src/main.miz"),
        "import .mill as M; export M;
         definition let x be set; func PourDef: pour(x) -> set equals M.brew(x); end;",
    )?;

    let analysis = Analysis::load(&root, &root, Some("src/main.miz"))?;
    let graph = &analysis.graphs[analysis.selected.first().unwrap()];
    let entries = check_definition_interfaces(graph)?;
    let visible = graph.imports().visible_symbols().unwrap();
    let [(binding, owner, row, path)] = visible.as_slice() else {
        panic!("only the public mill definition is imported")
    };
    let expected = [
        ("farm", Public, "bean", "BeanDef", Var(0)),
        ("mill", Private, "grind", "GrindDef", App(0, vec![Var(0)])),
        ("mill", Public, "brew", "BrewDef", App(1, vec![Var(0)])),
        ("main", Public, "pour", "PourDef", App(2, vec![Var(0)])),
    ];
    assert_eq!(entries.len(), expected.len());
    for (slot, ((item, header), (module, visibility, head, label, body))) in
        entries.iter().zip(expected).enumerate()
    {
        let symbol = &item.symbol;
        let (source, env) = graph.source(symbol.module()).unwrap();
        let entry = env.symbols().get(symbol).unwrap();
        let node = source.arena().node(graph.declaration(symbol)?).unwrap();
        assert_eq!(entry.origin().anchor(), node.origin().anchor());
        let mizar_session::SourceAnchor::Range(range) = node.origin().anchor() else {
            panic!("missing original declaration range")
        };
        assert_eq!(range.source_id, source.source_id());
        let text = &source.source_context().unwrap().source_text[range.start..range.end];
        assert!(text.starts_with(&format!("func {label}: {head}(x)")));
        assert_eq!(symbol.module().path().as_str(), module);
        assert_eq!(entry.visibility(), visibility);
        assert_eq!(item.kind, DefinitionRole::Functor);
        assert!(item.equals);
        assert_eq!(header.as_slice(), ["let:set", "functor", head, label]);
        assert_eq!(item.cases, [(True, body)]);

        // A public declaration in an ordinary dependency has no route from main.
        let access = (owner.package_id == symbol.module().package().as_str()
            && owner.module_path == symbol.module().path().as_str()
            && row.origin_id == symbol.local().as_str())
        .then_some(path);
        assert_eq!(access.is_some(), slot == 2);
        if let Some(path) = access {
            assert_eq!(binding.target(), symbol.module());
            assert_eq!(row.source_range.start_byte, range.start as u64);
            assert_eq!(row.source_range.end_byte, range.end as u64);
            assert_eq!(path.as_slice(), ["M", "brew"]);
        }
        eprintln!(
            "slot={slot} {symbol:?} {range:?} {:?} access={access:?} {header:?} {:?}",
            entry.visibility(),
            item.cases
        );
    }
    let surface = analysis.surface(&root)?;
    eprintln!("comparison={surface:?}");
    assert_eq!(
        surface
            .keys()
            .map(|(name, module)| (name.as_str(), *module))
            .collect::<Vec<_>>(),
        [
            ("coffee.main export coffee.mill", "mill"),
            ("coffee.main export coffee.mill functor brew", "mill"),
            ("coffee.main functor pour", "main"),
        ]
    );
    analysis.current(&root)?;
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn semver_pairs_virtual_membership_alongside_locked_core_modules() -> AnalysisResult<()> {
    let root = env::temp_dir()
        .canonicalize()?
        .join(format!("mizar-semver-tides-{}", process::id()));
    fs::create_dir(&root)?;
    fs::create_dir(root.join("src"))?;
    fs::write(root.join("src/lib.rs"), "")?;
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nexclude=['west','east']
         [package]\nname='chart'\nversion='1.0.0'\nedition='2024'
         [package.metadata.mizar]\nedition='2026'
         [dependencies]
         past={package='tide',path='west'}
         future={package='tide',path='east'}",
    )?;
    let lock = "version=4
        [[package]]\nname='chart'\nversion='1.0.0'
        dependencies=['tide 1.0.0','tide 2.0.0']
        [[package]]\nname='tide'\nversion='1.0.0'
        [[package]]\nname='tide'\nversion='2.0.0'";
    fs::write(root.join("Cargo.lock"), lock)?;
    for (dir, version, source) in [
        (
            "west",
            "1.0.0",
            "import core as Sea; export Sea; type Gauge = set;",
        ),
        ("east", "2.0.0", "type Gauge = object;"),
    ] {
        let path = root.join(dir);
        fs::create_dir_all(path.join("src"))?;
        fs::write(path.join("src/lib.rs"), "")?;
        fs::write(
            path.join("Cargo.toml"),
            format!(
                "[package]\nname='tide'\nversion='{version}'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'"
            ),
        )?;
        fs::write(path.join("src/core.miz"), source)?;
    }
    fs::write(
        root.join("src/bay.miz"),
        "import past.core as West; import future.core as East; export West; export East;",
    )?;
    fs::write(
        root.join("src/port.miz"),
        "import .bay as Bay; import core as Ocean; export Bay; export Ocean;",
    )?;
    fs::write(
        root.join("src/inland.miz"),
        "import .bay as Coast; import core as Water;",
    )?;

    // Pin the preimage independently of the resolver and the projection under test.
    let membership = hash_text(
        r#"["2026","e19dce4eaaedd99d18b5efe76083fbf1f8eb4df2d8eec96281d5c2e0afa24335","core","in"]"#,
    );
    let marker = hash_text("module");
    let mut expected =
        BTreeMap::from([(("chart.port export chart.bay".to_owned(), "bay"), marker)]);
    for owner in ["bay", "port"] {
        for (item, value) in [
            ("core", marker),
            ("core predicate in", membership),
            ("tide@1.0.0#west.core", marker),
            (
                "tide@1.0.0#west.core type-alias Gauge",
                hash_text(r#""type [] = set""#),
            ),
            ("tide@2.0.0#east.core", marker),
            (
                "tide@2.0.0#east.core type-alias Gauge",
                hash_text(r#""type [] = object""#),
            ),
        ] {
            expected.insert((format!("chart.{owner} export {item}"), "core"), value);
        }
    }
    let analysis = Analysis::load(&root, &root, None)?;
    assert_eq!(analysis.surface(&root)?, expected);
    analysis.current(&root)?;
    assert_eq!(fs::read_to_string(root.join("Cargo.lock"))?, lock);
    fs::remove_dir_all(root)?;
    Ok(())
}

// Only the method in Proof's sequent header describes the refutation.
// The statement following the producer metadata can contain arbitrary text.
fn sequent_method(
    disposition: &str,
    authority: &str,
    evidence: Option<&str>,
) -> Option<(&'static str, &'static str)> {
    let (header, _) = evidence?.split_once(" producer=")?;
    let (_, method) =
        header.split_once(":assert_false_for_refutation kernel_verified formula_substitution ")?;
    match (disposition, authority, method) {
        ("development", "solver_trusted_batsat", "source-sequent-v1") => {
            Some(("solver_trusted_batsat", "solver-trusted BatSat"))
        }
        ("independent", "dependency", "source-sequent-v1 text-lrat/ordered-rup/v1") => {
            Some(("kernel_checked_lrat", "Kernel-checked LRAT"))
        }
        _ => None,
    }
}

#[test]
fn sequent_method_requires_matching_decision_and_refutation() {
    let header = "vc:digest:assert_false_for_refutation kernel_verified formula_substitution source-sequent-v1";
    let lrat = format!("{header} text-lrat/ordered-rup/v1 producer=vampire");
    let dev = format!("{header} producer=vampire statement={lrat}");
    assert_eq!(
        sequent_method("independent", "dependency", Some(&lrat)),
        Some(("kernel_checked_lrat", "Kernel-checked LRAT"))
    );
    assert_eq!(
        sequent_method("development", "solver_trusted_batsat", Some(&dev)),
        Some(("solver_trusted_batsat", "solver-trusted BatSat"))
    );
    assert_eq!(
        sequent_method("independent", "dependency", Some(&dev)),
        None
    );
    assert_eq!(
        sequent_method("development", "dependency", Some(&lrat)),
        None
    );
    assert_eq!(sequent_method("independent", "dependency", None), None);
}

fn dispatch(
    command: &str,
    package: Option<&str>,
    json: bool,
) -> Result<Vec<(String, EvaluatedClaimClosure)>, Box<dyn std::error::Error>> {
    let root = env::current_dir()?;
    let workspace = WorkspaceRoot::new(root.to_str().ok_or("non-Unicode workspace")?);
    let toolchain = env!("CARGO_PKG_VERSION").parse()?;
    let inputs = default_runtime_hash(&root, None).ok_or("expected Cargo.toml and Cargo.lock")?;
    let explain = !json && command != "watch";
    let selection = LockedWorkspace::read(&workspace, package).map_err(|error| {
        // The enclosing manifest/lock pair is only a hint. Require Cargo to
        // confirm this directory is a member before suggesting a different root.
        if explain
            && root
                .join("Cargo.lock")
                .symlink_metadata()
                .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
            && let Some(parent) = root
                .ancestors()
                .skip(1)
                .find(|dir| dir.join("Cargo.toml").is_file() && dir.join("Cargo.lock").is_file())
            && let Some(path) = parent.to_str()
            && let Ok(graph) = read_cargo_workspace(&WorkspaceRoot::new(path), &toolchain)
            && let Some((key, _)) = graph
                .iter()
                .find(|(_, p)| p.workspace_member && p.root == root)
        {
            return format!(
                "started in member {}@{}. Run from workspace root {path:?}",
                key.name, key.version
            );
        }
        error
    })?;
    let packages = selection.packages();
    let members = selection.members().collect::<Vec<_>>();
    if members.is_empty() || package.is_some() && members.len() != 1 {
        let message = "expected a matching Mizar workspace member";
        if explain
            && members.is_empty()
            && let Some(name) = package
        {
            let excluded = packages
                .iter()
                .filter(|(key, p)| key.name == name && !p.workspace_member)
                .map(|(key, _)| format!("{}@{}", key.name, key.version))
                .collect::<Vec<_>>();
            if !excluded.is_empty() {
                return Err(
                    format!("{message} (non-member packages: {})", excluded.join(", ")).into(),
                );
            }
        }
        return Err(message.into());
    }

    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut formatting = None;
    let mut sources = Vec::new();
    for (key, member, _) in &members {
        if command == "clean" {
            continue;
        }
        for file in &member.files {
            let path = member.root.join(&file.normalized_path);
            let text = fs::read_to_string(&path)
                .map_err(|e| format!("{} {}: {e}", key.name, file.normalized_path))?;
            if command == "fmt" && formatting.is_none() {
                let missing_newline = !text.is_empty() && !text.ends_with('\n');
                let needs_normalization = mizar_session::normalize_source_text(&text).1.is_some();
                let detail = match (needs_normalization, missing_newline) {
                    (false, false) => None,
                    _ if json => Some(""),
                    (true, false) => Some(" (Session normalization)"),
                    (false, true) => Some(" (missing final newline)"),
                    (true, true) => Some(" (Session normalization and missing final newline)"),
                };
                formatting = detail.map(|reason| {
                    format!(
                        "{} {}: formatting required{reason}",
                        key.name, file.normalized_path
                    )
                });
            }
            sources.push((path, text));
        }
    }
    let current = || -> Result<(), Box<dyn std::error::Error>> {
        if read_cargo_workspace(&workspace, &toolchain).as_ref() != Ok(packages)
            || default_runtime_hash(&root, None) != Some(inputs)
            || members
                .iter()
                .any(|(_, p, h)| default_runtime_hash(&p.root, None) != Some(*h))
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
        return formatting.map_or(Ok(Vec::new()), |reason| Err(reason.into()));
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
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    return current().map(|()| Vec::new());
                }
                Err(error) => return Err(format!("unsafe cache directory: {error}").into()),
            };
        }
        let identity =
            |stat: &fs::Metadata| (stat.dev(), stat.ino(), stat.ctime(), stat.ctime_nsec());
        let mut files = BTreeMap::new();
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
            files.insert(entry.path(), identity(&stat));
        }
        current()?;
        if target_directory()? != target || fs::read_link(pinned(&dir))? != directory {
            return Err("stale cache directory".into());
        }
        // Cargo ran after validation. Check the entire pinned set again before
        // unlinking even the first blob, then guard each unlink as before.
        let current_files = fs::read_dir(pinned(&dir))?
            .map(|entry| {
                let entry = entry?;
                Ok((entry.path(), identity(&entry.metadata()?)))
            })
            .collect::<std::io::Result<BTreeMap<_, _>>>()?;
        if current_files != files {
            return Err("stale cache entry".into());
        }
        for (path, expected) in files {
            if identity(&fs::symlink_metadata(&path)?) != expected {
                return Err("stale cache entry".into());
            }
            fs::remove_file(path)?;
        }
        return Ok(Vec::new());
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
    let mut claims = Vec::new();
    for (key, member, _) in &members {
        if command == "build" && member.dependency_policy.is_some() {
            let analysis = Analysis::load(&root, &member.root, None)?;
            if &analysis.packages != packages {
                return Err("stale policy inputs".into());
            }
            let report = analysis.dependencies(true)?;
            graphs.extend(
                analysis
                    .graphs
                    .into_values()
                    .map(|g| (g, analysis.snapshot)),
            );
            fresh(&graphs)?;
            if report["success"] != true {
                return Err(
                    format!("dependency policy violation: {}", report["violations"]).into(),
                );
            }
        }
        let result = stage(&workspace, &selection, key, &mut graphs, explain);
        fresh(&graphs)?;
        match result.map_err(|error| match member.files.as_slice() {
            [file] => format!("{} {}: {error}", key.name, file.normalized_path),
            _ => format!("{}: {error}", key.name),
        })? {
            Staged::Definitions => {}
            Staged::Rust(rust) => exports.push((key, rust)),
            Staged::Sequent(claim) => claims.push((key.name.clone(), *claim)),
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
    Ok(claims)
}

enum Staged {
    Definitions,
    Rust(String),
    Sequent(Box<EvaluatedClaimClosure>),
}

fn stage(
    workspace: &WorkspaceRoot,
    selection: &LockedWorkspace,
    key: &CargoPackageKey,
    graphs: &mut Vec<(ModuleResolver, BuildSnapshotId)>,
    explain: bool,
) -> Result<Staged, Box<dyn std::error::Error>> {
    let packages = selection.packages();
    let client = &packages[key];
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
    let multiple = client.files.len() > 1;
    if client.edition.as_str() != "2026"
        || matches!(client.files.as_slice(), [file] if file.source_relative_path.contains('/'))
    {
        return Err("expected a top-level 2026 module".into());
    }
    let mut policy = VerifierPolicy::development();
    if client.dependencies.is_empty() {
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
    }
    // Snapshot the locked candidate inputs. Only actual import edges select
    // external modules for verification, including imports without a call.
    let mut dependencies = BTreeSet::new();
    let mut pending = client.dependencies.values().collect::<Vec<_>>();
    while let Some(dep) = pending.pop() {
        if dependencies.insert(dep) {
            pending.extend(packages[dep].dependencies.values());
        }
    }
    let mut sources = Vec::new();
    let modules = std::iter::once(client)
        .chain(dependencies.iter().map(|k| &packages[*k]))
        .flat_map(|package| {
            package
                .files
                .iter()
                .map(move |f| (package, f.source_relative_path.as_str()))
        });
    for (package, relative) in modules {
        let path = package.root.join("src").join(relative);
        let module = relative
            .strip_suffix(".miz")
            .ok_or("invalid module")?
            .replace('/', ".");
        sources.push((
            DiskSourceLoader::new(&package.root),
            SourceInput {
                package_id: package.package_id.clone(),
                module_path: ModulePath::new(module),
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
    use mizar_resolve::env::SymbolKind;
    let hashes = loaded
        .iter()
        .map(|(source, input)| {
            (
                ModuleId::new(input.package_id.clone(), input.module_path.clone()),
                source.source_hash,
            )
        })
        .collect::<BTreeMap<_, _>>();
    let start = graphs.len();
    let mut pending = hashes
        .keys()
        .filter(|m| m.package() == &client.package_id)
        .collect::<BTreeSet<_>>();
    if pending.len() != client.files.len() || pending.is_empty() {
        return Err("incomplete source closure".into());
    }
    let mut seen = BTreeSet::new();
    while let Some(entry) = pending.pop_first() {
        seen.insert(entry);
        let graph = if !multiple && client.dependencies.is_empty() {
            selection.load_local(key, entry, hashes[entry], snapshot.id, &ids)
        } else {
            ModuleResolver::load(
                workspace,
                entry,
                hashes[entry],
                snapshot.id,
                &ids,
                &Default::default(),
            )
        }
        .map_err(|error| {
            if multiple {
                format!(
                    "src/{}.miz: {error}",
                    entry.path().as_str().replace('.', "/")
                )
            } else {
                error
            }
        })?;
        for view in graph.import_views() {
            let (id, hash) = hashes
                .get_key_value(view.module())
                .ok_or("incomplete source closure")?;
            if graph
                .source(id)
                .and_then(|(s, _)| s.source_context())
                .is_none_or(|s| s.source_hash != *hash)
            {
                return Err("stale staging inputs".into());
            }
            if !seen.contains(id) {
                pending.insert(id);
            }
        }
        graphs.push((graph, snapshot.id));
    }
    let owned = graphs[start..]
        .iter()
        .map(|(g, _)| (g.entry(), g))
        .collect::<BTreeMap<_, _>>();
    let has = |g: &ModuleResolver, kind| {
        g.source(g.entry())
            .is_some_and(|(_, symbols)| symbols.symbols().iter().any(|s| s.kind() == kind))
    };
    let root = owned.values().copied().find(|g| {
        g.entry().package() == &client.package_id && owned.keys().all(|id| g.source(id).is_some())
    });
    // Separate library roots have no executable or theorem entry point.
    // Keep disconnected programs and proof claims out of this route.
    if root.is_none()
        && owned.values().any(|g| {
            [
                SymbolKind::Algorithm,
                SymbolKind::Theorem,
                SymbolKind::Lemma,
            ]
            .iter()
            .any(|&kind| has(g, kind))
        })
    {
        return Err("expected one Mizar source closure".into());
    }
    let mut ordered = BTreeSet::new();
    let mut order = Vec::new();
    for g in owned.values() {
        for view in g.import_views() {
            if ordered.insert(view.module()) {
                order.push(owned[view.module()]);
            }
        }
    }
    let current_inputs = || -> Result<(), Box<dyn std::error::Error>> {
        if &read_cargo_workspace(workspace, &toolchain)? != packages
            || default_runtime_hash(&client.root, Some(client)) != Some(inputs)
            || owned
                .values()
                .any(|g| g.current_interface(snapshot.id).is_none())
        {
            return Err("stale staging inputs".into());
        }
        Ok(())
    };
    if !multiple
        && owned.len() == 1
        && has(order[0], SymbolKind::Theorem)
        && !has(order[0], SymbolKind::Algorithm)
    {
        if !client.dependencies.is_empty() {
            return Err("unsupported theorem dependencies".into());
        }
        let graph = root.ok_or("expected one Mizar source closure")?;
        let (source, symbols) = graph.source(graph.entry()).ok_or("missing entry")?;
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
        return Ok(Staged::Sequent(Box::new(claim)));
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
    let mut foundations = owned.keys().copied().filter(|id| {
        id.path().as_str() == "boolean"
            && packages
                .iter()
                .any(|(k, p)| k.name == "base" && &p.package_id == id.package())
    });
    let boolean = foundations.next();
    if foundations.next().is_some() {
        return Err("ambiguous Boolean foundation".into());
    }
    let foundation = |module: &ModuleResolver| -> Result<_, String> {
        let (library, symbols) = module.source(module.entry()).ok_or("missing Base source")?;
        check_source_boolean_foundation(
            library,
            &project(library)?,
            symbols,
            module.entry(),
            member,
        )
    };
    let boolean = if let Some(boolean) = boolean
        && boolean.package() != &client.package_id
        && owned.values().any(|g| has(g, SymbolKind::Algorithm))
    {
        if client
            .dependencies
            .get("base")
            .is_none_or(|k| &packages[k].package_id != boolean.package())
            || order
                .iter()
                .any(|g| g.entry().package() != &client.package_id && g.entry() != boolean)
        {
            return Err("incomplete source closure".into());
        }
        boolean
    } else {
        let mut available = Vec::new();
        let mut programs = Vec::new();
        let describe = |id: &ModuleId, error: String| {
            let path = id.path().as_str();
            if explain
                && id.package() != &client.package_id
                && owned
                    .keys()
                    .any(|&other| other != id && other.path() == id.path())
                && let Some((owner, package)) =
                    packages.iter().find(|(_, p)| &p.package_id == id.package())
            {
                let origin = if owner.name == key.name
                    && owner.version == key.version
                    && let Ok(dir) = package.root.strip_prefix(workspace.as_str())
                {
                    format!("from {dir:?}, ")
                } else {
                    String::new()
                };
                return format!(
                    "dependency {}@{} {path} ({origin}selected {}@{}): {error}",
                    owner.name, owner.version, key.name, key.version
                );
            }
            format!("{path}: {error}")
        };
        current_inputs()?;
        for module in &order {
            let id = module.entry();
            let package = packages
                .values()
                .find(|p| &p.package_id == id.package())
                .ok_or("missing package")?;
            if package.edition.as_str() != "2026"
                || default_runtime_hash(&package.root, Some(package)).is_none()
            {
                return Err("invalid module inputs".into());
            }
            for scope in [&package.workspace_policy, &package.policy] {
                for settings in std::iter::once(&scope.base).chain(scope.profiles.get("dev")) {
                    if !settings.allow.is_empty()
                        || settings.proof_evidence
                        || settings.optional_checks == Some(true)
                    {
                        return Err("unsupported definition policy".into());
                    }
                }
            }
            if boolean == Some(id) {
                foundation(module)?;
                continue;
            }
            mizar_checker::source_sequent::check_module_references(module)
                .map_err(|e| describe(id, e))?;
        }
        current_inputs()?;
        for module in &order {
            let id = module.entry();
            if module.is_reexport_only() || boolean == Some(id) {
                continue;
            }
            let describe = |e| describe(id, e);
            if !module.imports().exports().is_empty() {
                return Err(describe("algorithms.unsupported_source_types".into()).into());
            }
            use mizar_core::core_ir::{CoreAlgorithmStmtKind as Stmt, CoreIr, CoreIrParts};
            let start = programs.len();
            let math = if has(module, SymbolKind::Algorithm) {
                if id.package() != &client.package_id {
                    return Err("unsupported external Algorithm".into());
                }
                let (math, blocks) = mizar_core::elaborator::lower_set_module(module, &available)
                    .map_err(describe)?;
                let (_, symbols) = module.source(id).ok_or("missing entry")?;
                for core in blocks {
                    let (_, entry) = core.algorithms().iter().next().ok_or("missing Algorithm")?;
                    let original = symbols
                        .symbols()
                        .get(&entry.symbol)
                        .ok_or("missing Algorithm")?;
                    available.push(entry.symbol.clone());
                    programs.push((core, original.primary_spelling()));
                }
                math
            } else {
                true
            };
            let asserted = |core: &CoreIr| {
                core.algorithm_statements()
                    .iter()
                    .any(|(_, stmt)| matches!(stmt.kind, Stmt::Assert { .. }))
            };
            let local = &mut programs[start..];
            if math || local.iter().any(|(core, _)| asserted(core)) {
                mizar_proof::status::check_staged_definitions(
                    module,
                    snapshot.id,
                    &policy,
                    &available,
                )
                .map_err(describe)?;
                // Project only after checking the entire current module. Raw
                // Core with assertions stays inadmissible to transfer Codegen.
                for (core, _) in local {
                    if !asserted(core) {
                        continue;
                    }
                    let mut algorithms = core.algorithms().clone();
                    for (_, entry) in algorithms.iter_mut() {
                        entry.statements.retain(|&id| {
                            !matches!(
                                core.algorithm_statements().get(id).map(|s| &s.kind),
                                Some(Stmt::Assert { .. })
                            )
                        });
                    }
                    *core = CoreIr::try_new(CoreIrParts {
                        source_id: core.source_id(),
                        module_id: core.module_id().clone(),
                        items: core.items().clone(),
                        terms: core.terms().clone(),
                        formulas: core.formulas().clone(),
                        definitions: core.definitions().clone(),
                        proofs: core.proofs().clone(),
                        proof_nodes: core.proof_nodes().clone(),
                        algorithms,
                        algorithm_statements: core.algorithm_statements().clone(),
                        generated: core.generated().clone(),
                        obligation_seeds: core.obligation_seeds().clone(),
                        source_map: core.source_map().clone(),
                        diagnostics: core.diagnostics().clone(),
                    })?;
                }
            }
        }
        current_inputs()?;
        return if programs.is_empty() {
            Ok(Staged::Definitions)
        } else {
            Ok(Staged::Rust(mizar_codegen::emit_set_transfers(&programs)?))
        };
    };
    let foundation = foundation(owned[boolean])?;
    order.retain(|g| g.entry() != boolean);
    // Keep each Core, CFG and validation alive for later consumers. Only
    // checked children are available to VC, keyed by their original symbols.
    let mut slots = Vec::new();
    slots.resize_with(order.len(), || (None, None));
    let mut available = Vec::new();
    let mut rust = String::new();
    current_inputs()?;
    for (module, (program, validation)) in order.iter().zip(&mut slots) {
        let (source, symbols) = module.source(module.entry()).ok_or("missing entry")?;
        let describe = |error: String| {
            if multiple {
                format!("{}: {error}", module.entry().path().as_str())
            } else {
                error
            }
        };
        let typed = project(source)?;
        let check = if multiple {
            check_importing_boolean_algorithm_types(
                module,
                &typed,
                foundation.symbols(),
                foundation.mode(),
            )
        } else {
            check_source_boolean_algorithm_types(
                source,
                &typed,
                symbols,
                foundation.symbols(),
                foundation.mode(),
            )
        }
        .map_err(describe)?;
        let core = mizar_core::elaborator::lower_source_algorithms(&check).map_err(describe)?;
        let flow = mizar_core::control_flow::build_control_flow_ir(&core);
        let (core, flow) = program.insert((core, flow));
        let checked = if multiple {
            check_importing_boolean_algorithm(
                module,
                &typed,
                &foundation,
                core,
                flow,
                snapshot.id,
                &available,
            )
        } else {
            check_source_boolean_algorithm(
                source,
                &typed,
                symbols,
                &foundation,
                core,
                flow,
                snapshot.id,
            )
        }
        .map_err(describe)?;
        if multiple && !checked.assumptions().is_empty() {
            return Err(describe("unsupported Algorithm assumption".into()).into());
        }
        let checked = &*validation.insert(checked);
        available.push(checked);
        if checked.boolean_theorems().is_empty() {
            if !multiple {
                return Err("expected computation theorems".into());
            }
            let effective =
                mizar_proof::claim::boolean_policy(checked, &policy).map_err(describe)?;
            let optional = effective.optional_checks().unwrap_or(false);
            let (export, _) =
                mizar_codegen::emit_boolean(checked, false, optional).map_err(describe)?;
            rust.push_str(&export);
            continue;
        }

        // The caller's Cargo build never holds a target lock during proof-time staging.
        let scratch = env::temp_dir().join(format!("mizar-stage-{}", process::id()));
        fs::DirBuilder::new().mode(0o700).create(&scratch)?;
        let cancel = CancellationSignal::default();
        let staged = BooleanRuntime::stage(checked, &policy, &scratch, &cancel)
            .map_err(|error| format!("staging failed: {error:?}"))
            .and_then(|runtime| {
                runtime.publish_computations(checked, &policy, &cancel)?;
                Ok(runtime)
            });
        fs::remove_dir_all(scratch)?;
        rust.push_str(staged.map_err(describe)?.export().0);
        if checked.runtime_context().is_none() {
            return Err("stale staging inputs".into());
        }
    }
    current_inputs()?;
    Ok(Staged::Rust(rust))
}
