use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    sync::{Arc, Mutex, mpsc},
};

use mizar_build::{
    cache_seam::{CacheOutputRef, CacheSchedulingOutcome, ValidatedCacheHit},
    cancel::{CancellationSignal, CancellationToken},
    scheduler::{
        SchedulerDiagnosticRef, SchedulerDispatchOutcome, SchedulerDispatchTask,
        SchedulerExecution, SchedulerRun, SchedulerTaskDispatcher, TaskState,
    },
    task_graph::{BuildTask, PipelinePhase, TaskGraph, TaskId},
};
use mizar_ir::{
    dispatch_input::{PhaseDispatchInputProvider, PhaseDispatchInputRequest},
    publisher::{OutputAuthorization, PhaseOutputPublisher},
    storage::RetainOwner,
};
use mizar_session::{
    BuildSessionId, BuildSnapshotId, InMemorySessionIdAllocator, module_work_unit_label,
};

use crate::{
    driver::{
        DriverSchedulerRun, NativeCacheOptions, NativeCheckpoint, NativeCheckpointObservation,
    },
    registry::{
        PhaseExecutionResources, PhaseInput, PhaseRegistry, PhaseRegistryError, PhaseResult,
        PhaseStatus, SourceLoadInputs, native_frontend_cache_parents,
    },
    request::BuildSessionOutcome,
};

impl DriverSchedulerRun {
    pub(super) fn from_scheduler_run(run: SchedulerRun) -> Self {
        Self {
            phase_results: BTreeMap::new(),
            task_states: run.task_states,
            events: run.events,
            diagnostics: run.diagnostics,
        }
    }
}

pub(super) fn scheduler_outcome(run: &SchedulerRun) -> BuildSessionOutcome {
    if run
        .task_states
        .iter()
        .any(|record| record.state == TaskState::Failed)
    {
        BuildSessionOutcome::Failed
    } else if run
        .task_states
        .iter()
        .any(|record| record.state == TaskState::Blocked)
    {
        BuildSessionOutcome::Blocked
    } else if run
        .task_states
        .iter()
        .any(|record| record.state == TaskState::Cancelled)
    {
        BuildSessionOutcome::Cancelled
    } else {
        BuildSessionOutcome::Succeeded
    }
}

pub(super) struct RegistrySchedulerDispatcher<'a> {
    registry: &'a PhaseRegistry,
    phase_inputs: Option<&'a dyn PhaseDispatchInputProvider<BuildTask>>,
    publisher: Option<&'a Arc<PhaseOutputPublisher>>,
    source_load: Option<SourceLoadInputs<'a>>,
    pub(super) phase_results: BTreeMap<TaskId, Vec<PhaseResult>>,
    #[expect(
        clippy::type_complexity,
        reason = "Keep the bounded worker message inline."
    )]
    worker_jobs: Option<
        mpsc::Sender<(
            BuildTask,
            BuildSnapshotId,
            Option<CancellationToken>,
            BTreeMap<TaskId, Vec<PhaseResult>>,
            CapturedTaskOwners,
        )>,
    >,
    #[expect(
        clippy::type_complexity,
        reason = "Keep the owned worker completion inline."
    )]
    worker_results: Option<
        mpsc::Receiver<std::thread::Result<(TaskId, SchedulerDispatchOutcome, Vec<PhaseResult>)>>,
    >,
    active_workers: usize,
    completed_workers: VecDeque<(TaskId, SchedulerDispatchOutcome)>,
    pub(super) native_cache: Option<(NativeCacheOptions<'a>, &'a TaskGraph, CancellationSignal)>,
    pub(super) cache_owners: Vec<(TaskId, mizar_ir::identity::PhaseOutputId, RetainOwner)>,
    pub(super) native_checkpoint_observations:
        Option<(BuildSessionId, &'a mut Vec<NativeCheckpointObservation>)>,
}

// A queued job or deferred execution owns its inputs, including during unwinding.
pub(super) struct CapturedTaskOwners {
    pub(super) publisher: Arc<PhaseOutputPublisher>,
    pub(super) owner: RetainOwner,
    pub(super) outputs: Vec<mizar_ir::identity::PhaseOutputId>,
}

impl Drop for CapturedTaskOwners {
    fn drop(&mut self) {
        for output in &self.outputs {
            let _ = self.publisher.storage().release(*output, &self.owner);
        }
    }
}

impl<'a> RegistrySchedulerDispatcher<'a> {
    pub(super) const fn new(
        registry: &'a PhaseRegistry,
        phase_inputs: Option<&'a dyn PhaseDispatchInputProvider<BuildTask>>,
        publisher: Option<&'a Arc<PhaseOutputPublisher>>,
        source_load: Option<SourceLoadInputs<'a>>,
    ) -> Self {
        Self {
            registry,
            phase_inputs,
            publisher,
            source_load,
            phase_results: BTreeMap::new(),
            worker_jobs: None,
            worker_results: None,
            active_workers: 0,
            completed_workers: VecDeque::new(),
            native_cache: None,
            cache_owners: Vec::new(),
            native_checkpoint_observations: None,
        }
    }
}

impl RegistrySchedulerDispatcher<'_> {
    pub(super) fn supports_captured_workers(&self) -> bool {
        use crate::frontend_adapter::{FrontendService, SourceLoadService};
        self.phase_inputs.is_none()
            && self.publisher.is_some()
            && self.native_cache.is_none()
            && self.native_checkpoint_observations.is_none()
            && self.source_load.is_some_and(|inputs| {
                inputs
                    .captured
                    .is_some_and(|captured| captured.native_sources().is_some())
            })
            && self.registry.descriptors().len() == 2
            && [
                (
                    PipelinePhase::SourceLoad,
                    std::any::TypeId::of::<SourceLoadService>(),
                ),
                (
                    PipelinePhase::Frontend,
                    std::any::TypeId::of::<FrontendService>(),
                ),
            ]
            .into_iter()
            .all(|(phase, concrete)| {
                self.registry.service_for_phase(phase).is_ok_and(|service| {
                    std::any::Any::type_id(service) == concrete
                        && self.registry.descriptor_for_phase(phase).ok() == Some(&service.phase())
                })
            })
    }

    pub(super) fn run_captured_workers(
        &mut self,
        execution: &mut SchedulerExecution,
        workers: usize,
    ) {
        let SourceLoadInputs {
            snapshot,
            captured,
            build_plan,
            module_index,
            ..
        } = self.source_load.expect("captured worker inputs");
        let result = std::thread::scope(|scope| {
            let (job_sender, job_receiver) = mpsc::channel::<(
                BuildTask,
                BuildSnapshotId,
                Option<CancellationToken>,
                BTreeMap<TaskId, Vec<PhaseResult>>,
                CapturedTaskOwners,
            )>();
            let job_receiver = Arc::new(Mutex::new(job_receiver));
            let (result_sender, result_receiver) = mpsc::channel();
            self.worker_jobs = Some(job_sender);
            self.worker_results = Some(result_receiver);
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                for _ in 0..workers.max(1) {
                    let registry = self.registry.worker_registry();
                    let publisher = self.publisher.cloned();
                    let jobs = job_receiver.clone();
                    let completed = result_sender.clone();
                    scope.spawn(move || {
                        let allocator = InMemorySessionIdAllocator::new();
                        loop {
                            let job = jobs.lock().expect("worker queue poisoned").recv();
                            let Ok((task, task_snapshot, cancellation, mut parents, owners)) = job
                            else {
                                break;
                            };
                            let result =
                                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                    let outcome = dispatch_registry_phase(
                                        &registry,
                                        None,
                                        publisher.as_ref(),
                                        Some(SourceLoadInputs {
                                            snapshot,
                                            captured,
                                            build_plan,
                                            module_index,
                                            allocator: &allocator,
                                        }),
                                        &mut parents,
                                        &mut None,
                                        SchedulerDispatchTask {
                                            task: &task,
                                            snapshot: task_snapshot,
                                            cancellation,
                                        },
                                    );
                                    let results = parents.remove(&task.id).unwrap_or_default();
                                    (task.id, outcome, results)
                                }));
                            drop(owners);
                            if completed.send(result).is_err() {
                                break;
                            }
                        }
                    });
                }
                drop(result_sender);
                while !execution.is_finished() {
                    execution.advance_concurrent(self);
                }
            }));
            self.worker_jobs = None;
            self.worker_results = None;
            result
        });
        if let Err(panic) = result {
            std::panic::resume_unwind(panic);
        }
    }

    fn receive_worker(&mut self) -> (TaskId, SchedulerDispatchOutcome) {
        assert!(self.active_workers > 0);
        let result = self
            .worker_results
            .as_ref()
            .expect("worker completion receiver")
            .recv()
            .expect("active worker disconnected")
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic));
        self.active_workers -= 1;
        let (task_id, outcome, results) = result;
        if !results.is_empty() {
            self.phase_results.insert(task_id.clone(), results);
        }
        (task_id, outcome)
    }
}

