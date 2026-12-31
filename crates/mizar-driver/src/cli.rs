use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

use mizar_build::{
    cache_seam::CacheSchedulingPlan,
    cancel::CancellationPolicy,
    module_index::{
        DependencyArtifactIndex, StaticSourceLayout, WorkspaceSourceFile, WorkspaceSourcePackage,
    },
    planner::{
        DependencySelection, PlanRequest, WorkspacePackage, parse_lockfile, parse_package_manifest,
    },
    resource::ResourceBudget,
    scheduler::{CacheSchedulingPolicy, CompletionOrder, PriorityHints, SchedulerMode},
    task_graph::{ModuleDependencyOverlay, VcTaskDescriptor},
};
use mizar_session::{
    InMemorySessionIdAllocator, ModulePath, PackageId, SessionIdAllocator, SnapshotRegistry,
    WorkspaceRoot,
};

use crate::{
    driver::{CompilerDriver, DriverSubmitInput},
    request::{
        BatchInvocation, BatchRequest, BuildLaneId, BuildProfile, BuildRequestDraft,
        BuildRequestGeneration, BuildRequestOrigin, BuildTargets, DependencyInputSet,
        SourceInputSet, VerifierConfigInput,
    },
};

mod output;

use output::{
    gap_output, output_from_submission, output_from_submit_error, owner_diagnostics_gap_output,
    usage_output,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliInvocation {
    pub raw_args: Vec<String>,
    pub command: CliCommand,
    pub workspace: String,
    pub manifest_path: Option<String>,
    pub packages: Vec<String>,
    pub profile: CliBuildProfile,
    pub targets: Vec<String>,
    pub jobs: usize,
    pub locked: bool,
    pub incremental: bool,
    pub message_format: CliMessageFormat,
    pub quiet: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliSnapshotInputs {
    pub source_inputs: SourceInputSet,
    pub dependency_inputs: DependencyInputSet,
    pub verifier_config: VerifierConfigInput,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliBatchInput {
    pub package_manifest: String,
    pub lockfile: String,
    pub lockfile_existing: bool,
    pub member_path: String,
    pub source_files: Vec<WorkspaceSourceFile>,
    pub snapshot_inputs: CliSnapshotInputs,
    pub dependency_artifacts: Vec<DependencyArtifactIndex>,
    pub dependency_overlay: ModuleDependencyOverlay,
    pub vc_descriptors: Vec<VcTaskDescriptor>,
    pub completion_order: CompletionOrder,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliOutput {
    pub exit_code: CliExitCode,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliUsageError {
    pub reason: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CliCommand {
    Build,
    Doc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CliBuildProfile {
    Check,
    Release,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CliMessageFormat {
    Human,
    Json,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CliExitCode {
    Success,
    BuildFailed,
    Usage,
    UnavailableOwner,
    Cancelled,
    InternalError,
}

impl CliInvocation {
    pub fn parse<I, S>(args: I) -> Result<Self, CliUsageError>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let args = args.into_iter().map(Into::into).collect::<Vec<_>>();
        let command_index = command_index(&args)?;
        let mut invocation = Self {
            raw_args: args.clone(),
            command: CliCommand::Build,
            workspace: ".".to_owned(),
            manifest_path: None,
            packages: Vec::new(),
            profile: CliBuildProfile::Check,
            targets: Vec::new(),
            jobs: 1,
            locked: false,
            incremental: true,
            message_format: CliMessageFormat::Human,
            quiet: false,
        };

        let mut index = command_index + 1;
        if args[command_index] == "doc" {
            invocation.command = CliCommand::Doc;
        }
        let mut seen = BTreeSet::new();
        while index < args.len() {
            if invocation.command == CliCommand::Doc {
                let flag = args[index].as_str();
                if !matches!(flag, "--offline" | "--locked" | "--workspace") || !seen.insert(flag) {
                    return Err(CliUsageError::new(
                        "expected doc [--workspace PATH] [--locked] [--offline]",
                    ));
                }
                if flag == "--offline" {
                    index += 1;
                    continue;
                }
            }
            match args[index].as_str() {
                "--workspace" => {
                    let value = required_value(&args, index, "--workspace")?;
                    invocation.workspace = value.to_owned();
                    index += 2;
                }
                "--manifest-path" => {
                    let value = required_value(&args, index, "--manifest-path")?;
                    invocation.manifest_path = Some(value.to_owned());
                    index += 2;
                }
                "--package" => {
                    let value = required_value(&args, index, "--package")?;
                    invocation.packages.push(value.to_owned());
                    index += 2;
                }
                "--profile" => {
                    let value = required_value(&args, index, "--profile")?;
                    invocation.profile = CliBuildProfile::parse(value)?;
                    index += 2;
                }
                "--target" => {
                    let value = required_value(&args, index, "--target")?;
                    invocation.targets.push(value.to_owned());
                    index += 2;
                }
                "--jobs" => {
                    let value = required_value(&args, index, "--jobs")?;
                    invocation.jobs = parse_jobs(value)?;
                    index += 2;
                }
                "--locked" => {
                    invocation.locked = true;
                    index += 1;
                }
                "--no-incremental" => {
                    invocation.incremental = false;
                    index += 1;
                }
                "--message-format" => {
                    let value = required_value(&args, index, "--message-format")?;
                    invocation.message_format = CliMessageFormat::parse(value)?;
                    index += 2;
                }
                "--quiet" => {
                    invocation.quiet = true;
                    index += 1;
                }
                value if value.starts_with('-') => {
                    return Err(CliUsageError::new(format!("unknown flag {value}")));
                }
                value => {
                    return Err(CliUsageError::new(format!("unexpected argument {value}")));
                }
            }
        }

        if invocation.workspace.trim().is_empty() {
            return Err(CliUsageError::new("workspace path is empty"));
        }
        Ok(invocation)
    }

    pub fn request_draft(&self, snapshot_inputs: &CliSnapshotInputs) -> BuildRequestDraft {
        BuildRequestDraft {
            lane: BuildLaneId::new(0),
            origin: BuildRequestOrigin::Batch(BatchRequest {
                invocation: BatchInvocation {
                    args: self.raw_args.clone(),
                },
            }),
            generation: BuildRequestGeneration::new(0),
            workspace_root: WorkspaceRoot::new(self.workspace.clone()),
            profile: BuildProfile::new(self.profile.as_str()),
            targets: BuildTargets {
                packages: self.packages.iter().cloned().map(PackageId::new).collect(),
                modules: self.targets.iter().cloned().map(ModulePath::new).collect(),
            },
            source_inputs: snapshot_inputs.source_inputs.clone(),
            dependency_inputs: snapshot_inputs.dependency_inputs.clone(),
            verifier_config: snapshot_inputs.verifier_config,
        }
    }
}

impl CliSnapshotInputs {
    pub fn new(
        source_inputs: SourceInputSet,
        dependency_inputs: DependencyInputSet,
        verifier_config: VerifierConfigInput,
    ) -> Self {
        Self {
            source_inputs,
            dependency_inputs,
            verifier_config,
        }
    }
}

impl CliBatchInput {
    pub fn new(
        package_manifest: impl Into<String>,
        lockfile: impl Into<String>,
        member_path: impl Into<String>,
        source_files: Vec<WorkspaceSourceFile>,
        snapshot_inputs: CliSnapshotInputs,
    ) -> Self {
        Self {
            package_manifest: package_manifest.into(),
            lockfile: lockfile.into(),
            lockfile_existing: true,
            member_path: member_path.into(),
            source_files,
            snapshot_inputs,
            dependency_artifacts: Vec::new(),
            dependency_overlay: ModuleDependencyOverlay::complete(Vec::new()),
            vc_descriptors: Vec::new(),
            completion_order: CompletionOrder::Canonical,
        }
    }
}

impl CliOutput {
    pub fn process_code(&self) -> i32 {
        self.exit_code.process_code()
    }
}

impl CliUsageError {
    fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
        }
    }
}

impl CliBuildProfile {
    fn parse(value: &str) -> Result<Self, CliUsageError> {
        match value {
            "check" => Ok(Self::Check),
            "release" => Ok(Self::Release),
            _ => Err(CliUsageError::new(format!(
                "unsupported profile {value}; expected check or release"
            ))),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Check => "check",
            Self::Release => "release",
        }
    }
}

impl CliMessageFormat {
    fn parse(value: &str) -> Result<Self, CliUsageError> {
        match value {
            "human" => Ok(Self::Human),
            "json" => Ok(Self::Json),
            _ => Err(CliUsageError::new(format!(
                "unsupported message format {value}; expected human or json"
            ))),
        }
    }
}

impl CliExitCode {
    pub const fn process_code(self) -> i32 {
        match self {
            Self::Success => 0,
            Self::BuildFailed => 1,
            Self::Usage => 2,
            Self::UnavailableOwner => 3,
            Self::Cancelled => 4,
            Self::InternalError => 101,
        }
    }
}

pub fn run_batch<I, S>(args: I, input: CliBatchInput) -> CliOutput
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    let ids = InMemorySessionIdAllocator::new();
    let snapshots = SnapshotRegistry::new();
    let mut driver = CompilerDriver::default();
    run_batch_with_driver(args, input, &mut driver, &ids, &snapshots)
}

pub fn run_batch_with_driver<I, S, A>(
    args: I,
    input: CliBatchInput,
    driver: &mut CompilerDriver,
    ids: &A,
    snapshots: &SnapshotRegistry<A>,
) -> CliOutput
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
    A: SessionIdAllocator,
{
    let args = args.into_iter().map(Into::into).collect::<Vec<_>>();
    let usage_format = requested_message_format(&args);
    let invocation = match CliInvocation::parse(args) {
        Ok(invocation) => invocation,
        Err(error) => return usage_output(error, usage_format),
    };
    run_invocation_with_driver(invocation, input, driver, ids, snapshots)
}

pub fn run_invocation_with_driver<A>(
    invocation: CliInvocation,
    input: CliBatchInput,
    driver: &mut CompilerDriver,
    ids: &A,
    snapshots: &SnapshotRegistry<A>,
) -> CliOutput
where
    A: SessionIdAllocator,
{
    if invocation.command == CliCommand::Doc {
        return gap_output(
            &invocation,
            CliExitCode::UnavailableOwner,
            "DocExtractionService",
            "external_dependency_gap",
        );
    }
    let prepared = match prepare_driver_submission(&invocation, input) {
        Ok(prepared) => prepared,
        Err(output) => return output,
    };

    match driver.submit(
        prepared.request,
        ids,
        snapshots,
        prepared.submit_input,
        Default::default(),
    ) {
        Ok(submission) => output_from_submission(&invocation, driver, &submission),
        Err(error) => output_from_submit_error(&invocation, driver, error),
    }
}

struct PreparedCliSubmission {
    request: BuildRequestDraft,
    submit_input: DriverSubmitInput<StaticSourceLayout>,
}

fn prepare_driver_submission(
    invocation: &CliInvocation,
    input: CliBatchInput,
) -> Result<PreparedCliSubmission, CliOutput> {
    if invocation.manifest_path.is_some() {
        return Err(gap_output(
            invocation,
            CliExitCode::UnavailableOwner,
            "manifest_path_resolution",
            "external_dependency_gap",
        ));
    }

    if invocation.locked && !input.lockfile_existing {
        return Err(usage_output(
            CliUsageError::new("locked build requires an existing lockfile"),
            invocation.message_format,
        ));
    }

    let manifest = match parse_package_manifest(&input.package_manifest) {
        Ok(manifest) => manifest,
        Err(diagnostics) => {
            return Err(owner_diagnostics_gap_output(
                invocation,
                CliExitCode::BuildFailed,
                "manifest",
                diagnostics,
            ));
        }
    };

    if let Err(owner) = validate_target_selection(invocation, &manifest.name) {
        return Err(gap_output(
            invocation,
            CliExitCode::UnavailableOwner,
            owner,
            "external_dependency_gap",
        ));
    }
    if !source_layout_matches_snapshot(
        &manifest.package_id(),
        &input.source_files,
        &input.snapshot_inputs.source_inputs,
    ) {
        return Err(gap_output(
            invocation,
            CliExitCode::UnavailableOwner,
            "source_snapshot_inputs",
            "external_dependency_gap",
        ));
    }

    let lockfile = match parse_lockfile(&input.lockfile) {
        Ok(lockfile) => lockfile,
        Err(diagnostics) => {
            return Err(owner_diagnostics_gap_output(
                invocation,
                CliExitCode::BuildFailed,
                "lockfile",
                diagnostics,
            ));
        }
    };

    let package_id = manifest.package_id();
    let layout = StaticSourceLayout::new(vec![WorkspaceSourcePackage {
        package_id,
        files: input.source_files.clone(),
    }]);
    let mut submit_input = DriverSubmitInput::new(
        PlanRequest {
            workspace_root: WorkspaceRoot::new(invocation.workspace.clone()),
            dependency_selection: DependencySelection::Normal,
            toolchain: input.snapshot_inputs.dependency_inputs.toolchain.clone(),
        },
        vec![WorkspacePackage {
            member_path: input.member_path.clone(),
            manifest,
        }],
        lockfile,
        layout,
    );
    submit_input.dependency_artifacts = input.dependency_artifacts.clone();
    submit_input.dependency_overlay = input.dependency_overlay.clone();
    submit_input.vc_descriptors = input.vc_descriptors.clone();
    submit_input.scheduler_mode = SchedulerMode::Batch;
    submit_input.priority_hints = PriorityHints::default();
    submit_input.cache_policy = if invocation.incremental {
        CacheSchedulingPolicy::Unavailable
    } else {
        CacheSchedulingPolicy::Disabled
    };
    submit_input.cache_decisions = CacheSchedulingPlan::empty();
    submit_input.resource_budget = ResourceBudget::default();
    submit_input.cancellation = CancellationPolicy::default();
    submit_input.worker_count = invocation.jobs;
    submit_input.completion_order = input.completion_order;

    let request = invocation.request_draft(&input.snapshot_inputs);
    Ok(PreparedCliSubmission {
        request,
        submit_input,
    })
}

/// Compose the Doc owner at the executable boundary (Doc also consumes Driver
/// publications). This registry is local to source browsing. It cannot satisfy
/// a build's post-commit documentation or extraction request.
pub fn run_source_doc(
    invocation: &CliInvocation,
    render: fn(&str, &[mizar_resolve::imports::ModuleResolver]) -> Result<String, String>,
) -> Result<std::path::PathBuf, Box<dyn std::error::Error>> {
    use crate::registry::{
        PhaseCacheContext, PhaseCacheIntent, PhaseDescriptor, PhaseExecutionContext, PhaseInput,
        PhaseOwner, PhaseRegistryBuilder, PhaseResult, PhaseService, PhaseStatus,
    };
    use mizar_build::task_graph::{PipelinePhase::DocumentationExtract, WorkUnit};
    use mizar_ir::dispatch_input::PhaseDispatchInputBundle;
    use mizar_resolve::{
        imports::{LockedWorkspace, ModuleResolver},
        resolved_ast::ModuleId,
    };
    use mizar_session::{
        DiskSourceLoader, SourceInput, SourceOriginInput, ToolchainInfo, hash_text,
        normalize_source_path,
    };
    use std::{
        fs,
        sync::{Arc, OnceLock},
    };

    struct DocExtractionService {
        input: PhaseInput,
        package: String,
        modules: Vec<ModuleResolver>,
        render: fn(&str, &[ModuleResolver]) -> Result<String, String>,
        page: OnceLock<Result<String, String>>,
    }

    impl PhaseService for DocExtractionService {
        fn phase(&self) -> PhaseDescriptor {
            PhaseDescriptor::new(
                "DocExtractionService",
                PhaseOwner::MizarDoc,
                vec![DocumentationExtract],
                env!("CARGO_PKG_VERSION"),
                "SourceDocumentation",
            )
            .expect("single Doc phase")
        }

        fn cache_key(&self, _: &PhaseInput, _: &PhaseCacheContext) -> PhaseCacheIntent {
            PhaseCacheIntent::Uncacheable {
                reason: "source documentation is request-local".into(),
            }
        }

        fn execute(&self, input: PhaseInput, _: PhaseExecutionContext<'_>) -> PhaseResult {
            let mut result = PhaseResult::complete();
            if input != self.input
                || self
                    .page
                    .get_or_init(|| (self.render)(&self.package, &self.modules))
                    .is_err()
            {
                result.status = PhaseStatus::Blocking;
            }
            result
        }
    }

    if invocation.command != CliCommand::Doc
        || std::env::var_os("OUT_DIR").is_some()
        || std::env::var_os("MIZAR_GENERATED_RS").is_some()
    {
        return Err("expected a doc command outside a build script".into());
    }
    let root = fs::canonicalize(&invocation.workspace)?;
    let workspace = WorkspaceRoot::new(root.to_str().ok_or("non-Unicode workspace")?);
    let locked = LockedWorkspace::read(&workspace, None)?;
    let (key, package, manifest) = locked
        .members()
        .find(|(_, member, _)| member.root == root)
        .ok_or("missing root documentation package")?;
    let mut pending = vec![key];
    let mut reachable = BTreeSet::new();
    while let Some(id) = pending.pop() {
        if reachable.insert(id) {
            let member = &locked.packages()[id];
            if member.files.is_empty()
                || member.edition.as_str() != "2026"
                || !member.root.starts_with(&root)
            {
                return Err("doc requires local 2026 sources under the root".into());
            }
            pending.extend(member.dependencies.values());
        }
    }
    if reachable.len() != locked.packages().len() {
        return Err("unrelated documentation package".into());
    }
    let destination = root.join(package.documentation_directory()?);
    let mut sources = Vec::new();
    for package in locked.packages().values() {
        let root = &package.root;
        for file in &package.files {
            let path = root.join(&file.normalized_path);
            sources.push((
                DiskSourceLoader::new(root),
                SourceInput {
                    package_id: package.package_id.clone(),
                    module_path: ModulePath::new(
                        module_path_from_source_relative(file).ok_or("invalid source path")?,
                    ),
                    normalized_path: normalize_source_path(root, &path)?,
                    edition: package.edition.clone(),
                    origin: SourceOriginInput::Disk { path },
                },
            ));
        }
    }
    let ids = InMemorySessionIdAllocator::new();
    let snapshots = SnapshotRegistry::new();
    let (snapshot, _lease, loaded) = snapshots.load_snapshot(
        ids.next_request_id()?,
        (
            workspace.clone(),
            vec![],
            hash_text(&fs::read_to_string(root.join("Cargo.lock"))?),
            ToolchainInfo::new(env!("CARGO_PKG_VERSION")),
            manifest,
        ),
        sources,
    )?;
    // Snapshot hashes identify loaded text. Bind the exact disk spelling as well,
    // including files outside every importing module's graph.
    let mut originals = BTreeMap::new();
    for (source, input) in &loaded {
        let SourceOriginInput::Disk { path } = &input.origin else {
            return Err("missing documentation disk input".into());
        };
        let raw = fs::read_to_string(path)?;
        let (text, segments) = mizar_session::normalize_source_text(&raw);
        if text != source.text.as_ref()
            || segments.as_ref() != source.loading_map.as_ref().map(|map| &map.segments)
            || originals.insert(path, (source, raw)).is_some()
        {
            return Err("stale documentation inputs".into());
        }
    }
    let mut modules = Vec::new();
    for (source, _) in &loaded {
        if source.package_id != package.package_id {
            continue;
        }
        let entry = ModuleId::new(source.package_id.clone(), source.module_path.clone());
        let graph = ModuleResolver::load_with_frontends(
            &workspace,
            &entry,
            source.source_hash,
            snapshot.id,
            &ids,
            &BTreeMap::new(),
            |_, output, witness| {
                let unit = &output.source;
                let (capture, raw) = originals
                    .get(&unit.file_path)
                    .ok_or("missing documentation input")?;
                if capture.package_id != unit.package_id
                    || capture.module_path != unit.module_path
                    || capture.normalized_path != unit.normalized_path
                    || capture.edition != unit.edition
                    || capture.source_hash != unit.source_hash
                    || raw != witness.original_text()
                {
                    return Err("stale documentation inputs".into());
                }
                Ok(())
            },
        )?;
        graph.references()?;
        if graph.summary().module.package_version.as_deref() != Some(&key.version.to_string()) {
            return Err("documentation version mismatch".into());
        }
        for import in graph.imports().summaries() {
            if import.module.package_id != package.package_id.as_str()
                && import.module.package_version.is_some()
                && !loaded.iter().any(|(leaf, _)| {
                    leaf.package_id.as_str() == import.module.package_id
                        && leaf.module_path.as_str() == import.module.module_path
                        && leaf.source_hash == import.source_hash
                })
            {
                return Err("stale documentation dependency".into());
            }
        }
        modules.push(graph);
    }
    let input = PhaseInput::new(
        WorkUnit::Package {
            package_id: package.package_id.clone(),
        },
        PhaseDispatchInputBundle::without_parent_outputs(
            snapshot.id,
            snapshot.id.fingerprint(),
            modules.iter().map(|g| g.summary().interface_hash).collect(),
        ),
    );
    let service = Arc::new(DocExtractionService {
        input: input.clone(),
        package: key.name.clone(),
        modules,
        render,
        page: OnceLock::new(),
    });
    let mut builder = PhaseRegistryBuilder::new();
    builder.register_arc(service.clone());
    let registry = builder.build()?;
    let result = registry
        .execute_phase(DocumentationExtract, input, None)?
        .result;
    let page = service
        .page
        .get()
        .ok_or("missing source documentation")?
        .as_ref()
        .map_err(String::as_str)?;
    if result.status != PhaseStatus::Complete {
        return Err("documentation failed".into());
    }

    // Stage a complete site next to the destination. Never merge with existing output.
    let stage = root.join(format!(".mizar-doc-{}", std::process::id()));
    fs::create_dir(&stage)?;
    let staged = stage.join("index.html");
    let publish = || -> Result<(), Box<dyn std::error::Error>> {
        fs::write(&staged, page)?;
        let current = LockedWorkspace::read(&workspace, None)?;
        if current.packages() != locked.packages()
            || !current.members().eq(locked.members())
            || destination != root.join(package.documentation_directory()?)
            || service
                .modules
                .iter()
                .any(|g| !g.documentation_current(snapshot.id))
            || originals
                .iter()
                .any(|(path, (_, raw))| fs::read(path).ok().as_deref() != Some(raw.as_bytes()))
        {
            return Err("stale documentation inputs".into());
        }
        if destination.symlink_metadata().is_ok() {
            return Err(format!(
                "documentation destination already exists: {}\nInspect it and move it aside before retrying.",
                destination.display()
            )
            .into());
        }
        fs::rename(&stage, &destination)?;
        Ok(())
    };
    if let Err(error) = publish() {
        let _ = fs::remove_file(staged);
        let _ = fs::remove_dir(stage);
        return Err(error);
    }
    Ok(destination.join("index.html"))
}

fn command_index(args: &[String]) -> Result<usize, CliUsageError> {
    match args {
        [] => Err(CliUsageError::new("missing command")),
        [command, ..] if matches!(command.as_str(), "build" | "doc") => Ok(0),
        [program, command, ..]
            if is_mizar_program(program) && matches!(command.as_str(), "build" | "doc") =>
        {
            Ok(1)
        }
        [program, ..] if is_mizar_program(program) => Err(CliUsageError::new("missing command")),
        [command, ..] => Err(CliUsageError::new(format!(
            "unsupported command {command}; expected build or doc"
        ))),
    }
}

fn requested_message_format(args: &[String]) -> CliMessageFormat {
    args.windows(2)
        .find_map(|window| {
            (window[0] == "--message-format" && window[1] == "json")
                .then_some(CliMessageFormat::Json)
        })
        .unwrap_or(CliMessageFormat::Human)
}

fn is_mizar_program(program: &str) -> bool {
    Path::new(program)
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name == "mizar")
}

fn validate_target_selection<'a>(
    invocation: &CliInvocation,
    manifest_package: &'a str,
) -> Result<(), &'a str> {
    if !invocation.targets.is_empty() {
        return Err("target_resolution");
    }
    match invocation.packages.as_slice() {
        [] => Ok(()),
        [package] if package == manifest_package => Ok(()),
        _ => Err("package_selection"),
    }
}

fn source_layout_matches_snapshot(
    package: &PackageId,
    files: &[WorkspaceSourceFile],
    source_inputs: &SourceInputSet,
) -> bool {
    let layout_paths = files
        .iter()
        .map(|file| file.normalized_path.as_str())
        .collect::<BTreeSet<_>>();
    let snapshot_paths = source_inputs
        .versions
        .iter()
        .filter(|version| version.package_id == *package)
        .map(|version| version.normalized_path.as_str())
        .collect::<BTreeSet<_>>();
    let snapshot_modules_by_path = source_inputs
        .versions
        .iter()
        .filter(|version| version.package_id == *package)
        .map(|version| {
            (
                version.normalized_path.as_str(),
                version.module_path.as_str(),
            )
        })
        .collect::<BTreeMap<_, _>>();
    let snapshot_packages = source_inputs
        .versions
        .iter()
        .map(|version| version.package_id.as_str())
        .collect::<BTreeSet<_>>();

    if layout_paths != snapshot_paths
        || !snapshot_packages
            .iter()
            .all(|snapshot_package| *snapshot_package == package.as_str())
    {
        return false;
    }

    files.iter().all(|file| {
        let Some(layout_module) = module_path_from_source_relative(file) else {
            return true;
        };
        snapshot_modules_by_path
            .get(file.normalized_path.as_str())
            .is_some_and(|snapshot_module| *snapshot_module == layout_module.as_str())
    })
}

pub(crate) fn module_path_from_source_relative(file: &WorkspaceSourceFile) -> Option<String> {
    if file.normalized_path != format!("src/{}", file.source_relative_path) {
        return None;
    }
    let stem = file.source_relative_path.strip_suffix(".miz")?;
    if stem.is_empty() {
        return None;
    }
    Some(stem.split('/').collect::<Vec<_>>().join("."))
}

fn required_value<'a>(
    args: &'a [String],
    index: usize,
    flag: &'static str,
) -> Result<&'a str, CliUsageError> {
    let Some(value) = args.get(index + 1) else {
        return Err(CliUsageError::new(format!("missing value for {flag}")));
    };
    if value.starts_with('-') {
        return Err(CliUsageError::new(format!("missing value for {flag}")));
    }
    Ok(value)
}

