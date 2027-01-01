use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};

use mizar_build::module_index::WorkspaceSourceFile;
use mizar_driver::{
    cli::{
        CliBatchInput, CliBuildProfile, CliExitCode, CliInvocation, CliMessageFormat,
        CliSnapshotInputs, run_batch, run_batch_with_driver,
    },
    driver::CompilerDriver,
    request::SourceInputSet,
};
use mizar_session::{
    BuildRequestId, BuildSessionId, BuildSnapshotId, DependencyArtifactRef, Edition, Hash, IdError,
    InMemorySessionIdAllocator, ModulePath, NormalizedPath, PackageId, SessionIdAllocator,
    SnapshotLeaseId, SnapshotRegistry, SourceId, SourceMapId, SourceOrigin, SourceVersion,
    ToolchainInfo, WorkspaceRoot, normalize_source_path,
};

static NEXT_FIXTURE_ID: AtomicUsize = AtomicUsize::new(0);

#[test]
fn parse_build_arguments_into_batch_request_controls() {
    let invocation = CliInvocation::parse([
        "mizar",
        "build",
        "--workspace",
        "workspace",
        "--package",
        "alpha",
        "--profile",
        "release",
        "--target",
        "alpha.main",
        "--jobs",
        "4",
        "--locked",
        "--no-incremental",
        "--message-format",
        "json",
        "--quiet",
    ])
    .expect("fixture arguments parse");

    assert_eq!(invocation.workspace, "workspace");
    assert_eq!(invocation.packages, vec!["alpha"]);
    assert_eq!(invocation.profile, CliBuildProfile::Release);
    assert_eq!(invocation.targets, vec!["alpha.main"]);
    assert_eq!(invocation.jobs, 4);
    assert!(invocation.locked);
    assert!(!invocation.incremental);
    assert_eq!(invocation.message_format, CliMessageFormat::Json);
    assert!(invocation.quiet);

    let draft = invocation.request_draft(&snapshot_inputs(SourceInputSet::default(), 10));
    assert_eq!(draft.workspace_root, WorkspaceRoot::new("workspace"));
    assert_eq!(draft.profile.name, "release");
    assert_eq!(
        draft
            .targets
            .packages
            .iter()
            .map(PackageId::as_str)
            .collect::<Vec<_>>(),
        vec!["alpha"]
    );
    assert_eq!(
        draft
            .targets
            .modules
            .iter()
            .map(ModulePath::as_str)
            .collect::<Vec<_>>(),
        vec!["alpha.main"]
    );
}

#[test]
fn batch_success_renders_human_progress_from_event_stream() {
    let output = run_batch(
        ["build", "--workspace", "workspace"],
        batch_input(Vec::new(), SourceInputSet::default(), 20),
    );

    assert_eq!(output.exit_code, CliExitCode::Success);
    assert_eq!(output.process_code(), 0);
    assert!(output.stdout.is_empty());
    assert_eq!(
        human_event_kinds(&output.stderr),
        [
            "session_accepted",
            "snapshot_captured",
            "planning_ready",
            "task_progress",
            "session_finished"
        ]
    );
    assert_eq!(human_scheduler_events(&output.stderr), ["task_finished"]);
    assert!(output.stderr.contains("session_finished outcome=succeeded"));
}

#[test]
fn missing_phase_services_exit_unavailable_without_fake_publications() {
    let source_inputs = SourceInputSet {
        versions: vec![source_version("src/main.miz", "main", 30)],
    };
    let output = run_batch(
        ["build", "--workspace", "workspace"],
        batch_input(
            vec![WorkspaceSourceFile::new("src/main.miz", "main.miz")],
            source_inputs,
            31,
        ),
    );

    assert_eq!(output.exit_code, CliExitCode::UnavailableOwner);
    assert!(output.stdout.is_empty());
    assert!(output.stderr.contains("phase_service_gap"));
    assert!(
        output
            .stderr
            .contains("availability=external_dependency_gap")
    );
    assert!(output.stderr.contains("session_finished outcome=blocked"));
    assert!(!output.stderr.contains("artifact_boundary"));
    assert!(!output.stderr.contains("diagnostics_ready"));
}

#[test]
fn json_progress_uses_protocol_agnostic_event_records() {
    let output = run_batch(
        [
            "mizar",
            "build",
            "--workspace",
            "workspace",
            "--message-format",
            "json",
        ],
        batch_input(Vec::new(), SourceInputSet::default(), 40),
    );

    assert_eq!(output.exit_code, CliExitCode::Success);
    assert!(output.stderr.is_empty());
    assert_eq!(
        json_event_kinds(&output.stdout),
        [
            "session_accepted",
            "snapshot_captured",
            "planning_ready",
            "task_progress",
            "session_finished"
        ]
    );
    assert_eq!(json_scheduler_events(&output.stdout), ["task_finished"]);
    assert!(!output.stdout.contains("jsonrpc"));
}

#[test]
fn manifest_errors_exit_build_failed_with_diagnostics_bridge_gap() {
    let mut input = batch_input(Vec::new(), SourceInputSet::default(), 45);
    input.package_manifest = "not = [valid".to_owned();

    let output = run_batch(["build", "--workspace", "workspace"], input);

    assert_eq!(output.exit_code, CliExitCode::BuildFailed);
    assert_eq!(output.process_code(), 1);
    assert!(output.stdout.is_empty());
    assert!(output.stderr.contains("owner_gap owner=manifest"));
    assert!(
        output
            .stderr
            .contains("classification=external_dependency_gap diagnostics=")
    );
}

#[test]
fn manifest_errors_render_structured_json_diagnostics_bridge_gap() {
    let mut input = batch_input(Vec::new(), SourceInputSet::default(), 46);
    input.package_manifest = "not = [valid".to_owned();

    let output = run_batch(
        [
            "build",
            "--workspace",
            "workspace",
            "--message-format",
            "json",
        ],
        input,
    );

    assert_eq!(output.exit_code, CliExitCode::BuildFailed);
    assert!(output.stderr.is_empty());
    assert_eq!(
        output.stdout,
        "{\"schema_version\":1,\"kind\":\"owner_gap\",\"owner\":\"manifest\",\"classification\":\"external_dependency_gap\",\"diagnostics\":1}\n"
    );
}

#[test]
fn driver_diagnostics_errors_render_explicit_bridge_gap_after_events() {
    let source_inputs = SourceInputSet {
        versions: vec![source_version("src/main.miz", "main", 47)],
    };
    let output = run_batch(
        ["build", "--workspace", "workspace"],
        batch_input(
            vec![WorkspaceSourceFile::new("src/main.miz", "../bad.miz")],
            source_inputs,
            48,
        ),
    );

    assert_eq!(output.exit_code, CliExitCode::BuildFailed);
    assert_eq!(output.process_code(), 1);
    assert!(output.stdout.is_empty());
    assert_eq!(
        human_event_kinds(&output.stderr),
        [
            "session_accepted",
            "snapshot_captured",
            "planning_ready",
            "session_finished"
        ]
    );
    assert!(output.stderr.contains("planning_ready status=failed"));
    assert!(output.stderr.contains("session_finished outcome=failed"));
    assert!(output.stderr.contains("owner_gap owner=module_index"));
    assert!(
        output
            .stderr
            .contains("classification=external_dependency_gap diagnostics=")
    );
}

#[test]
fn driver_diagnostics_errors_render_structured_json_bridge_gap() {
    let source_inputs = SourceInputSet {
        versions: vec![source_version("src/main.miz", "main", 49)],
    };
    let output = run_batch(
        [
            "build",
            "--workspace",
            "workspace",
            "--message-format",
            "json",
        ],
        batch_input(
            vec![WorkspaceSourceFile::new("src/main.miz", "../bad.miz")],
            source_inputs,
            50,
        ),
    );

    assert_eq!(output.exit_code, CliExitCode::BuildFailed);
    assert!(output.stderr.is_empty());
    assert_eq!(
        json_event_kinds(&output.stdout),
        [
            "session_accepted",
            "snapshot_captured",
            "planning_ready",
            "session_finished",
            "owner_gap"
        ]
    );
    assert!(output.stdout.contains(
        "{\"schema_version\":1,\"kind\":\"owner_gap\",\"owner\":\"module_index\",\"classification\":\"external_dependency_gap\",\"diagnostics\":1}"
    ));
}

#[test]
fn superseded_batch_submission_maps_to_cancelled_exit_code() {
    let ids = InMemorySessionIdAllocator::new();
    let snapshots = SnapshotRegistry::new();
    let mut driver = CompilerDriver::default();
    let first = run_batch_with_driver(
        ["build", "--workspace", "workspace"],
        batch_input(Vec::new(), SourceInputSet::default(), 70),
        &mut driver,
        &ids,
        &snapshots,
    );
    assert_eq!(first.exit_code, CliExitCode::Success);

    let second = run_batch_with_driver(
        ["build", "--workspace", "workspace"],
        batch_input(Vec::new(), SourceInputSet::default(), 71),
        &mut driver,
        &ids,
        &snapshots,
    );

    assert_eq!(second.exit_code, CliExitCode::Cancelled);
    assert_eq!(second.process_code(), 4);
    assert_eq!(
        human_event_kinds(&second.stderr),
        [
            "session_accepted",
            "snapshot_captured",
            "publication_suppressed",
            "session_finished"
        ]
    );
    assert!(
        second
            .stderr
            .contains("session_finished outcome=superseded")
    );
}

#[test]
fn usage_errors_have_stable_exit_code_before_driver_submission() {
    let output = run_batch(
        ["build", "--jobs", "0"],
        batch_input(Vec::new(), SourceInputSet::default(), 50),
    );

    assert_eq!(output.exit_code, CliExitCode::Usage);
    assert_eq!(output.process_code(), 2);
    assert!(output.stdout.is_empty());
    assert!(output.stderr.contains("usage_error"));
    assert!(output.stderr.contains("jobs must be at least 1"));
}

#[test]
fn usage_errors_honor_json_message_format() {
    let output = run_batch(
        ["build", "--message-format", "json", "--jobs", "0"],
        batch_input(Vec::new(), SourceInputSet::default(), 51),
    );

    assert_eq!(output.exit_code, CliExitCode::Usage);
    assert!(output.stderr.is_empty());
    assert_eq!(
        output.stdout,
        "{\"schema_version\":1,\"kind\":\"usage_error\",\"reason\":\"jobs must be at least 1\"}\n"
    );
}

#[test]
fn quiet_output_still_uses_session_finished_event_only() {
    let output = run_batch(
        [
            "build",
            "--workspace",
            "workspace",
            "--quiet",
            "--message-format",
            "json",
        ],
        batch_input(Vec::new(), SourceInputSet::default(), 52),
    );

    assert_eq!(output.exit_code, CliExitCode::Success);
    assert_eq!(json_event_kinds(&output.stdout), ["session_finished"]);
    assert!(!output.stdout.contains("final_state"));
}

#[test]
fn real_argv0_path_is_accepted() {
    let output = run_batch(
        ["/usr/local/bin/mizar", "build", "--workspace", "workspace"],
        batch_input(Vec::new(), SourceInputSet::default(), 53),
    );

    assert_eq!(output.exit_code, CliExitCode::Success);
}

#[test]
fn manifest_path_requires_real_resolution_owner() {
    let output = run_batch(
        [
            "build",
            "--workspace",
            "workspace",
            "--manifest-path",
            "alpha/Mizar.toml",
        ],
        batch_input(Vec::new(), SourceInputSet::default(), 54),
    );

    assert_eq!(output.exit_code, CliExitCode::UnavailableOwner);
    assert!(output.stderr.contains("owner=manifest_path_resolution"));
}

#[test]
fn locked_requires_existing_lockfile_input() {
    let mut input = batch_input(Vec::new(), SourceInputSet::default(), 55);
    input.lockfile_existing = false;

    let output = run_batch(["build", "--locked"], input);

    assert_eq!(output.exit_code, CliExitCode::Usage);
    assert!(
        output
            .stderr
            .contains("locked build requires an existing lockfile")
    );
}

#[test]
fn unresolved_target_selection_exits_unavailable_before_submit() {
    let output = run_batch(
        [
            "build",
            "--workspace",
            "workspace",
            "--target",
            "alpha.main",
        ],
        batch_input(Vec::new(), SourceInputSet::default(), 56),
    );

    assert_eq!(output.exit_code, CliExitCode::UnavailableOwner);
    assert!(output.stderr.contains("owner=target_resolution"));
}

#[test]
fn nonmatching_package_selection_exits_unavailable_before_submit() {
    let output = run_batch(
        ["build", "--workspace", "workspace", "--package", "beta"],
        batch_input(Vec::new(), SourceInputSet::default(), 57),
    );

    assert_eq!(output.exit_code, CliExitCode::UnavailableOwner);
    assert!(output.stderr.contains("owner=package_selection"));
}

#[test]
fn source_layout_must_match_snapshot_inputs() {
    let source_inputs = SourceInputSet {
        versions: vec![source_version("src/other.miz", "other", 58)],
    };
    let output = run_batch(
        ["build", "--workspace", "workspace"],
        batch_input(
            vec![WorkspaceSourceFile::new("src/main.miz", "main.miz")],
            source_inputs,
            59,
        ),
    );

    assert_eq!(output.exit_code, CliExitCode::UnavailableOwner);
    assert!(output.stderr.contains("owner=source_snapshot_inputs"));
}

#[test]
fn source_layout_module_must_match_snapshot_inputs() {
    let source_inputs = SourceInputSet {
        versions: vec![source_version("src/main.miz", "other", 60)],
    };
    let output = run_batch(
        ["build", "--workspace", "workspace"],
        batch_input(
            vec![WorkspaceSourceFile::new("src/main.miz", "main.miz")],
            source_inputs,
            61,
        ),
    );

    assert_eq!(output.exit_code, CliExitCode::UnavailableOwner);
    assert!(output.stderr.contains("owner=source_snapshot_inputs"));
}

#[test]
fn matching_package_selection_runs_single_package_input() {
    let output = run_batch(
        ["build", "--workspace", "workspace", "--package", "alpha"],
        batch_input(Vec::new(), SourceInputSet::default(), 62),
    );

    assert_eq!(output.exit_code, CliExitCode::Success);
}

#[test]
fn request_id_allocation_failure_maps_to_internal_error() {
    let snapshots = SnapshotRegistry::with_allocator(FailingAllocator);
    let mut driver = CompilerDriver::default();
    let output = run_batch_with_driver(
        ["build", "--workspace", "workspace"],
        batch_input(Vec::new(), SourceInputSet::default(), 63),
        &mut driver,
        &FailingAllocator,
        &snapshots,
    );

    assert_eq!(output.exit_code, CliExitCode::InternalError);
    assert_eq!(output.process_code(), 101);
    assert_eq!(
        output.stderr,
        "mizar build: internal_error kind=request_id_allocation\n"
    );
}

#[test]
fn request_id_allocation_failure_honors_json_message_format() {
    let snapshots = SnapshotRegistry::with_allocator(FailingAllocator);
    let mut driver = CompilerDriver::default();
    let output = run_batch_with_driver(
        [
            "build",
            "--workspace",
            "workspace",
            "--message-format",
            "json",
        ],
        batch_input(Vec::new(), SourceInputSet::default(), 64),
        &mut driver,
        &FailingAllocator,
        &snapshots,
    );

    assert_eq!(output.exit_code, CliExitCode::InternalError);
    assert!(output.stderr.is_empty());
    assert_eq!(
        output.stdout,
        "{\"schema_version\":1,\"kind\":\"internal_error\",\"error\":\"request_id_allocation\"}\n"
    );
}

#[test]
fn cli_source_keeps_non_owner_boundaries_out() {
    let source = fs::read_to_string(crate_root().join("src/cli.rs")).unwrap();
    let mut violations = Vec::new();

    for forbidden in [
        "PublicationToken",
        "serialize_artifact",
        "commit_manifest",
        "DocumentUri",
        "JsonRpc",
        "DiagnosticId",
        "TrustedStatus",
        "KernelAcceptance",
        "cache_compatibility",
        "SyntheticOutputRef",
        "fake_output",
        "mizar_artifact",
        "output_path",
        "committed_path",
        "ArtifactOwner",
        "artifact_owner",
        "artifact_serial",
        "ProofAcceptance",
        "proof_acceptance",
        "ProofPolicy",
        "CacheCompatibility",
        "phase_semantics",
        "SemanticChecker",
        "TypeChecker",
        "NameResolver",
        "VcGenerator",
    ] {
        if source.contains(forbidden) {
            violations.push(forbidden);
        }
    }

    assert!(
        violations.is_empty(),
        "CLI source must not claim non-owner authority: {violations:?}"
    );
}

fn batch_input(
    files: Vec<WorkspaceSourceFile>,
    source_inputs: SourceInputSet,
    seed: u8,
) -> CliBatchInput {
    CliBatchInput::new(
        r#"
        [package]
        name = "alpha"
        version = "0.1.0"
        "#,
        r#"
        schema_version = 1

        [[package]]
        name = "alpha"
        version = "0.1.0"
        source = { kind = "workspace", path = "alpha" }
        dependencies = []
        "#,
        "alpha",
        files,
        snapshot_inputs(source_inputs, seed),
    )
}

fn snapshot_inputs(source_inputs: SourceInputSet, seed: u8) -> CliSnapshotInputs {
    CliSnapshotInputs::new(
        source_inputs,
        mizar_driver::request::DependencyInputSet::new(
            vec![DependencyArtifactRef::new(
                "kernel/base.vo",
                hash(seed.wrapping_add(1)),
            )],
            hash(seed.wrapping_add(2)),
            ToolchainInfo::new("mizar-evo-cli-test"),
        ),
        mizar_driver::request::VerifierConfigInput::new(hash(seed.wrapping_add(3))),
    )
}

fn source_version(path: &str, module: &str, seed: u8) -> SourceVersion {
    let fixture = SourcePathFixture::new();
    fixture.write(path, "");
    SourceVersion {
        source_id: InMemorySessionIdAllocator::new()
            .next_source_id(snapshot_id(seed))
            .unwrap(),
        package_id: PackageId::new("alpha"),
        module_path: ModulePath::new(module),
        normalized_path: normalized_path(fixture.root(), path),
        source_hash: hash(seed),
        edition: Edition::new("2026"),
        origin: SourceOrigin::Disk,
    }
}

fn hash(first_byte: u8) -> Hash {
    let mut bytes = [0; Hash::BYTE_LEN];
    bytes[0] = first_byte;
    Hash::from_bytes(bytes)
}

fn snapshot_id(seed: u8) -> BuildSnapshotId {
    let serialized = format!(
        "mizar-session-build-snapshot-v1:{}",
        format!("{seed:02x}").repeat(Hash::BYTE_LEN)
    );
    BuildSnapshotId::from_published_schema_str(&serialized).unwrap()
}

fn normalized_path(root: &Path, path: &str) -> NormalizedPath {
    normalize_source_path(root, Path::new(path)).unwrap()
}

fn crate_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn human_event_kinds(output: &str) -> Vec<&str> {
    output
        .lines()
        .filter_map(|line| line.strip_prefix("mizar build: "))
        .filter(|line| !line.starts_with("owner_gap "))
        .filter(|line| !line.starts_with("usage_error "))
        .filter(|line| !line.starts_with("internal_error "))
        .filter_map(|line| line.split_whitespace().next())
        .collect()
}

fn json_event_kinds(output: &str) -> Vec<&str> {
    output
        .lines()
        .filter_map(|line| line.strip_prefix("{\"schema_version\":1,\"kind\":\""))
        .filter_map(|rest| rest.split_once('"').map(|(kind, _)| kind))
        .collect()
}

fn human_scheduler_events(output: &str) -> Vec<&str> {
    output
        .lines()
        .filter_map(|line| line.split_once(" scheduler_event=").map(|(_, rest)| rest))
        .filter_map(|rest| rest.split_whitespace().next())
        .collect()
}

fn json_scheduler_events(output: &str) -> Vec<&str> {
    output
        .lines()
        .filter_map(|line| {
            line.split_once("\"scheduler_event\":\"")
                .map(|(_, rest)| rest)
        })
        .filter_map(|rest| rest.split_once('"').map(|(event, _)| event))
        .collect()
}

#[derive(Debug, Clone, Copy)]
struct FailingAllocator;

impl SessionIdAllocator for FailingAllocator {
    fn next_session_id(&self) -> Result<BuildSessionId, IdError> {
        Err(IdError::AllocatorOverflow)
    }

    fn next_request_id(&self) -> Result<BuildRequestId, IdError> {
        Err(IdError::AllocatorOverflow)
    }

    fn next_source_id(&self, _snapshot: BuildSnapshotId) -> Result<SourceId, IdError> {
        Err(IdError::AllocatorOverflow)
    }

    fn next_source_map_id(&self, _snapshot: BuildSnapshotId) -> Result<SourceMapId, IdError> {
        Err(IdError::AllocatorOverflow)
    }

    fn next_lease_id(&self, _snapshot: BuildSnapshotId) -> Result<SnapshotLeaseId, IdError> {
        Err(IdError::AllocatorOverflow)
    }
}

struct SourcePathFixture {
    base: PathBuf,
    root: PathBuf,
}

impl SourcePathFixture {
    fn new() -> Self {
        let id = NEXT_FIXTURE_ID.fetch_add(1, Ordering::Relaxed);
        let base = std::env::temp_dir().join(format!(
            "mizar_driver_cli_source_path_{}_{}",
            std::process::id(),
            id
        ));
        let root = base.join("package");
        fs::create_dir_all(root.join("src")).unwrap();
        Self { base, root }
    }

    fn root(&self) -> &Path {
        &self.root
    }

    fn write(&self, path: &str, contents: &str) {
        let path = self.root.join(path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, contents).unwrap();
    }

    fn replace_manifest(&self, path: &str, contents: &str) {
        let manifest = self.root.join(path);
        let staged = manifest.with_extension("tmp");
        fs::write(&staged, contents).unwrap();
        fs::rename(staged, manifest).unwrap();
    }

    fn cargo(&self, args: &[&str], code: i32, message: &str) -> Vec<u8> {
        use std::{env, process::Command};
        let root = self.root();
        let bin = Path::new(env!("CARGO_BIN_EXE_cargo-mizar"))
            .parent()
            .unwrap();
        let paths = env::var_os("PATH").unwrap();
        let path = env::join_paths(std::iter::once(bin.to_owned()).chain(env::split_paths(&paths)))
            .unwrap();
        let output = Command::new("timeout")
            .args(["90", env!("CARGO")])
            .args(args)
            .current_dir(root)
            .env("TMPDIR", root.join("scratch"))
            .env("CARGO_TARGET_DIR", root.join("target"))
            .env("PATH", &path)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(code), "{args:?}: {stderr}");
        assert!(stderr.contains(message), "{args:?}: {stderr}");
        if args.starts_with(&["mizar", "verify"]) || message.contains("solver-trusted BatSat") {
            assert!(
                !stderr.contains("independent") && !stderr.contains("LRAT"),
                "{stderr}"
            );
        }
        if code != 0 || args.contains(&"json") || args.contains(&"fmt") || args.contains(&"clean") {
            assert!(!stderr.contains("solver-trusted BatSat"), "{stderr}");
        }
        output.stdout
    }
}

impl Drop for SourcePathFixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

#[test]
fn cargo_dependency_policy_uses_canonical_roots_despite_renames() {
    use serde_json::{Value, from_slice, json};

    let f = SourcePathFixture::new();
    let manifest = "[workspace]\nexclude=['v1','v2','util']
[package]\nname='client'\nversion='1.0.0'\nedition='2024'
[dependencies]
older={package='algebra',path='v1'}
newer={package='algebra',path='v2'}
algebra={package='helper',path='util'}
[package.metadata.mizar]\nedition='2026'\n";
    f.write("Cargo.toml", manifest);
    f.write("src/lib.rs", "");
    f.write(
        "src/top.miz",
        "import older.data as A; import newer.data as B; import algebra.tools as C;",
    );
    for (dir, name, version, module) in [
        ("v1", "algebra", "1.0.0", "data"),
        ("v2", "algebra", "2.0.0", "data"),
        ("util", "helper", "1.0.0", "tools"),
    ] {
        f.write(
            &format!("{dir}/Cargo.toml"),
            &format!("[package]\nname='{name}'\nversion='{version}'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n"),
        );
        f.write(&format!("{dir}/src/lib.rs"), "");
        f.write(&format!("{dir}/src/{module}.miz"), "type Scalar = set;");
    }
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    let read = |args: &[&str], code| from_slice::<Value>(&f.cargo(args, code, "")).unwrap();
    let graph = read(&["mizar", "deps", "--json"], 0);
    let top = &graph["modules"][0];
    assert_eq!(top["direct_count"], 4, "{graph}");
    assert_eq!(top["transitive_count"], 4, "{graph}");
    let metadata = read(
        &["metadata", "--format-version", "1", "--locked", "--offline"],
        0,
    );
    let mut denied = Vec::new();
    for package in metadata["packages"].as_array().unwrap() {
        let path = match package["name"].as_str().unwrap() {
            "client" => continue,
            "algebra" => "algebra.data",
            "helper" => "helper.tools",
            _ => unreachable!(),
        };
        let target = format!(
            "{path}@{}#{}",
            package["version"].as_str().unwrap(),
            package["id"].as_str().unwrap()
        );
        assert_eq!(top["direct"][&target], json!(["import"]));
        if path == "algebra.data" {
            denied.push(target);
        }
    }
    denied.sort();
    assert_eq!(denied.len(), 2);
    let configure = |target: &str| {
        f.write(
            "Cargo.toml",
            &format!(
                "{manifest}[package.metadata.mizar.dependency_policy]
deny=[{{from='client.top',to='{target}'}}]
limit=[{{from='client.top',max_direct_modules=4,max_transitive_modules=4}}]\n"
            ),
        );
    };
    let check = ["mizar", "deps-check", "--json"];
    configure("algebra.data");
    let checked = read(&check, 1);
    assert_eq!(checked["complete"], true, "{checked}");
    assert_eq!(checked["edges"], graph["edges"]);
    let violations = checked["violations"].as_array().unwrap();
    assert_eq!(violations.len(), 2);
    for (failure, target) in violations.iter().zip(denied) {
        assert_eq!(failure["rule"], "deny client.top -> algebra.data");
        assert_eq!(failure["target"], target);
        assert_eq!(failure["witness"], json!([top["module"], target]));
    }
    configure("older.data");
    assert!(
        read(&check, 1)["error"]
            .as_str()
            .unwrap()
            .contains("dependency_policy")
    );
}

