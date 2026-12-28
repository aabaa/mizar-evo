use super::*;

#[test]
fn current_storage_comparison_binds_native_disk_blob_readbacks_after_removal() {
    let raw = "\u{feff}definition\r\nend;\r\n";
    let fixture = Fixture::new(raw.as_bytes());
    let descriptor = SourceInput {
        package_id: fixture.version.package_id.clone(),
        module_path: fixture.version.module_path.clone(),
        normalized_path: fixture.version.normalized_path.clone(),
        edition: fixture.version.edition.clone(),
        origin: SourceOriginInput::Disk {
            path: "src/main.miz".into(),
        },
    };
    let mut previous: Option<SourceUnit> = None;
    for text in [raw, "definition\nend;\n"] {
        fixture.write(text.as_bytes());
        let ids = InMemorySessionIdAllocator::new();
        let snapshots = SnapshotRegistry::new();
        let (mut request, input) = fixture.submit_request(vec![], vec![]);
        request.source_inputs.versions.clear();
        let session = request
            .capture_sources(
                &ids,
                &snapshots,
                vec![(
                    DiskSourceLoader::new(fixture.root.join("alpha")),
                    descriptor.clone(),
                )],
            )
            .unwrap();
        let snapshot = session.captured().snapshot().id;
        let unit = WorkUnit::Module {
            module: mizar_build::module_index::ModuleId::new(
                PackageId::new("alpha"),
                ModulePath::new("main"),
            ),
        };
        let owner = publisher(snapshot, 0, &unit);
        allow_frontend(&owner, &unit);
        let mut builder = PhaseRegistryBuilder::new();
        builder.register_source_load();
        builder.register_frontend(vec![]);
        let mut driver =
            CompilerDriver::new(builder.build().unwrap()).with_output_publisher(owner.clone());
        fs::remove_file(fixture.root.join("alpha/src/main.miz")).unwrap();
        let submission = driver
            .submit_captured(session, &ids, &snapshots, input, Default::default())
            .unwrap();
        let run = submission.scheduler_run.as_ref().unwrap();
        let mut source = None;
        let mut output = None;
        for result in run.phase_results.values().flatten() {
            for handle in &result.output_refs {
                assert_eq!(result.status, PhaseStatus::Complete);
                assert!(matches!(handle.placement(), StoragePlacement::Blob { .. }));
                if handle.output_kind() == &OutputKind::new("SourceUnit") {
                    source = Some(
                        owner
                            .storage()
                            .get(
                                &owner
                                    .storage()
                                    .typed_handle::<SourceUnit>(
                                        handle,
                                        &OutputKind::new("SourceUnit"),
                                    )
                                    .unwrap(),
                            )
                            .unwrap(),
                    );
                } else if handle.output_kind() == &OutputKind::new("FrontendOutput") {
                    output = Some(
                        owner
                            .storage()
                            .get(
                                &owner
                                    .storage()
                                    .typed_handle::<FrontendOutput<<MizarParserSeam as ParserSeam>::Ast>>(
                                        handle,
                                        &OutputKind::new("FrontendOutput"),
                                    )
                                    .unwrap(),
                            )
                            .unwrap(),
                    );
                }
            }
        }
        let source = source.unwrap();
        let output = output.unwrap();
        assert!(
            output
                .source
                .matches_canonical_storage(&source, &descriptor)
        );
        assert_eq!(output.source, *source);
        if let Some(old) = &previous {
            assert_eq!(old.source_hash, source.source_hash);
            assert!(!source.matches_canonical_storage(old, &descriptor));
            assert!(!output.source.matches_canonical_storage(old, &descriptor));
            let restored = SourceUnit::from_canonical_storage_bytes(
                &old.canonical_disk_bytes().unwrap(),
                source.source_id,
                &descriptor,
            )
            .unwrap();
            assert!(!restored.matches_canonical_storage(&source, &descriptor));
        }
        for (phase, reason) in [
            (
                PipelinePhase::SourceLoad,
                "current disk source maps require a real source load",
            ),
            (
                PipelinePhase::Frontend,
                "frontend inputs require a live source and dependency run",
            ),
        ] {
            let phase_input = PhaseInput::new(
                unit.clone(),
                PhaseDispatchInputBundle::without_parent_outputs(
                    snapshot,
                    SourceUnitCacheKey::from_source(&source).stable_hash(),
                    vec![],
                ),
            );
            assert_eq!(
                driver
                    .registry()
                    .cache_key_for_phase(phase, &phase_input)
                    .unwrap()
                    .intent,
                PhaseCacheIntent::NoKey {
                    reason: reason.into()
                }
            );
        }
        previous = Some(source.as_ref().clone());
    }
}

#[test]
fn current_disk_diagnostic_index_preserves_original_native_runs_and_retained_sources() {
    use mizar_diagnostics::{
        aggregator::BuildDiagnosticIndex, failure_record::DiagnosticFreshness,
    };
    for text in [
        "definition\nend;\n",
        "end",
        "import mml.no_such;\ndefinition\nend;\n",
    ] {
        let fixture = Fixture::new(text.as_bytes());
        let ids = InMemorySessionIdAllocator::new();
        let snapshots = SnapshotRegistry::new();
        let (mut draft, _) = fixture.submit_request(vec![], vec![]);
        draft.source_inputs.versions.clear();
        let session = draft
            .capture_sources(
                &ids,
                &snapshots,
                vec![(
                    DiskSourceLoader::new(fixture.root.join("alpha")),
                    SourceInput {
                        package_id: fixture.version.package_id.clone(),
                        module_path: fixture.version.module_path.clone(),
                        normalized_path: fixture.version.normalized_path.clone(),
                        edition: fixture.version.edition.clone(),
                        origin: SourceOriginInput::Disk {
                            path: "src/main.miz".into(),
                        },
                    },
                )],
            )
            .unwrap();
        let snapshot = session.captured().snapshot().id;
        let unit = WorkUnit::Module {
            module: mizar_build::module_index::ModuleId::new(
                PackageId::new("alpha"),
                ModulePath::new("main"),
            ),
        };
        fs::write(
            fixture.root.join("alpha/src/main.miz"),
            b"changed after capture",
        )
        .unwrap();
        fs::remove_file(fixture.root.join("alpha/src/main.miz")).unwrap();
        let mut replay = None;
        for workers in [1, 4] {
            let mut original = None;
            for indexed in [false, true] {
                let owner = publisher(snapshot, 0, &unit);
                allow_frontend(&owner, &unit);
                let mut builder = PhaseRegistryBuilder::new();
                builder.register_source_load();
                builder.register_frontend(vec![]);
                let mut driver = CompilerDriver::new(builder.build().unwrap())
                    .with_output_publisher(owner.clone());
                let (_, mut input) = fixture.submit_request(vec![], vec![]);
                input.worker_count = workers;
                input.completion_order = if workers == 1 {
                    CompletionOrder::Canonical
                } else {
                    CompletionOrder::Reverse
                };
                let (submission, index) = if indexed {
                    driver
                        .submit_captured(
                            session.clone(),
                            &ids,
                            &snapshots,
                            input,
                            SubmitOptions {
                                diagnostic_index: Some(DiagnosticIndexMode::Disk),
                                ..Default::default()
                            },
                        )
                        .map(|mut submission| {
                            let index = submission.diagnostic_index.take();
                            (submission, index)
                        })
                        .unwrap()
                } else {
                    (
                        driver
                            .submit_captured(
                                session.clone(),
                                &ids,
                                &snapshots,
                                input,
                                Default::default(),
                            )
                            .unwrap(),
                        None,
                    )
                };
                let run = submission.scheduler_run.as_ref().unwrap();
                let source = source_task(&submission);
                let source_result = &run.phase_results[&source.id][0];
                assert_eq!(source_result.status, PhaseStatus::Complete);
                let handle = owner
                    .storage()
                    .typed_handle::<SourceUnit>(
                        &source_result.output_refs[0],
                        &OutputKind::new("SourceUnit"),
                    )
                    .unwrap();
                let loaded = owner.storage().get(&handle).unwrap();
                assert_eq!(loaded.source_text.as_ref(), text);
                assert_eq!(
                    loaded.source_id,
                    session.captured().snapshot().source_versions[0].source_id
                );
                let (_, phase_input) = native_disk_lookup_context(&submission, &ids);
                for phase in [PipelinePhase::SourceLoad, PipelinePhase::Frontend] {
                    assert!(matches!(
                        driver
                            .registry()
                            .cache_key_for_phase(phase, &phase_input)
                            .unwrap()
                            .intent,
                        PhaseCacheIntent::NoKey { .. }
                    ));
                }
                assert!(!submission.missing_services.is_empty());
                let frontend = submission
                    .task_graph
                    .as_ref()
                    .unwrap()
                    .tasks()
                    .iter()
                    .find(|task| task.kind == TaskKind::Frontend)
                    .unwrap();
                assert_eq!(
                    run.phase_results[&frontend.id][0].status,
                    if text == "end" {
                        PhaseStatus::Fatal
                    } else if text.starts_with("import") {
                        PhaseStatus::Recoverable
                    } else {
                        PhaseStatus::Complete
                    }
                );
                assert_eq!(
                    submission.session.state(),
                    BuildSessionState::Finished(if text == "definition\nend;\n" {
                        BuildSessionOutcome::Blocked
                    } else {
                        BuildSessionOutcome::Failed
                    })
                );
                if indexed {
                    assert_eq!(&submission, original.as_ref().unwrap());
                    assert_eq!(
                        driver.validate_current_disk_diagnostics(session.id(), &snapshots),
                        Ok(())
                    );
                    let index = index.unwrap();
                    let batches = run
                        .phase_results
                        .values()
                        .flatten()
                        .flat_map(|result| result.diagnostics.clone())
                        .collect();
                    assert_eq!(
                        index,
                        BuildDiagnosticIndex::from_batches(snapshot, batches).unwrap()
                    );
                    assert_eq!(index.snapshot(), snapshot);
                    assert!(index.obsolete_drafts().is_empty());
                    assert_eq!(index.is_empty(), text == "definition\nend;\n");
                    let codes = index
                        .records()
                        .iter()
                        .map(|record| record.code().number())
                        .collect::<Vec<_>>();
                    if text == "end" {
                        assert_eq!(codes, vec![33, 52]);
                    }
                    if text.starts_with("import") {
                        assert!(codes.contains(&22));
                        assert!(codes.contains(&220));
                    }
                    for record in index.records() {
                        assert_eq!(record.handle().snapshot, snapshot);
                        assert_eq!(index.record_by_id(record.handle().id), Some(record));
                        assert_eq!(
                            record.freshness(),
                            &DiagnosticFreshness::Current {
                                source_snapshot: snapshot
                            }
                        );
                        assert_eq!(
                            record.phase(),
                            if record.code().number() >= 220 {
                                DiagnosticPhase::Resolver
                            } else {
                                DiagnosticPhase::Frontend
                            }
                        );
                        let DiagnosticPrimaryLocation::Span(span) = record.primary_location()
                        else {
                            panic!("real loaded-source span")
                        };
                        assert_eq!(span.range().source_id, loaded.source_id);
                        assert!(span.range().end <= text.len());
                        assert!(
                            index
                                .handles_for_source(loaded.source_id)
                                .unwrap()
                                .contains(&record.handle())
                        );
                    }
                    if let Some(prior) = &replay {
                        assert_eq!(&index, prior);
                    } else {
                        replay = Some(index);
                    }
                } else {
                    original = Some(submission);
                }
            }
        }
    }
}