impl SchedulerTaskDispatcher for RegistrySchedulerDispatcher<'_> {
    fn cache_decision(
        &mut self,
        task: SchedulerDispatchTask<'_>,
    ) -> Option<CacheSchedulingOutcome> {
        use mizar_ir::{
            cache_adapter::{CacheRehydrateOutcome, IrCacheAdapter},
            dispatch_input::{PhaseDispatchInputBundle, SealedParentOutputHandle},
        };
        let (cache, graph, signal) = self.native_cache.as_ref()?;
        if task.cancellation.is_some()
            || signal.requested_reason().is_some()
            || self.phase_inputs.is_some()
        {
            return None;
        }
        let inputs = self.source_load?;
        let policy = self.registry.native_source_policy(cache.policy)?;
        let service = self.registry.native_frontend_service()?;
        let publisher = self.publisher?;
        publisher.validate_current_snapshot(task.snapshot).ok()?;
        inputs.validate_native_lock_content().ok()?;
        inputs.validate_native_config_content().ok()?;
        let (parents, leaf_sources) =
            native_frontend_cache_parents(task.task, graph, &self.phase_results)?;
        // Zero-import prestart lookup retains its existing route.
        if leaf_sources.is_empty() {
            return None;
        }
        let mizar_build::task_graph::WorkUnit::Module { module } = &task.task.unit else {
            return None;
        };
        let mut packages = inputs
            .build_plan
            .packages
            .iter()
            .filter(|package| package.package_id == module.package);
        let package = packages.next()?;
        if packages.next().is_some() {
            return None;
        }
        let mizar_build::planner::PackagePlanSource::Workspace { root, .. } = &package.source
        else {
            return None;
        };
        if cache.mode != crate::driver::NativeCacheMode::ReadOnly
            && (!package.build_config.incremental
                || package.build_config.cache_dir == "."
                || !crate::frontend_adapter::safe_relative(&package.build_config.cache_dir)
                || cache.store.root()
                    != std::path::Path::new(inputs.build_plan.workspace_root.as_str())
                        .join(root)
                        .join(&package.build_config.cache_dir))
        {
            return None;
        }
        let mut versions = inputs.snapshot.source_versions.iter().filter(|version| {
            version.package_id == module.package && version.module_path == module.path
        });
        let version = versions.next()?;
        if versions.next().is_some() {
            return None;
        }
        let owner = RetainOwner::new(format!(
            "native-import-cache:{:p}:{}",
            publisher,
            task.task.id.as_str()
        ));
        let mut retained = Vec::new();
        let lookup = (|| {
            for parent in parents.iter().chain(&leaf_sources) {
                publisher
                    .storage()
                    .retain(parent.output(), owner.clone())
                    .ok()?;
                retained.push(parent.output());
            }
            let sealed = parents
                .iter()
                .map(|parent| {
                    SealedParentOutputHandle::from_published_output(
                        publisher,
                        task.snapshot,
                        parent.clone(),
                    )
                    .ok()
                })
                .collect::<Option<Vec<_>>>()?;
            let mut dependencies = inputs
                .module_index
                .dependency_summaries
                .iter()
                .map(|summary| summary.content_hash)
                .collect::<Vec<_>>();
            dependencies.sort_by(|left, right| left.as_bytes().cmp(right.as_bytes()));
            let bundle = PhaseDispatchInputBundle::new(
                task.snapshot,
                crate::frontend_adapter::source_input_hash(version),
                dependencies,
                sealed,
            )
            .ok()?;
            let input = PhaseInput::new(task.task.unit.clone(), bundle);
            let adapter = IrCacheAdapter::new(publisher.clone());
            let CacheRehydrateOutcome::Rehydrated(handle) = inputs
                .rehydrate_native_disk_frontend_cache_with_dependencies(
                    &input,
                    policy,
                    cache.store,
                    &adapter,
                    service,
                    &leaf_sources,
                )
                .ok()?
            else {
                return None;
            };
            publisher
                .storage()
                .retain(handle.output(), owner.clone())
                .ok()?;
            retained.push(handle.output());
            if signal.requested_reason().is_some()
                || publisher.validate_current_snapshot(task.snapshot).is_err()
                || parents
                    .iter()
                    .chain(&leaf_sources)
                    .chain(std::iter::once(handle.any()))
                    .any(|output| {
                        publisher
                            .validate_output(
                                task.snapshot,
                                output,
                                OutputAuthorization::CurrentPackage,
                            )
                            .is_err()
                            || publisher.storage().validate_handle(output).is_err()
                    })
            {
                return None;
            }
            native_frontend_cache_parents(task.task, graph, &self.phase_results)?;
            Some(handle)
        })();
        let Some(handle) = lookup else {
            for output in retained {
                let _ = publisher.storage().release(output, &owner);
            }
            return None;
        };
        self.cache_owners.extend(
            retained
                .into_iter()
                .map(|output| (task.task.id.clone(), output, owner.clone())),
        );
        let decision = CacheSchedulingOutcome::ValidatedHit(ValidatedCacheHit::new(
            vec![CacheOutputRef::new(
                format!("{:?}", handle.output()),
                format!("{:?}", handle.content_hash()),
            )],
            Vec::new(),
        ));
        self.phase_results.insert(
            task.task.id.clone(),
            vec![PhaseResult {
                status: PhaseStatus::Complete,
                diagnostics: Vec::new(),
                output_refs: vec![handle.erase()],
                cache_observation: None,
                artifact_commit: None,
            }],
        );
        Some(decision)
    }

    fn start(&mut self, task: SchedulerDispatchTask<'_>) -> Option<SchedulerDispatchOutcome> {
        if let Some(jobs) = &self.worker_jobs
            && matches!(
                task.task.phases.as_slice(),
                [PipelinePhase::SourceLoad] | [PipelinePhase::Frontend]
            )
        {
            let parents: BTreeMap<_, _> = task
                .task
                .dependencies
                .iter()
                .filter_map(|id| {
                    self.phase_results
                        .get(id)
                        .map(|results| (id.clone(), results.clone()))
                })
                .collect();
            let mut owners = CapturedTaskOwners {
                publisher: self.publisher.expect("captured publisher").clone(),
                owner: RetainOwner::new(format!(
                    "captured-task:{:p}:{:?}:{}",
                    self,
                    task.snapshot,
                    task.task.id.as_str()
                )),
                outputs: Vec::new(),
            };
            for output in parents
                .values()
                .flatten()
                .flat_map(|result| &result.output_refs)
                .map(|output| output.output())
            {
                if owners.outputs.contains(&output) {
                    continue;
                }
                if owners
                    .publisher
                    .storage()
                    .retain(output, owners.owner.clone())
                    .is_err()
                {
                    drop(owners);
                    return Some(self.dispatch(task));
                }
                owners.outputs.push(output);
            }
            jobs.send((
                task.task.clone(),
                task.snapshot,
                task.cancellation,
                parents,
                owners,
            ))
            .expect("native worker queue disconnected");
            self.active_workers += 1;
            return None;
        }
        // Broader owner work and commit phases never overlap native workers.
        while self.active_workers > 0 {
            let completion = self.receive_worker();
            self.completed_workers.push_back(completion);
        }
        Some(self.dispatch(task))
    }

    fn wait_completion(&mut self) -> (TaskId, SchedulerDispatchOutcome) {
        self.completed_workers
            .pop_front()
            .unwrap_or_else(|| self.receive_worker())
    }

    fn dispatch(&mut self, task: SchedulerDispatchTask<'_>) -> SchedulerDispatchOutcome {
        dispatch_registry_phase(
            self.registry,
            self.phase_inputs,
            self.publisher,
            self.source_load,
            &mut self.phase_results,
            &mut self.native_checkpoint_observations,
            task,
        )
    }
}

/// Selects only exact graph dependencies; physical payload validation follows retention.
pub(super) fn dispatch_gap_phases(
    task_graph: &TaskGraph,
    run: &SchedulerRun,
) -> Vec<PipelinePhase> {
    let dispatch_blocked_tasks = run
        .results
        .iter()
        .filter(|result| {
            result.state == TaskState::Blocked
                && result
                    .diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code == "missing_phase_input_identities")
        })
        .map(|record| record.task_id.clone())
        .collect::<BTreeSet<_>>();
    let mut phases = BTreeMap::new();
    for task in task_graph.tasks() {
        if dispatch_blocked_tasks.contains(&task.id) {
            for phase in &task.phases {
                if *phase != PipelinePhase::PackageResolve {
                    phases.entry(*phase).or_insert(());
                }
            }
        }
    }
    phases.into_keys().collect()
}

