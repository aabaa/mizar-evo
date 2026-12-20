use super::*;
use crate::problem::{
    AtpAtom, AtpDeclaration, AtpDeclarationId, AtpDeclarationKind, AtpFingerprint, AtpFormula,
    AtpFormulaId, AtpFormulaTree, AtpProblem, AtpProblemParts, AtpProvenance, AtpProvenanceId,
    AtpSourceBinding, AtpSourceRef, AtpSymbolMapEntry, AtpSymbolSource, AtpTypeContext,
    EqualitySupport, LogicFragment, LogicProfile, NativePropertySupport, QuantifierPolicy,
    SoftTypeStrategy,
};
use mizar_vc::vc_ir::VcId;
use std::{collections::BTreeSet, os::unix::fs::PermissionsExt, sync::MutexGuard};

#[test]
fn runs_mock_backend_with_byte_exact_stdin_input() {
    let _guard = private_temp_guard();
    let dir = TestDir::new();
    let script = dir.executable(
        "stdin-echo",
        &format!(
            "#!/bin/sh\nif [ -e /proc/self/fd/0 ]; then {} /proc/self/fd/0 >&2; fi\n/bin/cat\n",
            readlink_command_for_test().unwrap_or("/bin/true")
        ),
        true,
    );
    let input_bytes = b"p; echo hacked\n(get-proof)\n(get-unsat-core)\n".to_vec();
    let result = run_backend(run_input(
        script,
        Vec::new(),
        BackendIoMode::Stdin,
        input_bytes.clone(),
        BackendResourceLimits::new(),
    ));

    assert_eq!(result.status(), BackendRunStatus::Unknown);
    assert_eq!(result.stdout().retained_bytes(), input_bytes.as_slice());
    assert!(result.child_reaped());
    assert!(!has_diag(&result, "stdin_spool_file_failed"));
    if readlink_command_for_test().is_some() && Path::new("/proc/self/fd/0").exists() {
        assert_private_problem_path_cleaned(&result);
    } else {
        assert!(result.stderr().retained_bytes().is_empty());
    }
}

#[test]
fn runs_mock_backend_with_private_file_input_and_cleans_it() {
    let _guard = private_temp_guard();
    let dir = TestDir::new();
    let script = dir.executable(
        "file-echo",
        "#!/bin/sh\nprintf '%s\\n' \"$1\" >&2\n/bin/cat \"$1\"\n",
        true,
    );
    let input_bytes = b"fof(ax,axiom,p).\n# not a shell command\n".to_vec();
    let result = run_backend(run_input(
        script,
        Vec::new(),
        BackendIoMode::PrivateProblemFile,
        input_bytes.clone(),
        BackendResourceLimits::new(),
    ));

    assert_eq!(result.status(), BackendRunStatus::Unknown);
    assert_eq!(result.stdout().retained_bytes(), input_bytes.as_slice());
    assert_private_problem_path_cleaned(&result);
}

#[test]
fn direct_arguments_are_not_shell_interpreted() {
    let _guard = private_temp_guard();
    let dir = TestDir::new();
    let script = dir.executable(
        "argv",
        "#!/bin/sh\nfor arg in \"$@\"; do printf '[%s]\\n' \"$arg\"; done\n/bin/cat >/dev/null\n",
        true,
    );
    let marker = dir.path().join("shell-injection-marker");
    let args = vec![
        "literal;semicolon".to_owned(),
        format!("; touch {}", marker.display()),
        "$(printf hacked)".to_owned(),
        "*.miz".to_owned(),
        "space value".to_owned(),
    ];
    let result = run_backend(run_input(
        script,
        args.clone(),
        BackendIoMode::Stdin,
        b"input".to_vec(),
        BackendResourceLimits::new(),
    ));
    let expected = args
        .iter()
        .map(|arg| format!("[{arg}]\n"))
        .collect::<String>();

    assert_eq!(result.status(), BackendRunStatus::Unknown);
    assert_eq!(
        String::from_utf8(result.stdout().retained_bytes().to_vec()).expect("utf8 argv"),
        expected
    );
    assert!(
        !marker.exists(),
        "shell metacharacter argument must not be interpreted"
    );
}

#[test]
fn command_fingerprint_excludes_local_paths_and_sorts_environment() {
    let dir_a = TestDir::new();
    let dir_b = TestDir::new();
    let script_a = dir_a.executable("backend", "#!/bin/sh\n/bin/cat\n", true);
    let script_b = dir_b.executable("backend", "#!/bin/sh\n/bin/cat\n", true);
    let env_a = BackendEnvironmentPolicy::new(vec![
        ("B".to_owned(), "2".to_owned()),
        ("A".to_owned(), "1".to_owned()),
    ])
    .expect("env a");
    let env_b = BackendEnvironmentPolicy::new(vec![
        ("A".to_owned(), "1".to_owned()),
        ("B".to_owned(), "2".to_owned()),
    ])
    .expect("env b");
    let command_a = BackendCommand::new(script_a, vec!["--mode".to_owned()])
        .expect("command a")
        .with_environment(env_a)
        .with_working_directory(BackendWorkingDirectoryPolicy::Directory(
            dir_a.path().join("work"),
        ));
    let command_b = BackendCommand::new(script_b, vec!["--mode".to_owned()])
        .expect("command b")
        .with_environment(env_b)
        .with_working_directory(BackendWorkingDirectoryPolicy::Directory(
            dir_b.path().join("other-work"),
        ));
    let input_a = run_input_from_command(
        command_a,
        BackendIoMode::Stdin,
        b"p".to_vec(),
        BackendResourceLimits::new(),
    );
    let input_b = run_input_from_command(
        command_b,
        BackendIoMode::Stdin,
        b"p".to_vec(),
        BackendResourceLimits::new(),
    );

    assert_eq!(command_fingerprint(&input_a), command_fingerprint(&input_b));
}

#[test]
fn command_fingerprint_records_reproducibility_configuration() {
    let dir = TestDir::new();
    let script = dir.executable("backend", "#!/bin/sh\n/bin/cat\n", true);
    let command = BackendCommand::new(script, vec!["--mode".to_owned()])
        .expect("command")
        .with_semantic_executable_id("stable-backend")
        .expect("semantic id");
    let base = run_input_from_command(
        command.clone(),
        BackendIoMode::Stdin,
        b"p".to_vec(),
        BackendResourceLimits::new(),
    );
    let seeded = run_input_from_command(
        command.clone(),
        BackendIoMode::Stdin,
        b"p".to_vec(),
        BackendResourceLimits::new(),
    )
    .with_random_seed(7);
    let timed = run_input_from_command(
        command.clone(),
        BackendIoMode::Stdin,
        b"p".to_vec(),
        BackendResourceLimits::new().with_wall_timeout(Duration::from_secs(9)),
    );
    let captured = run_input_from_command(
        command.clone(),
        BackendIoMode::Stdin,
        b"p".to_vec(),
        BackendResourceLimits::new().with_stdout_limit(3),
    );
    let limited = run_input_from_command(
        command,
        BackendIoMode::Stdin,
        b"p".to_vec(),
        BackendResourceLimits::new()
            .with_unsupported_platform_limit("memory", BackendLimitRequirement::BestEffort)
            .expect("limit"),
    );

    assert_ne!(command_fingerprint(&base), command_fingerprint(&seeded));
    assert_ne!(command_fingerprint(&base), command_fingerprint(&timed));
    assert_ne!(command_fingerprint(&base), command_fingerprint(&captured));
    assert_ne!(command_fingerprint(&base), command_fingerprint(&limited));
}

#[test]
fn version_probe_records_success_and_failure_without_running_proof_policy() {
    let _guard = private_temp_guard();
    let dir = TestDir::new();
    let version = dir.executable(
        "version",
        "#!/bin/sh\nprintf 'MockBackend 1.2'\nprintf 'warn' >&2\n",
        true,
    );
    let backend = dir.executable("backend", "#!/bin/sh\n/bin/cat\n", true);
    let profile_with_probe = profile().with_version_probe(
        BackendVersionProbe::new(version, Vec::new(), Duration::from_secs(1))
            .expect("version probe"),
    );
    let result = run_backend(BackendRunInput::new(
        BackendRunId::new("run-version").expect("run id"),
        encoded_problem(b"p".to_vec()),
        profile_with_probe,
        BackendCommand::new(backend, Vec::new()).expect("command"),
        BackendResourceLimits::new(),
        BackendIoMode::Stdin,
        BackendCancellationToken::new(),
    ));

    let version = result.version_record().expect("version record");
    assert_eq!(result.status(), BackendRunStatus::Unknown);
    assert!(version.success());
    assert_eq!(version.parsed_version(), Some("MockBackend 1.2"));
    assert_eq!(version.stderr().retained_bytes(), b"warn");

    let failing_probe = dir.executable("bad-version", "#!/bin/sh\nexit 9\n", true);
    let backend = dir.executable("backend2", "#!/bin/sh\n/bin/cat\n", true);
    let profile_with_probe = profile().with_version_probe(
        BackendVersionProbe::new(failing_probe, Vec::new(), Duration::from_secs(1))
            .expect("version probe"),
    );
    let result = run_backend(BackendRunInput::new(
        BackendRunId::new("run-version-fail").expect("run id"),
        encoded_problem(b"p".to_vec()),
        profile_with_probe,
        BackendCommand::new(backend, Vec::new()).expect("command"),
        BackendResourceLimits::new(),
        BackendIoMode::Stdin,
        BackendCancellationToken::new(),
    ));
    assert_eq!(result.status(), BackendRunStatus::Error);
    assert_eq!(result.termination(), BackendTermination::NotStarted);
    assert!(has_diag(&result, "version_probe_failed"));
}