#[test]
fn current_disk_diagnostic_guard_reads_live_driver_lane_request_and_publisher() {
    for mode in [
        "lane",
        "request",
        "publisher",
        "missing",
        "cancel",
        "open",
        "empty",
    ] {
        let fixture = Fixture::new(b"definition\nend;\n");
        let ids = InMemorySessionIdAllocator::new();
        let snapshots = SnapshotRegistry::new();
        let (mut draft, mut input) = fixture.submit_request(vec![], vec![]);
        draft.source_inputs.versions.clear();
        let descriptor = SourceInput {
            package_id: fixture.version.package_id.clone(),
            module_path: fixture.version.module_path.clone(),
            normalized_path: fixture.version.normalized_path.clone(),
            edition: fixture.version.edition.clone(),
            origin: if mode == "open" {
                SourceOriginInput::OpenBuffer {
                    uri: format!(
                        "file://{}",
                        fixture.root.join("alpha/src/main.miz").display()
                    ),
                    expected_version: 1,
                    actual_version: 1,
                    text: std::sync::Arc::from("definition\nend;\n"),
                }
            } else {
                SourceOriginInput::Disk {
                    path: "src/main.miz".into(),
                }
            },
        };
        let sources = if mode == "empty" {
            vec![]
        } else {
            vec![(
                DiskSourceLoader::new(fixture.root.join("alpha")),
                descriptor,
            )]
        };
        let session = draft
            .clone()
            .capture_sources(&ids, &snapshots, sources.clone())
            .unwrap();
        let snapshot = session.captured().snapshot().id;
        let unit = WorkUnit::Module {
            module: mizar_build::module_index::ModuleId::new(
                PackageId::new("alpha"),
                ModulePath::new("main"),
            ),
        };
        let owner = publisher(snapshot, usize::MAX, &unit);
        allow_frontend(&owner, &unit);
        let mut builder = PhaseRegistryBuilder::new();
        builder.register_source_load();
        builder.register_frontend(vec![]);
        let mut driver = CompilerDriver::new(builder.build().unwrap());
        if mode != "missing" {
            driver = driver.with_output_publisher(owner.clone());
        }
        assert!(
            driver
                .validate_current_disk_diagnostics(session.id(), &snapshots)
                .is_err()
        );
        if mode == "cancel" {
            input.cancellation.supersede_snapshot(snapshot);
        }
        let (mut submission, index) = driver
            .submit_captured(
                session.clone(),
                &ids,
                &snapshots,
                input,
                SubmitOptions {
                    diagnostic_index: Some(DiagnosticIndexMode::Disk),
                    ..Default::default()
                },
            )
            .map(|mut submission| {
                let index = submission.diagnostic_index.take();
                (submission, index)
            })
            .unwrap();
        let supported = matches!(mode, "lane" | "request" | "publisher");
        assert_eq!(index.is_some(), supported, "{mode}");
        assert_eq!(
            driver
                .validate_current_disk_diagnostics(session.id(), &snapshots)
                .is_ok(),
            supported,
            "{mode}"
        );
        assert!(
            CompilerDriver::default()
                .validate_current_disk_diagnostics(session.id(), &snapshots)
                .is_err()
        );
        if mode == "cancel" {
            assert_eq!(
                submission.session.state(),
                BuildSessionState::Finished(BuildSessionOutcome::Cancelled)
            );
        }
        if !supported {
            continue;
        }
        // Mutating returned carriers cannot alter the live private session guard.
        submission.publication_decision = mizar_driver::request::PublicationDecision::Suppressed(
            mizar_driver::request::ObsoletePublication {
                lane_current: false,
                request_snapshot_current: false,
            },
        );
        submission.scheduler_run = None;
        assert!(
            driver
                .validate_current_disk_diagnostics(session.id(), &snapshots)
                .is_ok()
        );
        assert!(owner.validate_current_snapshot(snapshot).is_ok());
        assert!(snapshots.is_current_for_request(snapshot, session.request().id));
        if mode == "lane" {
            draft.generation = BuildRequestGeneration::new(1);
            let next = draft.capture_sources(&ids, &snapshots, sources).unwrap();
            assert_eq!(next.captured().snapshot().id, snapshot);
            // Fresh physical owner avoids same-snapshot storage slot conflicts.
            let fresh = publisher(snapshot, usize::MAX, &unit);
            allow_frontend(&fresh, &unit);
            driver = driver.with_output_publisher(fresh.clone());
            let (_, input) = fixture.submit_request(vec![], vec![]);
            let (_, next_index) = driver
                .submit_captured(
                    next.clone(),
                    &ids,
                    &snapshots,
                    input,
                    SubmitOptions {
                        diagnostic_index: Some(DiagnosticIndexMode::Disk),
                        ..Default::default()
                    },
                )
                .map(|mut submission| {
                    let index = submission.diagnostic_index.take();
                    (submission, index)
                })
                .unwrap();
            assert!(next_index.is_some());
            assert!(
                driver
                    .validate_current_disk_diagnostics(next.id(), &snapshots)
                    .is_ok()
            );
            assert!(fresh.validate_current_snapshot(snapshot).is_ok());
            assert!(snapshots.is_current_for_request(snapshot, session.request().id));
            assert!(
                driver
                    .validate_current_disk_diagnostics(session.id(), &snapshots)
                    .is_err()
            );
        } else if mode == "request" {
            fs::write(fixture.root.join("alpha/src/main.miz"), b"end").unwrap();
            let request = session.request();
            let (replacement, _, _) = snapshots
                .load_snapshot(
                    request.id,
                    (
                        request.workspace_root.clone(),
                        request.dependency_inputs.artifacts.clone(),
                        request.dependency_inputs.lockfile_hash,
                        request.dependency_inputs.toolchain.clone(),
                        request.verifier_config.hash,
                    ),
                    sources,
                )
                .unwrap();
            assert_ne!(replacement.id, snapshot);
            assert!(!snapshots.is_current_for_request(snapshot, request.id));
            assert!(
                driver
                    .validate_current_disk_diagnostics(session.id(), &snapshots)
                    .is_err()
            );
            assert!(owner.validate_current_snapshot(snapshot).is_ok());
        } else {
            owner.mark_obsolete(snapshot).unwrap();
            assert!(snapshots.is_current_for_request(snapshot, session.request().id));
            assert!(
                driver
                    .validate_current_disk_diagnostics(session.id(), &snapshots)
                    .is_err()
            );
        }
        // The immutable point-in-time index does not turn into a publication token.
        assert!(index.unwrap().is_empty());
    }

    let fixture = Fixture::new(b"definition\nend;\n");
    let ids = InMemorySessionIdAllocator::new();
    let snapshots = SnapshotRegistry::new();
    let baseline = fixture.submit(&ids, &snapshots);
    let snapshot = baseline.session.captured().snapshot().id;
    let owner = publisher(snapshot, usize::MAX, &source_task(&baseline).unit);
    allow_frontend(&owner, &source_task(&baseline).unit);
    let mut builder = PhaseRegistryBuilder::new();
    builder.register_source_load();
    builder.register_frontend(vec![]);
    let mut driver =
        CompilerDriver::new(builder.build().unwrap()).with_output_publisher(owner.clone());
    let (request, input) = fixture.submit_request(vec![], vec![]);
    let legacy = driver
        .submit(request, &ids, &snapshots, input, Default::default())
        .unwrap();
    let stored = driver.session(legacy.session.id()).unwrap();
    assert_eq!(stored, &legacy.session);
    assert_eq!(stored.captured().snapshot().id, snapshot);
    let versions = &stored.captured().snapshot().source_versions;
    assert!(!versions.is_empty());
    assert!(
        versions
            .iter()
            .all(|version| version.origin == SourceOrigin::Disk)
    );
    assert_eq!(
        stored.state(),
        BuildSessionState::Finished(BuildSessionOutcome::Blocked)
    );
    assert_eq!(
        legacy.publication_decision,
        mizar_driver::request::PublicationDecision::Current
    );
    assert!(snapshots.is_current_for_request(snapshot, stored.request().id));
    assert!(owner.validate_current_snapshot(snapshot).is_ok());
    let results = &legacy.scheduler_run.as_ref().unwrap().phase_results;
    assert_eq!(results.len(), 2);
    assert!(
        results
            .values()
            .flatten()
            .all(|result| result.status == PhaseStatus::Complete)
    );
    assert!(
        driver
            .validate_current_disk_diagnostics(stored.id(), &snapshots)
            .is_err()
    );
}

#[test]
fn current_disk_diagnostic_submission_preserves_captured_precondition_errors() {
    let fixture = Fixture::new(b"definition\nend;\n");
    let ids = InMemorySessionIdAllocator::new();
    let snapshots = SnapshotRegistry::new();
    let (mut draft, _) = fixture.submit_request(vec![], vec![]);
    draft.source_inputs.versions.clear();
    let session = draft
        .capture_sources(
            &ids,
            &snapshots,
            vec![(
                DiskSourceLoader::new(fixture.root.join("alpha")),
                SourceInput {
                    package_id: fixture.version.package_id.clone(),
                    module_path: fixture.version.module_path.clone(),
                    normalized_path: fixture.version.normalized_path.clone(),
                    edition: fixture.version.edition.clone(),
                    origin: SourceOriginInput::Disk {
                        path: "src/main.miz".into(),
                    },
                },
            )],
        )
        .unwrap();
    for mode in ["request", "state", "duplicate", "legacy"] {
        let selected = if mode == "legacy" {
            fixture
                .submit_request(vec![], vec![])
                .0
                .allocate(&ids)
                .unwrap()
                .capture_snapshot(&snapshots)
                .unwrap()
        } else {
            let mut selected = session.clone();
            if mode == "state" {
                selected.cancel();
            }
            selected
        };
        let invalid_registry = SnapshotRegistry::new();
        let registry = if mode == "request" {
            &invalid_registry
        } else {
            &snapshots
        };
        let mut original = CompilerDriver::new(source_registry());
        let mut indexed = CompilerDriver::new(source_registry());
        if mode == "duplicate" {
            let (_, input) = fixture.submit_request(vec![], vec![]);
            original
                .submit_captured(selected.clone(), &ids, registry, input, Default::default())
                .unwrap();
            let (_, input) = fixture.submit_request(vec![], vec![]);
            indexed
                .submit_captured(selected.clone(), &ids, registry, input, Default::default())
                .unwrap();
        }
        let (_, input) = fixture.submit_request(vec![], vec![]);
        let expected = original
            .submit_captured(selected.clone(), &ids, registry, input, Default::default())
            .unwrap_err();
        let (_, input) = fixture.submit_request(vec![], vec![]);
        let actual = indexed
            .submit_captured(
                selected,
                &ids,
                registry,
                input,
                SubmitOptions {
                    diagnostic_index: Some(DiagnosticIndexMode::Disk),
                    ..Default::default()
                },
            )
            .map(|mut submission| {
                let index = submission.diagnostic_index.take();
                (submission, index)
            })
            .unwrap_err();
        assert_eq!(actual, expected);
        assert!(matches!(
            actual,
            DriverSubmitError::InvalidCapturedSession { .. }
        ));
    }
}

#[test]
fn current_native_diagnostic_index_preserves_open_and_mixed_original_runs() {
    use mizar_diagnostics::{
        aggregator::BuildDiagnosticIndex, failure_record::DiagnosticFreshness,
    };
    for mode in ["clean", "fatal", "mixed"] {
        let raw = if mode == "clean" {
            "\u{feff}definition\r\nend;\r\n"
        } else {
            "\u{feff}end\r\n"
        };
        let fixture = Fixture::new(raw.as_bytes());
        let ids = InMemorySessionIdAllocator::new();
        let snapshots = SnapshotRegistry::new();
        let (mut draft, _) = fixture.submit_request(vec![], vec![]);
        draft.source_inputs.versions.clear();
        let mut descriptors = vec![SourceInput {
            package_id: fixture.version.package_id.clone(),
            module_path: fixture.version.module_path.clone(),
            normalized_path: fixture.version.normalized_path.clone(),
            edition: fixture.version.edition.clone(),
            origin: SourceOriginInput::OpenBuffer {
                uri: format!(
                    "file://{}",
                    fixture.root.join("alpha/src/main.miz").display()
                ),
                expected_version: 7,
                actual_version: 7,
                text: raw.into(),
            },
        }];
        if mode == "mixed" {
            fs::write(
                fixture.root.join("alpha/src/leaf.miz"),
                "\u{feff}import mml.no_such;\r\ndefinition\r\nend;\r\n",
            )
            .unwrap();
            descriptors.push(SourceInput {
                package_id: PackageId::new("alpha"),
                module_path: ModulePath::new("leaf"),
                normalized_path: normalize_path(
                    &fixture.root.join("alpha"),
                    Path::new("src/leaf.miz"),
                )
                .unwrap(),
                edition: Edition::new("2025"),
                origin: SourceOriginInput::Disk {
                    path: "src/leaf.miz".into(),
                },
            });
        }
        let loader = DiskSourceLoader::new(fixture.root.join("alpha"));
        let originals = descriptors
            .iter()
            .map(|descriptor| {
                mizar_session::SourceLoader::load(
                    &loader,
                    snapshot_id(0x51),
                    descriptor.clone(),
                    &InMemorySessionIdAllocator::new(),
                )
                .unwrap()
            })
            .collect::<Vec<_>>();
        let session = draft
            .capture_sources(
                &ids,
                &snapshots,
                descriptors
                    .iter()
                    .cloned()
                    .map(|descriptor| (loader.clone(), descriptor))
                    .collect(),
            )
            .unwrap();
        let snapshot = session.captured().snapshot().id;
        for descriptor in &descriptors {
            let path = fixture
                .root
                .join("alpha")
                .join(format!("src/{}.miz", descriptor.module_path.as_str()));
            fs::write(&path, [0xff]).unwrap();
            fs::remove_file(path).unwrap();
        }
        let mut ordinary = None;
        for indexed in [false, true] {
            let unit = WorkUnit::Module {
                module: mizar_build::module_index::ModuleId::new(
                    PackageId::new("alpha"),
                    ModulePath::new("main"),
                ),
            };
            let owner = publisher(snapshot, 0, &unit);
            for descriptor in &descriptors {
                let unit = WorkUnit::Module {
                    module: mizar_build::module_index::ModuleId::new(
                        descriptor.package_id.clone(),
                        descriptor.module_path.clone(),
                    ),
                };
                owner.allow_work_unit(AllowedWorkUnit::new(
                    IrPipelinePhase::new("SourceLoad"),
                    OutputKind::new("SourceUnit"),
                    IrWorkUnit::new(format!(
                        "{:?}:{:?}",
                        descriptor.package_id.as_str(),
                        descriptor.module_path.as_str()
                    )),
                ));
                allow_frontend(&owner, &unit);
            }
            let mut builder = PhaseRegistryBuilder::new();
            builder.register_source_load();
            builder.register_frontend(vec![]);
            let mut driver =
                CompilerDriver::new(builder.build().unwrap()).with_output_publisher(owner.clone());
            let (_, mut input) = fixture.submit_request(vec![], vec![]);
            if mode == "mixed" {
                input.source_layout = StaticSourceLayout::new(vec![WorkspaceSourcePackage {
                    package_id: PackageId::new("alpha"),
                    files: vec![
                        WorkspaceSourceFile::new("src/main.miz", "main.miz"),
                        WorkspaceSourceFile::new("src/leaf.miz", "leaf.miz"),
                    ],
                }]);
            }
            let (submission, index) = if indexed {
                driver
                    .submit_captured(
                        session.clone(),
                        &ids,
                        &snapshots,
                        input,
                        SubmitOptions {
                            diagnostic_index: Some(DiagnosticIndexMode::Native),
                            ..Default::default()
                        },
                    )
                    .map(|mut submission| {
                        let index = submission.diagnostic_index.take();
                        (submission, index)
                    })
                    .unwrap()
            } else {
                (
                    driver
                        .submit_captured(
                            session.clone(),
                            &ids,
                            &snapshots,
                            input,
                            Default::default(),
                        )
                        .unwrap(),
                    None,
                )
            };
            let run = submission.scheduler_run.as_ref().unwrap();
            assert_eq!(
                submission.session.state(),
                BuildSessionState::Finished(if mode == "clean" {
                    BuildSessionOutcome::Blocked
                } else {
                    BuildSessionOutcome::Failed
                })
            );
            let mut sources = Vec::new();
            for (descriptor, expected) in descriptors.iter().zip(&originals) {
                let unit = WorkUnit::Module {
                    module: mizar_build::module_index::ModuleId::new(
                        descriptor.package_id.clone(),
                        descriptor.module_path.clone(),
                    ),
                };
                let tasks = submission.task_graph.as_ref().unwrap().tasks();
                let task = tasks
                    .iter()
                    .find(|task| task.kind == TaskKind::SourceLoad && task.unit == unit)
                    .unwrap();
                let result = &run.phase_results[&task.id][0];
                assert_eq!(result.status, PhaseStatus::Complete);
                assert!(result.diagnostics.is_empty());
                let source = owner
                    .storage()
                    .get(
                        &owner
                            .storage()
                            .typed_handle::<SourceUnit>(
                                &result.output_refs[0],
                                &OutputKind::new("SourceUnit"),
                            )
                            .unwrap(),
                    )
                    .unwrap();
                let version = session
                    .captured()
                    .snapshot()
                    .source_versions
                    .iter()
                    .find(|version| version.module_path == descriptor.module_path)
                    .unwrap();
                assert_eq!(source.source_id, version.source_id);
                assert_eq!(source.source_hash, version.source_hash);
                assert_eq!(source.origin, version.origin);
                assert_eq!(source.source_text, expected.text);
                assert_eq!(
                    source.line_map,
                    LineMap::new(source.source_id, &expected.text)
                );
                let map = source.loading_map.as_ref().unwrap();
                assert_eq!(map.source_id, source.source_id);
                assert_eq!(map.loaded_text_hash, source.source_hash);
                assert_eq!(map.loaded_text_len, source.source_text.len());
                assert_eq!(map.origin, expected.loading_map.as_ref().unwrap().origin);
                assert_eq!(
                    map.segments,
                    expected.loading_map.as_ref().unwrap().segments
                );
                assert!(map.segments.iter().any(|segment| matches!(
                    segment,
                    mizar_session::LoadingMapSegment::RemovedLeadingBom { .. }
                )));
                assert!(map.segments.iter().any(|segment| matches!(
                    segment,
                    mizar_session::LoadingMapSegment::NormalizedNewline { .. }
                )));
                let dispatch = PhaseInput::new(
                    unit.clone(),
                    PhaseDispatchInputBundle::without_parent_outputs(
                        snapshot,
                        SourceUnitCacheKey::from_source(&source).stable_hash(),
                        vec![],
                    ),
                );
                for phase in [PipelinePhase::SourceLoad, PipelinePhase::Frontend] {
                    assert!(matches!(
                        driver
                            .registry()
                            .cache_key_for_phase(phase, &dispatch)
                            .unwrap()
                            .intent,
                        PhaseCacheIntent::NoKey { .. }
                    ));
                }
                let frontend = tasks
                    .iter()
                    .find(|task| task.kind == TaskKind::Frontend && task.unit == unit)
                    .unwrap();
                assert_eq!(
                    run.phase_results[&frontend.id][0].status,
                    if mode == "clean" {
                        PhaseStatus::Complete
                    } else if descriptor.module_path.as_str() == "leaf" {
                        PhaseStatus::Recoverable
                    } else {
                        PhaseStatus::Fatal
                    }
                );
                sources.push(source);
            }
            if indexed {
                assert_eq!(&submission, ordinary.as_ref().unwrap());
                assert_eq!(
                    driver.validate_current_native_diagnostics(session.id(), &snapshots),
                    Ok(())
                );
                assert!(
                    driver
                        .validate_current_disk_diagnostics(session.id(), &snapshots)
                        .is_err()
                );
                let index = index.unwrap();
                assert_eq!(
                    index,
                    BuildDiagnosticIndex::from_batches(
                        snapshot,
                        run.phase_results
                            .values()
                            .flatten()
                            .flat_map(|result| result.diagnostics.clone())
                            .collect()
                    )
                    .unwrap()
                );
                assert_eq!(index.snapshot(), snapshot);
                assert!(index.obsolete_drafts().is_empty());
                assert_eq!(index.is_empty(), mode == "clean");
                for source in sources {
                    let records = index.records().iter().filter(|record| matches!(record.primary_location(), DiagnosticPrimaryLocation::Span(span) if span.range().source_id == source.source_id)).collect::<Vec<_>>();
                    let codes = records
                        .iter()
                        .map(|record| record.code().number())
                        .collect::<Vec<_>>();
                    if mode == "clean" {
                        assert!(codes.is_empty());
                    } else if source.module_path.as_str() == "main" {
                        assert_eq!(codes, vec![33, 52]);
                    } else {
                        assert!(codes.contains(&22));
                        assert!(codes.contains(&220));
                    }
                    for record in records {
                        assert_eq!(record.handle().snapshot, snapshot);
                        assert_eq!(index.record_by_id(record.handle().id), Some(record));
                        assert!(
                            index
                                .handles_for_source(source.source_id)
                                .unwrap()
                                .contains(&record.handle())
                        );
                        assert_eq!(
                            record.freshness(),
                            &DiagnosticFreshness::Current {
                                source_snapshot: snapshot
                            }
                        );
                        assert_eq!(
                            record.phase(),
                            if record.code().number() >= 220 {
                                DiagnosticPhase::Resolver
                            } else {
                                DiagnosticPhase::Frontend
                            }
                        );
                        let DiagnosticPrimaryLocation::Span(span) = record.primary_location()
                        else {
                            unreachable!()
                        };
                        assert!(span.range().start <= span.range().end);
                        assert!(span.range().end <= source.source_text.len());
                        if source.module_path.as_str() == "main" {
                            assert_eq!((span.range().start, span.range().end), (0, 3));
                        }
                    }
                }
            } else {
                ordinary = Some(submission);
            }
        }
    }
}

