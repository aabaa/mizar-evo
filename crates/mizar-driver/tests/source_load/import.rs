use super::*;

#[test]
fn import_discovery_preserves_legacy_submit_and_supplied_overlay_precedence() {
    for mode in ["legacy", "complete", "package_only"] {
        let fixture = WorkspaceLeafFixture::new(
            b"import alpha.leaf;\ntheorem T: a combine b = a;\n",
            b"definition\nlet x, y be set;\npublic func Infix: x combine y -> set equals x;\nend;\n",
            None,
            usize::MAX,
        );
        let overlay = match mode {
            "complete" => complete_leaf_import_overlay(),
            "package_only" => ModuleDependencyOverlay::package_only(Vec::new()),
            _ => ModuleDependencyOverlay::unavailable(),
        };
        let (request, input) = fixture.scheduled_request(overlay, Vec::new(), Vec::new());
        let mut driver = fixture.scheduled_driver();
        if mode == "legacy" {
            let error = driver
                .submit(
                    request,
                    &fixture.ids,
                    &SnapshotRegistry::new(),
                    input,
                    Default::default(),
                )
                .unwrap_err();
            assert!(matches!(error, DriverSubmitError::TaskGraph { .. }));
            continue;
        }
        let submission = driver
            .submit(
                request,
                &fixture.ids,
                &SnapshotRegistry::new(),
                input,
                SubmitOptions {
                    discover_imports: true,
                    ..Default::default()
                },
            )
            .unwrap();
        let graph = submission.task_graph.as_ref().unwrap();
        let main = fixture.task(TaskKind::Frontend, "main");
        let leaf = fixture.task(TaskKind::Frontend, "leaf");
        let semantic = graph
            .tasks()
            .iter()
            .find(|task| task.kind == TaskKind::ModuleResolve && task.unit == main.unit)
            .unwrap();
        assert_eq!(
            semantic.dependency_coverage,
            if mode == "complete" {
                DependencyCoverage::Complete
            } else {
                DependencyCoverage::PackageConservative
            }
        );
        assert_eq!(
            graph
                .edges()
                .iter()
                .filter(|edge| { edge.dependent == main.id && edge.dependency == leaf.id })
                .count(),
            usize::from(mode == "complete")
        );
        let run = submission.scheduler_run.as_ref().unwrap();
        let result = &run.phase_results[&main.id][0];
        assert_eq!(
            result.status,
            if mode == "complete" {
                PhaseStatus::Complete
            } else {
                PhaseStatus::Blocking
            }
        );
    }
}

fn captured_native_execution_fixture(
    text: &str,
) -> (
    Fixture,
    InMemorySessionIdAllocator,
    SnapshotRegistry<InMemorySessionIdAllocator>,
    mizar_driver::request::BuildSession,
    DriverSubmitInput<StaticSourceLayout>,
    BuildSnapshotId,
) {
    let fixture = Fixture::new(text.as_bytes());
    let ids = InMemorySessionIdAllocator::new();
    let snapshots = SnapshotRegistry::new();
    let (mut draft, _) = fixture.submit_request(vec![], vec![]);
    draft.source_inputs.versions.clear();
    let captured_input = SourceInput {
        package_id: fixture.version.package_id.clone(),
        module_path: fixture.version.module_path.clone(),
        normalized_path: fixture.version.normalized_path.clone(),
        edition: fixture.version.edition.clone(),
        origin: SourceOriginInput::Disk {
            path: "src/main.miz".into(),
        },
    };
    let session = draft
        .capture_sources(
            &ids,
            &snapshots,
            vec![(
                DiskSourceLoader::new(fixture.root.join("alpha")),
                captured_input,
            )],
        )
        .unwrap();
    let snapshot = session.captured().snapshot().id;
    let input = fixture.submit_request(vec![], vec![]).1;
    (fixture, ids, snapshots, session, input, snapshot)
}

fn captured_open_buffer_execution_fixture(
    text: &str,
    generation: u64,
) -> (
    Fixture,
    InMemorySessionIdAllocator,
    SnapshotRegistry<InMemorySessionIdAllocator>,
    mizar_driver::request::BuildSession,
    DriverSubmitInput<StaticSourceLayout>,
    BuildSnapshotId,
) {
    use std::sync::Arc;

    let fixture = Fixture::new(text.as_bytes());
    let ids = InMemorySessionIdAllocator::new();
    let snapshots = SnapshotRegistry::new();
    let (mut draft, _) = fixture.submit_request(vec![], vec![]);
    draft.generation = BuildRequestGeneration::new(generation);
    draft.source_inputs.versions.clear();
    let package_root = fixture.root.join("alpha");
    let captured_input = SourceInput {
        package_id: fixture.version.package_id.clone(),
        module_path: fixture.version.module_path.clone(),
        normalized_path: fixture.version.normalized_path.clone(),
        edition: fixture.version.edition.clone(),
        origin: SourceOriginInput::OpenBuffer {
            uri: format!("file://{}", package_root.join("src/main.miz").display()),
            expected_version: 7,
            actual_version: 7,
            text: Arc::from(text),
        },
    };
    let session = draft
        .capture_sources(
            &ids,
            &snapshots,
            vec![(DiskSourceLoader::new(package_root), captured_input)],
        )
        .unwrap();
    let snapshot = session.captured().snapshot().id;
    let input = fixture.submit_request(vec![], vec![]).1;
    (fixture, ids, snapshots, session, input, snapshot)
}

struct ObservationLookalikeService {
    descriptor: mizar_driver::registry::PhaseDescriptor,
    status: PhaseStatus,
    invalid_result: bool,
    tokens: std::sync::Arc<std::sync::Mutex<Vec<Option<mizar_build::cancel::CancellationToken>>>>,
}

impl mizar_driver::registry::PhaseService for ObservationLookalikeService {
    fn phase(&self) -> mizar_driver::registry::PhaseDescriptor {
        self.descriptor.clone()
    }

    fn cache_key(
        &self,
        _input: &PhaseInput,
        _context: &mizar_driver::registry::PhaseCacheContext,
    ) -> PhaseCacheIntent {
        PhaseCacheIntent::NoKey {
            reason: "lookalike observation control".into(),
        }
    }

    fn execute(
        &self,
        _input: PhaseInput,
        context: mizar_driver::registry::PhaseExecutionContext<'_>,
    ) -> mizar_driver::registry::PhaseResult {
        self.tokens.lock().unwrap().push(context.cancellation);
        let mut result = mizar_driver::registry::PhaseResult::complete();
        result.status = self.status;
        if self.invalid_result {
            result.diagnostics.push(
                DiagnosticSink::new(DiagnosticProducerScope::new(
                    DiagnosticPhase::Frontend,
                    snapshot_id(0xee),
                    "invalid observation result",
                ))
                .into_batch(),
            );
        }
        result
    }
}

struct ObservationTestInputs;

impl PhaseDispatchInputProvider<BuildTask> for ObservationTestInputs {
    fn dispatch_input_for_task(
        &self,
        request: PhaseDispatchInputRequest<'_, BuildTask>,
    ) -> Result<Option<PhaseDispatchInputBundle>, DispatchInputError> {
        Ok(Some(PhaseDispatchInputBundle::without_parent_outputs(
            request.snapshot(),
            hash(1),
            Vec::new(),
        )))
    }
}

