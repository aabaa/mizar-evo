//! Local compiled Boolean execution and publication of independently checked claims.

use mizar_artifact::store::{CanonicalJson as J, SchemaVersion, artifact_hash_domain};
use mizar_build::cancel::CancellationSignal;
use mizar_proof::policy::VerifierPolicy;
use mizar_session::Hash;
use mizar_vc::generator::BooleanAlgorithmValidation;
use std::{
    fs::OpenOptions,
    io::{Read, Write},
    ops::Range,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

/// A failed invocation never supplies a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ExecutionError {
    InvalidArtifact,
    Precondition,
    SemanticFailure,
    MandatoryRejection,
    OptionalRejection,
    Depth,
    Timeout,
    Cancelled,
    Resource,
    Transport,
    UnexpectedPanic,
}
use ExecutionError::*;

const MAX_BINARY: u64 = 16 << 20;
const TARGET: &str = "x86_64-unknown-linux-gnu";
const FLAGS: &str = "-Clinker=gcc -Ctarget-feature=+crt-static -Cdebuginfo=0";

// No client manifest, dependencies, source tree or Cargo configuration here.
// The build has a fresh bounded tmpfs and returns only provenance and a static ELF.
const BUILD: &str = r#"set -eu
cat >main.rs
cat >Cargo.toml <<'MANIFEST'
[workspace]
[package]
name = "execution"
edition = "2024"
version = "0.0.0"
build = false
[[bin]]
name = "execution"
path = "main.rs"
MANIFEST
cargo generate-lockfile --offline
cargo build --frozen --target "$1" --target-dir /work/target
cargo -V
rustc -vV
printf '\0'
exec cat "target/$1/debug/execution"
"#;

// A single typed request on argv (version, type, decimal payload length,
// Boolean and hexadecimal nest) and exactly one four-byte frame on stdout.
// Only Algorithm entries cross enter. The remaining depth is dynamically
// scoped so resolved callbacks and mandatory checkers inherit it.
const RUNNER: &str = r#"
use std::{cell::Cell, panic::{catch_unwind, panic_any}, time::{Duration, Instant}};
#[derive(Debug)]
enum Stop { Failure, Mandatory, Optional, Depth, Timeout }
thread_local! {
    static LEFT: Cell<Option<u32>> = const { Cell::new(None) };
    static DEADLINE: Cell<Option<Instant>> = const { Cell::new(None) };
}

fn deadline() {
    if DEADLINE.get().is_some_and(|until| Instant::now() >= until) {
        panic_any(Stop::Timeout)
    }
}

fn enter(body: impl FnOnce() -> bool) -> bool {
    deadline();
    let Some(left) = LEFT.get() else { return body() };
    if left == 0 { panic_any(Stop::Depth) }
    LEFT.set(Some(left - 1));
    let result = body();
    deadline();
    LEFT.set(Some(left));
    result
}

fn invoke(callee: fn(&bool) -> bool, input: &bool) -> bool {
    enter(|| callee(input))
}

fn checking(timeout_ms: u64, nest: u32, body: impl FnOnce()) {
    let outer_depth = LEFT.get();
    let outer_deadline = DEADLINE.get();
    if nest != 0 {
        LEFT.set(Some(outer_depth.map_or(nest, |left| left.min(nest))));
    }
    if timeout_ms != 0 {
        if let Some(until) = Instant::now().checked_add(Duration::from_millis(timeout_ms)) {
            DEADLINE.set(Some(outer_deadline.map_or(until, |outer| outer.min(until))));
        }
    }
    deadline();
    body();
    deadline();
    LEFT.set(outer_depth);
    DEADLINE.set(outer_deadline);
}

fn reject(optional: bool) {
    panic_any(if optional { Stop::Optional } else { Stop::Mandatory })
}