#[test]
fn current_native_diagnostic_guard_rejects_generated_and_superseded_open_sessions() {
    for mode in ["generated", "lane", "request"] {
        let fixture = Fixture::new(b"definition\nend;\n");
        let ids = InMemorySessionIdAllocator::new();
        let snapshots = SnapshotRegistry::new();
        let (mut draft, input) = fixture.submit_request(vec![], vec![]);
        draft.source_inputs.versions.clear();
        let descriptor = SourceInput {
            package_id: fixture.version.package_id.clone(),
            module_path: fixture.version.module_path.clone(),
            normalized_path: fixture.version.normalized_path.clone(),
            edition: fixture.version.edition.clone(),
            origin: if mode == "generated" {
                SourceOriginInput::Generated {
                    generator: mizar_session::GeneratedSourceKind::new("native-index-test"),
                    text: "definition\nend;\n".into(),
                    anchor: None,
                }
            } else {
                SourceOriginInput::OpenBuffer {
                    uri: format!(
                        "file://{}",
                        fixture.root.join("alpha/src/main.miz").display()
                    ),
                    expected_version: 7,
                    actual_version: 7,
                    text: "definition\nend;\n".into(),
                }
            },
        };
        let loader = DiskSourceLoader::new(fixture.root.join("alpha"));
        let session = draft
            .clone()
            .capture_sources(&ids, &snapshots, vec![(loader.clone(), descriptor.clone())])
            .unwrap();
        let snapshot = session.captured().snapshot().id;
        let unit = WorkUnit::Module {
            module: mizar_build::module_index::ModuleId::new(
                PackageId::new("alpha"),
                ModulePath::new("main"),
            ),
        };
        let owner = publisher(snapshot, 0, &unit);
        allow_frontend(&owner, &unit);
        let mut builder = PhaseRegistryBuilder::new();
        builder.register_source_load();
        builder.register_frontend(vec![]);
        let mut driver =
            CompilerDriver::new(builder.build().unwrap()).with_output_publisher(owner.clone());
        assert!(
            driver
                .validate_current_native_diagnostics(session.id(), &snapshots)
                .is_err()
        );
        let (submission, index) = driver
            .submit_captured(
                session.clone(),
                &ids,
                &snapshots,
                input,
                SubmitOptions {
                    diagnostic_index: Some(DiagnosticIndexMode::Native),
                    ..Default::default()
                },
            )
            .map(|mut submission| {
                let index = submission.diagnostic_index.take();
                (submission, index)
            })
            .unwrap();
        assert_eq!(
            submission.session.state(),
            BuildSessionState::Finished(BuildSessionOutcome::Blocked)
        );
        assert_eq!(
            submission.publication_decision,
            mizar_driver::request::PublicationDecision::Current
        );
        assert!(snapshots.is_current_for_request(snapshot, session.request().id));
        assert!(owner.validate_current_snapshot(snapshot).is_ok());
        assert_eq!(index.is_some(), mode != "generated");
        assert_eq!(
            driver
                .validate_current_native_diagnostics(session.id(), &snapshots)
                .is_ok(),
            mode != "generated"
        );
        assert!(
            driver
                .validate_current_disk_diagnostics(session.id(), &snapshots)
                .is_err()
        );
        if mode == "generated" {
            assert!(matches!(
                submission.session.captured().snapshot().source_versions[0].origin,
                SourceOrigin::Generated { .. }
            ));
            let mut builder = PhaseRegistryBuilder::new();
            builder.register_source_load();
            builder.register_frontend(vec![]);
            let mut ordinary =
                CompilerDriver::new(builder.build().unwrap()).with_output_publisher(owner.clone());
            let (_, input) = fixture.submit_request(vec![], vec![]);
            assert_eq!(
                submission,
                ordinary
                    .submit_captured(session.clone(), &ids, &snapshots, input, Default::default())
                    .unwrap()
            );
            continue;
        }
        let mut replacement = descriptor;
        replacement.origin = SourceOriginInput::OpenBuffer {
            uri: format!(
                "file://{}",
                fixture.root.join("alpha/src/main.miz").display()
            ),
            expected_version: 8,
            actual_version: 8,
            text: if mode == "lane" {
                "definition\nend;\n"
            } else {
                "end"
            }
            .into(),
        };
        if mode == "lane" {
            draft.generation = BuildRequestGeneration::new(1);
            let next = draft
                .capture_sources(&ids, &snapshots, vec![(loader, replacement)])
                .unwrap();
            assert_eq!(next.captured().snapshot().id, snapshot);
            assert_ne!(
                next.captured().snapshot().source_versions,
                session.captured().snapshot().source_versions
            );
            let fresh = publisher(snapshot, 0, &unit);
            allow_frontend(&fresh, &unit);
            driver = driver.with_output_publisher(fresh.clone());
            let (_, input) = fixture.submit_request(vec![], vec![]);
            let (_, next_index) = driver
                .submit_captured(
                    next.clone(),
                    &ids,
                    &snapshots,
                    input,
                    SubmitOptions {
                        diagnostic_index: Some(DiagnosticIndexMode::Native),
                        ..Default::default()
                    },
                )
                .map(|mut submission| {
                    let index = submission.diagnostic_index.take();
                    (submission, index)
                })
                .unwrap();
            assert!(next_index.is_some());
            assert_eq!(
                driver.validate_current_native_diagnostics(next.id(), &snapshots),
                Ok(())
            );
            assert!(snapshots.is_current_for_request(snapshot, session.request().id));
            assert!(fresh.validate_current_snapshot(snapshot).is_ok());
        } else {
            let request = session.request();
            let (next, _, _) = snapshots
                .load_snapshot(
                    request.id,
                    (
                        request.workspace_root.clone(),
                        request.dependency_inputs.artifacts.clone(),
                        request.dependency_inputs.lockfile_hash,
                        request.dependency_inputs.toolchain.clone(),
                        request.verifier_config.hash,
                    ),
                    vec![(loader, replacement)],
                )
                .unwrap();
            assert_ne!(next.id, snapshot);
            assert!(!snapshots.is_current_for_request(snapshot, request.id));
            assert!(owner.validate_current_snapshot(snapshot).is_ok());
        }
        assert!(
            driver
                .validate_current_native_diagnostics(session.id(), &snapshots)
                .is_err()
        );
        assert!(index.unwrap().is_empty());
    }
}

#[test]
fn current_native_diagnostic_submission_preserves_captured_precondition_errors() {
    let fixture = Fixture::new(b"definition\nend;\n");
    let ids = InMemorySessionIdAllocator::new();
    let snapshots = SnapshotRegistry::new();
    let (mut draft, _) = fixture.submit_request(vec![], vec![]);
    draft.source_inputs.versions.clear();
    let session = draft
        .capture_sources(
            &ids,
            &snapshots,
            vec![(
                DiskSourceLoader::new(fixture.root.join("alpha")),
                SourceInput {
                    package_id: fixture.version.package_id.clone(),
                    module_path: fixture.version.module_path.clone(),
                    normalized_path: fixture.version.normalized_path.clone(),
                    edition: fixture.version.edition.clone(),
                    origin: SourceOriginInput::OpenBuffer {
                        uri: format!(
                            "file://{}",
                            fixture.root.join("alpha/src/main.miz").display()
                        ),
                        expected_version: 7,
                        actual_version: 7,
                        text: "definition\nend;\n".into(),
                    },
                },
            )],
        )
        .unwrap();
    let invalid_registry = SnapshotRegistry::new();
    let mut original = CompilerDriver::new(source_registry());
    let mut indexed = CompilerDriver::new(source_registry());
    let (_, input) = fixture.submit_request(vec![], vec![]);
    let expected = original
        .submit_captured(
            session.clone(),
            &ids,
            &invalid_registry,
            input,
            Default::default(),
        )
        .unwrap_err();
    let (_, input) = fixture.submit_request(vec![], vec![]);
    let actual = indexed
        .submit_captured(
            session,
            &ids,
            &invalid_registry,
            input,
            SubmitOptions {
                diagnostic_index: Some(DiagnosticIndexMode::Native),
                ..Default::default()
            },
        )
        .map(|mut submission| {
            let index = submission.diagnostic_index.take();
            (submission, index)
        })
        .unwrap_err();
    assert_eq!(actual, expected);
    assert!(matches!(
        actual,
        DriverSubmitError::InvalidCapturedSession { .. }
    ));
}

#[test]
fn current_native_module_inputs_complete_retained_theorems() {
    let single = "theorem T: for X being set holds X = X proof let X be set; thus X = X; end;";
    for (text, count) in [
        (single.to_owned(), 1),
        (
            format!("{single} {}", single.replace("theorem T:", "theorem U:")),
            2,
        ),
    ] {
        let fixture = Fixture::new(text.as_bytes());
        let ids = InMemorySessionIdAllocator::new();
        let snapshots = SnapshotRegistry::new();
        let (_, submission, _, _, _) =
            native_disk_frontend_record_submission(&fixture, &ids, &snapshots, usize::MAX);
        let (inputs, _) = native_disk_lookup_context(&submission, &ids);
        let source = inputs.snapshot.source_versions[0].source_id;
        let mut lanes = mizar_driver::request::DriverLanes::default();
        assert!(lanes.mark_current(&submission.session));
        fs::remove_file(fixture.root.join("alpha/src/main.miz")).unwrap();
        let policy = mizar_proof::policy::VerifierPolicy::development();
        let observation = inputs
            .current_native_module_inputs(&submission.session, &snapshots, &lanes, source, &policy)
            .unwrap();
        let footprint = observation.footprint();
        assert!(footprint.is_complete());
        assert!(footprint.incomplete_reasons().is_empty());
        assert_eq!(footprint.contract_dependencies().unwrap().len(), count);
        assert_eq!(footprint.definition_dependencies(), Some([].as_slice()));
        assert_eq!(footprint.execution_dependencies(), Some([].as_slice()));
        assert!(footprint.implementation_hash().is_some());
        let repeated = inputs
            .current_native_module_inputs(&submission.session, &snapshots, &lanes, source, &policy)
            .unwrap();
        assert!(repeated.invalidation_reasons(&observation).is_empty());
    }
}

#[test]
fn scoped_policy_setup_uses_a_current_cargo_and_protected_native_capture() {
    let theorem = "theorem T: for X being set holds X = X proof let X be set; thus X = X; end;";
    let fixture =
        ScopedCargoPolicyFixture::new(theorem, "", "optional_checks=true", BuildTargets::default());
    let policy = fixture.policy(None, &[]).unwrap();
    assert_eq!(policy.profile_id(), "dev");
    assert!(!policy.require_kernel_certificates());
    assert_eq!(policy.optional_checks(), Some(true));
    assert!(policy.effective_context().is_some());
}

struct ScopedCargoPolicyFixture {
    fixture: Fixture,
    ids: InMemorySessionIdAllocator,
    snapshots: SnapshotRegistry<InMemorySessionIdAllocator>,
    submission: mizar_driver::driver::BuildSubmission,
    lanes: mizar_driver::request::DriverLanes,
}

impl ScopedCargoPolicyFixture {
    fn new(
        theorem: &str,
        workspace_settings: &str,
        package_settings: &str,
        targets: BuildTargets,
    ) -> Self {
        let fixture = Fixture::new(theorem.as_bytes());
        fs::write(
            fixture.root.join("Cargo.toml"),
            "[workspace]\nmembers=['alpha','foundation']\n\
             [workspace.metadata.mizar]\n",
        )
        .unwrap();
        let workspace_manifest = fs::read_to_string(fixture.root.join("Cargo.toml")).unwrap();
        fs::write(
            fixture.root.join("Cargo.toml"),
            format!("{workspace_manifest}{workspace_settings}\n"),
        )
        .unwrap();
        fs::write(
            fixture.root.join("alpha/Cargo.toml"),
            format!(
                "[package]\nname='alpha'\nversion='0.1.0'\nedition='2024'\n\
                 [dependencies]\nfoundation={{path='../foundation'}}\n\
                 [package.metadata.mizar]\nedition='2025'\n{package_settings}\n"
            ),
        )
        .unwrap();
        fs::write(fixture.root.join("alpha/src/lib.rs"), "").unwrap();
        fs::create_dir_all(fixture.root.join("foundation/src")).unwrap();
        fs::write(
            fixture.root.join("foundation/Cargo.toml"),
            "[package]\nname='foundation'\nversion='0.1.0'\nedition='2024'\n\
             [package.metadata.mizar]\nedition='2025'\n\
             [package.metadata.mizar.profile.dev.assumptions]\n\
             allow=[{identity='dependency-claim', fingerprint='dependency-hash'}]\n",
        )
        .unwrap();
        fs::write(fixture.root.join("foundation/src/lib.rs"), "").unwrap();
        Self::capture(fixture, targets)
    }