#[test]
fn cargo_dependency_file_uses_canonical_paths_for_diamond_witnesses() {
    use serde_json::{Value, from_slice, json};

    let f = SourcePathFixture::new();
    f.write(
        "Cargo.toml",
        "[workspace]
[package]
name='atlas'
version='1.0.0'
edition='2024'
[package.metadata.mizar]
edition='2026'
[package.metadata.mizar.dependency_policy]
deny=[{from='atlas.client.dashboard',to='atlas.ledger'},
      {from='atlas.routes.**',to='atlas.hub'},
      {from='atlas.client.audit',to='core'}]",
    );
    f.write("src/lib.rs", "");
    let file = "src/client/dashboard.miz";
    f.write(
        file,
        "import atlas.routes.{arc2,arc}; export arc; export arc2;",
    );
    f.write("src/client/audit.miz", "import atlas.ledger;");
    f.write(
        "src/routes/arc.miz",
        "import atlas.hub as Gate; export Gate;",
    );
    f.write("src/routes/arc2.miz", "import atlas.hub; export hub;");
    f.write("src/hub.miz", "import .ledger; type Unit = set;");
    f.write("src/ledger.miz", "type Record = set;");
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    let read = |command, code| {
        from_slice::<Value>(&f.cargo(&["mizar", command, "--file", file, "--json"], code, ""))
            .unwrap()
    };
    let graph = read("deps", 0);
    let check = read("deps-check", 1);
    assert_eq!(check["graph_id"], graph["graph_id"]);
    assert_eq!(check["modules"], graph["modules"]);
    assert_eq!(graph["modules"].as_array().unwrap().len(), 1);
    let module = &graph["modules"][0];
    let package = module["module"]
        .as_str()
        .unwrap()
        .strip_prefix("atlas.client.dashboard@1.0.0#")
        .unwrap();
    let id = |path: &str| format!("atlas.{path}@1.0.0#{package}");
    assert_eq!(graph["nodes"].as_object().unwrap().len(), 6);
    assert_eq!(
        module["reachable"],
        json!([
            id("hub"),
            id("ledger"),
            id("routes.arc"),
            id("routes.arc2"),
            "core"
        ])
    );
    assert_eq!(graph["nodes"][id("hub")]["reverse_count"], 3);
    assert_eq!(module["footprint"]["reexport_count"], 1);
    assert_eq!(module["footprint"]["reexported_items"][0][0], id("hub"));
    assert_eq!(
        check["violations"],
        json!([{
            "rule": "deny atlas.client.dashboard -> atlas.ledger",
            "source": module["module"], "target": id("ledger"),
            "witness": [module["module"], id("routes.arc"), id("hub"), id("ledger")]
        }])
    );
}

#[test]
fn cargo_deps_check_human_violation_witnesses() {
    use serde_json::{Value, from_slice, json};

    let f = locked_lemma_versions();
    let manifest = fs::read_to_string(f.root().join("Cargo.toml")).unwrap();
    f.write(
        "Cargo.toml",
        &format!(
            "{manifest}[package.metadata.mizar.dependency_policy]
deny=[{{from='client.top',to='algebra.laws'}}]
limit=[{{from='client.top',max_direct_modules=3}}]\n"
        ),
    );
    // The first route is longer. Of the two shortest, arc precedes arc2 by path.
    let file = "src/top.miz";
    f.write(file, "import client.{ahead,arc2,arc};");
    f.write("src/ahead.miz", "import .arc2; export arc2;");
    for route in ["arc", "arc2"] {
        f.write(&format!("src/{route}.miz"), "import .api; export api;");
    }
    let metadata: Value = from_slice(&f.cargo(
        &["metadata", "--format-version", "1", "--locked", "--offline"],
        0,
        "",
    ))
    .unwrap();
    let id = |name: &str, module: &str, version: &str| {
        let package = metadata["packages"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["name"] == name && p["version"] == version)
            .unwrap();
        format!(
            "{name}.{module}@{version}#{}",
            package["id"].as_str().unwrap()
        )
    };
    let source = id("client", "top", "1.0.0");
    let arc = id("client", "arc", "1.0.0");
    let api = id("client", "api", "1.0.0");
    let old = id("algebra", "laws", "1.0.0");
    let new = id("algebra", "laws", "2.0.0");
    let deny = "deny client.top -> algebra.laws";
    let limit = "limit client.top max_direct_modules: 4 > 3";
    let report: Value =
        from_slice(&f.cargo(&["mizar", "deps-check", "--file", file, "--json"], 1, "")).unwrap();
    assert_eq!(report["schema_version"], 1);
    assert_eq!(report["complete"], true, "{report}");
    assert_eq!(report["success"], false);
    assert_eq!(
        report["violations"],
        json!([
            {"rule":deny, "source":source, "target":old, "witness":[source, arc, api, old]},
            {"rule":deny, "source":source, "target":new, "witness":[source, arc, api, new]},
            {"rule":limit, "source":source, "target":null, "witness":null}
        ])
    );
    let human = std::process::Command::new("timeout")
        .args(["90", env!("CARGO_BIN_EXE_cargo-mizar")])
        .current_dir(f.root())
        .env("CARGO_TARGET_DIR", f.root().join("target"))
        .args(["mizar", "deps-check", "--file", file])
        .output()
        .unwrap();
    assert_eq!(human.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(human.stderr).unwrap(),
        format!(
            "dependency policy violation: {deny}
  source: {source}
  target: {old}
  witness: {source} -> {arc} -> {api} -> {old}
dependency policy violation: {deny}
  source: {source}
  target: {new}
  witness: {source} -> {arc} -> {api} -> {new}
dependency policy violation: {limit}
  source: {source}\n"
        )
    );
    f.cargo(&["mizar", "deps-check", "--file", "src/api.miz"], 0, "");
}

#[test]
fn cargo_deps_check_direct_and_transitive_same_owner() {
    use serde_json::{Value, from_slice, json};

    let f = locked_lemma_versions();
    let lock = fs::read(f.root().join("Cargo.lock")).unwrap();
    let manifest = fs::read_to_string(f.root().join("Cargo.toml")).unwrap();
    f.write(
        "Cargo.toml",
        &format!(
            "{manifest}[package.metadata.mizar.dependency_policy]
deny=[{{from='client.entry',to='algebra.laws'}}]\n"
        ),
    );
    let file = "src/entry.miz";
    f.write(file, "import older.laws; import .lane; import .peer;");
    f.write("src/lane.miz", "import .bridge; import newer.laws;");
    f.write("src/bridge.miz", "import older.laws as L; export L;");
    f.write("src/peer.miz", "import newer.laws;");
    let read = |path: &str, code| {
        from_slice::<Value>(&f.cargo(&["mizar", "deps-check", "--file", path, "--json"], code, ""))
            .unwrap()
    };
    let report = read(file, 1);
    assert_eq!(report["complete"], true, "{report}");
    let source = report["modules"][0]["module"].as_str().unwrap();
    let package = source.strip_prefix("client.entry@1.0.0#").unwrap();
    let id = |name: &str| format!("client.{name}@1.0.0#{package}");
    let old = report["violations"][0]["target"].as_str().unwrap();
    let new = report["violations"][1]["target"].as_str().unwrap();
    assert!(old.starts_with("algebra.laws@1.0.0#"));
    assert!(new.starts_with("algebra.laws@2.0.0#"));
    let rule = "deny client.entry -> algebra.laws";
    assert_eq!(
        report["violations"],
        json!([
            {"rule":rule,"source":source,"target":old,"witness":[source,old]},
            {"rule":rule,"source":source,"target":new,"witness":[source,id("lane"),new]}
        ])
    );
    let errors = format!(
        "dependency policy violation: {rule}
  source: {source}
  target: {old}
  witness: {source} -> {old}
dependency policy violation: {rule}
  source: {source}
  target: {new}
  witness: {source} -> {} -> {new}
additional route for {rule} (source: {source}): {} -> {old}
additional route for {rule} (source: {source}): {} -> {new}\n",
        id("lane"),
        id("bridge"),
        id("peer")
    );
    let check = ["mizar", "deps-check", "--file", file];
    let output = f.cargo(&check, 1, &errors);
    assert_eq!(output, f.cargo(&["mizar", "deps", "--file", file], 0, ""));
    // Under --all, api imports both versions but entry cannot reach it.
    f.cargo(&["mizar", "deps-check", "--all"], 1, &errors);
    f.write(file, "import .lane; import .peer;");
    assert_eq!(
        read(file, 1)["violations"][0]["witness"],
        json!([source, id("lane"), id("bridge"), old])
    );
    let clear = read("src/lane.miz", 0);
    assert_eq!(clear["complete"], true);
    assert_eq!(clear["policy_active"], true);
    assert_eq!(clear["violations"], json!([]));
    let lane = ["mizar", "deps-check", "--file", "src/lane.miz"];
    assert_eq!(
        f.cargo(&lane, 0, ""),
        f.cargo(&["mizar", "deps", "--file", "src/lane.miz"], 0, "")
    );
    f.write("src/bridge.miz", "import .missing;");
    let incomplete = read("src/lane.miz", 1);
    assert_eq!(incomplete["complete"], false);
    assert_eq!(incomplete["error"], "path.UnknownModule");
    f.cargo(
        &lane,
        1,
        "cargo mizar: path.UnknownModule\ndependency policy result unavailable: incomplete analysis",
    );
    assert_eq!(fs::read(f.root().join("Cargo.lock")).unwrap(), lock);
}

#[test]
fn cargo_deps_check_extra_route_follows_all_violations() {
    let f = locked_lemma_versions();
    let manifest = fs::read_to_string(f.root().join("Cargo.toml")).unwrap();
    f.write(
        "Cargo.toml",
        &format!(
            "{manifest}[package.metadata.mizar.dependency_policy]
deny=[{{from='client.start',to='algebra.laws'}}]
limit=[{{from='client.start',max_direct_modules=2}}]\n"
        ),
    );
    let file = "src/start.miz";
    f.write(file, "import .detour; import .api;");
    f.write("src/detour.miz", "import .relay;");
    f.write("src/relay.miz", "import older.laws;");
    let report: serde_json::Value =
        serde_json::from_slice(&f.cargo(&["mizar", "deps-check", "--file", file, "--json"], 1, ""))
            .unwrap();
    let source = report["modules"][0]["module"].as_str().unwrap();
    let package = source.strip_prefix("client.start@1.0.0#").unwrap();
    let api = format!("client.api@1.0.0#{package}");
    let relay = format!("client.relay@1.0.0#{package}");
    let old = report["violations"][0]["target"].as_str().unwrap();
    let new = report["violations"][1]["target"].as_str().unwrap();
    assert!(old.starts_with("algebra.laws@1.0.0#"));
    assert!(new.starts_with("algebra.laws@2.0.0#"));
    let human = std::process::Command::new("timeout")
        .args(["90", env!("CARGO_BIN_EXE_cargo-mizar")])
        .current_dir(f.root())
        .env("CARGO_TARGET_DIR", f.root().join("target"))
        .args(["mizar", "deps-check", "--file", file])
        .output()
        .unwrap();
    assert_eq!(human.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(human.stderr).unwrap(),
        format!(
            "dependency policy violation: deny client.start -> algebra.laws
  source: {source}
  target: {old}
  witness: {source} -> {api} -> {old}
dependency policy violation: deny client.start -> algebra.laws
  source: {source}
  target: {new}
  witness: {source} -> {api} -> {new}
dependency policy violation: limit client.start max_direct_modules: 3 > 2
  source: {source}
additional route for deny client.start -> algebra.laws (source: {source}): {relay} -> {old}\n"
        )
    );
}

#[test]
fn cargo_deps_check_extra_routes_identify_each_source_and_rule() {
    let f = SourcePathFixture::new();
    f.write(
        "Cargo.toml",
        "[workspace]
[package]
name='mill'
version='1.0.0'
edition='2024'
[package.metadata.mizar]
edition='2026'
[package.metadata.mizar.dependency_policy]
deny=[{from='mill.desk',to='mill.grain.**'},{from='mill.desk',to='mill.grain'},{from='mill.panel',to='mill.grain'}]
limit=[{from='mill.panel',max_direct_modules=3}]\n",
    );
    f.write("src/lib.rs", "");
    f.write("src/grain.miz", "type Scalar = set;");
    f.write("src/relay.miz", "import .grain;");
    f.write("src/side.miz", "import .grain;");
    f.write("src/desk.miz", "import .grain; import .relay;");
    f.write(
        "src/panel.miz",
        "import .grain; import .side; import .relay;",
    );
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    let metadata: serde_json::Value = serde_json::from_slice(&f.cargo(
        &["metadata", "--format-version", "1", "--locked", "--offline"],
        0,
        "",
    ))
    .unwrap();
    let package = metadata["packages"][0]["id"].as_str().unwrap();
    let desk = format!("mill.desk@1.0.0#{package}");
    let panel = format!("mill.panel@1.0.0#{package}");
    let grain = format!("mill.grain@1.0.0#{package}");
    let relay = format!("mill.relay@1.0.0#{package}");
    let side = format!("mill.side@1.0.0#{package}");
    let human = std::process::Command::new("timeout")
        .args(["90", env!("CARGO_BIN_EXE_cargo-mizar")])
        .current_dir(f.root())
        .env("CARGO_TARGET_DIR", f.root().join("target"))
        .args(["mizar", "deps-check", "--all"])
        .output()
        .unwrap();
    assert_eq!(human.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(human.stderr).unwrap(),
        format!(
            "dependency policy violation: deny mill.desk -> mill.grain
  source: {desk}
  target: {grain}
  witness: {desk} -> {grain}
dependency policy violation: deny mill.desk -> mill.grain.**
  source: {desk}
  target: {grain}
  witness: {desk} -> {grain}
dependency policy violation: deny mill.panel -> mill.grain
  source: {panel}
  target: {grain}
  witness: {panel} -> {grain}
dependency policy violation: limit mill.panel max_direct_modules: 4 > 3
  source: {panel}
additional route for deny mill.desk -> mill.grain (source: {desk}): {relay} -> {grain}
additional route for deny mill.desk -> mill.grain.** (source: {desk}): {relay} -> {grain}
additional route for deny mill.panel -> mill.grain (source: {panel}): {relay} -> {grain}
additional route for deny mill.panel -> mill.grain (source: {panel}): {side} -> {grain}\n"
        )
    );
}

#[test]
fn cargo_deps_human_forwarded_footprints() {
    use serde_json::{Value, from_slice, json};

    let f = locked_lemma_versions();
    let manifest = fs::read_to_string(f.root().join("Cargo.toml")).unwrap();
    f.write(
        "Cargo.toml",
        &format!(
            "{manifest}[package.metadata.mizar.dependency_policy]\n\
             deny=[{{from='client.panel',to='algebra.laws'}}]\n"
        ),
    );
    for dir in ["v1", "v2"] {
        f.write(
            &format!("{dir}/src/laws.miz"),
            "public lemma Bronze: for x being set holds x = x;",
        );
    }
    f.write("src/side.miz", "import older.laws as Echo; export Echo;");
    let file = "src/panel.miz";
    f.write(file, "import .side; import .api as Shelf; export Shelf;");
    let read = |command, path, code| {
        from_slice::<Value>(&f.cargo(&["mizar", command, "--file", path, "--json"], code, ""))
            .unwrap()
    };
    let deps = read("deps", file, 0);
    let check = read("deps-check", file, 1);
    assert_eq!(deps["modules"], check["modules"]);
    assert_eq!(deps["modules"].as_array().unwrap().len(), 1);
    let module = &deps["modules"][0];
    let source = module["module"].as_str().unwrap();
    assert!(source.starts_with("client.panel@1.0.0#"));
    let [old, new, api, side, core] = module["reachable"].as_array().unwrap().as_slice() else {
        panic!("{module}");
    };
    let [old, new, api, side, core] = [old, new, api, side, core].map(|id| id.as_str().unwrap());
    assert!(old.starts_with("algebra.laws@1.0.0#"));
    assert!(new.starts_with("algebra.laws@2.0.0#"));
    assert!(api.starts_with("client.api@"));
    assert!(side.starts_with("client.side@"));
    assert_eq!(core, "core");
    assert_eq!(module["direct_count"], 3);
    assert_eq!(module["transitive_count"], 5);
    assert_eq!(
        module["direct"],
        json!({(api): ["import", "re-export"], (side): ["import"], "core": ["import"]})
    );
    let fp = &module["footprint"];
    assert_eq!(fp["complete"], false);
    assert_eq!(fp["visible_theorems"], 2);
    assert_eq!(fp["other_declarations"], 1);
    assert_eq!(fp["reexport_count"], 2);
    assert_eq!(fp["reexported_items"].as_array().unwrap().len(), 2);
    for field in ["registrations_by_kind", "cited_theorems", "used_theorems"] {
        assert_eq!(fp.get(field), Some(&Value::Null));
    }
    let bytes = fp["interface_bytes"].as_u64().unwrap();
    assert!(bytes > 0);
    let mut expected = format!(
        "{source}: 3 direct, 5 reachable
  Direct (import, re-export): {api}
  Direct (import): {side}
  Direct (import): core
  Reachable: {old}
  Reachable: {new}
  Reachable: {api}
  Reachable: {side}
  Reachable: core
  Footprint (complete: false, null = unavailable):
    Visible public theorems: 2
    Other public declarations: 1
    Interface bytes: {bytes}
    Registrations by kind: null
    Cited theorems: null
    Used theorems: null
    Re-exported items: 2\n"
    );
    let mut errors = String::new();
    let rule = "deny client.panel -> algebra.laws";
    assert_eq!(check["violations"].as_array().unwrap().len(), 2);
    for (i, target) in [old, new].into_iter().enumerate() {
        let item = &fp["reexported_items"][i];
        assert_eq!(item[0], target);
        let symbol = item[1].as_str().unwrap();
        assert!(symbol.contains(":name=Bronze:"));
        expected.push_str(&format!("      {symbol} from {target}\n"));
        assert_eq!(
            check["violations"][i],
            json!({"rule":rule, "source":source, "target":target, "witness":[source, api, target]})
        );
        errors.push_str(&format!(
            "dependency policy violation: {rule}\n  source: {source}\n  target: {target}\n  witness: {source} -> {api} -> {target}\n"
        ));
    }
    expected.push_str("Reverse counts in selected closure:\n");
    for (id, node) in deps["nodes"].as_object().unwrap() {
        expected.push_str(&format!("  {} {id}\n", node["reverse_count"]));
    }
    assert_eq!(
        f.cargo(&["mizar", "deps", "--file", file], 0, ""),
        expected.as_bytes()
    );
    assert_eq!(
        f.cargo(&["mizar", "deps-check", "--file", file], 1, &errors),
        expected.as_bytes()
    );

    f.write("src/leaf.miz", "reserve z for set;");
    f.write("src/partial.miz", "import .leaf;");
    for (path, count) in [("src/leaf.miz", json!(0)), ("src/partial.miz", Value::Null)] {
        let report = read("deps-check", path, 0);
        let fp = &report["modules"][0]["footprint"];
        assert_eq!(fp["visible_theorems"], count);
        assert_eq!(fp["reexport_count"], count);
        let text =
            String::from_utf8(f.cargo(&["mizar", "deps-check", "--file", path], 0, "")).unwrap();
        assert!(text.contains(&format!("Visible public theorems: {count}\n")));
        assert!(text.contains(&format!("Re-exported items: {count}\n")));
    }
}

#[test]
fn cargo_deps_counts_public_lemma_once_across_aliases() {
    let f = SourcePathFixture::new();
    f.write(
        "Cargo.toml",
        "[workspace]\n[package]\nname='mill'\nversion='1.0.0'\nedition='2024'\n\
         [package.metadata.mizar]\nedition='2026'\n",
    );
    f.write("src/lib.rs", "");
    f.write(
        "Cargo.lock",
        "version = 4\n[[package]]\nname='mill'\nversion='1.0.0'\n",
    );
    f.write(
        "src/grain.miz",
        "public lemma Amber: for x being set holds x = x; \
         private lemma Slate: for y being set holds y = y;",
    );
    f.write("src/relay.miz", "import .grain as Seed; export Seed;");
    f.write(
        "src/desk.miz",
        "import .grain as Direct; import .relay as Via; export Via;",
    );
    let args = ["mizar", "deps", "--file", "src/desk.miz", "--json"];
    let report: serde_json::Value = serde_json::from_slice(&f.cargo(&args, 0, "")).unwrap();
    let footprint = &report["modules"][0]["footprint"];
    // EN §§12.3–5, 16.1, 23.11.2: one canonical Amber and only core.in besides it.
    assert_eq!(footprint["visible_theorems"], 1, "{report}");
    assert_eq!(footprint["other_declarations"], 1);
    assert_eq!(footprint["reexport_count"], 1);
    let item = &footprint["reexported_items"][0];
    let origin = item[0].as_str().unwrap();
    assert_eq!(report["nodes"][origin]["path"], "mill.grain");
    assert!(item[1].as_str().unwrap().contains(":name=Amber:"));
    assert_eq!(footprint["complete"], false);
    for metric in ["registrations_by_kind", "cited_theorems", "used_theorems"] {
        assert_eq!(footprint.get(metric), Some(&serde_json::Value::Null));
    }
}

#[test]
fn cargo_dependency_graph_and_policy() {
    let f = SourcePathFixture::new();
    let manifest = "[workspace]\n[package]\nname='sample'\nversion='1.0.0'\nedition='2024'\n[dependencies]\nforeign={package='other',path='vendor'}\n[package.metadata.mizar]\nedition='2026'\n";
    f.write("Cargo.toml", manifest);
    f.write("src/lib.rs", "");
    f.write("build.rs", "compile_error!(\"unexpected build\");");
    f.write("vendor/Cargo.toml","[package]\nname='other'\nversion='2.0.0'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n");
    f.write("vendor/src/lib.rs", "");
    let declarations = "type Scalar = set; theorem Fact: for x being set holds x = x;";
    f.write("vendor/src/data.miz", declarations);
    f.write(
        "src/east.miz",
        "import core as C; import foreign.data as D; export D;",
    );
    f.write("src/west.miz", "import foreign.data; export data;");
    f.write("src/top.miz", "import sample.{west,east};");
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    let args = ["mizar", "deps", "--file", "src/top.miz", "--json"];
    let read = |args: &[&str], code| {
        serde_json::from_slice::<serde_json::Value>(&f.cargo(args, code, "")).unwrap()
    };
    let report = read(&args, 0);
    let module = &report["modules"][0];
    assert_eq!(module["transitive_count"], 4, "{report}");
    assert_eq!(module["footprint"]["visible_theorems"], 1, "{report}");
    assert_eq!(report, read(&args, 0));
    assert_eq!(report["policy_active"], false);
    assert_eq!(module["direct_count"], 3);
    assert_eq!(module["footprint"]["other_declarations"], 2);
    assert!(module["footprint"]["interface_bytes"].as_u64().unwrap() > 0);
    assert!(module["footprint"]["used_theorems"].is_null());
    assert_eq!(module["reachable"][0], "core");
    assert_eq!(report["nodes"]["core"]["reverse_count"], 4);
    assert_eq!(
        report["nodes"]["core"]["interface_digest"],
        mizar_resolve::resolved_ast::builtin_tg_interface()
            .unwrap()
            .1
            .to_lower_hex()
    );
    let target = module["reachable"][1].as_str().unwrap();
    assert!(target.starts_with("other.data@2.0.0#"));
    assert_eq!(report["nodes"][target]["reverse_count"], 3);
    let all = read(&["mizar", "deps", "--json"], 0);
    assert_eq!(all["modules"].as_array().unwrap().len(), 3);
    assert_eq!(all["modules"][0]["footprint"]["reexport_count"], 2);
    assert_eq!(
        all["nodes"][module["reachable"][2].as_str().unwrap()]["core_aliases"][0],
        "C"
    );
    assert_eq!(
        all["modules"][0]["direct"][target],
        serde_json::json!(["import", "re-export"])
    );
    let check = ["mizar", "deps-check", "--json", "--all"];
    let text = f.cargo(&["mizar", "deps-check", "--file", "src/top.miz"], 0, "");
    assert!(
        String::from_utf8(text)
            .unwrap()
            .contains("No active dependency policy")
    );
    let configure = |rules: &str| {
        f.write(
            "Cargo.toml",
            &format!("{manifest}[package.metadata.mizar.dependency_policy]\n{rules}\n"),
        )
    };
    configure("deny=[{from='sample.top',to='core'}]");
    let core = read(&check, 1);
    assert_eq!(
        core["violations"][0]["witness"],
        serde_json::json!([module["module"], "core"])
    );
    let rules = "allow=[{from='sample.**',to=['sample.**','core']},{from='**',to=['other.data']}]\nlimit=[{from='sample.top',max_direct_modules=3,max_transitive_modules=4}]";
    configure(&format!("{rules}\ndeny=[{{from='**',to='other.dat.**'}}]"));
    assert_eq!(read(&check, 0)["policy_active"], true);
    let deny = "deny=[{from='sample.top',to='other.**'}]";
    configure(&format!("{rules}\n{deny}"));
    let result = read(&check, 1);
    assert_eq!(result["violations"].as_array().unwrap().len(), 1);
    let failure = &result["violations"][0];
    assert_eq!(failure["rule"], "deny sample.top -> other.**");
    assert_eq!(failure["target"], target);
    assert_eq!(
        failure["witness"],
        serde_json::json!([module["module"], module["reachable"][2], target])
    );
    f.cargo(
        &["mizar", "build", "--package", "sample"],
        1,
        "dependency policy violation",
    );
    assert_eq!(read(&args, 0)["policy_active"], true);
    configure(&format!("enabled=false\n{deny}"));
    assert_eq!(read(&check, 0)["policy_active"], false);
    configure(
        "allow=[{from='sample.top',to=['sample.**','core']}]\nlimit=[{from='sample.top',max_direct_modules=1,max_transitive_modules=2}]",
    );
    assert_eq!(read(&check, 1)["violations"].as_array().unwrap().len(), 3);
    for bad in [
        "enabled=1",
        "unknown=true",
        "deny=[{from='sample.**',to='foreign.data'}]",
        "allow=[{from='**',to=[]}]",
        "deny=[{from='x.*.y',to='**'}]",
        "limit=[{from='**'}]",
        "limit=[{from='**',max_direct_modules=-1}]",
        "enabled=false\ndeny=[{from='**',to='.local'}]",
    ] {
        configure(bad);
        assert!(
            read(&check, 1)["error"]
                .as_str()
                .unwrap()
                .contains("dependency_policy")
        );
    }
    configure(deny);
    f.cargo(
        &["mizar", "deps", "--file", "vendor/src/data.miz"],
        1,
        "src",
    );
    for (bad, reason) in [
        ("import .unknown;", "path.UnknownModule"),
        ("import .top; export west;", "export.not-imported"),
        ("import .top;", "graph.cycle"),
    ] {
        f.write(
            if reason == "graph.cycle" {
                "src/east.miz"
            } else {
                "src/broken.miz"
            },
            bad,
        );
        if reason == "graph.cycle" {
            fs::remove_file(f.root().join("src/broken.miz")).unwrap();
        }
        let incomplete = read(&check, 1);
        assert_eq!(incomplete["complete"], false);
        assert_eq!(incomplete["error"], reason);
        if reason != "graph.cycle" {
            read(&args, 0);
        }
    }

    // Identical declarations from east and other.data have distinct origins.
    f.write("src/east.miz", declarations);
    let distinct = read(&args, 0);
    let footprint = &distinct["modules"][0]["footprint"];
    assert_eq!(footprint["visible_theorems"], 2);
    assert_eq!(footprint["other_declarations"], 3);
    f.write("src/east.miz", "reserve z for set;");
    let incomplete = read(&args, 0);
    let footprint = &incomplete["modules"][0]["footprint"];
    assert!(footprint["visible_theorems"].is_null());
    assert!(footprint["other_declarations"].is_null());

    // A single re-export contributes the same rows as the diamond above.
    f.write("src/top.miz", "import sample.west;");
    let single = read(&args, 0);
    let footprint = &single["modules"][0]["footprint"];
    assert_eq!(footprint["visible_theorems"], 1);
    assert_eq!(footprint["other_declarations"], 2);

    // Previously the hidden route also reported (1, 2). Only core.in is visible.
    f.write("src/west.miz", "import foreign.data;");
    let hidden = read(&args, 0);
    let top = &hidden["modules"][0];
    assert_eq!(top["reachable"], single["modules"][0]["reachable"]);
    assert_eq!(top["reachable"][1], target);
    assert_eq!(top["footprint"]["visible_theorems"], 0);
    assert_eq!(top["footprint"]["other_declarations"], 1);
    assert_eq!(
        read(&check, 1)["violations"][0]["witness"],
        serde_json::json!([top["module"], top["reachable"][2], target])
    );
    assert!(!f.root().join("target").exists());
}

