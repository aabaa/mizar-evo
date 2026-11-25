use std::{
    collections::BTreeMap,
    fs,
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Instant,
};

use mizar_artifact::{
    manifest::{ManifestFileReadOptions, read_manifest_file},
    store::{
        PublishedArtifactPath, PublishedArtifactReadOptions, artifact_hash_domain,
        canonical_json_string, read_published_artifact,
    },
    verified_artifact::{
        VerifiedArtifactReadOptions, read_verified_artifact, verified_artifact_json,
    },
};
use mizar_build::{
    module_index::{ModuleId, StaticSourceLayout, WorkspaceSourceFile, WorkspaceSourcePackage},
    planner::{
        DependencySelection, PlanRequest, WorkspacePackage, lockfile_content_hash, parse_lockfile,
        parse_package_manifest, produce_build_plan, workspace_config_content_hash,
    },
    task_graph::{
        EvidenceCandidateId, ModuleDependencyOverlay, VcOrderKey, VcTaskDescriptor,
        VcTaskDescriptorId,
    },
};
use mizar_driver::{
    driver::{CompilerDriver, DriverSubmitInput},
    events::BuildEventKind,
    registry::{StageConfig, assemble_registry},
    request::{
        BatchInvocation, BatchRequest, BuildLaneId, BuildProfile, BuildRequestDraft,
        BuildRequestGeneration, BuildRequestOrigin, BuildTargets, DependencyInputSet,
        SourceInputSet, VerifierConfigInput,
    },
};
use mizar_ir::{
    identity::{OutputKind, PipelinePhase, SnapshotHandleRegistry, WorkUnit},
    publisher::{AllowedWorkUnit, PhaseOutputPublisher},
    storage::IrStorageService,
};
use mizar_session::{
    DiskSourceLoader, Edition, InMemorySessionIdAllocator, ModulePath, PackageId, SnapshotRegistry,
    SourceInput, SourceOriginInput, ToolchainInfo, WorkspaceRoot, normalize_path,
};
use serde_json::{Value, json};

static NEXT_RUN: AtomicU64 = AtomicU64::new(0);