    fn capture(fixture: Fixture, targets: BuildTargets) -> Self {
        use mizar_build::planner::{lockfile_content_hash, read_active_workspace_config};

        let lock = std::process::Command::new(env!("CARGO"))
            .current_dir(&fixture.root)
            .args(["generate-lockfile", "--offline"])
            .output()
            .unwrap();
        assert!(
            lock.status.success(),
            "{}",
            String::from_utf8_lossy(&lock.stderr)
        );

        let (mut draft, mut input) = fixture.submit_request(vec![], vec![]);
        input.lockfile = parse_lockfile(
            "schema_version = 1\ntoolchain_version = '1.2.3'\n\
             [[package]]\nname='alpha'\nversion='0.1.0'\n\
             source={kind='workspace', path='alpha'}\ndependencies=[]\n",
        )
        .unwrap();
        let plan = produce_build_plan(
            input.plan_request.clone(),
            input.workspace_packages.clone(),
            input.lockfile.clone(),
        )
        .unwrap();
        draft.targets = targets;
        draft.source_inputs.versions.clear();
        draft.dependency_inputs.lockfile_hash = lockfile_content_hash(&plan.lockfile);
        draft.verifier_config =
            VerifierConfigInput::new(read_active_workspace_config(&plan).unwrap().0);
        let descriptor = SourceInput {
            package_id: fixture.version.package_id.clone(),
            module_path: fixture.version.module_path.clone(),
            normalized_path: fixture.version.normalized_path.clone(),
            edition: fixture.version.edition.clone(),
            origin: SourceOriginInput::Disk {
                path: "src/main.miz".into(),
            },
        };
        let ids = InMemorySessionIdAllocator::new();
        let snapshots = SnapshotRegistry::new();
        let session = draft
            .capture_sources(
                &ids,
                &snapshots,
                vec![(
                    DiskSourceLoader::new(fixture.root.join("alpha")),
                    descriptor,
                )],
            )
            .unwrap();
        let submission = CompilerDriver::new(source_registry())
            .submit_captured(session, &ids, &snapshots, input, Default::default())
            .unwrap();
        let mut lanes = mizar_driver::request::DriverLanes::default();
        assert!(lanes.mark_current(&submission.session));
        Self {
            fixture,
            ids,
            snapshots,
            submission,
            lanes,
        }
    }

    fn policy(
        &self,
        consumer: Option<&mizar_proof::policy::VerifierPolicy>,
        targets: &[mizar_resolve::resolved_ast::SymbolId],
    ) -> Result<mizar_proof::policy::VerifierPolicy, String> {
        let (inputs, _) = native_disk_lookup_context(&self.submission, &self.ids);
        inputs.current_native_module_policy(
            &self.submission.session,
            &self.snapshots,
            &self.lanes,
            inputs.snapshot.source_versions[0].source_id,
            consumer,
            targets,
        )
    }

    fn exported_theorem_targets(&self) -> Vec<mizar_resolve::resolved_ast::SymbolId> {
        use mizar_frontend::{
            orchestration::Frontend,
            source::{FrontendSourceLoader, source_unit_from_loaded},
        };

        let (inputs, _) = native_disk_lookup_context(&self.submission, &self.ids);
        let (_, loaded, _) = &inputs.captured.unwrap().native_sources().unwrap()[0];
        let source = source_unit_from_loaded(
            loaded.clone(),
            PathBuf::from(loaded.normalized_path.as_str()),
        );
        let frontend = Frontend::new(
            FrontendSourceLoader::new(DiskSourceLoader::new(self.fixture.root.join("alpha"))),
            inputs.dependency_lexical_provider(&[]),
            MizarParserSeam,
        )
        .run_loaded(source)
        .unwrap();
        let ast = frontend.ast.as_ref().expect("theorem source parses");
        let packages = mizar_build::planner::read_active_workspace_config(inputs.build_plan)
            .unwrap()
            .1
            .unwrap();
        let root = fs::canonicalize(self.fixture.root.join("alpha")).unwrap();
        let package = packages
            .values()
            .find(|package| package.root == root)
            .unwrap();
        let module = ResolverModuleId::new(package.package_id.clone(), ModulePath::new("main"));
        let (arena, env) =
            mizar_resolve::symbols::source_theorem_module_original_inputs(ast, &module)
                .unwrap()
                .expect("fixture has a theorem module");
        let (scope, labels, resolved) =
            mizar_resolve::symbols::source_proof_inputs(&arena, &env).unwrap();
        let (_, _, typed, _) =
            mizar_checker::type_checker::check_source_theorem_metadata(&arena, &env, &scope)
                .unwrap();
        let check =
            mizar_checker::type_checker::SourceVariableSemanticsChecker::check_theorem_skeletons(
                &arena, &typed, &scope, &env, &labels, &resolved, None,
            )
            .unwrap();
        check
            .owners()
            .iter()
            .filter_map(|(owner, _)| {
                env.symbols()
                    .get(&owner.symbol)
                    .filter(|entry| {
                        entry.visibility() == mizar_resolve::env::Visibility::Public
                            && entry.export_status() == mizar_resolve::env::ExportStatus::Exported
                    })
                    .map(|_| owner.symbol.clone())
            })
            .collect::<Vec<_>>()
    }

    fn claim(
        &self,
        policy: &mizar_proof::policy::VerifierPolicy,
    ) -> Result<mizar_proof::claim::EvaluatedClaimClosure, String> {
        let (inputs, _) = native_disk_lookup_context(&self.submission, &self.ids);
        inputs.current_native_module_claim_closure(
            &self.submission.session,
            &self.snapshots,
            &self.lanes,
            inputs.snapshot.source_versions[0].source_id,
            policy,
        )
    }
}

#[test]
fn current_claim_approval_refuses_changed_cargo_version_and_source() {
    let theorem = "assumed theorem T: for X being set holds X = X;";
    let mut accepted = Vec::new();
    for change in ["version", "source"] {
        let original = ScopedCargoPolicyFixture::new(theorem, "", "", BuildTargets::default());
        let dev = original
            .claim(&original.policy(None, &[]).unwrap())
            .unwrap();
        let approval = dev.record().decisions[0].assumptions[0].clone();
        let consumer = mizar_proof::policy::VerifierPolicy::development()
            .with_profile_id("publish")
            .with_claim_allowances(vec![approval]);
        let exact = original.policy(Some(&consumer), &[]).unwrap();
        assert_eq!(
            original.claim(&exact).unwrap().record().decisions[0].disposition,
            "conditional"
        );
        let changed = if change == "version" {
            let manifest = original.fixture.root.join("alpha/Cargo.toml");
            let text = fs::read_to_string(&manifest).unwrap();
            fs::write(
                &manifest,
                text.replace("version='0.1.0'", "version='0.2.0'"),
            )
            .unwrap();
            ScopedCargoPolicyFixture::capture(original.fixture, BuildTargets::default())
        } else {
            let other = ScopedCargoPolicyFixture::new(theorem, "", "", BuildTargets::default());
            ScopedCargoPolicyFixture::capture(other.fixture, BuildTargets::default())
        };
        let result = changed
            .policy(Some(&consumer), &[])
            .and_then(|policy| changed.claim(&policy));
        if let Ok(closure) = result {
            accepted.push((change, closure.record().decisions[0].disposition.clone()));
        }
        let current = changed.claim(&changed.policy(None, &[]).unwrap()).unwrap();
        assert_ne!(
            current.record().package_id,
            dev.record().package_id,
            "{change}"
        );
        let fresh = consumer
            .clone()
            .with_claim_allowances(current.record().decisions[0].assumptions.clone());
        let fresh = changed.policy(Some(&fresh), &[]).unwrap();
        assert_eq!(
            changed.claim(&fresh).unwrap().record().decisions[0].disposition,
            "conditional",
            "{change}"
        );
    }
    assert!(
        accepted.is_empty(),
        "foreign approvals accepted: {accepted:?}"
    );
}

#[test]
fn current_claim_real_assumption_accepts_exact_scoped_consumer_approval() {
    let theorem = "assumed theorem T: for X being set holds X = X;";
    let fixture = ScopedCargoPolicyFixture::new(theorem, "", "", BuildTargets::default());
    let dev = fixture.claim(&fixture.policy(None, &[]).unwrap()).unwrap();
    assert_eq!(dev.record().decisions[0].disposition, "conditional");
    assert_eq!(dev.record().decisions[0].assumptions.len(), 1);
    assert!(
        dev.record()
            .records
            .iter()
            .all(|record| record.evidence_hash.is_none())
    );
    let approval = dev.record().decisions[0].assumptions[0].clone();
    let strict = mizar_proof::policy::VerifierPolicy::development().with_profile_id("publish");
    let strict = fixture.policy(Some(&strict), &[]).unwrap();
    assert_eq!(
        fixture.claim(&strict).unwrap().record().decisions[0].disposition,
        "no_claim"
    );

    let allowance = format!(
        "allow=[{{identity={:?},fingerprint={:?}}}]",
        approval.0, approval.1
    );
    for (path, scope) in [("Cargo.toml", "workspace"), ("alpha/Cargo.toml", "package")] {
        let path = fixture.fixture.root.join(path);
        let text = fs::read_to_string(&path).unwrap();
        fs::write(
            path,
            format!("{text}\n[{scope}.metadata.mizar.profile.publish.assumptions]\n{allowance}\n"),
        )
        .unwrap();
    }
    let approved = ScopedCargoPolicyFixture::capture(fixture.fixture, BuildTargets::default());
    let consumer = mizar_proof::policy::VerifierPolicy::development().with_profile_id("publish");
    let policy = approved.policy(Some(&consumer), &[]).unwrap();
    assert_eq!(policy.claim_allowances(), &[approval]);
    let closure = approved.claim(&policy).unwrap();
    assert_eq!(closure.record().decisions[0].disposition, "conditional");
    assert!(closure.record().decisions[0].unfinished.is_empty());
}

#[test]
fn current_claim_allowances_refuse_stale_unknown_duplicate_and_dependency_authority() {
    let theorem = "assumed theorem T: for X being set holds X = X;";
    let mut fixture = ScopedCargoPolicyFixture::new(theorem, "", "", BuildTargets::default());
    let dev = fixture.claim(&fixture.policy(None, &[]).unwrap()).unwrap();
    let approval = dev.record().decisions[0].assumptions[0].clone();
    let publish = mizar_proof::policy::VerifierPolicy::development().with_profile_id("publish");
    let exact = publish
        .clone()
        .with_claim_allowances(vec![approval.clone()]);
    let exact_policy = fixture.policy(Some(&exact), &[]).unwrap();
    assert_eq!(
        fixture.claim(&exact_policy).unwrap().record().decisions[0].disposition,
        "conditional"
    );
    for allowances in [
        vec![(approval.0.clone(), "00".repeat(32))],
        vec![("unknown declaration".into(), approval.1.clone())],
        vec![approval.clone(), approval.clone()],
    ] {
        assert!(
            fixture
                .policy(
                    Some(&publish.clone().with_claim_allowances(allowances)),
                    &[]
                )
                .is_err()
        );
    }
    let stale = format!(
        "allow=[{{identity={:?},fingerprint={:?}}}]",
        approval.0,
        "00".repeat(32)
    );
    let exact = format!(
        "allow=[{{identity={:?},fingerprint={:?}}}]",
        approval.0, approval.1
    );
    let conflicting = ScopedCargoPolicyFixture::new(
        theorem,
        &format!("[workspace.metadata.mizar.profile.publish.assumptions]\n{exact}"),
        &format!("[package.metadata.mizar.profile.publish.assumptions]\n{stale}"),
        BuildTargets::default(),
    );
    assert!(
        conflicting
            .policy(Some(&publish), &[])
            .unwrap_err()
            .contains("conflicting scoped")
    );

    // Capture an exact approval present only in a dependency's Cargo scope.
    let dependency = fixture.fixture.root.join("foundation/Cargo.toml");
    let original = fs::read_to_string(&dependency).unwrap();
    fs::write(
        &dependency,
        format!("{original}\n[package.metadata.mizar.profile.publish.assumptions]\n{exact}\n"),
    )
    .unwrap();
    let (mut draft, mut input) = fixture.fixture.submit_request(vec![], vec![]);
    draft.generation = mizar_driver::request::BuildRequestGeneration::new(
        fixture.submission.session.request().generation.get() + 1,
    );
    let plan = fixture.submission.build_plan.as_ref().unwrap();
    input.lockfile = plan.lockfile.clone();
    draft.source_inputs.versions.clear();
    draft.dependency_inputs.lockfile_hash =
        mizar_build::planner::lockfile_content_hash(&plan.lockfile);
    draft.verifier_config = VerifierConfigInput::new(
        mizar_build::planner::read_active_workspace_config(plan)
            .unwrap()
            .0,
    );
    let captured = fixture
        .submission
        .session
        .captured()
        .native_sources()
        .unwrap();
    let session = draft
        .capture_sources(
            &fixture.ids,
            &fixture.snapshots,
            vec![(captured[0].0.clone(), captured[0].2.clone())],
        )
        .unwrap();
    fixture.submission = CompilerDriver::new(source_registry())
        .submit_captured(
            session,
            &fixture.ids,
            &fixture.snapshots,
            input,
            Default::default(),
        )
        .unwrap();
    assert!(fixture.lanes.mark_current(&fixture.submission.session));
    let policy = fixture.policy(Some(&publish), &[]).unwrap();
    assert!(policy.claim_allowances().is_empty());
    assert_eq!(
        fixture.claim(&policy).unwrap().record().decisions[0].disposition,
        "no_claim"
    );
}