fn dispatch_registry_phase(
    registry: &PhaseRegistry,
    phase_inputs: Option<&dyn PhaseDispatchInputProvider<BuildTask>>,
    publisher: Option<&Arc<PhaseOutputPublisher>>,
    source_load: Option<SourceLoadInputs<'_>>,
    phase_results: &mut BTreeMap<TaskId, Vec<PhaseResult>>,
    native_checkpoint_observations: &mut Option<(
        BuildSessionId,
        &mut Vec<NativeCheckpointObservation>,
    )>,
    task: SchedulerDispatchTask<'_>,
) -> SchedulerDispatchOutcome {
    if task.task.phases.is_empty() {
        return SchedulerDispatchOutcome::blocked(vec![dispatch_diagnostic(
            task.task,
            "missing_phase",
            "scheduler-selected task has no registry phase",
        )]);
    }
    if task
        .task
        .phases
        .iter()
        .all(|phase| *phase == PipelinePhase::PackageResolve)
    {
        return SchedulerDispatchOutcome::complete();
    }

    let mut type_prefix = false;
    let mut registration_prefix = false;
    let mut overload_prefix = false;
    let mut elaboration_prefix = false;
    let mut preparation_prefix = false;
    let mut vc_group = false;
    let dispatch_input = match phase_inputs {
        Some(provider) => {
            match provider
                .dispatch_input_for_task(PhaseDispatchInputRequest::new(task.task, task.snapshot))
            {
                Ok(Some(bundle)) => {
                    if let Err(error) = bundle.validate_snapshot(task.snapshot) {
                        return SchedulerDispatchOutcome::failed(vec![dispatch_diagnostic(
                            task.task,
                            "invalid_phase_dispatch_input",
                            error.to_string(),
                        )]);
                    }
                    bundle
                }
                Ok(None) => {
                    return SchedulerDispatchOutcome::blocked(vec![dispatch_diagnostic(
                        task.task,
                        "missing_phase_input_identities",
                        "owner-provided phase input bundle is unavailable",
                    )]);
                }
                Err(error) => {
                    return SchedulerDispatchOutcome::failed(vec![dispatch_diagnostic(
                        task.task,
                        "invalid_phase_dispatch_input",
                        error.to_string(),
                    )]);
                }
            }
        }
        None => {
            use crate::{
                frontend_adapter::{
                    FrontendService, SourceLoadService, SourceTheoremAlgorithmPreparationService,
                    SourceTheoremArtifactCommitService, SourceTheoremAtpSolveService,
                    SourceTheoremCandidateCheckService, SourceTheoremElaborationService,
                    SourceTheoremModuleResolverService, SourceTheoremOverloadResolutionService,
                    SourceTheoremReflexivityArtifactCommitService,
                    SourceTheoremReflexivityKernelCheckService,
                    SourceTheoremRegistrationResolutionService,
                    SourceTheoremSignatureCollectionService, SourceTheoremTypeCheckingService,
                    SourceTheoremVampireService, SourceTheoremVcDischargeService,
                    SourceTheoremVcGenerationService,
                },
                registry::PhaseService,
            };
            let check_and_elaborate = task.task.kind
                == mizar_build::task_graph::TaskKind::CheckAndElaborate
                && task.task.phases
                    == [
                        PipelinePhase::SignatureCollection,
                        PipelinePhase::TypeChecking,
                        PipelinePhase::RegistrationResolution,
                        PipelinePhase::OverloadResolution,
                        PipelinePhase::Elaboration,
                        PipelinePhase::AlgorithmPreparation,
                    ];
            let vc_task = task.task.kind == mizar_build::task_graph::TaskKind::VcGenerate
                && task.task.phases == [PipelinePhase::VcGenerate];
            let discharge_task = task.task.kind == mizar_build::task_graph::TaskKind::VcDischarge
                && task.task.phases == [PipelinePhase::VcDischarge]
                && matches!(task.task.unit, mizar_build::task_graph::WorkUnit::Vc { .. });
            let atp_task = task.task.kind == mizar_build::task_graph::TaskKind::AtpSolve
                && task.task.phases == [PipelinePhase::AtpSolve]
                && matches!(task.task.unit, mizar_build::task_graph::WorkUnit::Vc { .. });
            let kernel_task = task.task.kind == mizar_build::task_graph::TaskKind::KernelCheck
                && task.task.phases == [PipelinePhase::KernelCheck]
                && matches!(
                    task.task.unit,
                    mizar_build::task_graph::WorkUnit::EvidenceCandidate { .. }
                );
            let backend_task = task.task.kind == mizar_build::task_graph::TaskKind::BackendRun
                && task.task.phases == [PipelinePhase::BackendRun]
                && matches!(&task.task.unit, mizar_build::task_graph::WorkUnit::BackendAttempt { backend_profile, .. } if backend_profile.as_str() == "vampire-4.9");
            let artifact_task = task.task.kind == mizar_build::task_graph::TaskKind::ArtifactCommit
                && task.task.phases == [PipelinePhase::ArtifactCommit]
                && matches!(
                    task.task.unit,
                    mizar_build::task_graph::WorkUnit::Module { .. }
                );
            let reflexivity_discharge_service = registry.descriptors().len() == 13
                && registry
                    .service_for_phase(PipelinePhase::VcDischarge)
                    .is_ok_and(|service| {
                        std::any::Any::type_id(service)
                            == std::any::TypeId::of::<SourceTheoremVcDischargeService>()
                            && registry
                                .descriptor_for_phase(PipelinePhase::VcDischarge)
                                .ok()
                                == Some(&service.phase())
                    });
            let reflexivity_artifact_service =
                (registry.descriptors().len() == 12 || reflexivity_discharge_service)
                    && registry
                        .service_for_phase(PipelinePhase::ArtifactCommit)
                        .is_ok_and(|service| {
                            std::any::Any::type_id(service)
                                == std::any::TypeId::of::<
                                    SourceTheoremReflexivityArtifactCommitService,
                                >()
                                && registry
                                    .descriptor_for_phase(PipelinePhase::ArtifactCommit)
                                    .ok()
                                    == Some(&service.phase())
                        });
            let reflexivity_service = (registry.descriptors().len() == 11
                || reflexivity_artifact_service)
                && registry
                    .service_for_phase(PipelinePhase::KernelCheck)
                    .is_ok_and(|service| {
                        std::any::Any::type_id(service)
                            == std::any::TypeId::of::<SourceTheoremReflexivityKernelCheckService>()
                            && registry
                                .descriptor_for_phase(PipelinePhase::KernelCheck)
                                .ok()
                                == Some(&service.phase())
                    })
                && [
                    (
                        PipelinePhase::SourceLoad,
                        std::any::TypeId::of::<SourceLoadService>(),
                    ),
                    (
                        PipelinePhase::Frontend,
                        std::any::TypeId::of::<FrontendService>(),
                    ),
                ]
                .into_iter()
                .all(|(phase, concrete)| {
                    registry
                        .service_for_phase(phase)
                        .is_ok_and(|service| std::any::Any::type_id(service) == concrete)
                });
            let artifact_service = registry.descriptors().len() == 14
                && registry
                    .service_for_phase(PipelinePhase::ArtifactCommit)
                    .is_ok_and(|service| {
                        std::any::Any::type_id(service)
                            == std::any::TypeId::of::<SourceTheoremArtifactCommitService>()
                            && registry
                                .descriptor_for_phase(PipelinePhase::ArtifactCommit)
                                .ok()
                                == Some(&service.phase())
                    })
                && [
                    (
                        PipelinePhase::SourceLoad,
                        std::any::TypeId::of::<SourceLoadService>(),
                    ),
                    (
                        PipelinePhase::Frontend,
                        std::any::TypeId::of::<FrontendService>(),
                    ),
                ]
                .into_iter()
                .all(|(phase, concrete)| {
                    registry
                        .service_for_phase(phase)
                        .is_ok_and(|service| std::any::Any::type_id(service) == concrete)
                });
            let kernel_service = (registry.descriptors().len() == 13 || artifact_service)
                && registry
                    .service_for_phase(PipelinePhase::KernelCheck)
                    .is_ok_and(|service| {
                        std::any::Any::type_id(service)
                            == std::any::TypeId::of::<SourceTheoremCandidateCheckService>()
                            && registry
                                .descriptor_for_phase(PipelinePhase::KernelCheck)
                                .ok()
                                == Some(&service.phase())
                    });
            let vampire_service = matches!(registry.descriptors().len(), 13 | 14)
                && registry
                    .service_for_phase(PipelinePhase::BackendRun)
                    .is_ok_and(|service| {
                        std::any::Any::type_id(service)
                            == std::any::TypeId::of::<SourceTheoremVampireService>()
                            && registry
                                .descriptor_for_phase(PipelinePhase::BackendRun)
                                .ok()
                                == Some(&service.phase())
                    });
            let vampire_kernel_service = vampire_service
                && registry.descriptors().len() == 14
                && registry
                    .service_for_phase(PipelinePhase::KernelCheck)
                    .is_ok_and(|service| {
                        std::any::Any::type_id(service)
                            == std::any::TypeId::of::<SourceTheoremVampireService>()
                            && registry
                                .descriptor_for_phase(PipelinePhase::KernelCheck)
                                .ok()
                                == Some(&service.phase())
                            && registry
                                .descriptor_for_phase(PipelinePhase::BackendRun)
                                .is_ok_and(|backend| {
                                    backend.schema_version.strip_prefix(
                                        "mizar-driver/source-theorem-vampire/v1;kernel=false;",
                                    ) == service.phase().schema_version.strip_prefix(
                                        "mizar-driver/source-theorem-vampire/v1;kernel=true;",
                                    )
                                })
                    });
            let atp_service =
                (registry.descriptors().len() == 12 || kernel_service || vampire_service)
                    && registry
                        .service_for_phase(PipelinePhase::AtpSolve)
                        .is_ok_and(|service| {
                            std::any::Any::type_id(service)
                                == std::any::TypeId::of::<SourceTheoremAtpSolveService>()
                                && registry.descriptor_for_phase(PipelinePhase::AtpSolve).ok()
                                    == Some(&service.phase())
                        })
                    && (vampire_service
                        || matches!(
                            registry.descriptor_for_phase(PipelinePhase::BackendRun),
                            Err(PhaseRegistryError::MissingPhaseService { .. })
                        ));
            let signature_prefix = check_and_elaborate
                && registry
                    .descriptor_for_phase(PipelinePhase::SignatureCollection)
                    .ok()
                    == Some(&SourceTheoremSignatureCollectionService.phase())
                && registry
                    .service_for_phase(PipelinePhase::SignatureCollection)
                    .is_ok_and(|service| {
                        std::any::Any::type_id(service)
                            == std::any::TypeId::of::<SourceTheoremSignatureCollectionService>()
                    })
                && matches!(
                    registry.descriptor_for_phase(PipelinePhase::TypeChecking),
                    Err(PhaseRegistryError::MissingPhaseService { .. })
                );
            let typed_profile = (check_and_elaborate
                || vc_task
                || discharge_task
                || atp_task
                || backend_task
                || kernel_task
                || artifact_task)
                && registry
                    .descriptor_for_phase(PipelinePhase::SourceLoad)
                    .ok()
                    == Some(&SourceLoadService.phase())
                && registry.descriptor_for_phase(PipelinePhase::Frontend).ok()
                    == Some(
                        &FrontendService {
                            artifact_roots: Vec::new(),
                        }
                        .phase(),
                    )
                && [
                    (
                        PipelinePhase::ModuleResolve,
                        SourceTheoremModuleResolverService.phase(),
                        std::any::TypeId::of::<SourceTheoremModuleResolverService>(),
                    ),
                    (
                        PipelinePhase::SignatureCollection,
                        SourceTheoremSignatureCollectionService.phase(),
                        std::any::TypeId::of::<SourceTheoremSignatureCollectionService>(),
                    ),
                    (
                        PipelinePhase::TypeChecking,
                        SourceTheoremTypeCheckingService.phase(),
                        std::any::TypeId::of::<SourceTheoremTypeCheckingService>(),
                    ),
                ]
                .into_iter()
                .all(|(phase, descriptor, concrete)| {
                    registry.descriptor_for_phase(phase).ok() == Some(&descriptor)
                        && registry
                            .service_for_phase(phase)
                            .is_ok_and(|service| std::any::Any::type_id(service) == concrete)
                });
            type_prefix = check_and_elaborate
                && typed_profile
                && registry.descriptors().len() == 5
                && matches!(
                    registry.descriptor_for_phase(PipelinePhase::RegistrationResolution),
                    Err(PhaseRegistryError::MissingPhaseService { .. })
                );
            let registration_profile = typed_profile
                && registry
                    .descriptor_for_phase(PipelinePhase::RegistrationResolution)
                    .ok()
                    == Some(&SourceTheoremRegistrationResolutionService.phase())
                && registry
                    .service_for_phase(PipelinePhase::RegistrationResolution)
                    .is_ok_and(|service| {
                        std::any::Any::type_id(service)
                            == std::any::TypeId::of::<SourceTheoremRegistrationResolutionService>()
                    });
            registration_prefix = check_and_elaborate
                && registration_profile
                && registry.descriptors().len() == 6
                && matches!(
                    registry.descriptor_for_phase(PipelinePhase::OverloadResolution),
                    Err(PhaseRegistryError::MissingPhaseService { .. })
                );
            let overload_profile = registration_profile
                && registry
                    .descriptor_for_phase(PipelinePhase::OverloadResolution)
                    .ok()
                    == Some(&SourceTheoremOverloadResolutionService.phase())
                && registry
                    .service_for_phase(PipelinePhase::OverloadResolution)
                    .is_ok_and(|service| {
                        std::any::Any::type_id(service)
                            == std::any::TypeId::of::<SourceTheoremOverloadResolutionService>()
                    });
            overload_prefix = check_and_elaborate
                && overload_profile
                && registry.descriptors().len() == 7
                && matches!(
                    registry.descriptor_for_phase(PipelinePhase::Elaboration),
                    Err(PhaseRegistryError::MissingPhaseService { .. })
                );
            let elaboration_profile = overload_profile
                && registry
                    .descriptor_for_phase(PipelinePhase::Elaboration)
                    .ok()
                    == Some(&SourceTheoremElaborationService.phase())
                && registry
                    .service_for_phase(PipelinePhase::Elaboration)
                    .is_ok_and(|service| {
                        std::any::Any::type_id(service)
                            == std::any::TypeId::of::<SourceTheoremElaborationService>()
                    });
            elaboration_prefix = check_and_elaborate
                && elaboration_profile
                && registry.descriptors().len() == 8
                && matches!(
                    registry.descriptor_for_phase(PipelinePhase::AlgorithmPreparation),
                    Err(PhaseRegistryError::MissingPhaseService { .. })
                );
            let preparation_profile = elaboration_profile
                && registry
                    .descriptor_for_phase(PipelinePhase::AlgorithmPreparation)
                    .ok()
                    == Some(&SourceTheoremAlgorithmPreparationService.phase())
                && registry
                    .service_for_phase(PipelinePhase::AlgorithmPreparation)
                    .is_ok_and(|service| {
                        std::any::Any::type_id(service)
                            == std::any::TypeId::of::<SourceTheoremAlgorithmPreparationService>()
                    });
            preparation_prefix = check_and_elaborate
                && preparation_profile
                && registry.descriptors().len() == 9
                && matches!(
                    registry.descriptor_for_phase(PipelinePhase::VcGenerate),
                    Err(PhaseRegistryError::MissingPhaseService { .. })
                );
            let vc_profile = preparation_profile
                && registry
                    .service_for_phase(PipelinePhase::VcGenerate)
                    .is_ok_and(|service| {
                        std::any::Any::type_id(service)
                            == std::any::TypeId::of::<SourceTheoremVcGenerationService>()
                            && registry
                                .descriptor_for_phase(PipelinePhase::VcGenerate)
                                .ok()
                                == Some(&service.phase())
                    })
                && (artifact_service
                    || reflexivity_artifact_service
                    || matches!(
                        registry.descriptor_for_phase(PipelinePhase::ArtifactCommit),
                        Err(PhaseRegistryError::MissingPhaseService { .. })
                    ));
            let discharge_profile = vc_profile
                && (registry.descriptors().len() == 11
                    || atp_service
                    || (reflexivity_service && reflexivity_discharge_service))
                && registry
                    .service_for_phase(PipelinePhase::VcDischarge)
                    .is_ok_and(|service| {
                        std::any::Any::type_id(service)
                            == std::any::TypeId::of::<SourceTheoremVcDischargeService>()
                            && registry
                                .descriptor_for_phase(PipelinePhase::VcDischarge)
                                .ok()
                                == Some(&service.phase())
                    });
            let vc_prefix = (check_and_elaborate || vc_task)
                && vc_profile
                && (registry.descriptors().len() == 10 || discharge_profile || reflexivity_service);
            let discharge_prefix = discharge_task && discharge_profile;
            let atp_prefix = atp_task && discharge_profile && atp_service;
            let reflexivity_artifact_prefix = artifact_task
                && vc_profile
                && reflexivity_service
                && reflexivity_artifact_service
                && task.task.dependencies.len() == 3;
            let reflexivity_prefix = reflexivity_artifact_prefix
                || (kernel_task
                    && vc_profile
                    && reflexivity_service
                    && task.task.dependencies.len() == 1);
            let vampire_backend_prefix =
                backend_task && discharge_profile && atp_service && vampire_service;
            let vampire_kernel_prefix =
                kernel_task && discharge_profile && atp_service && vampire_kernel_service;
            let kernel_prefix = kernel_task && discharge_profile && atp_service && kernel_service;
            let artifact_prefix = artifact_task
                && discharge_profile
                && atp_service
                && kernel_service
                && artifact_service;
            let candidate_prefix = atp_prefix
                || kernel_prefix
                || artifact_prefix
                || vampire_backend_prefix
                || vampire_kernel_prefix;
            vc_group = vc_prefix && check_and_elaborate;
            if !signature_prefix
                && !type_prefix
                && !registration_prefix
                && !overload_prefix
                && !elaboration_prefix
                && !preparation_prefix
                && !vc_prefix
                && !discharge_prefix
                && !atp_prefix
                && !kernel_prefix
                && task.task.phases.iter().any(|phase| {
                    matches!(
                        registry.descriptor_for_phase(*phase),
                        Err(PhaseRegistryError::MissingPhaseService { .. })
                    )
                })
            {
                return SchedulerDispatchOutcome::blocked(vec![dispatch_diagnostic(
                    task.task,
                    "missing_phase_service",
                    "phase service is unavailable at dispatch time",
                )]);
            }
            let bundle = (|| {
                use crate::{
                    frontend_adapter::{
                        FrontendService, SourceLoadService, SourceTheoremModuleResolverService,
                    },
                    registry::PhaseService,
                };
                use mizar_ir::{
                    dispatch_input::{PhaseDispatchInputBundle, SealedParentOutputHandle},
                    identity::{OutputKind, PipelinePhase as IrPhase, WorkUnit as IrWorkUnit},
                };
                let expected = match task.task.phases.as_slice() {
                    [PipelinePhase::SourceLoad] => SourceLoadService.phase(),
                    [PipelinePhase::Frontend] => FrontendService {
                        artifact_roots: Vec::new(),
                    }
                    .phase(),
                    [PipelinePhase::VcGenerate] if vc_prefix => registry
                        .descriptor_for_phase(PipelinePhase::VcGenerate)
                        .ok()?
                        .clone(),
                    [PipelinePhase::VcDischarge] if discharge_prefix => registry
                        .descriptor_for_phase(PipelinePhase::VcDischarge)
                        .ok()?
                        .clone(),
                    [PipelinePhase::AtpSolve] if atp_prefix => registry
                        .descriptor_for_phase(PipelinePhase::AtpSolve)
                        .ok()?
                        .clone(),
                    [PipelinePhase::BackendRun] if vampire_backend_prefix => registry
                        .descriptor_for_phase(PipelinePhase::BackendRun)
                        .ok()?
                        .clone(),
                    [PipelinePhase::KernelCheck]
                        if kernel_prefix || reflexivity_prefix || vampire_kernel_prefix =>
                    {
                        registry
                            .descriptor_for_phase(PipelinePhase::KernelCheck)
                            .ok()?
                            .clone()
                    }
                    [PipelinePhase::ArtifactCommit]
                        if artifact_prefix || reflexivity_artifact_prefix =>
                    {
                        registry
                            .descriptor_for_phase(PipelinePhase::ArtifactCommit)
                            .ok()?
                            .clone()
                    }
                    [PipelinePhase::ModuleResolve] => {
                        if std::any::Any::type_id(
                            registry
                                .service_for_phase(PipelinePhase::ModuleResolve)
                                .ok()?,
                        ) != std::any::TypeId::of::<SourceTheoremModuleResolverService>()
                        {
                            return None;
                        }
                        SourceTheoremModuleResolverService.phase()
                    }
                    _ if signature_prefix
                        || type_prefix
                        || registration_prefix
                        || overload_prefix
                        || elaboration_prefix
                        || preparation_prefix
                        || vc_group =>
                    {
                        SourceTheoremSignatureCollectionService.phase()
                    }
                    _ => return None,
                };
                if registry.descriptor_for_phase(task.task.phases[0]).ok()? != &expected {
                    return None;
                }
                let publisher = publisher?;
                let inputs = source_load?;
                if inputs.snapshot.id != task.snapshot {
                    return None;
                }
                let module = match &task.task.unit {
                    mizar_build::task_graph::WorkUnit::Module { module } => module,
                    mizar_build::task_graph::WorkUnit::Vc { module, .. }
                        if discharge_prefix || atp_prefix =>
                    {
                        module
                    }
                    mizar_build::task_graph::WorkUnit::BackendAttempt { module, .. }
                        if vampire_backend_prefix =>
                    {
                        module
                    }
                    mizar_build::task_graph::WorkUnit::EvidenceCandidate { module, .. }
                        if kernel_prefix || reflexivity_prefix || vampire_kernel_prefix =>
                    {
                        module
                    }
                    _ => return None,
                };
                let mut versions = inputs.snapshot.source_versions.iter().filter(|version| {
                    version.package_id == module.package && version.module_path == module.path
                });
                let version = versions.next()?;
                if versions.next().is_some() {
                    return None;
                }
                let key = crate::frontend_adapter::source_input_hash(version);
                // A cancelled native invocation observes its real entry checkpoint before
                // obsolete parent/publisher access; it cannot consume or publish outputs.
                if matches!(
                    task.task.phases.as_slice(),
                    [PipelinePhase::SourceLoad] | [PipelinePhase::Frontend]
                ) && task
                    .cancellation
                    .as_ref()
                    .is_some_and(|token| token.snapshot == task.snapshot)
                    && inputs
                        .captured
                        .is_some_and(|capture| capture.native_sources().is_some())
                    && std::any::Any::type_id(registry.service_for_phase(task.task.phases[0]).ok()?)
                        == if task.task.phases[0] == PipelinePhase::SourceLoad {
                            std::any::TypeId::of::<SourceLoadService>()
                        } else {
                            std::any::TypeId::of::<FrontendService>()
                        }
                {
                    return Some(PhaseDispatchInputBundle::without_parent_outputs(
                        task.snapshot,
                        key,
                        Vec::new(),
                    ));
                }
                publisher.validate_current_snapshot(task.snapshot).ok()?;
                if task.task.phases == [PipelinePhase::SourceLoad] {
                    return Some(PhaseDispatchInputBundle::without_parent_outputs(
                        task.snapshot,
                        key,
                        Vec::new(),
                    ));
                }
                let unit = IrWorkUnit::new(module_work_unit_label(
                    module.package.as_str(),
                    module.path.as_str(),
                ));
                let named = if discharge_prefix || candidate_prefix || reflexivity_prefix {
                    vec![mizar_ir::identity::NamedInputHash {
                        name: "source".to_owned(),
                        domain: crate::frontend_adapter::SOURCE_UNIT_CACHE_KEY_VERSION.to_owned(),
                        digest: key,
                    }]
                } else {
                    Vec::new()
                };
                let upstream = if vampire_backend_prefix || vampire_kernel_prefix {
                    let (phase, kind) = if vampire_backend_prefix {
                        (PipelinePhase::AtpSolve, "SourceTheoremCandidateInputs")
                    } else {
                        (PipelinePhase::BackendRun, "SourceTheoremVampireRun")
                    };
                    let mut outputs = task.task.dependencies.iter().filter_map(|id| {
                        let [result] = phase_results.get(id)?.as_slice() else {
                            return None;
                        };
                        let [output] = result.output_refs.as_slice() else {
                            return None;
                        };
                        (result.status == PhaseStatus::Complete
                            && result.diagnostics.is_empty()
                            && output.phase() == &IrPhase::from(phase)
                            && output.output_kind() == &OutputKind::new(kind)
                            && output.snapshot() == task.snapshot
                            && output.work_unit() == &unit
                            && output.schema_version() == mizar_ir::storage::SchemaVersion::new(1)
                            && output.lineage().named_input_hashes == named
                            && output.lineage().parents.len() == 3)
                            .then_some(output)
                    });
                    let output = outputs.next()?;
                    if outputs.next().is_some() {
                        return None;
                    }
                    Some(output)
                } else {
                    None
                };
                let direct = if discharge_prefix || candidate_prefix || reflexivity_prefix {
                    let (phase, kind) = if candidate_prefix {
                        (PipelinePhase::VcDischarge, "SourceTheoremDischarge")
                    } else {
                        (PipelinePhase::VcGenerate, "SourceTheoremVC")
                    };
                    let mut candidates = phase_results.iter().filter_map(|(id, results)| {
                        if upstream.is_none() && !task.task.dependencies.contains(id) {
                            return None;
                        }
                        let [result] = results.as_slice() else {
                            return None;
                        };
                        let [output] = result.output_refs.as_slice() else {
                            return None;
                        };
                        (result.status == PhaseStatus::Complete
                            && result.diagnostics.is_empty()
                            && output.phase() == &IrPhase::from(phase)
                            && output.output_kind() == &OutputKind::new(kind)
                            && output.snapshot() == task.snapshot
                            && output.work_unit() == &unit
                            && output.schema_version() == mizar_ir::storage::SchemaVersion::new(1)
                            && output.lineage().named_input_hashes == named
                            && upstream.is_none_or(|upstream| {
                                upstream.lineage().parents.contains(&output.output())
                            }))
                        .then_some(output)
                    });
                    let output = candidates.next()?;
                    if candidates.next().is_some() {
                        return None;
                    }
                    Some(output)
                } else {
                    None
                };
                let vc = if candidate_prefix {
                    let discharge = direct?;
                    if discharge.lineage().parents.len() != 2 {
                        return None;
                    }
                    let mut candidates = phase_results.values().filter_map(|results| {
                        let [result] = results.as_slice() else {
                            return None;
                        };
                        let [output] = result.output_refs.as_slice() else {
                            return None;
                        };
                        (result.status == PhaseStatus::Complete
                            && result.diagnostics.is_empty()
                            && output.phase() == &IrPhase::from(PipelinePhase::VcGenerate)
                            && output.output_kind() == &OutputKind::new("SourceTheoremVC")
                            && output.snapshot() == task.snapshot
                            && output.work_unit() == &unit
                            && output.schema_version() == mizar_ir::storage::SchemaVersion::new(1)
                            && output.lineage().named_input_hashes == named
                            && discharge.lineage().parents.contains(&output.output()))
                        .then_some(output)
                    });
                    let output = candidates.next()?;
                    if candidates.next().is_some() {
                        return None;
                    }
                    Some(output)
                } else {
                    direct
                };
                let parents = if (vc_task && vc_prefix)
                    || discharge_prefix
                    || candidate_prefix
                    || reflexivity_prefix
                {
                    let mut dependencies = phase_results.iter().filter_map(|(id, results)| {
                        if ((!discharge_prefix && !candidate_prefix && !reflexivity_prefix)
                            || (discharge_prefix
                                && reflexivity_service
                                && reflexivity_discharge_service)
                            || reflexivity_artifact_prefix)
                            && !task.task.dependencies.contains(id)
                        {
                            return None;
                        }
                        let expected = [
                            (
                                PipelinePhase::SignatureCollection,
                                "SourceTheoremModuleSummary",
                            ),
                            (PipelinePhase::TypeChecking, "SourceTheoremTypedAst"),
                            (
                                PipelinePhase::RegistrationResolution,
                                "SourceTheoremRegistrationClosure",
                            ),
                            (PipelinePhase::OverloadResolution, "SourceTheoremMetadata"),
                            (PipelinePhase::Elaboration, "SourceTheoremCore"),
                            (
                                PipelinePhase::AlgorithmPreparation,
                                "SourceTheoremPreparation",
                            ),
                        ];
                        if results.len() != expected.len()
                            || !results.iter().zip(expected).all(|(result, (phase, kind))| {
                                let [output] = result.output_refs.as_slice() else {
                                    return false;
                                };
                                result.status == PhaseStatus::Complete
                                    && result.diagnostics.is_empty()
                                    && output.phase() == &IrPhase::from(phase)
                                    && output.output_kind() == &OutputKind::new(kind)
                                    && output.snapshot() == task.snapshot
                                    && output.work_unit() == &unit
                                    && output.schema_version()
                                        == mizar_ir::storage::SchemaVersion::new(1)
                                    && (!(discharge_prefix
                                        || candidate_prefix
                                        || reflexivity_prefix)
                                        || output.lineage().named_input_hashes == named)
                            })
                        {
                            return None;
                        }
                        let metadata = &results[3].output_refs[0];
                        let core = &results[4].output_refs[0];
                        let preparation = &results[5].output_refs[0];
                        (core.lineage().parents == vec![metadata.output()]
                            && preparation.lineage().parents == vec![core.output()]
                            && vc.is_none_or(|vc| {
                                vc.lineage().parents.len() == 2
                                    && vc.lineage().parents.contains(&core.output())
                                    && vc.lineage().parents.contains(&preparation.output())
                            })
                            && (!candidate_prefix
                                || direct?.lineage().parents.contains(&core.output())))
                        .then_some((&results[0].output_refs[0], core, preparation))
                    });
                    let (summary, core, preparation) = dependencies.next()?;
                    if dependencies.next().is_some() {
                        return None;
                    }
                    let mut parents = vec![core, vc.unwrap_or(preparation)];
                    if reflexivity_prefix {
                        parents.insert(1, preparation);
                    }
                    if candidate_prefix {
                        parents.push(direct?);
                    }
                    if let Some(upstream) = upstream {
                        if ![core.output(), vc?.output(), direct?.output()]
                            .iter()
                            .all(|id| upstream.lineage().parents.contains(id))
                        {
                            return None;
                        }
                        if vampire_kernel_prefix {
                            parents.push(upstream);
                        }
                    }
                    if reflexivity_artifact_prefix {
                        let mut kernels = task.task.dependencies.iter().filter_map(|id| {
                            let [result] = phase_results.get(id)?.as_slice() else {
                                return None;
                            };
                            let [kernel] = result.output_refs.as_slice() else {
                                return None;
                            };
                            (result.status == PhaseStatus::Complete
                                && result.diagnostics.is_empty()
                                && kernel.phase() == &IrPhase::from(PipelinePhase::KernelCheck)
                                && kernel.output_kind()
                                    == &OutputKind::new("SourceTheoremReflexivityKernelStatus")
                                && kernel.snapshot() == task.snapshot
                                && kernel.work_unit() == &unit
                                && kernel.schema_version()
                                    == mizar_ir::storage::SchemaVersion::new(1)
                                && kernel.lineage().named_input_hashes == named
                                && kernel.lineage().parents.len() == 3
                                && [core.output(), preparation.output(), vc?.output()]
                                    .iter()
                                    .all(|parent| kernel.lineage().parents.contains(parent)))
                            .then_some(kernel)
                        });
                        let kernel = kernels.next()?;
                        if kernels.next().is_some() {
                            return None;
                        }
                        parents.insert(0, summary);
                        parents.push(kernel);
                    }
                    if artifact_prefix {
                        let mut kernels = task.task.dependencies.iter().filter_map(|id| {
                            let [result] = phase_results.get(id)?.as_slice() else {
                                return None;
                            };
                            let [kernel, file] = result.output_refs.as_slice() else {
                                return None;
                            };
                            (result.status == PhaseStatus::Complete
                                && result.diagnostics.is_empty()
                                && [
                                    (kernel, "SourceTheoremCandidateCheck"),
                                    (file, "SourceTheoremCandidateWitnessFile"),
                                ]
                                .into_iter()
                                .all(|(output, kind)| {
                                    output.phase() == &IrPhase::from(PipelinePhase::KernelCheck)
                                        && output.output_kind() == &OutputKind::new(kind)
                                        && output.snapshot() == task.snapshot
                                        && output.work_unit() == &unit
                                        && output.schema_version()
                                            == mizar_ir::storage::SchemaVersion::new(1)
                                        && output.lineage().named_input_hashes == named
                                })
                                && kernel.lineage().parents.len() == 4
                                && [core.output(), vc?.output(), direct?.output()]
                                    .iter()
                                    .all(|id| kernel.lineage().parents.contains(id))
                                && file.lineage().parents == vec![kernel.output()])
                            .then_some((kernel, file))
                        });
                        let (kernel, file) = kernels.next()?;
                        if kernels.next().is_some() {
                            return None;
                        }
                        parents.insert(0, summary);
                        parents.extend([kernel, file]);
                    }
                    parents
                } else if task.task.phases == [PipelinePhase::ModuleResolve]
                    || signature_prefix
                    || type_prefix
                    || registration_prefix
                    || overload_prefix
                    || elaboration_prefix
                    || preparation_prefix
                    || vc_group
                {
                    let (parent_phase, parent_kind) = if signature_prefix
                        || type_prefix
                        || registration_prefix
                        || overload_prefix
                        || elaboration_prefix
                        || preparation_prefix
                        || vc_group
                    {
                        (
                            IrPhase::from(PipelinePhase::ModuleResolve),
                            OutputKind::new("SourceTheoremModuleCandidates"),
                        )
                    } else {
                        (
                            IrPhase::from(PipelinePhase::Frontend),
                            OutputKind::new("FrontendOutput"),
                        )
                    };
                    let mut parents = task.task.dependencies.iter().filter_map(|id| {
                        let [result] = phase_results.get(id)?.as_slice() else {
                            return None;
                        };
                        let [parent] = result.output_refs.as_slice() else {
                            return None;
                        };
                        (result.status == PhaseStatus::Complete
                            && result.diagnostics.is_empty()
                            && parent.phase() == &parent_phase
                            && parent.work_unit() == &unit
                            && parent.output_kind() == &parent_kind
                            && parent.schema_version() == mizar_ir::storage::SchemaVersion::new(1))
                        .then_some(parent)
                    });
                    let parent = parents.next()?;
                    if parents.next().is_some() {
                        return None;
                    }
                    vec![parent]
                } else {
                    let parents = task
                        .task
                        .dependencies
                        .iter()
                        .flat_map(|id| phase_results.get(id).into_iter().flatten())
                        .filter(|result| result.status == PhaseStatus::Complete)
                        .flat_map(|result| result.output_refs.iter())
                        .filter(|parent| {
                            (parent.phase() == &IrPhase::from(PipelinePhase::SourceLoad)
                                && parent.work_unit() == &unit
                                && parent.output_kind() == &OutputKind::new("SourceUnit"))
                                || (parent.phase() == &IrPhase::from(PipelinePhase::Frontend)
                                    && parent.output_kind() == &OutputKind::new("FrontendOutput"))
                        })
                        .collect::<Vec<_>>();
                    if parents
                        .iter()
                        .filter(|parent| {
                            parent.phase() == &IrPhase::from(PipelinePhase::SourceLoad)
                        })
                        .count()
                        != 1
                    {
                        return None;
                    }
                    parents
                };
                let parents = parents
                    .into_iter()
                    .map(|parent| {
                        if inputs
                            .captured
                            .is_some_and(|capture| capture.native_sources().is_some())
                        {
                            SealedParentOutputHandle::from_published_output(
                                publisher,
                                task.snapshot,
                                parent.clone(),
                            )
                        } else {
                            SealedParentOutputHandle::from_current_output(
                                publisher,
                                task.snapshot,
                                parent.clone(),
                            )
                        }
                        .ok()
                    })
                    .collect::<Option<Vec<_>>>()?;
                let mut dependencies = inputs
                    .module_index
                    .dependency_summaries
                    .iter()
                    .map(|summary| summary.content_hash)
                    .collect::<Vec<_>>();
                dependencies.sort_by(|left, right| left.as_bytes().cmp(right.as_bytes()));
                PhaseDispatchInputBundle::new(task.snapshot, key, dependencies, parents).ok()
            })();
            let Some(bundle) = bundle else {
                return SchedulerDispatchOutcome::blocked(vec![dispatch_diagnostic(
                    task.task,
                    "missing_phase_input_identities",
                    "owner-provided phase input bundle is unavailable",
                )]);
            };
            bundle
        }
    };

    let mut dispatched_descriptors = BTreeSet::new();
    for phase in &task.task.phases {
        if *phase == PipelinePhase::PackageResolve {
            continue;
        }
        let descriptor = match registry.descriptor_for_phase(*phase) {
            Ok(descriptor) => descriptor,
            Err(PhaseRegistryError::MissingPhaseService { .. }) => {
                return SchedulerDispatchOutcome::blocked(vec![dispatch_diagnostic(
                    task.task,
                    "missing_phase_service",
                    "phase service is unavailable at dispatch time",
                )]);
            }
            Err(error) => {
                return SchedulerDispatchOutcome::failed(vec![dispatch_diagnostic(
                    task.task,
                    "phase_registry_error",
                    error.to_string(),
                )]);
            }
        };
        let descriptor_key = (
            descriptor.service_name.clone(),
            descriptor.schema_version.clone(),
            descriptor.output_kind.clone(),
            descriptor.phases.clone(),
        );
        if !dispatched_descriptors.insert(descriptor_key) {
            continue;
        }
        let input = if (*phase == PipelinePhase::TypeChecking
            && (type_prefix
                || registration_prefix
                || overload_prefix
                || elaboration_prefix
                || preparation_prefix
                || vc_group))
            || ((registration_prefix
                || overload_prefix
                || elaboration_prefix
                || preparation_prefix
                || vc_group)
                && *phase == PipelinePhase::RegistrationResolution)
            || ((overload_prefix || elaboration_prefix || preparation_prefix || vc_group)
                && *phase == PipelinePhase::OverloadResolution)
            || ((elaboration_prefix || preparation_prefix || vc_group)
                && *phase == PipelinePhase::Elaboration)
            || ((preparation_prefix || vc_group) && *phase == PipelinePhase::AlgorithmPreparation)
        {
            let bundle = (|| {
                use mizar_ir::{
                    dispatch_input::{PhaseDispatchInputBundle, SealedParentOutputHandle},
                    identity::{OutputKind, PipelinePhase as IrPhase, WorkUnit as IrWorkUnit},
                    storage::SchemaVersion,
                };
                let results = phase_results.get(&task.task.id)?;
                let expected: &[(PipelinePhase, &str)] = if *phase == PipelinePhase::TypeChecking {
                    &[(
                        PipelinePhase::SignatureCollection,
                        "SourceTheoremModuleSummary",
                    )]
                } else if *phase == PipelinePhase::RegistrationResolution {
                    &[
                        (
                            PipelinePhase::SignatureCollection,
                            "SourceTheoremModuleSummary",
                        ),
                        (PipelinePhase::TypeChecking, "SourceTheoremTypedAst"),
                    ]
                } else if *phase == PipelinePhase::OverloadResolution {
                    &[
                        (
                            PipelinePhase::SignatureCollection,
                            "SourceTheoremModuleSummary",
                        ),
                        (PipelinePhase::TypeChecking, "SourceTheoremTypedAst"),
                        (
                            PipelinePhase::RegistrationResolution,
                            "SourceTheoremRegistrationClosure",
                        ),
                    ]
                } else if *phase == PipelinePhase::Elaboration {
                    &[
                        (
                            PipelinePhase::SignatureCollection,
                            "SourceTheoremModuleSummary",
                        ),
                        (PipelinePhase::TypeChecking, "SourceTheoremTypedAst"),
                        (
                            PipelinePhase::RegistrationResolution,
                            "SourceTheoremRegistrationClosure",
                        ),
                        (PipelinePhase::OverloadResolution, "SourceTheoremMetadata"),
                    ]
                } else {
                    &[
                        (
                            PipelinePhase::SignatureCollection,
                            "SourceTheoremModuleSummary",
                        ),
                        (PipelinePhase::TypeChecking, "SourceTheoremTypedAst"),
                        (
                            PipelinePhase::RegistrationResolution,
                            "SourceTheoremRegistrationClosure",
                        ),
                        (PipelinePhase::OverloadResolution, "SourceTheoremMetadata"),
                        (PipelinePhase::Elaboration, "SourceTheoremCore"),
                    ]
                };
                if results.len() != expected.len() {
                    return None;
                }
                let mizar_build::task_graph::WorkUnit::Module { module } = &task.task.unit else {
                    return None;
                };
                let unit = IrWorkUnit::new(module_work_unit_label(
                    module.package.as_str(),
                    module.path.as_str(),
                ));
                for (result, (phase, kind)) in results.iter().zip(expected) {
                    let [parent] = result.output_refs.as_slice() else {
                        return None;
                    };
                    if result.status != PhaseStatus::Complete
                        || !result.diagnostics.is_empty()
                        || parent.snapshot() != task.snapshot
                        || parent.work_unit() != &unit
                        || parent.phase() != &IrPhase::from(*phase)
                        || parent.output_kind() != &OutputKind::new(*kind)
                        || parent.schema_version() != SchemaVersion::new(1)
                    {
                        return None;
                    }
                }
                let parents = if *phase == PipelinePhase::OverloadResolution {
                    let [_, typed, registration] = results.as_slice() else {
                        return None;
                    };
                    let typed = &typed.output_refs[0];
                    let registration = &registration.output_refs[0];
                    if registration.lineage().parents != vec![typed.output()] {
                        return None;
                    }
                    vec![typed, registration]
                } else if *phase == PipelinePhase::Elaboration {
                    let [_, typed, registration, metadata] = results.as_slice() else {
                        return None;
                    };
                    let typed = &typed.output_refs[0];
                    let registration = &registration.output_refs[0];
                    let metadata = &metadata.output_refs[0];
                    if metadata.lineage().parents.len() != 2
                        || !metadata.lineage().parents.contains(&typed.output())
                        || !metadata.lineage().parents.contains(&registration.output())
                    {
                        return None;
                    }
                    vec![metadata]
                } else if *phase == PipelinePhase::AlgorithmPreparation {
                    let [_, _, _, metadata, core] = results.as_slice() else {
                        return None;
                    };
                    let core = &core.output_refs[0];
                    if core.lineage().parents != vec![metadata.output_refs[0].output()] {
                        return None;
                    }
                    vec![core]
                } else {
                    let [parent] = results.last()?.output_refs.as_slice() else {
                        return None;
                    };
                    vec![parent]
                };
                let publisher = publisher?;
                let parents = parents
                    .into_iter()
                    .map(|parent| {
                        if source_load.is_some_and(|inputs| {
                            inputs
                                .captured
                                .is_some_and(|capture| capture.native_sources().is_some())
                        }) {
                            SealedParentOutputHandle::from_published_output(
                                publisher,
                                task.snapshot,
                                parent.clone(),
                            )
                        } else {
                            SealedParentOutputHandle::from_current_output(
                                publisher,
                                task.snapshot,
                                parent.clone(),
                            )
                        }
                        .ok()
                    })
                    .collect::<Option<Vec<_>>>()?;
                PhaseDispatchInputBundle::new(
                    dispatch_input.snapshot(),
                    dispatch_input.identities().input_hash(),
                    dispatch_input.identities().dependency_hashes().to_vec(),
                    parents,
                )
                .ok()
            })();
            let Some(bundle) = bundle else {
                return SchedulerDispatchOutcome::blocked(vec![dispatch_diagnostic(
                    task.task,
                    "missing_phase_input_identities",
                    "owner-provided phase input bundle is unavailable",
                )]);
            };
            PhaseInput::new(task.task.unit.clone(), bundle)
        } else {
            PhaseInput::new(task.task.unit.clone(), dispatch_input.clone())
        };
        let input_snapshot = input.snapshot;
        let delivered_cancellation = task.cancellation.clone();
        match registry.execute_phase_with_resources(
            *phase,
            input,
            PhaseExecutionResources {
                cancellation: delivered_cancellation.clone(),
                output_publisher: publisher.cloned(),
                source_load,
                diagnostics: matches!(phase, PipelinePhase::SourceLoad | PipelinePhase::Frontend)
                    .then(|| {
                        let (diagnostic_phase, producer) = if *phase == PipelinePhase::SourceLoad {
                            (
                                mizar_diagnostics::failure_record::PipelinePhase::SourceLoad,
                                "SourceLoad",
                            )
                        } else {
                            (
                                mizar_diagnostics::failure_record::PipelinePhase::Frontend,
                                "Frontend",
                            )
                        };
                        mizar_diagnostics::sink::DiagnosticSink::new(
                            mizar_diagnostics::sink::DiagnosticProducerScope::new(
                                diagnostic_phase,
                                task.snapshot,
                                producer,
                            ),
                        )
                    }),
            },
        ) {
            Ok(result) => {
                let mut result = result.result;
                let status = result.status;

                let temporary_root = (|| {
                    let inputs = source_load?;
                    let service = registry.service_for_phase(*phase).ok()?;
                    if ![
                        std::any::TypeId::of::<
                            crate::frontend_adapter::SourceTheoremArtifactCommitService,
                        >(),
                        std::any::TypeId::of::<
                            crate::frontend_adapter::SourceTheoremReflexivityArtifactCommitService,
                        >(),
                    ]
                    .contains(&std::any::Any::type_id(service))
                        || &service.phase() != descriptor
                    {
                        return None;
                    }
                    let mizar_build::task_graph::WorkUnit::Module { module } = &task.task.unit
                    else {
                        return None;
                    };
                    let version = inputs.snapshot.source_versions.iter().find(|version| {
                        version.package_id == module.package && version.module_path == module.path
                    })?;
                    if !matches!(
                        version.origin,
                        mizar_session::SourceOrigin::OpenBuffer { .. }
                    ) {
                        return None;
                    }
                    let package = inputs
                        .build_plan
                        .packages
                        .iter()
                        .find(|package| package.package_id == module.package)?;
                    let mizar_build::planner::PackagePlanSource::Workspace { root, .. } =
                        &package.source
                    else {
                        return None;
                    };
                    let package_root =
                        std::path::PathBuf::from(inputs.snapshot.workspace_root.as_str())
                            .join(root)
                            .canonicalize()
                            .ok()?;
                    let label = mizar_artifact::store::PublishedArtifactPath::new(
                        &result.artifact_commit.as_ref()?.manifest().artifact_root,
                    )
                    .ok()?;
                    Some((package_root.join(label.as_str()), package_root))
                })();
                let valid_outputs = result.output_refs.iter().all(|output| {
                    publisher.is_some_and(|publisher| {
                        publisher
                            .validate_output(
                                task.snapshot,
                                output,
                                if source_load.is_some_and(|inputs| {
                                    inputs
                                        .captured
                                        .is_some_and(|capture| capture.native_sources().is_some())
                                }) {
                                    OutputAuthorization::Published
                                } else {
                                    OutputAuthorization::CurrentPackage
                                },
                            )
                            .is_ok()
                            && publisher.storage().validate_handle(output).is_ok()
                    })
                });
                let cancelled_without_outputs = status == PhaseStatus::Cancelled
                    && task
                        .cancellation
                        .as_ref()
                        .is_some_and(|token| token.snapshot == task.snapshot)
                    && result.output_refs.is_empty()
                    && result.artifact_commit.is_none();
                let valid_snapshot = cancelled_without_outputs
                    || publisher.is_none_or(|publisher| {
                        publisher.validate_current_snapshot(task.snapshot).is_ok()
                    });
                if !valid_outputs
                    || !valid_snapshot
                    || result
                        .diagnostics
                        .iter()
                        .any(|batch| batch.scope().source_snapshot() != task.snapshot)
                {
                    if let Some((root, boundary)) = temporary_root {
                        crate::frontend_adapter::remove_native_artifact_staging(&root, &boundary);
                    }
                    return SchedulerDispatchOutcome::failed(vec![dispatch_diagnostic(
                        task.task,
                        "invalid_phase_result",
                        "phase result failed snapshot or sealed-output validation",
                    )]);
                }
                // The native matching-token entry branch is its sole Cancelled origin.
                // Any new origin must preserve or strengthen this receipt attribution.
                if let Some((session, observations)) = native_checkpoint_observations.as_mut()
                    && *phase == PipelinePhase::Frontend
                    && registry.service_for_phase(*phase).is_ok_and(|service| {
                        std::any::Any::type_id(service)
                            == std::any::TypeId::of::<crate::frontend_adapter::FrontendService>()
                    })
                    && input_snapshot == task.snapshot
                    && status == PhaseStatus::Cancelled
                    && result.diagnostics.is_empty()
                    && result.output_refs.is_empty()
                    && result.artifact_commit.is_none()
                    && let Some(cancellation) =
                        delivered_cancellation.filter(|token| token.snapshot == input_snapshot)
                {
                    observations.push(NativeCheckpointObservation {
                        session: *session,
                        task: task.task.id.clone(),
                        checkpoint: NativeCheckpoint::FrontendServiceEntry,
                        input_snapshot,
                        cancellation,
                    });
                }
                if status != PhaseStatus::Complete {
                    result.output_refs.clear();
                }
                if result.artifact_commit.is_some() {
                    let eligible = (|| {
                        use crate::frontend_adapter::{
                            SourceTheoremArtifactCommitService,
                            SourceTheoremReflexivityArtifactCommitService,
                        };
                        use mizar_build::task_graph::{TaskKind, WorkUnit};
                        use mizar_ir::{
                            identity::{
                                OutputKind, PipelinePhase as IrPhase, WorkUnit as IrWorkUnit,
                            },
                            storage::SchemaVersion,
                        };
                        if *phase != PipelinePhase::ArtifactCommit
                            || task.task.kind != TaskKind::ArtifactCommit
                            || task.task.phases != [PipelinePhase::ArtifactCommit]
                            || status != PhaseStatus::Complete
                            || !result.diagnostics.is_empty()
                            || !registry.service_for_phase(*phase).is_ok_and(|service| {
                                [
                                    std::any::TypeId::of::<SourceTheoremArtifactCommitService>(),
                                    std::any::TypeId::of::<
                                        SourceTheoremReflexivityArtifactCommitService,
                                    >(),
                                ]
                                .contains(&std::any::Any::type_id(service))
                                    && &service.phase() == descriptor
                            })
                        {
                            return false;
                        }
                        let WorkUnit::Module { module } = &task.task.unit else {
                            return false;
                        };
                        let [output] = result.output_refs.as_slice() else {
                            return false;
                        };
                        let Some(publisher) = publisher else {
                            return false;
                        };
                        if !source_load.is_some_and(|inputs| {
                            inputs.snapshot.id == task.snapshot
                                && inputs.captured.is_some_and(|capture| {
                                    capture.native_sources().is_some()
                                        && capture.snapshot() == inputs.snapshot
                                })
                        }) {
                            return false;
                        }
                        let kind = OutputKind::new("SourceTheoremArtifactData");
                        output.snapshot() == task.snapshot
                            && output.phase() == &IrPhase::from(PipelinePhase::ArtifactCommit)
                            && output.work_unit()
                                == &IrWorkUnit::new(module_work_unit_label(
                                    module.package.as_str(),
                                    module.path.as_str(),
                                ))
                            && output.output_kind() == &kind
                            && output.schema_version() == SchemaVersion::new(1)
                            && publisher
                                .validate_output(
                                    task.snapshot,
                                    output,
                                    OutputAuthorization::Published,
                                )
                                .is_ok()
                    })();
                    if !eligible {
                        if let Some((root, boundary)) = temporary_root {
                            crate::frontend_adapter::remove_native_artifact_staging(
                                &root, &boundary,
                            );
                        }
                        result.artifact_commit = None;
                    }
                }
                phase_results
                    .entry(task.task.id.clone())
                    .or_default()
                    .push(result);
                let diagnostic = phase_status_diagnostic(task.task, status);
                match status {
                    PhaseStatus::Complete => {}
                    PhaseStatus::Recoverable | PhaseStatus::Fatal => {
                        return SchedulerDispatchOutcome::failed(diagnostic.into_iter().collect());
                    }
                    PhaseStatus::Blocking => {
                        return SchedulerDispatchOutcome::blocked(diagnostic.into_iter().collect());
                    }
                    PhaseStatus::Cancelled => return SchedulerDispatchOutcome::cancelled(),
                }
            }
            Err(PhaseRegistryError::MissingPhaseService { .. }) => {
                return SchedulerDispatchOutcome::blocked(vec![dispatch_diagnostic(
                    task.task,
                    "missing_phase_service",
                    "phase service is unavailable at dispatch time",
                )]);
            }
            Err(error) => {
                return SchedulerDispatchOutcome::failed(vec![dispatch_diagnostic(
                    task.task,
                    "phase_registry_error",
                    error.to_string(),
                )]);
            }
        }
    }
    SchedulerDispatchOutcome::complete()
}

fn phase_status_diagnostic(
    task: &BuildTask,
    status: PhaseStatus,
) -> Option<SchedulerDiagnosticRef> {
    match status {
        PhaseStatus::Complete | PhaseStatus::Cancelled => None,
        PhaseStatus::Recoverable => Some(dispatch_diagnostic(
            task,
            "phase_recoverable",
            "phase completed with recoverable diagnostics",
        )),
        PhaseStatus::Blocking => Some(dispatch_diagnostic(
            task,
            "phase_blocking",
            "phase reported a blocking outcome",
        )),
        PhaseStatus::Fatal => Some(dispatch_diagnostic(
            task,
            "phase_fatal",
            "phase reported a fatal outcome",
        )),
    }
}

fn dispatch_diagnostic(
    task: &BuildTask,
    code: impl Into<String>,
    message: impl Into<String>,
) -> SchedulerDiagnosticRef {
    SchedulerDiagnosticRef::new(task.id.as_str(), code, message)
}