#[test]
fn observed_non_native_cancelled_lookalike_does_not_create_a_receipt() {
    for (status, invalid_result) in [
        (PhaseStatus::Cancelled, false),
        (PhaseStatus::Cancelled, true),
        (PhaseStatus::Fatal, false),
    ] {
        let (_fixture, ids, snapshots, session, mut input, snapshot) =
            captured_open_buffer_execution_fixture("theorem T: a = a;\n", 0);
        let mut native_registry = PhaseRegistryBuilder::new();
        native_registry
            .register_source_load()
            .register_frontend(Vec::new());
        let native_registry = native_registry.build().unwrap();
        let tokens = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut builder = PhaseRegistryBuilder::new();
        builder
            .register(ObservationLookalikeService {
                descriptor: native_registry
                    .descriptor_for_phase(PipelinePhase::SourceLoad)
                    .unwrap()
                    .clone(),
                status: PhaseStatus::Complete,
                invalid_result: false,
                tokens: tokens.clone(),
            })
            .register(ObservationLookalikeService {
                descriptor: native_registry
                    .descriptor_for_phase(PipelinePhase::Frontend)
                    .unwrap()
                    .clone(),
                status,
                invalid_result,
                tokens: tokens.clone(),
            });
        for requirement in mizar_driver::registry::required_phase_services() {
            if requirement
                .phases
                .iter()
                .any(|phase| matches!(phase, PipelinePhase::SourceLoad | PipelinePhase::Frontend))
            {
                continue;
            }
            builder.register(ObservationLookalikeService {
                descriptor: mizar_driver::registry::PhaseDescriptor::new(
                    requirement.service_name,
                    requirement.owner,
                    requirement.phases.to_vec(),
                    "observation-control-v1",
                    requirement.service_name,
                )
                .unwrap(),
                status: PhaseStatus::Complete,
                invalid_result: false,
                tokens: tokens.clone(),
            });
        }
        input.phase_dispatch_inputs = Some(Box::new(ObservationTestInputs));
        let mut driver = CompilerDriver::new(builder.build().unwrap());
        let accepted = driver
            .start_captured_observed(session, &ids, &snapshots, input, SubmitOptions::default())
            .unwrap();
        let session_id = accepted.session.id();
        let frontend = accepted
            .task_graph
            .as_ref()
            .unwrap()
            .tasks()
            .iter()
            .find(|task| task.kind == TaskKind::Frontend)
            .unwrap()
            .id
            .clone();
        while driver.pending_task(session_id).map(|task| task.id.clone()) != Some(frontend.clone())
        {
            assert!(
                driver
                    .progress(session_id, &ids, &snapshots)
                    .unwrap()
                    .is_none()
            );
        }
        let delivered = if !invalid_result && status == PhaseStatus::Cancelled {
            let outcome = driver.cancel(
                session_id,
                mizar_driver::driver::DriverCancelReason::Shutdown,
                &snapshots,
            );
            assert_eq!(outcome.state, Some(BuildSessionState::Cancelling));
            Some(CancellationToken {
                snapshot,
                generation: driver.cancellation_policy(session_id).unwrap().generation(),
                reason: CancellationReason::Shutdown,
            })
        } else {
            None
        };
        let mut terminal = None;
        while terminal.is_none() {
            terminal = driver.progress(session_id, &ids, &snapshots).unwrap();
        }
        let terminal = terminal.unwrap();
        let run = terminal.scheduler_run.as_ref().unwrap();
        if invalid_result {
            assert!(!run.phase_results.contains_key(&frontend));
            assert!(
                run.task_states
                    .iter()
                    .any(|task| task.task_id == frontend && task.state == TaskState::Failed)
            );
        } else {
            assert_eq!(run.phase_results[&frontend][0].status, status);
        }
        assert_eq!(tokens.lock().unwrap().last().cloned(), Some(delivered));
        assert!(matches!(
            driver.native_checkpoint_observations(session_id),
            mizar_driver::driver::NativeCheckpointObservations::Enabled(observations)
                if observations.is_empty()
        ));
    }
}

#[test]
fn observed_open_buffer_frontend_receipt_survives_shutdown_drainage_and_replay() {
    let (fixture, ids, snapshots, session, input, snapshot) =
        captured_open_buffer_execution_fixture("theorem T: a = a;\n", 0);
    let (mut driver, _) = import_discovered_native_index_driver(snapshot, &["main"]);
    let mut disabled_driver = import_discovered_native_index_driver(snapshot, &["main"]).0;
    let disabled = disabled_driver
        .start_captured(
            session.clone(),
            &ids,
            &snapshots,
            fixture.submit_request(vec![], vec![]).1,
            SubmitOptions::default(),
        )
        .unwrap();
    assert!(matches!(
        disabled_driver.native_checkpoint_observations(disabled.session.id()),
        mizar_driver::driver::NativeCheckpointObservations::Disabled
    ));
    let accepted = driver
        .start_captured_observed(session, &ids, &snapshots, input, SubmitOptions::default())
        .unwrap();
    let session_id = accepted.session.id();
    let frontend = accepted
        .task_graph
        .as_ref()
        .unwrap()
        .tasks()
        .iter()
        .find(|task| task.kind == TaskKind::Frontend)
        .unwrap()
        .id
        .clone();
    let unknown = ids.next_session_id().unwrap();
    assert!(matches!(
        driver.native_checkpoint_observations(unknown),
        mizar_driver::driver::NativeCheckpointObservations::UnknownSession
    ));
    assert!(matches!(
        driver.native_checkpoint_observations(session_id),
        mizar_driver::driver::NativeCheckpointObservations::Enabled(observations)
            if observations.is_empty()
    ));
    while driver.pending_task(session_id).map(|task| task.id.clone()) != Some(frontend.clone()) {
        assert!(
            driver
                .progress(session_id, &ids, &snapshots)
                .unwrap()
                .is_none()
        );
    }
    let cancelled = driver.cancel(
        session_id,
        mizar_driver::driver::DriverCancelReason::Shutdown,
        &snapshots,
    );
    assert!(cancelled.changed);
    assert_eq!(cancelled.state, Some(BuildSessionState::Cancelling));
    let expected_token = CancellationToken {
        snapshot,
        generation: driver.cancellation_policy(session_id).unwrap().generation(),
        reason: CancellationReason::Shutdown,
    };
    let repeated_while_cancelling = driver.cancel(
        session_id,
        mizar_driver::driver::DriverCancelReason::ExplicitRequest,
        &snapshots,
    );
    assert!(!repeated_while_cancelling.changed);
    assert_eq!(
        repeated_while_cancelling.state,
        Some(BuildSessionState::Cancelling)
    );
    assert_eq!(
        driver.cancellation_policy(session_id).unwrap().generation(),
        expected_token.generation
    );
    let mut terminal = None;
    while terminal.is_none() {
        terminal = driver.progress(session_id, &ids, &snapshots).unwrap();
    }
    let terminal = terminal.unwrap();
    assert_eq!(
        terminal.session.state(),
        BuildSessionState::Finished(BuildSessionOutcome::Cancelled)
    );
    let result = &terminal.scheduler_run.as_ref().unwrap().phase_results[&frontend][0];
    assert_eq!(result.status, PhaseStatus::Cancelled);
    assert!(result.output_refs.is_empty());
    let observation = match driver.native_checkpoint_observations(session_id) {
        mizar_driver::driver::NativeCheckpointObservations::Enabled(observations) => {
            assert_eq!(observations.len(), 1);
            observations[0].clone()
        }
        other => panic!("expected retained observation, got {other:?}"),
    };
    assert_eq!(observation.session, session_id);
    assert_eq!(observation.task, frontend);
    assert_eq!(
        observation.checkpoint,
        mizar_driver::driver::NativeCheckpoint::FrontendServiceEntry
    );
    assert_eq!(observation.input_snapshot, snapshot);
    assert_eq!(observation.cancellation, expected_token);
    let events = driver.events(session_id);
    assert_eq!(
        events
            .events()
            .iter()
            .filter(|event| matches!(event.kind, BuildEventKind::SessionFinished { .. }))
            .count(),
        1
    );
    let repeated = driver.cancel(
        session_id,
        mizar_driver::driver::DriverCancelReason::ExplicitRequest,
        &snapshots,
    );
    assert!(!repeated.changed);
    assert_eq!(driver.events(session_id).events(), events.events());
    assert_eq!(
        driver.native_checkpoint_observations(session_id),
        mizar_driver::driver::NativeCheckpointObservations::Enabled(std::slice::from_ref(
            &observation
        ))
    );
    assert_eq!(
        driver.progress(session_id, &ids, &snapshots).unwrap(),
        Some(terminal)
    );
    assert_eq!(driver.events(session_id).events(), events.events());
}