#[test]
fn current_claim_status_audit_manifest_requires_current_source_and_policy() {
    use mizar_artifact::{
        claim::{CLAIM_CLOSURE_SCHEMA_FAMILY, claim_closure_json},
        manifest::{
            ArtifactManifest, DevelopmentArtifactEntry, ManifestCommitOptions, ManifestProvenance,
            ManifestTransaction, PackageIdentity, current_schema_version,
        },
        module_summary::ModuleSummaryIdentity,
        registration_summary::{ArtifactHashClass, ArtifactHashRef},
        store::{
            PublishedArtifactPath, SchemaVersion, artifact_hash_domain, write_published_artifact,
        },
    };
    for status in ["assumed", "open", "draft"] {
        let source = format!("{status} theorem T: for X being set holds X = X;");
        let fixture = ScopedCargoPolicyFixture::new(&source, "", "", BuildTargets::default());
        let policy = fixture.policy(None, &[]).unwrap();
        let closure = fixture.claim(&policy).unwrap();
        let record = closure.record();
        assert_eq!(
            record.decisions[0].disposition,
            if status == "assumed" {
                "conditional"
            } else {
                "no_claim"
            }
        );
        assert!(
            record
                .records
                .iter()
                .all(|record| record.evidence_hash.is_none())
        );
        if status != "assumed" {
            assert_eq!(record.decisions[0].unfinished, record.targets);
            let target = record
                .records
                .iter()
                .find(|record| record.kind == "guarantee")
                .unwrap();
            let attempt = mizar_proof::policy::VerifierPolicy::development()
                .with_claim_allowances(vec![(target.identity.clone(), target.fingerprint.clone())]);
            assert!(
                fixture.policy(Some(&attempt), &[]).is_err(),
                "an allowance cannot waive an unfinished {status} obligation"
            );
        }
        let (inputs, _) = native_disk_lookup_context(&fixture.submission, &fixture.ids);
        let module = ModuleSummaryIdentity {
            package_id: record.package_id.clone(),
            package_version: Some("0.1.0".into()),
            lockfile_identity: None,
            module_path: "main".into(),
            language_edition: "2025".into(),
        };
        let root = fixture.fixture.root.join("alpha/claim-audit");
        fs::create_dir(&root).unwrap();
        let schema = SchemaVersion::new(1, 0);
        let path = PublishedArtifactPath::new("claims.json").unwrap();
        let write = write_published_artifact(
            &root,
            &path,
            &claim_closure_json(record).unwrap(),
            &artifact_hash_domain(CLAIM_CLOSURE_SCHEMA_FAMILY, schema),
            &[],
        )
        .unwrap();
        let seed = ArtifactManifest {
            schema_version: current_schema_version(),
            package: PackageIdentity {
                package_id: module.package_id.clone(),
                package_version: module.package_version.clone(),
                lockfile_identity: None,
            },
            artifact_root: "claim-audit".into(),
            lockfile_hash: ArtifactHashRef::source_owner_fingerprint(
                "mizar-build/parsed-lock-content/v2",
                inputs.snapshot.lockfile_hash,
            )
            .unwrap(),
            toolchain: inputs.snapshot.toolchain.identity().to_owned(),
            language_edition: "2025".into(),
            verifier_config_hash: ArtifactHashRef::source_owner_fingerprint(
                "mizar-build/package-config-content/v1",
                inputs.snapshot.verifier_config_hash,
            )
            .unwrap(),
            modules: vec![],
            development_artifacts: vec![DevelopmentArtifactEntry {
                kind: CLAIM_CLOSURE_SCHEMA_FAMILY.into(),
                path: path.as_str().into(),
                artifact_hash: Some(ArtifactHashRef::new(
                    ArtifactHashClass::Artifact,
                    CLAIM_CLOSURE_SCHEMA_FAMILY,
                    schema,
                    write.artifact_hash,
                )),
                diagnostic_hash: None,
                related_module: Some(module.clone()),
            }],
            provenance: ManifestProvenance {
                generated_by: "source-derived-claim-test".into(),
                manifest_policy: "audit-only".into(),
                transaction_format: "mizar-artifact/manifest-transaction-v1".into(),
            },
        };
        let commit = ManifestTransaction::begin(&root, seed, None)
            .unwrap()
            .commit(ManifestCommitOptions::default())
            .unwrap();
        assert!(
            commit.manifest().modules.is_empty(),
            "assumptions and unfinished obligations fabricate no main or Kernel witness"
        );
        let validate = |selected| {
            inputs.validate_current_native_claim_closure(
                &fixture.submission.session,
                &fixture.snapshots,
                &fixture.lanes,
                inputs.snapshot.source_versions[0].source_id,
                selected,
                &root,
                &module,
            )
        };
        closure
            .validate_stored(validate(&policy).unwrap().record())
            .unwrap();
        for field in 0..3 {
            let mut conflicting = commit.manifest().clone();
            match field {
                0 => conflicting.package.package_version = Some("99.0.0".into()),
                1 => conflicting.package.lockfile_identity = Some("foreign-lock".into()),
                _ => conflicting.language_edition = "2026".into(),
            }
            mizar_artifact::manifest::write_manifest_file(&root, &conflicting).unwrap();
            assert!(
                validate(&policy).is_err(),
                "conflicting enclosing identity {field}"
            );
        }
        mizar_artifact::manifest::write_manifest_file(&root, commit.manifest()).unwrap();
        validate(&policy).unwrap();
        let changed = fixture
            .policy(
                Some(
                    &mizar_proof::policy::VerifierPolicy::development()
                        .with_optional_checks(Some(true)),
                ),
                &[],
            )
            .unwrap();
        assert!(
            validate(&changed).is_err(),
            "stored policy binding is exact"
        );
        let mut foreign = module.clone();
        foreign.package_version = Some("99.0.0".into());
        assert!(
            inputs
                .validate_current_native_claim_closure(
                    &fixture.submission.session,
                    &fixture.snapshots,
                    &fixture.lanes,
                    inputs.snapshot.source_versions[0].source_id,
                    &policy,
                    &root,
                    &foreign
                )
                .is_err()
        );
        let obsolete = mizar_driver::request::DriverLanes::default();
        assert!(
            inputs
                .validate_current_native_claim_closure(
                    &fixture.submission.session,
                    &fixture.snapshots,
                    &obsolete,
                    inputs.snapshot.source_versions[0].source_id,
                    &policy,
                    &root,
                    &module
                )
                .is_err()
        );
    }
}

#[test]
fn scoped_base_policy_true_reaches_dev_policy_from_package_and_workspace() {
    let theorem = "theorem T: for X being set holds X = X proof let X be set; thus X = X; end;";
    for (workspace, package) in [
        ("proof_evidence=true", "proof_evidence=false"),
        ("proof_evidence=false", "proof_evidence=true"),
    ] {
        let fixture =
            ScopedCargoPolicyFixture::new(theorem, workspace, package, BuildTargets::default());
        let policy = fixture.policy(None, &[]).unwrap();
        assert_eq!(policy.profile_id(), "dev");
        assert!(policy.require_kernel_certificates());
    }
}

#[test]
fn scoped_policy_minima_or_across_scopes_without_dependency_approval_inheritance() {
    let theorem = "theorem T: for X being set holds X = X proof let X be set; thus X = X; end;";
    let workspace_minimum = ScopedCargoPolicyFixture::new(
        theorem,
        "[workspace.metadata.mizar.profile.dev]\nproof_evidence=true",
        "[package.metadata.mizar.profile.dev]\nproof_evidence=false",
        BuildTargets::default(),
    );
    let policy = workspace_minimum.policy(None, &[]).unwrap();
    assert!(policy.require_kernel_certificates());
    assert_eq!(policy.profile_id(), "dev");

    let package_minimum = ScopedCargoPolicyFixture::new(
        theorem,
        "[workspace.metadata.mizar.profile.dev]\nproof_evidence=false",
        "[package.metadata.mizar.profile.dev]\nproof_evidence=true",
        BuildTargets::default(),
    );
    assert!(
        package_minimum
            .policy(None, &[])
            .unwrap()
            .require_kernel_certificates()
    );

    let consumer_minimum =
        mizar_proof::policy::VerifierPolicy::development().with_require_kernel_certificates(true);
    let defaults = ScopedCargoPolicyFixture::new(theorem, "", "", BuildTargets::default());
    assert!(
        !defaults
            .policy(None, &[])
            .unwrap()
            .require_kernel_certificates()
    );
    let policy = defaults.policy(Some(&consumer_minimum), &[]).unwrap();
    assert!(policy.require_kernel_certificates());
    assert!(policy.effective_consumer_settings().unwrap().0);

    let publish = mizar_proof::policy::VerifierPolicy::development().with_profile_id("publish");
    let strict = package_minimum.policy(Some(&publish), &[]).unwrap();
    assert_eq!(strict.profile_id(), "publish");
    assert!(strict.require_kernel_certificates());

    // The fixture's Cargo dependency has a nonempty dev allowance. It does not
    // enter the consumer package's scope or authorize its theorem.
    assert!(policy.effective_context().is_some());
}

#[test]
fn scoped_optional_checks_follow_independent_scope_and_profile_precedence() {
    let theorem = "theorem T: for X being set holds X = X proof let X be set; thus X = X; end;";
    let fixture = ScopedCargoPolicyFixture::new(
        theorem,
        "optional_checks=false\n[workspace.metadata.mizar.profile.dev]\n\
         optional_checks=true",
        "optional_checks=true\n[package.metadata.mizar.profile.dev]\n\
         optional_checks=false",
        BuildTargets::default(),
    );
    assert_eq!(
        fixture.policy(None, &[]).unwrap().optional_checks(),
        Some(false)
    );

    let consumer =
        mizar_proof::policy::VerifierPolicy::development().with_optional_checks(Some(true));
    assert_eq!(
        fixture
            .policy(Some(&consumer), &[])
            .unwrap()
            .optional_checks(),
        Some(true)
    );
    let consumer_false =
        mizar_proof::policy::VerifierPolicy::development().with_optional_checks(Some(false));
    assert_eq!(
        fixture
            .policy(Some(&consumer_false), &[])
            .unwrap()
            .optional_checks(),
        Some(false)
    );

    let defaults = ScopedCargoPolicyFixture::new(theorem, "", "", BuildTargets::default());
    assert_eq!(
        defaults.policy(None, &[]).unwrap().optional_checks(),
        Some(false)
    );
    let publish = mizar_proof::policy::VerifierPolicy::development().with_profile_id("publish");
    let strict = defaults.policy(Some(&publish), &[]).unwrap();
    assert!(strict.require_kernel_certificates());
    assert_eq!(strict.optional_checks(), Some(false));
}

#[test]
fn scoped_release_mode_minimum_matches_the_captured_dev_claim() {
    use mizar_proof::policy::{BuildMode, VerifierPolicy};

    let fixture = ScopedCargoPolicyFixture::new(
        "theorem ScopedIdentity: for Y being set holds Y = Y proof let Y be set; thus Y = Y; end;",
        "proof_evidence=false\noptional_checks=false",
        "[package.metadata.mizar.profile.dev]\nproof_evidence=false\noptional_checks=true",
        BuildTargets::default(),
    );
    let targets = fixture.exported_theorem_targets();
    assert_eq!(targets.len(), 1);
    let consumer = VerifierPolicy::development()
        .with_build_mode(BuildMode::Release)
        .with_optional_checks(Some(false));
    let policy = fixture.policy(Some(&consumer), &targets).unwrap();
    assert_eq!(policy.profile_id(), "dev");
    assert_eq!(
        policy.effective_consumer_settings(),
        Some((false, Some(false)))
    );
    assert_eq!(policy.optional_checks(), Some(false));

    let claim = fixture.claim(&policy).unwrap();
    let record = claim.record();
    assert_eq!(
        record.targets,
        [mizar_proof::claim::source_claim_identity(&targets[0])]
    );
    assert_eq!(record.decisions[0].disposition, "no_claim");
    assert!(record.proof_evidence);
    assert_eq!(policy.require_kernel_certificates(), record.proof_evidence);
}

#[test]
fn release_target_permutation_preserves_key_but_requires_exact_current_policy() {
    use mizar_cache::cache_key::{CacheKeyBuildOutcome, CacheKeyBuilder};
    use mizar_proof::policy::{BuildMode, VerifierPolicy};

    let fixture = ScopedCargoPolicyFixture::new(
        "theorem Amber: for A being set holds A = A proof let A be set; thus A = A; end; \
         theorem Cobalt: for B being set holds B = B proof let B be set; thus B = B; end;",
        "proof_evidence=false",
        "[package.metadata.mizar.profile.dev]\nproof_evidence=false\noptional_checks=true",
        BuildTargets::default(),
    );
    let consumer = VerifierPolicy::development()
        .with_build_mode(BuildMode::Release)
        .with_optional_checks(Some(false));
    let policy = fixture.policy(Some(&consumer), &[]).unwrap();
    let targets = policy.effective_targets().unwrap();
    assert_eq!(targets.len(), 2);
    assert_eq!(policy.profile_id(), "dev");
    assert!(policy.require_kernel_certificates());
    assert_eq!(policy.optional_checks(), Some(false));
    let claim = fixture.claim(&policy).unwrap();
    assert!(claim.record().proof_evidence);
    assert_eq!(claim.record().targets, targets);
    assert_eq!(claim.record().decisions.len(), 2);
    for decision in &claim.record().decisions {
        assert_eq!(decision.disposition, "no_claim");
    }

    let (inputs, phase) = native_disk_lookup_context(&fixture.submission, &fixture.ids);
    let key = |policy: &VerifierPolicy| {
        let request = inputs
            .prepare_native_disk_cache_request(&phase, policy)
            .unwrap();
        let CacheKeyBuildOutcome::Cacheable(key) = CacheKeyBuilder::new(request).build() else {
            panic!("expected cacheable native disk request");
        };
        key.final_hash
    };
    let reversed = policy.clone().with_effective_context(
        policy.effective_context().unwrap(),
        targets.iter().rev().cloned().collect(),
        false,
        Some(false),
    );
    let original = key(&policy);
    assert_ne!(reversed, policy);
    assert_eq!(reversed.policy_fingerprint(), policy.policy_fingerprint());
    assert_eq!(key(&reversed), original);
    let weaker = policy.clone().with_require_kernel_certificates(false);
    assert_ne!(key(&weaker), original);
    for invalid in [&reversed, &weaker] {
        assert_eq!(
            fixture.claim(invalid).unwrap_err(),
            "stale or weaker effective native policy"
        );
    }
}

#[test]
fn scoped_targets_expand_completely_and_refuse_bad_identity_or_unsupported_profile() {
    use mizar_resolve::resolved_ast::{FullyQualifiedName, LocalSymbolId, ModuleId, SymbolId};

    let single = "theorem T: for X being set holds X = X proof let X be set; thus X = X; end;";
    let theorem = format!("{single} {}", single.replace("theorem T:", "theorem U:"));
    for scope in [
        BuildTargets {
            packages: vec![PackageId::new("alpha")],
            modules: vec![],
        },
        BuildTargets {
            packages: vec![],
            modules: vec![ModulePath::new("main")],
        },
    ] {
        let fixture = ScopedCargoPolicyFixture::new(&theorem, "", "", scope);
        let actual = fixture.exported_theorem_targets();
        assert_eq!(actual.len(), 2);
        let expanded = fixture.policy(None, &[]).unwrap();
        assert_eq!(expanded.effective_targets().unwrap().len(), 2);
        let exact = fixture.policy(None, &actual).unwrap();
        assert_eq!(exact.policy_fingerprint(), expanded.policy_fingerprint());
        let reversed = actual.iter().rev().cloned().collect::<Vec<_>>();
        assert_eq!(
            fixture
                .policy(None, &reversed)
                .unwrap()
                .policy_fingerprint(),
            exact.policy_fingerprint()
        );
        assert!(
            fixture
                .policy(None, &actual[..1])
                .unwrap_err()
                .contains("complete exported targets")
        );
        assert!(
            fixture
                .policy(None, &[actual[0].clone(), actual[0].clone()])
                .unwrap_err()
                .contains("ambiguous")
        );
    }
    let declarations = ScopedCargoPolicyFixture::new(&theorem, "", "", BuildTargets::default());
    let actual = declarations.exported_theorem_targets();
    assert_eq!(
        declarations
            .policy(None, &actual[..1])
            .unwrap()
            .effective_targets()
            .unwrap()
            .len(),
        1
    );
    let missing = SymbolId::new(
        ModuleId::new(PackageId::new("alpha"), ModulePath::new("main")),
        LocalSymbolId::new("missing"),
        FullyQualifiedName::new("alpha::main::missing"),
    );
    assert!(declarations.policy(None, &[missing]).is_err());
    let release = mizar_proof::policy::VerifierPolicy::release();
    assert!(declarations.policy(Some(&release), &[]).is_err());
    let private = ScopedCargoPolicyFixture::new(
        &format!("private {single}"),
        "",
        "",
        BuildTargets::default(),
    );
    assert!(private.exported_theorem_targets().is_empty());
    assert!(
        private
            .policy(None, &[])
            .unwrap_err()
            .contains("empty or ambiguous exported")
    );
    let unknown = mizar_proof::policy::VerifierPolicy::development().with_profile_id("unknown");
    assert!(
        declarations
            .policy(Some(&unknown), &[])
            .unwrap_err()
            .contains("unresolved verification profile")
    );
}