#[test]
fn run_metadata_projection_records_reproducibility_inputs_and_observations() {
    let _guard = private_temp_guard();
    let dir = TestDir::new();
    let backend = dir.executable(
        "metadata-backend",
        "#!/bin/sh\nprintf 'stdout-payload'\nprintf 'stderr-payload' >&2\n",
        true,
    );
    let version = dir.executable(
        "metadata-version",
        "#!/bin/sh\nprintf 'MockBackend 9.0'\nprintf 'version-warn' >&2\n",
        true,
    );
    let environment = BackendEnvironmentPolicy::new(vec![
        ("B".to_owned(), "2".to_owned()),
        ("A".to_owned(), "1".to_owned()),
    ])
    .expect("environment");
    let command = BackendCommand::new(backend, vec!["--mode=proof".to_owned()])
        .expect("command")
        .with_semantic_executable_id("stable-backend")
        .expect("semantic id")
        .with_environment(environment)
        .with_working_directory(BackendWorkingDirectoryPolicy::Directory(
            dir.path().to_path_buf(),
        ));
    let profile = profile().with_version_probe(
        BackendVersionProbe::new(version, Vec::new(), Duration::from_secs(1))
            .expect("version probe"),
    );
    let limits = BackendResourceLimits::new()
        .with_wall_timeout(Duration::from_secs(2))
        .with_kill_grace(Duration::from_millis(33))
        .with_stdout_limit(64)
        .with_stderr_limit(64)
        .with_unsupported_platform_limit("memory", BackendLimitRequirement::BestEffort)
        .expect("limit");
    let result = run_backend(
        BackendRunInput::new(
            BackendRunId::new("run-metadata").expect("run id"),
            encoded_problem(b"p".to_vec()),
            profile,
            command,
            limits,
            BackendIoMode::Stdin,
            BackendCancellationToken::new(),
        )
        .with_random_seed(42),
    );

    let metadata = result.metadata();

    assert_eq!(metadata.run_id().as_str(), "run-metadata");
    assert_eq!(metadata.problem_id(), result.encoded_problem().problem_id());
    assert_eq!(metadata.backend_kind().as_str(), "mock-backend");
    assert_eq!(metadata.profile_id().as_str(), "mock-profile");
    assert_eq!(metadata.concrete_format(), ConcreteFormat::Tptp);
    assert_eq!(
        metadata.encoded_input_hash(),
        result.encoded_problem().input_hash()
    );
    assert_eq!(
        metadata.encoded_metadata_hash(),
        result.encoded_problem().metadata_hash()
    );
    assert_eq!(metadata.command_fingerprint(), result.command_fingerprint());
    assert_eq!(metadata.semantic_executable_id(), "stable-backend");
    assert_eq!(metadata.args(), &["--mode=proof".to_owned()]);
    assert_eq!(
        metadata.environment(),
        &[
            ("A".to_owned(), "1".to_owned()),
            ("B".to_owned(), "2".to_owned())
        ]
    );
    assert_eq!(
        metadata.working_directory_policy_kind(),
        "explicit-directory"
    );
    assert_eq!(metadata.io_mode(), BackendIoMode::Stdin);
    assert_eq!(metadata.random_seed(), Some(42));
    assert_eq!(
        metadata.resource_limits().wall_timeout(),
        Duration::from_secs(2)
    );
    assert_eq!(
        metadata.resource_limits().kill_grace(),
        Duration::from_millis(33)
    );
    assert_eq!(metadata.resource_limits().stdout_bytes(), 64);
    assert_eq!(metadata.resource_limits().stderr_bytes(), 64);
    assert_eq!(
        metadata.resource_limits().platform_limits(),
        &[("memory".to_owned(), BackendLimitRequirement::BestEffort)]
    );
    let version = metadata.version_record().expect("version record");
    let result_version = result.version_record().expect("result version record");
    assert!(version.success());
    assert_eq!(version.parsed_version(), Some("MockBackend 9.0"));
    assert_eq!(version.stdout().retained_bytes(), b"MockBackend 9.0");
    assert_eq!(
        version.stdout().total_bytes(),
        b"MockBackend 9.0".len() as u64
    );
    assert_eq!(version.stdout().hash(), result_version.stdout().hash());
    assert!(!version.stdout().truncated());
    assert!(!version.stdout().incomplete());
    assert_eq!(version.stderr().retained_bytes(), b"version-warn");
    assert_eq!(version.stderr().total_bytes(), b"version-warn".len() as u64);
    assert_eq!(version.stderr().hash(), result_version.stderr().hash());
    assert!(!version.stderr().truncated());
    assert!(!version.stderr().incomplete());
    assert!(
        version
            .exit_status()
            .expect("version exit status")
            .success()
    );
    assert!(version.diagnostics().is_empty());
    assert_eq!(metadata.status(), BackendRunStatus::Unknown);
    assert_eq!(metadata.observed_result(), None);
    assert_eq!(metadata.termination(), BackendTermination::Exited);
    assert!(metadata.exit_status().expect("exit status").success());
    assert!(metadata.child_reaped());
    assert_eq!(metadata.elapsed(), result.elapsed());
    assert_eq!(metadata.stdout().retained_bytes(), b"stdout-payload");
    assert_eq!(metadata.stderr().retained_bytes(), b"stderr-payload");
    assert_eq!(metadata.stdout().hash(), result.stdout().hash());
    assert_eq!(metadata.stderr().hash(), result.stderr().hash());
    assert_eq!(
        metadata.stdout().total_bytes(),
        b"stdout-payload".len() as u64
    );
    assert_eq!(
        metadata.stderr().total_bytes(),
        b"stderr-payload".len() as u64
    );
    assert!(!metadata.stdout().truncated());
    assert!(!metadata.stdout().incomplete());
    assert!(!metadata.stderr().truncated());
    assert!(!metadata.stderr().incomplete());
    assert_eq!(metadata, result.metadata());
    assert!(
        metadata
            .diagnostics()
            .iter()
            .any(|diagnostic| diagnostic.key() == "unsupported_resource_limit")
    );
}

#[test]
fn runtime_observations_do_not_change_command_identity() {
    let _guard = private_temp_guard();
    let dir = TestDir::new();
    let backend_a = dir.executable("runtime-a", "#!/bin/sh\nprintf 'first'\n", true);
    let backend_b = dir.executable("runtime-b", "#!/bin/sh\nprintf 'second'\n", true);
    let command_a = BackendCommand::new(backend_a, Vec::new())
        .expect("command")
        .with_semantic_executable_id("stable-runtime-backend")
        .expect("semantic id");
    let command_b = BackendCommand::new(backend_b, Vec::new())
        .expect("command")
        .with_semantic_executable_id("stable-runtime-backend")
        .expect("semantic id");

    let result_a = run_backend(run_input_from_command(
        command_a,
        BackendIoMode::Stdin,
        b"p".to_vec(),
        BackendResourceLimits::new(),
    ));
    let result_b = run_backend(run_input_from_command(
        command_b,
        BackendIoMode::Stdin,
        b"p".to_vec(),
        BackendResourceLimits::new(),
    ));
    let metadata_a = result_a.metadata();
    let metadata_b = result_b.metadata();

    assert_eq!(
        metadata_a.command_fingerprint(),
        metadata_b.command_fingerprint()
    );
    assert_ne!(metadata_a.stdout().hash(), metadata_b.stdout().hash());
    assert_eq!(
        metadata_a.semantic_executable_id(),
        "stable-runtime-backend"
    );
    assert_eq!(
        metadata_b.semantic_executable_id(),
        "stable-runtime-backend"
    );
}

#[test]
fn timeout_cancellation_crash_missing_and_permission_fail_closed() {
    let _guard = private_temp_guard();
    let dir = TestDir::new();
    let sleep = dir.executable("sleep", "#!/bin/sh\n/bin/sleep 5\n", true);
    let limits = BackendResourceLimits::new()
        .with_wall_timeout(Duration::from_millis(300))
        .with_kill_grace(Duration::from_millis(100));
    let result = run_backend(run_input(
        sleep,
        Vec::new(),
        BackendIoMode::Stdin,
        b"p".to_vec(),
        limits,
    ));
    assert_eq!(result.status(), BackendRunStatus::Timeout);
    assert_eq!(result.termination(), BackendTermination::Timeout);
    assert!(result.child_reaped());

    let sleep = dir.executable("sleep-cancel", "#!/bin/sh\n/bin/sleep 5\n", true);
    let token = BackendCancellationToken::new();
    let canceller = token.clone();
    let handle = thread::spawn(move || {
        thread::sleep(Duration::from_millis(100));
        canceller.cancel();
    });
    let result = run_backend(BackendRunInput::new(
        BackendRunId::new("run-cancel").expect("run id"),
        encoded_problem(b"p".to_vec()),
        profile(),
        BackendCommand::new(sleep, Vec::new()).expect("command"),
        BackendResourceLimits::new()
            .with_wall_timeout(Duration::from_secs(5))
            .with_kill_grace(Duration::from_millis(100)),
        BackendIoMode::Stdin,
        token,
    ));
    handle.join().expect("canceller joins");
    assert_eq!(result.status(), BackendRunStatus::Cancelled);
    assert_eq!(result.termination(), BackendTermination::Cancelled);
    assert!(result.child_reaped());

    let crash = dir.executable("crash", "#!/bin/sh\nexit 42\n", true);
    let result = run_backend(run_input(
        crash,
        Vec::new(),
        BackendIoMode::Stdin,
        b"p".to_vec(),
        BackendResourceLimits::new(),
    ));
    assert_eq!(result.status(), BackendRunStatus::Error);
    assert!(result.child_reaped());
    assert!(has_diag(&result, "process_crash"));

    let missing = dir.path().join("missing-backend");
    let result = run_backend(run_input(
        missing,
        Vec::new(),
        BackendIoMode::Stdin,
        b"p".to_vec(),
        BackendResourceLimits::new(),
    ));
    assert_eq!(result.status(), BackendRunStatus::Error);
    assert_eq!(result.termination(), BackendTermination::SpawnFailure);
    assert!(has_diag(&result, "spawn_failed"));

    let denied = dir.executable("not-executable", "#!/bin/sh\n/bin/cat\n", false);
    let result = run_backend(run_input(
        denied,
        Vec::new(),
        BackendIoMode::Stdin,
        b"p".to_vec(),
        BackendResourceLimits::new(),
    ));
    assert_eq!(result.status(), BackendRunStatus::Error);
    assert_eq!(result.termination(), BackendTermination::SpawnFailure);
    assert!(has_diag(&result, "spawn_failed"));
}