#[test]
fn observed_equal_snapshot_replacement_keeps_receipts_session_scoped() {
    let (fixture, ids, snapshots, old, old_input, snapshot) =
        captured_open_buffer_execution_fixture("theorem T: a = a;\n", 0);
    let (mut driver, _) = import_discovered_native_index_driver(snapshot, &["main"]);
    let old_accepted = driver
        .start_captured_observed(old, &ids, &snapshots, old_input, SubmitOptions::default())
        .unwrap();
    let old_id = old_accepted.session.id();
    let old_frontend = old_accepted
        .task_graph
        .as_ref()
        .unwrap()
        .tasks()
        .iter()
        .find(|task| task.kind == TaskKind::Frontend)
        .unwrap()
        .id
        .clone();
    while driver.pending_task(old_id).map(|task| task.id.clone()) != Some(old_frontend.clone()) {
        assert!(driver.progress(old_id, &ids, &snapshots).unwrap().is_none());
    }
    let (mut replacement_draft, _) = fixture.submit_request(vec![], vec![]);
    replacement_draft.generation = BuildRequestGeneration::new(1);
    replacement_draft.source_inputs.versions.clear();
    let package_root = fixture.root.join("alpha");
    let replacement_source = SourceInput {
        package_id: fixture.version.package_id.clone(),
        module_path: fixture.version.module_path.clone(),
        normalized_path: fixture.version.normalized_path.clone(),
        edition: fixture.version.edition.clone(),
        origin: SourceOriginInput::OpenBuffer {
            uri: format!("file://{}", package_root.join("src/main.miz").display()),
            expected_version: 7,
            actual_version: 7,
            text: std::sync::Arc::from("theorem T: a = a;\n"),
        },
    };
    let replacement = replacement_draft
        .capture_sources(
            &ids,
            &snapshots,
            vec![(DiskSourceLoader::new(package_root), replacement_source)],
        )
        .unwrap();
    let replacement_snapshot = replacement.captured().snapshot().id;
    let replacement_input = fixture.submit_request(vec![], vec![]).1;
    assert_eq!(replacement_snapshot, snapshot);
    let replacement = driver
        .start_captured_observed(
            replacement,
            &ids,
            &snapshots,
            replacement_input,
            SubmitOptions::default(),
        )
        .unwrap();
    let replacement_id = replacement.session.id();
    assert_ne!(old_id, replacement_id);
    let replacement_graph_size = replacement.task_graph.as_ref().unwrap().tasks().len();
    let superseded = driver.cancel(
        old_id,
        mizar_driver::driver::DriverCancelReason::Superseded,
        &snapshots,
    );
    assert!(superseded.changed);
    assert_eq!(superseded.state, Some(BuildSessionState::Cancelling));
    let expected_token = CancellationToken {
        snapshot,
        generation: driver.cancellation_policy(old_id).unwrap().generation(),
        reason: CancellationReason::SupersededSnapshot,
    };
    let mut old_terminal = None;
    while old_terminal.is_none() {
        old_terminal = driver.progress(old_id, &ids, &snapshots).unwrap();
    }
    let old_terminal = old_terminal.unwrap();
    assert_eq!(
        old_terminal.session.state(),
        BuildSessionState::Finished(BuildSessionOutcome::Superseded)
    );
    assert!(
        old_terminal
            .scheduler_run
            .as_ref()
            .unwrap()
            .phase_results
            .is_empty()
    );
    let old_observation = match driver.native_checkpoint_observations(old_id) {
        mizar_driver::driver::NativeCheckpointObservations::Enabled(observations) => {
            assert_eq!(observations.len(), 1);
            observations[0].clone()
        }
        other => panic!("expected retained old receipt, got {other:?}"),
    };
    assert_eq!(old_observation.session, old_id);
    assert_eq!(old_observation.task, old_frontend);
    assert_eq!(old_observation.input_snapshot, snapshot);
    assert_eq!(old_observation.cancellation, expected_token);
    assert!(matches!(
        driver.native_checkpoint_observations(replacement_id),
        mizar_driver::driver::NativeCheckpointObservations::Enabled(observations)
            if observations.is_empty()
    ));
    assert!(
        driver
            .cancellation_policy(replacement_id)
            .unwrap()
            .cancelled_tasks()
            .is_empty()
    );
    let old_events = driver.events(old_id);
    assert!(
        old_events
            .events()
            .iter()
            .any(|event| matches!(event.kind, BuildEventKind::PublicationSuppressed))
    );
    assert!(
        !old_events
            .events()
            .iter()
            .any(|event| matches!(event.kind, BuildEventKind::SnapshotPublished { .. }))
    );
    let mut steps = 0;
    let mut replacement_terminal = None;
    while replacement_terminal.is_none() {
        steps += 1;
        assert!(steps <= replacement_graph_size + 2);
        replacement_terminal = driver.progress(replacement_id, &ids, &snapshots).unwrap();
    }
    assert!(replacement_terminal.unwrap().session.is_terminal());
    assert!(matches!(
        driver.native_checkpoint_observations(replacement_id),
        mizar_driver::driver::NativeCheckpointObservations::Enabled(observations)
            if observations.is_empty()
    ));
}