#[test]
fn scoped_policy_allowance_and_stale_inputs_fail_closed() {
    let theorem = "theorem T: for X being set holds X = X proof let X be set; thus X = X; end;";
    let empty_allow = ScopedCargoPolicyFixture::new(
        theorem,
        "",
        "[package.metadata.mizar.profile.dev.assumptions]\nallow=[]",
        BuildTargets::default(),
    );
    assert!(
        empty_allow
            .policy(None, &[])
            .unwrap()
            .effective_context()
            .is_some()
    );

    let allowed = ScopedCargoPolicyFixture::new(
        theorem,
        "",
        "[package.metadata.mizar.profile.dev.assumptions]\n\
         allow=[{identity='stale-claim', fingerprint='old-hash'}]",
        BuildTargets::default(),
    );
    assert!(
        allowed
            .policy(None, &[])
            .unwrap_err()
            .contains("duplicate, unresolved or stale claim allowance")
    );

    let stale_cargo = ScopedCargoPolicyFixture::new(theorem, "", "", BuildTargets::default());
    fs::write(
        stale_cargo.fixture.root.join("alpha/Cargo.toml"),
        "[package]\nname='alpha'\nversion='0.1.0'\nedition='2024'\n\
         [dependencies]\nfoundation={path='../foundation'}\n\
         [package.metadata.mizar]\nedition='2025'\noptional_checks=true\n",
    )
    .unwrap();
    assert!(stale_cargo.policy(None, &[]).is_err());

    let retained_source = ScopedCargoPolicyFixture::new(theorem, "", "", BuildTargets::default());
    let original = retained_source.policy(None, &[]).unwrap();
    retained_source
        .fixture
        .write(b"theorem T: for X being set holds X = X proof thus X = X; end;");
    assert_eq!(
        retained_source
            .policy(None, &[])
            .unwrap()
            .policy_fingerprint(),
        original.policy_fingerprint()
    );

    let cargo_removed = ScopedCargoPolicyFixture::new(theorem, "", "", BuildTargets::default());
    fs::remove_file(cargo_removed.fixture.root.join("Cargo.toml")).unwrap();
    assert!(cargo_removed.policy(None, &[]).is_err());

    let legacy = Fixture::new(theorem.as_bytes());
    let ids = InMemorySessionIdAllocator::new();
    let snapshots = SnapshotRegistry::new();
    let (_, submission, _, _, _) =
        native_disk_frontend_record_submission(&legacy, &ids, &snapshots, usize::MAX);
    let (inputs, _) = native_disk_lookup_context(&submission, &ids);
    let mut lanes = mizar_driver::request::DriverLanes::default();
    assert!(lanes.mark_current(&submission.session));
    let source = inputs.snapshot.source_versions[0].source_id;
    let dev = mizar_proof::policy::VerifierPolicy::development();
    assert!(
        inputs
            .current_native_module_inputs(&submission.session, &snapshots, &lanes, source, &dev)
            .is_ok()
    );
    fs::write(
        legacy.root.join("Cargo.toml"),
        "[workspace]\nmembers=['alpha']\n",
    )
    .unwrap();
    fs::write(
        legacy.root.join("alpha/Cargo.toml"),
        "[package]\nname='alpha'\nversion='0.1.0'\nedition='2024'\n",
    )
    .unwrap();
    fs::write(legacy.root.join("alpha/src/lib.rs"), "").unwrap();
    let lock = std::process::Command::new(env!("CARGO"))
        .current_dir(&legacy.root)
        .args(["generate-lockfile", "--offline"])
        .output()
        .unwrap();
    assert!(lock.status.success());
    assert!(
        inputs
            .current_native_module_inputs(&submission.session, &snapshots, &lanes, source, &dev)
            .is_err()
    );

    let mut stale_session = ScopedCargoPolicyFixture::new(theorem, "", "", BuildTargets::default());
    stale_session.lanes = mizar_driver::request::DriverLanes::default();
    assert!(stale_session.policy(None, &[]).is_err());

    let source_added = ScopedCargoPolicyFixture::new(
        theorem,
        "",
        "",
        BuildTargets {
            packages: vec![PackageId::new("alpha")],
            modules: vec![],
        },
    );
    fs::write(source_added.fixture.root.join("alpha/src/extra.miz"), "").unwrap();
    assert!(source_added.policy(None, &[]).is_err());

    let source_removed = ScopedCargoPolicyFixture::new(
        theorem,
        "",
        "",
        BuildTargets {
            packages: vec![PackageId::new("alpha")],
            modules: vec![],
        },
    );
    fs::remove_file(source_removed.fixture.root.join("alpha/src/main.miz")).unwrap();
    assert!(source_removed.policy(None, &[]).is_err());
}

#[test]
fn effective_policy_fingerprint_is_stable_and_protected_reuse_rejects_weaker_callers() {
    let theorem = "theorem T: for X being set holds X = X proof let X be set; thus X = X; end;";
    let fixture = ScopedCargoPolicyFixture::new(theorem, "", "", BuildTargets::default());
    let policy = fixture.policy(None, &[]).unwrap();
    let repeated = fixture.policy(None, &[]).unwrap();
    assert_eq!(policy.effective_context(), repeated.effective_context());
    assert_eq!(policy.policy_fingerprint(), repeated.policy_fingerprint());

    let changed_consumer =
        mizar_proof::policy::VerifierPolicy::development().with_optional_checks(Some(true));
    let changed = fixture.policy(Some(&changed_consumer), &[]).unwrap();
    assert_ne!(policy.effective_context(), changed.effective_context());
    assert_ne!(policy.policy_fingerprint(), changed.policy_fingerprint());

    let (inputs, _) = native_disk_lookup_context(&fixture.submission, &fixture.ids);
    let source = inputs.snapshot.source_versions[0].source_id;
    assert!(
        inputs
            .current_native_module_inputs(
                &fixture.submission.session,
                &fixture.snapshots,
                &fixture.lanes,
                source,
                &mizar_proof::policy::VerifierPolicy::development(),
            )
            .is_err()
    );
    let observation = inputs
        .current_native_module_inputs(
            &fixture.submission.session,
            &fixture.snapshots,
            &fixture.lanes,
            source,
            &policy,
        )
        .unwrap();
    assert!(observation.footprint().is_complete());
    assert!(
        inputs
            .current_native_module_reuse(
                &fixture.submission.session,
                &fixture.snapshots,
                &fixture.lanes,
                source,
                &mizar_proof::policy::VerifierPolicy::development(),
                None,
            )
            .is_err()
    );
    assert!(
        inputs
            .current_native_module_reuse(
                &fixture.submission.session,
                &fixture.snapshots,
                &fixture.lanes,
                source,
                &policy,
                None,
            )
            .is_ok()
    );
}

#[test]
fn current_native_module_reuse_fresh_then_unchanged() {
    let single = "theorem T: for X being set holds X = X proof let X be set; thus X = X; end;";
    for (text, count) in [
        (single.to_owned(), 1),
        (
            format!("{single} {}", single.replace("theorem T:", "theorem U:")),
            2,
        ),
    ] {
        let fixture = Fixture::new(text.as_bytes());
        let ids = InMemorySessionIdAllocator::new();
        let snapshots = SnapshotRegistry::new();
        let submission = current_module_submission(&fixture, &ids, &snapshots, |_, _, _| {});
        let (inputs, _) = native_disk_lookup_context(&submission, &ids);
        let source = inputs.snapshot.source_versions[0].source_id;
        let mut lanes = mizar_driver::request::DriverLanes::default();
        assert!(lanes.mark_current(&submission.session));
        let policy = mizar_proof::policy::VerifierPolicy::development();
        let fresh = inputs
            .current_native_module_reuse(
                &submission.session,
                &snapshots,
                &lanes,
                source,
                &policy,
                None,
            )
            .unwrap();
        assert!(fresh.footprint().is_complete());
        assert_eq!((fresh.fresh_count(), fresh.replayed_count()), (count, 0));
        assert!(!fresh.module_reused());
        assert!(
            inputs
                .current_native_module_reuse(
                    &submission.session,
                    &snapshots,
                    &lanes,
                    source,
                    &mizar_proof::policy::VerifierPolicy::release(),
                    Some(&fresh),
                )
                .is_err()
        );
        let replay = inputs
            .current_native_module_reuse(
                &submission.session,
                &snapshots,
                &lanes,
                source,
                &policy,
                Some(&fresh),
            )
            .unwrap();
        assert!(replay.module_reused());
        assert_eq!((replay.fresh_count(), replay.replayed_count()), (0, count));
        assert_eq!(replay.proof().projections(), fresh.proof().projections());
        let clean = inputs
            .current_native_module_reuse(
                &submission.session,
                &snapshots,
                &lanes,
                source,
                &policy,
                None,
            )
            .unwrap();
        assert_eq!(replay.proof().projections(), clean.proof().projections());
        assert_eq!(replay.proof().raw_slices(), fresh.proof().raw_slices());
    }
}

fn current_module_reuse(
    submission: &mizar_driver::driver::BuildSubmission,
    ids: &InMemorySessionIdAllocator,
    snapshots: &SnapshotRegistry<InMemorySessionIdAllocator>,
    policy: &mizar_proof::policy::VerifierPolicy,
    previous: Option<&mizar_driver::CurrentModuleReuse>,
) -> Result<mizar_driver::CurrentModuleReuse, String> {
    let (inputs, _) = native_disk_lookup_context(submission, ids);
    let mut lanes = mizar_driver::request::DriverLanes::default();
    assert!(lanes.mark_current(&submission.session));
    inputs.current_native_module_reuse(
        &submission.session,
        snapshots,
        &lanes,
        inputs.snapshot.source_versions[0].source_id,
        policy,
        previous,
    )
}

#[test]
fn current_native_module_reuse_independent_captures_rebind_retained_bytes() {
    let text = "theorem T: for X being set holds X = X proof let X be set; thus X = X; end;";
    let fixture = Fixture::new(text.as_bytes());
    let policy = mizar_proof::policy::VerifierPolicy::development();
    let mut previous = None;
    for offset in [0, 7] {
        let capture_text = if offset == 0 {
            text.to_owned()
        } else {
            format!(":: recapture\n{text}")
        };
        fixture.write(capture_text.as_bytes());
        let ids = InMemorySessionIdAllocator::new();
        for _ in 0..offset {
            ids.next_source_id(snapshot_id(0x52)).unwrap();
        }
        let snapshots = SnapshotRegistry::new();
        let submission = current_module_submission(&fixture, &ids, &snapshots, |_, _, _| {});
        fs::remove_file(fixture.root.join("alpha/src/main.miz")).unwrap();
        let current =
            current_module_reuse(&submission, &ids, &snapshots, &policy, previous.as_ref())
                .unwrap();
        let clean = current_module_reuse(&submission, &ids, &snapshots, &policy, None).unwrap();
        assert_eq!(current.proof().projections(), clean.proof().projections());
        assert!(
            current
                .proof()
                .raw_slices()
                .iter()
                .all(|slice| !slice.is_complete())
        );
        assert_eq!(
            current.footprint().definition_dependencies(),
            Some([].as_slice())
        );
        assert_eq!(
            current.footprint().execution_dependencies(),
            Some([].as_slice())
        );
        if let Some(old) = &previous {
            assert_eq!((current.fresh_count(), current.replayed_count()), (0, 1));
            assert_eq!(
                current.footprint().contract_dependencies(),
                old.footprint().contract_dependencies()
            );
            assert_eq!(
                current.footprint().implementation_hash(),
                old.footprint().implementation_hash()
            );
            let discharge = current.proof().projections()[0]
                .reuse_metadata()
                .deterministic_discharge_hash();
            assert!(discharge.is_some());
            assert_eq!(
                discharge,
                old.proof().projections()[0]
                    .reuse_metadata()
                    .deterministic_discharge_hash()
            );
            assert_ne!(
                current.proof().projections()[0]
                    .reuse_metadata()
                    .selected_candidate_id(),
                old.proof().projections()[0]
                    .reuse_metadata()
                    .selected_candidate_id()
            );
            assert_eq!(
                current.proof().projections()[0].artifact_publication(),
                old.proof().projections()[0].artifact_publication()
            );
        }
        previous = Some(current);
    }
}

#[test]
fn current_native_module_reuse_local_edits_preserve_unaffected_candidates() {
    let theorem = "theorem T: for X being set holds X = X proof let X be set; thus X = X; end;";
    let second = theorem.replace("theorem T:", "theorem U:");
    let text = format!("{theorem} {second}");
    let fixture = Fixture::new(text.as_bytes());
    let ids = InMemorySessionIdAllocator::new();
    let snapshots = SnapshotRegistry::new();
    let policy = mizar_proof::policy::VerifierPolicy::development();
    let original = current_module_submission(&fixture, &ids, &snapshots, |_, _, _| {});
    let baseline = current_module_reuse(&original, &ids, &snapshots, &policy, None).unwrap();
    for (first, counts) in [
        (format!(":: comment\n{theorem}"), Some((0, 2))),
        (
            theorem.replace(
                "proof let X be set; thus X = X",
                "proof let Y be set; thus Y = Y",
            ),
            Some((1, 1)),
        ),
        (
            theorem.replace("theorem T:", "theorem Renamed:"),
            Some((1, 1)),
        ),
        (format!("private {theorem}"), None),
        (theorem.replace("X", "Y"), Some((1, 1))),
        (
            format!("{theorem} {}", theorem.replace("theorem T:", "theorem V:")),
            // Inserting V before U changes U's canonical VC identity.
            Some((2, 1)),
        ),
    ] {
        fixture.write(format!("{first} {second}").as_bytes());
        let submission = current_module_submission(&fixture, &ids, &snapshots, |_, _, _| {});
        let Some(counts) = counts else {
            // Existing Core supports private visibility only for a single owner.
            assert!(
                current_module_reuse(&submission, &ids, &snapshots, &policy, Some(&baseline))
                    .is_err()
            );
            assert!(current_module_reuse(&submission, &ids, &snapshots, &policy, None).is_err());
            continue;
        };
        let current = current_module_reuse(&submission, &ids, &snapshots, &policy, Some(&baseline))
            .unwrap_or_else(|error| panic!("{first}: {error}"));
        let clean = current_module_reuse(&submission, &ids, &snapshots, &policy, None).unwrap();
        assert!(!current.module_reused());
        assert_eq!(
            (current.fresh_count(), current.replayed_count()),
            counts,
            "{first}"
        );
        assert_eq!(
            current.proof().projections(),
            clean.proof().projections(),
            "{first}"
        );
    }
}