#[test]
fn private_problem_file_is_cleaned_after_timeout_cancellation_crash_and_spawn_failure() {
    // A failed spawn cannot echo the spool path. Give this case its own temp root.
    const TEMP_ROOT: &str = "MIZAR_ATP_PRIVATE_FILE_TEMP_ROOT";
    if let Some(root) = std::env::var_os(TEMP_ROOT) {
        assert_eq!(std::env::temp_dir(), PathBuf::from(root));
    } else {
        let root = TestDir::new();
        let output = Command::new(std::env::current_exe().unwrap())
            .args([thread::current().name().unwrap(), "--exact", "--nocapture"])
            .env(TEMP_ROOT, root.path())
            .env("TMPDIR", root.path())
            .output()
            .expect("isolated private-file cleanup test");
        assert!(
            output.status.success() && String::from_utf8_lossy(&output.stdout).contains("1 passed"),
            "isolated cleanup test failed: {output:?}"
        );
        assert!(
            fs::read_dir(root.path()).unwrap().next().is_none(),
            "private backend files left behind"
        );
        return;
    }

    let dir = TestDir::new();
    let print_path_then_loop = "#!/bin/sh\nprintf '%s\\n' \"$1\" >&2\nwhile :; do :; done\n";

    let timeout_script = dir.executable("file-timeout", print_path_then_loop, true);
    let timed_out = run_backend(run_input(
        timeout_script,
        Vec::new(),
        BackendIoMode::PrivateProblemFile,
        b"p".to_vec(),
        // The script must print its problem path before the wall timeout
        // fires, so leave headroom for process startup under a loaded test run.
        BackendResourceLimits::new()
            .with_wall_timeout(Duration::from_millis(300))
            .with_kill_grace(Duration::from_millis(100)),
    ));
    assert_eq!(timed_out.status(), BackendRunStatus::Timeout);
    assert_private_problem_path_cleaned(&timed_out);

    let cancel_script = dir.executable("file-cancel", print_path_then_loop, true);
    let token = BackendCancellationToken::new();
    let canceller = token.clone();
    let handle = thread::spawn(move || {
        thread::sleep(Duration::from_millis(100));
        canceller.cancel();
    });
    let cancelled = run_backend(BackendRunInput::new(
        BackendRunId::new("run-file-cancel").expect("run id"),
        encoded_problem(b"p".to_vec()),
        profile(),
        BackendCommand::new(cancel_script, Vec::new()).expect("command"),
        BackendResourceLimits::new()
            .with_wall_timeout(Duration::from_secs(5))
            .with_kill_grace(Duration::from_millis(100)),
        BackendIoMode::PrivateProblemFile,
        token,
    ));
    handle.join().expect("canceller joins");
    assert_eq!(cancelled.status(), BackendRunStatus::Cancelled);
    assert_private_problem_path_cleaned(&cancelled);

    let crash_script = dir.executable(
        "file-crash",
        "#!/bin/sh\nprintf '%s\\n' \"$1\" >&2\nexit 42\n",
        true,
    );
    let crashed = run_backend(run_input(
        crash_script,
        Vec::new(),
        BackendIoMode::PrivateProblemFile,
        b"p".to_vec(),
        BackendResourceLimits::new(),
    ));
    assert_eq!(crashed.status(), BackendRunStatus::Error);
    assert_private_problem_path_cleaned(&crashed);

    let missing = dir.path().join("missing-file-backend");
    let missing_result = run_backend(run_input(
        missing,
        Vec::new(),
        BackendIoMode::PrivateProblemFile,
        b"p".to_vec(),
        BackendResourceLimits::new(),
    ));
    assert_eq!(missing_result.status(), BackendRunStatus::Error);
    assert_eq!(
        missing_result.termination(),
        BackendTermination::SpawnFailure
    );
}

#[test]
fn stdout_and_stderr_are_drained_after_retained_limit_and_hash_complete_streams() {
    let _guard = private_temp_guard();
    let dir = TestDir::new();
    let script = dir.executable(
        "big-output",
        "#!/bin/sh\nprintf 'abcdefghijklmnopqrstuvwxyz'\nprintf 'stderr-output' >&2\n",
        true,
    );
    let limited = run_backend(run_input(
        script.clone(),
        Vec::new(),
        BackendIoMode::Stdin,
        b"p".to_vec(),
        BackendResourceLimits::new()
            .with_stdout_limit(5)
            .with_stderr_limit(6),
    ));
    let full = run_backend(run_input(
        script,
        Vec::new(),
        BackendIoMode::Stdin,
        b"p".to_vec(),
        BackendResourceLimits::new()
            .with_stdout_limit(64)
            .with_stderr_limit(64),
    ));

    assert_eq!(limited.stdout().retained_bytes(), b"abcde");
    assert_eq!(limited.stdout().total_bytes(), 26);
    assert!(limited.stdout().truncated());
    assert_eq!(limited.stdout().hash(), full.stdout().hash());
    assert_eq!(limited.stderr().retained_bytes(), b"stderr");
    assert_eq!(limited.stderr().total_bytes(), 13);
    assert!(limited.stderr().truncated());
    assert_eq!(limited.stderr().hash(), full.stderr().hash());
}

