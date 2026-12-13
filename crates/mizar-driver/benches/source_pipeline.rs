use std::{
    collections::{BTreeMap, BTreeSet},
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
        CanonicalJson, PublishedArtifactPath, PublishedArtifactReadOptions, artifact_hash_domain,
        canonical_binary_bytes, canonical_json_bytes, canonical_json_string, parse_artifact_bytes,
        parse_canonical_json_bytes, read_published_artifact,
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
    let retained = std::env::var_os("MIZAR_PERF_A07_FIXTURE");
    let root = retained
        .as_ref()
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::env::temp_dir().join(format!(
                "mizar-perf-a06-{}-{}",
                std::process::id(),
                NEXT_RUN.fetch_add(1, Ordering::Relaxed)
            ))
        });
    assert!(!root.exists(), "fixture destination must be fresh");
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
    let mut config = StageConfig::source_theorem(vec![]);
    config.verifier_policy = mizar_driver::facade::VerifierPolicy::development();
    let mut driver =
        CompilerDriver::new(assemble_registry(&config).unwrap()).with_output_publisher(owner);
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
    let mut codec_main = None;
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
            if retained.is_some() && codec_main.is_none() {
                codec_main = Some(main.value.clone());
            }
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
    let mut result = json!({"workload": format!("accepted{modules}"), "modules": modules, "rejected": false, "elapsed_ns": started.elapsed().as_nanos(), "stage_dispatch_counts": dispatches, "manifests": publication.manifests().len(), "artifacts": publication.artifacts().len(), "witness_files": witnesses, "semantic_digest": digest});
    if retained.is_some() {
        // Trusted benchmark export only; physical publications remain the byte-count authority.
        let mut records = BTreeMap::new();
        let mut stored_costs = BTreeMap::new();
        let mut seen = BTreeSet::new();
        for (ordinal, artifact_root) in publication.artifact_roots().iter().enumerate() {
            let mut pending = vec![artifact_root.to_path_buf()];
            while let Some(directory) = pending.pop() {
                for entry in fs::read_dir(directory).unwrap() {
                    let path = entry.unwrap().path();
                    if path.is_dir() {
                        pending.push(path);
                    } else if seen.insert(path.clone()) {
                        let stored = fs::read(&path).unwrap();
                        let value = parse_artifact_bytes(&stored, "perf-fixture").unwrap();
                        let plain = canonical_binary_bytes(&value).unwrap();
                        let mut samples = vec![];
                        for (codec, raw) in [("stored", &stored), ("plain", &plain)] {
                            let mut decode_ns = vec![];
                            for _ in 0..7 {
                                let started = Instant::now();
                                let decoded = parse_artifact_bytes(raw, "perf-stored").unwrap();
                                decode_ns.push(started.elapsed().as_nanos());
                                assert_eq!(decoded, value);
                            }
                            samples.push(
                                json!({"codec": codec, "bytes": raw.len(), "decode_ns": decode_ns}),
                            );
                        }
                        stored_costs.insert(
                            format!(
                                "{ordinal}/{}",
                                path.strip_prefix(artifact_root).unwrap().display()
                            ),
                            samples,
                        );
                        records.insert(
                            format!(
                                "{ordinal}/{}",
                                path.strip_prefix(artifact_root).unwrap().display()
                            ),
                            serde_json::from_slice::<Value>(&canonical_json_bytes(&value)).unwrap(),
                        );
                    }
                }
            }
        }
        result["trusted_records"] = json!(records);
        result["stored_codec"] = json!({"scope": "seven in-process parses per genuine file; stored decode includes selected cold decompression; plain decode uses the same logical value; allocation included; filesystem, schema validation and equality excluded; no speedup claim", "samples": stored_costs});
        let main = codec_main.unwrap();
        let mut costs = vec![];
        for repeat in [1, 2, 4] {
            let value = CanonicalJson::Array(vec![main.clone(); repeat]);
            for binary in [false, true] {
                let mut encode_ns = vec![];
                let mut decode_ns = vec![];
                let mut size = 0;
                for _ in 0..7 {
                    let started = Instant::now();
                    let raw = if binary {
                        canonical_binary_bytes(&value).unwrap()
                    } else {
                        canonical_json_bytes(&value)
                    };
                    encode_ns.push(started.elapsed().as_nanos());
                    let started = Instant::now();
                    let decoded = if binary {
                        parse_artifact_bytes(&raw, "perf-codec")
                    } else {
                        parse_canonical_json_bytes(&raw, "perf-codec")
                    }
                    .unwrap();
                    decode_ns.push(started.elapsed().as_nanos());
                    assert_eq!(decoded, value);
                    size = raw.len();
                }
                costs.push(json!({"codec": if binary { "production_binary" } else { "canonical_json" }, "repeat": repeat, "bytes": size, "encode_ns": encode_ns, "decode_ns": decode_ns}));
            }
        }
        result["production_codec"] = json!({"scope": "synthetic arrays repeating the same validated accepted main value; seven in-process samples; allocation included; filesystem, schema validation and equality excluded from timing; no speedup claim", "samples": costs});
        result["publications"] = json!(publication.manifests().iter().zip(publication.artifact_roots()).map(|(manifest, path)| json!({"root": path.strip_prefix(&root).unwrap(), "manifest_hash": manifest.artifact_hash.as_bytes()})).collect::<Vec<_>>());
        result["expected_exports"] = json!(
            semantics
                .iter()
                .map(|item| json!({"module": item["module"], "exports": item["exports"]}))
                .collect::<Vec<_>>()
        );
        result["proof_observations"] = json!(semantics.iter().map(|item| {
            let obligations = item["obligations"].as_array().unwrap();
            assert_eq!(obligations.len(), 1);
            assert!(obligations.iter().all(|obligation| obligation["status"] == "accepted"));
            json!({"module": item["module"], "obligations": item["obligations"], "diagnostics": item["diagnostics"]})
        }).collect::<Vec<_>>());
        result["proof_outcome"] = json!(
            "source pipeline accepted; witness files validated during fixture creation; Doc metadata grants no proof acceptance"
        );
        fs::write(
            root.join("descriptor.json"),
            serde_json::to_vec(&result).unwrap(),
        )
        .unwrap();
    } else {
        fs::remove_dir_all(root).unwrap();
        result["elapsed_ns"] = json!(started.elapsed().as_nanos());
    }
    result
}