#[test]
fn current_native_module_reuse_configuration_changes_suppress_candidates() {
    let fixture = Fixture::new(
        b"theorem T: for X being set holds X = X proof let X be set; thus X = X; end;",
    );
    let ids = InMemorySessionIdAllocator::new();
    let snapshots = SnapshotRegistry::new();
    let policy = mizar_proof::policy::VerifierPolicy::development();
    let original = current_module_submission(&fixture, &ids, &snapshots, |_, _, _| {});
    let baseline = current_module_reuse(&original, &ids, &snapshots, &policy, None).unwrap();
    for case in [
        "verifier",
        "build config",
        "lockfile",
        "toolchain",
        "profile",
        "targets",
        "edition",
        "policy",
    ] {
        let snapshots = SnapshotRegistry::new();
        let submission = current_module_submission(
            &fixture,
            &ids,
            &snapshots,
            |draft, input, sources| match case {
                "verifier" => input.workspace_packages[0].manifest.verifier.atp_timeout += 1,
                "build config" => input.workspace_packages[0].manifest.build.incremental = false,
                "lockfile" => {
                    input.workspace_packages[0].manifest.version.patch += 1;
                    input.lockfile.packages[0].version.patch += 1;
                }
                "toolchain" => input.plan_request.toolchain = ToolchainInfo::new("other-toolchain"),
                "profile" => draft.profile = BuildProfile::new("release"),
                "targets" => draft.targets.modules.push(ModulePath::new("main")),
                "edition" => sources[0].edition = Edition::new("2024"),
                _ => {}
            },
        );
        let selected_policy = if case == "policy" {
            mizar_proof::policy::VerifierPolicy::interactive()
        } else {
            policy.clone()
        };
        let result = current_module_reuse(
            &submission,
            &ids,
            &snapshots,
            &selected_policy,
            Some(&baseline),
        );
        if case == "edition" {
            assert!(result.is_err());
            continue;
        }
        let current = result.unwrap();
        assert!(!current.module_reused());
        assert_eq!(
            (current.fresh_count(), current.replayed_count()),
            (1, 0),
            "{case}"
        );
        assert_eq!(
            current.proof().projections()[0].selected_class(),
            baseline.proof().projections()[0].selected_class()
        );
    }
    let denied =
        policy.with_kernel_evidence_formats([] as [mizar_proof::policy::KernelEvidenceFormat; 0]);
    assert!(current_module_reuse(&original, &ids, &snapshots, &denied, Some(&baseline)).is_err());
}

#[test]
fn current_native_module_reuse_cache_metadata_fails_closed() {
    use mizar_cache::{
        cache_key::{
            CompatibilityField, DependencyArtifactAvailability, FootprintCompleteness,
            NamedSchemaVersion, SchemaVersion,
        },
        proof_reuse::{
            PROOF_REUSE_SCHEMA_VERSION, ProofReuseMetadataSnapshot,
            ProofReuseValidationEnvironment, ProofReuseValidationOutcome,
            ProofReuseValidationRequest, ProofReuseValidator,
        },
    };
    let fixture = Fixture::new(
        b"theorem T: for X being set holds X = X proof let X be set; thus X = X; end;",
    );
    let ids = InMemorySessionIdAllocator::new();
    let snapshots = SnapshotRegistry::new();
    let policy = mizar_proof::policy::VerifierPolicy::development();
    let submission = current_module_submission(&fixture, &ids, &snapshots, |_, _, _| {});
    let current = current_module_reuse(&submission, &ids, &snapshots, &policy, None).unwrap();
    let metadata =
        ProofReuseMetadataSnapshot::from(current.proof().projections()[0].reuse_metadata());
    let request = ProofReuseValidationRequest {
        current: metadata.clone(),
        cached: metadata,
        environment: ProofReuseValidationEnvironment {
            proof_reuse_schema_versions: vec![NamedSchemaVersion {
                schema_family: "mizar-cache/proof-reuse".into(),
                name: "validator".into(),
                version: SchemaVersion::new(PROOF_REUSE_SCHEMA_VERSION),
            }],
            toolchain_compatibility: vec![CompatibilityField {
                family: "toolchain".into(),
                field_name: "identity".into(),
                value: submission
                    .session
                    .request()
                    .dependency_inputs
                    .toolchain
                    .identity()
                    .into(),
            }],
            policy_compatibility: vec![CompatibilityField {
                family: "policy".into(),
                field_name: "profile".into(),
                value: policy.profile_id().into(),
            }],
            footprint_completeness: FootprintCompleteness::Complete,
            uncacheable: false,
            ..Default::default()
        },
        diagnostic_refs: vec![],
    };
    assert!(matches!(
        ProofReuseValidator::validate_known_empty(
            &request,
            current.proof(),
            submission.session.captured().snapshot()
        ),
        ProofReuseValidationOutcome::Hit(_)
    ));
    assert!(matches!(
        ProofReuseValidator::validate(&request),
        ProofReuseValidationOutcome::Miss(_)
    ));
    for case in [
        "target",
        "context",
        "discharge",
        "policy",
        "compatibility",
        "schema",
        "footprint",
        "toolchain",
        "availability",
        "receipt",
        "missing",
    ] {
        let mut changed = request.clone();
        match case {
            "target" => changed.cached.obligation_fingerprint = hash(0xa1),
            "context" => changed.cached.local_context_fingerprint = hash(0xa2),
            "discharge" => changed.cached.deterministic_discharge_hash = Some(hash(0xa3)),
            "policy" => changed.cached.policy_fingerprint = hash(0xa4),
            "compatibility" => changed.cached.dependency_compatibility = None,
            "schema" => {
                changed.environment.proof_reuse_schema_versions[0].version =
                    SchemaVersion::new("unsupported")
            }
            "footprint" => {
                changed.environment.footprint_completeness =
                    FootprintCompleteness::IncompleteUncacheable
            }
            "toolchain" => changed.environment.toolchain_compatibility.clear(),
            "availability" => {
                changed
                    .environment
                    .dependency_artifacts
                    .push(DependencyArtifactAvailability {
                        package_id: "unavailable".into(),
                        module_path: "main".into(),
                        artifact_kind: "interface".into(),
                        artifact_path: "missing".into(),
                        domain: "missing".into(),
                        digest: hash(0xa5),
                    })
            }
            "receipt" => changed.current.obligation_fingerprint = hash(0xa6),
            "missing" => changed.cached.deterministic_discharge_hash = None,
            _ => unreachable!(),
        }
        assert!(
            matches!(
                ProofReuseValidator::validate_known_empty(
                    &changed,
                    current.proof(),
                    submission.session.captured().snapshot()
                ),
                ProofReuseValidationOutcome::Miss(_)
            ),
            "{case}"
        );
    }
    // A receipt's boundary attachment must not authenticate unsupported schemas or hashes.
    super::native_theorem_kernel::with_module_footprint_check(
        "theorem T: for X being set holds X = X proof let X be set; thus X = X; end;",
        0,
        |arena, env, _, check| {
            use mizar_artifact::store::SchemaVersion as ArtifactSchema;
            use mizar_proof::status::{
                ProofReuseDependencyCompatibility, source_theorem_module_reuse,
            };
            let snapshot = submission.session.captured().snapshot();
            for (fingerprint, dependency_schema, reuse_schema) in [
                (
                    hash(0xc1),
                    ArtifactSchema::new(1, 0),
                    ArtifactSchema::new(1, 0),
                ),
                (
                    snapshot.dependency_artifact_fingerprint(),
                    ArtifactSchema::new(99, 0),
                    ArtifactSchema::new(1, 0),
                ),
                (
                    snapshot.dependency_artifact_fingerprint(),
                    ArtifactSchema::new(1, 0),
                    ArtifactSchema::new(99, 0),
                ),
            ] {
                let proof =
                    source_theorem_module_reuse(arena, check, env, snapshot.id, &policy, None)
                        .unwrap()
                        .with_dependency_compatibility(ProofReuseDependencyCompatibility::new(
                            fingerprint,
                            dependency_schema,
                            reuse_schema,
                        ));
                let metadata =
                    ProofReuseMetadataSnapshot::from(proof.projections()[0].reuse_metadata());
                let changed = ProofReuseValidationRequest {
                    current: metadata.clone(),
                    cached: metadata,
                    ..request.clone()
                };
                assert!(matches!(
                    ProofReuseValidator::validate_known_empty(&changed, &proof, snapshot),
                    ProofReuseValidationOutcome::Miss(_)
                ));
            }
        },
    );
}

fn current_module_submission(
    fixture: &Fixture,
    ids: &InMemorySessionIdAllocator,
    snapshots: &SnapshotRegistry<InMemorySessionIdAllocator>,
    configure: impl FnOnce(
        &mut BuildRequestDraft,
        &mut DriverSubmitInput<StaticSourceLayout>,
        &mut Vec<SourceInput>,
    ),
) -> mizar_driver::driver::BuildSubmission {
    use mizar_build::planner::{lockfile_content_hash, workspace_config_content_hash};
    let (mut draft, mut input) = fixture.submit_request(vec![], vec![]);
    let mut descriptors = vec![SourceInput {
        package_id: fixture.version.package_id.clone(),
        module_path: fixture.version.module_path.clone(),
        normalized_path: fixture.version.normalized_path.clone(),
        edition: fixture.version.edition.clone(),
        origin: SourceOriginInput::Disk {
            path: "src/main.miz".into(),
        },
    }];
    configure(&mut draft, &mut input, &mut descriptors);
    let plan = produce_build_plan(
        input.plan_request.clone(),
        input.workspace_packages.clone(),
        input.lockfile.clone(),
    )
    .unwrap();
    draft.source_inputs.versions.clear();
    draft.dependency_inputs.lockfile_hash = lockfile_content_hash(&plan.lockfile);
    draft.dependency_inputs.toolchain = plan.toolchain.clone();
    draft.verifier_config = VerifierConfigInput::new(workspace_config_content_hash(
        &plan.verifier_config,
        &plan.build_config,
    ));
    let session = draft
        .capture_sources(
            ids,
            snapshots,
            descriptors
                .into_iter()
                .map(|descriptor| {
                    (
                        DiskSourceLoader::new(fixture.root.join("alpha")),
                        descriptor,
                    )
                })
                .collect(),
        )
        .unwrap();
    CompilerDriver::new(source_registry())
        .submit_captured(session, ids, snapshots, input, Default::default())
        .unwrap()
}

fn current_module_observation(
    submission: &mizar_driver::driver::BuildSubmission,
    ids: &InMemorySessionIdAllocator,
    snapshots: &SnapshotRegistry<InMemorySessionIdAllocator>,
    policy: &mizar_proof::policy::VerifierPolicy,
) -> Result<mizar_driver::CurrentModuleInputs, String> {
    let (inputs, _) = native_disk_lookup_context(submission, ids);
    let mut lanes = mizar_driver::request::DriverLanes::default();
    assert!(lanes.mark_current(&submission.session));
    inputs.current_native_module_inputs(
        &submission.session,
        snapshots,
        &lanes,
        inputs.snapshot.source_versions[0].source_id,
        policy,
    )
}

#[test]
fn current_native_module_inputs_compare_independent_captures_and_whole_snapshot() {
    let text = "theorem T: for X being set holds X = X proof let X be set; thus X = X; end;";
    let fixture = Fixture::new(text.as_bytes());
    let policy = mizar_proof::policy::VerifierPolicy::development();
    let mut previous = None;
    for (offset, other) in [(0, ":: first\n"), (7, ":: first\n"), (11, ":: changed\n")] {
        fs::write(fixture.root.join("alpha/src/other.miz"), other).unwrap();
        let ids = InMemorySessionIdAllocator::new();
        let source_ids = InMemorySessionIdAllocator::new();
        for _ in 0..offset {
            source_ids.next_source_id(snapshot_id(0x52)).unwrap();
        }
        let snapshots = SnapshotRegistry::with_allocator(source_ids);
        let submission =
            current_module_submission(&fixture, &ids, &snapshots, |_, input, sources| {
                let mut other = sources[0].clone();
                other.module_path = ModulePath::new("other");
                other.normalized_path =
                    normalize_path(&fixture.root.join("alpha"), Path::new("src/other.miz"))
                        .unwrap();
                other.origin = SourceOriginInput::Disk {
                    path: "src/other.miz".into(),
                };
                sources.push(other);
                input.source_layout = StaticSourceLayout::new(vec![WorkspaceSourcePackage {
                    package_id: PackageId::new("alpha"),
                    files: vec![
                        WorkspaceSourceFile::new("src/main.miz", "main.miz"),
                        WorkspaceSourceFile::new("src/other.miz", "other.miz"),
                    ],
                }]);
            });
        let observation =
            current_module_observation(&submission, &ids, &snapshots, &policy).unwrap();
        if let Some((previous_source, previous_observation)) = previous {
            assert_ne!(
                submission.session.captured().snapshot().source_versions[0].source_id,
                previous_source
            );
            assert_eq!(
                observation.invalidation_reasons(&previous_observation),
                if offset == 7 {
                    vec![]
                } else {
                    vec!["snapshot"]
                }
            );
        }
        previous = Some((
            submission.session.captured().snapshot().source_versions[0].source_id,
            observation,
        ));
    }
}

#[test]
fn current_native_module_inputs_separate_source_contract_and_proof_edits() {
    let text = "theorem T: for X being set holds X = X proof let X be set; thus X = X; end;";
    let fixture = Fixture::new(text.as_bytes());
    let ids = InMemorySessionIdAllocator::new();
    let snapshots = SnapshotRegistry::new();
    let policy = mizar_proof::policy::VerifierPolicy::development();
    let baseline = current_module_observation(
        &current_module_submission(&fixture, &ids, &snapshots, |_, _, _| {}),
        &ids,
        &snapshots,
        &policy,
    )
    .unwrap();
    for (changed, semantic) in [
        (format!(":: comment\n{text}"), vec![]),
        (
            text.replace(
                "proof let X be set; thus X = X",
                "proof let Y be set; thus Y = Y",
            ),
            vec!["implementation"],
        ),
        (
            text.replace("theorem T:", "theorem Renamed:"),
            vec!["contracts", "implementation"],
        ),
        (
            format!("private {text}"),
            vec!["contracts", "implementation"],
        ),
        (
            text.replace("for X being set holds X = X", "for Y being set holds Y = Y")
                .replace(
                    "proof let X be set; thus X = X",
                    "proof let Y be set; thus Y = Y",
                ),
            vec!["implementation"],
        ),
    ] {
        fixture.write(changed.as_bytes());
        let submission = current_module_submission(&fixture, &ids, &snapshots, |_, _, _| {});
        let observation =
            current_module_observation(&submission, &ids, &snapshots, &policy).unwrap();
        let mut expected = vec!["source", "snapshot"];
        expected.extend(semantic);
        assert_eq!(
            observation.invalidation_reasons(&baseline),
            expected,
            "{changed}"
        );
    }
}