const LOCKED_LEMMA: &str = "public lemma Same: for x being set, y being Pool holds x = x \
    proof let x be set; let y be Pool; thus thesis; end;";

fn write_lemma(f: &SourcePathFixture, dir: &str, domain: &str, lemma: &str) {
    f.write(
        &format!("{dir}/src/laws.miz"),
        &format!("private type Pool = {domain}; {lemma}"),
    );
}

fn locked_lemma_versions() -> SourcePathFixture {
    let f = SourcePathFixture::new();
    f.write(
        "Cargo.toml",
        "[workspace]\nexclude=['v1','v2']
         [package]\nname='client'\nversion='1.0.0'\nedition='2024'
         [dependencies]
         older={package='algebra',path='v1'}
         newer={package='algebra',path='v2'}
         [package.metadata.mizar]\nedition='2026'\n",
    );
    f.write("src/lib.rs", "");
    f.write(
        "src/api.miz",
        "import older.laws as A; import newer.laws as B; export A; export B;",
    );
    for (dir, version, domain) in [("v1", "1.0.0", "set"), ("v2", "2.0.0", "object")] {
        f.write(
            &format!("{dir}/Cargo.toml"),
            &format!(
                "[package]\nname='algebra'\nversion='{version}'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n"
            ),
        );
        f.write(&format!("{dir}/src/lib.rs"), "");
        write_lemma(&f, dir, domain, LOCKED_LEMMA);
    }
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    let lock = fs::read_to_string(f.root().join("Cargo.lock")).unwrap();
    for version in ["1.0.0", "2.0.0"] {
        assert!(lock.contains(&format!("name = \"algebra\"\nversion = \"{version}\"")));
    }
    for args in [
        &["init", "-b", "main"][..],
        &["add", "."],
        &["commit", "-m", "locked lemma baseline"],
    ] {
        let out = std::process::Command::new("git")
            .current_dir(f.root())
            .args([
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=test@example.org",
            ])
            .args([
                "-c",
                "commit.gpgSign=false",
                "-c",
                "core.hooksPath=/dev/null",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
    }
    f
}

fn lemma_gate(f: &SourcePathFixture, code: i32) -> serde_json::Value {
    let path = f.root().join("Cargo.lock");
    let lock = fs::read(&path).unwrap();
    let args = [
        "mizar",
        "semver-check",
        "--baseline",
        "HEAD",
        "--check",
        "--json",
    ];
    let output = f.cargo(&args, code, "");
    assert_eq!(fs::read(path).unwrap(), lock);
    serde_json::from_slice(&output).unwrap()
}

#[test]
fn cargo_analysis_distinguishes_reports_from_checks() {
    let mut f = locked_lemma_versions();
    let root = f.base.join("星 図");
    fs::rename(f.root(), &root).unwrap();
    f.root = root;
    let lock = fs::read(f.root().join("Cargo.lock")).unwrap();
    assert_eq!(
        f.cargo(
            &["mizar", "deps-check"],
            0,
            "--all (default), no active policy"
        ),
        f.cargo(
            &["mizar", "deps-check", "--all"],
            0,
            "--all, no active policy"
        )
    );
    let manifest = fs::read_to_string(f.root().join("Cargo.toml")).unwrap();
    f.write(
        "Cargo.toml",
        &format!(
            "{manifest}[package.metadata.mizar.dependency_policy]\nlimit=[{{from='client.api',max_direct_modules=3}}]\n"
        ),
    );
    let source = f.root().join("src/api.miz");
    let file = source.to_str().unwrap();
    let direct = |args: &[&str]| {
        std::process::Command::new(env!("CARGO_BIN_EXE_cargo-mizar"))
            .current_dir(f.root())
            .args(args)
            .output()
            .unwrap()
    };
    let deps = ["mizar", "deps", "--file", file];
    let message = format!("cargo mizar deps: --file {file:?}, report only (policy not checked)");
    let graph = f.cargo(&deps, 0, &message);
    let output = direct(&deps);
    assert!(output.status.success());
    assert_eq!(output.stderr, format!("{message}\n").as_bytes());
    assert_eq!(output.stdout, graph);
    let check = ["mizar", "deps-check", "--file", file];
    let checked = format!("cargo mizar deps-check: --file {file:?}, no policy violations");
    assert_eq!(f.cargo(&check, 0, &checked), graph);
    let json = direct(&["mizar", "deps-check", "--json", "--file", file]);
    assert!(json.status.success() && json.stderr.is_empty());
    let report: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(report["scope"], file);
    assert_eq!(report["policy_active"], true);
    let empty = ["mizar", "deps", "--file", ""];
    assert!(
        f.cargo(&empty, 2, "expected a non-empty value for --file")
            .is_empty()
    );
    assert_eq!(direct(&empty).status.code(), Some(2));
    let space = f.cargo(&["mizar", "deps", "--file", " ", "--json"], 1, "");
    let error: serde_json::Value = serde_json::from_slice(&space).unwrap();
    assert_eq!(error["scope"], " ");
    assert_eq!(error["success"], false);

    f.write("src/api.miz", "import older.laws as A; export A;");
    let report = lemma_gate(&f, 1);
    let commit = report["commit"].as_str().unwrap();
    let baseline = format!("--baseline \"HEAD\" ({commit})");
    let advisory = ["mizar", "semver-check", "--baseline", "HEAD"];
    let gate = ["mizar", "semver-check", "--check", "--baseline", "HEAD"];
    assert_eq!(
        f.cargo(&advisory, 0, &format!("{baseline}, advisory only")),
        f.cargo(&gate, 1, &format!("{baseline}, --check enabled"))
    );
    assert_eq!(fs::read(f.root().join("Cargo.lock")).unwrap(), lock);
}

#[test]
fn cargo_semver_public_lemma_locked_owners() {
    use serde_json::json;

    let f = locked_lemma_versions();
    write_lemma(
        &f,
        "v1",
        "set",
        &LOCKED_LEMMA.replace("thus thesis", "thus x = x"),
    );
    write_lemma(&f, "v2", "object", &LOCKED_LEMMA.replace('x', "z"));
    let unchanged = lemma_gate(&f, 0);
    assert_eq!(unchanged["required_bump"], "none");
    assert_eq!(unchanged["changes"], json!([]));

    let major = |owner: &str, change: &str| {
        let report = lemma_gate(&f, 1);
        assert_eq!(report["complete"], true, "{report}");
        assert_eq!(report["required_bump"], "MAJOR");
        assert_eq!(
            report["changes"],
            json!([
                {"code":"W0301","element":format!("client.api export algebra@{owner}.laws lemma Same"),
                 "change":change,"bump":"MAJOR"},
                {"code":"W0304","element":"Cargo.toml","change":"insufficient",
                 "bump":"MAJOR","minimum":"2.0.0"}
            ])
        );
    };
    write_lemma(&f, "v1", "object", LOCKED_LEMMA);
    major("1.0.0#v1", "changed");
    write_lemma(&f, "v1", "set", LOCKED_LEMMA);
    write_lemma(
        &f,
        "v2",
        "object",
        &LOCKED_LEMMA.replace("holds x = x", "holds y = y"),
    );
    major("2.0.0#v2", "changed");
    write_lemma(&f, "v2", "object", "");
    major("2.0.0#v2", "removed");
    write_lemma(
        &f,
        "v2",
        "object",
        &LOCKED_LEMMA.replace("public", "private"),
    );
    major("2.0.0#v2", "removed");
}

#[test]
fn cargo_semver_public_lemma_missing_type_evidence() {
    let f = locked_lemma_versions();
    f.write("v2/src/types.miz", "type Pool = object;");
    f.write(
        "v2/src/laws.miz",
        "import .types as T; public lemma Same: for x being set, y being T.Pool holds x = x;",
    );
    assert_eq!(lemma_gate(&f, 0)["required_bump"], "none");
    f.write("v2/src/types.miz", "private type Pool = object;");
    let refused = lemma_gate(&f, 1);
    assert_eq!(refused["complete"], false, "{refused}");
    assert_eq!(refused["error"], "checker.alias.unresolved");
    assert!(refused.get("required_bump").is_none());
}

#[test]
fn cargo_semver_public_lemma_wrong_type_evidence() {
    let f = locked_lemma_versions();
    f.write("v2/src/types.miz", "type Pool = set;");
    f.write(
        "v2/src/laws.miz",
        "import .types as T; public lemma Same: for x being set, y being T.Pool holds x in y;",
    );
    let changed = lemma_gate(&f, 1);
    assert_eq!(changed["required_bump"], "MAJOR", "{changed}");
    assert_eq!(
        changed["changes"][0]["element"],
        "client.api export algebra@2.0.0#v2.laws lemma Same"
    );
    assert_eq!(changed["changes"][0]["change"], "changed");
    f.write("v2/src/types.miz", "type Pool = object;");
    let refused = lemma_gate(&f, 1);
    assert_eq!(refused["complete"], false, "{refused}");
    assert_eq!(refused["error"], "checker.definition.operand_type");
    assert!(refused.get("required_bump").is_none());
}

#[test]
fn cargo_semver_forwarded_lemma_source_and_module_boundary() {
    use serde_json::json;

    let f = SourcePathFixture::new();
    let package = |name: &str, version: &str| {
        format!(
            "[package]\nname='{name}'\nversion='{version}'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n"
        )
    };
    let route = |dir: &str, module: &str| {
        f.write(
            "Cargo.toml",
            &format!(
                "{}[workspace]\nexclude=['north','north.region','south']\n[dependencies]
                 first={{package='survey',path='{dir}',version='=3.1.0'}}
                 second={{package='survey',path='south',version='=4.2.0'}}\n",
                package("harbor", "1.0.0")
            ),
        );
        f.write(
            "src/relay.miz",
            &format!("import first.{module} as Link; export Link;"),
        );
    };
    f.write("src/lib.rs", "");
    f.write(
        "src/api.miz",
        "import .relay as Link; import second.laws as Peer; export Link; export Peer;",
    );
    for (dir, version, module, domain) in [
        ("north", "3.1.0", "region/laws", "object"),
        ("north.region", "3.1.0", "laws", "set"),
        ("south", "4.2.0", "laws", "object"),
    ] {
        f.write(&format!("{dir}/Cargo.toml"), &package("survey", version));
        f.write(&format!("{dir}/src/lib.rs"), "");
        f.write(
            &format!("{dir}/src/{module}.miz"),
            &format!(
                "private type Area = {domain}; public lemma Coast: for x being Area holds x = x; \
                 public lemma Bay: for y being set holds y = y;"
            ),
        );
    }
    route("north", "region.laws");
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    for args in [
        &["init", "-b", "main"][..],
        &["add", "."],
        &["commit", "-m", "locked baseline"],
    ] {
        let out = std::process::Command::new("git")
            .current_dir(f.root())
            .args([
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=test@example.org",
            ])
            .args([
                "-c",
                "commit.gpgSign=false",
                "-c",
                "core.hooksPath=/dev/null",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
    }
    route("north.region", "laws");
    let report = lemma_gate(&f, 1);
    assert_eq!(report["complete"], true, "{report}");
    assert_eq!(report["required_bump"], "MAJOR");
    // Both owners print the same way. Bay keeps its checked statement and Coast
    // changes domain, but the replacement applies to both through each route.
    let mut expected = Vec::new();
    for (code, change, bump) in [("W0301", "removed", "MAJOR"), ("W0302", "added", "MINOR")] {
        for module in ["api", "relay"] {
            for suffix in ["", " lemma Bay", " lemma Coast"] {
                let element =
                    format!("harbor.{module} export survey@3.1.0#north.region.laws{suffix}");
                expected.push(json!({"code":code,"element":element,"change":change,"bump":bump}));
            }
        }
    }
    expected.push(
        json!({"code":"W0304","element":"Cargo.toml","change":"insufficient",
                         "bump":"MAJOR","minimum":"2.0.0"}),
    );
    assert_eq!(report["changes"], json!(expected));
}

#[test]
fn cargo_semver_human_distinguishes_module_boundaries_and_missing_evidence() {
    let f = SourcePathFixture::new();
    let route = |dir: &str, module: &str| {
        f.write(
            "Cargo.toml",
            &format!(
                "[workspace]\nexclude=['ridge','ridge.west']\n\
                 [package]\nname='map'\nversion='1.0.0'\nedition='2024'\n\
                 [package.metadata.mizar]\nedition='2026'\n\
                 [dependencies]\natlas={{path='{dir}'}}\n"
            ),
        );
        f.write(
            "src/api.miz",
            &format!(
                "import atlas.{module} as A; import .types as T; export A; \
                 public lemma Same: for x being T.Pool holds x = x;"
            ),
        );
    };
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .current_dir(f.root())
            .args(["-c", "user.name=Fixture"])
            .args(["-c", "user.email=test@example.org"])
            .args(["-c", "commit.gpgSign=false"])
            .args(["-c", "core.hooksPath=/dev/null"])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
    };
    f.write("src/lib.rs", "");
    f.write("src/types.miz", "type Pool = set;");
    for (dir, module) in [("ridge", "west/laws"), ("ridge.west", "laws")] {
        f.write(
            &format!("{dir}/Cargo.toml"),
            "[package]\nname='atlas'\nversion='3.0.0'\nedition='2024'\n\
             [package.metadata.mizar]\nedition='2026'\n",
        );
        f.write(&format!("{dir}/src/lib.rs"), "");
        f.write(
            &format!("{dir}/src/{module}.miz"),
            "public lemma Same: for x being set holds x = x;",
        );
    }
    route("ridge", "west.laws");
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    git(&["init", "-b", "main"]);
    git(&["add", "."]);
    git(&["commit", "-m", "nested module"]);
    let lock = fs::read(f.root().join("Cargo.lock")).unwrap();
    let check = ["mizar", "semver-check", "--baseline", "HEAD", "--check"];
    assert_eq!(
        f.cargo(&check, 0, ""),
        b"1.0.0 -> 1.0.0: no MAJOR/MINOR bump required\n"
    );

    // The two forwarded identities have identical element text in schema 1.
    route("ridge.west", "laws");
    f.write("src/types.miz", "type Pool = object;");
    let report = lemma_gate(&f, 1);
    let changes = report["changes"].as_array().unwrap();
    let element = "map.api export atlas@3.0.0#ridge.west.laws lemma Same";
    assert_eq!(changes.len(), 7, "{report}");
    for (index, change) in [(1, "removed"), (5, "added")] {
        assert_eq!(changes[index]["element"], element);
        assert_eq!(changes[index]["change"], change);
    }
    let mixed = String::from_utf8(f.cargo(&check, 1, "")).unwrap();
    assert_eq!(f.cargo(&check[..4], 0, ""), mixed.as_bytes());

    assert_eq!(
        mixed,
        format!(
            "1.0.0 -> 1.0.0: required MAJOR, minimum 2.0.0 (declared bump insufficient)\n\
             W0301 removed map.api export atlas@3.0.0#ridge.west.laws (module west.laws) (requires MAJOR)\n\
             W0301 removed {element} (module west.laws) (requires MAJOR)\n\
             W0301 changed map.api lemma Same (requires MAJOR)\n\
             W0301 changed map.types type-alias Pool (requires MAJOR)\n\
             W0302 added map.api export atlas@3.0.0#ridge.west.laws (module laws) (requires MINOR)\n\
             W0302 added {element} (module laws) (requires MINOR)\n\
             W0304 insufficient Cargo.toml (requires MAJOR)\n"
        )
    );

    // Reverse the same pair of inputs. Only the visibility of Pool differs.
    route("ridge", "west.laws");
    let refused = |side: &str| {
        let reason = format!("compatibility unknown ({side}): checker.alias.unresolved");
        assert!(f.cargo(&check, 1, &reason).is_empty());
        assert!(f.cargo(&check[..4], 1, &reason).is_empty());
        assert_eq!(
            lemma_gate(&f, 1),
            serde_json::json!({"schema_version":1,"command":"semver-check",
                "complete":false,"success":false,"error":"checker.alias.unresolved"})
        );
    };
    f.write("src/types.miz", "private type Pool = set;");
    refused("current");
    git(&["commit", "-am", "hide the qualifier"]);
    f.write("src/types.miz", "type Pool = set;");
    refused("baseline");
    assert_eq!(fs::read(f.root().join("Cargo.lock")).unwrap(), lock);
}

#[test]
fn cargo_semver_mixed_public_changes_report_each_required_bump() {
    let f = SourcePathFixture::new();
    fs::create_dir(f.root().join("scratch")).unwrap();
    f.write("src/lib.rs", "");
    let manifest = |version: &str| {
        f.write(
            "Cargo.toml",
            &format!(
                "[workspace]\n[package]\nname='sample'\nversion='{version}'\nedition='2024'\n\
                 [package.metadata.mizar]\nedition='2026'\n"
            ),
        );
        f.write(
            "Cargo.lock",
            &format!("version = 4\n[[package]]\nname='sample'\nversion='{version}'\n"),
        );
    };
    manifest("1.2.0");
    f.write("src/api.miz", "type Legacy = set;");
    for args in [
        &["init", "-b", "main"][..],
        &["add", "-f", "Cargo.toml", "Cargo.lock", "src"],
        &["commit", "-m", "released API"],
    ] {
        let out = std::process::Command::new("git")
            .current_dir(f.root())
            .args([
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=test@example.org",
                "-c",
                "commit.gpgSign=false",
                "-c",
                "core.hooksPath=/dev/null",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
    }

    let normal = ["mizar", "semver-check", "--baseline", "HEAD"];
    let check = ["mizar", "semver-check", "--baseline", "HEAD", "--check"];
    assert_eq!(
        f.cargo(&check, 0, ""),
        b"1.2.0 -> 1.2.0: no MAJOR/MINOR bump required\n"
    );
    f.write("src/api.miz", "type Fresh = object;");
    manifest("1.3.0");
    let changes = "W0301 removed sample.api type-alias Legacy (requires MAJOR)\n\
                   W0302 added sample.api type-alias Fresh (requires MINOR)\n";
    let insufficient = format!(
        "1.2.0 -> 1.3.0: required MAJOR, minimum 2.0.0 (declared bump insufficient)\n\
         {changes}W0304 insufficient Cargo.toml (requires MAJOR)\n"
    );
    assert_eq!(f.cargo(&normal, 0, ""), insufficient.as_bytes());
    assert_eq!(f.cargo(&check, 1, ""), insufficient.as_bytes());
    let mut json = check.to_vec();
    json.push("--json");
    let report: serde_json::Value = serde_json::from_slice(&f.cargo(&json, 1, "")).unwrap();
    assert_eq!(report["success"], false);
    assert_eq!(report["sufficient"], false);
    assert_eq!(report["required_bump"], "MAJOR");
    assert_eq!(report["minimum_version"], "2.0.0");
    assert_eq!(report["changes"][0]["bump"], "MAJOR");
    assert_eq!(report["changes"][1]["bump"], "MINOR");
    assert_eq!(report["changes"][2]["bump"], "MAJOR");
    assert_eq!(report["changes"][2]["minimum"], "2.0.0");

    manifest("2.0.0");
    let sufficient = format!(
        "1.2.0 -> 2.0.0: required MAJOR, minimum 2.0.0 (declared bump sufficient)\n{changes}"
    );
    assert_eq!(f.cargo(&check, 0, ""), sufficient.as_bytes());
}

#[test]
fn cargo_semver_human_direct_and_reexported_owner() {
    let f = SourcePathFixture::new();
    fs::create_dir(f.root().join("scratch")).unwrap();
    f.write(
        "Cargo.toml",
        "[workspace]\n[package]\nname='atlas'\nversion='1.4.0'\nedition='2024'\n\
         [package.metadata.mizar]\nedition='2026'\n",
    );
    f.write("src/lib.rs", "");
    f.write("src/grid.miz", "type Axis = set;");
    f.write("src/peer.miz", "type Axis = set;");
    f.write("src/reader.miz", "import .grid;");
    f.write("src/map.miz", "import .grid as G; export G;");
    f.write("src/api.miz", "import .map as M; export M;");
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    for args in [
        &["init", "-b", "main"][..],
        &["add", "-f", "Cargo.toml", "Cargo.lock", "src"],
        &["commit", "-m", "atlas baseline"],
    ] {
        let out = std::process::Command::new("git")
            .current_dir(f.root())
            .args(["-c", "user.name=Fixture"])
            .args(["-c", "user.email=test@example.org"])
            .args(["-c", "commit.gpgSign=false"])
            .args(["-c", "core.hooksPath=/dev/null"])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
    }

    f.write("src/grid.miz", "type Axis = object;");
    let args = ["mizar", "semver-check", "--baseline", "HEAD", "--check"];
    assert_eq!(
        String::from_utf8(f.cargo(&args, 1, "")).unwrap(),
        "1.4.0 -> 1.4.0: required MAJOR, minimum 2.0.0 (declared bump insufficient)\n\
         W0301 changed atlas.api export atlas.grid type-alias Axis (requires MAJOR)\n\
         W0301 changed atlas.grid type-alias Axis (requires MAJOR)\n\
         W0301 changed atlas.map export atlas.grid type-alias Axis (requires MAJOR)\n\
         W0304 insufficient Cargo.toml (requires MAJOR)\n"
    );
}

#[test]
fn cargo_semver_compares_resolved_origins() {
    let f = SourcePathFixture::new();
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .current_dir(f.root())
            .args([
                "-c",
                "user.email=test@example.org",
                "-c",
                "user.name=Fixture",
                "-c",
                "commit.gpgSign=false",
                "-c",
                "core.hooksPath=/dev/null",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{:?}", out.stderr);
        out.stdout
    };
    let manifest = |version: &str, edition: &str| {
        f.write("Cargo.toml",&format!("[workspace]\n[package]\nname='sample'\nversion='{version}'\nedition='2024'\n[package.metadata.mizar]\nedition='{edition}'\n"));
        f.cargo(&["generate-lockfile", "--offline"], 0, "");
    };
    let compare = |args: &[&str], code| {
        serde_json::from_slice::<serde_json::Value>(&f.cargo(args, code, "")).unwrap()
    };
    let gate = [
        "mizar",
        "semver-check",
        "--check",
        "--baseline",
        "HEAD",
        "--json",
    ];
    f.write("src/lib.rs", "");
    f.write("build.rs", "compile_error!(\"unexpected build\");");
    manifest("1.0.0", "2025");
    git(&["init", "-b", "main"]);
    git(&["add", "."]);
    git(&["commit", "-m", "old edition"]);
    manifest("1.0.0", "2026");
    let edition = compare(&gate, 1);
    assert_eq!(edition["required_bump"], "MAJOR");
    assert_eq!(edition["changes"][0]["code"], "W0305");
    let base = "theorem First: for x being set holds x = x; theorem Second: for x being set holds x = x by First;";
    f.write("src/laws.miz", base);
    let grouped = "theorem Grouped: for x,y being set holds for z being object holds x = x;";
    f.write("src/grouped.miz", grouped);
    f.write(
        "src/types.miz",
        "private type Inner = set; type Scalar = Inner;",
    );
    f.write("src/peer.miz", "type Scalar = set;");
    f.write("src/facade.miz", "import .types as A; export A;");
    git(&["add", "."]);
    git(&["commit", "-m", "released"]);
    git(&["tag", "v1.0.0"]);
    f.write("src/peer.miz", "type Scalar = object;");
    git(&["add", "src/peer.miz"]);
    git(&["commit", "-m", "breaking without bump"]);
    let unknown = compare(&["mizar", "semver-check", "--check", "--json"], 1);
    assert!(
        unknown["error"]
            .as_str()
            .unwrap()
            .contains("published baseline unknown")
    );
    assert_eq!(
        compare(
            &[
                "mizar",
                "semver-check",
                "--baseline",
                "v1.0.0",
                "--check",
                "--json"
            ],
            1
        )["required_bump"],
        "MAJOR"
    );
    f.write("src/peer.miz", "type Scalar = set;");
    git(&["add", "src/peer.miz"]);
    git(&["commit", "-m", "restore interface"]);
    let tip = git(&["rev-parse", "HEAD"]);
    f.write(
        "src/laws.miz",
        &format!(
            ":: comment\n{}",
            base.replace(" by First", "").replace("x", "y")
        ),
    );
    f.write("src/facade.miz", "import .types as B; export B;");
    f.write("src/types.miz", "type Scalar = set;");
    f.write("src/grouped.miz","theorem Grouped: for x being set holds for y being set holds for z being object holds x = x;");
    assert_eq!(compare(&gate, 0)["required_bump"], "none");
    f.write(
        "src/grouped.miz",
        "theorem Grouped: for x being set holds for y,z being object holds x = x;",
    );
    assert_eq!(compare(&gate, 1)["changes"][0]["change"], "changed");
    f.write("src/grouped.miz", grouped);
    f.write(
        "src/laws.miz",
        &base.replace("by First;", "proof let x be set; thus x = x; end;"),
    );
    assert_eq!(compare(&gate, 0)["required_bump"], "none");
    f.write(
        "src/laws.miz",
        &format!("theorem Earlier: for x being set holds x = x; {base}"),
    );
    let added = compare(
        &["mizar", "semver-check", "--baseline", "1.0.0", "--json"],
        0,
    );
    assert_eq!(added["required_bump"], "MINOR");
    assert_eq!(added["minimum_version"], "1.1.0");
    assert_eq!(added["changes"].as_array().unwrap().len(), 2);
    assert_eq!(added["changes"][0]["code"], "W0302");
    assert_eq!(added["changes"][1]["code"], "W0304");
    assert_eq!(compare(&gate, 1)["sufficient"], false);
    let text = f.cargo(&["mizar", "semver-check", "--baseline", "HEAD"], 0, "");
    assert!(String::from_utf8(text).unwrap().contains("W0304"));
    manifest("1.1.0", "2026");
    assert_eq!(compare(&gate, 0)["sufficient"], true);
    f.write(
        "src/laws.miz",
        &base.replacen("being set", "being object", 1),
    );
    let changed = compare(&gate, 1);
    assert_eq!(changed["changes"][0]["change"], "changed");
    assert_eq!(
        changed["changes"][0]["element"],
        "sample.laws theorem First"
    );
    f.write("src/laws.miz", &base.replacen("x = x", "x <> x", 1));
    assert_eq!(compare(&gate, 1)["changes"][0]["code"], "W0301");
    f.write("src/laws.miz", &base.replace("Second", "NewName"));
    f.write(
        "src/types.miz",
        "private type Inner = object; type Scalar = Inner;",
    );
    f.write("src/facade.miz", "import .peer as A; export A;");
    let breaking = compare(
        &["mizar", "semver-check", "--baseline", "HEAD", "--json"],
        0,
    );
    assert_eq!(breaking["minimum_version"], "2.0.0");
    for (name, kind) in [
        ("sample.laws theorem Second", "removed"),
        ("sample.laws theorem NewName", "added"),
        ("sample.types type-alias Scalar", "changed"),
        (
            "sample.facade export sample.types type-alias Scalar",
            "removed",
        ),
        (
            "sample.facade export sample.peer type-alias Scalar",
            "added",
        ),
    ] {
        assert!(
            breaking["changes"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| c["element"] == name && c["change"] == kind),
            "{breaking}"
        );
    }
    manifest("2.0.0", "2026");
    assert_eq!(compare(&gate, 0)["required_bump"], "MAJOR");
    f.cargo(
        &["mizar", "semver-check", "--baseline", "missing"],
        1,
        "unavailable Git baseline",
    );
    let lock = fs::read(f.root().join("Cargo.lock")).unwrap();
    let subset = include_str!("../../../tests/fixtures/x-base2026/foundation/src/subset.miz");
    f.write("src/subset.miz", subset);
    assert_eq!(compare(&gate, 0)["sufficient"], true);
    f.write(
        "src/subset.miz",
        &subset.replace("holds x in Y", "holds x in x"),
    );
    let ill_typed = compare(&gate, 1);
    assert_eq!(ill_typed["complete"], false);
    assert_eq!(ill_typed["error"], "checker.definition.operand_type");
    f.write("src/subset.miz", "import .missing;");
    assert_eq!(compare(&gate, 1)["error"], "path.UnknownModule");
    assert_eq!(
        fs::read_to_string(f.root().join("src/subset.miz")).unwrap(),
        "import .missing;"
    );
    assert_eq!(fs::read(f.root().join("Cargo.lock")).unwrap(), lock);
    assert_eq!(git(&["rev-parse", "HEAD"]), tip);
    assert!(!f.root().join("target").exists());

    let tagged = include_str!("../../../tests/fixtures/m-alias/types.miz");
    f.write("src/aliases.miz", tagged);
    f.write("src/subset.miz", "import .aliases as A; export A;");
    let mixed = "import .subset as Lib; private type Local = set; private type Spare = set;
        theorem Compare: for x being set holds for a being Lib.Tagged[Local,x] holds x in a;
        theorem SpareBinder: for x being Local holds for y being set holds y = y;";
    f.write("src/mixed.miz", mixed);
    git(&["add", "."]);
    git(&["commit", "-m", "alias domains"]);
    let unchanged = compare(&gate, 0);
    assert_eq!(unchanged["required_bump"], "none");
    let released = git(&["rev-parse", "HEAD"]);
    let version = |name: &str, code| {
        compare(
            &["mizar", "semver-check", "--baseline", name, "--json"],
            code,
        )
    };
    git(&["tag", "-a", "2.0.0", "-m", "release"]);
    git(&["tag", "v2.0.0"]);
    git(&["tag", "9.9.9"]);
    git(&["tag", "1.0.0"]);
    git(&["branch", "2.0.1"]);
    assert_eq!(version("2.0.0", 0), unchanged);
    assert_eq!(version("refs/tags/1.0.0", 0), unchanged);
    for (name, reason) in [
        ("1.0.0", "conflicting baseline tags"),
        ("9.9.9", "baseline version mismatch"),
        ("2.0.1", "unavailable Git baseline"),
    ] {
        let refused = version(name, 1);
        assert_eq!(refused["complete"], false);
        assert_eq!(refused["error"], reason);
    }

    let direct = mixed
        .replace("Lib.Tagged[Local,x]", "set")
        .replace("Spare = set", "Spare = object")
        .replace("theorem Compare", "public theorem Compare");
    f.write("src/mixed.miz", &direct);
    let first = f.cargo(&gate, 0, "");
    assert_eq!(first, f.cargo(&gate, 0, ""));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&first).unwrap(),
        unchanged
    );
    f.write("src/subset.miz", subset);
    assert_eq!(compare(&gate, 1)["error"], "unsupported theorem context");
    f.write("src/subset.miz", "import .aliases as A; export A;");
    for (edit, element, change) in [
        (
            direct.replace("Local = set", "Local = object"),
            "SpareBinder",
            "changed",
        ),
        (
            mixed.replace("theorem Compare", "private theorem Compare"),
            "Compare",
            "removed",
        ),
    ] {
        f.write("src/mixed.miz", &edit);
        let report = compare(&gate, 1);
        assert_eq!(report["required_bump"], "MAJOR");
        assert_eq!(report["changes"].as_array().unwrap().len(), 2);
        assert_eq!(
            report["changes"][0]["element"],
            format!("sample.mixed theorem {element}")
        );
        assert_eq!(report["changes"][0]["change"], change);
        assert_eq!(report["changes"][0]["code"], "W0301");
        assert_eq!(report["changes"][1]["code"], "W0304");
    }
    for (edit, reason) in [
        (
            mixed.replace("x being set", "x being object"),
            "checker.alias.domain",
        ),
        (
            mixed.replace("Local,x", "object,x"),
            "checker.definition.operand_type",
        ),
        (
            mixed.replace("for x being set", "for Lib being set holds for x being set"),
            "checker.alias.hidden-qualifier",
        ),
        (
            format!(
                "import .types; import .peer; {}",
                mixed.replace("being Local", "being Scalar")
            ),
            "checker.alias.ambiguous",
        ),
    ] {
        f.write("src/mixed.miz", &edit);
        let refused = compare(&gate, 1);
        assert_eq!(refused["complete"], false);
        assert_eq!(refused["error"], reason);
    }
    f.write("src/mixed.miz", &mixed.replace("Local,x", "Local,z"));
    assert_eq!(compare(&gate, 1)["error"], "checker.alias.value");
    git(&["commit", "-am", "unavailable value argument"]);
    let invalid_tip = git(&["rev-parse", "HEAD"]);
    f.write("src/mixed.miz", mixed);
    assert_eq!(compare(&gate, 1)["error"], "checker.alias.value");
    assert_eq!(version("2.0.0", 0), unchanged);
    assert_eq!(git(&["rev-parse", "v2.0.0"]), released);
    assert_eq!(git(&["rev-parse", "HEAD"]), invalid_tip);
    assert_eq!(
        fs::read_to_string(f.root().join("src/mixed.miz")).unwrap(),
        mixed
    );
    assert_eq!(fs::read(f.root().join("Cargo.lock")).unwrap(), lock);
    assert!(!f.root().join("target").exists());

    let helper = "private func HelperDef: helper(a) -> set equals {a};";
    let other = "private func OtherDef: other(a) -> set equals a;";
    let defs = &format!(
        "definition let a be set; {helper} {other}
        func WrapDef: wrap(a) -> set equals {{{{helper(a),other(a)}}}};
        attr PlainDef: a is plain means a = a;
        public pred SeenDef: seen(a) means for x being object holds x = x;
        end;
        definition mode BagDef: Bag is plain set; end;
        definition let z be set; func PutDef: put(z) -> set means it = z; end;
        definition let a,b be set;
          pred SameDef: same(a,b) means a = b;
          assume a = a;
          func PickDef: pick(a,b) -> set equals a if a = b otherwise b;
        end;"
    );
    f.write("src/defs.miz", defs);
    f.write("src/show.miz", "import .defs as D; export D;");
    f.write("src/sets.miz", subset);
    git(&["add", "."]);
    git(&["commit", "-m", "local definitions"]);
    let deps = compare(&["mizar", "deps", "--file", "src/show.miz", "--json"], 0);
    let footprint = &deps["modules"][0]["footprint"];
    assert_eq!(footprint["reexport_count"], 7);
    assert_eq!(footprint["other_declarations"], 8); // includes primitive membership
    assert!(footprint["used_theorems"].is_null());
    let same = compare(&gate, 0);
    assert_eq!(same["required_bump"], "none");
    let earlier = "definition private func SpareDef: spare -> set equals {}; end;";
    let renamed = defs
        .replace(&format!("{helper} {other}"), &format!("{other} {helper}"))
        .replace("x being object holds x = x", "u being object holds u = u")
        .replace("z be set", "v be set")
        .replace("put(z) -> set means it = z", "put(v) -> set means it = v");
    f.write("src/defs.miz", &format!("{earlier}\n{renamed}"));
    f.write("src/show.miz", "import .defs as Other; export Other;");
    assert_eq!(compare(&gate, 0), same);
    f.write(
        "src/defs.miz",
        &format!("{}\n{renamed}", earlier.replace("private ", "")),
    );
    let addition = compare(&gate, 1);
    assert_eq!(addition["required_bump"], "MINOR");
    assert_eq!(addition["changes"].as_array().unwrap().len(), 3);
    assert_eq!(
        addition["changes"][0]["element"],
        "sample.defs functor spare"
    );
    assert_eq!(addition["changes"][1]["code"], "W0302");
    for (from, to, element) in [
        ("{a}", "{}", "functor wrap"),
        ("SeenDef", "Observed", "predicate seen"),
        ("being object", "being set", "predicate seen"),
        ("z be set", "z be object", "functor put"),
        ("put(z) -> set", "put(z) -> plain set", "functor put"),
        ("same(a,b)", "a same b", "predicate same"),
        ("assume a = a", "assume a = b", "functor pick"),
        ("if a = b", "if a <> b", "functor pick"),
        ("otherwise b", "otherwise a", "functor pick"),
        ("plain set;", "plain set; sethood;", "mode Bag"),
        ("public pred", "private pred", "predicate seen"),
    ] {
        f.write("src/defs.miz", &defs.replace(from, to));
        let report = compare(&gate, 1);
        let changes = report["changes"].as_array().unwrap();
        assert_eq!(report["required_bump"], "MAJOR", "{from}: {report}");
        assert_eq!(changes.len(), 3, "{report}");
        for (row, owner) in changes
            .iter()
            .zip(["sample.defs", "sample.show export sample.defs"])
        {
            assert_eq!(row["element"], format!("{owner} {element}"));
            assert_eq!(
                row["change"],
                if to == "private pred" {
                    "removed"
                } else {
                    "changed"
                }
            );
            assert_eq!(row["code"], "W0301");
        }
        assert_eq!(changes[2]["code"], "W0304");
    }
    f.write(
        "src/defs.miz",
        &defs.replace("is plain means a = a", "is plain means a <> a"),
    );
    let affected = compare(&gate, 1);
    assert_eq!(affected["changes"].as_array().unwrap().len(), 5);
    assert_eq!(
        affected["changes"][0]["element"],
        "sample.defs attribute plain"
    );
    assert_eq!(affected["changes"][1]["element"], "sample.defs mode Bag");
    f.write("src/defs.miz", defs);
    f.write(
        "src/sets.miz",
        &subset.replace("holds x in Y", "holds x in X"),
    );
    let changed = compare(&gate, 1);
    assert_eq!(
        changed["changes"][0],
        serde_json::json!({
            "element":"sample.sets predicate c=", "change":"changed", "code":"W0301", "bump":"MAJOR"
        })
    );
    assert_eq!(changed["changes"].as_array().unwrap().len(), 2);
    f.write("src/sets.miz", subset);
    f.write("src/defs.miz", &format!("import .sets; {defs}"));
    assert_eq!(compare(&gate, 0)["required_bump"], "none");
    f.write(
        "src/defs.miz",
        &format!("import .sets; type Extra = set; {defs}"),
    );
    assert_eq!(compare(&gate, 1)["error"], "unsupported definition context");
    f.write("src/defs.miz", &defs.replace("{a}", "helper(a)"));
    assert_eq!(compare(&gate, 1)["error"], "checker.definition.circular");
    git(&["commit", "-am", "circular helper"]);
    f.write("src/defs.miz", defs);
    assert_eq!(compare(&gate, 1)["error"], "checker.definition.circular");
    assert_eq!(fs::read(f.root().join("Cargo.lock")).unwrap(), lock);
    assert!(!f.root().join("target").exists());

    // The ordered pair and projection definitions from Formal/Base. Registration
    // and proof obligations are separate from these public interface cases.
    let base = include_str!("../../../tests/fixtures/x-rel/foundation/src/relations.miz");
    let pairs = base.find("definition\n  let a, b be object;").unwrap();
    let product = base
        .find("definition\n  let A, B be set;\n  func CartesianProductDef")
        .unwrap();
    let projections = base
        .find("definition\n  let R be set;\n  func GraphDomainDef")
        .unwrap();
    let value = base.find("definition\n  let f be FunctionGraph;").unwrap();
    let relations = &format!("{}{}", &base[pairs..product], &base[projections..value]);
    f.write("Cargo.toml", "[workspace]\n[package]\nname='sample'\nversion='2.0.0'\nedition='2024'\n[dependencies]\nforeign={package='other',path='vendor'}\n[package.metadata.mizar]\nedition='2026'\n");
    f.write("vendor/Cargo.toml","[package]\nname='other'\nversion='1.0.0'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n");
    f.write("vendor/src/lib.rs", "");
    f.write("vendor/src/relations.miz", relations);
    f.write("src/relations.miz", relations);
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    let bridge = "import foreign.relations as Rel; import .defs as D; export D;
        definition let x be D.Bag;
        func ImageDef: image(x) -> set equals Rel.graph_domain(D.wrap(x)); end;";
    let api = "import .bridge as B; import .show as F;
        definition let x be B.Bag;
        pred TestDef: test(x) means B.seen(x) & x is F.plain & B.same(x,x) & image(x) = x; end;";
    f.write("src/bridge.miz", bridge);
    f.write("src/api.miz", api);
    f.write("src/facade.miz", "import .api; export api;");
    git(&["add", "."]);
    git(&["commit", "-m", "imported definitions"]);
    let same = compare(&gate, 0);
    assert_eq!(same["required_bump"], "none");
    let lock = fs::read(f.root().join("Cargo.lock")).unwrap();
    f.write("src/api.miz", &api.replace("B.", "").replace("F.", ""));
    f.write("src/bridge.miz", &bridge.replace("Rel", "Lib"));
    assert_eq!(compare(&gate, 0), same);
    f.write("src/api.miz", api);
    f.write("src/bridge.miz", bridge);
    // Check the declared pattern on both sides before comparing applications.
    let infix = api.replace("B.same(x,x)", "x B.same x");
    f.write("src/api.miz", &infix);
    assert_eq!(compare(&gate, 1)["error"], "checker.definition.unknown");
    f.write("src/defs.miz", &defs.replace("same(a,b)", "a same b"));
    assert_eq!(compare(&gate, 1)["required_bump"], "MAJOR");
    f.write("src/api.miz", api);
    assert_eq!(compare(&gate, 1)["error"], "checker.definition.unknown");
    f.write("src/defs.miz", defs);
    // A plain import exposes no API row for the unused graph_range.
    f.write(
        "vendor/src/relations.miz",
        &relations.replace("b in it iff", "b in it implies"),
    );
    assert_eq!(compare(&gate, 0), same);
    f.write("vendor/src/relations.miz", base);
    assert_eq!(compare(&gate, 1)["error"], "unsupported definition context");
    let private = relations.replace("func OrderedPairDef", "private func OrderedPairDef");
    f.write("vendor/src/relations.miz", &private);
    assert_eq!(compare(&gate, 0), same);
    for (source, client) in [
        (
            private.replace("unordered_pair(a,a)", "unordered_pair(b,b)"),
            bridge.to_owned(),
        ),
        (
            relations.replace("a in it iff", "a in it implies"),
            bridge.to_owned(),
        ),
        (
            relations.clone(),
            bridge.replace("foreign.relations", ".relations"),
        ),
    ] {
        f.write("vendor/src/relations.miz", &source);
        f.write("src/bridge.miz", &client);
        let changed = compare(&gate, 1);
        assert_eq!(changed["required_bump"], "MAJOR", "{changed}");
        let changes = changed["changes"].as_array().unwrap();
        assert_eq!(changes.len(), 4);
        for (row, element) in changes.iter().zip([
            "sample.api predicate test",
            "sample.bridge functor image",
            "sample.facade export sample.api predicate test",
        ]) {
            assert_eq!(
                row,
                &serde_json::json!({
                    "element":element, "change":"changed", "code":"W0301", "bump":"MAJOR"
                })
            );
        }
        assert_eq!(changes[3]["code"], "W0304");
    }
    f.write("src/bridge.miz", bridge);
    for hidden in ["helper(x)", "graph_domain(x)"] {
        f.write("src/api.miz", &api.replace("image(x)", hidden));
        assert_eq!(compare(&gate, 1)["error"], "checker.definition.unknown");
    }
    f.write("src/api.miz", api);
    for (client, reason) in [
        (bridge.replace("Rel.", "D."), "checker.definition.unknown"),
        (
            bridge.replace("Rel", "x"),
            "checker.definition.hidden_qualifier",
        ),
        (
            format!("import .relations; {}", bridge.replace("Rel.", "")),
            "checker.definition.ambiguous",
        ),
        (
            bridge.replace("D.Bag", "object"),
            "checker.definition.operand_type",
        ),
    ] {
        f.write("src/bridge.miz", &client);
        let refused = compare(&gate, 1);
        assert_eq!(refused["complete"], false);
        assert_eq!(refused["error"], reason);
    }
    git(&["commit", "-am", "invalid imported operand"]);
    f.write("src/bridge.miz", bridge);
    assert_eq!(
        compare(&gate, 1)["error"],
        "checker.definition.operand_type"
    );
    f.write("src/api.miz", &infix);
    git(&["commit", "-am", "infix use of prefix declaration"]);
    f.write("src/api.miz", api);
    assert_eq!(compare(&gate, 1)["error"], "checker.definition.unknown");
    f.write(
        "src/api.miz",
        &api.replace("B.same(x,x)", "B.same(x,image(x))"),
    );
    git(&["commit", "-am", "ordered predicate arguments"]);
    f.write(
        "src/api.miz",
        &api.replace("B.same(x,x)", "B.same(image(x),x)"),
    );
    let swapped = compare(&gate, 1);
    assert_eq!(swapped["required_bump"], "MAJOR");
    assert_eq!(
        swapped["changes"][0]["element"],
        "sample.api predicate test"
    );
    assert_eq!(fs::read(f.root().join("Cargo.lock")).unwrap(), lock);
    assert!(!f.root().join("target").exists());
}

#[test]
fn cargo_tool_commands() {
    let fixture = SourcePathFixture::new();
    let source = include_str!("../../../tests/fixtures/x-base2026/foundation/src/subset.miz");
    fixture.write(
        "Cargo.toml",
        "[workspace]\n[package]\nname='sample'\nversion='0.1.0'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n",
    );
    fixture.write("src/lib.rs", "");
    fixture.write("src/local.miz", source);
    fixture.write("build.rs", "compile_error!(\"tool built client\");");
    let list = String::from_utf8(fixture.cargo(&["mizar", "--help"], 0, "")).unwrap();
    assert!(list.contains("services unavailable"));
    assert!(!list.contains("--rdeps"));
    for (name, options) in [
        ("semver-check", "--baseline v1.0 --check --json"),
        ("deps", "--file src/local.miz --json"),
        ("deps-check", "--json --all"),
        ("refine", "--dry-run --all"),
        (
            "minimize",
            "--strategy delta --timeout 1 --file src/local.miz",
        ),
        ("refine-imports", "--apply --file src/local.miz --json"),
        ("minimize-imports", "--max-trials 2 --dry-run --all --json"),
    ] {
        let help = String::from_utf8(fixture.cargo(&["mizar", name, "--help"], 0, "")).unwrap();
        let usage = help
            .lines()
            .find(|line| line.contains("cargo mizar "))
            .unwrap();
        assert!(usage.contains(&format!("cargo mizar {name} ")));
        assert_eq!(list.lines().filter(|line| *line == usage).count(), 1);
        let error = format!("{name} service unavailable");
        assert!(fixture.cargo(&["mizar", name], 3, &error).is_empty());
        let mut args = vec!["mizar", name];
        args.extend(options.split_whitespace());
        for flag in args.iter().filter(|arg| arg.starts_with("--")) {
            assert!(usage.contains(*flag), "{usage}");
        }
        if args.contains(&"--json") {
            let output = fixture.cargo(&args, 3, "");
            assert_eq!(
                serde_json::from_slice::<serde_json::Value>(&output).unwrap(),
                serde_json::json!({
                    "schema_version": 1, "kind": "command_finished", "command": name,
                    "success": false, "error": error,
                })
            );
        } else {
            assert!(fixture.cargo(&args, 3, &error).is_empty());
        }
    }
    fixture.cargo(
        &["mizar", "minimize", "--strategy", "greedy"],
        3,
        "unavailable",
    );
    assert_eq!(
        fs::read_to_string(fixture.root().join("src/local.miz")).unwrap(),
        source
    );
    assert!(!fixture.root().join("target").exists());
    assert!(!fixture.root().join("Cargo.lock").exists());
}

#[test]
fn cargo_rejects_invalid_tool_options() {
    let fixture = SourcePathFixture::new();
    for invalid in [
        "semver-check --rdeps traces",
        "semver-check --baseline --check",
        "semver-check --baseline v1 --baseline v2",
        "deps --file",
        "deps --all --file src/local.miz",
        "deps --json --json",
        "deps-check --workspace",
        "deps-check --apply",
        "refine --file src/local.miz --all",
        "refine --json",
        "minimize --strategy random",
        "minimize --timeout -1",
        "minimize --timeout 0",
        "refine-imports --dry-run --apply",
        "refine-imports --max-trials 1",
        "minimize-imports --max-trials 0",
        "minimize-imports --max-trials 18446744073709551616",
        "minimize-imports --apply --help",
        "deps-invalid",
        "check --json",
    ] {
        let mut args = vec!["mizar"];
        args.extend(invalid.split_whitespace());
        assert!(fixture.cargo(&args, 2, "usage").is_empty());
    }
}

#[test]
fn cargo_checks_local_theorem_without_native_build() {
    let fixture = SourcePathFixture::new();
    let root = fixture.root();
    fs::create_dir(root.join("scratch")).unwrap();
    let manifest = r#"[workspace]
[package]
name = "local_math"
version = "0.1.0"
edition = "2024"
[package.metadata.mizar]
edition = "2026"
"#;
    fixture.write("Cargo.toml", manifest);
    fixture.write("src/lib.rs", "");
    fixture.write(
        "build.rs",
        r#"compile_error!("math check compiled client Rust");"#,
    );
    let definition = include_str!("../../../tests/fixtures/x-base2026/foundation/src/subset.miz");
    let theorem =
        "theorem SubsetTrans: for X, Y, Z being set st X c= Y & Y c= Z holds X c= Z by SubsetDef;";
    let source = format!("{definition}\n{theorem}\n");
    fixture.write("src/local.miz", &source);
    fixture.cargo(&["generate-lockfile", "--offline"], 0, "");
    let check = ["mizar", "check", "--locked", "--offline"];
    let lock = fs::read(root.join("Cargo.lock")).unwrap();
    fixture.cargo(
        &check,
        0,
        "local_math [dev, development] solver-trusted BatSat",
    );
    fixture.write(
        "src/local.miz",
        &source
            .replace('X', "A")
            .replace("SubsetTrans", "Transitive"),
    );
    fixture.write(
        "Cargo.toml",
        &format!("{manifest}optional_checks = true\n[package.metadata.mizar.profile.publish]\nproof_evidence = true\n"),
    );
    fixture.cargo(&check, 0, "");
    fixture.write("Cargo.toml", manifest);
    fixture.write("src/local.miz", &source.replace(" & Y c= Z", ""));
    fixture.cargo(&check, 1, "no guarded Vampire candidate for source sequent");
    fixture.write("src/local.miz", &source.replace(" by SubsetDef", ""));
    fixture.cargo(&check, 1, "source-sequent.atp.invalid_candidate");
    fixture.write(
        "src/local.miz",
        &format!("{source}{}\n", theorem.replace("SubsetTrans", "Second")),
    );
    fixture.cargo(&check, 1, "subset.source.unsupported_or_inconsistent");

    fixture.write("src/local.miz", &source);
    for settings in [
        "proof_evidence = true\n[package.metadata.mizar.profile.dev]\nproof_evidence = false",
        "[package.metadata.mizar.profile.dev]\nproof_evidence = true",
        "proof_evidence = false\n[workspace.metadata.mizar]\nproof_evidence = true",
        "[workspace.metadata.mizar.profile.dev]\nproof_evidence = true",
    ] {
        fixture.write("Cargo.toml", &format!("{manifest}{settings}\n"));
        fixture.cargo(
            &check,
            1,
            "source sequent requires an exact development policy",
        );
    }
    fixture.write(
        "Cargo.toml",
        &format!(
            "{manifest}assumptions.allow = [{{ identity = 'foreign', fingerprint = 'unknown' }}]\n"
        ),
    );
    fixture.cargo(&check, 1, "unsupported theorem assumption allowance");
    assert_eq!(fs::read(root.join("Cargo.lock")).unwrap(), lock);
    assert_eq!(
        fs::read_to_string(root.join("src/local.miz")).unwrap(),
        source
    );
    assert!(!root.join("claims").exists());
}

#[test]
fn cargo_stages_computations_before_native_build() {
    let fixture = SourcePathFixture::new();
    let root = fixture.root();
    let scratch = root.join("scratch");
    fs::create_dir(&scratch).unwrap();
    let fixtures = crate_root()
        .join("../../tests/fixtures")
        .canonicalize()
        .unwrap();
    let manifest = format!(
        r#"[workspace]
[package]
name = "sample"
version = "0.1.0"
edition = "2024"
[package.metadata.mizar]
edition = "2026"
toolchain = "=0.1.0"
[dependencies]
base = {{ path = {:?} }}
"#,
        fixtures.join("x-base2026/foundation")
    );
    let input = root.join("src/main_case.miz");
    let computation = fs::read_to_string(fixtures.join("a-bool/computation.miz")).unwrap();
    fs::write(&input, &computation).unwrap();
    let host = r#"include!(concat!(env!("OUT_DIR"), "/generated.rs"));
const _: fn(&bool) -> bool = main_case::identity_bool;"#;
    let script = r##"use std::{env, fs, path::PathBuf, process::Command};
fn main() {
    println!("cargo::rerun-if-env-changed=MIZAR_GENERATED_RS");
    println!("cargo::rerun-if-changed=action");
    assert!(fs::read_dir(env::temp_dir()).unwrap().all(|e|
        !e.unwrap().file_name().to_string_lossy().starts_with("mizar-stage-")));
    let recursive = Command::new(env!("CARGO")).args(["mizar", "build"]).status().unwrap();
    assert_eq!(recursive.code(), Some(2));
    let rust = env::var("MIZAR_GENERATED_RS").unwrap();
    fs::write(PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("generated.rs"), &rust).unwrap();
    fs::write("ran", rust).unwrap();
    match fs::read_to_string("action").unwrap().as_str() {
        "fail" => panic!("host refused"),
        "edit" => fs::write("src/main_case.miz", ":: moved").unwrap(),
        "lock" => fs::write("Cargo.lock", format!("# changed\n{}", fs::read_to_string("Cargo.lock").unwrap())).unwrap(),
        _ => {}
    }
}"##;
    fixture.write("src/lib.rs", host);
    fixture.write("build.rs", script);
    fixture.write("action", "");

    let build = ["mizar", "build"];
    let lock = root.join("Cargo.lock");
    let ran = root.join("ran");
    let legacy = batch_input(Vec::new(), SourceInputSet::default(), 1);
    fixture.write("mizar.pkg", &legacy.package_manifest);
    fixture.write("mizar.lock", &legacy.lockfile);
    fixture.cargo(&build, 1, "expected Cargo.toml and Cargo.lock");
    fixture.write("Cargo.toml", &manifest);
    fixture.cargo(&build, 1, "expected Cargo.toml and Cargo.lock");
    assert!(!lock.exists());
    fixture.cargo(&["generate-lockfile", "--offline"], 0, "");
    let locked = fs::read(&lock).unwrap();
    fixture.cargo(&["mizar", "check", "--locked", "--offline"], 0, "");
    assert!(!ran.exists());
    assert!(!root.join("claims").exists());

    fixture.cargo(&["mizar", "build", "--unknown"], 2, "usage");
    fixture.cargo(&["mizar", "check", "--offline", "--offline"], 2, "usage");
    fixture.write("Cargo.toml", &manifest.replace("sample", "renamed"));
    fixture.cargo(&build, 1, "cargo metadata failed");
    assert_eq!(fs::read(&lock).unwrap(), locked);
    fixture.write("Cargo.toml", &manifest);
    fixture.write("src/extra.miz", &computation);
    fixture.cargo(&build, 1, "expected one Mizar source");
    fs::remove_file(root.join("src/extra.miz")).unwrap();
    fs::copy(fixtures.join("a-bool/wrong-literal.miz"), &input).unwrap();
    fixture.cargo(&build, 1, "boolean.e2_postcondition");
    fs::write(
        &input,
        computation.replacen("true = true", "false = false", 1),
    )
    .unwrap();
    fixture.cargo(&["mizar", "check"], 1, "computation.unproved_goal");
    fixture.cargo(&build, 1, "computation.unproved_goal");
    assert!(!ran.exists());

    fs::write(&input, &computation).unwrap();
    fixture.cargo(&build, 0, "");
    assert!(
        fs::read_to_string(&ran)
            .unwrap()
            .contains("fn r#identity_bool")
    );
    assert_eq!(fs::read_to_string(&input).unwrap(), computation);
    assert_eq!(fs::read_to_string(root.join("build.rs")).unwrap(), script);
    assert_eq!(fs::read_to_string(root.join("src/lib.rs")).unwrap(), host);
    assert_eq!(
        fs::read_to_string(root.join("Cargo.toml")).unwrap(),
        manifest
    );
    assert_eq!(fs::read(&lock).unwrap(), locked);
    fs::remove_file(&ran).unwrap();
    fs::write(&input, format!("{computation}:: proof-only edit\n")).unwrap();
    fixture.cargo(&build, 0, "");
    assert!(!ran.exists(), "warm host build reran build.rs");

    let renamed = computation.replace("identity_bool", "copy_bool");
    fs::write(&input, &renamed).unwrap();
    fixture.write("src/lib.rs", &host.replace("identity_bool", "copy_bool"));
    fixture.cargo(&build, 0, "");
    assert!(fs::read_to_string(&ran).unwrap().contains("fn r#copy_bool"));

    fixture.write("action", "fail");
    fixture.cargo(&build, 1, "native Cargo build failed");
    fixture.write("action", "edit");
    fixture.cargo(&build, 1, "stale staging inputs");
    assert_eq!(fs::read_to_string(&input).unwrap(), ":: moved");
    fs::write(&input, renamed).unwrap();
    fixture.write("action", "lock");
    fixture.cargo(&build, 1, "stale staging inputs");
    assert_ne!(fs::read(&lock).unwrap(), locked);
    assert!(!root.join("claims").exists());
    assert!(fs::read_dir(scratch).unwrap().all(|e| {
        !e.unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with("mizar-stage-")
    }));
}

#[test]
fn cargo_builds_imported_algorithms() {
    use std::process::Command;
    let fixture = SourcePathFixture::new();
    let root = fixture.root();
    fs::create_dir(root.join("scratch")).unwrap();
    let base = crate_root()
        .join("../../tests/fixtures/x-base2026/foundation")
        .canonicalize()
        .unwrap();
    fixture.write(
        "Cargo.toml",
        &format!(
            r#"[workspace]
[package]
name = "linked"
version = "0.1.0"
edition = "2024"
[package.metadata.mizar]
edition = "2026"
[dependencies]
base = {{ path = {base:?} }}
"#
        ),
    );
    fixture.write(
        "src/lib.rs",
        r#"include!(concat!(env!("OUT_DIR"), "/generated.rs"));"#,
    );
    fixture.write(
        "build.rs",
        r#"use std::{env, fs, path::PathBuf};
fn main() {
    println!("cargo::rerun-if-env-changed=MIZAR_GENERATED_RS");
    println!("cargo::rerun-if-changed=action");
    let rust = env::var("MIZAR_GENERATED_RS").unwrap();
    fs::write(PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("generated.rs"), &rust).unwrap();
    fs::write("ran", rust).unwrap();
    if fs::read_to_string("action").unwrap() == "edit" {
        fs::write("src/helper.miz", ":: changed").unwrap();
    }
}"#,
    );
    fixture.write("action", "");
    let caller = include_str!("../../../tests/fixtures/a-bool/caller.miz");
    let helper = include_str!("../../../tests/fixtures/a-bool/negation.miz");
    let build = ["mizar", "build", "--locked", "--offline"];
    let ran = root.join("ran");
    fixture.write("src/caller.miz", caller);
    fixture.write("src/helper.miz", helper);
    fixture.cargo(&["generate-lockfile", "--offline"], 0, "");
    fixture.cargo(&["mizar", "check", "--locked", "--offline"], 0, "");
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    fixture.write(
        "Cargo.toml",
        &format!(
            "{manifest}[workspace.metadata.mizar]\n\
             assumptions.allow = [{{ identity = 'foreign', fingerprint = 'unknown' }}]\n"
        ),
    );
    fixture.cargo(&build, 1, "helper: computation.policy_context");
    fixture.write("Cargo.toml", &manifest);
    for (client, child, reason) in [
        (
            caller.replace("invert(b)", "lost(b)"),
            helper.into(),
            "caller: name.unresolved: lost",
        ),
        (
            caller.replace("invert(b)", "invert(b,b)"),
            helper.into(),
            "caller: checker.arity",
        ),
        (
            caller.into(),
            helper.replace("terminating", "private terminating"),
            "helper: algorithms.unsupported_source_types",
        ),
        (
            caller.into(),
            helper.replace("terminating", "unsafe terminating"),
            "helper: unsupported Algorithm assumption",
        ),
        (
            caller.into(),
            helper.replace("not result", "result"),
            "helper: boolean.e2_postcondition",
        ),
        (
            caller.into(),
            format!("import .caller;\n{helper}"),
            "graph.cycle",
        ),
    ] {
        fixture.write("src/caller.miz", &client);
        fixture.write("src/helper.miz", &child);
        fixture.cargo(&build, 1, reason);
    }

    // Both modules export invert. Only the explicitly selected origin negates.
    fixture.write("src/helper.miz", helper);
    fixture.write(
        "src/caller.miz",
        &caller
            .replace(".helper;", ".helper as H; import .other as O;")
            .replace("invert(b)", "H.invert(O.invert(b))"),
    );
    fixture.write(
        "src/entry.miz",
        &caller
            .replace(".helper;", ".caller;")
            .replace("algorithm caller", "algorithm apply")
            .replace("invert(b)", "caller(b)"),
    );
    let other = format!(
        "{}\ntheorem Yes: true = true by computation(invert(true), evidence: true);\n",
        include_str!("../../../tests/fixtures/a-bool/identity.miz")
            .replace("boolean_identity", "invert")
    );
    fixture.write(
        "src/other.miz",
        &other.replace("true = true", "false = false"),
    );
    fixture.cargo(&build, 1, "other: computation.unproved_goal");
    assert!(!ran.exists());
    fixture.write("src/other.miz", &other);
    fixture.cargo(&build, 0, "");
    let rust = fs::read_to_string(&ran).unwrap();
    fixture.write(
        "probe.rs",
        r#"fn main() {
    for b in [true, false] {
        assert_eq!(linked::helper::invert(&b), !b);
        assert_eq!(linked::other::invert(&b), b);
        assert_eq!(linked::caller::caller(&b), !b);
        assert_eq!(linked::entry::apply(&b), !b);
    }
}"#,
    );
    assert!(
        Command::new("rustc")
            .current_dir(root)
            .args([
                "--edition=2024",
                "--extern",
                "linked=target/x86_64-unknown-linux-gnu/debug/liblinked.rlib",
                "probe.rs",
                "-o",
                "probe"
            ])
            .status()
            .unwrap()
            .success()
    );
    assert!(Command::new(root.join("probe")).status().unwrap().success());
    fs::remove_file(&ran).unwrap();
    fixture.cargo(&build, 0, "");
    assert!(!ran.exists(), "warm build changed the generated export");
    fixture.write("action", "edit");
    fixture.cargo(&build, 1, "stale staging inputs");
    assert_eq!(fs::read_to_string(&ran).unwrap(), rust);
    assert_eq!(
        fs::read_to_string(root.join("src/helper.miz")).unwrap(),
        ":: changed"
    );
}

#[test]
fn cargo_checks_nested_set_references_before_refusing_verification() {
    // Formal #60, processor #30 comment 7787433638. No admitted set representation.
    let fixture = SourcePathFixture::new();
    fixture.write(
        "Cargo.toml",
        r#"[package]
name = "formal"
version = "0.1.0"
edition = "2021"
[package.metadata.mizar]
edition = "2026"
"#,
    );
    fixture.write("src/lib.rs", "");
    fixture.write(
        "build.rs",
        r#"fn main() { std::fs::write("ran", "").unwrap(); }"#,
    );
    let identity = "definition let x be set; algorithm my_id(x) -> set
        ensures result = x do return x; end; end;";
    fixture.write("src/nested/identity.miz", identity);
    fixture.cargo(&["generate-lockfile", "--offline"], 0, "");
    for (call, reason) in [
        ("lost(a)", "nested.call: name.unresolved: lost"),
        ("my_id(a,a)", "nested.call: checker.arity"),
        ("my_id(a)", "unsupported linked verification"),
    ] {
        fixture.write(
            "src/nested/call.miz",
            &format!(
                "import .identity; definition let a be set; algorithm use_identity(a) -> set
             ensures result = a do return {call}; end; end;"
            ),
        );
        fixture.cargo(&["mizar", "check", "--locked", "--offline"], 1, reason);
        fixture.cargo(&["mizar", "build", "--locked", "--offline"], 1, reason);
    }
    fixture.write(
        "src/nested/identity.miz",
        &identity.replace("algorithm", "private algorithm"),
    );
    fixture.cargo(&["mizar", "build"], 1, "nested.call: name.private: my_id");
    assert!(!fixture.root().join("ran").exists());
}

#[test]
fn cargo_clean_workspace_usage_requires_a_package() {
    let fixture = SourcePathFixture::new();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_cargo-mizar"))
        .current_dir(fixture.root())
        .args(["mizar", "clean", "--workspace"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let usage = String::from_utf8(output.stderr).unwrap();
    let mut clean = usage.lines().filter(|line| line.contains("clean"));
    let line = clean.next().unwrap().trim_start();
    assert!(line.starts_with("cargo mizar clean --package NAME "));
    assert!(!line.contains("--workspace"));
    assert!(clean.next().is_none());
}

#[test]
fn cargo_clean_rechecks_all_blobs_after_target_lookup() {
    use mizar_cache::cache_store::CacheStoreRoot;
    use std::{io::Write, os::unix::fs::OpenOptionsExt, process::Command};

    let fixture = SourcePathFixture::new();
    let root = fixture.root();
    fixture.write(
        "Cargo.toml",
        "[workspace]\nmembers = ['math', 'client']\nresolver = '3'\n",
    );
    for name in ["math", "client"] {
        fixture.write(
            &format!("{name}/Cargo.toml"),
            &format!(
                "[package]\nname = '{name}'\nversion = '0.1.0'\nedition = '2024'\n[package.metadata.mizar]\nedition = '2026'\n"
            ),
        );
        fixture.write(&format!("{name}/src/lib.rs"), "");
        fixture.write(&format!("{name}/src/local.miz"), ":: source\n");
    }
    fixture.cargo(&["generate-lockfile", "--offline"], 0, "");
    let packages = mizar_build::planner::read_cargo_workspace(
        &WorkspaceRoot::new(root.to_str().unwrap()),
        &env!("CARGO_PKG_VERSION").parse().unwrap(),
    )
    .unwrap();
    let target = root.join("output");
    let cache = |name: &str| {
        let (_, p) = packages.iter().find(|(k, _)| k.name == name).unwrap();
        let id = mizar_session::hash_text(p.package_id.as_str()).to_lower_hex();
        CacheStoreRoot::new(target.join("mizar").join(id))
    };
    let selected = cache("math");
    let sibling = cache("client");
    let keep = sibling.blob_path(&sibling.write_blob(b"sibling").unwrap());
    let first = selected.blob_path(&selected.write_blob(b"first").unwrap());
    let second = selected.blob_path(&selected.write_blob(b"second").unwrap());
    fixture.write("output/debug/keep", "native");

    // Forward real metadata, inserting or replacing an entry on the second target query.
    let query = root.join("query");
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o700)
        .open(&query)
        .unwrap()
        .write_all(
            br#"#!/bin/sh
set -eu
case " $* " in
    *" --no-deps "*)
        if test -f queried; then
            if test -f "$ENTRY"; then mv "$ENTRY" saved; fi
            ln -s "$KEEP" "$ENTRY"
        else
            : > queried
        fi;;
esac
exec "$REAL_CARGO" "$@"
"#,
        )
        .unwrap();
    let mut clean = Command::new(env!("CARGO_BIN_EXE_cargo-mizar"));
    clean
        .current_dir(root)
        .args(["mizar", "clean", "--package", "math"])
        .env("CARGO_TARGET_DIR", &target)
        .env("REAL_CARGO", env!("CARGO"))
        .env("KEEP", &keep)
        .env("CARGO", &query);
    for entry in [first.with_file_name("late"), second.clone()] {
        let output = clean.env("ENTRY", &entry).output().unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{stderr}");
        assert!(stderr.contains("stale cache entry"), "{stderr}");
        assert_eq!(fs::read_link(&entry).unwrap(), keep);
        assert_eq!(fs::read(&first).unwrap(), b"first");
        fs::remove_file(root.join("queried")).unwrap();
        fs::remove_file(&entry).unwrap();
        if entry == second {
            fs::rename(root.join("saved"), &second).unwrap();
        }
        assert_eq!(fs::read(&second).unwrap(), b"second");
    }
    let output = clean.env("CARGO", env!("CARGO")).output().unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(!first.exists() && !second.exists());
    assert_eq!(fs::read(keep).unwrap(), b"sibling");
    assert_eq!(fs::read(target.join("debug/keep")).unwrap(), b"native");
    assert_eq!(
        fs::read(root.join("math/src/local.miz")).unwrap(),
        b":: source\n"
    );
}

#[test]
fn cargo_fmt_check_reports_first_source_reasons_without_writing() {
    use serde_json::{Value, json};

    let fixture = SourcePathFixture::new();
    fixture.write(
        "Cargo.toml",
        "[workspace]\nmembers = ['amber', 'blue']\nresolver = '3'\n",
    );
    for name in ["amber", "blue"] {
        fixture.write(
            &format!("{name}/Cargo.toml"),
            &format!(
                "[package]\nname = '{name}'\nversion = '0.1.0'\nedition = '2024'\n[package.metadata.mizar]\nedition = '2026'\n"
            ),
        );
        fixture.write(&format!("{name}/src/lib.rs"), "");
    }
    fixture.cargo(&["generate-lockfile", "--offline"], 0, "");
    let check = |amber: &str, blue: &str, selection: &[&str], failure: Option<(&str, &str)>| {
        let sources = [("amber/src/first.miz", amber), ("blue/src/next.miz", blue)];
        for (path, raw) in sources {
            fixture.write(path, raw);
        }
        for json in [false, true] {
            let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_cargo-mizar"));
            command
                .current_dir(fixture.root())
                .args(["mizar", "fmt", "--check"])
                .args(selection);
            if json {
                command.args(["--message-format", "json"]);
            }
            let output = command.output().unwrap();
            assert_eq!(
                output.status.code(),
                Some(i32::from(failure.is_some())),
                "{output:?}"
            );
            for (path, raw) in sources {
                assert_eq!(fs::read(fixture.root().join(path)).unwrap(), raw.as_bytes());
            }
            if json {
                assert!(output.stderr.is_empty());
                assert_eq!(
                    serde_json::from_slice::<Value>(&output.stdout).unwrap(),
                    json!({
                        "schema_version": 1, "kind": "command_finished", "command": "fmt",
                        "success": failure.is_none(),
                        "error": failure.map(|(file, _)| format!("{file}: formatting required")),
                    })
                );
            } else {
                assert!(output.stdout.is_empty());
                let expected = failure.map_or_else(String::new, |(file, reason)| {
                    format!("cargo mizar: {file}: formatting required ({reason})\n")
                });
                assert_eq!(output.stderr, expected.as_bytes());
            }
        }
    };
    let bom = "\u{feff}:: amber\n";
    let missing = ":: blue";
    check(
        bom,
        missing,
        &["--workspace"],
        Some(("amber src/first.miz", "Session normalization")),
    );
    check(
        bom,
        missing,
        &["--package", "blue"],
        Some(("blue src/next.miz", "missing final newline")),
    );
    check(
        ":: start\r\n:: end",
        "",
        &[],
        Some((
            "amber src/first.miz",
            "Session normalization and missing final newline",
        )),
    );
    check("", ":: blue\n", &[], None);
}

#[test]
fn cargo_check_distinguishes_member_start_and_dependency_only_names() {
    let f = SourcePathFixture::new();
    f.write(
        "Cargo.toml",
        "[workspace]\nmembers=['tools/front','map']\nexclude=['v1','v2','old']\nresolver='3'\n",
    );
    for (dir, name, version) in [
        ("tools/front", "pilot", 1),
        ("map", "route", 3),
        ("old", "route", 1),
        ("v2", "chart", 2),
        ("v1", "chart", 1),
    ] {
        let deps = if name == "pilot" {
            "[dependencies]
             legacy={package='route',path='../../old'}
             newer={package='chart',path='../../v2'}
             older={package='chart',path='../../v1'}"
        } else {
            ""
        };
        // Only the member named route has an edition that check rejects.
        let edition = if dir == "map" { 2025 } else { 2026 };
        f.write(
            &format!("{dir}/Cargo.toml"),
            &format!(
                "[package]\nname='{name}'\nversion='{version}.0.0'\nedition='2024'\n[package.metadata.mizar]\nedition='{edition}'\n{deps}\n"
            ),
        );
        f.write(&format!("{dir}/src/lib.rs"), "");
        f.write(&format!("{dir}/src/local.miz"), "type Scalar = set;\n");
    }
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    let root = f.root();
    let lock = fs::read(root.join("Cargo.lock")).unwrap();
    let member = root.join("tools/front");
    let args = [
        "metadata",
        "--locked",
        "--offline",
        "--format-version=1",
        "--manifest-path=map/Cargo.toml",
    ];
    let metadata: serde_json::Value = serde_json::from_slice(&f.cargo(&args, 0, "")).unwrap();
    assert_eq!(metadata["workspace_root"], root.to_str().unwrap());
    let target = metadata["packages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == metadata["resolve"]["root"])
        .unwrap();
    assert_eq!(target["name"], "route");
    assert_eq!(target["version"], "3.0.0");
    let check = |cwd: &Path, name: &str, format: &str| {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_cargo-mizar"))
            .current_dir(cwd)
            .args(["mizar", "check", "--package", name])
            .args(["--message-format", format])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        if format == "json" {
            assert!(output.stderr.is_empty(), "{output:?}");
            let status: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
            status["error"].as_str().unwrap().to_owned()
        } else {
            assert!(output.stdout.is_empty(), "{output:?}");
            String::from_utf8(output.stderr).unwrap()
        }
    };
    let route = ["mizar", "check", "--package", "route"];
    f.cargo(
        &route,
        1,
        "route src/local.miz: expected a top-level 2026 module",
    );
    f.cargo(
        &["mizar", "check", "--package", "route", "--package", "route"],
        2,
        "usage",
    );
    assert_eq!(
        check(&member, "route", "human"),
        format!("cargo mizar: started in member pilot@1.0.0. Run from workspace root {root:?}\n")
    );
    // An excluded package below the same root is not a member.
    let old = root.join("old");
    assert!(
        check(&old, "route", "human")
            .starts_with(&format!("cargo mizar: {}/Cargo.lock:", old.display()))
    );
    assert!(
        check(&member, "route", "json").starts_with(member.join("Cargo.lock").to_str().unwrap())
    );

    let mismatch = "expected a matching Mizar workspace member";
    assert_eq!(
        check(root, "chart", "human"),
        format!("cargo mizar: {mismatch} (non-member packages: chart@1.0.0, chart@2.0.0)\n")
    );
    assert_eq!(check(root, "chart", "json"), mismatch);
    assert_eq!(
        check(root, "older", "human"),
        format!("cargo mizar: {mismatch}\n")
    );
    assert_eq!(fs::read(root.join("Cargo.lock")).unwrap(), lock);
    assert!(!member.join("Cargo.lock").exists());
    assert!(!old.join("Cargo.lock").exists());
}

#[test]
fn cargo_workspace_dispatch_and_maintenance() {
    let fixture = SourcePathFixture::new();
    let root = fixture.root();
    fs::create_dir(root.join("scratch")).unwrap();
    fixture.write(
        "Cargo.toml",
        "[workspace]\nmembers = ['math', 'client']\nresolver = '3'\n",
    );
    let fixtures = crate_root().join("../../tests/fixtures/x-base2026");
    let base = fixture.base.join("base-2026");
    fs::create_dir_all(base.join("src")).unwrap();
    for path in ["Cargo.toml", "src/lib.rs", "src/boolean.miz"] {
        fs::copy(fixtures.join("foundation").join(path), base.join(path)).unwrap();
    }
    fs::copy(fixtures.join("Cargo.lock"), base.join("Cargo.lock")).unwrap();
    for name in ["math", "client"] {
        let deps = if name == "client" {
            format!("[dependencies]\nbase = {{ path = {base:?} }}\n")
        } else {
            String::new()
        };
        fixture.write(&format!("{name}/Cargo.toml"), &format!(
            "[package]\nname = '{name}'\nversion = '0.1.0'\nedition = '2024'\n[package.metadata.mizar]\nedition = '2026'\n{deps}"
        ));
    }
    let definition = include_str!("../../../tests/fixtures/x-base2026/foundation/src/subset.miz");
    let source = format!(
        "{definition}\ntheorem SubsetTrans: for X, Y, Z being set st X c= Y & Y c= Z holds X c= Z by SubsetDef;\n"
    );
    fixture.write("math/src/local.miz", &source);
    fixture.write("math/src/lib.rs", "");
    fixture.write("math/build.rs", "compile_error!(\"compiled math\");");
    fixture.write(
        "client/src/program.miz",
        include_str!("../../../tests/fixtures/a-bool/computation.miz"),
    );
    fixture.write(
        "client/src/lib.rs",
        r#"include!(concat!(env!("OUT_DIR"), "/generated.rs"));
const _: fn(&bool) -> bool = program::identity_bool;"#,
    );
    fixture.write(
        "client/build.rs",
        r#"use std::{env, fs, path::PathBuf};
fn main() {
    println!("cargo::rerun-if-changed=action");
    println!("cargo::rerun-if-env-changed=MIZAR_GENERATED_RS");
    let rust = env::var("MIZAR_GENERATED_RS").unwrap();
    fs::write(PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("generated.rs"), &rust).unwrap();
    fs::write("ran", rust).unwrap();
    if fs::read_to_string("action").unwrap() == "edit" {
        fs::write("../math/src/local.miz", ":: changed").unwrap();
    }
}"#,
    );
    fixture.write("client/action", "");
    fixture.cargo(&["generate-lockfile", "--offline"], 0, "");
    let ran = root.join("client/ran");
    fixture.cargo(
        &["mizar", "verify", "--workspace", "--locked", "--offline"],
        0,
        "verify passed (math [dev, development] solver-trusted BatSat)",
    );
    let report = fixture.cargo(
        &["mizar", "verify", "--workspace", "--message-format", "json"],
        0,
        "",
    );
    let status: serde_json::Value = serde_json::from_slice(&report).unwrap();
    let target = status["sequents"][0]["target"].as_str().unwrap();
    assert!(target.contains("SubsetTrans"), "{target}");
    assert_eq!(
        status,
        serde_json::json!({
            "schema_version": 1, "kind": "command_finished", "command": "verify",
            "success": true, "error": null,
            "sequents": [{
                "package": "math", "target": target, "profile": "dev",
                "disposition": "development", "method": "solver_trusted_batsat",
            }],
        })
    );
    assert!(!ran.exists());
    let lock = fs::read(root.join("Cargo.lock")).unwrap();
    let selection = mizar_resolve::imports::LockedWorkspace::read(
        &WorkspaceRoot::new(root.to_str().unwrap()),
        None,
    )
    .unwrap();
    let load = |name: &str, module: &str, text: &str| {
        let (key, member, _) = selection
            .members()
            .find(|(k, _, _)| k.name == name)
            .unwrap();
        selection.load_local(
            key,
            &mizar_resolve::resolved_ast::ModuleId::new(
                member.package_id.clone(),
                ModulePath::new(module),
            ),
            mizar_session::hash_text(text),
            snapshot_id(1),
            &InMemorySessionIdAllocator::new(),
        )
    };
    load("math", "local", &source).unwrap();
    assert_eq!(
        load("math", "local", "").unwrap_err(),
        "intake.source-mismatch"
    );
    assert_eq!(
        load(
            "client",
            "program",
            include_str!("../../../tests/fixtures/a-bool/computation.miz")
        )
        .unwrap_err(),
        "intake.package"
    );
    for file in ["math/Cargo.toml", "Cargo.lock"] {
        let saved = fs::read_to_string(root.join(file)).unwrap();
        fixture.write(file, &format!("{saved}\n# drift\n"));
        assert_eq!(
            load("math", "local", &source).unwrap_err(),
            "stale staging inputs"
        );
        fixture.write(file, &saved);
    }

    // Return real metadata from a transient edit to an unselected sibling.
    // Disk reads alone cannot detect it once the wrapper has restored the file.
    fixture.write(
        "query-cargo",
        r#"#!/bin/sh
set -eu
test "$1 $2 $3 $4 $5" = "metadata --format-version 1 --locked --offline"
echo query >> queries
if [ "$(wc -l < queries)" != "$DRIFT" ]; then exec "$REAL_CARGO" "$@"; fi
cp client/Cargo.toml saved
sed "s/^edition = '2026'$/edition = '2025'/" saved > client/Cargo.toml
"$REAL_CARGO" "$@" > changed.json
mv saved client/Cargo.toml
cat changed.json
"#,
    );
    let query = root.join("query-cargo");
    fs::set_permissions(&query, fs::Permissions::from_mode(0o700)).unwrap();
    let sibling = fs::read(root.join("client/Cargo.toml")).unwrap();
    for present in [false, true] {
        for drift in [0, 2, 3, 4] {
            fixture.write("queries", "");
            let dir = root.join(format!("target-{present}-{drift}"));
            if present {
                fs::create_dir(&dir).unwrap();
            }
            let output = std::process::Command::new(env!("CARGO_BIN_EXE_cargo-mizar"))
                .args([
                    "mizar",
                    "verify",
                    "--locked",
                    "--offline",
                    "--package",
                    "math",
                    "--message-format",
                    "json",
                ])
                .env("CARGO", &query)
                .env("REAL_CARGO", env!("CARGO"))
                .env("CARGO_TARGET_DIR", dir)
                .env("DRIFT", drift.to_string())
                .current_dir(root)
                .output()
                .unwrap();
            let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
            assert_eq!(fs::read(root.join("client/Cargo.toml")).unwrap(), sibling);
            assert_eq!(fs::read(root.join("Cargo.lock")).unwrap(), lock);
            // Even an early refusal gets a final staging check.
            let calls = fs::read_to_string(root.join("queries")).unwrap();
            assert_eq!(calls.lines().count(), if drift == 2 { 3 } else { 4 });
            if drift == 0 {
                assert!(output.status.success());
                assert_eq!(result, status);
            } else {
                let changed: serde_json::Value =
                    serde_json::from_slice(&fs::read(root.join("changed.json")).unwrap()).unwrap();
                assert!(
                    changed["packages"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|p| p["name"] == "client"
                            && p["metadata"]["mizar"]["edition"] == "2025")
                );
                assert!(changed["packages"].as_array().unwrap().iter().any(|p| {
                    p["name"] == "base"
                        && p["manifest_path"] == base.join("Cargo.toml").to_str().unwrap()
                }));
                fs::remove_file(root.join("changed.json")).unwrap();
                assert_eq!(output.status.code(), Some(1));
                assert_eq!(result["success"], false);
                assert!(
                    result["error"]
                        .as_str()
                        .unwrap()
                        .ends_with("stale staging inputs")
                );
                assert!(result.get("sequents").is_none());
            }
        }
    }
    let build = ["mizar", "build", "--workspace"];
    let math = root.join("math/src/local.miz");
    fixture.write("mizar.pkg", "not a Cargo manifest");
    fixture.write("mizar.lock", "not a Cargo lock");
    fixture.write("math/src/local.miz", &source.replace(" by SubsetDef", ""));
    fixture.cargo(
        &build,
        1,
        "math src/local.miz: source-sequent.atp.invalid_candidate",
    );
    assert!(!ran.exists());
    let diagnostics = [
        "mizar",
        "diagnostics",
        "--package",
        "math",
        "--message-format",
        "json",
    ];
    let report = fixture.cargo(&diagnostics, 1, "");
    assert_eq!(fixture.cargo(&diagnostics, 1, ""), report);
    let status: serde_json::Value = serde_json::from_slice(&report).unwrap();
    assert_eq!(status["kind"], "command_finished");
    assert_eq!(status["success"], false);
    assert!(status.get("sequents").is_none());
    assert!(
        status["error"]
            .as_str()
            .unwrap()
            .contains("math src/local.miz: source-sequent.atp.invalid_candidate")
    );
    fixture.cargo(&["mizar", "check", "--package", "client"], 0, "");
    assert!(!ran.exists());
    fixture.cargo(
        &["mizar", "verify", "--package", "base"],
        1,
        "matching Mizar workspace member",
    );
    fixture.cargo(
        &["mizar", "verify", "--workspace", "--package", "math"],
        2,
        "usage",
    );
    fixture.cargo(
        &["mizar", "verify", "--manifest-path", "mizar.pkg"],
        2,
        "usage",
    );

    fixture.write("math/src/local.miz", &source);
    fixture.write("math/Cargo.lock", "# obsolete standalone lock");
    fixture.cargo(
        &["mizar", "verify", "--package", "math"],
        1,
        "member lock shadows workspace inputs",
    );
    fs::remove_file(root.join("math/Cargo.lock")).unwrap();
    fixture.cargo(&build, 0, "");
    assert!(
        fs::read_to_string(&ran)
            .unwrap()
            .contains("fn r#identity_bool")
    );
    fs::remove_file(&ran).unwrap();
    fixture.write("client/action", "edit");
    fixture.cargo(&build, 1, "stale staging inputs");
    assert_eq!(fs::read_to_string(&math).unwrap(), ":: changed");
    fs::remove_file(&ran).unwrap();

    let fmt = ["mizar", "fmt", "--check"];
    fixture.cargo(&fmt, 1, "math src/local.miz: formatting required");
    assert_eq!(fs::read_to_string(&math).unwrap(), ":: changed");
    fixture.write("math/src/local.miz", ":: text\r\n");
    fixture.cargo(&fmt, 1, "formatting required");
    fixture.cargo(&["mizar", "fmt", "--check", "--package", "client"], 0, "");
    fixture.write("math/src/local.miz", ":: no proof\n");
    fixture.cargo(&fmt, 0, "");

    use mizar_cache::cache_store::CacheStoreRoot;
    use std::os::unix::fs::symlink;
    let packages = mizar_build::planner::read_cargo_workspace(
        &WorkspaceRoot::new(root.to_str().unwrap()),
        &env!("CARGO_PKG_VERSION").parse().unwrap(),
    )
    .unwrap();
    let cache = |name: &str| {
        let (_, p) = packages.iter().find(|(k, _)| k.name == name).unwrap();
        let id = mizar_session::hash_text(p.package_id.as_str()).to_lower_hex();
        CacheStoreRoot::new(root.join("target/mizar").join(id))
    };
    let clean = ["mizar", "clean", "--package", "math"];
    let selected = cache("math");
    let sibling = cache("client");
    let keep = sibling.blob_path(&sibling.write_blob(b"sibling").unwrap());
    fixture.write("target/debug/keep", "native");
    fixture.cargo(&["mizar", "clean"], 2, "usage");
    fixture.cargo(
        &["mizar", "clean", "--package", "../client"],
        1,
        "matching Mizar workspace member",
    );
    symlink(sibling.root(), selected.root()).unwrap();
    fixture.cargo(&clean, 1, "unsafe cache directory");
    fs::remove_file(selected.root()).unwrap();
    let blob = selected.blob_path(&selected.write_blob(b"selected").unwrap());
    let foreign = blob.with_file_name("unexpected");
    symlink(&math, &foreign).unwrap();
    fixture.cargo(&clean, 1, "unexpected cache entry");
    assert!(foreign.is_symlink());
    fs::remove_file(&foreign).unwrap();
    fs::hard_link(&math, &foreign).unwrap();
    fixture.cargo(&clean, 1, "unexpected cache entry");
    fs::remove_file(&foreign).unwrap();
    let other = selected.blob_path(&selected.write_blob(b"other").unwrap());
    fs::write(&other, "corrupt").unwrap();
    fixture.cargo(&clean, 1, "invalid cache blob");
    assert_eq!(fs::read(&blob).unwrap(), b"selected");
    fs::write(&other, "other").unwrap();
    fixture.cargo(&clean, 0, "");
    assert!(!blob.exists() && !other.exists());
    fixture.cargo(&clean, 0, "");
    assert_eq!(fs::read(&keep).unwrap(), b"sibling");
    assert_eq!(fs::read(root.join("target/debug/keep")).unwrap(), b"native");
    assert_eq!(fs::read(&math).unwrap(), b":: no proof\n");
    assert!(!ran.exists());
    assert_eq!(fs::read(root.join("Cargo.lock")).unwrap(), lock);
    // Edit Base during its own Cargo query, after resolving the import.
    // The failing client must not report an obsolete validation result.
    fixture.write(
        "client/src/program.miz",
        include_str!("../../../tests/fixtures/a-bool/wrong-literal.miz"),
    );
    use std::os::unix::fs::PermissionsExt;
    fixture.write(
        "edit-cargo",
        r#"#!/bin/sh
if [ "$PWD" = "$BASE" ]; then echo ':: drift' >> src/boolean.miz; fi
exec "$REAL_CARGO" "$@"
"#,
    );
    let edit = root.join("edit-cargo");
    fs::set_permissions(&edit, fs::Permissions::from_mode(0o700)).unwrap();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_cargo-mizar"))
        .args(["mizar", "diagnostics", "--package", "client"])
        .env("BASE", &base)
        .env("CARGO", edit)
        .env("REAL_CARGO", env!("CARGO"))
        .env("CARGO_TARGET_DIR", root.join("target"))
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        fs::read_to_string(base.join("src/boolean.miz"))
            .unwrap()
            .contains(":: drift")
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "cargo mizar: stale staging inputs\n"
    );
    fs::remove_file(root.join("Cargo.lock")).unwrap();
    fixture.cargo(&clean, 1, "expected Cargo.toml and Cargo.lock");
    assert!(!root.join("Cargo.lock").exists());
}

#[test]
fn cargo_watch_reports_selected_package_transitions() {
    use std::{
        io::{BufRead, BufReader},
        process::{Command, Stdio},
    };

    let f = SourcePathFixture::new();
    let manifest = |active: &str, second: &str| {
        format!(
            "[workspace]\nmembers=['peer']
             [package]\nname='coast'\nversion='1.0.0'\nedition='2024'
             [package.metadata.mizar]\nedition='2026'
             [dependencies]
             first={{package='tide',path='../first',optional=true}}
             second={{package='tide',path='../{second}',optional=true}}
             [features]\ndefault=['dep:{active}']\n"
        )
    };
    f.write("Cargo.toml", &manifest("first", "second"));
    f.write("src/lib.rs", "");
    f.write(
        "src/coast.miz",
        "definition let X, Y be set; pred CoastDef: X c= Y means
         for x being object st x in X holds x in Y; end;\n",
    );
    // The first version stays in the workspace graph even when coast drops it.
    f.write(
        "peer/Cargo.toml",
        "[package]\nname='peer'\nversion='1.0.0'\nedition='2024'
         [package.metadata.mizar]\nedition='2026'
         [dependencies]\ntide={path='../../first'}\n",
    );
    f.write("peer/src/lib.rs", "");
    for (dir, major) in [("first", 1), ("second", 2), ("replacement", 2)] {
        f.write(
            &format!("../{dir}/Cargo.toml"),
            &format!(
                "[package]\nname='tide'\nversion='{major}.0.0'\nedition='2024'
                 [package.metadata.mizar]\nedition='2026'\n"
            ),
        );
        f.write(&format!("../{dir}/src/lib.rs"), "");
        f.write(
            &format!("../{dir}/src/{dir}.miz"),
            "private type Wave = set;",
        );
    }
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    let mut child = Command::new("timeout")
        .args(["90", env!("CARGO_BIN_EXE_cargo-mizar"), "mizar", "watch"])
        .args(["--locked", "--offline", "--package", "coast"])
        .args(["--count", "3"])
        .current_dir(f.root())
        .env("CARGO_TARGET_DIR", f.root().join("target"))
        .stderr(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(child.stderr.take().unwrap()).lines();
    let mut next = || lines.next().unwrap().unwrap();
    assert_eq!(next(), "cargo mizar: check passed");
    f.replace_manifest("Cargo.toml", &manifest("second", "second"));
    assert_eq!(
        next(),
        "cargo mizar: rechecking (tide@1.0.0 left monitoring, tide@2.0.0 entered monitoring, manifest/lock inputs changed)"
    );
    assert_eq!(next(), "cargo mizar: check passed");
    f.replace_manifest("Cargo.toml", &manifest("second", "replacement"));
    assert_eq!(
        next(),
        "cargo mizar: rechecking (tide@2.0.0 monitoring: 1 entered, 1 left (identity unknown), manifest/lock inputs changed)"
    );
    assert_eq!(next(), "cargo mizar: check passed");
    assert!(lines.next().is_none());
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert!(output.stdout.is_empty());
}

#[test]
fn cargo_watch_explains_stable_rechecks() {
    use std::{
        io::{BufRead, BufReader, Read},
        os::unix::fs::PermissionsExt,
        process::{Command, Stdio},
    };

    let f = SourcePathFixture::new();
    let root = f.root();
    fs::create_dir(root.join("scratch")).unwrap();
    f.write(
        "Cargo.toml",
        "[workspace]\nmembers=['beacon','harbor']\nresolver='3'\n",
    );
    let definition = include_str!("../../../tests/fixtures/x-base2026/foundation/src/subset.miz");
    for name in ["beacon", "harbor"] {
        f.write(
            &format!("{name}/Cargo.toml"),
            &format!(
                "[package]\nname='{name}'\nversion='1.0.0'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n"
            ),
        );
        f.write(&format!("{name}/src/lib.rs"), "");
        f.write(&format!("{name}/src/tide.miz"), definition);
    }
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    let lock = fs::read_to_string(root.join("Cargo.lock")).unwrap();
    let manifest = fs::read_to_string(root.join("harbor/Cargo.toml")).unwrap();
    // Let the observer see drift.miz once, then move it during dispatch.
    // Only the change at its final coordinate may be reported.
    f.write(
        "edit-cargo",
        r#"#!/bin/sh
set -e
if [ -f beacon/src/drift.miz ]; then
    if [ -f observed ]; then
        mv beacon/src/drift.miz harbor/src/tide.miz
    else
        touch observed
    fi
fi
exec "$REAL_CARGO" "$@"
"#,
    );
    let edit = root.join("edit-cargo");
    fs::set_permissions(&edit, fs::Permissions::from_mode(0o700)).unwrap();
    for format in ["human", "json"] {
        f.write("harbor/src/tide.miz", definition);
        f.write("harbor/Cargo.toml", &manifest);
        let mut child = Command::new("timeout")
            .args(["90", env!("CARGO_BIN_EXE_cargo-mizar"), "mizar", "watch"])
            .args(["--workspace", "--locked", "--offline", "--count", "8"])
            .args(["--message-format", format])
            .env("CARGO", &edit)
            .env("REAL_CARGO", env!("CARGO"))
            .current_dir(root)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let output: Box<dyn Read> = if format == "human" {
            Box::new(child.stderr.take().unwrap())
        } else {
            Box::new(child.stdout.take().unwrap())
        };
        let mut lines = BufReader::new(output).lines();
        let mut status = |reason: Option<&str>, error: Option<&str>| {
            let mut next = || lines.next().unwrap().unwrap();
            if format == "human" {
                if let Some(reason) = reason {
                    assert_eq!(next(), format!("cargo mizar: rechecking ({reason})"));
                }
                assert_eq!(
                    next(),
                    format!("cargo mizar: {}", error.unwrap_or("check passed"))
                );
            } else {
                assert_eq!(
                    serde_json::from_str::<serde_json::Value>(&next()).unwrap(),
                    serde_json::json!({
                        "schema_version": 1, "kind": "command_finished", "command": "watch",
                        "success": error.is_none(), "error": error,
                    })
                );
            }
        };
        status(None, None);
        // Insert ahead of tide.miz without changing either package's tide.
        f.replace_manifest("beacon/src/bay.miz", &format!("{definition}:: bay\n"));
        status(Some("source added beacon@1.0.0 src/bay.miz"), None);
        f.replace_manifest(
            "beacon/src/drift.miz",
            &format!("{definition}:: private edit\n"),
        );
        status(Some("source changed harbor@1.0.0 src/tide.miz"), None);
        fs::remove_file(root.join("observed")).unwrap();
        fs::remove_file(root.join("beacon/src/bay.miz")).unwrap();
        status(Some("source deleted beacon@1.0.0 src/bay.miz"), None);
        f.replace_manifest("harbor/Cargo.toml", &format!("{manifest}# private edit\n"));
        status(Some("manifest/lock inputs changed"), None);
        f.replace_manifest("Cargo.lock", &format!("{lock}# private edit\n"));
        status(Some("manifest/lock inputs changed"), None);
        fs::remove_file(root.join("Cargo.lock")).unwrap();
        status(None, Some("expected Cargo.toml and Cargo.lock"));
        f.replace_manifest("Cargo.lock", &lock);
        status(Some("workspace acquisition recovered"), None);
        assert!(lines.next().is_none());
        let other = child.wait_with_output().unwrap();
        assert!(other.status.success());
        assert!(other.stdout.is_empty() && other.stderr.is_empty());
    }
}

#[test]
fn cargo_watch_rechecks_changed_inputs() {
    use std::{
        io::{BufRead, BufReader},
        os::unix::fs::PermissionsExt,
        process::{Command, Stdio},
    };

    let fixture = SourcePathFixture::new();
    let root = fixture.root();
    fs::create_dir(root.join("scratch")).unwrap();
    fixture.write(
        "Cargo.toml",
        "[workspace]\nmembers = ['math', 'client']\nresolver = '3'\n",
    );
    let fixtures = crate_root().join("../../tests/fixtures/x-base2026");
    let base = fixture.base.join("base");
    fs::create_dir_all(base.join("src")).unwrap();
    for path in ["Cargo.toml", "src/lib.rs", "src/boolean.miz"] {
        fs::copy(fixtures.join("foundation").join(path), base.join(path)).unwrap();
    }
    fs::copy(fixtures.join("Cargo.lock"), base.join("Cargo.lock")).unwrap();
    let manifest = "[package]\nname = 'math'\nversion = '0.1.0'\nedition = '2024'\n[package.metadata.mizar]\nedition = '2026'\n";
    fixture.write("math/Cargo.toml", manifest);
    fixture.write(
        "client/Cargo.toml",
        &format!(
            "{}[dependencies]\nbase = {{ path = {base:?} }}\n",
            manifest.replace("'math'", "'client'")
        ),
    );
    for name in ["math", "client"] {
        fixture.write(&format!("{name}/src/lib.rs"), "");
        fixture.write(
            &format!("{name}/build.rs"),
            "compile_error!(\"watch compiled client\");",
        );
    }
    let definition = include_str!("../../../tests/fixtures/x-base2026/foundation/src/subset.miz");
    let source = format!(
        "{definition}\ntheorem SubsetTrans: for X, Y, Z being set st X c= Y & Y c= Z holds X c= Z by SubsetDef;\n"
    );
    let local = "math/src/local.miz";
    let program = "client/src/program.miz";
    let invalid = include_str!("../../../tests/fixtures/a-bool/wrong-literal.miz");
    fixture.write(local, &source);
    fixture.write(program, invalid);
    fixture.cargo(&["generate-lockfile", "--offline"], 0, "");
    fixture.cargo(&["mizar", "watch", "--count", "0"], 2, "usage");
    fixture.cargo(&["mizar", "check", "--count", "1"], 2, "usage");
    fixture.cargo(
        &["mizar", "watch", "--workspace", "--count", "1"],
        1,
        "client src/program.miz: boolean.e2_postcondition",
    );

    // Change the pinned definition mid-check. Only the new foundation
    // refusal may consume a report, never the stale client error.
    fixture.write(
        "edit-cargo",
        r#"#!/bin/sh
if [ "$PWD" = "$BASE" ] && [ ! -f edited ]; then
    echo ':: drift' >> src/boolean.miz
    touch edited
fi
exec "$REAL_CARGO" "$@"
"#,
    );
    let edit = root.join("edit-cargo");
    fs::set_permissions(&edit, fs::Permissions::from_mode(0o700)).unwrap();

    let lock = fs::read(root.join("Cargo.lock")).unwrap();
    for (name, count) in [("math", "9"), ("client", "3")] {
        let mut child = Command::new("timeout")
            .args(["90", env!("CARGO_BIN_EXE_cargo-mizar"), "mizar", "watch"])
            .args(["--locked", "--offline", "--message-format", "json"])
            .args(["--package", name, "--count", count])
            .env("BASE", &base)
            .env("CARGO", &edit)
            .env("REAL_CARGO", env!("CARGO"))
            .env("TMPDIR", root.join("scratch"))
            .env("CARGO_TARGET_DIR", root.join("target"))
            .current_dir(root)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
        let mut status = |error: Option<&str>| {
            let report: serde_json::Value =
                serde_json::from_str(&lines.next().unwrap().unwrap()).unwrap();
            assert_eq!(report["command"], "watch");
            assert_eq!(report["kind"], "command_finished");
            assert_eq!(report["success"], error.is_none(), "{report}");
            if name == "math" && error.is_none() {
                assert_eq!(report["sequents"][0]["package"], "math");
                assert_eq!(report["sequents"][0]["method"], "solver_trusted_batsat");
            } else {
                assert!(report.get("sequents").is_none(), "{report}");
            }
            if let Some(message) = error {
                assert!(
                    report["error"].as_str().unwrap().contains(message),
                    "{report}"
                );
            } else {
                assert!(report["error"].is_null());
            }
        };

        if name == "math" {
            status(None);
            fixture.write(program, &format!("{invalid}:: sibling edit\n"));
            std::thread::sleep(std::time::Duration::from_secs(1));
            fixture.write(local, &source.replace(" by SubsetDef", ""));
            status(Some(
                "math src/local.miz: source-sequent.atp.invalid_candidate",
            ));
            fixture.write(local, &source);
            status(None);
            fixture.replace_manifest(
                "math/Cargo.toml",
                &format!("{manifest}proof_evidence = true\n"),
            );
            status(Some("source sequent requires an exact development policy"));
            fixture.replace_manifest("math/Cargo.toml", manifest);
            status(None);
            fs::remove_file(root.join("Cargo.lock")).unwrap();
            status(Some("expected Cargo.toml and Cargo.lock"));
            assert!(!root.join("Cargo.lock").exists());
            fs::write(root.join("Cargo.lock"), &lock).unwrap();
            status(None);
            fixture.write("math/src/extra.miz", &source);
            status(Some("math: expected one Mizar source"));
            fs::remove_file(root.join("math/src/extra.miz")).unwrap();
            status(None);
        } else {
            status(Some("boolean.invalid_foundation_source"));
            let boolean = base.join("src/boolean.miz");
            assert!(
                fs::read_to_string(&boolean)
                    .unwrap()
                    .ends_with(":: drift\n")
            );
            fs::copy(fixtures.join("foundation/src/boolean.miz"), boolean).unwrap();
            status(Some("boolean.e2_postcondition"));
            fixture.write(
                program,
                include_str!("../../../tests/fixtures/a-bool/computation.miz"),
            );
            status(None);
        }
        assert!(lines.next().is_none());
        assert!(child.wait().unwrap().success());
        assert_eq!(fs::read(root.join("Cargo.lock")).unwrap(), lock);
    }
}

#[test]
fn cargo_watch_requires_comparable_dependency_hashes() {
    use std::{
        io::{BufRead, BufReader},
        os::unix::fs::symlink,
        process::{Command, Stdio},
    };

    let f = SourcePathFixture::new();
    f.write(
        "Cargo.toml",
        "[package]\nname='client'\nversion='1.0.0'\nedition='2024'\n[workspace]
         [dependencies]\nalgebra={path='../algebra'}
         [package.metadata.mizar]\nedition='2026'\n",
    );
    f.write("src/lib.rs", "");
    f.write("src/reports/api.miz", "type Example = set;");
    let manifest = "[package]\nname='algebra'\nversion='1.0.0'\nedition='2024'
                    [package.metadata.mizar]\nedition='2026'\n";
    f.write("../algebra/Cargo.toml", manifest);
    f.write("../algebra/src/lib.rs", "");
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    let lock = "version = 4\n[[package]]\nname='algebra'\nversion='1.0.0'\n";
    f.write("../algebra/Cargo.lock", lock);

    let mut child = Command::new("timeout")
        .args(["90", env!("CARGO_BIN_EXE_cargo-mizar"), "mizar", "watch"])
        .args(["--package", "client", "--count", "5"])
        .current_dir(f.root())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(child.stderr.take().unwrap()).lines();
    let mut next = || lines.next().unwrap().unwrap();
    let status = "cargo mizar: client src/reports/api.miz: expected a top-level 2026 module";
    let reason = "cargo mizar: rechecking (manifest/lock inputs changed)";
    assert_eq!(next(), status);

    // Switch to the manifest fallback and back with identical input bytes.
    let dep = f.base.join("algebra");
    f.write("../algebra/saved.lock", lock);
    symlink("saved.lock", dep.join("next")).unwrap();
    fs::rename(dep.join("next"), dep.join("Cargo.lock")).unwrap();
    assert_eq!(next(), status);
    f.replace_manifest("../algebra/Cargo.toml", &format!("{manifest}# edit\n"));
    assert_eq!(next(), reason);
    assert_eq!(next(), status);
    f.replace_manifest("../algebra/Cargo.lock", lock);
    assert_eq!(next(), status);
    f.replace_manifest("../algebra/Cargo.lock", &format!("{lock}# edit\n"));
    assert_eq!(next(), reason);
    assert_eq!(next(), status);
    assert!(lines.next().is_none());
    assert_eq!(child.wait().unwrap().code(), Some(1));
}

#[test]
fn cargo_watch_tracks_lockless_dependency_manifests_across_versions() {
    use std::{
        io::{BufRead, BufReader},
        os::unix::fs::PermissionsExt,
        process::{Command, Stdio},
    };

    let f = SourcePathFixture::new();
    f.write(
        "Cargo.toml",
        "[package]\nname='client'\nversion='1.0.0'\nedition='2024'\n[workspace]
         [dependencies]
         older={package='algebra',path='../v1'}
         newer={package='algebra',path='../v2'}
         [package.metadata.mizar]\nedition='2026'\n",
    );
    f.write("src/lib.rs", "");
    // One nested source gives a stable staging refusal before proof or execution.
    f.write(
        "src/reports/api.miz",
        "import older.laws as A; import newer.laws as B; export A; export B;",
    );
    let manifest = |version, feature| {
        format!(
            "[package]\nname='algebra'\nversion='{version}.0.0'\nedition='2024'
             [package.metadata.mizar]\nedition='2026'
             [features]\nleft=[]\nright=[]\ndefault=['{feature}']\n"
        )
    };
    for version in [1, 2] {
        let dir = format!("../v{version}");
        f.write(&format!("{dir}/Cargo.toml"), &manifest(version, "left"));
        f.write(&format!("{dir}/src/lib.rs"), "");
        write_lemma(&f, &dir, "set", LOCKED_LEMMA);
    }
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    let lock = fs::read(f.root().join("Cargo.lock")).unwrap();
    for dir in ["v1", "v2"] {
        assert!(mizar_build::planner::default_runtime_hash(&f.base.join(dir), None).is_none());
    }

    // Observe the real graph first. Replace only v1's native default during
    // dispatch. Its obsolete failure must not consume a report.
    f.write("../v1/next.toml", &manifest(1, "right"));
    f.write(
        "edit-cargo",
        r#"#!/bin/sh
set -e
if [ ! -f observed ]; then
    touch observed
elif [ -f ../v1/next.toml ]; then
    mv ../v1/next.toml ../v1/Cargo.toml
    echo 'obsolete metadata failure' >&2
    exit 1
fi
exec "$REAL_CARGO" "$@"
"#,
    );
    let edit = f.root().join("edit-cargo");
    fs::set_permissions(&edit, fs::Permissions::from_mode(0o700)).unwrap();
    let mut child = Command::new("timeout")
        .args(["90", env!("CARGO_BIN_EXE_cargo-mizar"), "mizar", "watch"])
        .args(["--package", "client", "--count", "2"])
        .args(["--message-format", "json"])
        .env("CARGO", edit)
        .env("REAL_CARGO", env!("CARGO"))
        .current_dir(f.root())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    for version in [1, 2] {
        if version == 2 {
            f.replace_manifest("../v2/Cargo.toml", &manifest(2, "right"));
        }
        let report: serde_json::Value =
            serde_json::from_str(&lines.next().unwrap().unwrap()).unwrap();
        assert_eq!(report["command"], "watch");
        assert_eq!(report["success"], false);
        assert_eq!(
            report["error"],
            "client src/reports/api.miz: expected a top-level 2026 module"
        );
        assert!(report.get("sequents").is_none());
        assert_eq!(
            fs::read_to_string(f.base.join(format!("v{version}/Cargo.toml"))).unwrap(),
            manifest(version, "right")
        );
    }
    assert!(lines.next().is_none());
    assert_eq!(child.wait().unwrap().code(), Some(1));
    assert_eq!(fs::read(f.root().join("Cargo.lock")).unwrap(), lock);
}

#[test]
fn cargo_watch_rechecks_locked_alias_swap_during_workspace_refusal() {
    use std::{
        io::{BufRead, BufReader},
        process::{Command, Stdio},
    };

    let f = SourcePathFixture::new();
    let package = |name: &str, version, edition| {
        format!(
            "[package]\nname='{name}'\nversion='{version}.0.0'\nedition='2024'
             [package.metadata.mizar]\nedition='{edition}'\n"
        )
    };
    let manifest = |primary, other| {
        format!(
            "{}[workspace]\nmembers=['peer']\nexclude=['v1','v2']
             [dependencies]
             primary={{package='atlas',path='v{primary}'}}
             other={{package='atlas',path='v{other}'}}\n",
            package("port", 1, 2026)
        )
    };
    f.write("Cargo.toml", &manifest(1, 2));
    f.write("src/lib.rs", "");
    let source = "import primary.map as Chart; export Chart;";
    f.write("src/routes.miz", source);
    for version in [1, 2] {
        f.write(
            &format!("v{version}/Cargo.toml"),
            &package("atlas", version, 2026),
        );
        f.write(&format!("v{version}/src/lib.rs"), "");
        f.write(&format!("v{version}/src/map.miz"), "type Coast = set;");
    }
    let peer = |edition| f.replace_manifest("peer/Cargo.toml", &package("peer", 1, edition));
    f.write("peer/src/lib.rs", "");
    peer(2026);
    let lock = "version = 4\n[[package]]\nname='atlas'\nversion='1.0.0'
                [[package]]\nname='atlas'\nversion='2.0.0'
                [[package]]\nname='peer'\nversion='1.0.0'
                [[package]]\nname='port'\nversion='1.0.0'
                dependencies=['atlas 1.0.0','atlas 2.0.0']\n";
    f.write("Cargo.lock", lock);
    let check_route = |version: &str| {
        let args = ["mizar", "deps", "--file", "src/routes.miz", "--json"];
        let graph: serde_json::Value = serde_json::from_slice(&f.cargo(&args, 0, "")).unwrap();
        let module = &graph["modules"][0];
        assert_eq!(module["direct_count"], 2, "{graph}");
        let origin = module["footprint"]["reexported_items"][0][0]
            .as_str()
            .unwrap();
        assert_eq!(graph["nodes"][origin]["path"], "atlas.map");
        assert_eq!(graph["nodes"][origin]["version"], version);
        assert_eq!(
            module["direct"][origin],
            serde_json::json!(["import", "re-export"])
        );
    };
    check_route("1.0.0");

    // Keep the same workspace refusal across two distinct locked import mappings.
    peer(2099);
    let mut child = Command::new("timeout")
        .args(["90", env!("CARGO_BIN_EXE_cargo-mizar"), "mizar", "watch"])
        .args(["--locked", "--offline", "--package", "port", "--count", "3"])
        .args(["--message-format", "json"])
        .env("CARGO_TARGET_DIR", f.root().join("target"))
        .current_dir(f.root())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut refusal = |edition| {
        let report: serde_json::Value =
            serde_json::from_str(&lines.next().unwrap().unwrap()).unwrap();
        assert_eq!(report["command"], "watch");
        assert_eq!(report["success"], false);
        assert_eq!(
            report["error"],
            format!("unsupported Mizar edition: {edition}")
        );
        assert!(report.get("sequents").is_none());
    };
    refusal(2099);
    f.replace_manifest("Cargo.toml", &manifest(2, 1));
    refusal(2099);
    peer(2098);
    refusal(2098);
    assert!(lines.next().is_none());
    assert_eq!(child.wait().unwrap().code(), Some(1));
    peer(2026);
    check_route("2.0.0");
    assert_eq!(
        fs::read_to_string(f.root().join("Cargo.lock")).unwrap(),
        lock
    );
    assert_eq!(
        fs::read_to_string(f.root().join("src/routes.miz")).unwrap(),
        source
    );
}

#[test]
fn cargo_watch_recovers_from_incomplete_manifest() {
    use std::{
        io::{BufRead, BufReader},
        process::{Command, Stdio},
    };

    let fixture = SourcePathFixture::new();
    let root = fixture.root();
    fs::create_dir(root.join("scratch")).unwrap();
    fixture.write(
        "Cargo.toml",
        "[workspace]\nmembers = ['math']\nresolver = '3'\n",
    );
    let manifest = "[package]\nname = 'math'\nversion = '0.1.0'\nedition = '2024'\n[package.metadata.mizar]\nedition = '2026'\n";
    fixture.write("math/Cargo.toml", manifest);
    fixture.write("math/src/lib.rs", "");
    let definition = include_str!("../../../tests/fixtures/x-base2026/foundation/src/subset.miz");
    fixture.write(
        "math/src/local.miz",
        &format!("{definition}\ntheorem SubsetTrans: for X, Y, Z being set st X c= Y & Y c= Z holds X c= Z by SubsetDef;\n"),
    );
    fixture.cargo(&["generate-lockfile", "--offline"], 0, "");
    let lock = fs::read(root.join("Cargo.lock")).unwrap();
    let mut child = Command::new("timeout")
        .args(["90", env!("CARGO_BIN_EXE_cargo-mizar"), "mizar", "watch"])
        .args(["--locked", "--offline", "--message-format", "json"])
        .args(["--package", "math", "--count", "3"])
        .env("TMPDIR", root.join("scratch"))
        .env("CARGO_TARGET_DIR", root.join("target"))
        .current_dir(root)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    for edit in [None, Some(""), Some(manifest)] {
        // Hold each state until this same watcher has reported it.
        if let Some(contents) = edit {
            fixture.replace_manifest("math/Cargo.toml", contents);
        }
        let report: serde_json::Value =
            serde_json::from_str(&lines.next().unwrap().unwrap()).unwrap();
        assert_eq!(report["command"], "watch");
        assert_eq!(report["kind"], "command_finished");
        assert_eq!(report["success"], edit != Some(""), "{report}");
        if edit == Some("") {
            let error = report["error"].as_str().unwrap();
            assert!(
                error.contains("cargo metadata failed") && error.contains("math/Cargo.toml"),
                "{report}"
            );
            assert!(report.get("sequents").is_none(), "{report}");
        } else {
            assert!(report["error"].is_null());
            assert_eq!(report["sequents"][0]["package"], "math");
            assert_eq!(report["sequents"][0]["method"], "solver_trusted_batsat");
        }
    }
    assert!(lines.next().is_none());
    assert!(child.wait().unwrap().success());
    assert_eq!(fs::read(root.join("Cargo.lock")).unwrap(), lock);
}

#[test]
fn cargo_builds_public_set_transfers() {
    use std::process::Command;
    let fixture = SourcePathFixture::new();
    let root = fixture.root();
    fs::create_dir(root.join("scratch")).unwrap();
    fixture.write(
        "Cargo.toml",
        r#"[package]
name = "linked"
version = "0.1.0"
edition = "2024"
[package.metadata.mizar]
edition = "2026"
"#,
    );
    fixture.write(
        "src/lib.rs",
        r#"include!(concat!(env!("OUT_DIR"), "/generated.rs"));"#,
    );
    fixture.write("build.rs", r#"fn main() {
        println!("cargo::rerun-if-env-changed=MIZAR_GENERATED_RS");
        println!("cargo::rerun-if-changed=action");
        let rust = std::env::var("MIZAR_GENERATED_RS").unwrap();
        std::fs::write(std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("generated.rs"), &rust).unwrap();
        std::fs::write("ran", rust).unwrap();
        if std::fs::read_to_string("action").unwrap() == "edit" {
            std::fs::write("src/helper.miz", ":: changed").unwrap();
        }
    }"#);
    fixture.write("action", "");
    let helper = "definition let x be set; algorithm carry(x) -> set do return x; end; end;";
    let client = "import .helper; definition let a be set; algorithm relay(a) -> set
        do const t := carry(a); const u := t; return carry(carry(u)); end; end;";
    let ran = root.join("ran");
    let build = ["mizar", "build", "--locked", "--offline"];
    fixture.write("src/helper.miz", helper);
    fixture.write("src/client.miz", client);
    fixture.cargo(&["generate-lockfile", "--offline"], 0, "");
    fixture.cargo(&["mizar", "check", "--locked", "--offline"], 0, "");
    assert!(!ran.exists());
    fixture.cargo(&build, 0, "");
    let rust = fs::read_to_string(&ran).unwrap();
    assert_eq!(
        rust.matches("super::r#helper::__transfer_carry(value)")
            .count(),
        3
    );
    assert_eq!(rust.matches("::sync::Arc::clone(").count(), 2);
    assert!(!rust.contains(".clone("));
    fixture.write(
        "probe.rs",
        r#"use linked::{Set, client, helper};
        use std::sync::Arc;
        fn set<const N: usize>(xs: [Set; N]) -> Set { Set(Arc::new(xs.into())) }
        fn tree() -> Set { set([set([]),set([set([])])]) }
        fn main() {
            for transfer in [helper::carry as fn(&Set) -> Set, client::relay] {
                let input = tree();
                let result = transfer(&input);
                assert_eq!(input, tree());
                assert!(Arc::ptr_eq(&input.0, &result.0));
                drop(input);
                assert_eq!(result, tree());
                assert_eq!(transfer(&set([])),set([]));
            }
        }"#,
    );
    assert!(
        Command::new("rustc")
            .current_dir(root)
            .args([
                "--edition=2024",
                "--extern",
                "linked=target/x86_64-unknown-linux-gnu/debug/liblinked.rlib",
                "probe.rs",
                "-o",
                "probe"
            ])
            .status()
            .unwrap()
            .success()
    );
    assert!(Command::new(root.join("probe")).status().unwrap().success());
    fs::remove_file(&ran).unwrap();
    fixture.cargo(&build, 0, "");
    assert!(!ran.exists());
    let invalid = "unsupported linked verification";
    for (child, caller, reason) in [
        (
            helper.replace("algorithm", "private algorithm"),
            client.into(),
            "name.private: carry",
        ),
        (
            helper.into(),
            client.replace("carry(a)", "lost(a)"),
            "name.unresolved: lost",
        ),
        (
            helper.into(),
            client.replace("carry(a)", "carry(a,a)"),
            "checker.arity",
        ),
        (
            helper.replace("-> set", "-> object"),
            client.into(),
            "client: checker.operand-type",
        ),
        (
            helper.replace("return x", "return lost"),
            client.into(),
            "name.unresolved: lost",
        ),
        (
            helper.replace("do return", "ensures result <> x do return"),
            client.into(),
            invalid,
        ),
        (
            format!("{helper} open lemma More: for x being set holds x = x;"),
            client.into(),
            "algorithms.unsupported_source_types",
        ),
        (helper.into(), client.replace("const t", "var t"), invalid),
        (
            helper.into(),
            client.replace("carry(u)", "carry(a)"),
            invalid,
        ),
        (
            helper.replace("return x;", "if x in x do return x; end; return x;"),
            client.into(),
            invalid,
        ),
        (
            "definition let x be set; func CarryDef: carry(x) -> set equals x; end;".into(),
            client.into(),
            "algorithms.unsupported_source_types",
        ),
    ] {
        fixture.write("src/helper.miz", &child);
        fixture.write("src/client.miz", &caller);
        fixture.cargo(&build, 1, reason);
        assert!(!ran.exists());
    }
    fixture.write("src/helper.miz", helper);
    fixture.write("src/client.miz", client);
    fixture.write("action", "edit");
    fixture.cargo(&build, 1, "stale staging inputs");
    assert_eq!(fs::read_to_string(ran).unwrap(), rust);
}

#[test]
fn cargo_builds_forwarded_structure_projections() {
    let fixture = linked_library();
    let root = fixture.root();
    let record = "definition struct Leaf where field tag -> set; field payload -> set; end; end;
        definition let x be Leaf; algorithm project(x) -> set do return x.payload; end; end;";
    let facade = "import .records as R; export R;";
    let client = "import .facade as F; definition let a be Leaf;
        algorithm relay(a) -> set do return F.project(a); end; end;";
    fixture.write("src/records.miz", record);
    fixture.write("src/facade.miz", facade);
    fixture.write("src/client.miz", client);
    let build = ["mizar", "build", "--locked", "--offline"];
    fixture.cargo(&["generate-lockfile", "--offline"], 0, "");
    fixture.cargo(&["mizar", "check", "--locked", "--offline"], 0, "");
    assert!(!root.join("built").exists());
    fixture.cargo(&build, 0, "");
    fixture.write(
        "probe.rs",
        r#"use linked::{Set, client, records};
fn main() {
    let zero = || Set(Default::default());
    let one = || Set(std::sync::Arc::new([zero()].into()));
    let record = records::Input(zero(), one());
    let value = client::relay(&record);
    assert_eq!(value, records::project(&record));
    assert_eq!(record.0, zero());
    assert!(std::sync::Arc::ptr_eq(&record.1.0, &value.0));
    drop(record);
    assert_eq!(value, one());
}"#,
    );
    run_linked_probe(root);
    fs::remove_file(root.join("built")).unwrap();
    let invalid = "algorithms.unsupported_source_types";
    for (source, bridge, caller, error) in [
        (
            record.replace("x.payload", "x.lost"),
            facade.into(),
            client.into(),
            invalid,
        ),
        (
            record.replace("tag -> set", "tag -> object"),
            facade.into(),
            client.into(),
            invalid,
        ),
        (
            record.replace("do return", "ensures result <> x.payload do return"),
            facade.into(),
            client.into(),
            invalid,
        ),
        (
            record.into(),
            format!("{facade} theorem Bad: for x being set holds x <> x;"),
            client.into(),
            invalid,
        ),
        (
            record.into(),
            facade.into(),
            client.replace("a be Leaf", "a be set"),
            "checker.operand-type",
        ),
        (
            record.into(),
            facade.into(),
            client.replace("do return", "ensures result = a.tag do return"),
            invalid,
        ),
        (
            record.into(),
            facade.into(),
            client.replace("F.project(a)", "a"),
            invalid,
        ),
        (
            record.into(),
            facade.replace("export R;", ""),
            client.into(),
            "name.unresolved: F.project",
        ),
    ] {
        fixture.write("src/records.miz", &source);
        fixture.write("src/facade.miz", &bridge);
        fixture.write("src/client.miz", &caller);
        fixture.cargo(&build, 1, error);
        assert!(!root.join("built").exists());
    }
    fixture.write(
        "src/records.miz",
        "definition let x be set; algorithm project(x) -> set do return x; end; end;",
    );
    fixture.write("src/facade.miz", facade);
    fixture.write("src/client.miz", &client.replace("a be Leaf", "a be set"));
    fixture.cargo(&build, 0, "");
    assert!(root.join("built").exists());
}

fn linked_library() -> SourcePathFixture {
    let fixture = SourcePathFixture::new();
    let root = fixture.root();
    fs::create_dir(root.join("scratch")).unwrap();
    fixture.write(
        "Cargo.toml",
        r#"[package]
name = "linked"
version = "0.1.0"
edition = "2024"
[package.metadata.mizar]
edition = "2026"
"#,
    );
    fixture.write(
        "src/lib.rs",
        r#"include!(concat!(env!("OUT_DIR"), "/generated.rs"));"#,
    );
    fixture.write("build.rs", r#"fn main() {
        println!("cargo::rerun-if-env-changed=MIZAR_GENERATED_RS");
        let code = std::env::var("MIZAR_GENERATED_RS").unwrap();
        std::fs::write(std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("generated.rs"), code).unwrap();
        std::fs::write("built", "").unwrap();
    }"#);
    fixture
}

#[test]
fn cargo_checks_unused_mathematics_without_granting_execution() {
    let f = linked_library();
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    let build = ["mizar", "build", "--locked", "--offline"];
    let zero = "definition func Zero: void -> set equals {}; end;";
    let client = "import .producer; definition let a be set; algorithm keep(a) -> set do return a; end; end;";
    f.write("src/producer.miz", zero);
    f.write("src/client.miz", client);
    f.cargo(&["mizar", "check", "--locked", "--offline"], 0, "");
    f.write("src/client.miz", &client.replace("return a", "return void"));
    f.cargo(&build, 1, "client: algorithms.unsupported_source_types");
    f.write("src/client.miz", client);
    f.write(
        "src/producer.miz",
        &format!("{zero} theorem Bad: for x being set holds x in void by Zero;"),
    );
    f.cargo(&build, 1, "producer: kernel.theorem.unproved");
    assert!(!f.root().join("built").exists());
    f.write(
        "src/producer.miz",
        &format!("{zero} theorem Empty: for x being set holds not x in void by Zero;"),
    );
    f.cargo(&build, 0, "");
    assert!(f.root().join("built").exists());
}

#[test]
fn cargo_checks_copy_loops_and_grouped_parameters_across_public_calls() {
    let f = linked_library();
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    let build = ["mizar", "build", "--locked", "--offline"];
    let producer = "definition func Zero: void -> set equals {}; end;
        theorem Empty: for x being set holds not x in void by Zero;
        definition let a, b be set; algorithm second(a,b) -> set ensures result = b
            do var r := a; while r <> b do r := b; end; return r; end; end;
        definition let p, q be set; algorithm first(p,q) -> set ensures result = p
            do return second(q,p); end; end;";
    let caller = "import .facade as F;
        definition let u be set; let v be set; algorithm reverse(u,v) -> set
            ensures result = v do return F.first(v,u); end; end;
        definition let x, y be set; algorithm repeat_arg(x,y) -> set
            ensures result = x do return F.first(x,x); end; end;";
    f.write("src/producer.miz", producer);
    f.write("src/facade.miz", "import .producer as P; export P;");
    f.write("src/client.miz", caller);
    f.cargo(&["mizar", "verify", "--locked", "--offline"], 0, "");
    let invalid = "unsupported linked verification";
    for (body, call, error) in [
        (
            producer.replace("not x", "x"),
            caller.into(),
            "producer: kernel.theorem.unproved",
        ),
        (
            producer.replace("result = b", "result = a"),
            caller.into(),
            invalid,
        ),
        (
            producer.replace(
                "var r := a; while r <> b do r := b; end; return r;",
                "var a := a; while a <> b do a := b; end; return a;",
            ),
            caller.into(),
            "algorithms.unsupported_source_types",
        ),
        (producer.replace("r := b", "r := a"), caller.into(), invalid),
        (producer.replace("r <> b", "r <> a"), caller.into(), invalid),
        (
            producer.replace("do r :=", "do invariant r = b; r :="),
            caller.into(),
            "algorithms.unsupported_source_types",
        ),
        (
            producer.replace("ensures result = b", "requires a = b ensures result = b"),
            caller.into(),
            invalid,
        ),
        (
            producer.replace("second(q,p)", "second(p,q)"),
            caller.into(),
            invalid,
        ),
        (
            producer.into(),
            caller.replace("F.first(v,u)", "F.first(u,v)"),
            invalid,
        ),
        (
            producer.into(),
            caller.replace("F.first(v,u)", "F.first(v)"),
            "checker.arity",
        ),
        (
            producer.into(),
            caller.replace("reverse(u,v)", "reverse(v,u)"),
            "algorithms.unsupported_source_types",
        ),
    ] {
        f.write("src/producer.miz", &body);
        f.write("src/client.miz", &call);
        f.cargo(&build, 1, error);
        assert!(!f.root().join("built").exists());
    }
    f.write("src/producer.miz", producer);
    f.write("src/client.miz", caller);
    f.cargo(&build, 0, "");
    f.write(
        "probe.rs",
        r#"use linked::{Set, producer, client};
fn main() {
    let zero = Set(Default::default());
    let one = Set(std::sync::Arc::new([zero.clone()].into()));
    for (a,b) in [(&zero,&one),(&one,&zero),(&one,&one)] {
        assert_eq!(&producer::second(a,b), b);
        assert_eq!(&producer::first(a,b), a);
        assert_eq!(&client::reverse(a,b), b);
        assert_eq!(&client::repeat_arg(a,b), a);
    }
}"#,
    );
    run_linked_probe(f.root());
}

fn run_linked_probe(root: &Path) {
    use std::process::Command;
    assert!(
        Command::new("rustc")
            .current_dir(root)
            .args([
                "--edition=2024",
                "--extern",
                "linked=target/x86_64-unknown-linux-gnu/debug/liblinked.rlib",
                "probe.rs",
                "-o",
                "probe"
            ])
            .status()
            .unwrap()
            .success()
    );
    assert!(Command::new(root.join("probe")).status().unwrap().success());
}

#[test]
fn cargo_preserves_structure_results_through_public_imports() {
    let f = linked_library();
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    let producer = "definition struct Leaf where field tag -> set; field payload -> set; end; end;
        definition let x be Leaf; algorithm my_id(x) -> Leaf do return x; end; end;";
    let client = "import .facade as F; definition let a be Leaf;
        algorithm relay(a) -> Leaf do return F.my_id(a); end; end;";
    f.write("src/records.miz", producer);
    f.write("src/facade.miz", "import .records as R; export R;");
    let build = ["mizar", "build", "--locked", "--offline"];
    for body in [
        client.replace("-> Leaf", "-> set"),
        client.replace("F.my_id(a)", "a.payload"),
        client
            .replace(
                "definition let",
                "definition struct Other where field tag -> set; end; end; definition let",
            )
            .replace("-> Leaf", "-> Other"),
    ] {
        f.write("src/client.miz", &body);
        f.cargo(&build, 1, "algorithms.unsupported_source_types");
        assert!(!f.root().join("built").exists());
    }
    f.write("src/client.miz", client);
    f.cargo(&build, 0, "");
    f.write(
        "probe.rs",
        r#"use linked::{Set, client, records};
fn main() {
    let zero = Set(Default::default());
    let one = Set(std::sync::Arc::new([zero.clone()].into()));
    let leaf = records::Input(zero.clone(),one.clone());
    let result: records::Input = client::relay(&leaf);
    drop(leaf);
    assert_eq!(result.0,zero);
    assert!(std::sync::Arc::ptr_eq(&result.1.0,&one.0));
}"#,
    );
    run_linked_probe(f.root());
}

#[test]
fn cargo_validates_independent_library_roots_and_actual_dependency_imports() {
    let library = SourcePathFixture::new();
    let manifest = "[package]\nname='algebra'\nversion='0.1.0'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n";
    library.write(
        "Cargo.toml",
        "[workspace]\nmembers=['foundation']\nresolver='3'\n",
    );
    library.write("foundation/Cargo.toml", manifest);
    library.write("foundation/src/lib.rs", "");
    library.write(
        "foundation/build.rs",
        "compile_error!(\"unexpected native build\");",
    );
    let first = "definition func Zero: void -> set equals {}; end;";
    let other = "definition let a be set; func Unit: unit_set(a) -> set equals {a}; end;";
    library.write("foundation/src/empty.miz", first);
    library.write("foundation/src/other.miz", other);
    let build = ["mizar", "build", "--locked", "--offline"];
    library.cargo(&["generate-lockfile", "--offline"], 0, "");
    library.cargo(&build, 0, "");
    let f = SourcePathFixture::new();
    f.write(
        "Cargo.toml",
        &format!(
            "{}[dependencies]\nalgebra = {{ path = {:?} }}\n",
            manifest.replace("algebra", "client"),
            library.root().join("foundation")
        ),
    );
    f.write("src/lib.rs", "");
    f.write("build.rs", "compile_error!(\"unexpected native build\");");
    f.write(
        "src/client.miz",
        "import algebra.empty; theorem Empty: for x being set holds not x in void by Zero;",
    );
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    f.cargo(&build, 0, "");
    let bad = "definition func Wrong: no_value -> set means it <> it; end;";
    library.write("foundation/src/other.miz", bad);
    library.cargo(&build, 1, "other: kernel.definition.existence");
    // The client only imports the first module. Its proof cannot depend on a
    // previously checked interface once the original changes.
    f.cargo(&build, 0, "");
    library.write("foundation/src/empty.miz", &format!("{first} {bad}"));
    f.cargo(&build, 1, "empty: kernel.definition.existence");
    library.write(
        "foundation/src/empty.miz",
        &first.replace("equals {}", "equals {{}}"),
    );
    f.cargo(&build, 1, "client: kernel.theorem.unproved");
}

#[test]
fn cargo_check_identifies_failing_dependency_behind_same_named_reexports() {
    let f = SourcePathFixture::new();
    f.write(
        "Cargo.toml",
        "[workspace]\nexclude=['legacy','next']\n\
         [package]\nname='lattice'\nversion='3.0.0'\nedition='2024'\n\
         [package.metadata.mizar]\nedition='2026'\n\
         [dependencies]\nolder={package='lattice',path='legacy'}\n\
         newer={package='lattice',path='next'}\n",
    );
    f.write("src/lib.rs", "");
    f.write("src/compat.miz", "import older.laws as A; export A;");
    f.write("src/laws.miz", "import newer.laws as B; export B;");
    for (dir, version, body) in [
        ("legacy", "1.0.0", "equals {}"),
        ("next", "2.0.0", "means it <> it"),
    ] {
        f.write(
            &format!("{dir}/Cargo.toml"),
            &format!(
                "[package]\nname='lattice'\nversion='{version}'\nedition='2024'\n\
                 [package.metadata.mizar]\nedition='2026'\n"
            ),
        );
        f.write(&format!("{dir}/src/lib.rs"), "");
        f.write(
            &format!("{dir}/src/laws.miz"),
            &format!("definition func Bottom: bottom_set -> set {body}; end;"),
        );
    }
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_cargo-mizar"))
        .current_dir(f.root())
        .args([
            "mizar",
            "check",
            "--package",
            "lattice",
            "--locked",
            "--offline",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty());
    assert_eq!(
        String::from_utf8(out.stderr).unwrap(),
        "cargo mizar: lattice: dependency lattice@2.0.0 laws (selected lattice@3.0.0): kernel.definition.existence\n"
    );
}

#[test]
fn cargo_check_distinguishes_vendored_dependency_at_same_name_and_version() {
    let f = SourcePathFixture::new();
    f.write(
        ".cargo/config.toml",
        "[registries.fixture]\nindex='https://fixture.invalid/index'\n\
         [source.fixture]\nregistry='https://fixture.invalid/index'\nreplace-with='vendored'\n\
         [source.vendored]\ndirectory='vendor'\n",
    );
    let manifest = "[package]\nname='series'\nversion='1.0.0'\nedition='2024'\n\
                    [package.metadata.mizar]\nedition='2026'\n";
    f.write(
        "Cargo.toml",
        &format!(
            "{manifest}[workspace]\n[dependencies]\n\
             upstream={{package='series',version='=1.0.0',registry='fixture'}}\n"
        ),
    );
    f.write("src/lib.rs", "");
    f.write(
        "src/sums.miz",
        "import upstream.sums; definition func Zero: blank -> set equals {}; end;",
    );
    f.write("vendor/series-1.0.0/Cargo.toml", manifest);
    f.write("vendor/series-1.0.0/src/lib.rs", "");
    f.write(
        "vendor/series-1.0.0/.cargo-checksum.json",
        r#"{"files":{},"package":null}"#,
    );
    f.write(
        "vendor/series-1.0.0/src/sums.miz",
        "definition func Wrong: no_value -> set means it <> it; end;",
    );
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_cargo-mizar"))
        .current_dir(f.root())
        .args([
            "mizar",
            "check",
            "--package",
            "series",
            "--locked",
            "--offline",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty());
    assert_eq!(
        String::from_utf8(out.stderr).unwrap(),
        "cargo mizar: series src/sums.miz: dependency series@1.0.0 sums (from \"vendor/series-1.0.0\", selected series@1.0.0): kernel.definition.existence\n"
    );
}

#[test]
fn cargo_checks_every_body_and_policy_before_standalone_transfer() {
    let f = linked_library();
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    let build = ["mizar", "build", "--locked", "--offline"];
    let set = "definition let x be set; algorithm keep(x) -> set ensures result = x do return x; end; end;";
    let next = "definition let y be set; algorithm again(y) -> set do return keep(y); end; end;";
    f.write("src/only.miz", &format!("{next} {set}"));
    f.cargo(&build, 1, "name.unresolved: keep");
    f.write(
        "src/only.miz",
        &format!(
            "{set} {}",
            next.replace("do return", "ensures result <> y do return")
        ),
    );
    f.cargo(&build, 1, "unsupported linked verification");
    f.write("src/only.miz", &format!("{set} {next}"));
    let manifest = fs::read_to_string(f.root().join("Cargo.toml")).unwrap();
    f.write("Cargo.toml", &format!("{manifest}proof_evidence = true\n"));
    f.cargo(&build, 1, "unsupported definition policy");
    assert!(!f.root().join("built").exists());
    f.write("Cargo.toml", &manifest);
    let mixed = format!(
        "definition func Zero: void -> set equals {{}}; end;
         theorem Empty: for x being set holds not x in void by Zero; {set} {next}"
    );
    f.write("src/only.miz", &mixed.replace("not x", "x"));
    f.cargo(&build, 1, "only: kernel.theorem.unproved");
    assert!(!f.root().join("built").exists());
    f.write("src/only.miz", &mixed);
    f.cargo(&build, 0, "");
    assert!(f.root().join("built").exists());

    let f = linked_library();
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    f.write("src/only.miz", &format!("{set} {next}"));
    f.cargo(&build, 0, "");
    assert!(f.root().join("built").exists());
}

#[test]
fn cargo_checks_set_assertions_before_emitting_transfers() {
    let f = linked_library();
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    let keep =
        "definition let x be set; algorithm keep(x) -> set do assert x = x; return x; end; end;";
    let build = ["mizar", "build", "--locked", "--offline"];
    let check = ["mizar", "check", "--locked", "--offline"];
    let verify = ["mizar", "verify", "--locked", "--offline"];
    f.write("src/only.miz", &keep.replace("assert x = x;", ""));
    f.cargo(&check, 0, "");
    f.write("src/only.miz", keep);
    f.cargo(&verify, 0, "");
    f.write("src/only.miz", &keep.replace(" = ", " <> "));
    for cmd in [&check, &verify, &build] {
        f.cargo(cmd, 1, "only: kernel.assertion.unproved");
    }
    f.write(
        "src/only.miz",
        &keep.replace("assert", "if x = x do return x; end; assert"),
    );
    f.cargo(&check, 1, "unsupported");
    assert!(!f.root().join("built").exists());
    f.write("src/only.miz", keep);
    f.cargo(&build, 0, "");
    assert!(f.root().join("built").exists());
}

#[test]
fn cargo_rejects_complete_assertion_dependencies_before_native_build() {
    let f = linked_library();
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    let producer = "definition let x,y be set; pred Match: same(x,y) means x = y; end;
        definition let x be set; algorithm identity(x) -> set do assert x = x; return x; end; end;";
    f.write(
        "src/laws.miz",
        "import .data; theorem Guarded: for x,y being set st x = y holds (same x,y) by Match;",
    );
    let caller = "import .data, .laws;
        definition let a be set; algorithm decide(a) -> set do return a; end; end;";
    for (steps, reason) in [
        (
            "assert x = x; assert x <> x;",
            "data: kernel.assertion.unproved",
        ),
        (
            "assert x = x; if x = x do assert x <> x; end;",
            "data: algorithms.unsupported_source_types",
        ),
        (
            "const t := x; t := x; assert t = x;",
            "data: algorithms.unsupported_source_types",
        ),
        (
            "assert x = x;",
            "client: algorithms.unsupported_source_types",
        ),
    ] {
        f.write("src/data.miz", &producer.replace("assert x = x;", steps));
        for law in ["Match", "Guarded"] {
            let claim =
                format!("assert for u,v being set st u = v holds (same u,v) by {law}; return");
            f.write("src/client.miz", &caller.replace("return", &claim));
            for command in ["check", "verify", "build"] {
                f.cargo(&["mizar", command, "--locked", "--offline"], 1, reason);
                assert!(!f.root().join("built").exists());
            }
        }
    }
    f.write(
        "src/data.miz",
        &producer.replace("return", "assert x = x; return"),
    );
    f.write("src/client.miz", caller);
    f.cargo(&["mizar", "build", "--locked", "--offline"], 0, "");
    assert!(f.root().join("built").exists());
}

#[test]
fn cargo_replays_forwarded_assertion_proofs_and_checks_the_actual_return() {
    let f = linked_library();
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    let build = ["mizar", "build", "--locked", "--offline"];
    let data = "definition func Zero: blank -> set equals {}; end;";
    f.write("src/data.miz", data);
    f.write(
        "src/laws.miz",
        "import .data; theorem Empty: for x being set holds not x in blank by Zero;",
    );
    f.write("src/face.miz", "import .laws; export laws;");
    let keep = "import .data, .face; definition let a,b be set;
        algorithm keep(a,b) -> set ensures result = a do
        assert not b in blank by Empty; return a; end; end;";
    f.write("src/entry.miz", keep);
    f.cargo(&["mizar", "verify", "--locked", "--offline"], 0, "");
    f.write("src/data.miz", &data.replace("{}", "{{}}"));
    f.cargo(&build, 1, "laws: kernel.theorem.unproved");
    f.write("src/data.miz", data);
    f.write("src/entry.miz", &keep.replace(" by Empty", ""));
    f.cargo(&build, 1, "entry: kernel.assertion.unproved");
    f.write("src/entry.miz", &keep.replace("return a", "return b"));
    f.cargo(&build, 1, "unsupported linked verification");
    assert!(!f.root().join("built").exists());
    f.write("src/entry.miz", keep);
    f.cargo(&build, 0, "");
    assert!(f.root().join("built").exists());
}

#[test]
fn cargo_checks_invariants_at_each_copy_boundary() {
    let f = linked_library();
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    let build = ["mizar", "build", "--locked", "--offline"];
    let producer = "theorem Refl: for t being set holds t = t;
        definition let a,b,c be set;
        algorithm route(a,b,c) -> set ensures result = c do
          var x := a; var y := a; const saved := c;
          while b <> x do
            invariant x = y;
            invariant saved = c & y = x;
            x := b; y := x;
          end;
          var z := y;
          while z <> saved do
            invariant x = b & y = b;
            z := saved;
          end;
          y := z;
          return y;
        end; end;
        definition let p,q be set; algorithm shift(p,q) -> set ensures result = q do
          var u := p; var v := p;
          while u <> q do invariant u = u; u := v; v := q; end;
          return u;
        end; end;
        definition let s be set; algorithm fixed(s) -> set ensures result = s do
          var t := s; while t <> s do invariant t = s; t := s; end; return t;
        end; end;";
    let caller = "import .producer;
        definition let p,q,r be set; algorithm forward(p,q,r) -> set
          ensures result = p do return route(q,r,p); end; end;
        definition let a be set; algorithm relay(a) -> set do return fixed(a); end; end;";
    f.write("src/producer.miz", producer);
    f.write("src/client.miz", caller);
    f.cargo(&["mizar", "verify", "--locked", "--offline"], 0, "");
    let invalid = "unsupported linked verification";
    for (source, reason) in [
        (producer.replace("var y := a", "var y := c"), "phase: Entry"),
        (
            producer.replace("y := x;", "y := a;"),
            "phase: Preservation",
        ),
        (
            producer.replace("x := b; y := x;", "y := x; x := b;"),
            "phase: Preservation",
        ),
        (producer.replace("y = x;", "y = a;"), "phase: Preservation"),
        (producer.replace("z := saved;", "z := y;"), "Termination"),
        (
            producer.replace("y := z;", "y := x;"),
            "AlgorithmPostcondition",
        ),
        (
            producer.replace("u := v; v := q;", "u := v; v := u;"),
            "Termination",
        ),
        (
            producer.replace("invariant x = y;", "invariant x = y by Refl;"),
            "algorithms.unsupported_source_types",
        ),
        (producer.replace("x = y;", "x in y;"), invalid),
        (
            producer.replace("saved = c & y = x", "saved = c or y = x"),
            invalid,
        ),
        (
            producer.replace("y := x;", "saved := x;"),
            "algorithms.unsupported_source_types",
        ),
        (
            producer.replace("invariant x = y;", "decreasing x;"),
            "algorithms.unsupported_source_types",
        ),
        (
            producer.replace("x := b; y := x;", "return c;"),
            "algorithms.unsupported_source_types",
        ),
        (
            producer.replace(
                "var z := y;",
                "if y = c do x := a; y := b; end; var z := y;",
            ),
            "algorithms.unsupported_source_types",
        ),
        // Only the body sets y to c. At the zero-trip exit x=b does not imply y=c.
        (
            producer
                .replace("invariant x = y;", "")
                .replace(" & y = x", "")
                .replace("y := x;", "y := c;")
                .replace("invariant x = b & y = b;", "")
                .replace("y := z;", ""),
            "AlgorithmPostcondition",
        ),
    ] {
        f.write("src/producer.miz", &source);
        f.cargo(&build, 1, reason);
        assert!(!f.root().join("built").exists());
    }
    f.write("src/producer.miz", producer);
    f.write(
        "src/client.miz",
        &caller.replace("route(q,r,p)", "route(p,r,q)"),
    );
    f.cargo(&build, 1, invalid);
    assert!(!f.root().join("built").exists());
    f.write("src/client.miz", caller);
    f.cargo(&build, 0, "");
    f.write(
        "probe.rs",
        r#"use linked::{Set, producer, client};
fn main() {
    let zero = Set(Default::default());
    let one = Set(std::sync::Arc::new([zero.clone()].into()));
    for a in [&zero, &one] {
        for b in [&zero, &one] {
            for c in [&zero, &one] {
                assert_eq!(&producer::route(a,b,c), c);
                assert_eq!(&producer::shift(a,b), b);
                assert_eq!(&client::relay(a), a);
                assert_eq!(&client::forward(a,b,c), a);
            }
        }
    }
}"#,
    );
    run_linked_probe(f.root());
}

#[test]
fn cargo_replays_imported_set_witnesses_before_build() {
    let f = SourcePathFixture::new();
    let manifest = "[package]\nname='base'\nversion='0.1.0'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n";
    f.write(
        "Cargo.toml",
        &format!(
            "{}[dependencies]\nbase={{path='foundation'}}\n",
            manifest.replace("base", "client")
        ),
    );
    f.write("src/lib.rs", "");
    f.write("build.rs", "compile_error!(\"no native implementation\");");
    f.write("foundation/Cargo.toml", manifest);
    f.write("foundation/src/lib.rs", "");
    // Replay the X-REL constructor blocks, including SetUnionDef (absent
    // from Base #5). The later mode and registration surface is separate.
    let relations = include_str!("../../../tests/fixtures/x-rel/foundation/src/relations.miz");
    let relations = relations
        .split_inclusive("end;")
        .filter(|block| {
            [
                "SetUnionDef",
                "UnorderedPairDef",
                "OrderedPairDef",
                "CartesianProductDef",
                "GraphRangeDef",
            ]
            .iter()
            .any(|name| block.contains(&format!("func {name}:")))
        })
        .collect::<String>();
    f.write("foundation/src/relations.miz", &relations);
    let client = "import base.relations;
      definition let A,t be set;
        func InsertDef: insert_one(A,t) -> set equals set_union(A,unordered_pair(t,t));
      end;
      definition let R,m be set;
        func CutDef: cut_graph(R,m) -> set equals
          set_intersection(R,cartesian_product(m,graph_range(R)));
      end;
      theorem Adjoin:
        for A,t being set holds ex B being set st B = insert_one(A,t) &
          (for p being object holds (p in B iff p in A or p = t))
      proof
        let A,t be set;
        take set_union(A, unordered_pair(t,t));
        thus thesis by InsertDef, SetUnionDef, UnorderedPairDef;
      end;
      theorem Intersect:
        for A,n being set holds ex B being set st
          for p being object holds (p in B iff p in A & p in n)
      proof
        let A,n be set;
        take set_intersection(A,n);
        thus thesis by SetIntersectionDef;
      end;
      theorem Restrict:
        for R,m being set holds ex P being set st P = cut_graph(R,m) &
          (for p being object st p in P holds p in R) &
          (for i,x being set holds (ordered_pair(i,x) in P iff
            ordered_pair(i,x) in R & i in m & x in graph_range(R)))
      proof
        let R,m be set;
        take set_intersection(R,cartesian_product(m,graph_range(R)));
        thus thesis by CutDef, SetIntersectionDef, CartesianProductDef, OrderedPairDef, UnorderedPairDef;
      end;";
    f.write("src/ops.miz", client);
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    let build = ["mizar", "build", "--locked", "--offline"];
    f.cargo(&build, 0, "");
    for bad in [
        client.replacen("unordered_pair(t,t)", "unordered_pair(A,t)", 1),
        client.replace("set_intersection(A,n)", "set_intersection(A,A)"),
        client.replace(
            "take set_intersection(R,cartesian_product(m",
            "take set_intersection(R,cartesian_product(R",
        ),
        client.replace("SetUnionDef, UnorderedPairDef", "UnorderedPairDef"),
    ] {
        f.write("src/ops.miz", &bad);
        f.cargo(&build, 1, "ops: kernel.theorem.unproved");
    }
    f.write("src/ops.miz", client);
    f.write(
        "foundation/src/relations.miz",
        &relations.replace("x in A or x in B", "x in A & x in B"),
    );
    f.cargo(&build, 1, "ops: kernel.theorem.unproved");
}

#[test]
fn cargo_distinguishes_supplied_witnesses_from_total_definitions() {
    let f = linked_library();
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    f.write(
        "src/domain.miz",
        "definition let x be set; pred Good: good(x) means x = {}; end;",
    );
    let branches = "import .domain;
        theorem Hit: for x,y being set st good(x) holds ex z being set st
            (good(x) & z = y) or (not good(x) & z = {})
        proof let x,y be set; assume P: good(x); take y; thus thesis by P; end;
        theorem Miss: for x,y being set st not good(x) holds ex z being set st
            (good(x) & z = y) or (not good(x) & z = {})
        proof let x,y be set; assume P: not good(x); take {}; thus thesis by P; end;";
    let head = "definition let x,y be set; func SelectDef: choose(x,y) -> set";
    let build = ["mizar", "build", "--locked", "--offline"];
    f.write(
        "src/client.miz",
        &format!("{branches} {head} equals y if (good(x)) otherwise {{}}; end;"),
    );
    f.cargo(&build, 0, "");
    assert!(!f.root().join("built").exists());
    for (source, error) in [
        (
            branches.replace("take y;", "take x;"),
            "kernel.theorem.unproved",
        ),
        (
            branches.replace("take {};", "take y;"),
            "kernel.theorem.unproved",
        ),
        (
            format!(
                "{branches} {head} means (good(x) & it = y) or (not good(x) & it = {{}}); end;"
            ),
            "kernel.definition.existence",
        ),
    ] {
        f.write("src/client.miz", &source);
        f.cargo(&build, 1, error);
        assert!(!f.root().join("built").exists());
    }
}

#[test]
fn cargo_checks_assertions_and_copy_loop_obligations_before_build() {
    let f = linked_library();
    f.cargo(&["generate-lockfile", "--offline"], 0, "");
    let build = ["mizar", "build", "--locked", "--offline"];
    let copy = "definition let a,b be set; algorithm copy(a,b) -> set ensures result = b do
        var x := a; var y := a; assert x = a;
        while x <> b do invariant x = y; x := b; y := x; end;
        return y; end; end;";
    let zero = copy
        .replace("x <> b", "x <> a")
        .replace("x = y", "x = a")
        .replace("x := b; y := x", "x := a; y := b");
    for (source, reason) in [
        (
            copy.replace("assert x = a", "assert x <> a"),
            "kernel.assertion.unproved",
        ),
        (
            copy.replace("y := x;", "y := x; assert x = y;"),
            "algorithms.unsupported_source_types",
        ),
        (
            copy.replace("return y", "assert y = b; return y"),
            "algorithms.unsupported_source_types",
        ),
        (copy.replace("y := x;", "y := a;"), "phase: Preservation"),
        (
            zero.replace("invariant x = a", "invariant x = b"),
            "phase: Entry",
        ),
        // The guard is false on entry. Only the unexecuted body writes b to y.
        (zero, "AlgorithmPostcondition"),
    ] {
        f.write("src/copies.miz", &source);
        f.cargo(&build, 1, reason);
        assert!(!f.root().join("built").exists());
    }
    f.write("src/copies.miz", copy);
    f.cargo(&build, 0, "");
    f.write(
        "probe.rs",
        r#"use linked::{Set, copies};
fn main() {
    let zero = Set(Default::default());
    let one = Set(std::sync::Arc::new([zero.clone()].into()));
    assert_eq!(copies::copy(&zero, &zero), zero);
    assert_eq!(copies::copy(&zero, &one), one);
}"#,
    );
    run_linked_probe(f.root());
}