#[test]
fn captured_native_execution_yields_and_matches_synchronous_completion() {
    let (fixture, ids, snapshots, session, input, snapshot) =
        captured_native_execution_fixture("theorem T: a = a;\n");
    let (mut sync_driver, _) = import_discovered_native_index_driver(snapshot, &["main"]);
    let expected = sync_driver
        .submit_captured(
            session.clone(),
            &ids,
            &snapshots,
            fixture.submit_request(vec![], vec![]).1,
            SubmitOptions::default(),
        )
        .unwrap();

    let (mut driver, _) = import_discovered_native_index_driver(snapshot, &["main"]);
    let accepted = driver
        .start_captured(
            session.clone(),
            &ids,
            &snapshots,
            input,
            SubmitOptions::default(),
        )
        .unwrap();
    let session_id = accepted.session.id();
    assert_eq!(accepted.session.state(), BuildSessionState::Running);
    assert!(accepted.scheduler_run.is_none());
    assert_eq!(accepted.session.captured().snapshot().id, snapshot);
    assert_eq!(
        accepted.session.captured().native_sources().unwrap()[0]
            .1
            .source_hash,
        session.captured().native_sources().unwrap()[0]
            .1
            .source_hash
    );

    let task_count = accepted.task_graph.as_ref().unwrap().tasks().len();
    let mut steps = 0;
    while let Some(task) = driver.pending_task(session_id).cloned() {
        if matches!(task.kind, TaskKind::SourceLoad | TaskKind::Frontend) {
            break;
        }
        steps += 1;
        assert!(
            steps <= task_count + 2,
            "progress exceeded the graph boundary allowance"
        );
        assert!(
            driver
                .progress(session_id, &ids, &snapshots)
                .unwrap()
                .is_none()
        );
    }
    assert!(matches!(
        driver.pending_task(session_id).map(|task| task.kind),
        Some(TaskKind::SourceLoad | TaskKind::Frontend)
    ));

    let mut terminal = None;
    while terminal.is_none() {
        steps += 1;
        assert!(
            steps <= task_count + 2,
            "progress exceeded the graph boundary allowance"
        );
        terminal = driver.progress(session_id, &ids, &snapshots).unwrap();
    }
    let terminal = terminal.unwrap();
    assert_eq!(terminal, expected);
    assert_eq!(
        driver.terminal_submission(session_id, &snapshots),
        Some(expected.clone())
    );
    assert_eq!(
        driver.progress(session_id, &ids, &snapshots).unwrap(),
        Some(expected.clone())
    );
    assert_eq!(
        driver.events(session_id).events(),
        sync_driver.events(session_id).events()
    );
    assert_eq!(
        driver
            .events(session_id)
            .events()
            .iter()
            .filter(|event| matches!(event.kind, BuildEventKind::SessionFinished { .. }))
            .count(),
        1
    );
    let (mut observed_driver, _) = import_discovered_native_index_driver(snapshot, &["main"]);
    let observed = observed_driver
        .start_captured_observed(
            session.clone(),
            &ids,
            &snapshots,
            fixture.submit_request(vec![], vec![]).1,
            SubmitOptions::default(),
        )
        .unwrap();
    let observed_id = observed.session.id();
    let observed_graph_size = observed.task_graph.as_ref().unwrap().tasks().len();
    assert!(matches!(
        observed_driver.native_checkpoint_observations(observed_id),
        mizar_driver::driver::NativeCheckpointObservations::Enabled(observations)
            if observations.is_empty()
    ));
    let mut observed_steps = 0;
    let mut observed_terminal = None;
    while observed_terminal.is_none() {
        observed_steps += 1;
        assert!(observed_steps <= observed_graph_size + 2);
        observed_terminal = observed_driver
            .progress(observed_id, &ids, &snapshots)
            .unwrap();
    }
    let observed_terminal = observed_terminal.unwrap();
    assert_eq!(observed_terminal, expected);
    assert_eq!(
        observed_driver.events(observed_id).events(),
        sync_driver.events(session_id).events()
    );
    assert!(matches!(
        observed_driver.native_checkpoint_observations(observed_id),
        mizar_driver::driver::NativeCheckpointObservations::Enabled(observations)
            if observations.is_empty()
    ));
    assert!(
        !observed_driver
            .cancel(
                observed_id,
                mizar_driver::driver::DriverCancelReason::ExplicitRequest,
                &snapshots,
            )
            .changed
    );
    assert!(matches!(
        observed_driver.native_checkpoint_observations(observed_id),
        mizar_driver::driver::NativeCheckpointObservations::Enabled(observations)
            if observations.is_empty()
    ));
    let finished = driver.cancel(
        session_id,
        mizar_driver::driver::DriverCancelReason::ExplicitRequest,
        &snapshots,
    );
    assert!(!finished.changed);
    assert_eq!(finished.state, Some(terminal.session.state()));
    let unknown_id = ids.next_session_id().unwrap();
    let unknown = driver.cancel(
        unknown_id,
        mizar_driver::driver::DriverCancelReason::Shutdown,
        &snapshots,
    );
    assert!(!unknown.changed);
    assert_eq!(unknown.state, None);
    assert!(!driver.events(unknown_id).known_session);

    let (
        _failed_fixture,
        failed_ids,
        failed_snapshots,
        failed_session,
        mut failed_input,
        failed_snapshot,
    ) = captured_native_execution_fixture("theorem T: a = a;\n");
    failed_input.workspace_packages.clear();
    let failed_session_id = failed_session.id();
    let (mut failed_driver, _) = import_discovered_native_index_driver(failed_snapshot, &["main"]);
    let error = failed_driver
        .start_captured(
            failed_session,
            &failed_ids,
            &failed_snapshots,
            failed_input,
            SubmitOptions::default(),
        )
        .unwrap_err();
    let DriverSubmitError::Planning {
        session: stored_error_session,
        diagnostics,
    } = error
    else {
        panic!("expected a structured planning failure, got {error:?}");
    };
    assert!(!diagnostics.diagnostics().is_empty());
    assert_eq!(stored_error_session.id(), failed_session_id);
    assert_eq!(
        stored_error_session.state(),
        BuildSessionState::Finished(BuildSessionOutcome::Failed)
    );
    assert_eq!(
        failed_driver
            .session(failed_session_id)
            .map(|stored| stored.state()),
        Some(BuildSessionState::Finished(BuildSessionOutcome::Failed))
    );
    assert!(failed_driver.pending_task(failed_session_id).is_none());
    assert!(
        failed_driver
            .terminal_submission(failed_session_id, &failed_snapshots)
            .is_none()
    );
    assert!(failed_driver.events(failed_session_id).known_session);
    drop(fixture);
}

