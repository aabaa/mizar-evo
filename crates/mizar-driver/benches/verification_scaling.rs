use std::{collections::BTreeMap, fs, path::Path, sync::Arc, time::Instant};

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
    scheduler::{CacheSchedulingPolicy, SchedulerEventKind, TaskState},
    task_graph::{
        EvidenceCandidateId, ModuleDependencyEdge, ModuleDependencyKind, ModuleDependencyOverlay,
        VcOrderKey, VcTaskDescriptor, VcTaskDescriptorId, WorkUnit as TaskUnit,
    },
};
use mizar_cache::cache_store::{CACHE_RECORD_MAGIC, CacheStoreRoot};
use mizar_driver::{
    driver::{
        CompilerDriver, DriverSubmissionStatus, DriverSubmitInput, NativeCacheMode,
        NativeCacheOptions, SubmitOptions,
    },
    events::BuildEventKind,
    registry::{PhaseStatus, StageConfig, assemble_registry},
    request::{
        BatchInvocation, BatchRequest, BuildLaneId, BuildProfile, BuildRequestDraft,
        BuildRequestGeneration, BuildRequestOrigin, BuildTargets, DependencyInputSet,
        SourceInputSet, VerifierConfigInput,
    },
};
use mizar_frontend::{
    cache_key::SourceUnitCacheKey,
    orchestration::FrontendOutput,
    parsing::{MizarParserSeam, ParserSeam},
    source::SourceUnit,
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

fn run(
    root: &Path,
    names: &[String],
    workers: usize,
    cached: bool,
    theorem: bool,
    rejected: bool,
) -> Value {
    let started = Instant::now();
    let workspace = WorkspaceRoot::new(root.to_string_lossy().into_owned());
    let mut input = DriverSubmitInput::new(
        PlanRequest { workspace_root: workspace.clone(), dependency_selection: DependencySelection::Normal, toolchain: ToolchainInfo::new("mizar-perf-a06") },
        vec![WorkspacePackage { member_path: "alpha".into(), manifest: parse_package_manifest("[package]\nname = \"alpha\"\nversion = \"0.1.0\"\n").unwrap() }],
        parse_lockfile("schema_version = 1\n[[package]]\nname = \"alpha\"\nversion = \"0.1.0\"\nsource = { kind = \"workspace\", path = \"alpha\" }\ndependencies = []\n").unwrap(),
        StaticSourceLayout::new(vec![WorkspaceSourcePackage { package_id: PackageId::new("alpha"), files: names.iter().map(|name| WorkspaceSourceFile::new(format!("src/{name}.miz"), format!("{name}.miz"))).collect() }]),
    );
    let module = |name: &str| ModuleId::new(PackageId::new("alpha"), ModulePath::new(name));
    input.dependency_overlay = ModuleDependencyOverlay::complete(
        names
            .iter()
            .filter(|_| !theorem)
            .filter(|name| name.as_str() != "main")
            .map(|name| {
                ModuleDependencyEdge::new(
                    module("main"),
                    module(name),
                    ModuleDependencyKind::ImportSummary,
                )
            })
            .collect(),
    );
    if theorem {
        input.vc_descriptors = names
            .iter()
            .map(|name| {
                VcTaskDescriptor::new(
                    VcTaskDescriptorId::new(format!("native-perf-{name}")),
                    module(name),
                    VcOrderKey::new("00000000000000000000"),
                    vec![],
                    vec![EvidenceCandidateId::new("native-reflexivity")],
                )
            })
            .collect();
    }
    input.worker_count = workers;
    input.cache_policy = if cached {
        CacheSchedulingPolicy::Enabled
    } else {
        CacheSchedulingPolicy::Disabled
    };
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
            names
                .iter()
                .map(|name| {
                    let relative = format!("src/{name}.miz");
                    (
                        DiskSourceLoader::new(&package_root),
                        SourceInput {
                            package_id: PackageId::new("alpha"),
                            module_path: ModulePath::new(name),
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
    for name in names {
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
            if !theorem && !["SourceLoad", "Frontend"].contains(&phase) {
                continue;
            }
            owner.allow_work_unit(AllowedWorkUnit::new(
                PipelinePhase::new(phase),
                OutputKind::new(kind),
                WorkUnit::new(format!("{:?}:{name:?}", "alpha")),
            ));
        }
    }
    let policy = if theorem {
        mizar_proof::policy::VerifierPolicy::development()
    } else {
        mizar_proof::policy::VerifierPolicy::release()
    };
    let mut config = if theorem {
        StageConfig::source_theorem(vec![])
    } else {
        StageConfig::frontend(vec![])
    };
    config.verifier_policy = policy.clone();
    let mut driver = CompilerDriver::new(assemble_registry(&config).unwrap())
        .with_output_publisher(owner.clone());
    let store = CacheStoreRoot::new(package_root.join(".mizar-cache"));
    let options = if cached {
        SubmitOptions {
            native_cache: Some(NativeCacheOptions {
                policy: &policy,
                store: &store,
                mode: NativeCacheMode::PersistentPrefix,
            }),
            ..Default::default()
        }
    } else {
        Default::default()
    };
    let submission = driver
        .submit_captured(session, &ids, &snapshots, input, options)
        .unwrap();
    if theorem {
        let modules = names.len();
        let run = submission.scheduler_run.as_ref().unwrap();
        let graph = submission.task_graph.as_ref().unwrap();
        let mut dispatches = BTreeMap::<String, usize>::new();
        for task in graph.tasks() {
            if run.events.iter().any(|event| {
                event.task_id.as_ref() == Some(&task.id)
                    && event.kind == SchedulerEventKind::TaskStarted
            }) {
                for phase in &task.phases {
                    *dispatches.entry(format!("{phase:?}")).or_default() += 1;
                }
            }
        }
        let status = format!("{:?}/{:?}", submission.status, submission.session.state());
        let mut diagnostics = run
            .phase_results
            .values()
            .flatten()
            .flat_map(|result| &result.diagnostics)
            .flat_map(|batch| batch.drafts())
            .map(|draft| {
                let range = match draft.primary_location() {
                    mizar_diagnostics::failure_record::DiagnosticPrimaryLocation::Span(span) => {
                        let range = span.range();
                        Some((range.start, range.end))
                    }
                    _ => None,
                };
                (
                    format!("{:?}", draft.code()),
                    draft.message().to_owned(),
                    range,
                )
            })
            .collect::<Vec<_>>();
        diagnostics.sort();
        let diagnostic_digest =
            blake3::hash(serde_json::to_string(&diagnostics).unwrap().as_bytes())
                .to_hex()
                .to_string();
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
            return json!({"workload": format!("rejected{modules}"), "modules": modules, "rejected": true, "elapsed_ns": started.elapsed().as_nanos(), "stage_dispatch_counts": dispatches, "manifests": 0, "artifacts": 0, "witness_files": 0, "semantic_digest": "rejected-no-publication", "status": status, "diagnostic_digest": diagnostic_digest});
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
        return json!({"workload": format!("accepted{modules}"), "modules": modules, "rejected": false, "elapsed_ns": started.elapsed().as_nanos(), "stage_dispatch_counts": dispatches, "manifests": publication.manifests().len(), "artifacts": publication.artifacts().len(), "witness_files": witnesses, "semantic_digest": digest, "status": status, "diagnostic_digest": diagnostic_digest});
    }
    assert_eq!(
        submission.status,
        DriverSubmissionStatus::BlockedByMissingPhaseServices
    );
    let run = submission.scheduler_run.as_ref().unwrap();
    let graph = submission.task_graph.as_ref().unwrap();
    let mut counts = BTreeMap::new();
    let mut semantics = BTreeMap::new();
    for task in graph.tasks() {
        let Some(results) = run.phase_results.get(&task.id) else {
            continue;
        };
        let TaskUnit::Module { module } = &task.unit else {
            unreachable!()
        };
        let hit = run
            .task_states
            .iter()
            .any(|state| state.task_id == task.id && state.state == TaskState::CacheHit);
        let dispatched = run.events.iter().any(|event| {
            event.task_id.as_ref() == Some(&task.id)
                && event.kind == SchedulerEventKind::TaskStarted
        });
        assert_ne!(hit, dispatched);
        counts.insert(
            format!("{}/{:?}", module.path.as_str(), task.kind),
            json!({"cache_hits": usize::from(hit), "dispatches": usize::from(dispatched)}),
        );
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].status, PhaseStatus::Complete);
        assert!(results[0].diagnostics.is_empty());
        assert_eq!(results[0].output_refs.len(), 1);
        let version = submission
            .session
            .captured()
            .snapshot()
            .source_versions
            .iter()
            .find(|version| version.module_path == module.path)
            .unwrap();
        let reference = &results[0].output_refs[0];
        let projection = if reference.output_kind() == &OutputKind::new("SourceUnit") {
            let handle = owner
                .storage()
                .typed_handle::<SourceUnit>(reference, &OutputKind::new("SourceUnit"))
                .unwrap();
            let source = owner.storage().get(&handle).unwrap();
            assert_eq!(source.source_id, version.source_id);
            assert_eq!(source.source_hash, version.source_hash);
            format!(
                "{:?}",
                (
                    source.source_hash,
                    source.canonical_disk_bytes().unwrap(),
                    owner.storage().side_tables(&handle).unwrap(),
                    SourceUnitCacheKey::from_source(&source).stable_hash()
                )
            )
        } else {
            let handle = owner
                .storage()
                .typed_handle::<FrontendOutput<<MizarParserSeam as ParserSeam>::Ast>>(
                    reference,
                    &OutputKind::new("FrontendOutput"),
                )
                .unwrap();
            let frontend = owner.storage().get(&handle).unwrap();
            assert_eq!(frontend.source.source_id, version.source_id);
            assert_eq!(frontend.source.source_hash, version.source_hash);
            format!(
                "{:?}",
                (
                    frontend.canonical_disk_bytes().unwrap(),
                    frontend.cache_keys.canonical_bytes().unwrap(),
                    frontend.cache_keys.active_lexical_environment.stable_hash(),
                    owner.storage().side_tables(&handle).unwrap(),
                    frontend.tokens.canonical_bytes().unwrap()
                )
            )
        };
        let mut parent_hashes = reference
            .lineage()
            .parents
            .iter()
            .map(|parent| {
                run.phase_results
                    .values()
                    .flatten()
                    .flat_map(|result| &result.output_refs)
                    .find(|output| output.output() == *parent)
                    .unwrap()
                    .content_hash()
            })
            .collect::<Vec<_>>();
        parent_hashes.sort_by(|left, right| left.as_bytes().cmp(right.as_bytes()));
        semantics.insert(
            format!("{}/{:?}", module.path.as_str(), task.kind),
            format!(
                "{projection}{:?}",
                (
                    reference.content_hash(),
                    reference.side_table_hash(),
                    &reference.lineage().named_input_hashes,
                    parent_hashes
                )
            ),
        );
    }
    assert_eq!(counts.len(), names.len() * 2);
    json!({"elapsed_ns": started.elapsed().as_nanos(), "counts": counts, "semantic_digest": blake3::hash(serde_json::to_string(&semantics).unwrap().as_bytes()).to_hex().to_string(), "status": format!("{:?}", submission.status), "diagnostic_digest": blake3::hash(b"[]").to_hex().to_string()})
}

fn prefix(leaves: usize, workers: usize) -> Value {
    let root = std::env::temp_dir().join(format!("mizar-perf-c05-{}", std::process::id()));
    fs::create_dir_all(root.join("alpha/src")).unwrap();
    let mut names = (0..leaves)
        .map(|index| format!("leaf{index}"))
        .collect::<Vec<_>>();
    let importer = names
        .iter()
        .map(|name| format!("import alpha.{name};\n"))
        .collect::<String>()
        + "theorem T: a combine b = a;\ntheorem S: spare = spare;\n";
    fs::write(root.join("alpha/src/main.miz"), importer).unwrap();
    for (index, name) in names.iter().enumerate() {
        fs::write(root.join(format!("alpha/src/{name}.miz")), if index == 0 { "definition\nlet x, y be set;\npublic func Infix: x combine y -> set equals x;\nend;\n" } else { "definition\nend;\n" }).unwrap();
    }
    names.push("main".into());
    let cold = run(&root, &names, workers, true, false, false);
    let mut records = 0;
    for phase in fs::read_dir(root.join("alpha/.mizar-cache/records")).unwrap() {
        for entry in fs::read_dir(phase.unwrap().path()).unwrap() {
            assert!(
                fs::read(entry.unwrap().path())
                    .unwrap()
                    .starts_with(CACHE_RECORD_MAGIC)
            );
            records += 1;
        }
    }
    assert_eq!(records, 2 * names.len());
    let warm = run(&root, &names, workers, true, false, false);
    let clean = run(&root, &names, workers, false, false, false);
    assert_eq!(cold["semantic_digest"], warm["semantic_digest"]);
    assert_eq!(warm["semantic_digest"], clean["semantic_digest"]);
    for sample in [&cold, &warm, &clean] {
        for count in sample["counts"].as_object().unwrap().values() {
            assert_eq!(
                count["cache_hits"],
                usize::from(std::ptr::eq(sample, &warm))
            );
        }
    }
    let original = fs::read_to_string(root.join("alpha/src/main.miz")).unwrap();
    fs::write(
        root.join("alpha/src/main.miz"),
        original.replace("a combine b = a", "a combine b = b"),
    )
    .unwrap();
    let importer_edit = run(&root, &names, workers, true, false, false);
    let importer_edit_clean = run(&root, &names, workers, false, false, false);
    assert_eq!(
        importer_edit["semantic_digest"],
        importer_edit_clean["semantic_digest"]
    );
    fs::write(root.join("alpha/src/main.miz"), original).unwrap();
    fs::write(root.join("alpha/src/leaf0.miz"), "definition\nlet x, y be set;\npublic func Infix: x combine y -> set equals x;\npublic func Spare: spare -> set equals x;\nend;\n").unwrap();
    let leaf_edit = run(&root, &names, workers, true, false, false);
    let leaf_edit_clean = run(&root, &names, workers, false, false, false);
    assert_eq!(
        leaf_edit["semantic_digest"],
        leaf_edit_clean["semantic_digest"]
    );
    for (sample, public_edit) in [(&importer_edit, false), (&leaf_edit, true)] {
        for (key, count) in sample["counts"].as_object().unwrap() {
            let miss = if public_edit {
                key.starts_with("leaf0/") || key == "main/Frontend"
            } else {
                key.starts_with("main/")
            };
            assert_eq!(count["cache_hits"], usize::from(!miss), "{key}");
            assert_eq!(count["dispatches"], usize::from(miss), "{key}");
        }
    }
    for oracle in [&clean, &importer_edit_clean, &leaf_edit_clean] {
        for count in oracle["counts"].as_object().unwrap().values() {
            assert_eq!(count["dispatches"], 1);
            assert_eq!(count["cache_hits"], 0);
        }
    }
    assert_ne!(cold["semantic_digest"], importer_edit["semantic_digest"]);
    assert_ne!(cold["semantic_digest"], leaf_edit["semantic_digest"]);
    fs::remove_dir_all(root).unwrap();
    json!({"workload": "prefix", "leaves": leaves, "workers": workers, "store_records_after_cold": records, "samples": [{"name": "cold", "result": cold}, {"name": "warm", "result": warm}, {"name": "importer_edit", "result": importer_edit}, {"name": "leaf_edit", "result": leaf_edit}], "clean": clean, "importer_edit_clean": importer_edit_clean, "leaf_edit_clean": leaf_edit_clean, "dispatch_basis": "cached requests dispatch synchronously; cache-disabled clean oracles are eligible for captured SourceLoad/Frontend workers; actual overlap is unmeasured", "timing_boundary": "plan, fresh capture, owners, submission and semantic extraction; excludes disk setup and edits"})
}

fn theorem(modules: usize, workers: usize, rejected: bool) -> Value {
    let started = Instant::now();
    let root = std::env::temp_dir().join(format!("mizar-perf-c05-{}", std::process::id()));
    fs::create_dir_all(root.join("alpha/src")).unwrap();
    fs::create_dir(root.join("alpha/artifacts")).unwrap();
    let names = (0..modules)
        .map(|index| format!("m{index}"))
        .collect::<Vec<_>>();
    for name in &names {
        fs::write(
            root.join(format!("alpha/src/{name}.miz")),
            if rejected {
                "theorem Main: ;"
            } else {
                "theorem Main: for X being set holds X = X proof let X be set; thus X = X; end;"
            },
        )
        .unwrap();
    }
    let mut result = run(&root, &names, workers, false, true, rejected);
    fs::remove_dir_all(root).unwrap();
    result["elapsed_ns"] = json!(started.elapsed().as_nanos());
    result["workers"] = json!(workers);
    result["max_concurrent_dispatches"] = json!(1);
    result["dispatch_basis"] = json!(
        "theorem registry dispatches each admitted task synchronously; worker count controls admission width"
    );
    result
}

fn main() {
    let args = std::env::args()
        .skip(1)
        .filter(|arg| arg != "--bench")
        .collect::<Vec<_>>();
    if args.is_empty() {
        println!("{}", prefix(1, 1));
        println!("{}", theorem(1, 1, false));
        return;
    }
    assert!(
        (3..=4).contains(&args.len()),
        "usage: verification_scaling prefix|theorem 1|2|4|8|16 1|2|4 [rejected]"
    );
    let count = args[1].parse::<usize>().unwrap();
    let workers = args[2].parse::<usize>().unwrap();
    assert!([1, 2, 4, 8, 16].contains(&count) && [1, 2, 4].contains(&workers));
    let result = match args[0].as_str() {
        "prefix" => {
            assert_eq!(args.len(), 3);
            prefix(count, workers)
        }
        "theorem" => {
            let rejected = args.len() == 4;
            assert!(!rejected || (args[3] == "rejected" && count == 1));
            theorem(count, workers, rejected)
        }
        _ => panic!("unknown workload"),
    };
    println!("{result}");
}