fn main() {
    let frame = std::env::args().nth(1).unwrap();
    let Some(value) = frame.strip_prefix("1B09") else { return };
    if value.len() != 9 || !value.bytes().all(|b| b.is_ascii_hexdigit()) { return }
    let input = match value.as_bytes()[0] { b'0' => false, b'1' => true, _ => return };
    let Ok(nest) = u32::from_str_radix(&value[1..], 16) else { return };
    LEFT.set((nest != 0).then_some(nest));
    let reply = match catch_unwind(|| invoke(algorithm, &input)) {
        Ok(false) => "1B10",
        Ok(true) => "1B11",
        Err(payload) if payload.is::<(&'static str,)>() => "1E1F",
        Err(payload) => match payload.downcast_ref::<Stop>() {
            Some(Stop::Failure) => "1E1F",
            Some(Stop::Mandatory) => "1E1M",
            Some(Stop::Optional) => "1E1O",
            Some(Stop::Depth) => "1E1D",
            Some(Stop::Timeout) => "1E1T",
            None => "1E1P",
        }
    };
    print!("{reply}");
}
"#;

/// Independent local staging authority. The sidecar file alone cannot mint it.
pub struct BooleanRuntime {
    directory: PathBuf,
    handle: Hash,
    rust: String,
    map: Vec<(usize, Range<usize>)>,
}

impl BooleanRuntime {
    /// Compile once for all input values. The output directory belongs to the caller.
    pub fn stage(
        checked: &BooleanAlgorithmValidation<'_>,
        consumer: &VerifierPolicy,
        directory: &Path,
        cancel: &CancellationSignal,
    ) -> Result<Self, ExecutionError> {
        let optional_checks = mizar_proof::claim::boolean_policy(checked, consumer)
            .map_err(|_| InvalidArtifact)?
            .optional_checks()
            .unwrap_or(false);
        let (rust, map) = mizar_codegen::emit_boolean(checked, false, optional_checks)
            .map_err(|_| InvalidArtifact)?;
        let (runner, _) = mizar_codegen::emit_boolean(checked, true, optional_checks)
            .map_err(|_| InvalidArtifact)?;
        let (core, _, name) = checked.program();
        let module = core.module_id().path().as_str();
        let source = format!(
            "mod generated {{\n{runner}}}\nuse generated::r#{module}::r#{name} as algorithm;\n{RUNNER}"
        );
        let context = binding(checked, consumer, &rust, &map)?;
        let output = isolated(source.as_bytes(), None, 0, cancel)?;
        executable(&output)?;
        let handle = digest(context, &output);
        let runtime = Self {
            directory: directory.into(),
            handle,
            rust,
            map,
        };
        if binding(checked, consumer, &runtime.rust, &runtime.map)? != context {
            return Err(InvalidArtifact);
        }
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(runtime.path())
            .map_err(|_| InvalidArtifact)?;
        file.write_all(handle.as_bytes())
            .and_then(|()| file.write_all(&output))
            .map_err(|_| InvalidArtifact)?;
        Ok(runtime)
    }

    /// Direct host module and 1-based generated lines mapped to source byte ranges.
    pub fn export(&self) -> (&str, &[(usize, Range<usize>)]) {
        (&self.rust, &self.map)
    }

    pub fn path(&self) -> PathBuf {
        self.directory.join(self.handle.to_lower_hex())
    }

    /// Run a checked target as data only. A new caller must supply its own current policy.
    pub fn run(
        &self,
        checked: &BooleanAlgorithmValidation<'_>,
        consumer: &VerifierPolicy,
        input: bool,
        timeout_ms: Option<u64>,
        nest: Option<u32>,
        cancel: &CancellationSignal,
    ) -> Result<bool, ExecutionError> {
        if cancel.requested_reason().is_some() {
            return Err(Cancelled);
        }
        let context = binding(checked, consumer, &self.rust, &self.map)?;
        if !checked.admits(input) {
            return Err(Precondition);
        }
        let mut open = OpenOptions::new();
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::custom_flags(
            &mut open,
            libc::O_NOFOLLOW | libc::O_NONBLOCK,
        );
        let mut file = open
            .read(true)
            .open(self.path())
            .map_err(|_| InvalidArtifact)?;
        let metadata = file.metadata().map_err(|_| InvalidArtifact)?;
        if !metadata.is_file() || metadata.len() > MAX_BINARY + Hash::BYTE_LEN as u64 {
            return Err(InvalidArtifact);
        }
        let mut output = Vec::new();
        let mut handle = [0; Hash::BYTE_LEN];
        file.read_exact(&mut handle).map_err(|_| InvalidArtifact)?;
        file.take(MAX_BINARY + 1)
            .read_to_end(&mut output)
            .map_err(|_| InvalidArtifact)?;
        if handle != *self.handle.as_bytes() || digest(context, &output) != self.handle {
            return Err(InvalidArtifact);
        }
        let executable = executable(&output)?;
        let frame = format!("1B09{}{:08x}", u8::from(input), nest.unwrap_or(1024));
        let reply = isolated(
            executable,
            Some(&frame),
            timeout_ms.unwrap_or(30_000),
            cancel,
        )?;
        if binding(checked, consumer, &self.rust, &self.map)? != context {
            return Err(InvalidArtifact);
        }
        decode(&reply)
    }

    /// Run all ordinary references, then publish only the independently checked
    /// closure. The runner handle and executable are never proof premises.
    pub fn publish_computations(
        &self,
        checked: &BooleanAlgorithmValidation<'_>,
        consumer: &VerifierPolicy,
        cancel: &CancellationSignal,
    ) -> Result<mizar_artifact::store::PublishedArtifactWrite, String> {
        use mizar_artifact::{
            claim::{CLAIM_CLOSURE_SCHEMA_FAMILY, claim_closure_json},
            store::{PublishedArtifactPath, write_published_artifact},
        };
        let closure = mizar_proof::claim::evaluate_boolean_claims(checked, consumer, |call| {
            let result = self
                .run(
                    checked,
                    consumer,
                    call.input,
                    call.timeout_ms,
                    call.nest,
                    cancel,
                )
                .map_err(|e| format!("computation.execution.{e:?}"))?;
            checked.derivation(call, result)
        })?;
        let value = claim_closure_json(closure.record())?;
        let domain = artifact_hash_domain(CLAIM_CLOSURE_SCHEMA_FAMILY, SchemaVersion::new(1, 0));
        let path = PublishedArtifactPath::new(format!(
            "claims/{}.bin",
            domain.hash(&value, &[]).to_lower_hex()
        ))
        .map_err(|e| e.to_string())?;
        if cancel.requested_reason().is_some() {
            return Err("computation.execution.Cancelled".into());
        }
        if checked.runtime_context().is_none() {
            return Err("e5.stale_source".into());
        }
        write_published_artifact(&self.directory, &path, &value, &domain, &[])
            .map_err(|e| e.to_string())
    }
}

fn binding(
    checked: &BooleanAlgorithmValidation<'_>,
    consumer: &VerifierPolicy,
    source: &str,
    map: &[(usize, Range<usize>)],
) -> Result<Hash, ExecutionError> {
    let policy =
        mizar_proof::claim::boolean_policy(checked, consumer).map_err(|_| InvalidArtifact)?;
    let fields = J::array([
        J::string(policy.policy_fingerprint().to_lower_hex()),
        J::string(TARGET),
        J::string(BUILD),
        J::string(FLAGS),
        J::string(RUNNER),
        J::string("static;bool:0=false,1=true;read;codec=1"),
        J::string(source),
        J::string(serde_json::to_string(map).map_err(|_| InvalidArtifact)?),
    ]);
    Ok(artifact_hash_domain("mizar-driver/boolean", SchemaVersion::new(1, 0)).hash(&fields, &[]))
}

fn digest(context: Hash, output: &[u8]) -> Hash {
    let mut hash = mizar_session::domain_hasher("mizar-driver/boolean-sidecar/v1");
    hash.update(context.as_bytes()).update(output);
    Hash::from_bytes(*hash.finalize().as_bytes())
}

fn executable(output: &[u8]) -> Result<&[u8], ExecutionError> {
    let end = output.iter().position(|b| *b == 0).ok_or(InvalidArtifact)?;
    let tools = std::str::from_utf8(&output[..end]).map_err(|_| InvalidArtifact)?;
    let elf = &output[end + 1..];
    if !tools.starts_with("cargo ")
        || !tools.contains("\nrustc ")
        || !tools.contains(&format!("host: {TARGET}\n"))
        || !elf.starts_with(b"\x7fELF\x02\x01")
        || elf.get(18..20) != Some(&62u16.to_le_bytes())
    {
        return Err(InvalidArtifact);
    }
    Ok(elf)
}

fn decode(reply: &[u8]) -> Result<bool, ExecutionError> {
    match reply {
        b"1B10" => Ok(false),
        b"1B11" => Ok(true),
        b"1E1F" => Err(SemanticFailure),
        b"1E1M" => Err(MandatoryRejection),
        b"1E1O" => Err(OptionalRejection),
        b"1E1D" => Err(Depth),
        b"1E1T" => Err(Timeout),
        b"1E1P" => Err(UnexpectedPanic),
        _ => Err(Transport),
    }
}

// A scope includes bwrap's monitor and PID-namespace init. Verify the delegated
// cgroup v2 ceilings before launching either the compiler or the producer.
const CHECK_SCOPE: &str = r#"set -eu
read -r group </proc/self/cgroup
dir="/sys/fs/cgroup${group#0::}"
read -r memory <"$dir/memory.max"
read -r swap <"$dir/memory.swap.max"
read -r tasks <"$dir/pids.max"
test "$memory" = "$1" && test "$tasks" = "$2" && test "$swap" = 0 || exit 1
ulimit -c 0
shift 2
exec /usr/bin/bwrap "$@"
"#;

fn sandbox(request: Option<&str>) -> Result<Command, ExecutionError> {
    let (memory, tasks) = if request.is_some() {
        (64 << 20, 3)
    } else {
        (1024 << 20, 64)
    };
    let mut cmd = Command::new("/usr/bin/systemd-run");
    cmd.env_clear()
        .env(
            "XDG_RUNTIME_DIR",
            std::env::var_os("XDG_RUNTIME_DIR").ok_or(Transport)?,
        )
        .current_dir("/")
        .args(["--user", "--scope", "--quiet"])
        .args(["-p", "RuntimeMaxSec=70s", "-p", "MemorySwapMax=0"])
        .arg(format!("--property=MemoryMax={memory}"))
        .arg(format!("--property=TasksMax={tasks}"))
        .args(["/bin/sh", "-c", CHECK_SCOPE, "scope"])
        .args([memory.to_string(), tasks.to_string()])
        .args([
            "--unshare-user",
            "--disable-userns",
            "--assert-userns-disabled",
        ])
        .args(["--unshare-all", "--new-session", "--die-with-parent"])
        .args(["--clearenv", "--cap-drop", "ALL"]);
    if let Some(frame) = request {
        // bwrap consumes fd 0 when copying the authenticated bytes. Rust opens
        // /dev/null at startup to fill vacant standard descriptors.
        cmd.args(["--dev-bind", "/dev/null", "/dev/null"])
            .args(["--perms", "0555", "--file", "0", "/runner"])
            .args(["--remount-ro", "/", "--", "/runner", frame]);
    } else {
        let toolchain = Path::new(env!("CARGO"))
            .parent()
            .and_then(Path::parent)
            .ok_or(Transport)?;
        for path in ["/usr/bin", "/usr/lib", "/usr/lib64", "/usr/libexec/gcc"] {
            cmd.args(["--ro-bind", path, path]);
        }
        cmd.arg("--ro-bind")
            .arg(toolchain)
            .arg("/rust")
            .args(["--symlink", "usr/bin", "/bin"])
            .args(["--symlink", "usr/lib", "/lib"])
            .args(["--symlink", "usr/lib64", "/lib64"])
            .args(["--proc", "/proc", "--dev", "/dev"])
            .args(["--size", "268435456", "--tmpfs", "/work"])
            .args(["--chdir", "/work", "--remount-ro", "/"])
            .args(["--setenv", "HOME", "/work"])
            .args(["--setenv", "TMPDIR", "/work"])
            .args(["--setenv", "PATH", "/rust/bin:/usr/bin"])
            .args(["--setenv", "RUSTFLAGS", FLAGS])
            .arg("--");
    }
    Ok(cmd)
}

fn isolated(
    bytes: &[u8],
    request: Option<&str>,
    timeout_ms: u64,
    cancel: &CancellationSignal,
) -> Result<Vec<u8>, ExecutionError> {
    let start = Instant::now();
    if cancel.requested_reason().is_some() {
        return Err(Cancelled);
    }
    let mut cmd = sandbox(request)?;
    let limit = if request.is_some() {
        4
    } else {
        cmd.args(["/bin/sh", "-c", BUILD, "build", TARGET]);
        MAX_BINARY
    };
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| Transport)?;
    let mut stdin = child.stdin.take().ok_or(Transport)?;
    let stdout = child.stdout.take().ok_or(Transport)?;
    thread::scope(|scope| {
        let write = scope.spawn(move || stdin.write_all(bytes));
        let read = scope.spawn(move || {
            let mut out = Vec::new();
            stdout.take(limit + 1).read_to_end(&mut out).map(|_| out)
        });
        loop {
            let interrupted = if cancel.requested_reason().is_some() {
                Some(Cancelled)
            } else if timeout_ms != 0 && start.elapsed() >= Duration::from_millis(timeout_ms) {
                Some(Timeout)
            } else if start.elapsed() >= Duration::from_secs(60) {
                Some(Resource)
            } else {
                None
            };
            if let Some(reason) = interrupted {
                let _ = child.kill();
                let _ = child.wait();
                return Err(reason);
            }
            let Ok(status) = child.try_wait() else {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Transport);
            };
            if let Some(status) = status {
                if !status.success() {
                    return Err(match status.code() {
                        None | Some(137 | 152) => Resource,
                        _ => Transport,
                    });
                }
                break;
            }
            thread::sleep(Duration::from_millis(1));
        }
        write
            .join()
            .map_err(|_| Transport)?
            .map_err(|_| Transport)?;
        let out = read.join().map_err(|_| Transport)?.map_err(|_| Transport)?;
        if cancel.requested_reason().is_some() {
            return Err(Cancelled);
        }
        if out.len() as u64 > limit {
            return Err(Transport);
        }
        Ok(out)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build(body: &str) -> Vec<u8> {
        let source = format!("fn algorithm(input: &bool) -> bool {{ {body} }}\n{RUNNER}");
        let bytes = isolated(source.as_bytes(), None, 0, &CancellationSignal::default()).unwrap();
        executable(&bytes).unwrap().to_vec()
    }

    #[test]
    fn confined_build_and_runner() {
        let signal = CancellationSignal::default();
        let secret = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        assert!(secret.is_file());
        let read = format!("fn main() {{ print!(\"{{}}\",include_str!({secret:?})); }}");
        assert_eq!(isolated(read.as_bytes(), None, 0, &signal), Err(Transport));
        let program = build(&format!(
            r#"
            assert!(include_str!("Cargo.toml").contains("build = false"));
            assert!(std::fs::read({secret:?}).is_err());
            assert!(std::fs::write("/write", "bad").is_err());
            assert!(std::fs::write("/work/write", "bad").is_err());
            assert!(!std::path::Path::new("/proc").exists());
            assert!(std::env::vars_os().all(|(key, _)| key == "PWD"));
            assert!(std::net::UdpSocket::bind("0.0.0.0:0").unwrap().connect("192.0.2.1:9").is_err());
            assert!(std::process::Command::new("/runner").arg("bad").spawn().is_err());
            assert!(std::thread::Builder::new().spawn(|| ()).is_err());
            *input
        "#
        ));
        assert_eq!(
            isolated(&program, Some("1B09100000001"), 0, &signal).unwrap(),
            b"1B11"
        );
        let mut wrong_target = format!("cargo test\nrustc test\nhost: {TARGET}\n\0").into_bytes();
        let machine = wrong_target.len() + 18;
        wrong_target.extend_from_slice(&program);
        assert_eq!(executable(&wrong_target).unwrap(), program);
        wrong_target[machine] ^= 1;
        assert_eq!(executable(&wrong_target), Err(InvalidArtifact));
    }

    #[test]
    fn sandbox_exhaustion_and_build_descendant_teardown() {
        use std::io::BufRead;
        let program = build(
            r#"
            let bytes = vec![1u8; 96 << 20];
            std::hint::black_box(&bytes);
            true
        "#,
        );
        assert_eq!(
            isolated(
                &program,
                Some("1B09100000400"),
                0,
                &CancellationSignal::default()
            ),
            Err(Resource)
        );

        // Fill beyond the build scratch ceiling, then interrupt a live compiler
        // child blocked reading a source pipe in the same build namespace.
        let mut child = sandbox(None)
            .unwrap()
            .args([
                "/bin/sh",
                "-ec",
                r#"
            fallocate -l 4096 control
            if fallocate -l 268435457 excess; then exit 1; fi
            mkfifo pipe
            rustc --edition=2024 - <pipe &
            compiler=$!
            exec 3>pipe
            kill -0 "$compiler"
            echo ready
            wait "$compiler"
        "#,
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let mut ready = String::new();
        let mut stdout = std::io::BufReader::new(child.stdout.take().unwrap());
        stdout.read_line(&mut ready).unwrap();
        assert_eq!(ready, "ready\n");
        let group = std::fs::read_to_string(format!("/proc/{}/cgroup", child.id())).unwrap();
        let events = format!(
            "/sys/fs/cgroup{}/cgroup.events",
            group.trim().strip_prefix("0::").unwrap()
        );
        assert!(
            std::fs::read_to_string(&events)
                .unwrap()
                .contains("populated 1")
        );
        child.kill().unwrap();
        child.wait().unwrap();
        assert_eq!(stdout.read_to_end(&mut Vec::new()).unwrap(), 0);
        // Last-FD close precedes the kernel's asynchronous cgroup departure.
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            match std::fs::read_to_string(&events) {
                Ok(state) if state.contains("populated 0") => break,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => break,
                state => assert!(Instant::now() < deadline, "build scope survived: {state:?}"),
            }
            thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn exact_boolean_protocol_and_non_normal_outcomes() {
        let signal = CancellationSignal::default();
        let executable = build(
            r#"
            if *input { panic_any(Stop::Failure); }
            panic_any(Stop::Mandatory)
        "#,
        );
        for frame in [
            "",
            "2B09000000001",
            "1X09000000001",
            "1B08000000001",
            "1B09200000001",
            "1B0910000000",
            "1B09100000001x",
            "1B090+0000001",
        ] {
            assert_eq!(
                decode(&isolated(&executable, Some(frame), 0, &signal).unwrap()),
                Err(Transport)
            );
        }
        assert_eq!(decode(b"1E1O"), Err(OptionalRejection));
        assert_eq!(decode(b"1E1T"), Err(Timeout));
        for frame in ["", "1B1", "1B11x", "2B11", "1B21", "1X10", "1B12", "1E1X"] {
            assert_eq!(decode(frame.as_bytes()), Err(Transport));
        }
        for (frame, expected) in [
            ("1B09100000000", SemanticFailure),
            ("1B09000000000", MandatoryRejection),
        ] {
            assert_eq!(
                decode(&isolated(&executable, Some(frame), 0, &signal).unwrap()),
                Err(expected)
            );
        }
        let panic = build(r#"if *input {panic!("unexpected")} print!("extra"); false"#);
        assert_eq!(
            decode(&isolated(&panic, Some("1B09100000001"), 0, &signal).unwrap()),
            Err(UnexpectedPanic)
        );
        assert_eq!(
            isolated(&panic, Some("1B09000000001"), 0, &signal),
            Err(Transport)
        );
    }

    #[test]
    fn root_callbacks_mandatory_checks_and_rust_helpers() {
        let signal = CancellationSignal::default();
        let executable = build(
            r#"
            fn helper(b: bool) -> bool { b }
            fn callback() -> bool { enter(|| helper(true)) }
            fn mandatory() -> bool { enter(callback) }
            if *input { mandatory() && mandatory() } else { helper(false) }
        "#,
        );
        for (frame, result) in [
            ("1B09000000001", Ok(false)),
            ("1B09100000001", Err(Depth)),
            ("1B09100000002", Err(Depth)),
            ("1B09100000003", Ok(true)),
            ("1B09100000000", Ok(true)),
        ] {
            assert_eq!(
                decode(&isolated(&executable, Some(frame), 0, &signal).unwrap()),
                result
            );
        }

        // Each child fits by itself. Resetting the clock per entry would
        // incorrectly let the second child finish with a normal value.
        let timed = build(
            r#"
            fn wait(b: &bool) -> bool {
                std::thread::sleep(std::time::Duration::from_millis(200));
                *b
            }
            invoke(wait, &invoke(wait, input))
        "#,
        );
        let frame = Some("1B09100000002");
        assert_eq!(
            decode(&isolated(&timed, frame, 0, &signal).unwrap()),
            Ok(true)
        );
        assert_eq!(isolated(&timed, frame, 300, &signal), Err(Timeout));
    }

    #[test]
    fn timeout_and_cancellation_cannot_return_partial_output() {
        let executable = build(
            r#"use std::io::Write; print!("1B11"); std::io::stdout().flush().unwrap();
            loop { std::thread::park(); }"#,
        );
        let cancel = CancellationSignal::default();
        let frame = Some("1B09100000400");
        assert_eq!(isolated(&executable, frame, 250, &cancel), Err(Timeout));
        thread::scope(|scope| {
            let running = scope.spawn(|| isolated(&executable, frame, 0, &cancel));
            thread::sleep(Duration::from_millis(250));
            cancel.request(mizar_build::cancel::CancellationReason::ExplicitRequest);
            assert_eq!(running.join().unwrap(), Err(Cancelled));
        });
        assert_eq!(isolated(b"unused", None, 0, &cancel), Err(Cancelled));
    }
}