#[test]
fn captured_native_frontend_cancellation_reaches_the_real_service_checkpoint() {
    for (reason, replace_snapshot) in [
        (
            mizar_driver::driver::DriverCancelReason::ExplicitRequest,
            false,
        ),
        (mizar_driver::driver::DriverCancelReason::Shutdown, false),
        (mizar_driver::driver::DriverCancelReason::Superseded, false),
        (mizar_driver::driver::DriverCancelReason::Superseded, true),
    ] {
        let (fixture, ids, snapshots, session, input, snapshot) =
            captured_native_execution_fixture("theorem T: a = a;\n");
        let (mut driver, owner) = import_discovered_native_index_driver(snapshot, &["main"]);
        let accepted = driver
            .start_captured(session, &ids, &snapshots, input, SubmitOptions::default())
            .unwrap();
        let session_id = accepted.session.id();
        let task_count = accepted.task_graph.as_ref().unwrap().tasks().len();
        let frontend = accepted
            .task_graph
            .as_ref()
            .unwrap()
            .tasks()
            .iter()
            .find(|task| task.kind == TaskKind::Frontend)
            .unwrap()
            .id
            .clone();
        let mut steps = 0;
        while driver.pending_task(session_id).map(|task| task.id.clone()) != Some(frontend.clone())
        {
            steps += 1;
            assert!(
                steps <= task_count + 2,
                "progress exceeded the graph boundary allowance"
            );
            assert!(
                driver
                    .progress(session_id, &ids, &snapshots)
                    .unwrap()
                    .is_none()
            );
        }
        assert_eq!(driver.pending_task(session_id).unwrap().id, frontend);

        let superseding = if replace_snapshot {
            fixture.write(b"theorem Other: b = b;\n");
            let (mut draft, _) = fixture.submit_request(vec![], vec![]);
            draft.generation = BuildRequestGeneration::new(1);
            draft.source_inputs.versions.clear();
            let replacement_source = SourceInput {
                package_id: fixture.version.package_id.clone(),
                module_path: fixture.version.module_path.clone(),
                normalized_path: fixture.version.normalized_path.clone(),
                edition: fixture.version.edition.clone(),
                origin: SourceOriginInput::Disk {
                    path: "src/main.miz".into(),
                },
            };
            let replacement = draft
                .capture_sources(
                    &ids,
                    &snapshots,
                    vec![(
                        DiskSourceLoader::new(fixture.root.join("alpha")),
                        replacement_source,
                    )],
                )
                .unwrap();
            let replacement_snapshot = replacement.captured().snapshot().id;
            assert_ne!(snapshot, replacement_snapshot);
            owner
                .replace_current_snapshot(snapshot, replacement_snapshot)
                .unwrap();
            let replacement = driver
                .start_captured(
                    replacement,
                    &ids,
                    &snapshots,
                    fixture.submit_request(vec![], vec![]).1,
                    SubmitOptions::default(),
                )
                .unwrap();
            Some((
                replacement.session.id(),
                replacement.task_graph.unwrap().tasks().len(),
            ))
        } else {
            None
        };

        let outcome = driver.cancel(session_id, reason, &snapshots);
        assert!(outcome.changed);
        assert_eq!(outcome.state, Some(BuildSessionState::Cancelling));
        let mut terminal = None;
        while terminal.is_none() {
            steps += 1;
            assert!(
                steps <= task_count + 2,
                "progress exceeded the graph boundary allowance"
            );
            terminal = driver.progress(session_id, &ids, &snapshots).unwrap();
        }
        let terminal = terminal.unwrap();
        assert_eq!(
            terminal.session.state(),
            BuildSessionState::Finished(
                if reason == mizar_driver::driver::DriverCancelReason::Superseded {
                    BuildSessionOutcome::Superseded
                } else {
                    BuildSessionOutcome::Cancelled
                }
            )
        );
        let run = terminal.scheduler_run.as_ref().unwrap();
        if replace_snapshot {
            assert!(run.phase_results.is_empty());
            assert!(run.task_states.iter().any(|task| {
                task.task_id == frontend
                    && task.state == mizar_build::scheduler::TaskState::Cancelled
            }));
        } else {
            let cancelled = run.phase_results[&frontend].first().unwrap();
            assert_eq!(cancelled.status, PhaseStatus::Cancelled);
            assert!(cancelled.output_refs.is_empty());
        }
        let events = driver.events(session_id);
        assert_eq!(
            events
                .events()
                .iter()
                .filter(|event| matches!(event.kind, BuildEventKind::SessionFinished { .. }))
                .count(),
            1
        );
        assert!(
            !events
                .events()
                .iter()
                .any(|event| matches!(event.kind, BuildEventKind::SnapshotPublished { .. }))
        );
        if replace_snapshot {
            assert!(
                events
                    .events()
                    .iter()
                    .any(|event| { matches!(event.kind, BuildEventKind::PublicationSuppressed) })
            );
            let (replacement_id, replacement_graph_size) = superseding.unwrap();
            let mut replacement_steps = 0;
            let mut replacement_terminal = None;
            while replacement_terminal.is_none() {
                replacement_steps += 1;
                assert!(replacement_steps <= replacement_graph_size + 2);
                replacement_terminal = driver.progress(replacement_id, &ids, &snapshots).unwrap();
            }
            let replacement_terminal = replacement_terminal.unwrap();
            assert!(matches!(
                replacement_terminal.session.state(),
                BuildSessionState::Finished(BuildSessionOutcome::Blocked)
                    | BuildSessionState::Finished(BuildSessionOutcome::Succeeded)
                    | BuildSessionState::Finished(BuildSessionOutcome::Failed)
            ));
        }
        let repeated = driver.cancel(session_id, reason, &snapshots);
        assert!(!repeated.changed);
        assert_eq!(repeated.state, Some(terminal.session.state()));
        assert_eq!(driver.events(session_id).events(), events.events());
        drop(fixture);
    }
}

#[test]
fn equal_snapshot_native_executions_on_distinct_lanes_keep_signals_and_outputs_isolated() {
    let fixture = Fixture::new(b"theorem T: a = a;\n");
    let ids = InMemorySessionIdAllocator::new();
    let snapshots = SnapshotRegistry::new();
    let capture = |lane, generation| {
        let (mut draft, _) = fixture.submit_request(vec![], vec![]);
        draft.lane = BuildLaneId::new(lane);
        draft.generation = BuildRequestGeneration::new(generation);
        draft.source_inputs.versions.clear();
        let captured_input = SourceInput {
            package_id: fixture.version.package_id.clone(),
            module_path: fixture.version.module_path.clone(),
            normalized_path: fixture.version.normalized_path.clone(),
            edition: fixture.version.edition.clone(),
            origin: SourceOriginInput::Disk {
                path: "src/main.miz".into(),
            },
        };
        let session = draft
            .capture_sources(
                &ids,
                &snapshots,
                vec![(
                    DiskSourceLoader::new(fixture.root.join("alpha")),
                    captured_input,
                )],
            )
            .unwrap();
        (session, fixture.submit_request(vec![], vec![]).1)
    };
    for (replacement_lane, replacement_generation) in [(1, 1), (2, 0)] {
        let (old, old_input) = capture(1, 0);
        let (replacement, replacement_input) = capture(replacement_lane, replacement_generation);
        let snapshot = old.captured().snapshot().id;
        assert_eq!(replacement.captured().snapshot().id, snapshot);
        let (mut driver, owner) = import_discovered_native_index_driver(snapshot, &["main"]);
        let old_accepted = driver
            .start_captured_observed(old, &ids, &snapshots, old_input, SubmitOptions::default())
            .unwrap();
        let old_id = old_accepted.session.id();
        assert!(matches!(
            driver.native_checkpoint_observations(old_id),
            mizar_driver::driver::NativeCheckpointObservations::Enabled(observations)
                if observations.is_empty()
        ));
        let old_graph_size = old_accepted.task_graph.as_ref().unwrap().tasks().len();
        let old_source_load = old_accepted
            .task_graph
            .as_ref()
            .unwrap()
            .tasks()
            .iter()
            .find(|task| task.kind == TaskKind::SourceLoad)
            .unwrap()
            .id
            .clone();
        let mut old_steps = 0;
        while driver.pending_task(old_id).map(|task| task.id.clone())
            != Some(old_source_load.clone())
        {
            old_steps += 1;
            assert!(old_steps <= old_graph_size + 2);
            assert!(driver.progress(old_id, &ids, &snapshots).unwrap().is_none());
        }

        let new_accepted = driver
            .start_captured_observed(
                replacement,
                &ids,
                &snapshots,
                replacement_input,
                SubmitOptions::default(),
            )
            .unwrap();
        let new_id = new_accepted.session.id();
        assert!(matches!(
            driver.native_checkpoint_observations(new_id),
            mizar_driver::driver::NativeCheckpointObservations::Enabled(observations)
                if observations.is_empty()
        ));
        assert_ne!(old_id, new_id);
        let new_frontend = new_accepted
            .task_graph
            .as_ref()
            .unwrap()
            .tasks()
            .iter()
            .find(|task| task.kind == TaskKind::Frontend)
            .unwrap()
            .id
            .clone();
        let new_graph_size = new_accepted.task_graph.as_ref().unwrap().tasks().len();

        let cancelled = driver.cancel(
            old_id,
            mizar_driver::driver::DriverCancelReason::Superseded,
            &snapshots,
        );
        assert!(cancelled.changed);
        assert_eq!(cancelled.state, Some(BuildSessionState::Cancelling));
        let mut old_terminal = None;
        while old_terminal.is_none() {
            old_steps += 1;
            assert!(old_steps <= old_graph_size + 2);
            old_terminal = driver.progress(old_id, &ids, &snapshots).unwrap();
        }
        let old_terminal = old_terminal.unwrap();
        assert_eq!(
            old_terminal.session.state(),
            BuildSessionState::Finished(BuildSessionOutcome::Superseded)
        );
        assert!(matches!(
            driver.native_checkpoint_observations(old_id),
            mizar_driver::driver::NativeCheckpointObservations::Enabled(observations) if observations.is_empty()
        ));
        let old_run = old_terminal.scheduler_run.as_ref().unwrap();
        assert!(old_run.task_states.iter().any(|task| {
            task.task_id == old_source_load
                && task.state == mizar_build::scheduler::TaskState::Cancelled
        }));
        assert!(
            old_run
                .phase_results
                .values()
                .flatten()
                .all(|result| { result.output_refs.is_empty() })
        );
        let old_events = driver.events(old_id);
        assert_eq!(
            old_events
                .events()
                .iter()
                .filter(|event| matches!(event.kind, BuildEventKind::SessionFinished { .. }))
                .count(),
            1
        );
        if replacement_lane == 1 {
            assert!(matches!(
                old_terminal.publication_decision,
                mizar_driver::request::PublicationDecision::Suppressed(_)
            ));
            assert!(
                old_events
                    .events()
                    .iter()
                    .any(|event| { matches!(event.kind, BuildEventKind::PublicationSuppressed) })
            );
        } else {
            assert_eq!(
                old_terminal.publication_decision,
                mizar_driver::request::PublicationDecision::Current
            );
            assert!(
                !old_events
                    .events()
                    .iter()
                    .any(|event| { matches!(event.kind, BuildEventKind::PublicationSuppressed) })
            );
        }

        let mut new_steps = 0;
        let mut new_terminal = None;
        while new_terminal.is_none() {
            new_steps += 1;
            assert!(new_steps <= new_graph_size + 2);
            new_terminal = driver.progress(new_id, &ids, &snapshots).unwrap();
        }
        let new_terminal = new_terminal.unwrap();
        let new_run = new_terminal.scheduler_run.as_ref().unwrap();
        let new_frontend_result = &new_run.phase_results[&new_frontend][0];
        assert_eq!(new_frontend_result.status, PhaseStatus::Complete);
        for output in new_run
            .phase_results
            .values()
            .flatten()
            .flat_map(|result| &result.output_refs)
        {
            owner.storage().validate_handle(output).unwrap();
        }
        assert_eq!(
            driver
                .events(new_id)
                .events()
                .iter()
                .filter(|event| matches!(event.kind, BuildEventKind::SessionFinished { .. }))
                .count(),
            1
        );
    }
}