// Each measured invocation includes disk setup, capture, fresh owners, submission,
// validating readback, and cleanup. OS filesystem caches are not flushed.
fn run(modules: usize, rejected: bool) -> Value {
    let started = Instant::now();
    let root = std::env::temp_dir().join(format!(
        "mizar-perf-a06-{}-{}",
        std::process::id(),
        NEXT_RUN.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(root.join("alpha/src")).unwrap();
    fs::create_dir(root.join("alpha/artifacts")).unwrap();
    for index in 0..modules {
        fs::write(
            root.join(format!("alpha/src/m{index}.miz")),
            if rejected {
                "theorem Main: ;"
            } else {
                "theorem Main: for X being set holds X = X proof let X be set; thus X = X; end;"
            },
        )
        .unwrap();
    }
    let workspace = WorkspaceRoot::new(root.to_string_lossy().into_owned());
    let mut input = DriverSubmitInput::new(
        PlanRequest { workspace_root: workspace.clone(), dependency_selection: DependencySelection::Normal, toolchain: ToolchainInfo::new("mizar-perf-a06") },
        vec![WorkspacePackage { member_path: "alpha".into(), manifest: parse_package_manifest("[package]\nname = \"alpha\"\nversion = \"0.1.0\"\n").unwrap() }],
        parse_lockfile("schema_version = 1\n[[package]]\nname = \"alpha\"\nversion = \"0.1.0\"\nsource = { kind = \"workspace\", path = \"alpha\" }\ndependencies = []\n").unwrap(),
        StaticSourceLayout::new(vec![WorkspaceSourcePackage { package_id: PackageId::new("alpha"), files: (0..modules).map(|index| WorkspaceSourceFile::new(format!("src/m{index}.miz"), format!("m{index}.miz"))).collect() }]),
    );
    input.dependency_overlay = ModuleDependencyOverlay::complete(vec![]);
    input.vc_descriptors = (0..modules)
        .map(|index| {
            VcTaskDescriptor::new(
                VcTaskDescriptorId::new(format!("native-perf-m{index}")),
                ModuleId::new(
                    PackageId::new("alpha"),
                    ModulePath::new(format!("m{index}")),
                ),
                VcOrderKey::new("00000000000000000000"),
                vec![],
                vec![EvidenceCandidateId::new("native-reflexivity")],
            )
        })
        .collect();
    let plan = produce_build_plan(
        input.plan_request.clone(),
        input.workspace_packages.clone(),
        input.lockfile.clone(),
    )
    .unwrap();
    let draft = BuildRequestDraft {
        lane: BuildLaneId::new(1),
        origin: BuildRequestOrigin::Batch(BatchRequest {
            invocation: BatchInvocation::default(),
        }),
        generation: BuildRequestGeneration::new(0),
        workspace_root: workspace,
        profile: BuildProfile::new("check"),
        targets: BuildTargets::default(),
        source_inputs: SourceInputSet { versions: vec![] },
        dependency_inputs: DependencyInputSet::new(
            vec![],
            lockfile_content_hash(&plan.lockfile),
            ToolchainInfo::new("mizar-perf-a06"),
        ),
        verifier_config: VerifierConfigInput::new(workspace_config_content_hash(
            &plan.verifier_config,
            &plan.build_config,
        )),
    };
    let ids = InMemorySessionIdAllocator::new();
    let snapshots = SnapshotRegistry::new();
    let package_root = root.join("alpha");
    let session = draft
        .capture_sources(
            &ids,
            &snapshots,
            (0..modules)
                .map(|index| {
                    let relative = format!("src/m{index}.miz");
                    (
                        DiskSourceLoader::new(&package_root),
                        SourceInput {
                            package_id: PackageId::new("alpha"),
                            module_path: ModulePath::new(format!("m{index}")),
                            normalized_path: normalize_path(&package_root, Path::new(&relative))
                                .unwrap(),
                            edition: Edition::new("2025"),
                            origin: SourceOriginInput::Disk {
                                path: relative.into(),
                            },
                        },
                    )
                })
                .collect::<Vec<_>>(),
        )
        .unwrap();
    let owner = Arc::new(PhaseOutputPublisher::new(
        Arc::new(IrStorageService::new()),
        Arc::new(SnapshotHandleRegistry::new()),
    ));
    owner.register_current_snapshot(session.captured().snapshot().id);
    for index in 0..modules {
        for (phase, kind) in [
            ("SourceLoad", "SourceUnit"),
            ("Frontend", "FrontendOutput"),
            ("ModuleResolve", "SourceTheoremModuleCandidates"),
            ("SignatureCollection", "SourceTheoremModuleSummary"),
            ("TypeChecking", "SourceTheoremTypedAst"),
            ("RegistrationResolution", "SourceTheoremRegistrationClosure"),
            ("OverloadResolution", "SourceTheoremMetadata"),
            ("Elaboration", "SourceTheoremCore"),
            ("AlgorithmPreparation", "SourceTheoremPreparation"),
            ("VcGenerate", "SourceTheoremVC"),
            ("VcDischarge", "SourceTheoremDischarge"),
            ("AtpSolve", "SourceTheoremCandidateInputs"),
            ("KernelCheck", "SourceTheoremCandidateCheck"),
            ("KernelCheck", "SourceTheoremCandidateWitnessFile"),
            ("ArtifactCommit", "SourceTheoremArtifactData"),
        ] {
            owner.allow_work_unit(AllowedWorkUnit::new(
                PipelinePhase::new(phase),
                OutputKind::new(kind),
                WorkUnit::new(format!("{:?}:{:?}", "alpha", format!("m{index}"))),
            ));
        }
    }
    let mut driver =
        CompilerDriver::new(assemble_registry(&StageConfig::source_theorem(vec![])).unwrap())
            .with_output_publisher(owner);
    let submission = driver
        .submit_captured(session, &ids, &snapshots, input, Default::default())
        .unwrap();
    let run = submission
        .scheduler_run
        .as_ref()
        .expect("source pipeline runs");
    let graph = submission.task_graph.as_ref().unwrap();
    let mut dispatches = BTreeMap::<String, usize>::new();
    for (id, results) in &run.phase_results {
        let task = graph.tasks.iter().find(|task| &task.id == id).unwrap();
        assert_eq!(results.len(), task.phases.len());
        for phase in &task.phases {
            *dispatches.entry(format!("{phase:?}")).or_default() += 1;
        }
    }
    let events = driver.events(submission.session.id());
    let publication = events.events().iter().find_map(|event| match &event.kind {
        BuildEventKind::SnapshotPublished { snapshot } => Some(snapshot),
        _ => None,
    });
    if rejected {
        assert!(publication.is_none());
        assert!(
            !events
                .events()
                .iter()
                .any(|event| matches!(event.kind, BuildEventKind::ArtifactBoundary { .. }))
        );
        assert_eq!(
            fs::read_dir(package_root.join("artifacts"))
                .unwrap()
                .count(),
            0
        );
        assert!(!package_root.join("proof-witnesses").exists());
        assert!(!dispatches.contains_key("ArtifactCommit"));
        assert!(
            run.phase_results
                .values()
                .flatten()
                .any(|result| !result.diagnostics.is_empty())
        );
        fs::remove_dir_all(root).unwrap();
        return json!({"workload": format!("rejected{modules}"), "modules": modules, "rejected": true, "elapsed_ns": started.elapsed().as_nanos(), "stage_dispatch_counts": dispatches, "manifests": 0, "artifacts": 0, "witness_files": 0, "semantic_digest": "rejected-no-publication"});
    }
    // Builtin reflexivity discharges this obligation; AtpSolve is skipped.
    let expected = [
        "SourceLoad",
        "Frontend",
        "ModuleResolve",
        "SignatureCollection",
        "TypeChecking",
        "RegistrationResolution",
        "OverloadResolution",
        "Elaboration",
        "AlgorithmPreparation",
        "VcGenerate",
        "VcDischarge",
        "KernelCheck",
        "ArtifactCommit",
    ]
    .map(|phase| (phase.to_owned(), modules))
    .into_iter()
    .collect::<BTreeMap<_, _>>();
    assert_eq!(dispatches, expected);
    let publication = publication.expect("genuine immutable publication");
    assert_eq!(publication.artifacts().len(), modules);
    assert_eq!(publication.manifests().len(), modules);
    let mut semantics = vec![];
    let mut witnesses = 0;
    for (manifest, artifact_root) in publication
        .manifests()
        .iter()
        .zip(publication.artifact_roots())
    {
        let read = read_manifest_file(
            artifact_root,
            ManifestFileReadOptions {
                validate_references: true,
                validate_witness_files: true,
                expected_manifest_hash: Some(manifest.artifact_hash),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(&read, manifest);
        for entry in &read.manifest.modules {
            let main = read_published_artifact(
                artifact_root,
                &PublishedArtifactPath::new(&entry.artifact_file).unwrap(),
                PublishedArtifactReadOptions::default(),
            )
            .unwrap();
            let artifact = read_verified_artifact(
                &main.value,
                VerifiedArtifactReadOptions {
                    artifact_path: Some(&entry.artifact_file),
                    expected_module: Some(&entry.module),
                    expected_interface_hash: Some(entry.interface_hash.digest),
                    expected_implementation_hash: Some(entry.implementation_hash.digest),
                },
            )
            .unwrap();
            assert!(
                publication
                    .artifacts()
                    .iter()
                    .any(|original| **original == artifact)
            );
            assert_eq!(artifact.proof_witnesses.len(), 1);
            for witness in &artifact.proof_witnesses {
                let domain = artifact_hash_domain(
                    witness.witness_artifact_hash.schema_family.clone(),
                    witness.witness_artifact_hash.schema_version,
                );
                let witness_read = read_published_artifact(
                    artifact_root,
                    &PublishedArtifactPath::new(&witness.witness_path).unwrap(),
                    PublishedArtifactReadOptions {
                        artifact_hash_domain: Some(&domain),
                        expected_artifact_hash: Some(witness.witness_artifact_hash.digest),
                        ..Default::default()
                    },
                )
                .unwrap();
                assert!(
                    !mizar_proof::witness_store::read_source_theorem_witness_file(
                        &witness_read,
                        witness
                    )
                    .unwrap()
                    .is_empty()
                );
                witnesses += 1;
            }
            let value: Value = serde_json::from_str(&canonical_json_string(
                &verified_artifact_json(&artifact).unwrap(),
            ))
            .unwrap();
            for field in [
                "module",
                "source_hash",
                "exports",
                "expressions",
                "statements",
                "obligations",
                "diagnostics",
            ] {
                assert!(
                    !value
                        .get(field)
                        .expect("semantic projection field exists")
                        .is_null()
                );
            }
            semantics.push(json!({"module": value["module"], "source_hash": value["source_hash"], "exports": value["exports"], "expressions": value["expressions"], "statements": value["statements"], "obligations": value["obligations"], "diagnostics": value["diagnostics"]}));
        }
    }
    assert_eq!(witnesses, modules);
    let digest = blake3::hash(serde_json::to_string(&semantics).unwrap().as_bytes())
        .to_hex()
        .to_string();
    fs::remove_dir_all(root).unwrap();
    json!({"workload": format!("accepted{modules}"), "modules": modules, "rejected": false, "elapsed_ns": started.elapsed().as_nanos(), "stage_dispatch_counts": dispatches, "manifests": publication.manifests().len(), "artifacts": publication.artifacts().len(), "witness_files": witnesses, "semantic_digest": digest})
}

fn main() {
    if std::env::var_os("MIZAR_PERF_A06_PROBE").is_some() {
        let modules = std::env::var("MIZAR_PERF_A06_MODULES")
            .expect("probe module count is required")
            .parse::<usize>()
            .expect("module count is an integer");
        assert!([1, 2, 4].contains(&modules));
        let rejected = std::env::var("MIZAR_PERF_A06_REJECTED").as_deref() == Ok("1");
        assert!(!rejected || modules == 1);
        println!("{}", run(modules, rejected));
        return;
    }
    for (modules, rejected) in [(1, false), (2, false), (4, false), (1, true)] {
        let first = run(modules, rejected);
        let mut repeat = run(modules, rejected);
        repeat["elapsed_ns"] = first["elapsed_ns"].clone();
        assert_eq!(
            first, repeat,
            "fresh states preserve semantic output and dispatch counts"
        );
        println!("{first}");
    }
}