thread_local! {
    static PIPE_STAGES: std::cell::RefCell<Option<Vec<(&'static str, Instant)>>> = const { std::cell::RefCell::new(None) };
}

pub(super) fn record_pipe_stage(stage: &'static str) {
    PIPE_STAGES.with_borrow_mut(|stages| {
        if let Some(stages) = stages {
            stages.push((stage, Instant::now()));
        }
    });
}

#[test]
fn descendant_held_output_pipe_returns_bounded_incomplete_and_never_proves() {
    let _guard = private_temp_guard();
    let dir = TestDir::new();
    let script = dir.executable(
        "held-output",
        "#!/bin/sh\ntrap '' HUP\n/bin/sleep 1 &\nprintf 'done'\n/bin/cat >/dev/null\nexit 0\n",
        true,
    );
    PIPE_STAGES.set(Some(Vec::with_capacity(7)));
    let start = Instant::now();
    let result = run_backend(run_input(
        script,
        Vec::new(),
        BackendIoMode::Stdin,
        b"p".to_vec(),
        BackendResourceLimits::new().with_kill_grace(Duration::from_millis(20)),
    ));

    let finished = Instant::now();
    let elapsed = finished - start;
    // Keep formatting and output outside the original 500 ms interval.
    let mut previous = start;
    for (stage, end) in PIPE_STAGES.take().unwrap() {
        eprintln!("{stage}={:?}", end - previous);
        previous = end;
    }
    eprintln!("finish={:?} total={elapsed:?}", finished - previous);
    assert!(
        elapsed < Duration::from_millis(500),
        "capture join should be bounded when descendants keep a pipe open"
    );
    assert_eq!(result.status(), BackendRunStatus::Unknown, "{result:?}");
    assert!(result.child_reaped());
    assert_eq!(result.exit_status().unwrap().code(), Some(0));
    assert!(result.candidate_evidence().is_none());
    assert!(result.stdout().incomplete());
    assert!(has_diag(&result, "capture_reader_incomplete"));
    assert!(has_diag(&result, "stdout_incomplete"));

    let classified = classify_backend_observation(
        result.clone(),
        BackendObservation::new(BackendObservedResult::Unsat)
            .with_candidate_evidence(candidate(result.encoded_problem()))
            .without_complete_output_requirement(),
    );
    assert_eq!(classified.status(), BackendRunStatus::Error);
    assert!(has_diag(&classified, "proved_rejected_incomplete_output"));
}

#[test]
fn descendant_held_stdin_file_descriptor_does_not_block_runner() {
    let _guard = private_temp_guard();
    let dir = TestDir::new();
    let script = dir.executable(
        "held-stdin",
        "#!/bin/sh\nexec 3<&0\n/bin/sleep 1 <&3 &\nexit 0\n",
        true,
    );
    let start = Instant::now();
    let result = run_backend(run_input(
        script,
        Vec::new(),
        BackendIoMode::Stdin,
        vec![b'x'; 2 * 1024 * 1024],
        BackendResourceLimits::new().with_kill_grace(Duration::from_millis(20)),
    ));

    assert!(
        start.elapsed() < Duration::from_millis(500),
        "stdin mode should not depend on a blocking writer thread"
    );
    assert_eq!(result.status(), BackendRunStatus::Unknown);
    assert!(result.child_reaped());
    assert!(!has_diag(&result, "stdin_spool_file_failed"));
}

#[test]
fn unsupported_required_resource_limit_is_error_before_spawn() {
    let _guard = private_temp_guard();
    let dir = TestDir::new();
    let script = dir.executable("backend", "#!/bin/sh\n/bin/cat\n", true);
    let limits = BackendResourceLimits::new()
        .with_unsupported_platform_limit("memory", BackendLimitRequirement::Required)
        .expect("limit");
    let result = run_backend(run_input(
        script,
        Vec::new(),
        BackendIoMode::Stdin,
        b"p".to_vec(),
        limits,
    ));

    assert_eq!(result.status(), BackendRunStatus::Error);
    assert_eq!(result.termination(), BackendTermination::NotStarted);
    assert!(has_diag(&result, "required_resource_limit_unsupported"));
}

#[test]
fn mock_proved_requires_unsat_and_matching_formula_substitution_candidate() {
    let _guard = private_temp_guard();
    let result = successful_result();
    let candidate = candidate(result.encoded_problem());
    let classified = classify_backend_observation(
        result,
        BackendObservation::new(BackendObservedResult::Unsat).with_candidate_evidence(candidate),
    );

    assert_eq!(classified.status(), BackendRunStatus::Proved);
    assert_eq!(
        classified.observed_result(),
        Some(BackendObservedResult::Unsat)
    );
    assert!(classified.candidate_evidence().is_some());

    let ref_candidate = BackendCandidateEvidence::new(
        "candidate-ref",
        BackendCandidatePayload::FormulaSubstitutionRef("artifact://candidate".to_owned()),
        classified.encoded_problem().target_binding().clone(),
        classified.encoded_problem().input_hash(),
        classified.encoded_problem().provenance_hash(),
        classified.encoded_problem().formula_labels().to_vec(),
        classified.encoded_problem().symbol_bindings().to_vec(),
    )
    .expect("ref candidate");
    let classified = classify_backend_observation(
        successful_result(),
        BackendObservation::new(BackendObservedResult::Unsat)
            .with_candidate_evidence(ref_candidate),
    );
    assert_eq!(classified.status(), BackendRunStatus::Proved);
}

#[test]
fn proved_rejects_missing_or_prohibited_payload_and_metadata_mismatches() {
    let _guard = private_temp_guard();
    let result = successful_result();
    let no_candidate = classify_backend_observation(
        result.clone(),
        BackendObservation::new(BackendObservedResult::Unsat),
    );
    assert_eq!(no_candidate.status(), BackendRunStatus::Unknown);
    assert!(has_diag(&no_candidate, "proved_rejected_missing_candidate"));

    for (name, payload) in [
        (
            "backend-proof-method",
            BackendCandidatePayload::BackendProofMethod(vec![1]),
        ),
        ("backend-log", BackendCandidatePayload::BackendLog(vec![1])),
        ("unsat-core", BackendCandidatePayload::UnsatCore(vec![1])),
        (
            "smt-proof-object",
            BackendCandidatePayload::SmtProofObject(vec![1]),
        ),
        ("tstp-trace", BackendCandidatePayload::TstpTrace(vec![1])),
        (
            "resolution-trace",
            BackendCandidatePayload::ResolutionTrace(vec![1]),
        ),
        ("used-axioms", BackendCandidatePayload::UsedAxioms(vec![1])),
    ] {
        let prohibited = BackendCandidateEvidence::new(
            name,
            payload,
            result.encoded_problem().target_binding().clone(),
            result.encoded_problem().input_hash(),
            result.encoded_problem().provenance_hash(),
            result.encoded_problem().formula_labels().to_vec(),
            result.encoded_problem().symbol_bindings().to_vec(),
        )
        .expect("prohibited candidate");
        let classified = classify_backend_observation(
            result.clone(),
            BackendObservation::new(BackendObservedResult::Unsat)
                .with_candidate_evidence(prohibited),
        );
        assert_eq!(classified.status(), BackendRunStatus::Unknown, "{name}");
        assert!(
            has_diag(&classified, "unsupported_candidate_payload"),
            "{name}"
        );
    }

    for (candidate, key) in [
        (
            candidate_with_target_mismatch(result.encoded_problem()),
            "candidate_target_mismatch",
        ),
        (
            candidate_with_input_mismatch(result.encoded_problem()),
            "candidate_input_hash_mismatch",
        ),
        (
            candidate_with_provenance_mismatch(result.encoded_problem()),
            "candidate_provenance_mismatch",
        ),
        (
            candidate_with_label_mismatch(result.encoded_problem()),
            "candidate_label_mismatch",
        ),
        (
            candidate_with_symbol_mismatch(result.encoded_problem()),
            "candidate_symbol_mismatch",
        ),
    ] {
        let classified = classify_backend_observation(
            result.clone(),
            BackendObservation::new(BackendObservedResult::Unsat)
                .with_candidate_evidence(candidate),
        );
        assert_eq!(classified.status(), BackendRunStatus::Unknown, "{key}");
        assert!(has_diag(&classified, key), "{key}");
    }
}

#[test]
fn proved_rejects_otherwise_matching_evidence_after_bad_process_status_or_truncation() {
    let _guard = private_temp_guard();
    let dir = TestDir::new();
    let sleep = dir.executable("sleep-proof", "#!/bin/sh\n/bin/sleep 5\n", true);
    let timed_out = run_backend(run_input(
        sleep,
        Vec::new(),
        BackendIoMode::Stdin,
        b"p".to_vec(),
        BackendResourceLimits::new()
            .with_wall_timeout(Duration::from_millis(20))
            .with_kill_grace(Duration::from_millis(20)),
    ));
    let classified = classify_backend_observation(
        timed_out.clone(),
        BackendObservation::new(BackendObservedResult::Unsat)
            .with_candidate_evidence(candidate(timed_out.encoded_problem())),
    );
    assert_eq!(classified.status(), BackendRunStatus::Timeout);
    assert!(has_diag(&classified, "proved_rejected_process_status"));

    let sleep = dir.executable("cancel-proof", "#!/bin/sh\n/bin/sleep 5\n", true);
    let token = BackendCancellationToken::new();
    let canceller = token.clone();
    let handle = thread::spawn(move || {
        thread::sleep(Duration::from_millis(20));
        canceller.cancel();
    });
    let cancelled = run_backend(BackendRunInput::new(
        BackendRunId::new("run-cancel-proof").expect("run id"),
        encoded_problem(b"p".to_vec()),
        profile(),
        BackendCommand::new(sleep, Vec::new()).expect("command"),
        BackendResourceLimits::new()
            .with_wall_timeout(Duration::from_secs(5))
            .with_kill_grace(Duration::from_millis(20)),
        BackendIoMode::Stdin,
        token,
    ));
    handle.join().expect("canceller joins");
    let classified = classify_with_matching_unsat_candidate(cancelled.clone());
    assert_eq!(classified.status(), BackendRunStatus::Cancelled);
    assert!(has_diag(&classified, "proved_rejected_process_status"));

    let crash = dir.executable("crash-proof", "#!/bin/sh\nexit 42\n", true);
    let crashed = run_backend(run_input(
        crash,
        Vec::new(),
        BackendIoMode::Stdin,
        b"p".to_vec(),
        BackendResourceLimits::new(),
    ));
    let classified = classify_with_matching_unsat_candidate(crashed.clone());
    assert_eq!(classified.status(), BackendRunStatus::Error);
    assert!(has_diag(&classified, "proved_rejected_process_status"));

    let missing = dir.path().join("missing-proof-backend");
    let missing_result = run_backend(run_input(
        missing,
        Vec::new(),
        BackendIoMode::Stdin,
        b"p".to_vec(),
        BackendResourceLimits::new(),
    ));
    let classified = classify_with_matching_unsat_candidate(missing_result.clone());
    assert_eq!(classified.status(), BackendRunStatus::Error);
    assert!(has_diag(&classified, "proved_rejected_process_status"));

    let denied = dir.executable("denied-proof", "#!/bin/sh\n/bin/cat\n", false);
    let denied_result = run_backend(run_input(
        denied,
        Vec::new(),
        BackendIoMode::Stdin,
        b"p".to_vec(),
        BackendResourceLimits::new(),
    ));
    let classified = classify_with_matching_unsat_candidate(denied_result.clone());
    assert_eq!(classified.status(), BackendRunStatus::Error);
    assert!(has_diag(&classified, "proved_rejected_process_status"));

    let unsupported_required = run_backend(run_input(
        dir.executable("unsupported-proof", "#!/bin/sh\n/bin/cat\n", true),
        Vec::new(),
        BackendIoMode::Stdin,
        b"p".to_vec(),
        BackendResourceLimits::new()
            .with_unsupported_platform_limit("memory", BackendLimitRequirement::Required)
            .expect("limit"),
    ));
    let classified = classify_with_matching_unsat_candidate(unsupported_required.clone());
    assert_eq!(classified.status(), BackendRunStatus::Error);
    assert!(has_diag(&classified, "proved_rejected_process_status"));

    let script = dir.executable("truncated-proof", "#!/bin/sh\nprintf 'abcdef'\n", true);
    let truncated = run_backend(run_input(
        script,
        Vec::new(),
        BackendIoMode::Stdin,
        b"p".to_vec(),
        BackendResourceLimits::new().with_stdout_limit(1),
    ));
    assert!(truncated.stdout().truncated());
    let classified = classify_backend_observation(
        truncated.clone(),
        BackendObservation::new(BackendObservedResult::Unsat)
            .with_candidate_evidence(candidate(truncated.encoded_problem())),
    );
    assert_eq!(classified.status(), BackendRunStatus::Error);
    assert!(has_diag(&classified, "proved_rejected_incomplete_output"));
}

#[test]
fn counterexample_unknown_cancelled_and_error_never_accept_proof_status() {
    let _guard = private_temp_guard();
    let result = successful_result();
    let counterexample = BackendCounterexample::new(b"model".to_vec(), true).expect("model");
    let classified = classify_backend_observation(
        result.clone(),
        BackendObservation::new(BackendObservedResult::Sat).with_counterexample(counterexample),
    );
    assert_eq!(classified.status(), BackendRunStatus::Counterexample);
    assert!(classified.candidate_evidence().is_none());

    let classified = classify_backend_observation(
        result.clone(),
        BackendObservation::new(BackendObservedResult::Unknown),
    );
    assert_eq!(classified.status(), BackendRunStatus::Unknown);

    let classified = classify_backend_observation(
        result,
        BackendObservation::new(BackendObservedResult::Malformed),
    );
    assert_eq!(classified.status(), BackendRunStatus::Error);
}

#[test]
fn constructor_validation_rejects_empty_and_duplicate_trusted_surface_inputs() {
    assert_eq!(
        BackendRunId::new("").unwrap_err(),
        BackendConfigError::EmptyField { field: "run_id" }
    );
    assert_eq!(
        BackendEnvironmentPolicy::new(vec![
            ("A".to_owned(), "1".to_owned()),
            ("A".to_owned(), "2".to_owned()),
        ])
        .unwrap_err(),
        BackendConfigError::DuplicateEnvironmentKey {
            key: "A".to_owned()
        }
    );
    assert!(matches!(
        BackendCandidateEvidence::new(
            "empty",
            BackendCandidatePayload::FormulaSubstitutionBytes(Vec::new()),
            target_binding("empty"),
            hash_with_seed(1),
            hash_with_seed(2),
            Vec::new(),
            Vec::new(),
        ),
        Err(BackendConfigError::EmptyField {
            field: "candidate_payload"
        })
    ));
}

fn successful_result() -> BackendRunResult {
    let dir = TestDir::new();
    let script = dir.executable("ok", "#!/bin/sh\n/bin/cat\n", true);
    let result = run_backend(run_input(
        script,
        Vec::new(),
        BackendIoMode::Stdin,
        b"p".to_vec(),
        BackendResourceLimits::new(),
    ));
    assert_eq!(result.status(), BackendRunStatus::Unknown);
    result
}

fn run_input(
    executable: PathBuf,
    args: Vec<String>,
    io_mode: BackendIoMode,
    input_text: Vec<u8>,
    resource_limits: BackendResourceLimits,
) -> BackendRunInput {
    run_input_from_command(
        BackendCommand::new(executable, args).expect("command"),
        io_mode,
        input_text,
        resource_limits,
    )
}

fn run_input_from_command(
    command: BackendCommand,
    io_mode: BackendIoMode,
    input_text: Vec<u8>,
    resource_limits: BackendResourceLimits,
) -> BackendRunInput {
    BackendRunInput::new(
        BackendRunId::new("run").expect("run id"),
        encoded_problem(input_text),
        profile(),
        command,
        resource_limits,
        io_mode,
        BackendCancellationToken::new(),
    )
}

fn profile() -> BackendProfile {
    BackendProfile::new(
        BackendProfileId::new("mock-profile").expect("profile id"),
        BackendKind::new("mock-backend").expect("backend kind"),
        ConcreteFormat::Tptp,
    )
}

fn encoded_problem(input_text: Vec<u8>) -> EncodedBackendProblem {
    let problem = minimal_problem();
    EncodedBackendProblem::new(EncodedBackendProblemParts {
        problem_id: problem.problem_id(),
        target_binding: problem.target_binding().clone(),
        expected_result: problem.expected_result(),
        concrete_format: ConcreteFormat::Tptp,
        logic_profile_name: problem.logic_profile().name().as_str().to_owned(),
        logic_fragment: "Fof".to_owned(),
        input_text,
        formula_labels: vec!["ax_1".to_owned(), "conj_1".to_owned()],
        symbol_bindings: vec!["P".to_owned()],
        provenance_hash: hash_with_seed(9),
    })
    .expect("encoded problem")
}

fn minimal_problem() -> AtpProblem {
    AtpProblem::try_new(AtpProblemParts {
        vc_id: VcId::new(7),
        target_binding: target_binding("vc:7"),
        logic_profile: LogicProfile::try_new(
            "fof-fixture",
            LogicFragment::Fof,
            EqualitySupport::Unsupported,
            QuantifierPolicy::PropositionalOnly,
            SoftTypeStrategy::BackendSorts,
            NativePropertySupport::Unsupported,
            BTreeSet::from([ConcreteFormat::Tptp]),
        )
        .expect("logic profile"),
        expected_result: ExpectedBackendResult::Unsat,
        declarations: vec![AtpDeclaration::new(
            AtpDeclarationId::new(1),
            AtpDeclarationKind::Predicate,
            "P",
            0,
            AtpProvenanceId::new(1),
        )],
        axioms: vec![AtpFormula::new(
            AtpFormulaId::new(1),
            AtpFormulaTree::Atom(AtpAtom::new("P", Vec::new())),
            AtpProvenanceId::new(2),
        )],
        conjecture: AtpFormula::new(
            AtpFormulaId::new(2),
            AtpFormulaTree::Atom(AtpAtom::new("P", Vec::new())),
            AtpProvenanceId::new(3),
        ),
        type_context: AtpTypeContext::new(Vec::new()),
        properties: Vec::new(),
        symbol_map: vec![AtpSymbolMapEntry::new(
            "P",
            AtpSymbolSource::MizarSymbol(AtpSourceBinding::new("pred:P")),
        )],
        provenance: vec![
            AtpProvenance::new(
                AtpProvenanceId::new(1),
                AtpSourceRef::LocalHypothesis(AtpSourceBinding::new("decl:P")),
                "decl",
            ),
            AtpProvenance::new(
                AtpProvenanceId::new(2),
                AtpSourceRef::CitedPremise(AtpSourceBinding::new("premise:1")),
                "premise",
            ),
            AtpProvenance::new(
                AtpProvenanceId::new(3),
                AtpSourceRef::GeneratedVcFact(AtpSourceBinding::new("goal:1")),
                "goal",
            ),
        ],
        diagnostics: Vec::new(),
    })
    .expect("minimal problem")
}

fn candidate(problem: &EncodedBackendProblem) -> BackendCandidateEvidence {
    BackendCandidateEvidence::new(
        "candidate",
        BackendCandidatePayload::FormulaSubstitutionBytes(b"formula-substitution".to_vec()),
        problem.target_binding().clone(),
        problem.input_hash(),
        problem.provenance_hash(),
        problem.formula_labels().to_vec(),
        problem.symbol_bindings().to_vec(),
    )
    .expect("candidate")
}

fn candidate_with_target_mismatch(problem: &EncodedBackendProblem) -> BackendCandidateEvidence {
    BackendCandidateEvidence::new(
        "target-mismatch",
        BackendCandidatePayload::FormulaSubstitutionBytes(vec![1]),
        target_binding("other-vc"),
        problem.input_hash(),
        problem.provenance_hash(),
        problem.formula_labels().to_vec(),
        problem.symbol_bindings().to_vec(),
    )
    .expect("candidate")
}

fn candidate_with_input_mismatch(problem: &EncodedBackendProblem) -> BackendCandidateEvidence {
    BackendCandidateEvidence::new(
        "input-mismatch",
        BackendCandidatePayload::FormulaSubstitutionBytes(vec![1]),
        problem.target_binding().clone(),
        hash_with_seed(44),
        problem.provenance_hash(),
        problem.formula_labels().to_vec(),
        problem.symbol_bindings().to_vec(),
    )
    .expect("candidate")
}

fn candidate_with_provenance_mismatch(problem: &EncodedBackendProblem) -> BackendCandidateEvidence {
    BackendCandidateEvidence::new(
        "provenance-mismatch",
        BackendCandidatePayload::FormulaSubstitutionBytes(vec![1]),
        problem.target_binding().clone(),
        problem.input_hash(),
        hash_with_seed(45),
        problem.formula_labels().to_vec(),
        problem.symbol_bindings().to_vec(),
    )
    .expect("candidate")
}

fn candidate_with_label_mismatch(problem: &EncodedBackendProblem) -> BackendCandidateEvidence {
    BackendCandidateEvidence::new(
        "label-mismatch",
        BackendCandidatePayload::FormulaSubstitutionBytes(vec![1]),
        problem.target_binding().clone(),
        problem.input_hash(),
        problem.provenance_hash(),
        vec!["ax_1".to_owned(), "different".to_owned()],
        problem.symbol_bindings().to_vec(),
    )
    .expect("candidate")
}

fn candidate_with_symbol_mismatch(problem: &EncodedBackendProblem) -> BackendCandidateEvidence {
    BackendCandidateEvidence::new(
        "symbol-mismatch",
        BackendCandidatePayload::FormulaSubstitutionBytes(vec![1]),
        problem.target_binding().clone(),
        problem.input_hash(),
        problem.provenance_hash(),
        problem.formula_labels().to_vec(),
        vec!["Q".to_owned()],
    )
    .expect("candidate")
}

fn target_binding(source: &str) -> AtpTargetBinding {
    AtpTargetBinding::new(
        AtpFingerprint::new(18, source.as_bytes().to_vec()).expect("fingerprint"),
        AtpSourceBinding::new(source),
    )
    .expect("target binding")
}

fn hash_with_seed(seed: u8) -> Hash {
    Hash::from_bytes([seed; Hash::BYTE_LEN])
}

fn has_diag(result: &BackendRunResult, key: &str) -> bool {
    result
        .diagnostics()
        .iter()
        .any(|diagnostic| diagnostic.key() == key)
}

fn classify_with_matching_unsat_candidate(result: BackendRunResult) -> BackendRunResult {
    let candidate = candidate(result.encoded_problem());
    classify_backend_observation(
        result,
        BackendObservation::new(BackendObservedResult::Unsat).with_candidate_evidence(candidate),
    )
}

fn private_temp_guard() -> MutexGuard<'static, ()> {
    match PRIVATE_TEMP_TEST_LOCK.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

fn private_problem_path_from_stderr(result: &BackendRunResult) -> PathBuf {
    let path = String::from_utf8(result.stderr().retained_bytes().to_vec())
        .expect("private problem path is utf8")
        .trim()
        .to_owned();
    assert!(
        !path.is_empty(),
        "mock backend should echo the private problem path"
    );
    PathBuf::from(path)
}

fn assert_private_problem_path_cleaned(result: &BackendRunResult) {
    let problem_path = private_problem_path_from_stderr(result);
    assert!(
        !problem_path.exists(),
        "private problem file should be removed after the run"
    );
    assert!(
        !problem_path
            .parent()
            .expect("problem file has parent")
            .exists(),
        "private problem directory should be removed after the run"
    );
}

fn readlink_command_for_test() -> Option<&'static str> {
    ["/usr/bin/readlink", "/bin/readlink"]
        .into_iter()
        .find(|path| Path::new(path).exists())
}