#[test]
fn current_native_module_inputs_track_configuration_policy_and_build_inputs() {
    let text = "theorem T: for X being set holds X = X proof let X be set; thus X = X; end;";
    let fixture = Fixture::new(text.as_bytes());
    let ids = InMemorySessionIdAllocator::new();
    let snapshots = SnapshotRegistry::new();
    let policy = mizar_proof::policy::VerifierPolicy::development();
    let original = current_module_submission(&fixture, &ids, &snapshots, |_, _, _| {});
    let baseline = current_module_observation(&original, &ids, &snapshots, &policy).unwrap();
    for (case, expected) in [
        ("verifier", vec!["snapshot", "configuration"]),
        ("build config", vec!["snapshot", "configuration"]),
        ("lockfile", vec!["snapshot", "lockfile"]),
        ("toolchain", vec!["snapshot", "toolchain"]),
        ("profile", vec!["build"]),
        ("targets", vec!["build"]),
    ] {
        let snapshots = SnapshotRegistry::new();
        let submission =
            current_module_submission(&fixture, &ids, &snapshots, |draft, input, _| match case {
                "verifier" => input.workspace_packages[0].manifest.verifier.atp_timeout += 1,
                "build config" => input.workspace_packages[0].manifest.build.incremental = false,
                "lockfile" => {
                    input.workspace_packages[0].manifest.version.patch += 1;
                    input.lockfile.packages[0].version.patch += 1;
                }
                "toolchain" => input.plan_request.toolchain = ToolchainInfo::new("other-toolchain"),
                "profile" => draft.profile = BuildProfile::new("release"),
                "targets" => draft.targets.modules.push(ModulePath::new("main")),
                _ => unreachable!(),
            });
        let observation =
            current_module_observation(&submission, &ids, &snapshots, &policy).unwrap();
        assert_eq!(
            observation.invalidation_reasons(&baseline),
            expected,
            "{case}"
        );
    }
    let interactive = current_module_observation(
        &original,
        &ids,
        &snapshots,
        &mizar_proof::policy::VerifierPolicy::interactive(),
    )
    .unwrap();
    assert_eq!(
        interactive.invalidation_reasons(&baseline),
        ["policy", "implementation"]
    );

    let (inputs, _) = native_disk_lookup_context(&original, &ids);
    let mut lanes = mizar_driver::request::DriverLanes::default();
    assert!(lanes.mark_current(&original.session));
    for case in ["configuration", "lockfile", "toolchain"] {
        let mut plan = inputs.build_plan.clone();
        match case {
            "configuration" => plan.verifier_config.packages[0].config.atp_timeout += 1,
            "lockfile" => plan.lockfile.packages[0].version.patch += 1,
            "toolchain" => plan.toolchain = ToolchainInfo::new("mismatched-toolchain"),
            _ => unreachable!(),
        }
        let error = SourceLoadInputs {
            build_plan: &plan,
            ..inputs
        }
        .current_native_module_inputs(
            &original.session,
            &snapshots,
            &lanes,
            inputs.snapshot.source_versions[0].source_id,
            &policy,
        )
        .unwrap_err();
        assert!(
            error.contains(if case == "lockfile" {
                "lock content"
            } else {
                "config content"
            }),
            "{case}: {error}"
        );
    }
    let unsupported_edition =
        current_module_submission(&fixture, &ids, &snapshots, |_, _, sources| {
            sources[0].edition = Edition::new("2024")
        });
    assert!(
        current_module_observation(&unsupported_edition, &ids, &snapshots, &policy)
            .unwrap_err()
            .contains("capture binding")
    );
}

#[test]
fn current_native_module_inputs_refuse_foreign_missing_and_obsolete_authority() {
    let text = "theorem T: for X being set holds X = X proof let X be set; thus X = X; end;";
    let fixture = Fixture::new(text.as_bytes());
    let ids = InMemorySessionIdAllocator::new();
    let snapshots = SnapshotRegistry::new();
    let policy = mizar_proof::policy::VerifierPolicy::release();
    let submission = current_module_submission(&fixture, &ids, &snapshots, |_, _, _| {});
    let foreign_capture_registry = SnapshotRegistry::new();
    let foreign =
        current_module_submission(&fixture, &ids, &foreign_capture_registry, |draft, _, _| {
            draft.generation = BuildRequestGeneration::new(1)
        });
    let (inputs, _) = native_disk_lookup_context(&submission, &ids);
    let source = inputs.snapshot.source_versions[0].source_id;
    let mut lanes = mizar_driver::request::DriverLanes::default();
    assert!(lanes.mark_current(&submission.session));
    let foreign_registry = SnapshotRegistry::new();
    let empty_lanes = mizar_driver::request::DriverLanes::default();
    let mut wrong_source = ids.next_source_id(inputs.snapshot.id).unwrap();
    if wrong_source == source {
        wrong_source = ids.next_source_id(inputs.snapshot.id).unwrap();
    }
    for (case, selected, session, registry, selected_lanes, selected_source) in [
        (
            "missing capture",
            SourceLoadInputs {
                captured: None,
                ..inputs
            },
            &submission.session,
            &snapshots,
            &lanes,
            source,
        ),
        (
            "foreign capture",
            SourceLoadInputs {
                captured: Some(foreign.session.captured()),
                ..inputs
            },
            &submission.session,
            &snapshots,
            &lanes,
            source,
        ),
        (
            "foreign session",
            inputs,
            &foreign.session,
            &snapshots,
            &lanes,
            source,
        ),
        (
            "foreign registry",
            inputs,
            &submission.session,
            &foreign_registry,
            &lanes,
            source,
        ),
        (
            "missing lane",
            inputs,
            &submission.session,
            &snapshots,
            &empty_lanes,
            source,
        ),
        (
            "wrong source",
            inputs,
            &submission.session,
            &snapshots,
            &lanes,
            wrong_source,
        ),
    ] {
        assert!(
            selected
                .current_native_module_reuse(
                    session,
                    registry,
                    selected_lanes,
                    selected_source,
                    &policy,
                    None
                )
                .is_err(),
            "{case}"
        );
        let error = selected
            .current_native_module_inputs(
                session,
                registry,
                selected_lanes,
                selected_source,
                &policy,
            )
            .unwrap_err();
        assert!(
            selected
                .current_native_module_claim_closure(
                    session,
                    registry,
                    selected_lanes,
                    selected_source,
                    &policy
                )
                .is_err(),
            "{case}"
        );
        assert!(
            error.contains(if case == "wrong source" {
                "one captured source"
            } else {
                "current native session capture"
            }),
            "{case}: {error}"
        );
    }
    assert!(lanes.mark_current(&foreign.session));
    assert!(
        inputs
            .current_native_module_claim_closure(
                &submission.session,
                &snapshots,
                &lanes,
                source,
                &policy
            )
            .is_err()
    );
    assert!(
        inputs
            .current_native_module_inputs(&submission.session, &snapshots, &lanes, source, &policy)
            .unwrap_err()
            .contains("current native session capture")
    );

    for state in [
        "cancelling",
        "cancelled",
        "superseded",
        "missing native capture",
    ] {
        let snapshots = SnapshotRegistry::new();
        let (mut draft, _) = fixture.submit_request(vec![], vec![]);
        draft.source_inputs.versions.clear();
        let mut session = if state == "missing native capture" {
            draft.source_inputs.versions =
                submission.session.request().source_inputs.versions.clone();
            draft
                .allocate(&ids)
                .unwrap()
                .capture_snapshot(&snapshots)
                .unwrap()
        } else {
            draft
                .capture_sources(
                    &ids,
                    &snapshots,
                    submission
                        .session
                        .captured()
                        .native_sources()
                        .unwrap()
                        .iter()
                        .map(|(loader, _, descriptor)| (loader.clone(), descriptor.clone()))
                        .collect(),
                )
                .unwrap()
        };
        match state {
            "cancelling" => assert!(session.cancel()),
            "cancelled" => assert!(session.finish(BuildSessionOutcome::Cancelled)),
            "superseded" => assert!(session.finish(BuildSessionOutcome::Superseded)),
            _ => {}
        }
        let mut lanes = mizar_driver::request::DriverLanes::default();
        assert!(lanes.mark_current(&session));
        let selected = SourceLoadInputs {
            snapshot: session.captured().snapshot(),
            captured: Some(session.captured()),
            ..inputs
        };
        assert!(
            selected
                .current_native_module_reuse(
                    &session,
                    &snapshots,
                    &lanes,
                    selected.snapshot.source_versions[0].source_id,
                    &policy,
                    None
                )
                .is_err(),
            "{state}"
        );
        let error = selected
            .current_native_module_inputs(
                &session,
                &snapshots,
                &lanes,
                selected.snapshot.source_versions[0].source_id,
                &policy,
            )
            .unwrap_err();
        assert!(
            selected
                .current_native_module_claim_closure(
                    &session,
                    &snapshots,
                    &lanes,
                    selected.snapshot.source_versions[0].source_id,
                    &policy
                )
                .is_err(),
            "{state}"
        );
        assert!(
            error.contains(if state == "missing native capture" {
                "native config content context mismatch"
            } else {
                "current native session capture"
            }),
            "{state}: {error}"
        );
    }

    fixture.write(format!(":: replacement\n{text}").as_bytes());
    let request = submission.session.request();
    snapshots
        .load_snapshot(
            request.id,
            (
                request.workspace_root.clone(),
                request.dependency_inputs.artifacts.clone(),
                request.dependency_inputs.lockfile_hash,
                request.dependency_inputs.toolchain.clone(),
                request.verifier_config.hash,
            ),
            submission
                .session
                .captured()
                .native_sources()
                .unwrap()
                .iter()
                .map(|(loader, _, descriptor)| (loader.clone(), descriptor.clone()))
                .collect(),
        )
        .unwrap();
    let mut lanes = mizar_driver::request::DriverLanes::default();
    assert!(lanes.mark_current(&submission.session));
    assert!(
        inputs
            .current_native_module_claim_closure(
                &submission.session,
                &snapshots,
                &lanes,
                source,
                &policy
            )
            .is_err()
    );
    assert!(
        inputs
            .current_native_module_inputs(&submission.session, &snapshots, &lanes, source, &policy)
            .unwrap_err()
            .contains("current native session capture")
    );
}

#[test]
fn current_native_module_inputs_refuse_unsupported_modules_dependencies_and_policy() {
    let text = "theorem T: for X being set holds X = X proof let X be set; thus X = X; end;";
    let fixture = Fixture::new(text.as_bytes());
    let ids = InMemorySessionIdAllocator::new();
    let snapshots = SnapshotRegistry::new();
    let policy = mizar_proof::policy::VerifierPolicy::release();
    for unsupported in [
        format!("import other; {text}"),
        format!(
            "{text} definition let X be set; func Unused: unused X -> set equals X; coherence; end;"
        ),
        format!(
            "{text} {}",
            include_str!(
                "../../../../tests/miz/pass/clusters/pass_advanced_semantics_reduce_registration_001.miz"
            )
        ),
        format!(
            "{text} {}",
            include_str!(
                "../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz"
            )
        ),
        format!("{text} theorem Comp: 0 = 0 by computation(steps: 8);"),
        format!("{text} theorem Broken:"),
        text.replace("thus X = X;", "thus X = X"),
        text.replace("holds X = X", "holds X = Y"),
    ] {
        fixture.write(unsupported.as_bytes());
        let submission = current_module_submission(&fixture, &ids, &snapshots, |_, _, _| {});
        assert!(
            current_module_reuse(&submission, &ids, &snapshots, &policy, None).is_err(),
            "{unsupported}"
        );
        let error = current_module_observation(&submission, &ids, &snapshots, &policy).unwrap_err();
        assert!(
            !error.contains("current native session capture"),
            "{unsupported}: {error}"
        );
    }
    fixture.write(text.as_bytes());
    let dependency = current_module_submission(&fixture, &ids, &snapshots, |draft, _, _| {
        draft
            .dependency_inputs
            .artifacts
            .push(DependencyArtifactRef::new("unused-dependency", hash(0xd1)))
    });
    assert!(
        current_module_observation(&dependency, &ids, &snapshots, &policy)
            .unwrap_err()
            .contains("closed dependency-free profile")
    );
    assert!(current_module_reuse(&dependency, &ids, &snapshots, &policy, None).is_err());
    let open_buffer = current_module_submission(&fixture, &ids, &snapshots, |_, _, sources| {
        sources[0].origin = SourceOriginInput::OpenBuffer {
            uri: format!(
                "file://{}",
                fixture.root.join("alpha/src/main.miz").display()
            ),
            expected_version: 7,
            actual_version: 7,
            text: text.into(),
        }
    });
    assert!(
        current_module_observation(&open_buffer, &ids, &snapshots, &policy)
            .unwrap_err()
            .contains("native Disk source")
    );
    assert!(current_module_reuse(&open_buffer, &ids, &snapshots, &policy, None).is_err());
    let submission = current_module_submission(&fixture, &ids, &snapshots, |_, _, _| {});
    let denied =
        policy.with_kernel_evidence_formats([] as [mizar_proof::policy::KernelEvidenceFormat; 0]);
    assert!(
        current_module_observation(&submission, &ids, &snapshots, &denied)
            .unwrap_err()
            .contains("incomplete")
    );
}

#[cfg(unix)]
#[test]
fn cargo_metadata_is_shared_within_operation_and_reread_on_exit() {
    use std::os::unix::fs::PermissionsExt;
    const TEST: &str = "current::cargo_metadata_is_shared_within_operation_and_reread_on_exit";
    let theorem = "theorem T: for X being set holds X = X proof let X be set; thus X = X; end;";
    let Ok(control) = std::env::var("MIZAR_TEST_METADATA_CONTROL") else {
        let fixture = Fixture::new(theorem.as_bytes());
        let wrapper = fixture.root.join("cargo-probe");
        fs::write(
            &wrapper,
            r#"#!/bin/sh
"$MIZAR_TEST_REAL_CARGO" "$@"
status=$?
if [ "$status" -eq 0 ] && [ -f "$MIZAR_TEST_METADATA_CONTROL/count" ]; then
    count=$(cat "$MIZAR_TEST_METADATA_CONTROL/count")
    count=$((count + 1))
    printf '%s' "$count" > "$MIZAR_TEST_METADATA_CONTROL/count"
    if [ "$count" -eq 1 ] && [ -f "$MIZAR_TEST_METADATA_CONTROL/mutate" ]; then
        manifest=$(cat "$MIZAR_TEST_METADATA_CONTROL/mutate")
        printf '\nproof_evidence=true\n' >> "$manifest"
    fi
fi
exit "$status"
"#,
        )
        .unwrap();
        fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o700)).unwrap();
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", TEST, "--nocapture"])
            .env("CARGO", &wrapper)
            .env("MIZAR_TEST_REAL_CARGO", env!("CARGO"))
            .env("MIZAR_TEST_METADATA_CONTROL", &fixture.root)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
        return;
    };
    let control = PathBuf::from(control);
    for mutate in [false, true] {
        for operation in ["policy", "inputs", "reuse", "claim", "refusal"] {
            let _ = fs::remove_file(control.join("count"));
            let _ = fs::remove_file(control.join("mutate"));
            let fixture = ScopedCargoPolicyFixture::new(theorem, "", "", BuildTargets::default());
            let policy = fixture.policy(None, &[]).unwrap();
            let (inputs, _) = native_disk_lookup_context(&fixture.submission, &fixture.ids);
            let source = inputs.snapshot.source_versions[0].source_id;
            fs::write(control.join("count"), "0").unwrap();
            if mutate {
                fs::write(
                    control.join("mutate"),
                    fixture.fixture.root.join("Cargo.toml").to_str().unwrap(),
                )
                .unwrap();
            }
            let unresolved = mizar_proof::policy::VerifierPolicy::development();
            let result = match operation {
                "policy" => fixture.policy(None, &[]).map(|_| ()),
                "inputs" | "refusal" => inputs
                    .current_native_module_inputs(
                        &fixture.submission.session,
                        &fixture.snapshots,
                        &fixture.lanes,
                        source,
                        if operation == "refusal" {
                            &unresolved
                        } else {
                            &policy
                        },
                    )
                    .map(|_| ()),
                "reuse" => inputs
                    .current_native_module_reuse(
                        &fixture.submission.session,
                        &fixture.snapshots,
                        &fixture.lanes,
                        source,
                        &policy,
                        None,
                    )
                    .map(|_| ()),
                "claim" => fixture.claim(&policy).map(|_| ()),
                _ => unreachable!(),
            };
            assert_eq!(
                fs::read_to_string(control.join("count")).unwrap(),
                "2",
                "{operation} mutate={mutate}"
            );
            if mutate {
                assert_eq!(
                    result.unwrap_err(),
                    "native config content mismatch",
                    "{operation}"
                );
            } else if operation == "refusal" {
                assert!(result.unwrap_err().contains("resolved effective policy"));
            } else {
                result.unwrap();
            }
        }
    }
}