fn parse_jobs(value: &str) -> Result<usize, CliUsageError> {
    let jobs = value
        .parse::<usize>()
        .map_err(|_| CliUsageError::new(format!("invalid jobs value {value}")))?;
    if jobs == 0 {
        return Err(CliUsageError::new("jobs must be at least 1"));
    }
    Ok(jobs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mizar_session::{DependencyArtifactRef, Hash, ToolchainInfo};

    #[test]
    fn invocation_controls_are_forwarded_to_driver_submit_input() {
        let invocation = CliInvocation::parse([
            "build",
            "--workspace",
            "workspace",
            "--jobs",
            "4",
            "--no-incremental",
        ])
        .unwrap();
        let prepared = prepare_driver_submission(&invocation, batch_input(9))
            .expect("fixture input prepares driver submission");

        assert_eq!(prepared.submit_input.scheduler_mode, SchedulerMode::Batch);
        assert_eq!(prepared.submit_input.worker_count, 4);
        assert_eq!(
            prepared.submit_input.cache_policy,
            CacheSchedulingPolicy::Disabled
        );
        assert_eq!(
            prepared.request.workspace_root,
            WorkspaceRoot::new("workspace")
        );
        assert_eq!(prepared.request.profile.name, "check");
    }

    #[test]
    fn json_escape_covers_all_control_characters() {
        assert_eq!(
            output::json_escape("a\u{0001}\u{001f}b"),
            "a\\u0001\\u001fb"
        );
    }

    fn batch_input(seed: u8) -> CliBatchInput {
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
            Vec::new(),
            CliSnapshotInputs::new(
                SourceInputSet::default(),
                DependencyInputSet::new(
                    vec![DependencyArtifactRef::new(
                        "kernel/base.vo",
                        hash(seed.wrapping_add(1)),
                    )],
                    hash(seed.wrapping_add(2)),
                    ToolchainInfo::new("mizar-evo-cli-test"),
                ),
                VerifierConfigInput::new(hash(seed.wrapping_add(3))),
            ),
        )
    }

    fn hash(first_byte: u8) -> Hash {
        let mut bytes = [0; Hash::BYTE_LEN];
        bytes[0] = first_byte;
        Hash::from_bytes(bytes)
    }
}