fn import_fixture(descriptor_path: &Path) -> Value {
    let descriptor: Value = serde_json::from_slice(&fs::read(descriptor_path).unwrap()).unwrap();
    let fixture = descriptor_path.parent().unwrap();
    let publications = descriptor["publications"].as_array().unwrap();
    let mut timings = vec![];
    let mut lookup = BTreeMap::new();
    for _ in 0..3 {
        let started = Instant::now();
        let imported = publications
            .iter()
            .map(|entry| {
                let hash: [u8; 32] =
                    serde_json::from_value(entry["manifest_hash"].clone()).unwrap();
                mizar_doc::doc_build::read_published_export_index(
                    fixture.join(entry["root"].as_str().unwrap()),
                    mizar_session::Hash::from_bytes(hash),
                )
                .unwrap()
            })
            .collect::<Vec<_>>();
        timings.push(started.elapsed().as_nanos());
        let mut observed = vec![];
        let mut proof_observations = vec![];
        let mut next_lookup = BTreeMap::new();
        for ((manifest, index), entry) in imported.iter().zip(publications) {
            for module in &manifest.manifest.modules {
                let main = read_published_artifact(
                    fixture.join(entry["root"].as_str().unwrap()),
                    &PublishedArtifactPath::new(&module.artifact_file).unwrap(),
                    PublishedArtifactReadOptions::default(),
                )
                .unwrap();
                let artifact =
                    read_verified_artifact(&main.value, VerifiedArtifactReadOptions::default())
                        .unwrap();
                let mut expected = artifact.exports.clone();
                expected.sort_by(|a, b| {
                    a.fully_qualified_name
                        .cmp(&b.fully_qualified_name)
                        .then_with(|| a.origin_id.cmp(&b.origin_id))
                });
                assert_eq!(index[&artifact.module], expected);
                let value: Value = serde_json::from_str(&canonical_json_string(
                    &verified_artifact_json(&artifact).unwrap(),
                ))
                .unwrap();
                observed.push(json!({"module": value["module"], "exports": value["exports"]}));
                proof_observations.push(json!({"module": value["module"], "obligations": value["obligations"], "diagnostics": value["diagnostics"]}));
                assert!(
                    next_lookup
                        .insert(artifact.module.clone(), index[&artifact.module].clone())
                        .is_none()
                );
            }
        }
        assert_eq!(json!(observed), descriptor["expected_exports"]);
        assert_eq!(json!(proof_observations), descriptor["proof_observations"]);
        if !lookup.is_empty() {
            assert_eq!(lookup, next_lookup);
        }
        lookup = next_lookup;
    }
    let oracle = lookup
        .iter()
        .flat_map(|(module, exports)| {
            exports
                .iter()
                .map(move |export| (module.clone(), export.clone()))
        })
        .collect::<Vec<_>>();
    assert!(!oracle.is_empty());
    let hits = oracle
        .iter()
        .map(|(module, export)| {
            (
                module.clone(),
                export.fully_qualified_name.clone(),
                export.origin_id.clone(),
            )
        })
        .collect::<Vec<_>>();
    let misses = hits
        .iter()
        .map(|(module, name, origin)| (module.clone(), format!("missing:{name}"), origin.clone()))
        .collect::<Vec<_>>();
    let measure = |keys: &[(
        mizar_artifact::module_summary::ModuleSummaryIdentity,
        String,
        String,
    )],
                   missing: bool| {
        let mut samples = vec![];
        for _ in 0..100 {
            for (module, name, origin) in keys {
                let started = Instant::now();
                let found = std::hint::black_box(&lookup)
                    .get(std::hint::black_box(module))
                    .and_then(|exports| {
                        exports.iter().find(|export| {
                            export.fully_qualified_name == *name && export.origin_id == *origin
                        })
                    });
                samples.push(started.elapsed().as_nanos());
                let expected = oracle
                    .iter()
                    .find(|(candidate, export)| {
                        candidate == module
                            && export.fully_qualified_name == *name
                            && export.origin_id == *origin
                    })
                    .map(|(_, export)| export);
                assert_eq!(found, expected);
                assert_eq!(found.is_none(), missing);
            }
        }
        samples.sort_unstable();
        let total = samples.iter().sum::<u128>();
        json!({"queries": samples.len(), "total_ns": total, "min_ns": samples[0], "p50_ns": samples[samples.len()/2], "p95_ns": samples[samples.len()*95/100], "max_ns": samples[samples.len()-1], "queries_per_second": samples.len() as f64 * 1e9 / total.max(1) as f64})
    };
    json!({"kind": "genuine_doc_import", "modules": descriptor["modules"], "first_process_import_ns": timings[0], "repeated_import_ns": &timings[1..], "import_includes": "Doc manifest/main parsing, validation and BTreeMap index construction", "lookup": "native Doc BTreeMap module lookup then exact FQN/origin scan; merging publication indexes and JSON equality outside lookup timing", "hits": measure(&hits, false), "misses": measure(&misses, true), "proof_outcome": descriptor["proof_outcome"], "proof_observations": descriptor["proof_observations"], "cache": "first process is not OS-cache cold"})
}

fn main() {
    if let Some(descriptor) = std::env::var_os("MIZAR_PERF_A07_IMPORT") {
        println!("{}", import_fixture(Path::new(&descriptor)));
        return;
    }
    if std::env::var_os("MIZAR_PERF_A07_FIXTURE").is_some() {
        let modules = std::env::var("MIZAR_PERF_A07_MODULES")
            .unwrap_or_else(|_| "1".into())
            .parse()
            .unwrap();
        assert!([1, 2, 4].contains(&modules));
        println!("{}", run(modules, false));
        return;
    }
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