#[test]
fn superseded_drain_keeps_the_replacement_source_alive_until_frontend_finishes() {
    let (fixture, ids, snapshots, old, input, snapshot) =
        captured_native_execution_fixture("theorem ReplacementLease: x = x;\n");
    let (loader, _, source) = &old.captured().native_sources().unwrap()[0];
    let (mut draft, replacement_input) = fixture.submit_request(vec![], vec![]);
    draft.source_inputs.versions.clear();
    draft.generation = BuildRequestGeneration::new(1);
    let replacement = draft
        .capture_sources(&ids, &snapshots, vec![(loader.clone(), source.clone())])
        .unwrap();
    assert_eq!(replacement.captured().snapshot().id, snapshot);
    let (mut driver, publisher) = import_discovered_native_index_driver(snapshot, &["main"]);
    let (old_id, new_id) = (old.id(), replacement.id());
    let mut task_count = 0;
    for (session, input) in [(old, input), (replacement, replacement_input)] {
        let id = session.id();
        let accepted = driver
            .start_captured(
                session,
                &ids,
                &snapshots,
                input,
                SubmitOptions {
                    diagnostic_index: Some(DiagnosticIndexMode::Native),
                    ..Default::default()
                },
            )
            .unwrap();
        task_count = accepted.task_graph.unwrap().tasks().len();
        assert_eq!(driver.pending_task(id).unwrap().kind, TaskKind::SourceLoad);
        assert!(driver.progress(id, &ids, &snapshots).unwrap().is_none());
        assert_eq!(driver.pending_task(id).unwrap().kind, TaskKind::Frontend);
    }
    let frontend = driver.pending_task(new_id).unwrap().id.clone();
    let drain = |driver: &mut CompilerDriver, id| {
        (0..task_count)
            .find_map(|_| driver.progress(id, &ids, &snapshots).unwrap())
            .unwrap()
    };
    let stale = drain(&mut driver, old_id);
    assert_eq!(
        stale.session.state(),
        BuildSessionState::Finished(BuildSessionOutcome::Superseded)
    );
    assert!(stale.diagnostic_index.is_none());
    assert!(stale.scheduler_run.unwrap().phase_results.is_empty());
    assert!(matches!(
        stale.publication_decision,
        mizar_driver::request::PublicationDecision::Suppressed(_)
    ));
    let collect = || {
        publisher
            .storage()
            .collect(mizar_ir::storage::CollectInput {
                snapshot,
                protected_outputs: vec![],
            })
    };
    let active = collect();
    let current = drain(&mut driver, new_id);
    let run = current.scheduler_run.unwrap();
    assert_eq!(
        run.phase_results
            .get(&frontend)
            .map(|results| results[0].status),
        Some(PhaseStatus::Complete),
        "{active:?}"
    );
    publisher
        .storage()
        .validate_handle(&run.phase_results[&frontend][0].output_refs[0])
        .unwrap();
    assert!(current.diagnostic_index.is_some());
    assert!(active.retained_outputs > 0);
    let released = collect();
    assert_eq!(released.retained_outputs, 0);
    assert!(released.outputs_dropped >= 2);
}