pub(super) fn write_mock_script(path: &Path, source: &str, mode: u32) {
    // A concurrent fork can inherit a writer until exec, even with O_CLOEXEC.
    // Open the script only in a separate writer and reap it before launching.
    let status = Command::new("/bin/sh")
        .args(["-c", r#"printf '%s' "$1" > "$2""#, "write-script", source])
        .arg(path)
        .status()
        .expect("start script writer");
    assert!(status.success(), "write mock script: {status}");
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("chmod script");
}

struct TestDir {
    path: PathBuf,
}

impl TestDir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "mizar-atp-backend-test-{}-{}",
            std::process::id(),
            TEMP_COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
        fs::create_dir(&path).expect("create test dir");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn executable(&self, name: &str, source: &str, executable: bool) -> PathBuf {
        let path = self.path.join(name);
        write_mock_script(&path, source, if executable { 0o700 } else { 0o600 });
        path
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[test]
fn genuine_encoded_producer_preserves_real_outputs_and_canonical_binding() {
    use crate::problem::{
        AtpBinder, AtpDiagnostic, AtpPropertyId, AtpTerm, AtpTypeGuard, AtpTypeGuardId,
        EncodedProperty,
    };
    use crate::smtlib_encoder::{SmtLibDialect, encode_smtlib};
    use crate::tptp_encoder::{TptpDialect, encode_tptp};
    let parts = |fragment, format| {
        let quantified = AtpFormulaTree::Forall {
            binders: vec![AtpBinder::new("x:λ", None)],
            body: Box::new(AtpFormulaTree::Atom(AtpAtom::new(
                "P;é",
                vec![AtpTerm::Variable("x:λ".into())],
            ))),
        };
        AtpProblemParts {
            vc_id: VcId::new(7),
            target_binding: target_binding("actual:é"),
            logic_profile: LogicProfile::try_new(
                "producer:é",
                fragment,
                EqualitySupport::Supported,
                QuantifierPolicy::FirstOrder,
                SoftTypeStrategy::GuardPredicates,
                NativePropertySupport::Unsupported,
                BTreeSet::from([format]),
            )
            .unwrap(),
            expected_result: ExpectedBackendResult::Unsat,
            declarations: vec![
                AtpDeclaration::new(
                    AtpDeclarationId::new(1),
                    AtpDeclarationKind::Predicate,
                    "P;é",
                    1,
                    AtpProvenanceId::new(1),
                ),
                AtpDeclaration::new(
                    AtpDeclarationId::new(2),
                    AtpDeclarationKind::GeneratedBinder,
                    "x:λ",
                    0,
                    AtpProvenanceId::new(2),
                ),
                AtpDeclaration::new(
                    AtpDeclarationId::new(3),
                    AtpDeclarationKind::Predicate,
                    "G=型",
                    0,
                    AtpProvenanceId::new(3),
                ),
            ],
            axioms: vec![
                AtpFormula::new(
                    AtpFormulaId::new(4),
                    quantified.clone(),
                    AtpProvenanceId::new(4),
                ),
                AtpFormula::new(
                    AtpFormulaId::new(8),
                    AtpFormulaTree::True,
                    AtpProvenanceId::new(7),
                ),
            ],
            conjecture: AtpFormula::new(AtpFormulaId::new(5), quantified, AtpProvenanceId::new(5)),
            type_context: AtpTypeContext::new(vec![AtpTypeGuard::new(
                AtpTypeGuardId::new(7),
                AtpFormulaTree::Atom(AtpAtom::new("G=型", vec![])),
                AtpProvenanceId::new(6),
            )]),
            properties: vec![EncodedProperty::axiom(
                AtpPropertyId::new(9),
                "P;é",
                AtpFormulaTree::True,
                AtpProvenanceId::new(7),
            )],
            symbol_map: vec![
                AtpSymbolMapEntry::new("P;é", AtpSymbolSource::MizarSymbol("m;漢".into())),
                AtpSymbolMapEntry::new("x:λ", AtpSymbolSource::GeneratedBinder("b;ñ".into())),
                AtpSymbolMapEntry::new("G=型", AtpSymbolSource::TypeGuard(AtpTypeGuardId::new(7))),
            ],
            provenance: (1..=7)
                .map(|id| {
                    AtpProvenance::new(
                        AtpProvenanceId::new(id),
                        AtpSourceRef::GeneratedVcFact(format!("row:{id}").into()),
                        "payload:é",
                    )
                })
                .collect(),
            diagnostics: vec![],
        }
    };
    for (fragment, format, fragment_tag) in [
        (LogicFragment::Fof, ConcreteFormat::Tptp, "fof"),
        (
            LogicFragment::SmtLibUninterpreted,
            ConcreteFormat::SmtLib,
            "smtlib-uninterpreted",
        ),
    ] {
        let problem = AtpProblem::try_new(parts(fragment, format)).unwrap();
        let encoded = EncodedBackendProblem::encode(&problem, format).unwrap();
        assert_eq!(
            encoded,
            EncodedBackendProblem::encode(&problem, format).unwrap()
        );
        assert_eq!(encoded.problem_id(), problem.problem_id());
        assert_eq!(encoded.target_binding(), problem.target_binding());
        assert_eq!(encoded.expected_result(), ExpectedBackendResult::Unsat);
        assert_eq!(encoded.concrete_format(), format);
        assert_eq!(encoded.logic_profile_name(), "producer:é");
        assert_eq!(encoded.logic_fragment(), fragment_tag);
        let (text, labels) = match format {
            ConcreteFormat::Tptp => {
                let actual = encode_tptp(&problem, TptpDialect::Fof).unwrap();
                (
                    actual.text().as_bytes().to_vec(),
                    actual
                        .formula_labels()
                        .iter()
                        .map(|row| row.label().to_owned())
                        .collect::<Vec<_>>(),
                )
            }
            ConcreteFormat::SmtLib => {
                let actual = encode_smtlib(&problem, SmtLibDialect::Uninterpreted).unwrap();
                (
                    actual.text().as_bytes().to_vec(),
                    actual
                        .assertion_labels()
                        .iter()
                        .map(|row| row.label().to_owned())
                        .collect::<Vec<_>>(),
                )
            }
        };
        let mut labels = labels;
        labels.sort();
        assert_eq!(encoded.input_text(), text);
        assert_eq!(encoded.formula_labels(), labels);
        assert_eq!(
            encoded.formula_labels(),
            if format == ConcreteFormat::Tptp {
                vec!["ax_4", "ax_8", "conj_5", "prop_9", "tg_7"]
            } else {
                vec!["ax_4", "ax_8", "neg_conj_5", "prop_9", "tg_7"]
            }
        );
        // Independently fixed UTF-8 mappings, including delimiter bytes and every source class.
        let mut bindings = vec![
            "a=4:503bc3a9;b=122:6d5f333633613733373936643632366636633362333933613730373236353634363936333631373436353362333133613331336233323334336133313332336136643639376136313732326437333739366436323666366333623335336136643362653662636132336233623334336135303362633361393362;s=mizar=5:6d3be6bca2",
            "a=5:473de59e8b;b=112:6d5f3336336137333739366436323666366333623339336137303732363536343639363336313734363533623331336133303362333133383361333133303361373437393730363532643637373536313732363433623331336133373362336233353361343733646535396538623362;s=guard=7",
            if format == ConcreteFormat::Tptp {
                "a=4:783acebb;b=106:565f3336336136323639366536343635373233623332333733613331333633613637363536653635373236313734363536343264363236393665363436353732336233343361363233626333623133623362333133613332336233313361333033623331336133303362;s=binder=4:623bc3b1"
            } else {
                "a=4:783acebb;b=106:765f3336336136323639366536343635373233623332333733613331333633613637363536653635373236313734363536343264363236393665363436353732336233343361363233626333623133623362333133613332336233313361333033623331336133303362;s=binder=4:623bc3b1"
            },
        ];
        bindings.sort();
        assert_eq!(encoded.symbol_bindings(), bindings);
        let mut provenance = StableHasher::new("mizar-atp/backend-source-provenance/v1");
        provenance.field_bytes("source-problem-id", problem.problem_id().hash().as_bytes());
        assert_eq!(encoded.provenance_hash(), provenance.finalize());
        assert_eq!(
            encoded.input_hash(),
            hash_input(format, "producer:é", fragment_tag, &text)
        );
        assert_eq!(
            encoded.metadata_hash(),
            hash_metadata(
                problem.target_binding(),
                &labels,
                encoded.symbol_bindings(),
                encoded.provenance_hash()
            )
        );
        let mut reordered = parts(fragment, format);
        reordered.declarations.reverse();
        reordered.axioms.reverse();
        reordered.symbol_map.reverse();
        reordered.provenance.reverse();
        assert_eq!(
            encoded,
            EncodedBackendProblem::encode(&AtpProblem::try_new(reordered).unwrap(), format)
                .unwrap()
        );
        let mut diagnostic = parts(fragment, format);
        diagnostic
            .diagnostics
            .push(AtpDiagnostic::new("irrelevant", "診断;=payload"));
        assert_eq!(
            encoded,
            EncodedBackendProblem::encode(&AtpProblem::try_new(diagnostic).unwrap(), format)
                .unwrap()
        );
        for mutation in 0..5 {
            let mut changed = parts(fragment, format);
            match mutation {
                0 => {
                    changed.provenance[0] = AtpProvenance::new(
                        AtpProvenanceId::new(1),
                        changed.provenance[0].source().clone(),
                        "changed payload",
                    )
                }
                1 => {
                    changed.provenance[0] = AtpProvenance::new(
                        AtpProvenanceId::new(1),
                        AtpSourceRef::CitedPremise("different source".into()),
                        changed.provenance[0].payload().clone(),
                    )
                }
                2 => {
                    changed.conjecture = AtpFormula::new(
                        AtpFormulaId::new(5),
                        AtpFormulaTree::Not(Box::new(
                            changed.conjecture.formula().unwrap().clone(),
                        )),
                        AtpProvenanceId::new(5),
                    )
                }
                3 => {
                    changed.logic_profile = LogicProfile::try_new(
                        "renamed profile",
                        fragment,
                        EqualitySupport::Supported,
                        QuantifierPolicy::FirstOrder,
                        SoftTypeStrategy::GuardPredicates,
                        NativePropertySupport::Unsupported,
                        BTreeSet::from([format]),
                    )
                    .unwrap()
                }
                _ => changed.target_binding = target_binding("foreign target"),
            }
            let changed = AtpProblem::try_new(changed).unwrap();
            let rebound = EncodedBackendProblem::encode(&changed, format).unwrap();
            assert_ne!(encoded.problem_id(), rebound.problem_id());
            assert_ne!(encoded.provenance_hash(), rebound.provenance_hash());
            assert_ne!(encoded.metadata_hash(), rebound.metadata_hash());
            if mutation != 2 {
                assert_eq!(encoded.input_text(), rebound.input_text());
            }
        }
        for unsupported in 0..4 {
            let mut changed = parts(fragment, format);
            let (wrong_fragment, soft_types, requested) = match unsupported {
                0 => (
                    fragment,
                    SoftTypeStrategy::GuardPredicates,
                    if format == ConcreteFormat::Tptp {
                        ConcreteFormat::SmtLib
                    } else {
                        ConcreteFormat::Tptp
                    },
                ),
                1 => (
                    LogicFragment::TffLike,
                    SoftTypeStrategy::GuardPredicates,
                    format,
                ),
                2 => (fragment, SoftTypeStrategy::BackendSorts, format),
                _ => (fragment, SoftTypeStrategy::SortsAndGuards, format),
            };
            changed.logic_profile = LogicProfile::try_new(
                "unsupported",
                wrong_fragment,
                EqualitySupport::Supported,
                QuantifierPolicy::FirstOrder,
                soft_types,
                NativePropertySupport::Unsupported,
                BTreeSet::from([format]),
            )
            .unwrap();
            let changed = AtpProblem::try_new(changed).unwrap();
            let actual_error = match requested {
                ConcreteFormat::Tptp => encode_tptp(&changed, TptpDialect::Fof)
                    .unwrap_err()
                    .to_string(),
                ConcreteFormat::SmtLib => encode_smtlib(&changed, SmtLibDialect::Uninterpreted)
                    .unwrap_err()
                    .to_string(),
            };
            assert_eq!(
                EncodedBackendProblem::encode(&changed, requested).unwrap_err(),
                actual_error
            );
        }
    }
}

#[test]
fn structured_source_body_matches_repeated_formals_and_actual_ground_paths() {
    use crate::problem::{AtpSymbolName, AtpTerm};
    use mizar_kernel::{
        clause::{Atom, SymbolKey, SymbolKind, Term, VariableId},
        formula_evidence::Formula,
    };
    let binder = AtpSymbolName::new("formal");
    let variable = AtpTerm::Variable(binder.clone());
    let choice = AtpTerm::Function {
        function: "observed-choice".into(),
        arguments: vec![],
    };
    let actual = Term::Application {
        symbol: SymbolKey::new(SymbolKind::FunctorPredicate, 19),
        arguments: vec![],
    };
    let ground = std::collections::BTreeMap::from([(choice.clone(), actual.clone())]);
    let equality = AtpFormulaTree::Equality {
        left: variable.clone(),
        right: variable.clone(),
    };
    let kernel_equality = Formula::Atom(Atom::new(
        SymbolKey::new(SymbolKind::Equality, 7),
        vec![Term::Variable(VariableId(41)); 2],
    ));
    let source = AtpFormulaTree::And(vec![
        AtpFormulaTree::Not(Box::new(equality.clone())),
        AtpFormulaTree::Or(vec![
            equality.clone(),
            AtpFormulaTree::Atom(AtpAtom::new(
                "attribute:actual",
                vec![variable.clone(), choice.clone()],
            )),
        ]),
        AtpFormulaTree::Atom(AtpAtom::new("builtin:set", vec![choice.clone()])),
    ]);
    let kernel = Formula::And(vec![
        Formula::Not(Box::new(kernel_equality.clone())),
        Formula::Or(vec![
            kernel_equality.clone(),
            Formula::Atom(Atom::new(
                SymbolKey::new(SymbolKind::Predicate, 23),
                vec![Term::Variable(VariableId(41)), actual.clone()],
            )),
        ]),
        Formula::Atom(Atom::new(
            SymbolKey::new(SymbolKind::BuiltinRelation, 29),
            vec![actual.clone()],
        )),
    ]);
    let mut formal = None;
    assert!(match_source_substitution_body(
        &source,
        &kernel,
        &binder,
        &ground,
        &mut formal
    ));
    assert_eq!(formal, Some(VariableId(41)));
    let mut other_profile_formal = Some(VariableId(42));
    assert!(!match_source_substitution_body(
        &source,
        &kernel,
        &binder,
        &ground,
        &mut other_profile_formal
    ));
    for bad_ground in [
        std::collections::BTreeMap::new(),
        std::collections::BTreeMap::from([(choice.clone(), Term::Variable(VariableId(41)))]),
    ] {
        assert!(!match_source_substitution_body(
            &source,
            &kernel,
            &binder,
            &bad_ground,
            &mut None
        ));
    }
    let conflicting = Formula::Atom(Atom::new(
        SymbolKey::new(SymbolKind::Equality, 7),
        vec![
            Term::Variable(VariableId(41)),
            Term::Variable(VariableId(42)),
        ],
    ));
    assert!(!match_source_substitution_body(
        &equality,
        &conflicting,
        &binder,
        &ground,
        &mut None
    ));
    let ground_only = AtpFormulaTree::Equality {
        left: choice.clone(),
        right: choice,
    };
    let kernel_ground = Formula::Atom(Atom::new(
        SymbolKey::new(SymbolKind::Equality, 7),
        vec![actual; 2],
    ));
    let mut missing = None;
    assert!(match_source_substitution_body(
        &ground_only,
        &kernel_ground,
        &binder,
        &ground,
        &mut missing
    ));
    assert_eq!(missing, None); // The quantified-body caller requires an actual occurrence.
}

#[test]
fn structured_source_body_refuses_constructor_order_arity_and_unsupported_shapes() {
    use crate::problem::{AtpBinder, AtpSymbolName, AtpTerm};
    use mizar_kernel::{
        clause::{Atom, SymbolKey, SymbolKind, Term, VariableId},
        formula_evidence::Formula,
    };
    let binder = AtpSymbolName::new("formal");
    let variable = AtpTerm::Variable(binder.clone());
    let choice = AtpTerm::Function {
        function: "choice".into(),
        arguments: vec![],
    };
    let actual = Term::Application {
        symbol: SymbolKey::new(SymbolKind::FunctorPredicate, 19),
        arguments: vec![],
    };
    let ground = std::collections::BTreeMap::from([(choice.clone(), actual.clone())]);
    let source = AtpFormulaTree::Equality {
        left: variable.clone(),
        right: choice.clone(),
    };
    let kernel = Formula::Atom(Atom::new(
        SymbolKey::new(SymbolKind::Equality, 7),
        vec![Term::Variable(VariableId(41)), actual.clone()],
    ));
    assert!(match_source_substitution_body(
        &source, &kernel, &binder, &ground, &mut None
    ));
    for (predicate, kind) in [
        ("unknown", SymbolKind::Predicate),
        ("builtin:set", SymbolKind::BuiltinRelation),
    ] {
        let atom = AtpFormulaTree::Atom(AtpAtom::new(
            predicate,
            vec![variable.clone(), choice.clone()],
        ));
        let actual_atom = Formula::Atom(Atom::new(
            SymbolKey::new(kind, 23),
            vec![Term::Variable(VariableId(41)), actual.clone()],
        ));
        assert!(!match_source_substitution_body(
            &atom,
            &actual_atom,
            &binder,
            &ground,
            &mut None
        ));
    }
    for bad in [
        AtpFormulaTree::True,
        AtpFormulaTree::False,
        AtpFormulaTree::Implies(Box::new(source.clone()), Box::new(source.clone())),
        AtpFormulaTree::Forall {
            binders: vec![AtpBinder::new(binder.clone(), None)],
            body: Box::new(source.clone()),
        },
        AtpFormulaTree::Exists {
            binders: vec![AtpBinder::new(binder.clone(), None)],
            body: Box::new(source.clone()),
        },
        AtpFormulaTree::Not(Box::new(source.clone())),
        AtpFormulaTree::Equality {
            left: choice.clone(),
            right: variable.clone(),
        },
        AtpFormulaTree::Equality {
            left: AtpTerm::Variable("unrelated".into()),
            right: choice.clone(),
        },
        AtpFormulaTree::Equality {
            left: AtpTerm::Function {
                function: "choice".into(),
                arguments: vec![variable.clone()],
            },
            right: choice.clone(),
        },
        AtpFormulaTree::Atom(AtpAtom::new(
            "attribute:actual",
            vec![variable.clone(), choice.clone()],
        )),
    ] {
        assert!(
            !match_source_substitution_body(&bad, &kernel, &binder, &ground, &mut None),
            "{bad:?}"
        );
    }
    for bad in [
        Formula::Not(Box::new(kernel.clone())),
        Formula::Atom(Atom::new(
            SymbolKey::new(SymbolKind::Equality, 7),
            vec![Term::Variable(VariableId(41))],
        )),
        Formula::Atom(Atom {
            symbol: SymbolKey::new(SymbolKind::Equality, 7),
            arity: 2,
            arguments: vec![Term::Variable(VariableId(41))],
        }),
        Formula::Atom(Atom::new(
            SymbolKey::new(SymbolKind::Equality, 7),
            vec![
                Term::BinderNormalized {
                    binder_id: 0,
                    body: Box::new(Term::Variable(VariableId(41))),
                },
                actual,
            ],
        )),
    ] {
        assert!(!match_source_substitution_body(
            &source, &bad, &binder, &ground, &mut None
        ));
    }
    let and = AtpFormulaTree::And(vec![source.clone()]);
    for bad in [
        Formula::Or(vec![kernel.clone()]),
        Formula::And(vec![kernel.clone(), kernel.clone()]),
    ] {
        assert!(!match_source_substitution_body(
            &and, &bad, &binder, &ground, &mut None
        ));
    }
    let forward = AtpFormulaTree::And(vec![source.clone(), AtpFormulaTree::Not(Box::new(source))]);
    let reversed = Formula::And(vec![Formula::Not(Box::new(kernel.clone())), kernel]);
    assert!(!match_source_substitution_body(
        &forward, &reversed, &binder, &ground, &mut None
    ));
}

#[cfg(test)]
mod vampire_extraction_refusal_tests {
    use super::*;

    fn fixture() -> (
        AtpProblem,
        mizar_vc::kernel_evidence_handoff::VcKernelEvidenceHandoff,
    ) {
        crate::translator::backend_extraction_fixture()
    }

    fn pinned_path(test: &str) -> Option<PathBuf> {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.tools/provers/vampire-4.9/vampire");
        match path.canonicalize() {
            Ok(path) => Some(path),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                use std::io::Write;
                writeln!(
                    std::io::stderr(),
                    "SKIP {test}: provisioned Vampire 4.9 is absent at {}: {error}",
                    path.display()
                )
                .expect("report Vampire skip reason");
                None
            }
            Err(error) => panic!(
                "cannot resolve provisioned Vampire at {}: {error}",
                path.display()
            ),
        }
    }

    fn real_completed_run(problem: &AtpProblem, run_id: &str) -> Option<BackendRunResult> {
        let executable = pinned_path(run_id)?;
        let command = BackendCommand::new(
            executable.clone(),
            [
                "--mode",
                "vampire",
                "--input_syntax",
                "tptp",
                "--proof",
                "tptp",
                "--output_axiom_names",
                "on",
            ]
            .into_iter()
            .map(str::to_owned)
            .collect(),
        )
        .expect("pinned command");
        let profile = BackendProfile::new(
            BackendProfileId::new("guarded-vampire-test").expect("profile id"),
            BackendKind::new("vampire").expect("backend kind"),
            ConcreteFormat::Tptp,
        )
        .with_version_probe(
            BackendVersionProbe::new(
                executable,
                vec!["--version".to_owned()],
                Duration::from_secs(5),
            )
            .expect("version probe"),
        );
        let encoded = EncodedBackendProblem::encode(problem, ConcreteFormat::Tptp)
            .expect("genuine TPTP encoding");
        let input = BackendRunInput::new(
            BackendRunId::new(run_id).expect("run id"),
            encoded,
            profile,
            command,
            BackendResourceLimits::new().with_wall_timeout(Duration::from_secs(20)),
            BackendIoMode::PrivateProblemFile,
            BackendCancellationToken::new(),
        );
        let result = run_backend_inner(input, true);
        assert_eq!(result.termination(), BackendTermination::Exited);
        assert!(result.child_reaped());
        assert!(result.version_record().is_some_and(pinned_vampire_version));
        Some(result)
    }

    fn replace_output(result: &mut BackendRunResult, output: &[u8]) {
        result.stdout = BackendStreamCapture {
            retained: output.to_vec(),
            hash: hash_with_seed(0),
            total_bytes: output.len() as u64,
            truncated: false,
            incomplete: false,
        };
        result.status = BackendRunStatus::Unknown;
        result.observed_result = None;
        result.candidate_evidence = None;
        result.diagnostics.clear();
    }

    #[test]
    fn real_completed_run_rejects_missing_or_malformed_szs_status() {
        let (problem, handoff) = fixture();
        let Some(completed) = real_completed_run(&problem, "vampire-negative-status") else {
            return;
        };
        for malformed in [
            b"".as_slice(),
            b"% SZS status Theorem\n% SZS status Unsatisfiable\n".as_slice(),
            b"% SZS status Theorem\n% SZS output start Proof\n".as_slice(),
            b"% SZS status Theorem\n% SZS output start Proof\nfof(step,axiom,p,file(unknown)).\n% SZS output end Proof\n".as_slice(),
            b"% SZS status Theorem\n% SZS output start Proof\nfof(step,axiom,p,file(,ax_0)).\n% SZS output end Proof\n".as_slice(),
            b"% SZS status Theorem\n% SZS output start Proof\nfof(step,axiom,p,file(invalid name,ax_0)).\n% SZS output end Proof\n".as_slice(),
        ] {
            let mut run = completed.clone();
            replace_output(&mut run, malformed);
            let refused = extract_vampire_evidence(run, &problem, &handoff, Some([1, 2, 0, 2]));
            assert_ne!(refused.status(), BackendRunStatus::Proved);
            assert!(refused.candidate_evidence().is_none());
            assert!(has_diag(&refused, "vampire_output_malformed"));
        }
        for stream in [true, false] {
            for incomplete in [true, false] {
                let mut run = completed.clone();
                replace_output(&mut run, b"% SZS status Theorem\n");
                let capture = if stream {
                    &mut run.stdout
                } else {
                    &mut run.stderr
                };
                capture.incomplete = incomplete;
                capture.truncated = !incomplete;
                let refused = extract_vampire_evidence(run, &problem, &handoff, Some([1, 2, 0, 2]));
                assert_eq!(refused.status(), BackendRunStatus::Error);
                assert!(refused.candidate_evidence().is_none());
                assert!(has_diag(&refused, "vampire_extraction_rejected"));
            }
        }
    }

    #[test]
    fn unknown_advisory_label_discards_the_whole_report_and_finds_all_premises() {
        let (problem, handoff) = fixture();
        let Some(completed) = real_completed_run(&problem, "vampire-negative-advisory") else {
            return;
        };
        let mut run = completed;
        replace_output(
            &mut run,
            b"% SZS status Theorem\n% SZS output start Proof\nfof(step, axiom, $false, file(unknown, ax_0)).\nfof(other, axiom, $false, file(unknown, ax_unknown)).\n% SZS output end Proof\n",
        );
        let repeated = run.clone();
        let extracted = extract_vampire_evidence(run, &problem, &handoff, Some([1, 2, 0, 2]));
        let repeated = extract_vampire_evidence(repeated, &problem, &handoff, Some([1, 2, 0, 2]));
        assert_eq!(
            extracted.candidate_evidence(),
            repeated.candidate_evidence()
        );
        assert_eq!(extracted.status(), BackendRunStatus::Proved);
        assert!(has_diag(&extracted, "vampire_advisory_discarded"));
        let candidate = extracted.candidate_evidence().expect("fallback candidate");
        crate::translator::assert_kernel_accepts_instance_candidate(candidate, &handoff);
        assert_eq!(
            candidate.formula_label_refs(),
            extracted.encoded_problem().formula_labels()
        );
    }

    #[test]
    fn no_advisory_uses_all_premises_and_proof_trace_cannot_supply_payload() {
        let (problem, handoff) = fixture();
        let Some(completed) = real_completed_run(&problem, "vampire-negative-proof-payload") else {
            return;
        };
        let mut run = completed;
        let offered = b"% SZS status Theorem\n% SZS output start Proof\nfof(step, plain, q(a), inference(resolution, [], [axiom])).\n% SZS output end Proof\n";
        replace_output(&mut run, offered);
        assert!(
            parse_vampire_stdout(std::str::from_utf8(offered).unwrap())
                .unwrap()
                .1
                .is_none()
        );
        assert!(
            crate::instance_finder::find_instance_evidence(
                &problem,
                run.encoded_problem(),
                &handoff,
                Some([1, 2, 0, 2]),
                Some(&[]),
            )
            .expect("empty advisory cannot prove this goal")
            .is_none()
        );
        let extracted = extract_vampire_evidence(run, &problem, &handoff, Some([1, 2, 0, 2]));
        let candidate = extracted.candidate_evidence().expect("finder candidate");
        let BackendCandidatePayload::FormulaSubstitutionBytes(bytes) = candidate.payload() else {
            panic!("finder must provide explicit formula/substitution bytes")
        };
        assert_ne!(bytes.as_slice(), offered);
        crate::translator::assert_kernel_accepts_instance_candidate(candidate, &handoff);
    }

    #[test]
    fn proof_claims_cannot_supply_context_polarity_or_import_bindings() {
        let (problem, handoff) = fixture();
        let Some(completed) = real_completed_run(&problem, "vampire-negative-inferred-context")
        else {
            return;
        };
        let mut baseline = completed.clone();
        replace_output(&mut baseline, b"% SZS status Theorem\n");
        let baseline = extract_vampire_evidence(baseline, &problem, &handoff, Some([1, 2, 0, 2]));
        let mut run = completed;
        replace_output(
            &mut run,
            b"% SZS status Theorem\n% SZS output start Proof\nfof(step, plain, imported_fact, inference(substitution, [polarity(changed), context(foreign), import(projection)], [])).\n% SZS output end Proof\n",
        );
        let extracted = extract_vampire_evidence(run, &problem, &handoff, Some([1, 2, 0, 2]));
        assert_eq!(extracted.status(), BackendRunStatus::Proved);
        assert_eq!(
            extracted.candidate_evidence(),
            baseline.candidate_evidence()
        );
        crate::translator::assert_kernel_accepts_instance_candidate(
            extracted
                .candidate_evidence()
                .expect("original finder candidate"),
            &handoff,
        );
    }

    #[test]
    fn timeout_and_nonzero_exit_keep_generic_failure_and_clean_temp_files() {
        let _guard = private_temp_guard();
        let (problem, handoff) = fixture();
        let encoded = EncodedBackendProblem::encode(&problem, ConcreteFormat::Tptp)
            .expect("genuine encoding");
        let dir = TestDir::new();
        for (name, body, timeout, expected) in [
            (
                "timeout",
                "if [ \"$1\" = --version ]; then echo 'Vampire 4.9'; exit 0; fi\nprintf '%s\\n' \"$2\" >&2\nwhile :; do :; done\n",
                Duration::from_millis(250),
                BackendRunStatus::Timeout,
            ),
            (
                "nonzero",
                "if [ \"$1\" = --version ]; then echo 'Vampire 4.9'; exit 0; fi\nprintf '%s\\n' \"$2\" >&2\nexit 9\n",
                Duration::from_secs(2),
                BackendRunStatus::Error,
            ),
            (
                "crash",
                "if [ \"$1\" = --version ]; then echo 'Vampire 4.9'; exit 0; fi\nprintf '%s\\n' \"$2\" >&2\nkill -TERM $$\n",
                Duration::from_secs(2),
                BackendRunStatus::Error,
            ),
        ] {
            let script = dir.executable(name, &format!("#!/bin/sh\n{body}"), true);
            let command =
                BackendCommand::new(script.clone(), vec!["--mode".to_owned()]).expect("command");
            let profile = BackendProfile::new(
                BackendProfileId::new(format!("vampire-failure-{name}")).expect("profile"),
                BackendKind::new("vampire").expect("kind"),
                ConcreteFormat::Tptp,
            )
            .with_version_probe(
                BackendVersionProbe::new(
                    script,
                    vec!["--version".to_owned()],
                    Duration::from_secs(1),
                )
                .expect("probe"),
            );
            let input = BackendRunInput::new(
                BackendRunId::new(format!("failure-{name}")).expect("run id"),
                encoded.clone(),
                profile,
                command,
                BackendResourceLimits::new().with_wall_timeout(timeout),
                BackendIoMode::PrivateProblemFile,
                BackendCancellationToken::new(),
            );
            let result = run_backend_inner(input, true);
            assert_eq!(result.status(), expected, "{result:?}");
            assert!(result.child_reaped(), "{name} child must be reaped");
            if expected == BackendRunStatus::Error {
                assert!(has_diag(&result, "process_crash"), "{result:?}");
                assert_eq!(
                    result.exit_status().unwrap().code(),
                    (name == "nonzero").then_some(9)
                );
            }
            assert!(result.candidate_evidence().is_none());
            let refused = extract_vampire_evidence(result, &problem, &handoff, Some([1, 2, 0, 2]));
            assert_eq!(refused.status(), expected);
            assert!(refused.candidate_evidence().is_none());
            assert_private_problem_path_cleaned(&refused);
        }
    }

    #[test]
    fn bare_executable_names_are_rejected_before_probe_or_solve() {
        let Some(executable) =
            pinned_path("bare_executable_names_are_rejected_before_probe_or_solve")
        else {
            return;
        };
        let workdir = "MIZAR_ATP_BARE_EXECUTABLE_TEST_DIR";
        if let Some(directory) = std::env::var_os(workdir) {
            assert_eq!(std::env::current_dir().unwrap(), PathBuf::from(directory));
        } else {
            let dir = TestDir::new();
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    std::thread::current().name().unwrap(),
                    "--exact",
                    "--nocapture",
                ])
                .env(workdir, dir.path())
                .current_dir(dir.path())
                .output()
                .expect("isolated bare-executable test");
            assert!(output.status.success(), "isolated test failed: {output:?}");
            return;
        }
        let (problem, handoff) = fixture();
        let dir = TestDir::new();
        let name = format!(
            "{}-vampire",
            dir.path().file_name().unwrap().to_str().unwrap()
        );
        let alias = PathBuf::from(&name);
        std::os::unix::fs::symlink(&executable, &alias).expect("local pinned-binary alias");
        for bare_probe in [false, true] {
            let command = BackendCommand::new(
                if bare_probe {
                    executable.clone()
                } else {
                    alias.clone()
                },
                [
                    "--mode",
                    "vampire",
                    "--input_syntax",
                    "tptp",
                    "--proof",
                    "tptp",
                    "--output_axiom_names",
                    "on",
                ]
                .into_iter()
                .map(str::to_owned)
                .collect(),
            )
            .expect("command");
            let profile = BackendProfile::new(
                BackendProfileId::new("bare-vampire").unwrap(),
                BackendKind::new("vampire").unwrap(),
                ConcreteFormat::Tptp,
            )
            .with_version_probe(
                BackendVersionProbe::new(
                    if bare_probe {
                        alias.clone()
                    } else {
                        executable.clone()
                    },
                    vec!["--version".to_owned()],
                    Duration::from_secs(1),
                )
                .unwrap(),
            );
            let input = BackendRunInput::new(
                BackendRunId::new("bare-vampire").unwrap(),
                EncodedBackendProblem::encode(&problem, ConcreteFormat::Tptp).unwrap(),
                profile,
                command,
                BackendResourceLimits::new(),
                BackendIoMode::Stdin,
                BackendCancellationToken::new(),
            );
            let refused = run_vampire_backend(input, &problem, &handoff, Some([1, 2, 0, 2]));
            // Clean before assertions, including a failed regression.
            if !has_diag(&refused, "vampire_guarded_input_rejected") {
                std::fs::remove_file(&alias).unwrap();
                panic!("bare command/probe must fail the guard: {refused:?}");
            }
            assert!(refused.version_record().is_none());
            assert!(refused.candidate_evidence().is_none());
        }
        std::fs::remove_file(alias).unwrap();
    }

    #[test]
    fn version_mismatch_stops_before_solve_or_fallback() {
        let _guard = private_temp_guard();
        let (problem, _) = fixture();
        let encoded = EncodedBackendProblem::encode(&problem, ConcreteFormat::Tptp)
            .expect("genuine encoding");
        let dir = TestDir::new();
        let marker = dir.path().join("solve-ran");
        let script = dir.executable(
            "mismatched-vampire",
            &format!(
                "#!/bin/sh\nif [ \"$1\" = --version ]; then echo 'Vampire 4.8'; exit 0; fi\ntouch '{}'\n",
                marker.display()
            ),
            true,
        );
        let command =
            BackendCommand::new(script.clone(), vec!["--mode".to_owned()]).expect("command");
        let profile = BackendProfile::new(
            BackendProfileId::new("vampire-version-mismatch").expect("profile"),
            BackendKind::new("vampire").expect("kind"),
            ConcreteFormat::Tptp,
        )
        .with_version_probe(
            BackendVersionProbe::new(script, vec!["--version".to_owned()], Duration::from_secs(5))
                .expect("probe"),
        );
        let input = BackendRunInput::new(
            BackendRunId::new("vampire-mismatch").expect("run id"),
            encoded,
            profile,
            command,
            BackendResourceLimits::new(),
            BackendIoMode::Stdin,
            BackendCancellationToken::new(),
        );
        let refused = run_backend_inner(input, true);
        assert_eq!(refused.status(), BackendRunStatus::Error);
        assert_eq!(refused.termination(), BackendTermination::NotStarted);
        assert!(
            has_diag(&refused, "vampire_version_mismatch"),
            "probe: {:?}; diagnostics: {:?}",
            refused.version_record(),
            refused.diagnostics()
        );
        assert!(
            !marker.exists(),
            "the solver command must not run after mismatch"
        );
    }
}