#[test]
fn import_discovered_native_index_preserves_captured_import_runs_and_original_batches() {
    use mizar_diagnostics::aggregator::BuildDiagnosticIndex;
    for (origin, diagnostic, workers, order) in [
        ("disk", false, 1, CompletionOrder::Canonical),
        ("open", true, 4, CompletionOrder::Reverse),
        ("mixed", false, 4, CompletionOrder::Canonical),
    ] {
        let main = if diagnostic {
            "import alpha.leaf;\ntheorem T: ;\n"
        } else {
            "import alpha.leaf;\ntheorem T: a combine b = a;\n"
        };
        let leaf =
            "definition\nlet x, y be set;\npublic func Infix: x combine y -> set equals x;\nend;\n";
        let fixture = Fixture::new(main.as_bytes());
        let ids = InMemorySessionIdAllocator::new();
        let snapshots = SnapshotRegistry::new();
        let (mut draft, _) = fixture.submit_request(vec![], vec![]);
        draft.source_inputs.versions.clear();
        let descriptors = [("main", main), ("leaf", leaf)]
            .into_iter()
            .map(|(module, text)| {
                let path = format!("src/{module}.miz");
                let raw = format!("\u{feff}{}", text.replace('\n', "\r\n"));
                fs::write(fixture.root.join("alpha").join(&path), &raw).unwrap();
                (
                    DiskSourceLoader::new(fixture.root.join("alpha")),
                    SourceInput {
                        package_id: PackageId::new("alpha"),
                        module_path: ModulePath::new(module),
                        normalized_path: normalize_path(
                            &fixture.root.join("alpha"),
                            Path::new(&path),
                        )
                        .unwrap(),
                        edition: Edition::new("2025"),
                        origin: if origin == "disk" || origin == "mixed" && module == "leaf" {
                            SourceOriginInput::Disk { path: path.into() }
                        } else {
                            SourceOriginInput::OpenBuffer {
                                uri: format!(
                                    "file://{}",
                                    fixture.root.join("alpha").join(&path).display()
                                ),
                                expected_version: 7,
                                actual_version: 7,
                                text: raw.into(),
                            }
                        },
                    },
                )
            })
            .collect();
        let session = draft
            .capture_sources(&ids, &snapshots, descriptors)
            .unwrap();
        let snapshot = session.captured().snapshot().id;
        for module in ["main", "leaf"] {
            let path = fixture.root.join(format!("alpha/src/{module}.miz"));
            fs::remove_file(path).unwrap();
        }
        let mut reference = None;
        for indexed in [false, true] {
            let (mut driver, owner) =
                import_discovered_native_index_driver(snapshot, &["main", "leaf"]);
            let (_, mut input) = fixture.submit_request(vec![], vec![]);
            input.source_layout = StaticSourceLayout::new(vec![WorkspaceSourcePackage {
                package_id: PackageId::new("alpha"),
                files: vec![
                    WorkspaceSourceFile::new("src/main.miz", "main.miz"),
                    WorkspaceSourceFile::new("src/leaf.miz", "leaf.miz"),
                ],
            }]);
            input.dependency_overlay = ModuleDependencyOverlay::unavailable();
            input.worker_count = workers;
            input.completion_order = order;
            if !indexed {
                reference = Some(
                    driver
                        .submit_captured(
                            session.clone(),
                            &ids,
                            &snapshots,
                            input,
                            SubmitOptions {
                                discover_imports: true,
                                ..Default::default()
                            },
                        )
                        .unwrap(),
                );
                continue;
            }
            let (submission, index) = driver
                .submit_captured(
                    session.clone(),
                    &ids,
                    &snapshots,
                    input,
                    SubmitOptions {
                        discover_imports: true,
                        diagnostic_index: Some(DiagnosticIndexMode::Native),
                        ..Default::default()
                    },
                )
                .map(|mut submission| {
                    let index = submission.diagnostic_index.take();
                    (submission, index)
                })
                .unwrap();
            assert_eq!(submission, reference.take().unwrap());
            let graph = submission.task_graph.as_ref().unwrap();
            let frontend = |name| {
                graph.tasks().iter().find(|task| task.kind == TaskKind::Frontend && matches!(&task.unit, WorkUnit::Module { module } if module.path.as_str() == name)).unwrap()
            };
            assert!(frontend("main").dependencies.contains(&frontend("leaf").id));
            assert!(
                graph
                    .tasks()
                    .iter()
                    .filter(|task| task.kind == TaskKind::ModuleResolve)
                    .all(|task| task.dependency_coverage
                        == DependencyCoverage::MissingModuleDependencyOverlay)
            );
            let run = submission.scheduler_run.as_ref().unwrap();
            assert_eq!(
                submission.session.state(),
                BuildSessionState::Finished(if diagnostic {
                    BuildSessionOutcome::Failed
                } else {
                    BuildSessionOutcome::Blocked
                })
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
            assert_eq!(index.is_empty(), !diagnostic);
            for (_, captured, _) in session.captured().native_sources().unwrap() {
                let module = captured.module_path.as_str();
                let task = graph.tasks().iter().find(|task| task.kind == TaskKind::SourceLoad && matches!(&task.unit, WorkUnit::Module { module: id } if id.path.as_str() == module)).unwrap();
                let source_result = &run.phase_results[&task.id][0];
                let frontend_task = frontend(module);
                let frontend_result = &run.phase_results[&frontend_task.id][0];
                assert_eq!(source_result.status, PhaseStatus::Complete);
                assert_eq!(
                    frontend_result.status,
                    if diagnostic && module == "main" {
                        PhaseStatus::Recoverable
                    } else {
                        PhaseStatus::Complete
                    }
                );
                assert!(source_result.cache_observation.is_some());
                assert!(frontend_result.cache_observation.is_some());
                let source = owner
                    .storage()
                    .get(
                        &owner
                            .storage()
                            .typed_handle::<SourceUnit>(
                                &source_result.output_refs[0],
                                &OutputKind::new("SourceUnit"),
                            )
                            .unwrap(),
                    )
                    .unwrap();
                assert_eq!(source.source_id, captured.source_id);
                assert_eq!(source.source_hash, captured.source_hash);
                assert_eq!(source.origin, captured.origin);
                assert_eq!(source.source_text, captured.text);
                assert_eq!(
                    source.source_text.as_ref(),
                    if module == "main" { main } else { leaf }
                );
                assert_eq!(source.line_map, captured.line_map);
                assert_eq!(source.loading_map, captured.loading_map);
                assert!(source.loading_map.is_some());
                for phase in [PipelinePhase::SourceLoad, PipelinePhase::Frontend] {
                    let (dependencies, parents) = if phase == PipelinePhase::Frontend {
                        let mut dependencies = submission
                            .module_index
                            .as_ref()
                            .unwrap()
                            .dependency_summaries
                            .iter()
                            .map(|summary| summary.content_hash)
                            .collect::<Vec<_>>();
                        dependencies.sort_by(|left, right| left.as_bytes().cmp(right.as_bytes()));
                        let parents = frontend_task
                            .dependencies
                            .iter()
                            .flat_map(|id| run.phase_results.get(id).into_iter().flatten())
                            .filter(|result| result.status == PhaseStatus::Complete)
                            .flat_map(|result| &result.output_refs)
                            .filter(|parent| {
                                (parent.phase() == &IrPipelinePhase::new("SourceLoad")
                                    && parent.work_unit()
                                        == source_result.output_refs[0].work_unit()
                                    && parent.output_kind() == &OutputKind::new("SourceUnit"))
                                    || (parent.phase() == &IrPipelinePhase::new("Frontend")
                                        && parent.output_kind()
                                            == &OutputKind::new("FrontendOutput"))
                            })
                            .map(|parent| {
                                SealedParentOutputHandle::from_published_output(
                                    &owner,
                                    snapshot,
                                    parent.clone(),
                                )
                                .unwrap()
                            })
                            .collect();
                        (dependencies, parents)
                    } else {
                        (vec![], vec![])
                    };
                    let dispatch = PhaseInput::new(
                        task.unit.clone(),
                        PhaseDispatchInputBundle::new(
                            snapshot,
                            SourceUnitCacheKey::from_source(&source).stable_hash(),
                            dependencies,
                            parents,
                        )
                        .unwrap(),
                    );
                    assert!(
                        matches!(driver.registry().cache_key_for_phase(phase, &dispatch).unwrap().intent, PhaseCacheIntent::NoKey { reason } if !reason.is_empty())
                    );
                }
                let records = index.records().iter().filter(|record| matches!(record.primary_location(), DiagnosticPrimaryLocation::Span(span) if span.range().source_id == captured.source_id)).collect::<Vec<_>>();
                assert_eq!(!records.is_empty(), diagnostic && module == "main");
                for record in records {
                    let DiagnosticPrimaryLocation::Span(span) = record.primary_location() else {
                        unreachable!()
                    };
                    assert!(span.range().start <= span.range().end);
                    assert!(span.range().end <= source.source_text.len());
                    assert_eq!(record.phase(), DiagnosticPhase::Frontend);
                    assert_eq!(record.handle().snapshot, snapshot);
                }
            }
        }
    }
}

#[test]
fn import_discovered_native_index_preserves_discovery_failure_and_supplied_overlays() {
    use mizar_build::{module_index::ModuleId, task_graph::ModuleDependencyCoverage};
    for mode in ["failure", "imports_only", "unavailable_edge"] {
        let main = if mode == "failure" {
            "import alpha.leaf;\nimport alpha.missing;\ndefinition\nend;\n"
        } else {
            "import alpha.leaf;\ndefinition\nend;\n"
        };
        let fixture = Fixture::new(main.as_bytes());
        fs::write(
            fixture.root.join("alpha/src/leaf.miz"),
            "definition\nend;\n",
        )
        .unwrap();
        let ids = InMemorySessionIdAllocator::new();
        let snapshots = SnapshotRegistry::new();
        let (mut draft, _) = fixture.submit_request(vec![], vec![]);
        draft.source_inputs.versions.clear();
        let descriptors = ["main", "leaf"]
            .into_iter()
            .map(|module| {
                (
                    DiskSourceLoader::new(fixture.root.join("alpha")),
                    SourceInput {
                        package_id: PackageId::new("alpha"),
                        module_path: ModulePath::new(module),
                        normalized_path: normalize_path(
                            &fixture.root.join("alpha"),
                            Path::new(&format!("src/{module}.miz")),
                        )
                        .unwrap(),
                        edition: Edition::new("2025"),
                        origin: SourceOriginInput::Disk {
                            path: format!("src/{module}.miz").into(),
                        },
                    },
                )
            })
            .collect();
        let session = draft
            .capture_sources(&ids, &snapshots, descriptors)
            .unwrap();
        let snapshot = session.captured().snapshot().id;
        let mut reference = None;
        for indexed in [false, true] {
            let (mut driver, _) =
                import_discovered_native_index_driver(snapshot, &["main", "leaf"]);
            let (_, mut input) = fixture.submit_request(vec![], vec![]);
            input.source_layout = StaticSourceLayout::new(vec![WorkspaceSourcePackage {
                package_id: PackageId::new("alpha"),
                files: vec![
                    WorkspaceSourceFile::new("src/main.miz", "main.miz"),
                    WorkspaceSourceFile::new("src/leaf.miz", "leaf.miz"),
                ],
            }]);
            // Supplied overlays are adversarial caller inputs, never real Complete producers.
            input.dependency_overlay = match mode {
                "imports_only" => ModuleDependencyOverlay {
                    coverage: ModuleDependencyCoverage::ImportsOnly,
                    edges: vec![],
                },
                "unavailable_edge" => ModuleDependencyOverlay {
                    coverage: ModuleDependencyCoverage::Unavailable,
                    edges: vec![ModuleDependencyEdge {
                        dependent: ModuleId::new(PackageId::new("alpha"), ModulePath::new("main")),
                        dependency: ModuleId::new(PackageId::new("alpha"), ModulePath::new("leaf")),
                        kind: ModuleDependencyKind::ImportSummary,
                    }],
                },
                _ => ModuleDependencyOverlay::unavailable(),
            };
            let result = if indexed {
                driver
                    .submit_captured(
                        session.clone(),
                        &ids,
                        &snapshots,
                        input,
                        SubmitOptions {
                            discover_imports: true,
                            diagnostic_index: Some(DiagnosticIndexMode::Native),
                            ..Default::default()
                        },
                    )
                    .map(|mut submission| {
                        let index = submission.diagnostic_index.take();
                        (submission, index)
                    })
            } else {
                driver
                    .submit_captured(
                        session.clone(),
                        &ids,
                        &snapshots,
                        input,
                        SubmitOptions {
                            discover_imports: true,
                            ..Default::default()
                        },
                    )
                    .map(|submission| (submission, None))
            };
            if !indexed {
                reference = Some(result);
                continue;
            }
            match (reference.take().unwrap(), result) {
                (Err(expected), Err(actual)) => {
                    assert!(matches!(mode, "failure" | "unavailable_edge"));
                    assert_eq!(actual, expected);
                    let DriverSubmitError::TaskGraph { diagnostics, .. } = actual else {
                        panic!("discovery must fail closed before scheduling")
                    };
                    assert!(
                        diagnostics
                            .diagnostics()
                            .iter()
                            .any(|diagnostic| diagnostic.kind
                                == TaskGraphDiagnosticKind::MissingModuleDependencyOverlay)
                    );
                }
                (Ok((expected, _)), Ok((submission, index))) => {
                    assert!(!matches!(mode, "failure" | "unavailable_edge"));
                    assert_eq!(submission, expected);
                    let graph = submission.task_graph.as_ref().unwrap();
                    let frontend = |name| {
                        graph.tasks().iter().find(|task| task.kind == TaskKind::Frontend && matches!(&task.unit, WorkUnit::Module { module } if module.path.as_str() == name)).unwrap()
                    };
                    assert!(!frontend("main").dependencies.contains(&frontend("leaf").id));
                    assert!(
                        graph
                            .tasks()
                            .iter()
                            .filter(|task| task.kind == TaskKind::ModuleResolve)
                            .all(|task| task.dependency_coverage
                                == DependencyCoverage::MissingModuleDependencyOverlay)
                    );
                    assert!(index.is_some());
                }
                other => panic!("discovery reference mismatch: {other:?}"),
            }
        }
    }
}

#[test]
fn import_discovered_native_index_preserves_native_eligibility_currentness_and_errors() {
    for mode in [
        "current",
        "obsolete_publisher",
        "generated",
        "invalid_registry",
    ] {
        let fixture = Fixture::new(b"definition\nend;\n");
        let ids = InMemorySessionIdAllocator::new();
        let snapshots = SnapshotRegistry::new();
        let invalid_registry = SnapshotRegistry::new();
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
                        origin: if mode == "generated" {
                            SourceOriginInput::Generated {
                                generator: mizar_session::GeneratedSourceKind::new(
                                    "import-index-guard",
                                ),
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
                    },
                )],
            )
            .unwrap();
        let snapshot = session.captured().snapshot().id;
        let registry = if mode == "invalid_registry" {
            &invalid_registry
        } else {
            &snapshots
        };
        let mut reference = None;
        for indexed in [false, true] {
            let (mut driver, owner) = import_discovered_native_index_driver(snapshot, &["main"]);
            if mode == "obsolete_publisher" {
                owner.mark_obsolete(snapshot).unwrap();
            }
            let (_, mut input) = fixture.submit_request(vec![], vec![]);
            input.dependency_overlay = if mode == "generated" {
                // Only bypass discovery as caller input to isolate native guard rejection.
                ModuleDependencyOverlay {
                    coverage: mizar_build::task_graph::ModuleDependencyCoverage::ImportsOnly,
                    edges: vec![],
                }
            } else {
                ModuleDependencyOverlay::unavailable()
            };
            let result = if indexed {
                driver
                    .submit_captured(
                        session.clone(),
                        &ids,
                        registry,
                        input,
                        SubmitOptions {
                            discover_imports: true,
                            diagnostic_index: Some(DiagnosticIndexMode::Native),
                            ..Default::default()
                        },
                    )
                    .map(|mut submission| {
                        let index = submission.diagnostic_index.take();
                        (submission, index)
                    })
            } else {
                driver
                    .submit_captured(
                        session.clone(),
                        &ids,
                        registry,
                        input,
                        SubmitOptions {
                            discover_imports: true,
                            ..Default::default()
                        },
                    )
                    .map(|submission| (submission, None))
            };
            if !indexed {
                reference = Some(result);
                continue;
            }
            if mode == "invalid_registry" {
                let actual = result.unwrap_err();
                assert_eq!(actual, reference.take().unwrap().unwrap_err());
                assert!(matches!(
                    actual,
                    DriverSubmitError::InvalidCapturedSession { .. }
                ));
                continue;
            }
            let (submission, index) = result.unwrap();
            assert_eq!(submission, reference.take().unwrap().unwrap().0);
            assert_eq!(index.is_some(), mode == "current");
            assert_eq!(
                driver
                    .validate_current_native_diagnostics(session.id(), &snapshots)
                    .is_ok(),
                mode == "current"
            );
            if mode == "current" {
                assert_eq!(
                    submission.session.state(),
                    BuildSessionState::Finished(BuildSessionOutcome::Blocked)
                );
                assert!(submission.scheduler_run.is_some());
                let index = index.unwrap();
                assert!(index.is_empty());
            }
        }
    }
}
