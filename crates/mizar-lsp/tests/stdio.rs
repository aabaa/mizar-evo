use std::{
    ffi::OsString,
    fs,
    io::{self, BufRead, BufReader, Read, Write},
    path::PathBuf,
    process::{Child, ChildStdin, Command, ExitStatus, Stdio},
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc::{self, Receiver},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use serde_json::{Value, json};

static NEXT_WORKSPACE: AtomicU64 = AtomicU64::new(0);
const TIMEOUT: Duration = Duration::from_secs(5);

struct Process {
    root: PathBuf,
    child: Child,
    input: Option<ChildStdin>,
    responses: Receiver<io::Result<Value>>,
    reader: Option<JoinHandle<()>>,
    errors: Option<JoinHandle<Vec<u8>>>,
}

impl Process {
    fn new(args: &[OsString], broken_io: bool) -> Self {
        let root = std::env::temp_dir().join(format!(
            "mizar-lsp-stdio-{}-{}",
            std::process::id(),
            NEXT_WORKSPACE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(
            root.join("mizar.toml"),
            "[package]\nname = \"editor\"\nversion = \"0.1.0\"\nedition = \"2025\"\n",
        )
        .unwrap();
        fs::write(
            root.join("src/Unicode.miz"),
            "\u{feff}:: 雪😀\r\ndefinition\r\nend;\r\n",
        )
        .unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_mizar"));
        command.args(args).current_dir(&root).stdin(Stdio::piped());
        if broken_io {
            command.stdout(
                fs::OpenOptions::new()
                    .write(true)
                    .open("/dev/full")
                    .unwrap(),
            );
            command.stderr(
                fs::OpenOptions::new()
                    .write(true)
                    .open("/dev/full")
                    .unwrap(),
            );
        } else {
            command.stdout(Stdio::piped()).stderr(Stdio::piped());
        }
        let mut child = command.spawn().unwrap();
        let input = child.stdin.take();
        let output = child.stdout.take();
        let error = child.stderr.take();
        let (sender, responses) = mpsc::channel();
        let reader = thread::spawn(move || {
            if let Some(output) = output {
                let mut output = BufReader::new(output);
                loop {
                    let mut header = String::new();
                    let response = (|| {
                        if output.read_line(&mut header)? == 0 {
                            return Ok(None);
                        }
                        let length = header
                            .strip_prefix("Content-Length: ")
                            .and_then(|value| value.strip_suffix("\r\n"))
                            .and_then(|value| value.parse::<usize>().ok())
                            .ok_or_else(|| io::Error::other("non-protocol stdout"))?;
                        let mut separator = String::new();
                        output.read_line(&mut separator)?;
                        if separator != "\r\n" {
                            return Err(io::Error::other("invalid output framing"));
                        }
                        let mut body = vec![0; length];
                        output.read_exact(&mut body)?;
                        serde_json::from_slice::<Value>(&body)
                            .map(Some)
                            .map_err(io::Error::other)
                    })();
                    match response {
                        Ok(None) => break,
                        Ok(Some(value)) => {
                            if sender.send(Ok(value)).is_err() {
                                break;
                            }
                        }
                        Err(error) => {
                            let _ = sender.send(Err(error));
                            break;
                        }
                    }
                }
            }
        });
        let errors = thread::spawn(move || {
            let mut bytes = Vec::new();
            if let Some(mut error) = error {
                error.read_to_end(&mut bytes).unwrap();
            }
            bytes
        });
        Self {
            root,
            child,
            input,
            responses,
            reader: Some(reader),
            errors: Some(errors),
        }
    }

    fn send(&mut self, bytes: &[u8]) {
        self.input.as_mut().unwrap().write_all(bytes).unwrap();
        self.input.as_mut().unwrap().flush().unwrap();
    }

    fn response(&self) -> Value {
        self.responses
            .recv_timeout(TIMEOUT)
            .expect("reply while stdin remains open")
            .unwrap()
    }

    #[cfg(target_os = "linux")]
    fn native() -> Self {
        let process = Self::new(&["lsp".into()], false);
        fs::write(
            process.root.join("mizar.pkg"),
            "[package]\nname = \"editor\"\nversion = \"0.1.0\"\n",
        )
        .unwrap();
        fs::write(process.root.join("mizar.lock"), "schema_version = 1\n[[package]]\nname = \"editor\"\nversion = \"0.1.0\"\nsource = { kind = \"workspace\", path = \".\" }\ndependencies = []\n").unwrap();
        process
    }

    #[cfg(target_os = "linux")]
    fn initialize(&mut self, root: Value) {
        self.send(&frame(json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"processId":null,"rootUri":root,"capabilities":{}}})));
        assert_eq!(self.response()["id"], 1);
    }

    #[cfg(target_os = "linux")]
    fn assert_silent(&self) {
        let response = self.responses.recv_timeout(Duration::from_millis(800));
        assert!(
            matches!(response, Err(mpsc::RecvTimeoutError::Timeout)),
            "unexpected response: {response:?}"
        );
    }

    #[cfg(target_os = "linux")]
    fn shutdown(mut self) {
        self.send(&frame(
            json!({"jsonrpc":"2.0","id":99,"method":"shutdown","params":null}),
        ));
        assert_eq!(
            self.response(),
            json!({"jsonrpc":"2.0","id":99,"result":null})
        );
        self.send(&frame(json!({"jsonrpc":"2.0","method":"exit"})));
        let (status, responses, errors) = self.finish();
        assert_eq!(status.code(), Some(0));
        assert!(responses.is_empty());
        assert!(errors.is_empty());
    }

    fn finish(mut self) -> (ExitStatus, Vec<Value>, Vec<u8>) {
        self.input.take();
        let deadline = Instant::now() + TIMEOUT;
        let status = loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                break status;
            }
            assert!(Instant::now() < deadline, "process did not exit");
            thread::sleep(Duration::from_millis(10));
        };
        self.reader.take().unwrap().join().unwrap();
        let responses = self.responses.try_iter().map(Result::unwrap).collect();
        let errors = self.errors.take().unwrap().join().unwrap();
        (status, responses, errors)
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        self.input.take();
        let _ = self.child.kill();
        let _ = self.child.wait();
        if let Some(reader) = self.reader.take() {
            let _ = reader.join();
        }
        if let Some(errors) = self.errors.take() {
            let _ = errors.join();
        }
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn frame(message: Value) -> Vec<u8> {
    let body = serde_json::to_vec(&message).unwrap();
    let mut bytes = format!("Content-Length: {}\r\n\r\n", body.len()).into_bytes();
    bytes.extend(body);
    bytes
}

#[cfg(target_os = "linux")]
#[test]
fn native_stdio_publishes_editor_frontend_errors_and_clean_clearing_while_idle() {
    let mut process = Process::native();
    let uri = format!("file://{}", process.root.join("src/Unicode.miz").display());
    let clean = fs::read_to_string(process.root.join("src/Unicode.miz")).unwrap();
    process.initialize(json!(format!("file://{}", process.root.display())));
    process.send(&frame(json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":uri,"languageId":"mizar","version":7,"text":"\u{feff}:: 雪😀\r\n::=🦀=::end\r\n"}}})));
    // The block comment before `end` occupies eight UTF-16 units, ten bytes.
    assert_eq!(
        process.response(),
        json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":uri,"version":7,"diagnostics":[
            {"range":{"start":{"line":1,"character":8},"end":{"line":1,"character":11}},"code":"E0033","message":"unmatched `end` in lexical scope skeleton","severity":1},
            {"range":{"start":{"line":1,"character":8},"end":{"line":1,"character":11}},"code":"E0052","message":"`end` has no matching block opener","severity":1}
        ]}})
    );
    assert!(process.child.try_wait().unwrap().is_none());
    process.send(&frame(json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{"textDocument":{"uri":uri,"version":8},"contentChanges":[{"text":clean}]}})));
    assert_eq!(
        process.response(),
        json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":uri,"version":8,"diagnostics":[]}})
    );
    process.shutdown();
}

#[cfg(target_os = "linux")]
#[test]
fn native_stdio_export_terminator_edit_and_explanation_share_publication() {
    let mut process = Process::native();
    let uri = format!("file://{}", process.root.join("src/Unicode.miz").display());
    let text = "\u{feff}:: 前置\r\nexport Std ::=😀=:: definition end;\r\n";
    let request = |process: &mut Process, id: u32, method: &str, params: &Value| {
        process.send(&frame(
            json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}),
        ));
        let response = process.response();
        assert_eq!(response["id"], id, "{response}");
        response
    };
    let root = format!("file://{}", process.root.display());
    let initialized = request(
        &mut process,
        1,
        "initialize",
        &json!({
            "processId":null,"rootUri":root,
            "capabilities":{"textDocument":{"codeAction":{"dataSupport":true,
                "resolveSupport":{"properties":["edit","command"]}}}}
        }),
    );
    let capabilities = &initialized["result"]["capabilities"];
    assert_eq!(capabilities["codeActionProvider"]["resolveProvider"], true);
    assert!(capabilities.get("executeCommandProvider").is_none());
    let open = json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{
        "textDocument":{"uri":uri,"languageId":"mizar","version":7,"text":text}
    }});
    let mut clean = open.clone();
    clean["params"]["textDocument"]["version"] = json!(6);
    clean["params"]["textDocument"]["text"] = json!("definition end;");
    process.send(&frame(clean));
    assert_eq!(process.response()["params"]["diagnostics"], json!([]));
    process.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{
            "textDocument":{"uri":uri,"version":7},"contentChanges":[{"text":text}]
        }}),
    ));
    let publication = process.response();
    assert_eq!(publication["method"], "textDocument/publishDiagnostics");
    assert_eq!(publication["params"]["uri"], uri);
    assert_eq!(publication["params"]["version"], 7);
    let diagnostic = &publication["params"]["diagnostics"][0];
    assert_eq!(diagnostic["code"], "E0041", "{publication}");
    let start = json!({"line":1,"character":20});
    assert_eq!(
        diagnostic["range"],
        json!({"start":start,"end":{"line":1,"character":30}})
    );
    let selection = json!({
        "textDocument":{"uri":uri},"range":diagnostic["range"],
        "context":{"diagnostics":[diagnostic],"only":["quickfix"]}
    });
    let actions = request(&mut process, 2, "textDocument/codeAction", &selection);
    assert_eq!(actions["result"].as_array().unwrap().len(), 1, "{actions}");
    let action = &actions["result"][0];
    assert_eq!(action["kind"], "quickfix");
    assert!(action.get("edit").is_none() && action.get("command").is_none());
    assert_eq!(action["data"]["snapshot"], diagnostic["data"]["snapshot"]);
    assert_eq!(action["data"]["id"], diagnostic["data"]["id"]);
    let initial = request(&mut process, 3, "codeAction/resolve", action);
    assert!(initial["result"].get("command").is_none());
    let mut wrong_source = action.clone();
    wrong_source["data"]["uri"] = json!(format!("{root}/src/Other.miz"));
    assert_eq!(
        request(&mut process, 4, "codeAction/resolve", &wrong_source)["error"]["code"],
        -32801
    );

    let query =
        json!({"snapshot":diagnostic["data"]["snapshot"],"diagnosticId":diagnostic["data"]["id"]});
    let explanation = request(&mut process, 5, "mizar/explain", &query);
    let context = &explanation["result"];
    assert_eq!(context["status"], "available");
    assert_eq!(context["freshness"], "current");
    assert_eq!(context["snapshot"], query["snapshot"]);
    assert_eq!(
        context["locations"],
        json!([{"uri":uri,"version":7,"range":diagnostic["range"]}])
    );
    let payload = &context["payload"];
    assert_eq!(payload["format"], "structured_text");
    assert_eq!(payload["truncated"], false);
    assert_eq!(payload["summaryHash"].as_str().unwrap().len(), 64);
    let expected = json!({"category":"syntax.missing_semicolon","site":"export-before-item",
        "expected":";","insertion_offset":":: 前置\nexport Std ::=😀=:: ".len()});
    assert_eq!(payload["text"], format!("{expected}\n"));

    process.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/didClose","params":{
            "textDocument":{"uri":uri}
        }}),
    ));
    let mut retained = context.clone();
    retained["freshness"] = json!("stale_artifact");
    assert_eq!(
        request(&mut process, 6, "mizar/explain", &query)["result"],
        retained
    );
    process.send(&frame(open));
    let reopened = process.response();
    assert_eq!(reopened["params"]["diagnostics"][0]["code"], "E0041");
    assert_eq!(
        request(&mut process, 7, "codeAction/resolve", action)["error"]["code"],
        -32801
    );
    let fresh = request(&mut process, 8, "textDocument/codeAction", &selection);
    let current = &fresh["result"][0];
    assert_ne!(
        current["data"]["publication"],
        action["data"]["publication"]
    );
    let resolved = request(&mut process, 9, "codeAction/resolve", current);
    assert_eq!(resolved["result"]["edit"], initial["result"]["edit"]);
    assert!(resolved["result"].get("command").is_none());
    assert_eq!(
        resolved["result"]["edit"],
        json!({"documentChanges":[{
            "textDocument":{"uri":uri,"version":7},
            "edits":[{"range":{"start":start,"end":start},"newText":";"}]
        }]})
    );

    // Only the client applies the returned insertion.
    let mut corrected = text.to_owned();
    let insertion = &resolved["result"]["edit"]["documentChanges"][0]["edits"][0];
    corrected.insert_str(
        text.find("definition").unwrap(),
        insertion["newText"].as_str().unwrap(),
    );
    process.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{
            "textDocument":{"uri":uri,"version":8},"contentChanges":[{"text":corrected}]
        }}),
    ));
    assert_eq!(
        process.response(),
        json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics",
        "params":{"uri":uri,"version":8,"diagnostics":[]}})
    );
    assert_eq!(
        request(&mut process, 10, "codeAction/resolve", current)["error"]["code"],
        -32801
    );
    assert_eq!(
        request(&mut process, 11, "textDocument/codeAction", &selection)["result"],
        json!([])
    );
    assert_eq!(
        request(&mut process, 12, "mizar/explain", &query)["result"]["status"],
        "stale_handle"
    );
    process.shutdown();
}

#[cfg(target_os = "linux")]
#[test]
fn native_stdio_import_edits_match_fresh_diagnostics() {
    let mut editor = Process::native();
    let root = format!("file://{}", editor.root.display());
    let main = format!("{root}/src/Unicode.miz");
    let prism = format!("{root}/src/prism.miz");
    // Only the open dependency supplies the notation used by the theorem.
    fs::write(editor.root.join("src/prism.miz"), ":: on disk\n").unwrap();
    let notation =
        "definition\nlet x, y be set;\npublic func Lens: x refract y -> set equals x;\nend;\n";
    let open = |process: &mut Process, version, text: &str| {
        process.initialize(json!(root));
        for (uri, version, text) in [(&prism, 9, notation), (&main, version, text)] {
            process.send(&frame(
                json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{
                    "textDocument":{"uri":uri,"languageId":"mizar","version":version,"text":text}
                }}),
            ));
        }
    };
    let missing_label = "theorem ::=🔭=:: ";
    let missing_ref = "theorem Bend: u refract v = u ::=🔭=:: by ";
    for (version, line, error) in [
        (
            1,
            format!("{missing_label}: u refract v = u;"),
            Some((missing_label, "E0047", "expected theorem label")),
        ),
        (
            2,
            format!("{missing_ref};"),
            Some((missing_ref, "E0049", "expected reference after `by`")),
        ),
        (3, "theorem Bend: u refract v = u;".to_owned(), None),
    ] {
        let text = format!("import editor.prism;\r\n{line}\r\n");
        if version == 1 {
            open(&mut editor, version, &text);
        } else {
            editor.send(&frame(
                json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{
                    "textDocument":{"uri":main,"version":version},"contentChanges":[{"text":text}]
                }}),
            ));
        }
        let actual = [editor.response(), editor.response()];
        println!("editor {version} {}", json!(actual));
        let diagnostics = error.map(|(prefix, code, message)| {
            let start = prefix.encode_utf16().count();
            json!({"code":code,"message":message,"severity":1,"range":{
                "start":{"line":1,"character":start},"end":{"line":1,"character":start+1}
            }})
        });
        assert_eq!(
            actual,
            [
                json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{
                    "uri":main,"version":version,"diagnostics":diagnostics.as_slice()
                }}),
                json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{
                    "uri":prism,"version":9,"diagnostics":[]
                }}),
            ]
        );
        if version > 1 {
            let mut fresh = Process::new(&["lsp".into()], false);
            open(&mut fresh, version, &text);
            let clean = [fresh.response(), fresh.response()];
            println!("fresh {version} {}", json!(clean));
            assert_eq!(actual, clean);
            fresh.shutdown();
        }
    }
    editor.shutdown();
}

#[cfg(target_os = "linux")]
#[test]
fn native_stdio_publishes_each_open_member_with_transitive_normal_dependencies() {
    let mut process = Process::native();
    fs::write(
        process.root.join("mizar.workspace"),
        "[workspace]\nmembers = [\"alpha\", \"beta\", \"gamma\", \"devonly\"]\n",
    )
    .unwrap();
    let mut lock = String::from("schema_version = 1\n");
    for (name, dependency) in [
        ("alpha", Some("beta")),
        ("beta", Some("gamma")),
        ("gamma", None),
        ("devonly", None),
    ] {
        let member = process.root.join(name);
        fs::create_dir_all(member.join("src")).unwrap();
        fs::write(member.join("src/main.miz"), "definition\nend;\n").unwrap();
        let mut manifest = format!("[package]\nname = {name:?}\nversion = \"0.1.0\"\n");
        let mut dependencies = Vec::new();
        if let Some(dependency) = dependency {
            manifest.push_str(&format!("[dependencies]\n{dependency} = \"0.1.0\"\n"));
            dependencies.push(format!("{{ name = {dependency:?}, version = \"0.1.0\" }}"));
        }
        if name == "alpha" {
            manifest.push_str("[dev-dependencies]\ndevonly = \"0.1.0\"\n");
            dependencies.push("{ name = \"devonly\", version = \"0.1.0\" }".into());
        }
        fs::write(member.join("mizar.pkg"), manifest).unwrap();
        lock.push_str(&format!("[[package]]\nname = {name:?}\nversion = \"0.1.0\"\nsource = {{ kind = \"workspace\", path = {name:?} }}\ndependencies = [{}]\n", dependencies.join(", ")));
    }
    // Preserve unused registry lock metadata without making it a manifest dependency.
    lock.push_str("[[package]]\nname = \"unused\"\nversion = \"1.0.0\"\nsource = { kind = \"registry\", registry = \"default\", checksum = \"sha256:unused\" }\ndependencies = []\n");
    fs::write(process.root.join("mizar.lock"), lock).unwrap();
    process.initialize(json!(format!("file://{}", process.root.display())));
    let alpha = format!(
        "file://{}",
        process.root.join("alpha/src/main.miz").display()
    );
    let gamma = format!(
        "file://{}",
        process.root.join("gamma/src/main.miz").display()
    );
    fs::write(process.root.join("gamma/src/main.miz"), "end;\n").unwrap();
    for (uri, version, text) in [(&alpha, 3, "end;\n"), (&gamma, 9, "definition\nend;\n")] {
        process.send(&frame(json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":uri,"languageId":"mizar","version":version,"text":text}}})));
    }
    // Uncaptured closed members cannot authorize clean clearing for this all-Open profile.
    process.assert_silent();
    let beta = format!(
        "file://{}",
        process.root.join("beta/src/main.miz").display()
    );
    let devonly = format!(
        "file://{}",
        process.root.join("devonly/src/main.miz").display()
    );
    for (uri, version) in [(&beta, 4), (&devonly, 5)] {
        process.send(&frame(json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":uri,"languageId":"mizar","version":version,"text":"definition\nend;\n"}}})));
    }
    for (uri, version, codes) in [
        (&alpha, 3, vec!["E0033", "E0052"]),
        (&beta, 4, vec![]),
        (&devonly, 5, vec![]),
        (&gamma, 9, vec![]),
    ] {
        let diagnostics = process.response();
        assert_eq!(diagnostics["method"], "textDocument/publishDiagnostics");
        assert_eq!(diagnostics["params"]["uri"], *uri);
        assert_eq!(diagnostics["params"]["version"], version);
        assert_eq!(
            diagnostics["params"]["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .map(|diagnostic| diagnostic["code"].as_str().unwrap())
                .collect::<Vec<_>>(),
            codes
        );
    }
    process.shutdown();
}

#[cfg(target_os = "linux")]
#[test]
fn native_stdio_coalesces_edits_and_reacquires_metadata_only_on_accepted_events() {
    let mut process = Process::native();
    let uri = format!("file://{}", process.root.join("src/Unicode.miz").display());
    process.initialize(json!(format!("file://{}", process.root.display())));
    process.send(&frame(json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":uri,"languageId":"mizar","version":1,"text":"end;\n"}}})));
    for version in 2..=8 {
        process.send(&frame(json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{"textDocument":{"uri":uri,"version":version},"contentChanges":[{"text":"end;\n"}]}})));
    }
    let latest = process.response();
    assert_eq!(latest["method"], "textDocument/publishDiagnostics");
    assert_eq!(latest["params"]["version"], 8);
    assert_eq!(latest["params"]["diagnostics"].as_array().unwrap().len(), 2);
    for message in [
        json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{"textDocument":{"uri":uri,"version":7},"contentChanges":[{"text":"definition\nend;\n"}]}}),
        json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{"textDocument":{"uri":uri,"version":8},"contentChanges":[{"text":"definition\nend;\n"}]}}),
        json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{"textDocument":{"uri":uri,"version":9},"contentChanges":[{"text":12}]}}),
        json!({"jsonrpc":"2.0","method":"textDocument/didSave","params":{"textDocument":{"uri":uri}}}),
        json!({"jsonrpc":"2.0","method":"workspace/didChangeConfiguration","params":{"settings":{"mizar":{"quietPeriod":0}}}}),
    ] {
        process.send(&frame(message));
    }
    process.assert_silent();
    // Reopen at the same version; the new incarnation gets its own clean cohort.
    process.send(&frame(json!({"jsonrpc":"2.0","method":"textDocument/didClose","params":{"textDocument":{"uri":uri}}})));
    process.send(&frame(json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":uri,"languageId":"mizar","version":8,"text":"definition\nend;\n"}}})));
    assert_eq!(
        process.response(),
        json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":uri,"version":8,"diagnostics":[]}})
    );
    let manifest = fs::read(process.root.join("mizar.pkg")).unwrap();
    fs::write(process.root.join("mizar.pkg"), "[package").unwrap();
    process.send(&frame(json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{"textDocument":{"uri":uri,"version":9},"contentChanges":[{"text":"end;\n"}]}})));
    process.assert_silent();
    fs::write(process.root.join("mizar.pkg"), manifest).unwrap();
    for method in ["textDocument/didSave", "workspace/didChangeConfiguration"] {
        process.send(&frame(json!({"jsonrpc":"2.0","method":method,"params":{"textDocument":{"uri":uri},"settings":{}}})));
    }
    process.assert_silent();
    process.send(&frame(json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{"textDocument":{"uri":uri,"version":10},"contentChanges":[{"text":"definition\nend;\n"}]}})));
    assert_eq!(
        process.response(),
        json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":uri,"version":10,"diagnostics":[]}})
    );
    // Queued ignored traffic still permits actual native task progress, with no wall-clock timing oracle.
    let mut input = frame(
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"processId":null,"rootUri":format!("file://{}", process.root.display()),"capabilities":{}}}),
    );
    input.extend(frame(json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":uri,"languageId":"mizar","version":11,"text":"definition\nend;\n"}}})));
    for _ in 0..128 {
        input.extend(frame(json!({"jsonrpc":"2.0","method":"workspace/didChangeConfiguration","params":{"settings":{}}})));
    }
    input.extend(frame(
        json!({"jsonrpc":"2.0","id":99,"method":"shutdown","params":null}),
    ));
    input.extend(frame(json!({"jsonrpc":"2.0","method":"exit"})));
    let tick = AtomicU64::new(0);
    let start = Instant::now();
    let mut server = mizar_lsp::Server::default()
        .with_nonterminal_build_bridge(mizar_driver::request::BuildLaneId::new(1), move || {
            start + Duration::from_millis(tick.fetch_add(301, Ordering::Relaxed))
        });
    let mut output = Vec::new();
    assert_eq!(
        server.serve(io::Cursor::new(input), &mut output).unwrap(),
        0
    );
    let expected = frame(
        json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":uri,"version":11,"diagnostics":[]}}),
    );
    assert!(
        output
            .windows(expected.len())
            .any(|bytes| bytes == expected)
    );
    process.shutdown();
}

#[cfg(target_os = "linux")]
#[test]
fn native_stdio_acquisition_failures_stay_responsive_and_viable_edits_recover() {
    for failure in [
        "null_root",
        "invalid_root",
        "non_file_root",
        "missing_manifest",
        "malformed_manifest",
        "missing_lock",
        "malformed_lock",
        "missing_source",
        "registry",
        "unmappable_open",
    ] {
        let mut process = Process::native();
        let manifest = fs::read(process.root.join("mizar.pkg")).unwrap();
        let lock = fs::read_to_string(process.root.join("mizar.lock")).unwrap();
        let source = fs::read(process.root.join("src/Unicode.miz")).unwrap();
        let uri = format!("file://{}", process.root.join("src/Unicode.miz").display());
        let root = match failure {
            "null_root" => Value::Null,
            "invalid_root" => json!("file:///%GG"),
            "non_file_root" => json!("untitled:workspace"),
            _ => json!(format!("file://{}", process.root.display())),
        };
        match failure {
            "missing_manifest" => fs::remove_file(process.root.join("mizar.pkg")).unwrap(),
            "malformed_manifest" => fs::write(process.root.join("mizar.pkg"), "[package").unwrap(),
            "missing_lock" => fs::remove_file(process.root.join("mizar.lock")).unwrap(),
            "malformed_lock" => {
                fs::write(process.root.join("mizar.lock"), "schema_version = [").unwrap()
            }
            "missing_source" => fs::remove_file(process.root.join("src/Unicode.miz")).unwrap(),
            "registry" => {
                fs::write(process.root.join("mizar.pkg"), "[package]\nname = \"editor\"\nversion = \"0.1.0\"\n[dependencies]\ndep = \"1.0.0\"\n").unwrap();
                fs::write(process.root.join("mizar.lock"), format!("{}[[package]]\nname = \"dep\"\nversion = \"1.0.0\"\nsource = {{ kind = \"registry\", registry = \"default\", checksum = \"sha256:dep\" }}\ndependencies = []\n", lock.replace("dependencies = []", "dependencies = [{ name = \"dep\", version = \"1.0.0\" }]"))).unwrap();
            }
            _ => {}
        }
        process.initialize(root);
        process.send(&frame(json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":uri,"languageId":"mizar","version":1,"text":"end;\n"}}})));
        if failure == "unmappable_open" {
            process.send(&frame(json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":"untitled:other","languageId":"mizar","version":1,"text":"end;\n"}}})));
        }
        process.send(&frame(json!({"jsonrpc":"2.0","id":2,"method":"textDocument/hover","params":{"textDocument":{"uri":uri},"position":{"line":0,"character":0}}})));
        assert_eq!(
            process.response(),
            json!({"jsonrpc":"2.0","id":2,"result":null}),
            "{failure}"
        );
        process.assert_silent();
        if !matches!(failure, "null_root" | "invalid_root" | "non_file_root") {
            fs::write(process.root.join("mizar.pkg"), manifest).unwrap();
            fs::write(process.root.join("mizar.lock"), lock).unwrap();
            fs::write(process.root.join("src/Unicode.miz"), source).unwrap();
            if failure == "unmappable_open" {
                process.send(&frame(json!({"jsonrpc":"2.0","method":"textDocument/didClose","params":{"textDocument":{"uri":"untitled:other"}}})));
            }
            process.send(&frame(json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{"textDocument":{"uri":uri,"version":2},"contentChanges":[{"text":"definition\nend;\n"}]}})));
            assert_eq!(
                process.response(),
                json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":uri,"version":2,"diagnostics":[]}}),
                "{failure}"
            );
        }
        process.shutdown();
    }
}

#[cfg(target_os = "linux")]
#[test]
fn native_stdio_terminal_traffic_discards_work_and_exits_with_partial_header_open() {
    // Actual running-task cancellation remains covered by checkpoint-controlled bridge tests.
    for shutdown in [false, true] {
        for published in [false, true] {
            let mut process = Process::native();
            let uri = format!("file://{}", process.root.join("src/Unicode.miz").display());
            process.initialize(json!(format!("file://{}", process.root.display())));
            let open = json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":uri,"languageId":"mizar","version":1,"text":"end;\n"}}});
            let mut bytes = if published {
                process.send(&frame(open));
                assert_eq!(process.response()["params"]["version"], 1);
                frame(
                    json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{"textDocument":{"uri":uri,"version":2},"contentChanges":[{"text":"end;\n"}]}}),
                )
            } else {
                frame(open)
            };
            if shutdown {
                bytes.extend(frame(
                    json!({"jsonrpc":"2.0","id":2,"method":"shutdown","params":null}),
                ));
                process.send(&bytes);
                assert_eq!(
                    process.response(),
                    json!({"jsonrpc":"2.0","id":2,"result":null})
                );
                bytes.clear();
            }
            bytes.extend(frame(json!({"jsonrpc":"2.0","method":"exit"})));
            bytes.extend_from_slice(b"Content-Len");
            process.send(&bytes);
            let deadline = Instant::now() + TIMEOUT;
            while process.child.try_wait().unwrap().is_none() {
                assert!(Instant::now() < deadline, "exit required closing stdin");
                thread::sleep(Duration::from_millis(10));
            }
            assert!(process.input.is_some());
            let (status, responses, errors) = process.finish();
            assert_eq!(status.code(), Some(if shutdown { 0 } else { 1 }));
            assert!(responses.is_empty());
            assert!(errors.is_empty());
        }
    }
}

#[test]
fn interactive_stdio_preserves_lifecycle_and_silent_unicode_document_notifications() {
    let mut process = Process::new(&["lsp".into()], false);
    let uri = format!("file://{}", process.root.join("src/Unicode.miz").display());
    let text = fs::read_to_string(process.root.join("src/Unicode.miz")).unwrap();
    process.send(&frame(json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"processId":null,"rootUri":format!("file://{}", process.root.display()),"capabilities":{}}})));
    assert_eq!(
        process.response(),
        json!({"jsonrpc":"2.0","id":1,"result":{"capabilities":{"positionEncoding":"utf-16","experimental":{"mizarNonRangeDiagnostics":{"version":1}},"hoverProvider":true,"definitionProvider":true,"referencesProvider":true,"documentSymbolProvider":true,"completionProvider":{"triggerCharacters":["."]},"codeActionProvider":{"codeActionKinds":["quickfix"],"resolveProvider":true},"semanticTokensProvider":{"legend":{"tokenTypes":["keyword","operator","number","comment"],"tokenModifiers":[]},"full":true},"textDocumentSync":{"openClose":true,"change":1}}}})
    );
    for message in [
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":uri,"languageId":"mizar","version":0,"text":text}}}),
        json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{"textDocument":{"uri":uri,"version":1},"contentChanges":[{"text":"\u{feff}:: 雪😀 edited\r\ndefinition\r\nend;\r\n"}]}}),
        json!({"jsonrpc":"2.0","id":4,"method":"textDocument/semanticTokens/full","params":{"textDocument":{"uri":uri}}}),
        json!({"jsonrpc":"2.0","id":3,"method":"textDocument/hover","params":{"textDocument":{"uri":uri},"position":{"line":1,"character":0}}}),
        json!({"jsonrpc":"2.0","method":"textDocument/definition","params":{"textDocument":{"uri":uri},"position":{"line":1,"character":0}}}),
        json!({"jsonrpc":"2.0","id":5,"method":"textDocument/definition","params":{"textDocument":{"uri":uri},"position":{"line":1,"character":0}}}),
        json!({"jsonrpc":"2.0","id":6,"method":"textDocument/definition","params":{"textDocument":{"uri":uri},"position":{"line":1,"character":-1}}}),
        json!({"jsonrpc":"2.0","method":"$/cancelRequest","params":{"id":99}}),
        json!({"jsonrpc":"2.0","method":"textDocument/didClose","params":{"textDocument":{"uri":uri}}}),
        json!({"jsonrpc":"2.0","id":2,"method":"shutdown","params":null}),
    ] {
        process.send(&frame(message));
    }
    assert_eq!(
        process.response(),
        json!({"jsonrpc":"2.0","id":4,"result":{"data":[
            0,1,13,3,0,
            1,0,10,0,0
        ]}})
    );
    assert_eq!(
        process.response(),
        json!({"jsonrpc":"2.0","id":3,"result":null})
    );
    assert_eq!(
        process.response(),
        json!({"jsonrpc":"2.0","id":5,"result":null})
    );
    assert_eq!(
        process.response(),
        json!({"jsonrpc":"2.0","id":6,"error":{"code":-32602,"message":"Invalid params"}})
    );
    assert_eq!(
        process.response(),
        json!({"jsonrpc":"2.0","id":2,"result":null})
    );
    process.send(&frame(json!({"jsonrpc":"2.0","method":"exit"})));
    let (status, responses, errors) = process.finish();
    assert_eq!(status.code(), Some(0));
    assert!(responses.is_empty());
    assert!(errors.is_empty());
}

#[cfg(target_os = "linux")]
#[test]
fn framed_semantic_tokens_keep_dense_comment_boundaries_and_raw_columns() {
    let mut process = Process::new(&["lsp".into()], false);
    process.initialize(Value::Null);
    let uri = "untitled:FoxFerry.miz";
    let text = "theorem::=🦊=::17 :: 星\r\n::=舟\r🌊=::for X\n".repeat(128);
    for message in [
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":uri,"languageId":"mizar","version":1,"text":text}}}),
        json!({"jsonrpc":"2.0","id":2,"method":"textDocument/semanticTokens/full","params":{"textDocument":{"uri":uri}}}),
    ] {
        process.send(&frame(message));
    }
    // The inline comment occupies eight UTF-16 units. The block splits at
    // lone CR and its closing line occupies five units before 'for'.
    let mut data = Vec::new();
    for i in 0..128 {
        data.extend([i32::from(i != 0), 0, 7, 0, 0]);
        data.extend([0, 7, 8, 3, 0, 0, 8, 2, 2, 0, 0, 3, 4, 3, 0]);
        data.extend([1, 0, 4, 3, 0, 1, 0, 5, 3, 0, 0, 5, 3, 0, 0]);
    }
    assert_eq!(
        process.response(),
        json!({"jsonrpc":"2.0","id":2,"result":{"data":data}})
    );
    process.shutdown();
}

#[test]
fn buffer_outline_stdio_reprojects_equal_text_and_survives_unsaved_recovery() {
    let mut process = Process::new(&["lsp".into()], false);
    let uri = format!("file://{}", process.root.join("src/Orbit.miz").display());
    process.send(&frame(json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
        "processId":null,"rootUri":null,"capabilities":{"textDocument":{"documentSymbol":{"hierarchicalDocumentSymbolSupport":true}}}
    }})));
    assert_eq!(
        process.response()["result"]["capabilities"]["documentSymbolProvider"],
        true
    );
    let read = |process: &mut Process, id| {
        process.send(&frame(json!({"jsonrpc":"2.0","id":id,"method":"textDocument/documentSymbol","params":{"textDocument":{"uri":uri}}})));
        let response = process.response();
        assert_eq!(response["id"], id);
        response.get("result").unwrap().clone()
    };
    let change = |process: &mut Process, version, text: &str| {
        process.send(&frame(
            json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{
                "textDocument":{"uri":uri,"version":version},"contentChanges":[{"text":text}]
            }}),
        ));
    };
    let text = "theorem Orbit: thesis;\n::= 😀 =:: lemma Axis: thesis;\ndefinition\n  struct Halo where\n    field rim -> set;\n  end;\nend;\n";
    process.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{
            "textDocument":{"uri":uri,"languageId":"mizar","version":1,"text":text}
        }}),
    ));
    let span =
        |a, b, c, d| json!({"start":{"line":a,"character":b},"end":{"line":c,"character":d}});
    let expected = |bom| {
        json!([
            {"name":"Orbit","kind":14,"detail":"theorem","range":span(0,bom,0,22+bom),"selectionRange":span(0,8+bom,0,13+bom)},
            {"name":"Axis","kind":14,"detail":"lemma","range":span(1,11,1,30),"selectionRange":span(1,17,1,21)},
            {"name":"Halo","kind":23,"detail":"struct","range":span(3,2,5,6),"selectionRange":span(3,9,3,13),"children":[
                {"name":"rim","kind":8,"detail":"field","range":span(4,4,4,21),"selectionRange":span(4,10,4,13)}
            ]}
        ])
    };
    assert_eq!(read(&mut process, 2), expected(0));
    change(
        &mut process,
        2,
        &format!("\u{feff}{}", text.replace('\n', "\r\n")),
    );
    assert_eq!(read(&mut process, 3), expected(1));
    change(
        &mut process,
        3,
        "theorem Pulsar: thesis;\n:: lemma Mirage: thesis;\nlemma Damaged: ;",
    );
    change(&mut process, 2, text);
    assert_eq!(
        read(&mut process, 4),
        json!([
            {"name":"Pulsar","kind":14,"detail":"theorem","range":span(0,0,0,23),"selectionRange":span(0,8,0,14)}
        ])
    );
    process.send(&frame(json!({"jsonrpc":"2.0","method":"textDocument/didClose","params":{"textDocument":{"uri":uri}}})));
    assert_eq!(read(&mut process, 5), Value::Null);
    process.send(&frame(
        json!({"jsonrpc":"2.0","id":6,"method":"shutdown","params":null}),
    ));
    assert_eq!(
        process.response(),
        json!({"jsonrpc":"2.0","id":6,"result":null})
    );
    process.send(&frame(json!({"jsonrpc":"2.0","method":"exit"})));
    let (status, responses, errors) = process.finish();
    assert!(status.success() && responses.is_empty() && errors.is_empty());
}

#[test]
fn framed_stdio_advertises_completion_and_validates_completion_positions() {
    let mut process = Process::new(&["lsp".into()], false);
    let uri = format!("file://{}", process.root.join("src/Unicode.miz").display());
    process.send(&frame(json!({
        "jsonrpc":"2.0", "id":1, "method":"initialize",
        "params":{"processId":null,"rootUri":format!("file://{}", process.root.display()),"capabilities":{}}
    })));
    let initialized = process.response();
    assert_eq!(initialized["id"], 1);
    assert_eq!(
        initialized.pointer("/result/capabilities/completionProvider/triggerCharacters"),
        Some(&json!(["."]))
    );

    for message in [
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":uri,"languageId":"mizar","version":1,"text":"be "}}}),
        json!({"jsonrpc":"2.0","id":2,"method":"textDocument/completion","params":{"textDocument":{"uri":uri},"position":{"line":0,"character":3}}}),
        json!({"jsonrpc":"2.0","id":3,"method":"textDocument/completion","params":{"textDocument":{"uri":uri},"position":{"line":-1,"character":3}}}),
        json!({"jsonrpc":"2.0","id":6,"method":"textDocument/completion","params":{"textDocument":{"uri":uri},"position":{"line":0,"character":"3"}}}),
        json!({"jsonrpc":"2.0","id":7,"method":"textDocument/completion","params":{"textDocument":{"uri":uri},"position":{"line":0,"character":3},"context":{"triggerKind":4}}}),
        json!({"jsonrpc":"2.0","id":8,"method":"textDocument/completion","params":{"textDocument":{"uri":uri},"position":{"line":0,"character":4}}}),
        json!({"jsonrpc":"2.0","method":"textDocument/didClose","params":{"textDocument":{"uri":uri}}}),
        json!({"jsonrpc":"2.0","id":4,"method":"textDocument/completion","params":{"textDocument":{"uri":uri},"position":{"line":0,"character":3}}}),
        json!({"jsonrpc":"2.0","id":5,"method":"shutdown","params":null}),
    ] {
        process.send(&frame(message));
    }
    let items = process.response()["result"].clone();
    assert!(items.is_array());
    let labels = items
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["label"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(labels, ["object", "set"]);
    let invalid = process.response();
    assert_eq!(invalid["id"], 3);
    assert_eq!(invalid["error"]["code"], -32602);
    for expected_id in [6, 7] {
        let invalid = process.response();
        assert_eq!(invalid["id"], expected_id);
        assert_eq!(invalid["error"]["code"], -32602);
    }
    let outside = process.response();
    assert_eq!(outside["id"], 8);
    assert_eq!(outside["result"], json!([]));
    let closed = process.response();
    assert_eq!(closed["id"], 4);
    assert_eq!(closed["result"], json!([]));
    assert_eq!(process.response()["id"], 5);
    process.send(&frame(json!({"jsonrpc":"2.0","method":"exit"})));
    let (status, responses, errors) = process.finish();
    assert_eq!(status.code(), Some(0));
    assert!(responses.is_empty());
    assert!(errors.is_empty());
}

#[test]
fn completion_distinguishes_closed_and_unterminated_block_boundaries() {
    let mut process = Process::new(&["lsp".into()], false);
    let uri = format!("file://{}", process.root.join("src/Boundary.miz").display());
    let text = ":: header\r\nbe ::=🌱=:: ::=::";
    process.send(&frame(
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
            "processId":null,"rootUri":null,"capabilities":{}
        }}),
    ));
    assert_eq!(process.response()["id"], 1);
    process.send(&frame(
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
    ));
    process.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{
            "textDocument":{"uri":uri,"languageId":"mizar","version":1,"text":text}
        }}),
    ));
    let complete = |process: &mut Process, id, character| {
        process.send(&frame(
            json!({"jsonrpc":"2.0","id":id,"method":"textDocument/completion","params":{
                "textDocument":{"uri":uri},"position":{"line":1,"character":character}
            }}),
        ));
        let response = process.response();
        assert_eq!(response["id"], id);
        response["result"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| item["label"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    assert!(complete(&mut process, 2, 10).is_empty());
    assert_eq!(complete(&mut process, 3, 11), ["object", "set"]);
    assert!(complete(&mut process, 4, 17).is_empty());

    process.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{
            "textDocument":{"uri":uri,"version":2},"contentChanges":[{"text":format!("{text}=::")}]
        }}),
    ));
    assert_eq!(complete(&mut process, 5, 20), ["object", "set"]);
    process.send(&frame(
        json!({"jsonrpc":"2.0","id":6,"method":"shutdown","params":null}),
    ));
    assert_eq!(process.response()["id"], 6);
    process.send(&frame(json!({"jsonrpc":"2.0","method":"exit"})));
    let (status, responses, errors) = process.finish();
    assert!(status.success() && responses.is_empty() && errors.is_empty());
}

#[test]
fn stdio_code_action_without_publication_returns_an_empty_list() {
    let mut process = Process::new(&["lsp".into()], false);
    let uri = format!("file://{}", process.root.join("src/Unicode.miz").display());
    let text = fs::read_to_string(process.root.join("src/Unicode.miz")).unwrap();
    process.send(&frame(json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"processId":null,"rootUri":format!("file://{}", process.root.display()),"capabilities":{"textDocument":{"codeAction":{"dataSupport":true,"resolveSupport":{"properties":["edit"]}}}}}})));
    let initialized = process.response();
    assert_eq!(initialized["id"], 1);
    assert_eq!(
        initialized["result"]["capabilities"]["codeActionProvider"]["resolveProvider"],
        true
    );
    for message in [
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":uri,"languageId":"mizar","version":1,"text":text}}}),
        json!({"jsonrpc":"2.0","id":2,"method":"textDocument/codeAction","params":{"textDocument":{"uri":uri},"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":0}},"context":{"diagnostics":[],"only":["quickfix"]}}}),
        json!({"jsonrpc":"2.0","id":3,"method":"textDocument/codeAction","params":{"textDocument":{"uri":uri},"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":0}},"context":{"diagnostics":[],"only":["refactor"]}}}),
        json!({"jsonrpc":"2.0","id":4,"method":"textDocument/codeAction","params":{"textDocument":{"uri":uri},"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":100}},"context":{"diagnostics":[]}}}),
        json!({"jsonrpc":"2.0","id":5,"method":"textDocument/codeAction","params":{"textDocument":{"uri":uri},"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":1}},"context":{}}}),
        json!({"jsonrpc":"2.0","id":6,"method":"codeAction/resolve","params":{"title":"unavailable","data":{"publication":"unavailable","snapshot":"s","id":1,"fix":"f","uri":uri,"version":1}}}),
        json!({"jsonrpc":"2.0","id":7,"method":"shutdown","params":null}),
        json!({"jsonrpc":"2.0","id":8,"method":"textDocument/codeAction","params":{"textDocument":{"uri":uri},"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":0}},"context":{"diagnostics":[]}}}),
    ] {
        process.send(&frame(message));
    }
    assert_eq!(
        process.response(),
        json!({"jsonrpc":"2.0","id":2,"result":[]})
    );
    assert_eq!(
        process.response(),
        json!({"jsonrpc":"2.0","id":3,"result":[]})
    );
    assert_eq!(process.response()["error"]["code"], -32602);
    assert_eq!(process.response()["error"]["code"], -32602);
    assert_eq!(process.response()["error"]["code"], -32801);
    assert_eq!(
        process.response(),
        json!({"jsonrpc":"2.0","id":7,"result":null})
    );
    assert_eq!(process.response()["error"]["code"], -32600);
    process.send(&frame(json!({"jsonrpc":"2.0","method":"exit"})));
    let (status, responses, errors) = process.finish();
    assert_eq!(status.code(), Some(0));
    assert!(responses.is_empty());
    assert!(errors.is_empty());

    let mut unsupported = Process::new(&["lsp".into()], false);
    let uri = format!(
        "file://{}",
        unsupported.root.join("src/Unicode.miz").display()
    );
    let text = fs::read_to_string(unsupported.root.join("src/Unicode.miz")).unwrap();
    unsupported.send(&frame(json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"processId":null,"rootUri":format!("file://{}", unsupported.root.display()),"capabilities":{}}})));
    assert_eq!(unsupported.response()["id"], 1);
    for message in [
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":uri,"languageId":"mizar","version":1,"text":text}}}),
        json!({"jsonrpc":"2.0","id":2,"method":"textDocument/codeAction","params":{"textDocument":{"uri":uri},"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":0}},"context":{"diagnostics":[]}}}),
        json!({"jsonrpc":"2.0","id":3,"method":"shutdown","params":null}),
    ] {
        unsupported.send(&frame(message));
    }
    assert_eq!(
        unsupported.response(),
        json!({"jsonrpc":"2.0","id":2,"result":[]})
    );
    assert_eq!(
        unsupported.response(),
        json!({"jsonrpc":"2.0","id":3,"result":null})
    );
    unsupported.send(&frame(json!({"jsonrpc":"2.0","method":"exit"})));
    let (status, responses, errors) = unsupported.finish();
    assert_eq!(status.code(), Some(0));
    assert!(responses.is_empty());
    assert!(errors.is_empty());
}

#[test]
fn stdio_explanation_query_returns_framed_unavailable_without_host_backing() {
    let mut process = Process::new(&["lsp".into()], false);
    let snapshot = format!("mizar-session-build-snapshot-v1:{}", "00".repeat(32));
    for message in [
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"processId":null,"rootUri":null,"capabilities":{}}}),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        json!({"jsonrpc":"2.0","id":2,"method":"mizar/explain","params":{"snapshot":snapshot,"diagnosticId":1}}),
        json!({"jsonrpc":"2.0","id":3,"method":"shutdown","params":null}),
    ] {
        process.send(&frame(message));
    }
    assert_eq!(process.response()["id"], 1);
    let unavailable = process.response();
    assert_eq!(unavailable["id"], 2);
    assert_eq!(unavailable["result"]["status"], "unavailable");
    assert_eq!(unavailable["result"]["freshness"], "unavailable");
    assert_eq!(unavailable["result"]["reason"], "no_backing_host");
    assert_eq!(process.response()["id"], 3);
    process.send(&frame(json!({"jsonrpc":"2.0","method":"exit"})));
    let (status, responses, errors) = process.finish();
    assert_eq!(status.code(), Some(0));
    assert!(responses.is_empty());
    assert!(errors.is_empty());
}

#[test]
fn early_exit_and_fatal_frames_return_one_without_protocol_noise() {
    for bytes in [
        frame(json!({"jsonrpc":"2.0","method":"exit"})),
        Vec::new(),
        b"Content-Length: 2\r\n".to_vec(),
        b"Content-Length: 20\r\n\r\n{}".to_vec(),
        b"Content-Length: 0\n\n".to_vec(),
        b"Content-Length: 16777217\r\n\r\n".to_vec(),
    ] {
        let early_exit = bytes == frame(json!({"jsonrpc":"2.0","method":"exit"}));
        let mut process = Process::new(&["lsp".into()], false);
        process.send(&bytes);
        let (status, responses, errors) = process.finish();
        assert_eq!(status.code(), Some(1));
        assert!(responses.is_empty());
        assert_eq!(errors.is_empty(), early_exit);
    }
}

#[test]
fn complete_bad_json_responds_and_continues_to_exit() {
    let mut process = Process::new(&["lsp".into()], false);
    process.send(b"Content-Length: 1\r\n\r\n{");
    assert_eq!(
        process.response(),
        json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Parse error"}})
    );
    process.send(&frame(json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"processId":null,"rootUri":null,"capabilities":{}}})));
    assert_eq!(
        process.response(),
        json!({"jsonrpc":"2.0","id":1,"result":{"capabilities":{"positionEncoding":"utf-16","experimental":{"mizarNonRangeDiagnostics":{"version":1}},"hoverProvider":true,"definitionProvider":true,"referencesProvider":true,"documentSymbolProvider":true,"completionProvider":{"triggerCharacters":["."]},"codeActionProvider":{"codeActionKinds":["quickfix"],"resolveProvider":true},"semanticTokensProvider":{"legend":{"tokenTypes":["keyword","operator","number","comment"],"tokenModifiers":[]},"full":true},"textDocumentSync":{"openClose":true,"change":1}}}})
    );
    process.send(&frame(
        json!({"jsonrpc":"2.0","id":2,"method":"shutdown","params":null}),
    ));
    assert_eq!(
        process.response(),
        json!({"jsonrpc":"2.0","id":2,"result":null})
    );
    process.send(&frame(json!({"jsonrpc":"2.0","method":"exit"})));
    let (status, responses, errors) = process.finish();
    assert_eq!(status.code(), Some(0));
    assert!(responses.is_empty());
    assert!(errors.is_empty());
}

#[test]
fn argument_errors_and_real_parsed_build_options_keep_stdout_empty() {
    for (args, code) in [
        (vec![], 2),
        (vec!["unknown"], 2),
        (vec!["lsp", "--jobs", "1"], 2),
        (vec!["lsp", "lsp"], 2),
        (vec!["build", "--jobs", "0"], 2),
        (vec!["build", "--unknown"], 2),
        (vec!["build"], 3),
        (
            vec![
                "build",
                "--workspace",
                ".",
                "--manifest-path",
                "mizar.toml",
                "--package",
                "editor",
                "--profile",
                "release",
                "--target",
                "Unicode",
                "--jobs",
                "4",
                "--locked",
                "--no-incremental",
                "--message-format",
                "json",
                "--quiet",
            ],
            3,
        ),
    ] {
        let process = Process::new(
            &args.into_iter().map(OsString::from).collect::<Vec<_>>(),
            false,
        );
        let (status, responses, errors) = process.finish();
        assert_eq!(status.code(), Some(code));
        assert!(responses.is_empty());
        assert!(!errors.is_empty());
        if code == 3 {
            assert!(
                String::from_utf8(errors)
                    .unwrap()
                    .contains("bootstrap is unavailable")
            );
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        let process = Process::new(&[OsString::from_vec(vec![0xff])], false);
        let (status, responses, errors) = process.finish();
        assert_eq!(status.code(), Some(2));
        assert!(responses.is_empty());
        assert!(String::from_utf8(errors).unwrap().contains("non-Unicode"));
    }
}

#[cfg(target_os = "linux")]
#[test]
fn actual_output_failure_and_unwritable_stderr_exit_without_panicking() {
    let mut process = Process::new(&["lsp".into()], true);
    let mut bytes = frame(
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"processId":null,"rootUri":null,"capabilities":{}}}),
    );
    bytes.extend(frame(
        json!({"jsonrpc":"2.0","id":2,"method":"shutdown","params":null}),
    ));
    bytes.extend(frame(json!({"jsonrpc":"2.0","method":"exit"})));
    process.send(&bytes);
    let (status, _, _) = process.finish();
    assert_eq!(status.code(), Some(1));
}

#[test]
fn offline_doc_projects_original_locked_declarations() {
    let root = std::env::temp_dir().join(format!("mizar-doc-glaze-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    for (path, name, extra) in [
        (
            "",
            "glazeworks",
            "[workspace]\n[dependencies]\nhues={package='pigment',path='kiln #7'}",
        ),
        ("kiln #7", "pigment", ""),
    ] {
        let dir = root.join(path);
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(dir.join("src/lib.rs"), "").unwrap();
        fs::write(dir.join("Cargo.toml"), format!(
            "[package]\nname='{name}'\nversion='1.2.0'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n{extra}\n"
        )).unwrap();
    }
    let lock = "version = 4\n[[package]]\nname='glazeworks'\nversion='1.2.0'\ndependencies=['pigment']\n[[package]]\nname='pigment'\nversion='1.2.0'\n";
    let bom = "\u{feff}theorem Opal: 1 = 1;\n";
    let crlf = "private theorem Clay: 2 = 2;\r\n::: 焼成 **bleu**\r\npublic theorem Cobalt:\r\n  2 = 2 by Clay;\r\n";
    let both = "\u{feff}import hues.tint as Dye;\r\n::: 釉薬 [色](Dye.Ochre)\r\npublic theorem Enamel: 0 = 0 by Dye.Ochre;\r\n";
    let leaf = "\u{feff}::: module prose\r\nprivate theorem Chalk: 0 = 0 proof thus 0 = 0; end;\r\n::: 顔料 `Ochre` and `Dye.Ochre`\r\npublic theorem Ochre: 0 = 0 proof thus 0 = 0 by Chalk; end;\r\n";
    let inputs = [
        ("Cargo.lock", lock),
        ("src/opal.miz", bom),
        ("src/blue.miz", crlf),
        ("src/tint.miz", both),
        ("kiln #7/src/tint.miz", leaf),
    ];
    for (path, raw) in inputs {
        fs::write(root.join(path), raw).unwrap();
    }
    let result = Command::new(env!("CARGO_BIN_EXE_mizar"))
        .current_dir(&root)
        .args(["doc", "--locked", "--offline"])
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    let page = fs::read_to_string(root.join("docs/index.html")).unwrap();
    for (raw, name, location) in [
        (bom, "Opal", "opal.miz:1"),
        (crlf, "Cobalt", "blue.miz:3"),
        (both, "Enamel", "tint.miz:3"),
    ] {
        let start = raw.find(&format!("theorem {name}")).unwrap();
        let end = raw.trim_end().len();
        let marker =
            format!("<article data-start=\"{start}\" data-end=\"{end}\"><h3>theorem {name}</h3>");
        let (_, rest) = page.split_once(&marker).expect(&page);
        assert!(
            rest.split_once("</article>")
                .unwrap()
                .0
                .contains(&format!("Source: src/{location}</a>"))
        );
    }
    let href = "../kiln%20%237/src/tint.miz";
    assert!(page.contains("焼成 <strong>bleu</strong>"));
    assert!(page.contains(&format!("釉薬 <a href=\"{href}\">色</a>")));
    assert!(page.contains(&format!(
        "href=\"{href}\">Dye.Ochre</a> from pigment 1.2.0 · tint"
    )));
    assert!(page.contains("Source: kiln #7/src/tint.miz:4"));
    assert!(page.contains(&format!(
        "顔料 <a href=\"{href}\"><code>Ochre</code></a> and <code>Dye.Ochre</code>"
    )));
    assert!(page.contains("Verification: unknown · Used by: unavailable"));
    for hidden in ["module prose", "Chalk", "Clay", "accepted"] {
        assert!(!page.contains(hidden));
    }
    for (path, raw) in inputs {
        assert_eq!(fs::read(root.join(path)).unwrap(), raw.as_bytes());
    }
    assert!(!root.join("artifacts").exists() && !root.join("target").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn offline_doc_rejects_shifted_crlf_in_locked_owner_before_publish() {
    use mizar_driver::cli::{CliInvocation, run_source_doc};

    let root = std::env::temp_dir().join(format!("mizar-doc-vein-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    for (path, name, extra) in [
        (
            "",
            "foundry",
            "[workspace]\n[dependencies]\nore={path='quarry'}",
        ),
        ("quarry", "ore", ""),
    ] {
        let dir = root.join(path);
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(dir.join("src/lib.rs"), "").unwrap();
        fs::write(dir.join("Cargo.toml"), format!(
            "[package]\nname='{name}'\nversion='0.4.0'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n{extra}\n"
        )).unwrap();
    }
    let lock = "version = 4\n[[package]]\nname='foundry'\nversion='0.4.0'\ndependencies=['ore']\n[[package]]\nname='ore'\nversion='0.4.0'\n";
    let client =
        "import ore.vein as Rock;\n::: 金属 `Rock.Zinc`\ntheorem Brass: 0 = 0 by Rock.Zinc;";
    const BEFORE: &str = "\u{feff}:: 鉱物\r\npublic theorem Zinc: 0 = 0 proof thus 0 = 0; end;\n";
    const AFTER: &str = "\u{feff}:: 鉱物\npublic theorem Zinc: 0 = 0 proof thus 0 = 0; end;\r\n";
    assert_eq!(BEFORE.len(), AFTER.len());
    assert_eq!(
        mizar_session::normalize_source_text(BEFORE).0,
        mizar_session::normalize_source_text(AFTER).0
    );
    fs::write(root.join("Cargo.lock"), lock).unwrap();
    fs::write(root.join("src/alloy.miz"), client).unwrap();
    let owner = root.join("quarry/src/vein.miz");
    fs::write(&owner, BEFORE).unwrap();
    fs::copy(&owner, root.join("original")).unwrap();
    let invocation = CliInvocation::parse([
        "doc",
        "--locked",
        "--offline",
        "--workspace",
        root.to_str().unwrap(),
    ])
    .unwrap();
    let error = run_source_doc(&invocation, |package, graphs| {
        let page = mizar_doc::render::source_documentation(package, graphs)?;
        assert!(
            page.contains("金属 <a href=\"../quarry/src/vein.miz\"><code>Rock.Zinc</code></a>")
        );
        let graph = &graphs[0];
        assert!(graph.source_leaf_imports().is_none());
        let source = graph
            .source(graph.entry())
            .unwrap()
            .0
            .source_context()
            .unwrap();
        let owner = source
            .file_path
            .ancestors()
            .nth(2)
            .unwrap()
            .join("quarry/src/vein.miz");
        assert_eq!(fs::read(&owner).unwrap(), BEFORE.as_bytes());
        fs::write(owner, AFTER).unwrap();
        Ok(page)
    })
    .unwrap_err();
    assert_eq!(error.to_string(), "stale documentation inputs");
    assert_eq!(fs::read(&owner).unwrap(), AFTER.as_bytes());
    assert_eq!(fs::read(root.join("original")).unwrap(), BEFORE.as_bytes());
    assert_eq!(fs::read_to_string(root.join("Cargo.lock")).unwrap(), lock);
    assert_eq!(
        fs::read_to_string(root.join("src/alloy.miz")).unwrap(),
        client
    );
    assert!(!root.join("docs").exists());
    assert!(
        !root
            .join(format!(".mizar-doc-{}", std::process::id()))
            .exists()
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn offline_doc_pairs_distinct_comments_with_wrapped_and_bare_items() {
    let root = std::env::temp_dir().join(format!("mizar-doc-marsh-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    fs::create_dir(root.join("src")).unwrap();
    fs::write(root.join("src/lib.rs"), "").unwrap();
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname='reedmarsh'\nversion='2.1.3'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n",
    )
    .unwrap();
    fs::write(
        root.join("Cargo.lock"),
        "version = 4\n[[package]]\nname='reedmarsh'\nversion='2.1.3'\n",
    )
    .unwrap();
    let mut source = String::from(
        "::: Prefix only\ntheorem Silt: 0 = 0 proof thus 0 = 0; end;\n\
         ::: Private note\nprivate lemma Reed: 1 = 1 proof thus 1 = 1; end;\n\
         ::: Detached note\n\npublic theorem Pool: 2 = 2 proof thus 2 = 2; end;\n\
         ::: Interrupted note\n:: Stop\ntheorem Bank: 3 = 3 proof thus 3 = 3; end;\n",
    );
    for i in 0..48 {
        let kind = ["theorem", "public lemma", "public\ntheorem"][i % 3];
        source.push_str(&format!(
            "::: Sediment δ{i} [bed](Silt)\n{kind} Shoal{i}: 4 = 4 proof thus 4 = 4; end;\n"
        ));
    }
    fs::write(root.join("src/wetland.miz"), source).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_mizar"))
        .current_dir(&root)
        .args(["doc", "--locked", "--offline"])
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    let page = fs::read_to_string(root.join("docs/index.html")).unwrap();
    assert!(page.contains("Verification: unknown · Used by: unavailable"));
    assert!(!page.contains("Reed") && !root.join("artifacts").exists());
    assert_eq!(page.matches("<article ").count(), 51);
    assert_eq!(page.matches("<blockquote>").count(), 48);
    for i in 0..48 {
        let (_, rest) = page.split_once(&format!(" Shoal{i}</h3>")).unwrap();
        let (_, note) = rest.split_once("</article>\n").unwrap();
        assert!(note.starts_with(&format!(
            "<blockquote><p>Sediment δ{i} <a href=\"../src/wetland.miz\">bed</a></p>"
        )));
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn offline_doc_preserves_partial_tab_indentation_in_comment_code() {
    let root = std::env::temp_dir().join(format!("mizar-doc-prism-{}", std::process::id()));
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/lib.rs"), "").unwrap();
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\n[package]\nname='spectra'\nversion='0.3.0'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n",
    )
    .unwrap();
    fs::write(
        root.join("Cargo.lock"),
        "version = 4\n[[package]]\nname='spectra'\nversion='0.3.0'\n",
    )
    .unwrap();
    let source = "::: Module prefix
theorem Beam: 1 = 1 proof thus 1 = 1; end;
::: Concealed note
private lemma Hidden: 2 = 2 proof thus 2 = 2; end;
::: Angle θ & <em>light</em> with `Beam`.
:::
::: Compare [A & B](Beam), `x < y` and [unknown](Missing).
:::
:::   ```mizar
:::   base
::: \tBeam < x & \"y\"
:::     end
:::   ```
public lemma Prism: 3 = 3 proof thus 3 = 3; end;
";
    fs::write(root.join("src/prism.miz"), source).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_mizar"))
        .current_dir(&root)
        .args(["doc", "--locked", "--offline"])
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    let page = fs::read_to_string(root.join("docs/index.html")).unwrap();
    let start = source.find("lemma Prism:").unwrap();
    let end = source.trim_end().len();
    let header = format!("<article data-start=\"{start}\" data-end=\"{end}\"><h3>lemma Prism</h3>");
    let (_, row) = page.split_once(&header).unwrap();
    let (row, _) = row.split_once("</div>").unwrap();
    let (article, note) = row.split_once("</article>\n").unwrap();
    assert!(article.ends_with("<a href=\"../src/prism.miz\">Source: src/prism.miz:14</a>"));
    let (preview, references) = note
        .split_once("<nav aria-label=\"Comment references\">")
        .unwrap();
    // The fence consumes two columns of both the tab and the four spaces.
    assert_eq!(
        preview,
        r#"<blockquote><p>Angle θ &amp; &lt;em&gt;light&lt;/em&gt; with <a href="../src/prism.miz"><code>Beam</code></a>.</p>
<p>Compare <a href="../src/prism.miz">A &amp; B</a>, <code>x &lt; y</code> and unknown.</p>
<pre><code>base
  Beam &lt; x &amp; &quot;y&quot;
  end
</code></pre>
</blockquote>
"#
    );
    assert_eq!(references.matches("<li>").count(), 2);
    assert_eq!(
        references
            .matches("aria-label=\"Declaration for Beam\"")
            .count(),
        2
    );
    // Only the summary and Beam's status may spell the unresolved destination.
    let (before, rest) = page
        .split_once("<p>Source descriptions · Present: 1 · Empty: 0 · Missing: 1 · Unknown: 0</p>")
        .unwrap();
    let (between, after) = rest.split_once(">Beam</a> · Missing</li>").unwrap();
    for part in [before, between, after] {
        assert!(!part.contains("Missing"));
    }
    for omitted in ["Module prefix", "Concealed note", "Hidden", "<em>", ":::"] {
        assert!(!page.contains(omitted));
    }
    assert_eq!(
        fs::read_to_string(root.join("src/prism.miz")).unwrap(),
        source
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn offline_doc_links_sibling_only_declaration_notes() {
    let root = std::env::temp_dir().join(format!(
        "mizar-doc-siblings-{}-{}",
        std::process::id(),
        NEXT_WORKSPACE.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&root).unwrap();
    let src = root.join("src");
    fs::create_dir(&src).unwrap();
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname='atlas'\nversion='0.3.0'\nedition='2024'\n\
         [package.metadata.mizar]\nedition='2026'\n",
    )
    .unwrap();
    fs::write(
        root.join("Cargo.lock"),
        "version = 4\n\n[[package]]\nname = \"atlas\"\nversion = \"0.3.0\"\n",
    )
    .unwrap();
    fs::write(src.join("lib.rs"), "").unwrap();
    let shared = "public theorem Ridge: 0 = 0 proof thus 0 = 0; end;\n";
    fs::write(
        src.join("north.miz"),
        format!("{shared}private theorem Cove: 0 = 0 proof thus 0 = 0; end;\n"),
    )
    .unwrap();
    fs::write(src.join("south.miz"), shared).unwrap();
    fs::write(
        src.join("guide.miz"),
        "import .north as N, .south as S;\n\
         ::: Compare `N.Ridge` and [south](S.Ridge) with `Ridge` and `N.Cove`.\n\
         public theorem Route: 0 = 0 proof thus 0 = 0; end;\n",
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_mizar"))
        .current_dir(&root)
        .args(["doc", "--locked", "--offline"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let page = fs::read_to_string(root.join("docs/index.html")).unwrap();
    assert!(page.contains("Verification: unknown · Used by: unavailable"));
    assert!(
        page.contains("with <code>Ridge</code> and <code>N.Cove</code>"),
        "{page}"
    );
    assert!(
        page.contains(
            "Compare <a href=\"../src/north.miz\"><code>N.Ridge</code></a> and \
             <a href=\"../src/south.miz\">south</a>"
        ),
        "{page}"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn offline_doc_distinguishes_an_occupied_path_from_a_source_error() {
    let root = std::env::temp_dir().join(format!("mizar-doc-lantern-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let root = root.canonicalize().unwrap();
    fs::create_dir(root.join("src")).unwrap();
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\n[package]\nname='lantern'\nversion='1.0.0'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\ndoc_dir='guide-book/'\n",
    )
    .unwrap();
    fs::write(root.join("src/lib.rs"), "").unwrap();
    fs::write(
        root.join("Cargo.lock"),
        "version = 4\n[[package]]\nname='lantern'\nversion='1.0.0'\n",
    )
    .unwrap();
    let source = root.join("src/light.miz");
    let valid = "public theorem Beacon: for x being set holds x = x;";
    fs::write(&source, valid).unwrap();
    let destination = root.join("guide-book");
    fs::write(&destination, "personal notes").unwrap();
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_mizar"))
            .current_dir(&root)
            .args(["doc", "--locked", "--offline"])
            .output()
            .unwrap()
    };
    let refused = run();
    assert_eq!(refused.status.code(), Some(1));
    assert!(refused.stdout.is_empty());
    assert_eq!(
        String::from_utf8(refused.stderr).unwrap(),
        format!(
            "mizar: documentation destination already exists: {}\nInspect it and move it aside before retrying.\n",
            destination.display()
        )
    );
    assert_eq!(fs::read(&destination).unwrap(), b"personal notes");

    // The same occupied path must not mask a genuine source failure.
    fs::write(&source, "public theorem Beacon: ;").unwrap();
    let failed = run();
    assert_eq!(failed.status.code(), Some(1));
    assert!(failed.stdout.is_empty());
    let error = String::from_utf8(failed.stderr).unwrap();
    assert!(error.starts_with("mizar: frontend."), "{error}");
    assert!(!error.contains("guide-book") && !error.contains("move it aside"));
    assert_eq!(fs::read(&destination).unwrap(), b"personal notes");

    fs::write(&source, valid).unwrap();
    fs::rename(&destination, root.join("notes")).unwrap();
    let generated = run();
    assert!(generated.status.success(), "{generated:?}");
    let index = destination.join("index.html");
    assert!(fs::read_to_string(&index).unwrap().contains("Beacon"));
    assert_eq!(
        String::from_utf8(generated.stdout).unwrap(),
        format!(
            "Source documentation (verification unknown): {}\n",
            index.display()
        )
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn offline_doc_renders_public_source_without_proof_or_execution() {
    let root = std::env::temp_dir().join(format!("mizar-doc-azimuth-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    fs::create_dir(root.join("src")).unwrap();
    let manifest = "[workspace]\n[package]\nname='azimuth_notes'\nversion='2.4.7'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n";
    fs::write(root.join("Cargo.toml"), manifest).unwrap();
    fs::write(root.join("src/lib.rs"), "").unwrap();
    fs::write(
        root.join("build.rs"),
        "compile_error!(\"doc built the client\");",
    )
    .unwrap();
    let lock = "version = 4\n[[package]]\nname='azimuth_notes'\nversion='2.4.7'\n";
    fs::write(root.join("Cargo.lock"), lock).unwrap();
    let source = "::: 星図\nprivate theorem Compass: for s being set holds s = s;\npublic theorem Bearing: for s being set holds s = s by Compass;\n";
    fs::write(root.join("src/heading.miz"), source).unwrap();
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_mizar"))
            .current_dir(&root)
            .args(["doc", "--locked", "--offline"])
            .output()
            .unwrap()
    };
    let result = run();
    assert!(result.status.success(), "{result:?}");
    let page = fs::read_to_string(root.join("docs/index.html")).unwrap();
    assert!(page.contains("azimuth_notes") && page.contains("2.4.7"));
    assert!(page.contains("theorem Bearing : for s being set holds s = s"));
    assert!(page.contains("Verification: unknown") && !page.contains("Compass"));
    let (_, target) = page.rsplit_once("href=\"").unwrap();
    let (link, _) = target.split_once('"').unwrap();
    assert_eq!(link, "../src/heading.miz");
    assert_eq!(
        fs::read_to_string(root.join("docs").join(link)).unwrap(),
        source
    );
    assert!(page.contains("Source: src/heading.miz:3</a>"));
    let start = source.find("theorem Bearing").unwrap();
    let end = source.trim_end().len();
    assert!(page.contains(&format!("data-start=\"{start}\" data-end=\"{end}\"")));
    assert!(page.contains("<h3>theorem Bearing</h3>"));
    assert!(!page.contains(root.to_str().unwrap()) && !page.contains("accepted"));
    assert!(!root.join("target").exists() && !root.join("artifacts").exists());
    assert_eq!(fs::read_to_string(root.join("Cargo.lock")).unwrap(), lock);
    assert_eq!(
        fs::read_to_string(root.join("src/heading.miz")).unwrap(),
        source
    );

    fs::rename(root.join("docs"), root.join("original")).unwrap();
    assert!(run().status.success());
    assert_eq!(
        fs::read_to_string(root.join("docs/index.html")).unwrap(),
        page
    );
    fs::write(root.join("docs/index.html"), "unrelated").unwrap();
    assert!(!run().status.success());
    assert_eq!(
        fs::read_to_string(root.join("docs/index.html")).unwrap(),
        "unrelated"
    );

    let configure = |dir: &str| {
        fs::write(
            root.join("Cargo.toml"),
            format!("{manifest}doc_dir='{dir}'\n"),
        )
        .unwrap()
    };
    configure("manual/");
    fs::write(root.join("src/second.miz"), "public theorem Damaged: ;").unwrap();
    let failed = run();
    assert_eq!(failed.status.code(), Some(1));
    assert!(!root.join("manual").exists() && failed.stdout.is_empty());
    fs::write(
        root.join("src/second.miz"),
        "public theorem Meridian: for a, b being set st a = b & b = a holds a = a;",
    )
    .unwrap();
    let result = run();
    assert!(result.status.success(), "{result:?}");
    let changed = fs::read_to_string(root.join("manual/index.html")).unwrap();
    assert!(
        changed.contains("Meridian") && changed.contains("&amp;") && changed.contains("Bearing")
    );
    assert!(changed.contains("Source: src/second.miz:1</a>"));
    configure("../outside");
    assert!(!run().status.success());
    configure("redirect");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(root.join("docs"), root.join("redirect")).unwrap();
        assert!(!run().status.success());
        assert_eq!(
            fs::read_to_string(root.join("docs/index.html")).unwrap(),
            "unrelated"
        );
    }
    fs::rename(root.join("Cargo.lock"), root.join("saved")).unwrap();
    configure("missing_lock");
    assert!(!run().status.success() && !root.join("missing_lock").exists());
    let invalid = Command::new(env!("CARGO_BIN_EXE_mizar"))
        .current_dir(&root)
        .args(["doc", "--extract"])
        .output()
        .unwrap();
    assert_eq!(invalid.status.code(), Some(2));
    fs::remove_dir_all(root).unwrap();
}

// EN §§12.2–5, 23.2, 24.2/4. The Cargo root, module alias and owner all differ.
#[test]
fn offline_doc_links_direct_dependency_source() {
    let root = std::env::temp_dir().join(format!("mizar-doc-tide-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    for (dir, name, version, extra) in [
        (
            &root,
            "tide",
            "0.1.0",
            "[workspace]\n[dependencies]\ncharts={package='atlas',path='shelf #1'}",
        ),
        (&root.join("shelf #1"), "atlas", "3.2.1", ""),
    ] {
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(dir.join("src/lib.rs"), "").unwrap();
        fs::write(
            dir.join("build.rs"),
            "compile_error!(\"unexpected build\");",
        )
        .unwrap();
        fs::write(dir.join("Cargo.toml"), format!(
            "[package]\nname='{name}'\nversion='{version}'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n{extra}\n"
        )).unwrap();
    }
    let lock = "version = 4\n[[package]]\nname='atlas'\nversion='3.2.1'\n[[package]]\nname='tide'\nversion='0.1.0'\ndependencies=['atlas']\n";
    fs::write(root.join("Cargo.lock"), lock).unwrap();
    let owner = "private theorem Secret: 0 = 0 proof thus 0 = 0; end;
public theorem North: 0 = 0 proof thus 0 = 0 by Secret; end;
lemma South: 0 = 0 proof thus 0 = 0 by North; end;";
    let client = "import charts.bay as Map;
theorem Route: 0 = 0 by Map.North, Map.South;";
    fs::write(root.join("shelf #1/src/bay.miz"), owner).unwrap();
    fs::write(root.join("src/bay.miz"), client).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_mizar"));
    command
        .current_dir(&root)
        .args(["doc", "--locked", "--offline"]);
    let result = command.output().unwrap();
    assert!(result.status.success(), "{result:?}");
    let docs = root.join("docs");
    let page = fs::read_to_string(docs.join("index.html")).unwrap();
    assert!(page.contains("tide 0.1.0") && page.contains("<h3>theorem Route</h3>"));
    for (kind, name, line) in [("theorem", "North", 2), ("lemma", "South", 3)] {
        assert!(page.contains(&format!(
            "href=\"../shelf%20%231/src/bay.miz\">Map.{name}</a> from atlas 3.2.1 · bay<br><code>{kind} {name} : 0 = 0</code> · Source: shelf #1/src/bay.miz:{line}"
        )), "{page}");
    }
    assert!(page.contains("Verification: unknown") && page.contains("Used by: unavailable"));
    for hidden in ["Secret", "charts.bay", "accepted", root.to_str().unwrap()] {
        assert!(!page.contains(hidden));
    }
    assert_eq!(fs::read_to_string(root.join("Cargo.lock")).unwrap(), lock);
    assert!(!root.join("target").exists() && !root.join("artifacts").exists());
    fs::rename(&docs, root.join("original")).unwrap();
    for (reference, reason) in [
        ("Map.Secret", "name.private"),
        ("Map.Absent", "name.unresolved"),
        ("charts.North", "name.unresolved"),
    ] {
        fs::write(
            root.join("src/bay.miz"),
            client.replace("Map.North", reference),
        )
        .unwrap();
        let result = command.output().unwrap();
        assert_eq!(result.status.code(), Some(1));
        assert!(
            String::from_utf8_lossy(&result.stderr).contains(reason),
            "{result:?}"
        );
        assert!(result.stdout.is_empty() && !docs.exists());
    }
    fs::write(root.join("src/bay.miz"), client).unwrap();

    // Change only the leaf once the page is staged. Keep Cargo metadata genuine.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let wrapper = root.join("cargo-drift");
        fs::write(
            &wrapper,
            r#"#!/bin/sh
for page in .mizar-doc-*/index.html; do
    if test -f "$page"; then echo ':: edited' >> 'shelf #1/src/bay.miz'; fi
done
exec "$REAL_CARGO" "$@"
"#,
        )
        .unwrap();
        fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o700)).unwrap();
        let result = command
            .env("CARGO", wrapper)
            .env("REAL_CARGO", env!("CARGO"))
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(1));
        assert!(
            String::from_utf8_lossy(&result.stderr).contains("stale documentation inputs"),
            "{result:?}"
        );
        assert!(result.stdout.is_empty() && !docs.exists());
        assert!(!fs::read_dir(&root).unwrap().any(|e| {
            e.unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with(".mizar-doc-")
        }));
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn offline_doc_follows_forwarded_owner() {
    let root = std::env::temp_dir().join(format!(
        "mizar-doc-relay-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    for (dir, name, extra) in [
        (
            &root,
            "client",
            "[workspace]\n[dependencies]\nlibref={package='library',path='dep'}",
        ),
        (&root.join("dep"), "library", ""),
    ] {
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(dir.join("src/lib.rs"), "").unwrap();
        fs::write(dir.join("Cargo.toml"), format!(
            "[package]\nname='{name}'\nversion='2.1.0'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n{extra}\n"
        )).unwrap();
    }
    let lock = "version = 4\n[[package]]\nname='client'\nversion='2.1.0'\ndependencies=['library']\n[[package]]\nname='library'\nversion='2.1.0'\n";
    fs::write(root.join("Cargo.lock"), lock).unwrap();
    fs::write(
        root.join("src/main.miz"),
        "import libref.front as Book; theorem Read: 0 = 0 by Book.PublicFact;",
    )
    .unwrap();
    let dep = root.join("dep/src");
    fs::write(dep.join("front.miz"), "import .middle as M; export M;").unwrap();
    fs::write(
        dep.join("middle.miz"),
        "import .facts as F, .unused as U; export F;",
    )
    .unwrap();
    fs::write(
        dep.join("facts.miz"),
        "private theorem Hidden: 0 = 0 proof thus 0 = 0; end;\nlemma PublicFact: 0 = 0 proof thus 0 = 0 by Hidden; end;",
    )
    .unwrap();
    fs::write(
        dep.join("unused.miz"),
        "theorem Omitted: 0 = 0 proof thus 0 = 0; end;",
    )
    .unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_mizar"))
        .current_dir(&root)
        .args(["doc", "--locked", "--offline"])
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    let page = fs::read_to_string(root.join("docs/index.html")).unwrap();
    assert_eq!(page.matches("Imported ").count(), 1);
    assert!(page.contains("href=\"../dep/src/facts.miz\">Book.PublicFact</a> from library 2.1.0 · facts<br><code>lemma PublicFact : 0 = 0</code> · Source: dep/src/facts.miz:2"), "{page}");
    assert!(page.contains("Verification: unknown") && page.contains("Used by: unavailable"));
    for hidden in ["Hidden", "Omitted", "middle.miz", "front.miz", "accepted"] {
        assert!(!page.contains(hidden));
    }
    assert_eq!(fs::read_to_string(root.join("Cargo.lock")).unwrap(), lock);
    assert!(!root.join("artifacts").exists() && !root.join("target").exists());
}

#[test]
fn offline_doc_indexes_mixed_qualified_paths_per_consumer() {
    let root = std::env::temp_dir().join(format!(
        "mizar-doc-gazette-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    for (dir, name, version, value, extra) in [
        (
            "",
            "gazette",
            "0.2.0",
            7,
            "[workspace]\nexclude=['past','recent']\n[dependencies]\nprior={package='gazetteer',path='past'}\nlatest={package='gazetteer',path='recent'}",
        ),
        ("past", "gazetteer", "1.3.0", 8, ""),
        ("recent", "gazetteer", "2.5.0", 9, ""),
    ] {
        let package = root.join(dir);
        let src = package.join("src");
        fs::create_dir_all(&src).unwrap();
        fs::write(src.join("lib.rs"), "").unwrap();
        fs::write(package.join("Cargo.toml"), format!(
            "[package]\nname='{name}'\nversion='{version}'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n{extra}\n"
        )).unwrap();
        let role = if dir.is_empty() { "theorem" } else { "lemma" };
        let entries = format!(
            "private {role} Shroud: 1 = 1 proof thus 1 = 1; end;\n\
             public {role} Mark: {value} = {value} proof thus {value} = {value}; end;\n"
        );
        fs::write(src.join("entries.miz"), entries).unwrap();
    }
    let lock = "version = 4
[[package]]
name='gazette'
version='0.2.0'
dependencies=['gazetteer 1.3.0','gazetteer 2.5.0']
[[package]]
name='gazetteer'
version='1.3.0'
[[package]]
name='gazetteer'
version='2.5.0'
";
    fs::write(root.join("Cargo.lock"), lock).unwrap();
    for (module, first, last) in [("east", "prior", "latest"), ("west", "latest", "prior")] {
        fs::write(
            root.join(format!("src/{module}.miz")),
            format!(
                "import {last}.entries as Zenith, .entries as Home, {first}.entries as Aster;\n\
                 ::: `Home.Mark` [first](Aster.Mark) `Mark` `Home.Shroud` `Home.mark`\n\
                 :::\n::: @see Zenith.Mark\npublic theorem Guide: 7 = 7 by Home.Mark;\n"
            ),
        )
        .unwrap();
    }
    let result = Command::new(env!("CARGO_BIN_EXE_mizar"))
        .current_dir(&root)
        .args(["doc", "--locked", "--offline"])
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    let page = fs::read_to_string(root.join("docs/index.html")).unwrap();
    let past = ("past/", "gazetteer 1.3.0", "lemma", 8);
    let recent = ("recent/", "gazetteer 2.5.0", "lemma", 9);
    let home = ("", "gazette 0.2.0", "theorem", 7);
    for (module, first, last) in [("east", past, recent), ("west", recent, past)] {
        let section = page
            .split_once(&format!("<section id=\"{module}\">"))
            .unwrap()
            .1
            .split_once("</section>")
            .unwrap()
            .0;
        let mut rows = section
            .lines()
            .filter(|line| line.starts_with("<p>Imported "));
        for (access, display, (dir, owner, role, value)) in [
            ("Aster.Mark", "first", first),
            ("Home.Mark", "<code>Home.Mark</code>", home),
            ("Zenith.Mark", "Zenith.Mark", last),
        ] {
            let file = format!("{dir}src/entries.miz");
            assert_eq!(
                rows.next().unwrap(),
                format!(
                    "<p>Imported <a href=\"../{file}\">{access}</a> from {owner} · entries<br><code>{role} Mark : {value} = {value}</code> · Source: {file}:2</p>"
                )
            );
            assert!(
                section.contains(&format!("<a href=\"../{file}\">{display}</a>")),
                "{section}"
            );
        }
        assert!(rows.next().is_none());
        assert_eq!(section.matches("<a ").count(), 7, "{section}");
        assert!(
            section.contains("<code>Mark</code> <code>Home.Shroud</code> <code>Home.mark</code>")
        );
    }
    assert!(!page.contains("lemma Shroud") && !page.contains("theorem Shroud"));
    assert!(page.contains("Verification: unknown") && page.contains("Used by: unavailable"));
}

// EN §§12, 23, 24.1–2. Cargo edges, local bindings and original owners differ.
fn comment_workspace() -> (PathBuf, &'static str, &'static str) {
    let root = std::env::temp_dir().join(format!(
        "mizar-doc-harbor-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    for (folder, name, version, extra) in [
        (
            "",
            "harbor",
            "0.1.0",
            "[workspace]\n[dependencies]\nshelf={package='relay',path='bridge'}",
        ),
        (
            "bridge",
            "relay",
            "1.4.0",
            "[dependencies]\ncharts={package='atlas',path='../leaf #1'}",
        ),
        ("leaf #1", "atlas", "3.2.1", ""),
    ] {
        let dir = root.join(folder);
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(dir.join("src/lib.rs"), "").unwrap();
        fs::write(
            dir.join("build.rs"),
            "compile_error!(\"unexpected build\");",
        )
        .unwrap();
        fs::write(dir.join("Cargo.toml"), format!(
            "[package]\nname='{name}'\nversion='{version}'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n{extra}\n"
        )).unwrap();
    }
    let lock = "version = 4
[[package]]
name='atlas'
version='3.2.1'
[[package]]
name='harbor'
version='0.1.0'
dependencies=['relay']
[[package]]
name='relay'
version='1.4.0'
dependencies=['atlas']
";
    fs::write(root.join("Cargo.lock"), lock).unwrap();
    let client = "import shelf.front as Map;
::: Use `Map.North` and [south](Map.South) & <em>星</em>.
::: `Map.Secret` `Map.Absent` `F.North` `Map.North + 1`
:::
::: @see Map.North
public theorem Route: 0 = 0 by Map.North;";
    fs::write(root.join("src/main.miz"), client).unwrap();
    fs::write(
        root.join("bridge/src/front.miz"),
        "import charts.bay as F; export F;",
    )
    .unwrap();
    fs::write(
        root.join("leaf #1/src/bay.miz"),
        "::: module-only
private theorem Anchor: 0 = 0 proof thus 0 = 0; end;
::: hidden prose
private theorem Secret: 0 = 0 proof thus 0 = 0; end;
::: Original **north** and `South`. Outside: `Map.South`.
public theorem North: 0 = 0 proof thus 0 = 0 by Secret; end;
::: detached prose

lemma South: 0 = 0 proof thus 0 = 0 by North; end;",
    )
    .unwrap();
    (root, lock, client)
}

#[test]
fn offline_doc_counts_descriptions_at_original_declarations() {
    let (root, _, _) = comment_workspace();
    let coast = "\u{feff}::: Module introduction\r\n\
        public lemma Cape: 0 = 0 proof thus 0 = 0; end;\r\n\
        ::: Private note\r\nprivate theorem Cove: 0 = 0 proof thus 0 = 0; end;\r\n\
        :::  \r\n:::\t\r\npublic theorem Reef: 0 = 0 proof thus 0 = 0; end;\r\n\
        :::\r\n::: See `Cape`.\r\nlemma Tide: 0 = 0 proof thus 0 = 0; end;\r\n";
    fs::write(root.join("src/coast.miz"), coast).unwrap();
    // Plain LF without documentation retains no Frontend comment witness.
    fs::write(
        root.join("src/fog.miz"),
        "public lemma Cape: 0 = 0 proof thus 0 = 0; end;\n",
    )
    .unwrap();
    fs::write(root.join("src/view.miz"), "import shelf.front as Sea;").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_mizar"))
        .current_dir(&root)
        .args(["doc", "--locked", "--offline"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let page = fs::read_to_string(root.join("docs/index.html")).unwrap();
    let menu =
        |start: &str, end: &str| page.split_once(start).unwrap().1.split_once(end).unwrap().0;
    let local = menu("Public API of coast\"", "</nav>");
    assert!(local.contains("Present: 1 · Empty: 1 · Missing: 1 · Unknown: 0"));
    assert!(local.contains(">Reef</a> · Empty") && local.contains(">Tide</a> · Present"));
    let fog = menu("Public API of fog\"", "</nav>");
    assert!(fog.contains("Present: 0 · Empty: 0 · Missing: 0 · Unknown: 1"));
    assert!(fog.contains(">Cape</a> · Unknown"));
    let view = menu("Public API of view\"", "</nav>");
    assert!(view.contains("No public declarations") && !view.contains("Source descriptions"));
    let external = menu("<summary>atlas 3.2.1 · bay</summary>", "</details>");
    assert!(external.contains("Present: 1 · Empty: 0 · Missing: 1 · Unknown: 0"));
    assert!(external.contains(">theorem North</a> · Present"));
    assert_eq!(external.matches("href=").count(), 2);
    for (list, name, source) in [
        (local, "Cape", "src/coast.miz:2"),
        (external, "lemma South", "leaf #1/src/bay.miz:9"),
    ] {
        let (before, _) = list
            .split_once(&format!("\">{name}</a> · Missing"))
            .unwrap();
        let (_, anchor) = before.rsplit_once("href=\"#").unwrap();
        let detail = menu(&format!("<div id=\"{anchor}\">"), "</div>");
        assert!(detail.contains(&format!("Source: {source}")));
        assert!(!detail.contains("<blockquote>"));
    }
    for alias in ["Map", "Sea"] {
        assert!(page.contains(&format!(
            "href=\"../leaf%20%231/src/bay.miz\">{alias}.South</a> from atlas 3.2.1 · bay"
        )));
    }
    assert!(page.contains("href=\"../src/coast.miz\"><code>Cape</code></a>"));
    assert!(!page.contains("Cove") && !page.contains("Module introduction"));
    assert!(page.contains("Verification: unknown · Used by: unavailable"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn offline_doc_counts_only_continuously_annotated_descriptions() {
    let (root, _, _) = comment_workspace();
    fs::write(
        root.join("src/coast.miz"),
        "theorem First: 0 = 0 proof thus 0 = 0; end;\n\
         ::: Detached\n@[tag]\n\ntheorem Second: 0 = 0 proof thus 0 = 0; end;\n\
         ::: Attached\n@[tag]\ntheorem Third: 0 = 0 proof thus 0 = 0; end;\n\
         ::: Interrupted\n@[tag]\n:: stop\n@[more]\nlemma Fourth: 0 = 0 proof thus 0 = 0; end;\n\
         ::: Blocked\n@[tag] :: stop\nlemma Fifth: 0 = 0 proof thus 0 = 0; end;\n",
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_mizar"))
        .current_dir(&root)
        .args(["doc", "--locked", "--offline"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let page = fs::read_to_string(root.join("docs/index.html")).unwrap();
    let (_, coast) = page.split_once("Public API of coast\"").unwrap();
    let (menu, _) = coast.split_once("</nav>").unwrap();
    for (name, status, preview) in [
        ("Second", "Missing", "Detached"),
        ("Third", "Present", "Attached"),
        ("Fourth", "Missing", "Interrupted"),
        ("Fifth", "Missing", "Blocked"),
    ] {
        let (_, detail) = page
            .split_once(&format!("Declaration index for {name} ·"))
            .unwrap();
        let (detail, _) = detail.split_once("</div>").unwrap();
        assert!(detail.contains(&format!("<blockquote><p>{preview}</p>")));
        assert!(menu.contains(&format!(">{name}</a> · {status}")), "{menu}");
    }
    assert!(menu.contains("Present: 1 · Empty: 0 · Missing: 4 · Unknown: 0"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn offline_doc_filters_import_names_by_consumer_and_distinct_owner() {
    let (root, _, _) = comment_workspace();
    let src = root.join("src");
    fs::write(
        root.join("bridge/src/back.miz"),
        "import .front as Next; export Next;",
    )
    .unwrap();
    for (module, text) in [
        (
            "coast",
            "public theorem North: 1 = 1 proof thus 1 = 1; end;",
        ),
        (
            "guide",
            "import shelf.front as Sky, .coast as Map, shelf.back as Chart;\n\
             theorem Guide: 0 = 0 proof thus 0 = 0; end;",
        ),
        (
            "vault",
            "private theorem Hidden: 0 = 0 proof thus 0 = 0; end;",
        ),
        (
            "desk",
            "import .vault as Box; theorem Desk: 0 = 0 proof thus 0 = 0; end;",
        ),
        (
            "reader",
            "import .desk as D; theorem Read: 0 = 0 proof thus 0 = 0; end;",
        ),
    ] {
        fs::write(src.join(format!("{module}.miz")), text).unwrap();
    }
    let output = Command::new(env!("CARGO_BIN_EXE_mizar"))
        .current_dir(&root)
        .args(["doc", "--locked", "--offline"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let page = fs::read_to_string(root.join("docs/index.html")).unwrap();
    let imports = |module: &str| {
        page.split_once(&format!("<details><summary>Imports in {module}</summary>"))
            .unwrap()
            .1
            .split_once("</details>")
            .unwrap()
            .0
    };
    let guide = imports("guide");
    let main = imports("main");
    assert_eq!(guide.matches("(ambiguous name)").count(), 1);
    assert!(guide.contains("<dt>North (ambiguous name)</dt>"));
    assert!(guide.contains("<dt>South</dt>"));
    assert_eq!(guide.matches("<dd>").count(), 3);
    assert!(!main.contains("ambiguous") && !main.contains("coast"));
    assert!(!main.contains("Sky.") && !main.contains("Chart."));
    for (view, alias, owner, file) in [
        (guide, "Map", "harbor 0.1.0 · coast", "src/coast.miz:1"),
        (guide, "Sky", "atlas 3.2.1 · bay", "leaf #1/src/bay.miz:6"),
        (guide, "Chart", "atlas 3.2.1 · bay", "leaf #1/src/bay.miz:6"),
        (main, "Map", "atlas 3.2.1 · bay", "leaf #1/src/bay.miz:6"),
    ] {
        let (before, after) = view.split_once(&format!("\">{alias}.North</a>")).unwrap();
        assert!(after.split_once("</dd>").unwrap().0.contains(owner));
        let anchor = before.rsplit_once("href=\"#").unwrap().1;
        let row = page.split_once(&format!("id=\"{anchor}\">")).unwrap().1;
        assert!(row.split_once("</div>").unwrap().0.contains(file));
    }
    assert_eq!(imports("desk").trim(), "<p>No public imports.</p>");
    assert_eq!(imports("reader").trim(), "<p>Import paths unavailable.</p>");
    assert!(!page.contains("Hidden") && !page.contains(root.to_str().unwrap()));
    assert!(!page.contains("<script") && !page.contains("search.json"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn offline_doc_search_groups_access_by_original_declaration() {
    let (root, _, _) = comment_workspace();
    let src = root.join("src");
    for module in ["east", "west"] {
        fs::write(
            src.join(format!("{module}.miz")),
            "public theorem North: 0 = 0 proof thus 0 = 0; end;",
        )
        .unwrap();
    }
    fs::write(
        src.join("guide.miz"),
        "import .west as Map, .east as Chart;\ntheorem Zero: 0 = 0 proof thus 0 = 0; end;",
    )
    .unwrap();
    fs::write(
        src.join("extra.miz"),
        "import shelf.front as Atlas;\ntheorem Alpha: 0 = 0 proof thus 0 = 0; end;",
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_mizar"))
        .current_dir(&root)
        .args(["doc", "--locked", "--offline"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let page = fs::read_to_string(root.join("docs/index.html")).unwrap();
    let (index, body) = page
        .split_once("<h2>Declaration index</h2>")
        .unwrap()
        .1
        .split_once("</ul>")
        .unwrap();
    assert!(index.contains("browser Find") && index.contains("Actual usage: unavailable"));
    assert!(page.contains("Verification: unknown · Used by: unavailable"));
    assert!(!page.contains("<script") && !page.contains("search.json"));
    for hidden in ["Secret", "Anchor", "F.North", "Map.Absent"] {
        assert!(!index.contains(hidden));
    }
    let rows: Vec<_> = index.split("<li>").skip(1).collect();
    let names: Vec<_> = rows
        .iter()
        .map(|row| {
            let (_, link) = row.split_once("\">").unwrap();
            link.split_once("</a>").unwrap().0
        })
        .collect();
    assert_eq!(
        names,
        ["Alpha", "North", "North", "North", "Route", "South", "Zero"]
    );
    for (owner, file, consumer, alias) in [
        ("harbor 0.1.0 · east", "src/east.miz:1", "guide", "Chart"),
        ("harbor 0.1.0 · west", "src/west.miz:1", "guide", "Map"),
        ("atlas 3.2.1 · bay", "leaf #1/src/bay.miz:6", "main", "Map"),
    ] {
        let row = rows[1..4].iter().find(|row| row.contains(owner)).unwrap();
        let anchor = row.split_once('#').unwrap().1.split_once('"').unwrap().0;
        assert!(row.contains(&format!(
            "In {consumer}: <a href=\"#{anchor}\">{alias}.North</a>"
        )));
        assert_eq!(body.matches(&format!("id=\"{anchor}\"")).count(), 1);
        let target = body.split_once(&format!("id=\"{anchor}\"")).unwrap().1;
        let (declaration, _) = target.split_once("</div>").unwrap();
        assert!(declaration.contains(&format!("Source: {file}")));
        if consumer == "main" {
            assert!(row.contains(&format!("In extra: <a href=\"#{anchor}\">Atlas.North</a>")));
            assert_eq!(row.matches("(re-export via front)").count(), 2);
        } else {
            assert_eq!(row.matches("<br>In ").count(), 1);
            assert!(!row.contains("re-export"));
        }
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn offline_doc_returns_to_the_exact_declaration_and_owning_module() {
    let root = std::env::temp_dir().join(format!("mizar-doc-buoys-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    for (dir, name, version, extra) in [
        (
            "",
            "buoys",
            "0.1.0",
            "[workspace]\nexclude=['ebb','flow']\n[dependencies]\nearly={package='tides',path='ebb'}\nlate={package='tides',path='flow'}",
        ),
        ("ebb", "tides", "1.0.0", ""),
        ("flow", "tides", "2.0.0", ""),
    ] {
        let package = root.join(dir);
        fs::create_dir_all(package.join("src")).unwrap();
        fs::write(package.join("src/lib.rs"), "").unwrap();
        fs::write(
            package.join("Cargo.toml"),
            format!("[package]\nname='{name}'\nversion='{version}'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n{extra}\n"),
        )
        .unwrap();
    }
    let lock = "version = 4\n[[package]]\nname='buoys'\nversion='0.1.0'\ndependencies=['tides 1.0.0','tides 2.0.0']\n[[package]]\nname='tides'\nversion='1.0.0'\n[[package]]\nname='tides'\nversion='2.0.0'\n";
    let owner = "::: concealed prose\nprivate theorem Reef: 4 = 4 proof thus 4 = 4; end;\npublic theorem Buoy: 4 = 4 proof thus 4 = 4 by Reef; end;\n";
    let relay = "import .shoal as Coast; export Coast;";
    let inputs = [
        ("Cargo.lock", lock),
        ("ebb/src/gate.miz", relay),
        ("flow/src/gate.miz", relay),
        ("ebb/src/shoal.miz", owner),
        ("flow/src/shoal.miz", owner),
        ("src/shoal.miz", owner),
        (
            "src/shoal'.miz",
            "import early.gate as Low, late.gate as High, early.shoal as Direct, .shoal as Home;\npublic theorem Buoy: 4 = 4 by Home.Buoy;\n",
        ),
    ];
    for (file, raw) in inputs {
        fs::write(root.join(file), raw).unwrap();
    }
    let output = Command::new(env!("CARGO_BIN_EXE_mizar"))
        .current_dir(&root)
        .args(["doc", "--locked", "--offline"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let page = fs::read_to_string(root.join("docs/index.html")).unwrap();
    let (_, declarations) = page.split_once("<h2>Declaration index</h2>").unwrap();
    let (index, body) = declarations.split_once("</ul>").unwrap();
    assert_eq!(index.matches("<li>").count(), 4);
    assert_eq!(body.matches(">Declaration index</a>").count(), 4);
    for (origin, file, access, module) in [
        ("buoys 0.1.0 · shoal", "src/shoal.miz:3", "Home", "shoal"),
        (
            "buoys 0.1.0 · shoal&#39;",
            "src/shoal&#39;.miz:2",
            "",
            "shoal%27",
        ),
        ("tides 1.0.0 · shoal", "ebb/src/shoal.miz:3", "Low", ""),
        ("tides 2.0.0 · shoal", "flow/src/shoal.miz:3", "High", ""),
    ] {
        let location = format!("{origin} · {file}");
        let row = index
            .split("<li>")
            .find(|row| row.contains(&location))
            .unwrap();
        let (_, target) = row.split_once("href=\"#").unwrap();
        let (anchor, _) = target.split_once('"').unwrap();
        assert!(row.contains(&format!("href=\"#{anchor}\">Buoy</a>")));
        if !access.is_empty() {
            assert!(row.contains(&format!("href=\"#{anchor}\">{access}.Buoy</a>")));
        }
        if module.is_empty() {
            assert!(row.contains("(re-export via gate)"));
            assert_eq!(
                row.contains(&format!("href=\"#{anchor}\">Direct.Buoy</a>")),
                access == "Low"
            );
        }
        assert_eq!(page.matches(&format!("id=\"{anchor}\"")).count(), 1);
        let (_, tail) = body.split_once(&format!("<div id=\"{anchor}\">")).unwrap();
        let (detail, _) = tail.split_once("</div>").unwrap();
        assert!(detail.contains(&format!("Source: {file}")));
        let (link, _) = detail.split_once("\">Declaration index</a>").unwrap();
        let (_, back) = link.rsplit_once("href=\"#").unwrap();
        assert_eq!(page.matches(&format!("id=\"{back}\"")).count(), 1);
        assert!(row.contains(&format!("id=\"{back}\"")));
        assert_eq!(
            detail.matches("href=\"#").count(),
            if module.is_empty() { 1 } else { 2 }
        );
        if !module.is_empty() {
            let name = module.replace("%27", "&#39;");
            assert!(detail.contains(&format!("href=\"#{module}\">Module {name}</a>")));
            assert_eq!(page.matches(&format!("id=\"{name}\"")).count(), 1);
            let (_, section) = body
                .split_once(&format!("<section id=\"{name}\">"))
                .unwrap();
            assert!(section.split_once("</section>").unwrap().0.contains(detail));
        }
    }
    assert!(page.contains("Verification: unknown · Used by: unavailable"));
    assert!(page.contains("Actual usage: unavailable"));
    for hidden in ["Reef", "concealed prose", "shoal'", root.to_str().unwrap()] {
        assert!(!page.contains(hidden));
    }
    for (file, raw) in inputs {
        assert_eq!(fs::read(root.join(file)).unwrap(), raw.as_bytes());
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn offline_doc_navigates_public_kinds_by_original_owner() {
    let root = std::env::temp_dir().join(format!("mizar-doc-kinds-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    for (dir, name, version, extra) in [
        (
            "",
            "quays",
            "0.3.0",
            "[workspace]\nexclude=['old','new']\n[dependencies]\nfirst={package='charts',path='old'}\nsecond={package='charts',path='new'}",
        ),
        ("old", "charts", "1.2.0", ""),
        ("new", "charts", "2.2.0", ""),
    ] {
        let package = root.join(dir);
        fs::create_dir_all(package.join("src")).unwrap();
        fs::write(package.join("src/lib.rs"), "").unwrap();
        fs::write(
            package.join("Cargo.toml"),
            format!("[package]\nname='{name}'\nversion='{version}'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n{extra}\n"),
        )
        .unwrap();
    }
    fs::write(
        root.join("Cargo.lock"),
        "version = 4\n[[package]]\nname='quays'\nversion='0.3.0'\ndependencies=['charts 1.2.0','charts 2.2.0']\n[[package]]\nname='charts'\nversion='1.2.0'\n[[package]]\nname='charts'\nversion='2.2.0'\n",
    )
    .unwrap();
    for dir in ["old", "new"] {
        fs::write(
            root.join(dir).join("src/marks.miz"),
            "private lemma Veil: 5 = 5 proof thus 5 = 5; end;\npublic lemma Point: 5 = 5 proof thus 5 = 5 by Veil; end;\n",
        )
        .unwrap();
    }
    fs::write(
        root.join("old/src/portal.miz"),
        "import .marks as Pins; export Pins;",
    )
    .unwrap();
    fs::write(
        root.join("src/quay'.miz"),
        "import first.portal as Relay, first.marks as Direct, second.marks as Next;\n\
         public lemma Point: 5 = 5 proof thus 5 = 5; end;\n\
         public theorem Course: 5 = 5 proof thus 5 = 5 by Point; end;\n",
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_mizar"))
        .current_dir(&root)
        .args(["doc", "--locked", "--offline"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let page = fs::read_to_string(root.join("docs/index.html")).unwrap();
    let (_, menu) = page.split_once("<h2>Declarations by kind</h2>").unwrap();
    let (menu, rest) = menu.split_once("</nav>").unwrap();
    let (_, index) = rest.split_once("<h2>Declaration index</h2>").unwrap();
    let (index, body) = index.split_once("</ul>").unwrap();
    assert_eq!(menu.matches("<summary>").count(), 2);
    assert_eq!(menu.matches("<a ").count(), 4);
    assert_eq!(index.matches("<li>").count(), 4);
    let local = "quays 0.3.0 · quay&#39;";
    for (kind, name, scope, owner, file) in [
        ("lemma", "Point", "Local", local, "src/quay&#39;.miz:2"),
        ("theorem", "Course", "Local", local, "src/quay&#39;.miz:3"),
        (
            "lemma",
            "Point",
            "External",
            "charts 1.2.0 · marks",
            "old/src/marks.miz:2",
        ),
        (
            "lemma",
            "Point",
            "External",
            "charts 2.2.0 · marks",
            "new/src/marks.miz:2",
        ),
    ] {
        let (_, group) = menu
            .split_once(&format!("<summary>{kind}</summary>"))
            .unwrap();
        let (group, _) = group.split_once("</details>").unwrap();
        let (before, _) = group
            .split_once(&format!("\">{name} · {scope} · {owner}</a>"))
            .unwrap();
        let (_, target) = before.rsplit_once("href=\"#").unwrap();
        let id = format!("id=\"{target}\"");
        assert_eq!(page.matches(&id).count(), 1);
        let (_, row) = index.split_once(&id).unwrap();
        let (row, _) = row.split_once("</li>").unwrap();
        let (_, link) = row.split_once("href=\"#").unwrap();
        let (anchor, _) = link.split_once('"').unwrap();
        assert!(row.contains(&format!(">{name}</a> · {kind} · {owner} · {file}")));
        if file.starts_with("old/") {
            assert!(
                row.contains("Direct.Point</a>")
                    && row.contains("Relay.Point</a> (re-export via portal)")
            );
        }
        assert_eq!(page.matches(&format!("id=\"{anchor}\"")).count(), 1);
        let (_, detail) = body.split_once(&format!("<div id=\"{anchor}\">")).unwrap();
        assert!(
            detail
                .split_once("</div>")
                .unwrap()
                .0
                .contains(&format!("Source: {file}"))
        );
    }
    assert!(page.contains("Verification: unknown · Used by: unavailable"));
    assert!(page.contains("Actual usage: unavailable"));
    for hidden in [
        "Veil",
        "quay'",
        "<script",
        "search.json",
        root.to_str().unwrap(),
    ] {
        assert!(!page.contains(hidden));
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn offline_doc_links_original_declarations_to_consumer_access_paths() {
    let root = std::env::temp_dir().join(format!("mizar-doc-ridges-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    for (dir, name, version, extra) in [
        (
            "",
            "trails",
            "0.1.0",
            "[workspace]\nexclude=['low','high']\n[dependencies]\nold={package='ridges',path='low'}\nnewer={package='ridges',path='high'}",
        ),
        ("low", "ridges", "1.0.0", ""),
        ("high", "ridges", "2.0.0", ""),
    ] {
        let package = root.join(dir);
        fs::create_dir_all(package.join("src")).unwrap();
        fs::write(package.join("src/lib.rs"), "").unwrap();
        fs::write(
            package.join("Cargo.toml"),
            format!("[package]\nname='{name}'\nversion='{version}'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n{extra}\n"),
        )
        .unwrap();
    }
    let summit = "private theorem Cave: 6 = 6 proof thus 6 = 6; end;\npublic theorem Peak: 6 = 6 proof thus 6 = 6 by Cave; end;\n";
    for (file, raw) in [
        (
            "Cargo.lock",
            "version = 4\n[[package]]\nname='trails'\nversion='0.1.0'\ndependencies=['ridges 1.0.0','ridges 2.0.0']\n[[package]]\nname='ridges'\nversion='1.0.0'\n[[package]]\nname='ridges'\nversion='2.0.0'\n",
        ),
        ("low/src/summit.miz", summit),
        ("high/src/summit.miz", summit),
        ("src/summit.miz", summit),
        ("low/src/pass.miz", "import .summit as Hill; export Hill;"),
        (
            "src/east'.miz",
            "import old.summit as Map, old.pass as Ridge, newer.summit as Trail, .summit as Home;\n\
             public theorem East: 6 = 6 proof thus 6 = 6; end;",
        ),
        (
            "src/west.miz",
            "import newer.summit as Map, old.summit as Trail;\n\
             public theorem West: 6 = 6 proof thus 6 = 6; end;",
        ),
        (
            "src/vault.miz",
            "private theorem Mine: 0 = 0 proof thus 0 = 0; end;",
        ),
        (
            "src/desk.miz",
            "import .vault as Box; public theorem Peak: 0 = 0 proof thus 0 = 0; end;",
        ),
        (
            "src/reader.miz",
            "import .desk as Book; theorem Read: 0 = 0 proof thus 0 = 0; end;",
        ),
    ] {
        fs::write(root.join(file), raw).unwrap();
    }
    let output = Command::new(env!("CARGO_BIN_EXE_mizar"))
        .current_dir(&root)
        .args(["doc", "--locked", "--offline"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let page = fs::read_to_string(root.join("docs/index.html")).unwrap();
    let (views, declarations) = page.split_once("<h2>Declaration index</h2>").unwrap();
    let (index, body) = declarations.split_once("</ul>").unwrap();
    let imports = |module: &str| {
        let (_, view) = views
            .split_once(&format!("<summary>Imports in {module}</summary>"))
            .unwrap();
        view.split_once("</details>").unwrap().0.trim()
    };
    assert_eq!(imports("desk"), "<p>No public imports.</p>");
    assert_eq!(imports("reader"), "<p>Import paths unavailable.</p>");
    assert_eq!(index.matches(">Peak</a>").count(), 4);
    assert_eq!(index.matches("<br>In ").count(), 6);
    assert_eq!(index.matches("href=\"#access-").count(), 6);
    assert_eq!(views.matches("id=\"access-").count(), 6);
    let east = "east&#39;";
    let relay = " (re-export via pass)";
    for (owner, file, paths) in [
        (
            "ridges 1.0.0 · summit",
            "low/src/summit.miz:2",
            &[
                (east, "Map", ""),
                (east, "Ridge", relay),
                ("west", "Trail", ""),
            ][..],
        ),
        (
            "ridges 2.0.0 · summit",
            "high/src/summit.miz:2",
            &[(east, "Trail", ""), ("west", "Map", "")],
        ),
        (
            "trails 0.1.0 · summit",
            "src/summit.miz:2",
            &[(east, "Home", "")],
        ),
        ("trails 0.1.0 · desk", "src/desk.miz:1", &[]),
    ] {
        let location = format!("{owner} · {file}");
        let row = index
            .split("<li>")
            .find(|row| row.contains(&location))
            .unwrap();
        let (_, link) = row.split_once("href=\"#").unwrap();
        let (anchor, _) = link.split_once("\">Peak</a>").unwrap();
        assert_eq!(page.matches(&format!("id=\"{anchor}\"")).count(), 1);
        let (_, detail) = body.split_once(&format!("<div id=\"{anchor}\">")).unwrap();
        let (detail, _) = detail.split_once("</div>").unwrap();
        assert!(detail.contains(&format!("Source: {file}")));
        assert!(detail.contains(&format!("href=\"#index-{anchor}\"")));
        assert_eq!(page.matches(&format!("id=\"index-{anchor}\"")).count(), 1);
        assert!(row.contains(&format!("id=\"index-{anchor}\"")));
        assert_eq!(row.matches("<br>In ").count(), paths.len());
        for (consumer, alias, via) in paths {
            let (_, link) = row
                .split_once(&format!(
                    "<br>In {consumer}: <a href=\"#{anchor}\">{alias}.Peak</a>{via} · <a href=\"#"
                ))
                .unwrap();
            let (target, _) = link
                .split_once(&format!("\">Imports in {consumer}</a>"))
                .unwrap();
            assert_eq!(page.matches(&format!("id=\"{target}\"")).count(), 1);
            let (_, entry) = imports(consumer)
                .split_once(&format!(
                    "<a id=\"{target}\" href=\"#{anchor}\">{alias}.Peak</a>{via} · "
                ))
                .unwrap();
            assert!(entry.split_once("</dd>").unwrap().0.contains(&location));
        }
    }
    assert!(page.contains("Verification: unknown · Used by: unavailable"));
    assert!(index.contains("Actual usage: unavailable"));
    for hidden in [
        "Cave",
        "Mine",
        "Book.Peak",
        "Hill.Peak",
        "east'",
        "<script",
        root.to_str().unwrap(),
    ] {
        assert!(!page.contains(hidden));
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn offline_doc_links_comment_references_to_original_details() {
    let root = std::env::temp_dir().join(format!("mizar-doc-peaks-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    for (dir, name, version, extra) in [
        (
            "",
            "guidebook",
            "0.1.0",
            "[workspace]\nexclude=['low','high']\n[dependencies]\nold={package='ridges',path='low'}\nnewer={package='ridges',path='high'}",
        ),
        ("low", "ridges", "1.0.0", ""),
        ("high", "ridges", "2.0.0", ""),
    ] {
        let package = root.join(dir);
        fs::create_dir_all(package.join("src")).unwrap();
        fs::write(package.join("src/lib.rs"), "").unwrap();
        fs::write(
            package.join("Cargo.toml"),
            format!("[package]\nname='{name}'\nversion='{version}'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n{extra}\n"),
        )
        .unwrap();
    }
    let summit = "private theorem Cave: 6 = 6 proof thus 6 = 6; end;
::: Neighbour `Slope`, outside `Map.Slope`.
public theorem Peak: 6 = 6 proof thus 6 = 6 by Cave; end;
public theorem Slope: 6 = 6 proof thus 6 = 6; end;";
    let guide =
        "import old.summit as Map, old.pass as Ridge, newer.summit as Trail, .summit as Home;
::: Compare `Local`, `Home.Peak`, `Map.Peak`, [slope](Map.Slope) and `Trail.Peak`.
::: Skip `Peak`, `Map.Cave`, `Map.Peak + 1` and ![image](Trail.Slope).
:::
::: @see Ridge.Peak
public theorem Route: 6 = 6 proof thus 6 = 6; end;
::: Unresolved `Missing`.
public theorem Local: 6 = 6 proof thus 6 = 6; end;";
    for (file, raw) in [
        (
            "Cargo.lock",
            "version = 4\n[[package]]\nname='guidebook'\nversion='0.1.0'\ndependencies=['ridges 1.0.0','ridges 2.0.0']\n[[package]]\nname='ridges'\nversion='1.0.0'\n[[package]]\nname='ridges'\nversion='2.0.0'\n",
        ),
        ("low/src/summit.miz", summit),
        ("high/src/summit.miz", summit),
        ("src/summit.miz", summit),
        ("low/src/pass.miz", "import .summit as Hill; export Hill;"),
        ("src/guide.miz", guide),
    ] {
        fs::write(root.join(file), raw).unwrap();
    }
    let output = Command::new(env!("CARGO_BIN_EXE_mizar"))
        .current_dir(&root)
        .args(["doc", "--locked", "--offline"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let page = fs::read_to_string(root.join("docs/index.html")).unwrap();
    let (_, route) = page.split_once("<h3>theorem Route</h3>").unwrap();
    let (route, _) = route.split_once("</div>").unwrap();
    let (_, preview) = route.split_once("<blockquote>").unwrap();
    let adjacent = "</blockquote>\n<nav aria-label=\"Comment references\">";
    let (comment, list) = preview.split_once(adjacent).unwrap();
    let low = "low/src/summit.miz";
    let high = "high/src/summit.miz";
    let home = "src/summit.miz";
    let expected = [
        ("Local", "<code>Local</code>", "src/guide.miz", 8),
        ("Home.Peak", "<code>Home.Peak</code>", home, 3),
        ("Map.Peak", "<code>Map.Peak</code>", low, 3),
        ("Map.Slope", "slope", low, 4),
        ("Trail.Peak", "<code>Trail.Peak</code>", high, 3),
        ("Ridge.Peak", "Ridge.Peak", low, 3),
    ];
    assert_eq!(comment.matches("<a ").count(), expected.len());
    assert_eq!(list.matches("<li>").count(), expected.len());
    let mut direct = None;
    for (name, display, file, line) in expected {
        assert!(comment.contains(&format!("<a href=\"../{file}\">{display}</a>")));
        let (before, _) = list.split_once(&format!("\">{name}</a>")).unwrap();
        let anchor = before.rsplit_once("href=\"#").unwrap().1;
        let marker = format!("<div id=\"{anchor}\">");
        assert_eq!(page.matches(&marker).count(), 1);
        let (_, target) = page.split_once(&marker).unwrap();
        let (detail, _) = target.split_once("</div>").unwrap();
        assert!(
            detail.contains(&format!("Source: {file}:{line}")),
            "{detail}"
        );
        if name == "Map.Peak" {
            direct = Some(anchor);
        } else if name == "Ridge.Peak" {
            assert_eq!(Some(anchor), direct);
        }
        if name == "Local" {
            assert!(detail.contains("Unresolved") && !detail.contains(adjacent));
        }
        if file == home {
            assert!(page.find(adjacent).unwrap() < page.find(&marker).unwrap());
            assert!(detail.contains("<h3>theorem Peak</h3>"));
        }
        if file == low || file == high {
            let version = if file == low { "1.0.0" } else { "2.0.0" };
            assert!(detail.contains(&format!("from ridges {version} · summit")));
        }
        if name.ends_with(".Peak") {
            // The owner's prose can see Slope, but never the consumer's Map alias.
            let (note, links) = detail.split_once(adjacent).unwrap();
            assert!(note.contains(&format!("<a href=\"../{file}\"><code>Slope</code></a>")));
            assert!(note.contains("outside <code>Map.Slope</code>"));
            assert_eq!(links.matches("<li>").count(), 1);
            let (before, _) = links.split_once("\">Slope</a>").unwrap();
            let slope = before.rsplit_once("href=\"#").unwrap().1;
            let (_, target) = page.split_once(&format!("<div id=\"{slope}\">")).unwrap();
            let (target, _) = target.split_once("</div>").unwrap();
            assert!(target.contains(&format!("Source: {file}:4")));
        }
    }
    assert!(comment.contains("<code>Peak</code>, <code>Map.Cave</code>"));
    assert!(!page.contains("theorem Cave") && !page.contains("pass.miz"));
    assert!(page.contains("Verification: unknown · Used by: unavailable"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn offline_doc_groups_each_modules_own_public_declarations() {
    let root = std::env::temp_dir().join(format!("mizar-doc-orchard-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    for (dir, name, version, extra) in [
        (
            "",
            "orchard",
            "0.4.0",
            "[workspace]\nexclude=['early','late']\n[dependencies]\nspring={package='grove',path='early'}\nautumn={package='grove',path='late'}",
        ),
        ("early", "grove", "1.0.0", ""),
        ("late", "grove", "2.0.0", ""),
    ] {
        let package = root.join(dir);
        fs::create_dir_all(package.join("src")).unwrap();
        fs::write(package.join("src/lib.rs"), "").unwrap();
        fs::write(
            package.join("Cargo.toml"),
            format!("[package]\nname='{name}'\nversion='{version}'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n{extra}\n"),
        )
        .unwrap();
    }
    let bud = "public lemma Bud: 8 = 8 proof thus 8 = 8; end;\n";
    for (file, contents) in [
        (
            "Cargo.lock",
            "version = 4\n[[package]]\nname='orchard'\nversion='0.4.0'\ndependencies=['grove 1.0.0','grove 2.0.0']\n[[package]]\nname='grove'\nversion='1.0.0'\n[[package]]\nname='grove'\nversion='2.0.0'\n",
        ),
        ("early/src/tree.miz", bud),
        ("late/src/tree.miz", bud),
        ("early/src/row.miz", "import .tree as Elm; export Elm;"),
        ("src/tree.miz", bud),
        ("src/fallow.miz", ""),
        ("src/nursery.miz", "import spring.tree as Sapling;"),
        (
            "src/bed'.miz",
            "import .tree as Here, spring.row as Row, autumn.tree as Far;
private lemma Root: 8 = 8 proof thus 8 = 8; end;
public lemma Bud: 8 = 8 proof thus 8 = 8 by Root; end;
::: Compare `Bud`, `Here.Bud`, `Row.Bud` and `Far.Bud`.
public theorem Bloom: 8 = 8 proof thus 8 = 8 by Bud; end;
public lemma Seed: 8 = 8 proof thus 8 = 8; end;",
        ),
    ] {
        fs::write(root.join(file), contents).unwrap();
    }
    let output = Command::new(env!("CARGO_BIN_EXE_mizar"))
        .current_dir(&root)
        .args(["doc", "--locked", "--offline"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let page = fs::read_to_string(root.join("docs/index.html")).unwrap();
    let bed = "bed&#39;";
    assert_eq!(page.matches("<h3>Public API</h3>").count(), 4);
    let plants = [
        ("lemma", "Bud", 3),
        ("lemma", "Seed", 6),
        ("theorem", "Bloom", 5),
    ];
    for (module, fragment, kinds, expected) in [
        ("fallow", "fallow", 0, &[][..]),
        ("nursery", "nursery", 0, &[][..]),
        (bed, "bed%27", 2, &plants[..]),
        ("tree", "tree", 1, &[("lemma", "Bud", 1)][..]),
    ] {
        assert_eq!(page.matches(&format!("id=\"{module}\"")).count(), 1);
        assert!(page.contains(&format!("href=\"#{fragment}\">{module}</a>")));
        let section = format!("<section id=\"{module}\"><h2>{module}</h2>\n");
        let (_, body) = page.split_once(&section).unwrap();
        let (body, _) = body.split_once("</section>").unwrap();
        let (api, details) = body.split_once("</nav>").unwrap();
        assert!(api.starts_with(&format!("<nav aria-label=\"Public API of {module}\">")));
        assert_eq!(api.matches("<h4>").count(), kinds);
        assert_eq!(api.matches("href=").count(), expected.len());
        assert_eq!(
            api.contains("No public declarations in this module."),
            expected.is_empty()
        );
        if module == "nursery" {
            assert!(details.contains("Sapling.Bud</a> from grove 1.0.0"));
        }
        for (kind, name, line) in expected {
            let (_, group) = api.split_once(&format!("<h4>{kind}</h4>")).unwrap();
            let (group, _) = group.split_once("</ul>").unwrap();
            let (before, _) = group.split_once(&format!("\">{name}</a>")).unwrap();
            let (_, anchor) = before.rsplit_once("href=\"#").unwrap();
            assert_eq!(page.matches(&format!("id=\"{anchor}\"")).count(), 1);
            let (_, detail) = details
                .split_once(&format!("<div id=\"{anchor}\">"))
                .unwrap();
            let (detail, _) = detail.split_once("</div>").unwrap();
            assert!(detail.contains(&format!("<h3>{kind} {name}</h3>")));
            assert!(detail.contains(&format!("Source: src/{module}.miz:{line}</a>")));
            assert!(detail.contains(&format!("href=\"#{fragment}\">Module {module}</a>")));
        }
    }
    let (_, bloom) = page.split_once("<h3>theorem Bloom</h3>").unwrap();
    let (bloom, _) = bloom.split_once("</div>").unwrap();
    let (_, refs) = bloom
        .split_once("</blockquote>\n<nav aria-label=\"Comment references\">")
        .unwrap();
    assert_eq!(refs.matches("<li>").count(), 4);
    for (label, location) in [
        ("Bud", "orchard 0.4.0 · bed&#39; · src/bed&#39;.miz:3"),
        ("Here.Bud", "orchard 0.4.0 · tree · src/tree.miz:1"),
        ("Row.Bud", "grove 1.0.0 · tree · early/src/tree.miz:1"),
        ("Far.Bud", "grove 2.0.0 · tree · late/src/tree.miz:1"),
    ] {
        assert!(refs.contains(&format!(">{label}</a> · lemma · {location}")));
    }
    assert!(page.contains("Row.Bud</a> (re-export via row)"));
    assert!(page.contains("Verification: unknown · Used by: unavailable"));
    assert!(!page.contains("Root") && !page.contains("<script"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn offline_doc_navigates_external_originals_and_workspace_paths() {
    let root = std::env::temp_dir().join(format!("mizar-doc-canal-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    for (dir, name, version, extra) in [
        (
            "",
            "canal",
            "0.1.0",
            "[workspace]\nexclude=['upper','lower']\n[dependencies]\nold={package='locks',path='upper'}\nnewer={package='locks',path='lower'}",
        ),
        ("upper", "locks", "1.2.0", ""),
        ("lower", "locks", "2.3.0", ""),
    ] {
        let package = root.join(dir);
        fs::create_dir_all(package.join("src")).unwrap();
        fs::write(package.join("src/lib.rs"), "").unwrap();
        fs::write(
            package.join("Cargo.toml"),
            format!("[package]\nname='{name}'\nversion='{version}'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n{extra}\n"),
        )
        .unwrap();
    }
    let gate = "private lemma Bolt: 4 = 4 proof thus 4 = 4; end;
public theorem Gate: 4 = 4 proof thus 4 = 4 by Bolt; end;";
    for (file, input) in [
        (
            "Cargo.lock",
            "version = 4\n[[package]]\nname='canal'\nversion='0.1.0'\ndependencies=['locks 1.2.0','locks 2.3.0']\n[[package]]\nname='locks'\nversion='1.2.0'\n[[package]]\nname='locks'\nversion='2.3.0'\n",
        ),
        ("upper/src/pool.miz", gate),
        ("upper/src/bank.miz", gate),
        ("lower/src/pool.miz", gate),
        ("src/pool.miz", gate),
        ("upper/src/lift.miz", "import .pool as Water; export Water;"),
        (
            "src/boat'.miz",
            "import old.lift as A, old.pool as B, newer.pool as C, old.bank as D, .pool as E;",
        ),
        ("src/dock.miz", "import newer.pool as B, old.pool as C;"),
    ] {
        fs::write(root.join(file), input).unwrap();
    }
    let mut command = Command::new(env!("CARGO_BIN_EXE_mizar"));
    command
        .current_dir(&root)
        .args(["doc", "--locked", "--offline"]);
    let output = command.output().unwrap();
    assert!(output.status.success(), "{output:?}");
    let docs = root.join("docs");
    let page = fs::read_to_string(docs.join("index.html")).unwrap();
    let (views, declarations) = page.split_once("<h2>Declaration index</h2>").unwrap();
    let (index, body) = declarations.split_once("</ul>").unwrap();
    let (_, external) = views.split_once("<h2>External declarations</h2>").unwrap();
    let (external, _) = external.split_once("</nav>").unwrap();
    assert_eq!(external.matches("<summary>").count(), 3);
    assert_eq!(external.matches("href=").count(), 3);
    assert_eq!(index.matches(">Gate</a>").count(), 4);
    assert_eq!(body.matches("href=\"#access-").count(), 6);
    let boat = "boat&#39;";
    for (owner, file, paths) in [
        (
            "locks 1.2.0 · pool",
            "upper/src/pool.miz",
            &[
                (boat, "A", " (re-export via lift)"),
                (boat, "B", ""),
                ("dock", "C", ""),
            ][..],
        ),
        (
            "locks 1.2.0 · bank",
            "upper/src/bank.miz",
            &[(boat, "D", "")][..],
        ),
        (
            "locks 2.3.0 · pool",
            "lower/src/pool.miz",
            &[(boat, "C", ""), ("dock", "B", "")][..],
        ),
    ] {
        let (_, group) = external
            .split_once(&format!("<summary>{owner}</summary>"))
            .unwrap();
        let (group, _) = group.split_once("</details>").unwrap();
        let (_, link) = group.split_once("href=\"#").unwrap();
        let (anchor, _) = link.split_once("\">theorem Gate</a>").unwrap();
        let (_, detail) = body.split_once(&format!("<div id=\"{anchor}\">")).unwrap();
        let (detail, rest) = detail.split_once("</div>\n").unwrap();
        assert!(detail.contains(&format!("Source: {file}:2")));
        assert!(detail.contains(&format!("href=\"#index-{anchor}\"")));
        let (_, entry) = index.split_once(&format!("id=\"index-{anchor}\"")).unwrap();
        let (entry, _) = entry.split_once("</li>").unwrap();
        assert!(entry.contains(&format!(
            "href=\"#{anchor}\">Gate</a> · theorem · {owner} · {file}:2"
        )));
        let routes = rest
            .strip_prefix("<nav aria-label=\"Import paths in this workspace\">")
            .unwrap();
        let (routes, _) = routes.split_once("</nav>").unwrap();
        assert_eq!(routes.matches("href=").count(), paths.len());
        for (consumer, alias, via) in paths {
            let (before, _) = routes
                .split_once(&format!("\">{consumer}: {alias}.Gate</a>{via}</li>"))
                .unwrap();
            let (_, target) = before.rsplit_once("href=\"#").unwrap();
            assert!(entry.contains(&format!("href=\"#{target}\">Imports in {consumer}</a>")));
            let (_, imports) = views
                .split_once(&format!("<summary>Imports in {consumer}</summary>"))
                .unwrap();
            let (imports, _) = imports.split_once("</details>").unwrap();
            assert!(imports.contains(&format!(
                "id=\"{target}\" href=\"#{anchor}\">{alias}.Gate</a>{via} · "
            )));
        }
    }
    assert!(page.contains("Verification: unknown · Used by: unavailable"));
    assert!(page.contains("Actual usage: unavailable"));
    assert!(!page.contains("Bolt") && !page.contains("<script"));
    fs::rename(&docs, root.join("original")).unwrap();
    let boat = root.join("src/boat'.miz");
    for (name, reason) in [("Bolt", "name.private"), ("Absent", "name.unresolved")] {
        fs::write(
            &boat,
            format!("import old.pool as Lock; theorem Sail: 4 = 4 by Lock.{name};"),
        )
        .unwrap();
        let output = command.output().unwrap();
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(reason),
            "{output:?}"
        );
        assert!(!docs.exists());
    }
    fs::write(boat, "import .pool as Local;").unwrap();
    fs::write(root.join("src/dock.miz"), "").unwrap();
    let output = command.output().unwrap();
    assert!(output.status.success(), "{output:?}");
    let local = fs::read_to_string(docs.join("index.html")).unwrap();
    assert!(local.contains("Local.Gate") && local.contains("<h2>Declaration index</h2>"));
    assert!(
        !local.contains("External declarations")
            && !local.contains("Import paths in this workspace")
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn offline_doc_shows_only_witnessed_original_headings() {
    let root = std::env::temp_dir().join(format!("mizar-doc-prism-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    for (dir, name, version, extra) in [
        (
            "",
            "prism",
            "0.2.0",
            "[workspace]\nexclude=['red','blue']\n[dependencies]\nfirst={package='ray',path='red'}\nsecond={package='ray',path='blue'}",
        ),
        ("red", "ray", "1.0.0", ""),
        ("blue", "ray", "2.0.0", ""),
    ] {
        let package = root.join(dir);
        fs::create_dir_all(package.join("src")).unwrap();
        fs::write(package.join("src/lib.rs"), "").unwrap();
        fs::write(package.join("Cargo.toml"), format!(
            "[package]\nname='{name}'\nversion='{version}'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n{extra}\n"
        )).unwrap();
    }
    for (file, text) in [
        (
            "Cargo.lock",
            "version = 4\n[[package]]\nname='prism'\nversion='0.2.0'\ndependencies=['ray 1.0.0','ray 2.0.0']\n[[package]]\nname='ray'\nversion='1.0.0'\n[[package]]\nname='ray'\nversion='2.0.0'\n",
        ),
        (
            "src/view.miz",
            "import first.glass as A, first.origin' as B, second.origin' as C;",
        ),
        ("red/src/glass.miz", "import .origin' as Base; export Base;"),
        (
            "red/src/origin'.miz",
            "\u{feff}private lemma Hidden: 1 = 1 proof thus 1 = 1; end;\r\n:: stray theorem Ray': 9 = 9\r\n  public theorem  Ray': 1\r\n  = 1 proof thus 1 = 1 by Hidden; end;",
        ),
        (
            "blue/src/origin'.miz",
            "\n    public theorem Ray': 2 = 2 proof thus 2 = 2; end;",
        ),
        (
            "src/plain.miz",
            "public lemma Near: 3 = 3 proof thus 3 = 3; end;\npublic theorem Gap: 4 = :: interrupted\n4 proof thus 4 = 4; end;",
        ),
    ] {
        fs::write(root.join(file), text).unwrap();
    }
    let output = Command::new(env!("CARGO_BIN_EXE_mizar"))
        .current_dir(&root)
        .args(["doc", "--locked", "--offline"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let page = fs::read_to_string(root.join("docs/index.html")).unwrap();
    assert_eq!(page.matches("<summary>Original declaration").count(), 3);
    for (owner, location, heading) in [
        (
            "ray 1.0.0 · origin&#39;",
            "red/src/origin&#39;.miz:3:10",
            "theorem  Ray&#39;: 1\r\n  = 1",
        ),
        (
            "ray 2.0.0 · origin&#39;",
            "blue/src/origin&#39;.miz:2:12",
            "theorem Ray&#39;: 2 = 2",
        ),
        (
            "prism 0.2.0 · plain",
            "src/plain.miz:1:8",
            "lemma Near: 3 = 3",
        ),
    ] {
        let marker = format!(
            "<summary>Original declaration · {owner} · {location}</summary><pre><code>{heading}</code></pre>"
        );
        let (before, _) = page.split_once(&marker).expect(&page);
        let (_, detail) = before.rsplit_once("<div id=\"source-").unwrap();
        assert!(!detail.contains("</div>") && detail.contains(&format!(" · {owner}\"")));
    }
    assert!(page.contains("A.Ray&#39;</a> (re-export via glass)"));
    assert!(page.contains("<code>theorem Gap : 4 = 4</code>"));
    for hidden in [
        "Hidden",
        "stray",
        "9 = 9",
        "interrupted",
        "proof",
        "thus",
        root.to_str().unwrap(),
    ] {
        assert!(!page.contains(hidden), "{hidden}");
    }
    fs::remove_dir_all(root).unwrap();
}

// EN §§12.2–5, 24.2, 24.4. File order differs from name, kind and import order.
#[test]
fn offline_doc_navigates_files_in_original_declaration_order() {
    let root = std::env::temp_dir().join(format!("mizar-doc-folios-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    for (dir, name, extra) in [
        (
            "",
            "folios",
            "[workspace]\n[dependencies]\nink={package='press',path='box #2'}",
        ),
        ("box #2", "press", ""),
    ] {
        let package = root.join(dir);
        fs::create_dir_all(package.join("src/east")).unwrap();
        fs::write(package.join("src/lib.rs"), "").unwrap();
        fs::write(
            package.join("Cargo.toml"),
            format!("[package]\nname='{name}'\nversion='0.1.0'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n{extra}\n"),
        )
        .unwrap();
    }
    let lock = "version = 4\n[[package]]\nname='folios'\nversion='0.1.0'\ndependencies=['press']\n[[package]]\nname='press'\nversion='0.1.0'\n";
    let raw = "\u{feff}:: 📖\r\nprivate lemma Hidden: 1 = 1 proof thus 1 = 1; end;\r\n\
               public theorem Zed: 1 = 1 proof thus 1 = 1 by Hidden; end; \
               public lemma Bud: 3 = :: interrupted\r\n3 proof thus 3 = 3; end;\r\n\
               ::: Read `Zed`.\r\npublic lemma Ash: 2 = 2 proof thus 2 = 2; end;\r\n";
    for (file, contents) in [
        ("Cargo.lock", lock),
        ("src/east/leaf'.miz", raw),
        ("box #2/src/east/leaf'.miz", raw),
        (
            "box #2/src/gate.miz",
            "import .east.leaf' as Page; export Page;",
        ),
        (
            "src/desk.miz",
            "import ink.gate as Via, ink.east.leaf' as Direct, .east.leaf' as Home;",
        ),
    ] {
        fs::write(root.join(file), contents).unwrap();
    }
    let output = Command::new(env!("CARGO_BIN_EXE_mizar"))
        .current_dir(&root)
        .args(["doc", "--locked", "--offline"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let page = fs::read_to_string(root.join("docs/index.html")).unwrap();
    let (_, guide) = page
        .split_once("<h2>Declarations by source file</h2>")
        .unwrap();
    let (guide, _) = guide.split_once("</nav>").unwrap();
    assert_eq!(guide.matches("<summary>").count(), 2);
    for (package, dir, encoded) in [("folios", "", ""), ("press", "box #2/", "box%20%232/")] {
        let owner = format!("{package} 0.1.0 · east.leaf&#39;");
        let path = format!("{dir}src/east/leaf&#39;.miz");
        let (_, file) = guide
            .split_once(&format!("<summary>{owner} · {path}</summary>"))
            .unwrap();
        let (file, _) = file.split_once("</details>").unwrap();
        let mut rows = file.split("<li>").skip(1);
        for (name, position) in [
            ("theorem Zed", "3:8"),
            ("lemma Bud", "3:67"),
            ("lemma Ash", "6:8"),
        ] {
            let (row, _) = rows.next().unwrap().split_once("</li>").unwrap();
            let (_, links) = row.split_once("href=\"#").unwrap();
            let (anchor, location) = links.split_once(&format!("\">{name}</a>")).unwrap();
            let (_, location) = location.split_once("href=\"#").unwrap();
            let (target, text) = location.split_once("\">").unwrap();
            assert_eq!(text, format!("{position}</a>"));
            for id in [anchor, target] {
                assert_eq!(page.matches(&format!("id=\"{id}\"")).count(), 1);
            }
            let (_, detail) = page.split_once(&format!("<div id=\"{anchor}\">")).unwrap();
            let (detail, _) = detail.split_once("</div>").unwrap();
            assert!(detail.contains(&format!("<code>{name} :")));
            assert!(detail.contains(&format!("href=\"../{encoded}src/east/leaf%27.miz\"")));
            let (_, source) = detail.split_once(&format!("id=\"{target}\">")).unwrap();
            let location = format!("{owner} · {path}:{position}");
            if name == "lemma Bud" {
                assert!(source.starts_with(&format!("{location}</p>")));
            } else {
                assert!(source.starts_with(&format!(
                    "<summary>Original declaration · {location}</summary>"
                )));
            }
        }
        assert!(rows.next().is_none());
        assert_eq!(
            fs::read_to_string(root.join(format!("{dir}src/east/leaf'.miz"))).unwrap(),
            raw
        );
    }
    assert!(page.contains("Verification: unknown · Used by: unavailable"));
    for omitted in [
        "Hidden",
        "proof",
        "thus",
        "interrupted",
        "<script",
        "https:",
        "http:",
        root.to_str().unwrap(),
    ] {
        assert!(!page.contains(omitted), "{omitted}");
    }
    assert_eq!(fs::read_to_string(root.join("Cargo.lock")).unwrap(), lock);
    assert!(!root.join("artifacts").exists() && !root.join("target").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn offline_doc_file_index_and_comment_links_agree_across_reexported_versions() {
    let root = std::env::temp_dir().join(format!("mizar-doc-orbits-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let versions = [("old", "First", 1), ("new", "Last", 2)];
    for (dir, name, version, extra) in [
        (
            "",
            "sky",
            0,
            "[workspace]\nexclude=['old','new']\n[dependencies]\nearly={package='orbit',path='old'}\nlate={package='orbit',path='new'}",
        ),
        ("old", "orbit", 1, ""),
        ("new", "orbit", 2, ""),
    ] {
        let package = root.join(dir);
        fs::create_dir_all(package.join("src")).unwrap();
        fs::write(package.join("src/lib.rs"), "").unwrap();
        fs::write(package.join("Cargo.toml"), format!(
            "[package]\nname='{name}'\nversion='{version}.0.0'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n{extra}\n"
        )).unwrap();
    }
    let lock = "version = 4\n[[package]]\nname='orbit'\nversion='1.0.0'\n[[package]]\nname='orbit'\nversion='2.0.0'\n[[package]]\nname='sky'\nversion='0.0.0'\ndependencies=['orbit 1.0.0','orbit 2.0.0']\n";
    fs::write(root.join("Cargo.lock"), lock).unwrap();
    fs::write(
        root.join("src/view.miz"),
        "import early.portal as First, late.portal as Last;",
    )
    .unwrap();
    for (dir, _, n) in versions {
        let src = root.join(dir).join("src");
        fs::write(src.join("portal.miz"), "import .sky as S; export S;").unwrap();
        fs::write(
            src.join("sky.miz"),
            format!(
                "::: Private note
private theorem Veil: {n} = {n} proof thus {n} = {n}; end;
::: See `Arc`.
:::
:::   ```
:::   orbit
::: \tstep < {n}
:::   ```
public theorem Zenith: {n} = {n} proof thus {n} = {n} by Veil; end;
::: Detached note
:: interruption
public lemma Arc: {n} = {n} proof thus {n} = {n}; end;
"
            ),
        )
        .unwrap();
    }
    let output = Command::new(env!("CARGO_BIN_EXE_mizar"))
        .current_dir(&root)
        .args(["doc", "--locked", "--offline"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let page = fs::read_to_string(root.join("docs/index.html")).unwrap();
    let section =
        |start: &str, end: &str| page.split_once(start).unwrap().1.split_once(end).unwrap().0;
    let index = section("<h2>Declaration index</h2>", "</ul>");
    for (dir, alias, n) in versions {
        let owner = format!("orbit {n}.0.0 · sky");
        let file = format!("{dir}/src/sky.miz");
        let guide = section(&format!("<summary>{owner} · {file}</summary>"), "</ol>");
        let mut rows = guide.split("<li><a href=\"#").skip(1);
        let [(_, zenith), (arc_id, arc)] = [("theorem", "Zenith", 9), ("lemma", "Arc", 12)].map(|(kind, name, line)| {
            let (anchor, rest) = rows.next().unwrap().split_once("\">").unwrap();
            assert!(rest.starts_with(&format!("{kind} {name}</a> · <a href=\"#location-{anchor}\">{line}:8</a>")));
            assert!(index.contains(&format!(
                "id=\"index-{anchor}\" href=\"#{anchor}\">{name}</a> · {kind} · {owner} · {file}:{line}\
                 <br>In view: <a href=\"#{anchor}\">{alias}.{name}</a> (re-export via portal)"
            )));
            let detail = section(&format!("<div id=\"{anchor}\">"), "</div>");
            assert!(detail.contains(&format!("href=\"../{file}\">{alias}.{name}</a> from {owner}")));
            assert!(detail.contains(&format!(
                "id=\"location-{anchor}\"><summary>Original declaration · {owner} · {file}:{line}:8\
                 </summary><pre><code>{kind} {name}: {n} = {n}</code>"
            )));
            (anchor, detail)
        });
        assert!(rows.next().is_none());
        assert!(!arc.contains("<blockquote>"));
        assert!(zenith.contains(&format!(
            "<blockquote><p>See <a href=\"../{file}\"><code>Arc</code></a>.</p>\n\
             <pre><code>orbit\n  step &lt; {n}\n</code></pre>"
        )));
        assert!(zenith.contains(&format!(
            "href=\"#{arc_id}\">Arc</a> · lemma · {owner} · {file}:12"
        )));
    }
    for link in page.split("href=\"#").skip(1) {
        let (id, _) = link.split_once('"').unwrap();
        assert_eq!(page.matches(&format!("id=\"{id}\"")).count(), 1, "{id}");
    }
    for hidden in [
        "Veil",
        "Private note",
        "Detached note",
        "interruption",
        "proof",
        "portal.miz",
        root.to_str().unwrap(),
    ] {
        assert!(!page.contains(hidden), "{hidden}");
    }
    assert_eq!(fs::read_to_string(root.join("Cargo.lock")).unwrap(), lock);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn offline_doc_counts_versioned_originals_once_across_direct_and_forwarded_imports() {
    let root = std::env::temp_dir().join(format!("mizar-doc-survey-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    // Keep both locked orbit dependencies identical to the file-index fixture.
    let via = " (re-export via portal)";
    let versions = [
        (
            "old",
            1,
            &[
                ("survey", "Dawn", ""),
                ("survey", "East", via),
                ("watch", "Direct", ""),
                ("watch", "Relay", via),
            ][..],
        ),
        (
            "new",
            2,
            &[("survey", "Dusk", ""), ("survey", "West", via)][..],
        ),
    ];
    for (dir, name, version, extra) in [
        (
            "",
            "sky",
            0,
            "[workspace]\nexclude=['old','new']\n[dependencies]\nearly={package='orbit',path='old'}\nlate={package='orbit',path='new'}",
        ),
        ("old", "orbit", 1, ""),
        ("new", "orbit", 2, ""),
    ] {
        let package = root.join(dir);
        fs::create_dir_all(package.join("src")).unwrap();
        fs::write(package.join("src/lib.rs"), "").unwrap();
        fs::write(package.join("Cargo.toml"), format!(
            "[package]\nname='{name}'\nversion='{version}.0.0'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n{extra}\n"
        )).unwrap();
    }
    let lock = "version = 4\n[[package]]\nname='orbit'\nversion='1.0.0'\n[[package]]\nname='orbit'\nversion='2.0.0'\n[[package]]\nname='sky'\nversion='0.0.0'\ndependencies=['orbit 1.0.0','orbit 2.0.0']\n";
    fs::write(root.join("Cargo.lock"), lock).unwrap();
    for (dir, n, _) in versions {
        let src = root.join(dir).join("src");
        fs::write(src.join("portal.miz"), "import .sky as S; export S;").unwrap();
        fs::write(
            src.join("sky.miz"),
            format!(
                "::: Private note
private theorem Veil: {n} = {n} proof thus {n} = {n}; end;
::: See `Arc`.
:::
:::   ```
:::   orbit
::: \tstep < {n}
:::   ```
public theorem Zenith: {n} = {n} proof thus {n} = {n} by Veil; end;
::: Detached note
:: interruption
public lemma Arc: {n} = {n} proof thus {n} = {n}; end;
"
            ),
        )
        .unwrap();
    }
    fs::write(
        root.join("src/survey.miz"),
        "import early.sky as Dawn, early.portal as East, late.sky as Dusk, late.portal as West;",
    )
    .unwrap();
    fs::write(
        root.join("src/watch.miz"),
        "import early.sky as Direct, early.portal as Relay;",
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_mizar"))
        .current_dir(&root)
        .args(["doc", "--locked", "--offline"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let page = fs::read_to_string(root.join("docs/index.html")).unwrap();
    let section =
        |start: &str, end: &str| page.split_once(start).unwrap().1.split_once(end).unwrap().0;
    let external = section("<h2>External declarations</h2>", "</nav>");
    assert_eq!(external.matches("<summary>").count(), 2);
    assert_eq!(page.matches("Source descriptions").count(), 2);
    assert_eq!(page.matches("<div id=\"source-").count(), 4);
    let index = section("<h2>Declaration index</h2>", "</ul>");
    assert_eq!(index.matches("<li>").count(), 4);
    for (dir, n, paths) in versions {
        let owner = format!("orbit {n}.0.0 · sky");
        let file = format!("{dir}/src/sky.miz");
        let group = section(&format!("<summary>{owner}</summary>"), "</details>");
        assert!(group.contains("Present: 1 · Empty: 0 · Missing: 1 · Unknown: 0"));
        assert_eq!(group.matches("<li>").count(), 2);
        let guide = section(&format!("<summary>{owner} · {file}</summary>"), "</ol>");
        let [(_, zenith), (arc_id, arc)] = [
            ("theorem", "Zenith", 9, "Present"),
            ("lemma", "Arc", 12, "Missing"),
        ]
        .map(|(kind, name, line, status)| {
            let (before, _) = group.split_once(&format!("\">{kind} {name}</a> · {status}</li>")).unwrap();
            let (_, id) = before.rsplit_once("href=\"#").unwrap();
            assert!(guide.contains(&format!(
                "href=\"#{id}\">{kind} {name}</a> · <a href=\"#location-{id}\">{line}:8</a>"
            )));
            let (_, entry) = index.split_once(&format!(
                "id=\"index-{id}\" href=\"#{id}\">{name}</a> · {kind} · {owner} · {file}:{line}"
            )).unwrap();
            let (entry, _) = entry.split_once("</li>").unwrap();
            assert_eq!(entry.matches("<br>In ").count(), paths.len());
            for &(consumer, alias, via) in paths {
                let route = format!("href=\"#{id}\">{alias}.{name}</a>{via} · ");
                let imports = section(&format!("<summary>Imports in {consumer}</summary>"), "</details>");
                let ambiguity = if consumer == "survey" { " (ambiguous name)" } else { "" };
                assert!(imports.contains(&format!("<dt>{name}{ambiguity}</dt>")));
                let (before, _) = imports.split_once(&format!("\" {route}")).unwrap();
                let (_, access) = before.rsplit_once("id=\"").unwrap();
                assert!(entry.contains(&format!(
                    "In {consumer}: <a {route}<a href=\"#{access}\">Imports in {consumer}</a>"
                )));
                assert!(page.contains(&format!(
                    "href=\"#{access}\">{consumer}: {alias}.{name}</a>{via}</li>"
                )));
                assert!(page.contains(&format!("href=\"../{file}\">{alias}.{name}</a> from {owner}")));
            }
            let detail = section(&format!("<div id=\"{id}\">"), "</div>");
            assert!(detail.contains(&format!(
                "id=\"location-{id}\"><summary>Original declaration · {owner} · {file}:{line}:8</summary><pre><code>{kind} {name}: {n} = {n}</code>"
            )));
            (id, detail)
        });
        assert!(!arc.contains("<blockquote>"));
        assert!(zenith.contains(&format!(
            "<blockquote><p>See <a href=\"../{file}\"><code>Arc</code></a>.</p>\n\
             <pre><code>orbit\n  step &lt; {n}\n</code></pre>"
        )));
        assert!(zenith.contains(&format!(
            "href=\"#{arc_id}\">Arc</a> · lemma · {owner} · {file}:12"
        )));
    }
    for link in page.split("href=\"#").skip(1) {
        let (id, _) = link.split_once('"').unwrap();
        assert_eq!(page.matches(&format!("id=\"{id}\"")).count(), 1, "{id}");
    }
    for hidden in [
        "Veil",
        "Private note",
        "Detached note",
        "interruption",
        "proof",
        "portal.miz",
        root.to_str().unwrap(),
    ] {
        assert!(!page.contains(hidden), "{hidden}");
    }
    assert_eq!(fs::read_to_string(root.join("Cargo.lock")).unwrap(), lock);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn offline_doc_keeps_interrupted_preview_at_its_original_crlf_location() {
    let (root, lock, _) = comment_workspace();
    let raw = "\u{feff}private lemma Secret: 1 = 1 proof thus 1 = 1; end;\r\n\
               ::: See `Beacon` and [unknown](Missing).\r\n\
               :::\r\n:::   ```\r\n:::   dock\r\n::: \tport < 2\r\n:::   ```\r\n\
               @[tag] :: interruption\r\nlemma Wake: 1 = 1 proof thus 1 = 1; end;\r\n\
               ::: Attached\r\npublic theorem Beacon: 2\r\n  = 2 proof thus 2 = 2; end;\r\n";
    fs::write(root.join("src/main.miz"), raw).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_mizar"))
        .current_dir(&root)
        .args(["doc", "--locked", "--offline"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let page = fs::read_to_string(root.join("docs/index.html")).unwrap();
    let section =
        |start: &str, end: &str| page.split_once(start).unwrap().1.split_once(end).unwrap().0;
    let menu = section("Public API of main\"", "</nav>");
    assert!(menu.contains("Present: 1 · Empty: 0 · Missing: 1 · Unknown: 0"));
    let guide = section("Declarations by source file</h2>", "</ol>");
    let mut rows = guide.split("<li><a href=\"#").skip(1);
    let [wake, beacon] = [
        ("lemma Wake", "8:1", "Missing"),
        ("theorem Beacon", "11:8", "Present"),
    ]
    .map(|(label, position, status)| {
        let (id, rest) = rows.next().unwrap().split_once("\">").unwrap();
        assert!(rest.starts_with(&format!(
            "{label}</a> · <a href=\"#location-{id}\">{position}</a>"
        )));
        let (_, name) = label.split_once(' ').unwrap();
        assert!(menu.contains(&format!("href=\"#{id}\">{name}</a> · {status}</li>")));
        let detail = section(&format!("<div id=\"{id}\">"), "</div>");
        assert!(detail.contains(&format!("id=\"location-{id}\"")));
        assert!(detail.contains(&format!("src/main.miz:{position}")));
        detail
    });
    assert!(rows.next().is_none());
    assert!(wake.contains(&format!("data-start=\"{}\"", raw.find("@[tag]").unwrap())));
    assert!(wake.contains(
        "<p>See <a href=\"../src/main.miz\"><code>Beacon</code></a> and unknown.</p>\n\
        <pre><code>dock\n  port &lt; 2\n</code></pre>"
    ));
    assert!(!wake.contains("Missing"));
    assert!(beacon.contains("<code>theorem Beacon: 2\r\n  = 2</code>"));
    assert!(!page.contains("Secret") && !page.contains("interruption"));
    assert_eq!(fs::read_to_string(root.join("src/main.miz")).unwrap(), raw);
    assert_eq!(fs::read_to_string(root.join("Cargo.lock")).unwrap(), lock);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn offline_doc_search_rejects_retargeted_forwarder() {
    use mizar_driver::cli::{CliInvocation, run_source_doc};

    let (root, lock, client) = comment_workspace();
    let raw = format!("\u{feff}:: 航路🧭\r\n{}", client.replace('\n', "\r\n"));
    fs::write(root.join("src/main.miz"), &raw).unwrap();
    let leaf = root.join("leaf #1/src");
    fs::copy(leaf.join("bay.miz"), leaf.join("cay.miz")).unwrap();
    let invocation = CliInvocation::parse(["doc", "--workspace", root.to_str().unwrap()]).unwrap();
    let error = run_source_doc(&invocation, |package, graphs| {
        let page = mizar_doc::render::source_documentation(package, graphs)?;
        let (index, body) = page.split_once("</ul>\n<section").unwrap();
        let (prefix, _) = index.split_once("\">Route</a>").unwrap();
        let anchor = prefix.rsplit_once('#').unwrap().1;
        let (arena, _) = graphs[0].source(graphs[0].entry()).unwrap();
        let source = &arena.source_context().unwrap().file_path;
        let original = fs::read_to_string(source).unwrap();
        let start = original.find("theorem Route").unwrap();
        let end = original.len();
        assert!(body.contains(&format!(
            "id=\"{anchor}\">\n<article data-start=\"{start}\" data-end=\"{end}\"><h3>theorem Route</h3>"
        )));
        let line = original[..start].matches('\n').count() + 1;
        assert!(index.contains(&format!("main · src/main.miz:{line}")));
        assert!(index.contains("bay · leaf #1/src/bay.miz:6") && !index.contains("cay.miz"));
        let root = source.parent().unwrap().parent().unwrap();
        fs::write(root.join("bridge/src/front.miz"), "import charts.cay as F; export F;").unwrap();
        Ok(page)
    })
    .unwrap_err();
    assert_eq!(error.to_string(), "stale documentation inputs");
    assert!(!root.join("docs").exists());
    let stage = root.join(format!(".mizar-doc-{}", std::process::id()));
    assert!(!stage.exists());
    assert_eq!(fs::read_to_string(root.join("src/main.miz")).unwrap(), raw);
    assert_eq!(fs::read_to_string(root.join("Cargo.lock")).unwrap(), lock);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn offline_doc_links_comments_across_local_packages() {
    let (root, lock, _) = comment_workspace();
    let result = Command::new(env!("CARGO_BIN_EXE_mizar"))
        .current_dir(&root)
        .args(["doc", "--locked", "--offline"])
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    let docs = root.join("docs");
    let page = fs::read_to_string(docs.join("index.html")).unwrap();
    assert_eq!(page.matches("Imported ").count(), 2, "{page}");
    let href = "../leaf%20%231/src/bay.miz";
    for label in [
        "<code>Map.North</code>",
        "south",
        "Map.North",
        "<code>South</code>",
    ] {
        assert!(
            page.contains(&format!("<a href=\"{href}\">{label}</a>")),
            "{page}"
        );
    }
    assert_eq!(page.matches(href).count(), 6, "{page}");
    assert!(page.contains("Map.North</a> from atlas 3.2.1 · bay"));
    assert!(page.contains("Source: leaf #1/src/bay.miz:6"));
    assert!(page.contains("Original <strong>north</strong>"));
    assert!(page.contains("&amp; &lt;em&gt;星&lt;/em&gt;"));
    assert!(page.contains("Verification: unknown") && page.contains("Used by: unavailable"));
    for omitted in [
        "hidden prose",
        "detached prose",
        "module-only",
        "Anchor",
        "front.miz",
        "accepted",
        root.to_str().unwrap(),
    ] {
        assert!(!page.contains(omitted), "{page}");
    }
    assert_eq!(fs::read_to_string(root.join("Cargo.lock")).unwrap(), lock);
    assert!(!root.join("artifacts").exists() && !root.join("target").exists());
}

#[test]
fn offline_doc_refuses_comment_names_used_as_invalid_references() {
    let (root, _, client) = comment_workspace();
    for (path, reason) in [
        ("Map.Secret", "name.private: Secret"),
        ("Map.Absent", "name.unresolved: Map.Absent"),
        ("F.North", "name.unresolved: F.North"),
    ] {
        fs::write(
            root.join("src/main.miz"),
            client.replace("by Map.North", &format!("by {path}")),
        )
        .unwrap();
        let result = Command::new(env!("CARGO_BIN_EXE_mizar"))
            .current_dir(&root)
            .args(["doc", "--locked", "--offline"])
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(1));
        assert!(
            String::from_utf8_lossy(&result.stderr).contains(reason),
            "{result:?}"
        );
        assert!(result.stdout.is_empty() && !root.join("docs").exists());
    }
}

#[test]
fn offline_doc_refuses_comment_drift_after_render() {
    use mizar_driver::cli::{CliInvocation, run_source_doc};
    let (root, _, _) = comment_workspace();
    let invocation = CliInvocation::parse([
        "doc",
        "--locked",
        "--offline",
        "--workspace",
        root.to_str().unwrap(),
    ])
    .unwrap();
    let error = run_source_doc(&invocation, |package, graphs| {
        let page = mizar_doc::render::source_documentation(package, graphs)?;
        assert!(page.contains("Original <strong>north</strong>"));
        let graph = &graphs[0];
        let source = graph
            .source(graph.entry())
            .unwrap()
            .0
            .source_context()
            .unwrap();
        let owner = source
            .file_path
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("leaf #1/src/bay.miz");
        let original = fs::read_to_string(&owner).unwrap();
        fs::write(
            owner,
            original.replace("Original **north**", "Revised **north**"),
        )
        .unwrap();
        Ok(page)
    })
    .unwrap_err();
    assert_eq!(error.to_string(), "stale documentation inputs");
    assert!(!root.join("docs").exists());
    assert!(!fs::read_dir(&root).unwrap().any(|entry| {
        entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".mizar-doc-")
    }));
}

#[test]
fn offline_doc_rechecks_unimported_dependency_source_before_publish() {
    use mizar_driver::cli::{CliInvocation, run_source_doc};
    let (root, lock, _) = comment_workspace();
    let invocation = CliInvocation::parse([
        "doc",
        "--locked",
        "--offline",
        "--workspace",
        root.to_str().unwrap(),
    ])
    .unwrap();
    let sibling = root.join("leaf #1/src/inlet.miz");
    let stage = root.join(format!(".mizar-doc-{}", std::process::id()));
    let original = b"public theorem East: 0 = 0 proof thus 0 = 0; end;\r\n";
    for edit in [
        b"public theorem West: 0 = 0 proof thus 0 = 0; end;\r\n".as_slice(),
        b"public theorem East: 0 = 0 proof thus 0 = 0; end;\n",
        b"\xff",
    ] {
        fs::write(&sibling, original).unwrap();
        fs::write(root.join("edit"), edit).unwrap();
        let result = run_source_doc(&invocation, |package, graphs| {
            let page = mizar_doc::render::source_documentation(package, graphs)?;
            assert!(page.contains("Original <strong>north</strong>"));
            let graph = &graphs[0];
            let (arena, _) = graph.source(graph.entry()).unwrap();
            let source = arena.source_context().unwrap();
            let root = source.file_path.parent().unwrap().parent().unwrap();
            let edit = fs::read(root.join("edit")).unwrap();
            fs::write(root.join("leaf #1/src/inlet.miz"), edit).unwrap();
            Ok(page)
        });
        assert_eq!(fs::read(&sibling).unwrap(), edit);
        assert_eq!(fs::read_to_string(root.join("Cargo.lock")).unwrap(), lock);
        assert_eq!(
            result.unwrap_err().to_string(),
            "stale documentation inputs"
        );
        assert!(!root.join("docs").exists() && !stage.exists());
    }

    // An unchanged CRLF source is still a valid snapshot input.
    fs::write(&sibling, original).unwrap();
    let page = run_source_doc(&invocation, mizar_doc::render::source_documentation).unwrap();
    assert_eq!(page, root.join("docs/index.html"));
    assert!(page.is_file() && !stage.exists());
    assert_eq!(fs::read(sibling).unwrap(), original);
}

#[cfg(target_os = "linux")]
fn navigation_workspace() -> (Process, String, String, String) {
    let mut editor = Process::new(&["lsp".into()], false);
    let root = editor.root.join("atlas");
    let uri = |file: &str| format!("file://{}", root.join(file).display());
    let client = "import past.portal as Early, future.portal as Late;\ntheorem Trace: 0 = 0 by Early.Bearing, Late.Bearing;\n";
    let mut documents = vec![(uri("src/chart.miz"), client)];
    for (dir, name, version, extra) in [
        (
            "",
            "atlas",
            "0.3.0",
            "[workspace]\nexclude=['one','two']\n[dependencies]\npast={package='compass',path='one'}\nfuture={package='compass',path='two'}",
        ),
        ("one", "compass", "1.0.0", ""),
        ("two", "compass", "2.0.0", ""),
    ] {
        let package = root.join(dir);
        fs::create_dir_all(package.join("src")).unwrap();
        fs::write(package.join("src/lib.rs"), "").unwrap();
        fs::write(package.join("Cargo.toml"), format!(
            "[package]\nname='{name}'\nversion='{version}'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n{extra}\n"
        )).unwrap();
        if dir.is_empty() {
            fs::write(package.join("src/chart.miz"), client).unwrap();
            continue;
        }
        fs::write(
            package.join("src/portal.miz"),
            "import .relay as Gate; export Gate;",
        )
        .unwrap();
        fs::write(
            package.join("src/relay.miz"),
            "import .pole as P, .other as O; export P;",
        )
        .unwrap();
        fs::write(
            package.join("src/other.miz"),
            "theorem Omitted: 0 = 0 proof thus 0 = 0; end;",
        )
        .unwrap();
        let owner = if dir == "one" {
            ":: north 🌐\nprivate theorem Hidden: 0 = 0 proof thus 0 = 0; end;\nlemma Bearing: 0 = 0 proof thus 0 = 0 by Hidden; end;\n"
        } else {
            "theorem Bearing: 0 = 0 proof thus 0 = 0; end;\n"
        };
        fs::write(package.join("src/pole.miz"), owner).unwrap();
        documents.push((uri(&format!("{dir}/src/pole.miz")), owner));
    }
    fs::write(root.join("Cargo.lock"), "version = 4\n[[package]]\nname='atlas'\nversion='0.3.0'\ndependencies=['compass 1.0.0','compass 2.0.0']\n[[package]]\nname='compass'\nversion='1.0.0'\n[[package]]\nname='compass'\nversion='2.0.0'\n").unwrap();
    editor.initialize(json!(format!("file://{}", root.display())));
    for (uri, text) in &documents {
        editor.send(&frame(
            json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{
                "textDocument":{"uri":uri,"languageId":"mizar","version":4,"text":text}
            }}),
        ));
    }
    editor.assert_silent();
    (
        editor,
        documents[0].0.clone(),
        documents[1].0.clone(),
        documents[2].0.clone(),
    )
}

#[cfg(target_os = "linux")]
fn imported_location(editor: &mut Process, uri: &str, character: u32) -> Value {
    editor.send(&frame(
        json!({"jsonrpc":"2.0","id":23,"method":"textDocument/definition","params":{
            "textDocument":{"uri":uri},"position":{"line":1,"character":character}
        }}),
    ));
    let response = editor.response();
    assert_eq!(response["id"], 23);
    response.get("result").unwrap().clone()
}

#[cfg(target_os = "linux")]
#[test]
fn completion_preserves_raw_utf16_across_citation_and_syntax_edits() {
    let (mut editor, client, early, _) = navigation_workspace();
    let caller = format!(
        "import past.portal as Early, future.portal as Late;\n{}::= 🌏 =:: theorem Trace: 0 = 0 by Early.Bearing;",
        ":: preceding comment 🌏\n".repeat(4096)
    );
    fs::write(editor.root.join("atlas/src/chart.miz"), &caller).unwrap();
    let change = |editor: &mut Process, version: i32, text: &str| {
        editor.send(&frame(
            json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{
                "textDocument":{"uri":client,"version":version},"contentChanges":[{"text":text}]
            }}),
        ));
    };
    let check = |editor: &mut Process, line: i32, character: i32, items: Value| {
        editor.send(&frame(
            json!({"jsonrpc":"2.0","id":26,"method":"textDocument/completion","params":{
                "textDocument":{"uri":client},"position":{"line":line,"character":character}
            }}),
        ));
        assert_eq!(
            editor.response(),
            json!({"jsonrpc":"2.0","id":26,"result":items})
        );
    };
    change(&mut editor, 5, &caller);
    editor.assert_silent();
    let identity = json!([
        "compass 1.0.0 · pole",
        early.strip_prefix("file://").unwrap(),
        67,
        120
    ]);
    check(
        &mut editor,
        4097,
        44,
        json!([{
            "label":"Bearing","kind":6,"insertText":"Bearing","insertTextFormat":1,"sortText":"00000000",
            "detail":format!("Source: {client} (version 5)\nlemma Bearing : 0 = 0\nDeclared in compass 1.0.0 · pole\nAccessed as Early.Bearing"),
            "data":{"rank":1,"accessPath":"Early.Bearing","identity":identity.to_string()}
        }]),
    );
    let object = json!([{
        "label":"object","kind":14,"insertText":"object","insertTextFormat":1,"sortText":"00000000",
        "detail":"keyword","data":{"rank":2,"identity":"object"}
    }]);
    change(
        &mut editor,
        6,
        ":: 😀 be ob\r\n:: comment\r::= 🌏 =:: let x be ob",
    );
    check(&mut editor, 0, 11, json!([]));
    check(&mut editor, 2, 5, json!([]));
    check(&mut editor, 2, 22, object.clone());
    check(&mut editor, 2, 23, json!([]));
    change(&mut editor, 7, "be ob");
    check(&mut editor, 0, 5, object);
    editor.shutdown();
}

#[cfg(target_os = "linux")]
#[test]
fn imported_definition_forwarded_lemma() {
    let (mut editor, client, early, _) = navigation_workspace();
    assert_eq!(
        imported_location(&mut editor, &client, 30),
        json!({"uri":early,"range":{
            "start":{"line":2,"character":0},"end":{"line":2,"character":53}
        }})
    );
    editor.shutdown();
}

#[cfg(target_os = "linux")]
#[test]
fn imported_definition_versions_and_stale_owner() {
    let (mut editor, client, early, late) = navigation_workspace();
    let location = imported_location(&mut editor, &client, 24);
    assert_eq!(location["uri"], early);
    assert_eq!(location["range"]["end"], json!({"line":2,"character":53}));
    assert_eq!(imported_location(&mut editor, &client, 37), Value::Null);
    assert_eq!(
        imported_location(&mut editor, &client, 50),
        json!({"uri":late,"range":{
            "start":{"line":0,"character":0},"end":{"line":0,"character":45}
        }})
    );
    assert_eq!(imported_location(&mut editor, &client, 51), Value::Null);

    editor.send(&frame(json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{
        "textDocument":{"uri":late,"version":5},"contentChanges":[{"text":":: moved\ntheorem Bearing: 0 = 0 proof thus 0 = 0; end;\n"}]
    }})));
    assert_eq!(imported_location(&mut editor, &client, 44), Value::Null);
    editor.assert_silent();
    assert_eq!(imported_location(&mut editor, &client, 44), Value::Null);
    editor.shutdown();
}

#[cfg(target_os = "linux")]
#[test]
fn imported_definition_visibility_and_caller_edits() {
    let (mut editor, client, early, _) = navigation_workspace();
    let root = editor.root.join("atlas");
    let omitted = root.join("one/src/other.miz");
    editor.send(&frame(json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{
        "textDocument":{"uri":format!("file://{}",omitted.display()),"languageId":"mizar","version":2,"text":fs::read_to_string(&omitted).unwrap()}
    }})));
    for (i, label) in [
        "Early.Hidden",
        "Early.Omitted",
        "Bearing",
        "Gate.Bearing",
        "Early.Bearing",
    ]
    .iter()
    .enumerate()
    {
        let text = format!(
            "import past.portal as Early, future.portal as Late;\ntheorem Route: 0 = 0 by {label};\n"
        );
        fs::write(root.join("src/chart.miz"), &text).unwrap();
        editor.send(&frame(
            json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{
                "textDocument":{"uri":client,"version":5+i},"contentChanges":[{"text":text}]
            }}),
        ));
        editor.assert_silent();
        let result = imported_location(&mut editor, &client, 29);
        if *label == "Early.Bearing" {
            assert_eq!(result["uri"], early);
        } else {
            assert_eq!(result, Value::Null, "{label}");
        }
    }
    editor.send(&frame(json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{
        "textDocument":{"uri":client,"version":10},"contentChanges":[{"text":":: no citation\n"}]
    }})));
    assert_eq!(imported_location(&mut editor, &client, 29), Value::Null);
    editor.shutdown();
}

#[cfg(target_os = "linux")]
#[test]
fn imported_definition_requires_current_forwarding_and_open_target() {
    let (mut editor, client, early, late) = navigation_workspace();
    assert_eq!(imported_location(&mut editor, &client, 31)["uri"], early);
    editor.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/didClose","params":{
            "textDocument":{"uri":early}
        }}),
    ));
    assert_eq!(imported_location(&mut editor, &client, 31), Value::Null);
    editor.assert_silent();
    assert_eq!(imported_location(&mut editor, &client, 31), Value::Null);
    assert_eq!(imported_location(&mut editor, &client, 46)["uri"], late);
    fs::write(
        editor.root.join("atlas/two/src/relay.miz"),
        "import .pole as P, .other as O; export O;",
    )
    .unwrap();
    assert_eq!(imported_location(&mut editor, &client, 46), Value::Null);
    editor.shutdown();
}

#[cfg(target_os = "linux")]
#[test]
fn authenticated_public_lemma_doc_and_definition() {
    let mut editor = Process::new(&["lsp".into()], false);
    let root = editor.root.join("survey");
    let uri = |file: &str| format!("file://{}", root.join(file).display());
    let client = "import first.entry as Dawn, second.entry as Dusk;\ntheorem Sight: 6 = 6 by Dawn.Ray, Dusk.Ray;\n";
    let mut documents = vec![(uri("src/map.miz"), client.to_owned())];
    for (dir, name, version, extra) in [
        (
            "",
            "survey",
            "0.4.0",
            "[workspace]\nexclude=['east','west']\n[dependencies]\nfirst={package='optics',path='east'}\nsecond={package='optics',path='west'}",
        ),
        ("east", "optics", "3.0.0", ""),
        ("west", "optics", "4.0.0", ""),
    ] {
        let package = root.join(dir);
        let src = package.join("src");
        fs::create_dir_all(&src).unwrap();
        fs::write(src.join("lib.rs"), "").unwrap();
        fs::write(package.join("Cargo.toml"), format!(
            "[package]\nname='{name}'\nversion='{version}'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n{extra}\n"
        )).unwrap();
        if dir.is_empty() {
            fs::write(src.join("map.miz"), client).unwrap();
            continue;
        }
        fs::write(
            src.join("entry.miz"),
            "import .lens as Glass; export Glass;",
        )
        .unwrap();
        fs::write(src.join("lens.miz"), "import .light as Beam; export Beam;").unwrap();
        let owner = format!(
            "private lemma Veil: 6 = 6 proof thus 6 = 6; end;\n::: Original **{dir}**\npublic lemma Ray: 6 = 6 proof thus 6 = 6 by Veil; end;\n"
        );
        fs::write(src.join("light.miz"), &owner).unwrap();
        documents.push((uri(&format!("{dir}/src/light.miz")), owner));
    }
    fs::write(root.join("Cargo.lock"), "version = 4\n[[package]]\nname='survey'\nversion='0.4.0'\ndependencies=['optics 3.0.0','optics 4.0.0']\n[[package]]\nname='optics'\nversion='3.0.0'\n[[package]]\nname='optics'\nversion='4.0.0'\n").unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_mizar"))
        .current_dir(&root)
        .args(["doc", "--locked", "--offline"])
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    let page = fs::read_to_string(root.join("docs/index.html")).unwrap();
    assert_eq!(page.matches("Imported ").count(), 2);
    assert!(page.contains("Verification: unknown") && !page.contains("Veil"));
    assert!(!root.join("artifacts").exists());
    editor.initialize(json!(format!("file://{}", root.display())));
    for (url, text) in &documents {
        editor.send(&frame(
            json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{
                "textDocument":{"uri":url,"languageId":"mizar","version":1,"text":text}
            }}),
        ));
    }
    editor.assert_silent();
    let caller = &documents[0].0;
    for (index, dir, alias, version) in [(1, "east", "Dawn", "3.0.0"), (2, "west", "Dusk", "4.0.0")]
    {
        assert!(page.contains(&format!("href=\"../{dir}/src/light.miz\">{alias}.Ray</a> from optics {version} · light<br><code>lemma Ray : 6 = 6</code> · Source: {dir}/src/light.miz:3")), "{page}");
        assert!(
            page.contains(&format!("Original <strong>{dir}</strong>")),
            "{page}"
        );
        let column = client.lines().nth(1).unwrap().find(alias).unwrap() as u32 + 5;
        assert_eq!(
            imported_location(&mut editor, caller, column),
            json!({
                "uri":documents[index].0,"range":{
                    "start":{"line":2,"character":7},
                    "end":{"line":2,"character":"public lemma Ray: 6 = 6 proof thus 6 = 6 by Veil; end;".len()}
                }
            })
        );
    }
    let private = client.replace("Dawn.Ray", "Dawn.Veil");
    fs::write(root.join("src/map.miz"), &private).unwrap();
    editor.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{
            "textDocument":{"uri":caller,"version":2},"contentChanges":[{"text":private}]
        }}),
    ));
    editor.assert_silent();
    assert_eq!(imported_location(&mut editor, caller, 30), Value::Null);
    editor.shutdown();
}

#[cfg(target_os = "linux")]
#[test]
fn open_forwarder_disk_switch_invalidates_imported_definitions() {
    let mut editor = Process::new(&["lsp".into()], false);
    let root = editor.root.join("ridge");
    for (dir, name, version, extra) in [
        (
            "",
            "ridge",
            "0.1.0",
            "[workspace]\nexclude=['low','high']\n[dependencies]\ntrail={path='trail'}",
        ),
        (
            "trail",
            "trail",
            "0.2.0",
            "[dependencies]\na={package='slope',path='../low'}\nb={package='slope',path='../high'}",
        ),
        ("low", "slope", "1.0.0", ""),
        ("high", "slope", "2.0.0", ""),
    ] {
        let package = root.join(dir);
        fs::create_dir_all(package.join("src")).unwrap();
        fs::write(package.join("src/lib.rs"), "").unwrap();
        fs::write(package.join("Cargo.toml"), format!(
            "[package]\nname='{name}'\nversion='{version}'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n{extra}\n"
        )).unwrap();
    }
    fs::write(root.join("Cargo.lock"), "version = 4\n[[package]]\nname='ridge'\nversion='0.1.0'\ndependencies=['trail']\n[[package]]\nname='trail'\nversion='0.2.0'\ndependencies=['slope 1.0.0','slope 2.0.0']\n[[package]]\nname='slope'\nversion='1.0.0'\n[[package]]\nname='slope'\nversion='2.0.0'\n").unwrap();
    fs::write(
        root.join("trail/src/pass.miz"),
        "import .fork as Fork; export Fork;",
    )
    .unwrap();
    let caller = "import trail.pass as Way;\ntheorem Path: 2 = 2 by Way.Peak, Way.Base;";
    let fork = "import a.rock as A, b.rock as B; export A;";
    let rock = "public theorem Base: 2 = 2 proof thus 2 = 2; end;\npublic lemma Peak: 2 = 2 proof thus 2 = 2 by Base; end;";
    let uri = |file: &str| format!("file://{}", root.join(file).display());
    let documents = [
        ("src/path.miz", caller),
        ("trail/src/fork.miz", fork),
        ("low/src/rock.miz", rock),
        ("high/src/rock.miz", rock),
    ];
    for (file, text) in documents {
        fs::write(root.join(file), text).unwrap();
    }
    editor.initialize(json!(format!("file://{}", root.display())));
    for (file, text) in documents {
        editor.send(&frame(
            json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{
                "textDocument":{"uri":uri(file),"languageId":"mizar","version":1,"text":text}
            }}),
        ));
    }
    editor.assert_silent();
    let client = uri("src/path.miz");
    for (column, line) in [(27, 1), (37, 0)] {
        assert_eq!(
            imported_location(&mut editor, &client, column),
            json!({"uri":uri("low/src/rock.miz"),"range":{
                "start":{"line":line,"character":7},
                "end":{"line":line,"character":rock.lines().nth(line).unwrap().len()}
            }})
        );
    }
    // The open buffer still selects A, but the saved closure now forwards B.
    fs::write(
        root.join("trail/src/fork.miz"),
        fork.replace("export A", "export B"),
    )
    .unwrap();
    assert_eq!(imported_location(&mut editor, &client, 27), Value::Null);
    assert_eq!(imported_location(&mut editor, &client, 37), Value::Null);
    editor.shutdown();
}

#[cfg(target_os = "linux")]
#[test]
fn unopened_prism_definitions_use_saved_owner_bytes() {
    let mut editor = Process::new(&["lsp".into()], false);
    let root = editor.root.join("palette");
    let uri = |file: &str| format!("file://{}", root.join(file).display());
    let caller = "import cool.lens as Blue, warm.lens as Gold;\ntheorem Palette: 9 = 9 by Blue.Tint, Gold.Tint;\n";
    let leaf = "::= 雪🌒 =:: public lemma Tint: 9 = 9 proof thus 9 = 9; end;\n";
    for (dir, name, version, extra) in [
        (
            "",
            "palette",
            "0.1.0",
            "[workspace]\nexclude=['cobalt','ochre']\n[dependencies]\ncool={package='prism',path='cobalt'}\nwarm={package='prism',path='ochre'}",
        ),
        ("cobalt", "prism", "5.0.0", ""),
        ("ochre", "prism", "6.0.0", ""),
    ] {
        let package = root.join(dir);
        fs::create_dir_all(package.join("src")).unwrap();
        fs::write(package.join("src/lib.rs"), "").unwrap();
        fs::write(package.join("Cargo.toml"), format!(
            "[package]\nname='{name}'\nversion='{version}'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n{extra}\n"
        )).unwrap();
        if dir.is_empty() {
            fs::write(package.join("src/swatch.miz"), caller).unwrap();
        } else {
            fs::write(
                package.join("src/lens.miz"),
                "import .glass as Pane; export Pane;",
            )
            .unwrap();
            let prefix = if dir == "ochre" { ":: amber\n" } else { "" };
            fs::write(package.join("src/glass.miz"), format!("{prefix}{leaf}")).unwrap();
        }
    }
    fs::write(root.join("Cargo.lock"), "version = 4\n[[package]]\nname='palette'\nversion='0.1.0'\ndependencies=['prism 5.0.0','prism 6.0.0']\n[[package]]\nname='prism'\nversion='5.0.0'\n[[package]]\nname='prism'\nversion='6.0.0'\n").unwrap();
    let client = uri("src/swatch.miz");
    editor.initialize(json!(format!("file://{}", root.display())));
    editor.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{
            "textDocument":{"uri":client,"languageId":"mizar","version":1,"text":caller}
        }}),
    ));
    editor.assert_silent();
    // The lemma starts at byte 23, UTF-16 column 19, after the visibility marker.
    for (column, dir, line) in [(32, "cobalt", 0), (43, "ochre", 1)] {
        assert_eq!(
            imported_location(&mut editor, &client, column),
            json!({"uri":uri(&format!("{dir}/src/glass.miz")),"range":{
                "start":{"line":line,"character":19},"end":{"line":line,"character":59}
            }})
        );
    }
    // Same length, declaration and location. Only the captured comment bytes differ.
    fs::write(root.join("cobalt/src/glass.miz"), leaf.replace('雪', "冬")).unwrap();
    assert_eq!(imported_location(&mut editor, &client, 32), Value::Null);
    assert_eq!(imported_location(&mut editor, &client, 43), Value::Null);
    editor.shutdown();
}

#[cfg(target_os = "linux")]
#[test]
fn closing_workspace_alias_suppresses_transitive_disk_owner() {
    let mut editor = Process::new(&["lsp".into()], false);
    let root = editor.root.clone();
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers=['reader','relay','atlas']\nresolver='3'\n",
    )
    .unwrap();
    for (name, dependencies) in [
        ("reader", "relay={path='../relay'}"),
        ("relay", "atlas={path='../atlas'}"),
        ("atlas", ""),
    ] {
        let package = root.join(name);
        fs::create_dir_all(package.join("src")).unwrap();
        fs::write(package.join("src/lib.rs"), "").unwrap();
        fs::write(package.join("Cargo.toml"), format!(
            "[package]\nname='{name}'\nversion='0.1.0'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n[dependencies]\n{dependencies}\n"
        )).unwrap();
    }
    fs::write(root.join("Cargo.lock"), "version = 4\n[[package]]\nname='reader'\nversion='0.1.0'\ndependencies=['relay']\n[[package]]\nname='relay'\nversion='0.1.0'\ndependencies=['atlas']\n[[package]]\nname='atlas'\nversion='0.1.0'\n").unwrap();
    let caller =
        "import relay.first as A, relay.last as B;\ntheorem Route: 3 = 3 by A.Start, B.Finish;";
    let theorem = "public theorem Start: 3 = 3 proof thus 3 = 3; end;";
    let lemma = "public lemma Finish: 3 = 3 proof thus 3 = 3; end;";
    let target = "atlas/src/goal.miz";
    for (file, text) in [
        ("reader/src/route.miz", caller),
        ("relay/src/first.miz", theorem),
        ("relay/src/last.miz", "import atlas.goal as G; export G;"),
        (target, lemma),
    ] {
        fs::write(root.join(file), text).unwrap();
    }
    std::os::unix::fs::symlink(target, root.join("shortcut.miz")).unwrap();
    let uri = |file: &str| format!("file://{}", root.join(file).display());
    let client = uri("reader/src/route.miz");
    let open = |editor: &mut Process, file: &str, text: &str| {
        editor.send(&frame(
            json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{
                "textDocument":{"uri":uri(file),"languageId":"mizar","version":1,"text":text}
            }}),
        ));
    };
    editor.initialize(json!(format!("file://{}", root.display())));
    open(&mut editor, "reader/src/route.miz", caller);
    open(&mut editor, "relay/src/first.miz", theorem);
    editor.assert_silent();
    let location = json!({"uri":uri(target),"range":{
        "start":{"line":0,"character":7},"end":{"line":0,"character":49}
    }});
    assert_eq!(imported_location(&mut editor, &client, 35), location);
    open(&mut editor, "shortcut.miz", lemma);
    editor.assert_silent();
    assert_eq!(imported_location(&mut editor, &client, 35), Value::Null);
    editor.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/didClose","params":{
            "textDocument":{"uri":uri("shortcut.miz")}
        }}),
    ));
    editor.assert_silent();
    // The open theorem proves the remaining caller has a fresh publication.
    assert_eq!(
        imported_location(&mut editor, &client, 26),
        json!({"uri":uri("relay/src/first.miz"),"range":{
            "start":{"line":0,"character":7},"end":{"line":0,"character":50}
        }})
    );
    assert_eq!(imported_location(&mut editor, &client, 35), Value::Null);
    open(&mut editor, target, lemma);
    editor.assert_silent();
    assert_eq!(imported_location(&mut editor, &client, 35), location);
    editor.shutdown();
}

#[cfg(target_os = "linux")]
#[test]
fn g2_locked_citation_completion_follows_public_leaf() {
    let mut editor = Process::new(&["lsp".into()], false);
    let root = editor.root.join("observatory");
    let uri = |path: &str| format!("file://{}", root.join(path).display());
    let client = uri("src/view.miz");
    let imports = "import lens.window as Far, lens.prism as Near, lens.shadow as Dark;";
    let prefix = "theorem View: 5 = 5 by ";
    let caller = format!("{imports}\n{prefix}Far.Flare, Near.Flare, Dark.Flare;");
    for (dir, name, extra) in [
        (
            "",
            "observatory",
            "[workspace]\nexclude=['glass']\n[dependencies]\nlens={package='optical',path='glass'}",
        ),
        ("glass", "optical", ""),
    ] {
        let package = root.join(dir);
        fs::create_dir_all(package.join("src")).unwrap();
        fs::write(package.join("src/lib.rs"), "").unwrap();
        fs::write(package.join("Cargo.toml"), format!(
            "[package]\nname='{name}'\nversion='0.4.2'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n{extra}\n"
        )).unwrap();
    }
    fs::write(root.join("Cargo.lock"), "version = 4\n[[package]]\nname='observatory'\nversion='0.4.2'\ndependencies=['optical']\n[[package]]\nname='optical'\nversion='0.4.2'\n").unwrap();
    fs::write(root.join("src/view.miz"), &caller).unwrap();
    let src = root.join("glass/src");
    fs::write(
        src.join("window.miz"),
        "import .prism as Pane; export Pane;",
    )
    .unwrap();
    fs::write(src.join("prism.miz"), "import .beam as Ray; export Ray;").unwrap();
    let leaf = "public lemma Flare: 5 = 5 proof thus 5 = 5; end;";
    fs::write(
        src.join("beam.miz"),
        format!("{leaf}\nprivate lemma Veiled: 5 = 5 proof thus 5 = 5; end;"),
    )
    .unwrap();
    fs::write(src.join("shadow.miz"), leaf).unwrap();
    editor.initialize(json!(uri("")));
    editor.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{
            "textDocument":{"uri":client,"languageId":"mizar","version":1,"text":caller}
        }}),
    ));
    editor.assert_silent();
    let query = |editor: &mut Process, method: &str, column: usize| {
        editor.send(&frame(
            json!({"jsonrpc":"2.0","id":37,"method":format!("textDocument/{method}"),"params":{
                "textDocument":{"uri":client},"position":{"line":1,"character":column}
            }}),
        ));
        let reply = editor.response();
        assert_eq!(reply["id"], 37);
        reply.get("result").unwrap().clone()
    };
    let mut identities = vec![];
    for (alias, module) in [("Far", "beam"), ("Near", "beam"), ("Dark", "shadow")] {
        let access = format!("{alias}.Flare");
        let line = caller.lines().nth(1).unwrap();
        let column = line.find(&access).unwrap() + alias.len() + 1;
        let detail = format!(
            "lemma Flare : 5 = 5\nDeclared in optical 0.4.2 · {module}\nAccessed as {access}"
        );
        assert_eq!(
            query(&mut editor, "hover", column)["contents"]["value"],
            detail
        );
        assert_eq!(
            query(&mut editor, "definition", column),
            reference_location(
                &uri(&format!("glass/src/{module}.miz")),
                0,
                7,
                leaf.len() as u32
            )
        );
        let result = query(&mut editor, "completion", column);
        let [item] = result.as_array().unwrap().as_slice() else {
            panic!("{result}")
        };
        assert_eq!(item["label"], "Flare");
        assert_eq!(item["insertText"], "Flare");
        assert_eq!(item["data"]["accessPath"], access);
        assert_eq!(
            item["detail"],
            format!("Source: {client} (version 1)\n{detail}")
        );
        identities.push(item["data"]["identity"].as_str().unwrap().to_owned());
    }
    assert_eq!(identities[0], identities[1]);
    assert_ne!(identities[0], identities[2]);
    let column = prefix.len() + "Far.".len();
    assert_eq!(
        query(&mut editor, "completion", column + 2)[0]["label"],
        "Flare"
    );
    let namespace = query(&mut editor, "completion", prefix.len());
    assert_eq!(namespace[0]["label"], "Far");
    assert_eq!(namespace[0]["kind"], 9);

    let unavailable = |editor: &mut Process, column| {
        assert_eq!(query(editor, "completion", column), json!([]));
        assert_eq!(query(editor, "hover", column), Value::Null);
        assert_eq!(query(editor, "definition", column), Value::Null);
    };
    let shadow = uri("glass/src/shadow.miz");
    let dark = caller.lines().nth(1).unwrap().rfind("Flare").unwrap();
    editor.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{
            "textDocument":{"uri":shadow,"languageId":"mizar","version":1,"text":leaf}
        }}),
    ));
    editor.assert_silent();
    assert_eq!(
        query(&mut editor, "completion", dark)[0]["data"]["identity"],
        identities[2]
    );
    editor.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/didClose","params":{
            "textDocument":{"uri":shadow}
        }}),
    ));
    editor.assert_silent();
    unavailable(&mut editor, dark);
    assert_eq!(
        query(&mut editor, "completion", column)[0]["data"]["identity"],
        identities[0]
    );
    fs::write(src.join("prism.miz"), "import .beam as Glow; export Glow;").unwrap();
    unavailable(&mut editor, column);
    for (version, citation) in [
        (2, "Far.Veiled"),
        (3, "Flare"),
        (4, "Far.Missing"),
        (5, "Far."),
    ] {
        let text = format!("{imports}\n{prefix}{citation};");
        fs::write(root.join("src/view.miz"), &text).unwrap();
        editor.send(&frame(
            json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{
                "textDocument":{"uri":client,"version":version},"contentChanges":[{"text":text}]
            }}),
        ));
        editor.assert_silent();
        unavailable(
            &mut editor,
            prefix.len() + if citation.contains('.') { 4 } else { 1 },
        );
    }
    editor.shutdown();
}

#[cfg(target_os = "linux")]
#[test]
fn imported_citation_hover_tracks_owner_and_access() {
    let mut editor = Process::new(&["lsp".into()], false);
    let root = editor.root.join("harbor");
    let uri = |path: &str| format!("file://{}", root.join(path).display());
    let caller = "import northern.channel as Fjord, southern.channel as Delta;\n::= 🪶 =:: theorem Flight: 17 = 17 by Fjord.Wake, Delta.Wake;\n";
    for (dir, name, version, extra) in [
        (
            "",
            "harbor",
            "0.1.0",
            "[workspace]\nexclude=['inlet','outlet']\n[dependencies]\nnorthern={package='tidemark',path='inlet'}\nsouthern={package='tidemark',path='outlet'}",
        ),
        ("inlet", "tidemark", "1.4.3", ""),
        ("outlet", "tidemark", "2.5.1", ""),
    ] {
        let package = root.join(dir);
        let src = package.join("src");
        fs::create_dir_all(&src).unwrap();
        fs::write(src.join("lib.rs"), "").unwrap();
        fs::write(package.join("Cargo.toml"), format!(
            "[package]\nname='{name}'\nversion='{version}'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n{extra}\n"
        )).unwrap();
        if dir.is_empty() {
            fs::write(src.join("flight.miz"), caller).unwrap();
            continue;
        }
        fs::write(src.join("channel.miz"), "import .reef as Rim; export Rim;").unwrap();
        fs::write(src.join("reef.miz"), "import .tide as Deep; export Deep;").unwrap();
        let (kind, n) = if dir == "inlet" {
            ("lemma", 17)
        } else {
            ("theorem", 23)
        };
        fs::write(src.join("tide.miz"), format!(
            "private lemma Foam: {n} = {n} proof thus {n} = {n}; end;\npublic {kind} Wake: {n} = {n} proof thus {n} = {n} by Foam; end;\n"
        )).unwrap();
    }
    fs::write(root.join("Cargo.lock"), "version = 4\n[[package]]\nname='harbor'\nversion='0.1.0'\ndependencies=['tidemark 1.4.3','tidemark 2.5.1']\n[[package]]\nname='tidemark'\nversion='1.4.3'\n[[package]]\nname='tidemark'\nversion='2.5.1'\n").unwrap();
    let client = uri("src/flight.miz");
    editor.initialize(json!(uri("")));
    editor.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{
            "textDocument":{"uri":client,"languageId":"mizar","version":1,"text":caller}
        }}),
    ));
    editor.assert_silent();
    let hover = |editor: &mut Process, column: u32| {
        editor.send(&frame(
            json!({"jsonrpc":"2.0","id":31,"method":"textDocument/hover","params":{
                "textDocument":{"uri":client},"position":{"line":1,"character":column}
            }}),
        ));
        let response = editor.response();
        eprintln!("hover at {column}: {response}");
        assert_eq!(response["id"], 31);
        response.get("result").unwrap().clone()
    };
    // UTF-16 columns include two code units for the feather in the caller.
    for (column, start, value) in [
        (
            38,
            38,
            "lemma Wake : 17 = 17\nDeclared in tidemark 1.4.3 · tide\nAccessed as Fjord.Wake",
        ),
        (
            59,
            50,
            "theorem Wake : 23 = 23\nDeclared in tidemark 2.5.1 · tide\nAccessed as Delta.Wake",
        ),
    ] {
        assert_eq!(
            hover(&mut editor, column),
            json!({
                "contents":{"kind":"plaintext","value":value},
                "range":{"start":{"line":1,"character":start},"end":{"line":1,"character":start+10}}
            })
        );
    }
    assert_eq!(hover(&mut editor, 48), Value::Null);
    assert_eq!(
        imported_location(&mut editor, &client, 45),
        json!({
            "uri":uri("inlet/src/tide.miz"),
            "range":{"start":{"line":1,"character":7},"end":{"line":1,"character":59}}
        })
    );
    fs::write(
        root.join("inlet/src/reef.miz"),
        "import .tide as Surf; export Surf;",
    )
    .unwrap();
    assert_eq!(hover(&mut editor, 45), Value::Null);
    assert_eq!(hover(&mut editor, 55), Value::Null);
    for (version, citation) in [(2, "Fjord.Foam"), (3, "Wake")] {
        let changed = caller.replace("Fjord.Wake, Delta.Wake", citation);
        fs::write(root.join("src/flight.miz"), &changed).unwrap();
        editor.send(&frame(
            json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{
                "textDocument":{"uri":client,"version":version},"contentChanges":[{"text":changed}]
            }}),
        ));
        editor.assert_silent();
        assert_eq!(hover(&mut editor, 38), Value::Null);
    }
    editor.shutdown();
}

#[cfg(target_os = "linux")]
fn reference_result(
    editor: &mut Process,
    uri: &str,
    line: u32,
    character: u32,
    include: bool,
) -> Value {
    editor.send(&frame(
        json!({"jsonrpc":"2.0","id":81,"method":"textDocument/references","params":{
            "textDocument":{"uri":uri},"position":{"line":line,"character":character},
            "context":{"includeDeclaration":include}
        }}),
    ));
    let response = editor.response();
    assert_eq!(response["id"], 81);
    response.get("result").unwrap().clone()
}

#[cfg(target_os = "linux")]
fn reference_location(uri: &str, line: u32, start: u32, end: u32) -> Value {
    json!({"uri":uri,"range":{
        "start":{"line":line,"character":start},"end":{"line":line,"character":end}
    }})
}

#[cfg(target_os = "linux")]
#[test]
fn td_lsp_range_batches_distinct_originals() {
    let (mut editor, chart, owner, _) = navigation_workspace();
    let src = editor.root.join("atlas/src");
    let bank = src.join("bank.miz");
    let shoal = src.join("shoal.miz");
    let open = format!("file://{}", bank.display());
    let disk = format!("file://{}", shoal.display());
    let mut plain = String::from("import past.pole as Axis; ");
    for i in 0..96 {
        plain.push_str(&format!(
            "::= 🐋e\u{301} =:: lemma Spot{i:03}: 0 = 0 by Axis.Bearing;\n"
        ));
    }
    let raw = format!("\u{feff}{}", plain.replace('\n', "\r\n"));
    fs::write(&bank, &raw).unwrap();
    fs::write(&shoal, &plain).unwrap();
    editor.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{
            "textDocument":{"uri":open,"languageId":"mizar","version":11,"text":raw}
        }}),
    ));
    editor.assert_silent();

    let sites = |uri, first| {
        (0..96).map(move |line| {
            let start = if line == 0 { first } else { 37 };
            reference_location(uri, line, start, start + 12)
        })
    };
    let mut expected = sites(&open, 64).collect::<Vec<_>>();
    expected.push(reference_location(&chart, 1, 24, 37));
    expected.extend(sites(&disk, 63));
    assert_eq!(
        reference_result(&mut editor, &open, 95, 38, false),
        json!(expected)
    );
    expected.insert(0, reference_location(&owner, 2, 6, 13));
    assert_eq!(
        reference_result(&mut editor, &owner, 2, 6, true),
        json!(expected)
    );
    assert_eq!(
        reference_result(&mut editor, &open, 1, 19, false),
        json!([])
    );
    assert_eq!(
        reference_result(&mut editor, &open, 1, 49, true),
        Value::Null
    );

    fs::write(bank, &plain).unwrap();
    editor.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{
            "textDocument":{"uri":open,"version":12},"contentChanges":[{"text":plain}]
        }}),
    ));
    editor.assert_silent();
    expected[1] = reference_location(&open, 0, 63, 75);
    assert_eq!(
        reference_result(&mut editor, &open, 0, 63, true),
        json!(expected)
    );
    fs::write(shoal, raw).unwrap();
    assert_eq!(
        reference_result(&mut editor, &open, 0, 63, false),
        Value::Null
    );
    editor.shutdown();
}

#[cfg(target_os = "linux")]
#[test]
fn n1_references_local_labels_and_raw_coordinates() {
    let mut editor = Process::new(&["lsp".into()], false);
    let root = editor.root.join("garden");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/lib.rs"), "").unwrap();
    fs::write(root.join("Cargo.toml"), "[package]\nname='garden'\nversion='0.1.0'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n").unwrap();
    fs::write(
        root.join("Cargo.lock"),
        "version = 4\n[[package]]\nname='garden'\nversion='0.1.0'\n",
    )
    .unwrap();
    let path = root.join("src/plot.miz");
    let uri = format!("file://{}", path.display());
    let text = "\u{feff}lemma Seed: 1 = 1 proof thus 1 = 1; end;\r\n::= 🌿 =:: theorem Twin: 1 = 1 by Seed, Seed;\n:: Seed\n";
    fs::write(&path, text).unwrap();
    editor.initialize(json!(format!("file://{}", root.display())));
    editor.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{
            "textDocument":{"uri":uri,"languageId":"mizar","version":1,"text":text}
        }}),
    ));
    editor.assert_silent();
    let label = reference_location(&uri, 0, 7, 11);
    let first = reference_location(&uri, 1, 34, 38);
    let second = reference_location(&uri, 1, 40, 44);
    assert_eq!(
        reference_result(&mut editor, &uri, 0, 7, false),
        json!([first, second])
    );
    for column in [34, 43] {
        assert_eq!(
            reference_result(&mut editor, &uri, 1, column, true),
            json!([label, first, second])
        );
    }
    assert_eq!(reference_result(&mut editor, &uri, 1, 19, false), json!([]));
    for (line, column) in [(0, 11), (1, 38), (1, 44), (2, 3)] {
        assert_eq!(
            reference_result(&mut editor, &uri, line, column, true),
            Value::Null
        );
    }
    fs::write(path, text.replace("\r\n", "\n")).unwrap();
    assert_eq!(
        reference_result(&mut editor, &uri, 0, 8, false),
        Value::Null
    );
    editor.shutdown();
}

#[cfg(target_os = "linux")]
#[test]
fn n1_references_join_forwarded_and_disk_callers_by_version() {
    let (mut editor, client, early, late) = navigation_workspace();
    let root = editor.root.join("atlas");
    let coast = root.join("src/coast.miz");
    let drift = root.join("src/drift.miz");
    let coast_uri = format!("file://{}", coast.display());
    let drift_uri = format!("file://{}", drift.display());
    let saved =
        "\u{feff}import past.pole as Wind;\r\n::= 🧭 =:: lemma Coast: 0 = 0 by Wind.Bearing;\n";
    fs::write(&coast, saved).unwrap();
    // No new publication has captured the new caller yet.
    assert_eq!(
        reference_result(&mut editor, &early, 2, 6, true),
        Value::Null
    );
    let text = "import past.portal as North;\nlemma Drift: 0 = 0 by North.Bearing;";
    fs::write(&drift, text).unwrap();
    editor.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{
            "textDocument":{"uri":drift_uri,"languageId":"mizar","version":1,"text":text}
        }}),
    ));
    editor.assert_silent();
    let a = reference_location(&client, 1, 24, 37);
    let b = reference_location(&coast_uri, 1, 33, 45);
    let c = reference_location(&drift_uri, 1, 22, 35);
    assert_eq!(
        reference_result(&mut editor, &early, 2, 6, false),
        json!([a, b, c])
    );
    assert_eq!(
        reference_result(&mut editor, &drift_uri, 1, 30, true),
        json!([reference_location(&early, 2, 6, 13), a, b, c])
    );
    assert_eq!(
        reference_result(&mut editor, &client, 1, 40, true),
        json!([
            reference_location(&client, 1, 39, 51),
            reference_location(&late, 0, 8, 15)
        ])
    );
    fs::write(coast, saved.replace("\r\n", "\n")).unwrap();
    assert_eq!(
        reference_result(&mut editor, &early, 2, 7, false),
        Value::Null
    );
    editor.shutdown();
}

#[cfg(target_os = "linux")]
#[test]
fn n1_references_withhold_incomplete_workspace() {
    let (mut editor, client, early, _) = navigation_workspace();
    let src = editor.root.join("atlas/src");
    let text = fs::read_to_string(src.join("chart.miz")).unwrap();
    for (version, citation) in [
        (5, "Wind.*"),
        (6, "Wind.Hidden"),
        (7, "Bearing"),
        (8, "Wind.Bearing"),
    ] {
        fs::write(src.join("broken.miz"), format!("import past.portal as Wind, future.portal as East;\ntheorem Lost: 0 = 0 by {citation};")).unwrap();
        if version == 8 {
            fs::write(src.join("invalid.miz"), [0xff]).unwrap();
        }
        editor.send(&frame(
            json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{
                "textDocument":{"uri":client,"version":version},"contentChanges":[{"text":text}]
            }}),
        ));
        editor.assert_silent();
        assert_eq!(
            reference_result(&mut editor, &client, 1, 24, false),
            Value::Null
        );
        assert_eq!(imported_location(&mut editor, &client, 24)["uri"], early);
    }
    editor.shutdown();
}

#[cfg(target_os = "linux")]
#[test]
fn n1_references_require_current_open_and_forwarding_sources() {
    let (mut editor, client, early, _) = navigation_workspace();
    let root = editor.root.join("atlas");
    let relay = root.join("one/src/relay.miz");
    let original = fs::read(&relay).unwrap();
    fs::write(&relay, "import .pole as P, .other as O; export O;").unwrap();
    assert_eq!(
        reference_result(&mut editor, &client, 1, 25, true),
        Value::Null
    );
    fs::write(relay, original).unwrap();
    let text = "import past.portal as Early;\ntheorem Route: 0 = 0 by Early.Bearing;";
    for version in [5, 6] {
        if version == 6 {
            fs::write(root.join("src/chart.miz"), text).unwrap();
        }
        editor.send(&frame(
            json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{
                "textDocument":{"uri":client,"version":version},"contentChanges":[{"text":text}]
            }}),
        ));
        editor.assert_silent();
        let expected = if version == 5 {
            Value::Null
        } else {
            json!([reference_location(&client, 1, 24, 37)])
        };
        assert_eq!(reference_result(&mut editor, &early, 2, 7, false), expected);
    }
    editor.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/didClose","params":{
            "textDocument":{"uri":early}
        }}),
    ));
    editor.assert_silent();
    assert_eq!(
        reference_result(&mut editor, &client, 1, 25, false),
        Value::Null
    );
    editor.shutdown();
}

#[cfg(target_os = "linux")]
#[test]
fn n1_references_require_context_and_publication() {
    let mut editor = Process::new(&["lsp".into()], false);
    editor.send(&frame(
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
            "processId":null,"rootUri":null,"capabilities":{}
        }}),
    ));
    assert_eq!(
        editor.response()["result"]["capabilities"]["referencesProvider"],
        true
    );
    let uri = "file:///missing.miz";
    for context in [Value::Null, json!({}), json!({"includeDeclaration":1})] {
        editor.send(&frame(
            json!({"jsonrpc":"2.0","id":80,"method":"textDocument/references","params":{
                "textDocument":{"uri":uri},"position":{"line":0,"character":0},"context":context
            }}),
        ));
        assert_eq!(editor.response()["error"]["code"], -32602);
    }
    editor.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/references","params":{}}),
    ));
    assert_eq!(reference_result(&mut editor, uri, 0, 0, false), Value::Null);
    editor.shutdown();
}

#[cfg(target_os = "linux")]
#[test]
fn n9_root_alias_swap_invalidates_locked_navigation() {
    let mut editor = Process::new(&["lsp".into()], false);
    let root = editor.root.join("workspace");
    let caller = "import past.pole as Early, future.pole as Late;\ntheorem Trace: 0 = 0 by Early.Bearing, Late.Bearing;";
    let lock = "version = 4\n[[package]]\nname='atlas'\nversion='0.3.0'\ndependencies=['compass 1.0.0','compass 2.0.0']\n[[package]]\nname='compass'\nversion='1.0.0'\n[[package]]\nname='compass'\nversion='2.0.0'\n";
    for (dir, name, version, deps) in [
        (
            "atlas",
            "atlas",
            "0.3.0",
            "[dependencies]\npast.workspace=true\nfuture.workspace=true",
        ),
        ("one", "compass", "1.0.0", ""),
        ("two", "compass", "2.0.0", ""),
    ] {
        let package = root.join(dir);
        fs::create_dir_all(package.join("src")).unwrap();
        fs::write(package.join("src/lib.rs"), "").unwrap();
        fs::write(package.join("Cargo.toml"), format!(
            "[package]\nname='{name}'\nversion='{version}'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n{deps}\n"
        )).unwrap();
        // Each package hash stops at its own lock, before the virtual root.
        fs::write(package.join("Cargo.lock"), lock).unwrap();
        if dir == "atlas" {
            fs::write(package.join("src/chart.miz"), caller).unwrap();
        } else {
            fs::write(
                package.join("src/pole.miz"),
                "theorem Bearing: 0 = 0 proof thus 0 = 0; end;",
            )
            .unwrap();
        }
    }
    fs::write(root.join("Cargo.lock"), lock).unwrap();
    let select = |past: &str, future: &str| {
        fs::write(root.join("Cargo.toml"), format!(
            "[workspace]\nmembers=['atlas']\nexclude=['one','two']\nresolver='3'\n[workspace.dependencies]\npast={{package='compass',path='{past}'}}\nfuture={{package='compass',path='{future}'}}\n"
        )).unwrap();
    };
    select("one", "two");
    let client = format!("file://{}/atlas/src/chart.miz", root.display());
    editor.initialize(json!(format!("file://{}", root.display())));
    editor.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{
            "textDocument":{"uri":client,"languageId":"mizar","version":1,"text":caller}
        }}),
    ));
    let hover = |editor: &mut Process| {
        editor.send(&frame(
            json!({"jsonrpc":"2.0","id":31,"method":"textDocument/hover","params":{
                "textDocument":{"uri":client},"position":{"line":1,"character":24}
            }}),
        ));
        let response = editor.response();
        assert_eq!(response["id"], 31);
        response.get("result").unwrap().clone()
    };
    for (dir, version) in [("one", "1.0.0"), ("two", "2.0.0")] {
        if dir == "two" {
            select("two", "one");
            assert_eq!(
                reference_result(&mut editor, &client, 1, 24, true),
                Value::Null
            );
            assert_eq!(imported_location(&mut editor, &client, 24), Value::Null);
            assert_eq!(hover(&mut editor), Value::Null);
            editor.send(&frame(
                json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{
                    "textDocument":{"uri":client,"version":2},"contentChanges":[{"text":caller}]
                }}),
            ));
        }
        editor.assert_silent();
        let owner = format!("file://{}/{dir}/src/pole.miz", root.display());
        assert_eq!(
            reference_result(&mut editor, &client, 1, 24, true),
            json!([
                reference_location(&client, 1, 24, 37),
                reference_location(&owner, 0, 8, 15)
            ])
        );
        assert_eq!(imported_location(&mut editor, &client, 24)["uri"], owner);
        assert_eq!(
            hover(&mut editor)["contents"]["value"],
            format!(
                "theorem Bearing : 0 = 0\nDeclared in compass {version} · pole\nAccessed as Early.Bearing"
            )
        );
    }
    editor.shutdown();
}

#[cfg(target_os = "linux")]
#[test]
fn sibling_index_and_references_share_the_raw_owner() {
    let mut editor = Process::new(&["lsp".into()], false);
    let root = editor.root.join("observatory");
    let src = root.join("src");
    fs::create_dir_all(&src).unwrap();
    fs::write(src.join("lib.rs"), "").unwrap();
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname='observatory'\nversion='0.2.0'\nedition='2024'\n\
         [package.metadata.mizar]\nedition='2026'\n",
    )
    .unwrap();
    fs::write(
        root.join("Cargo.lock"),
        "version = 4\n[[package]]\nname='observatory'\nversion='0.2.0'\n",
    )
    .unwrap();
    let owner = src.join("beacon.miz");
    let caller = src.join("chart.miz");
    let raw = "\u{feff}::: Light 🌠\r\npublic theorem Flare: 0 = 0 proof thus 0 = 0; end;\r\n";
    let saved = "import .beacon as Sky;\r\n::= 🌠 =:: theorem Orbit: 0 = 0 by Sky.Flare;\n";
    fs::write(&owner, raw).unwrap();
    fs::write(&caller, saved).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_mizar"))
        .current_dir(&root)
        .args(["doc", "--locked", "--offline"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let page = fs::read_to_string(root.join("docs/index.html")).unwrap();
    let (index, body) = page
        .split_once("<h2>Declaration index</h2>")
        .unwrap()
        .1
        .split_once("</ul>")
        .unwrap();
    let (before, _) = index.split_once("\">Flare</a>").unwrap();
    let anchor = before.rsplit_once("href=\"#").unwrap().1;
    assert!(index.contains(&format!("In chart: <a href=\"#{anchor}\">Sky.Flare</a>")));
    let start = raw.find("theorem").unwrap();
    assert!(body.contains(&format!(
        "<div id=\"{anchor}\">\n<article data-start=\"{start}\""
    )));
    assert!(body.contains("Source: src/beacon.miz:2</a>"));

    let uri = format!("file://{}", owner.display());
    let other = format!("file://{}", caller.display());
    editor.initialize(json!(format!("file://{}", root.display())));
    editor.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{
            "textDocument":{"uri":uri,"languageId":"mizar","version":1,"text":raw}
        }}),
    ));
    editor.assert_silent();
    assert_eq!(
        reference_result(&mut editor, &uri, 1, 15, true),
        json!([
            reference_location(&uri, 1, 15, 20),
            reference_location(&other, 1, 35, 44)
        ])
    );
    // The unopened caller still normalizes to the same text, but its raw map changed.
    fs::write(caller, saved.replace("\r\n", "\n")).unwrap();
    assert_eq!(
        reference_result(&mut editor, &uri, 1, 15, true),
        Value::Null
    );
    editor.shutdown();
}

#[cfg(target_os = "linux")]
#[test]
fn n15_first_root_caller_invalidates_member_references() {
    let mut editor = Process::new(&["lsp".into()], false);
    let root = editor.root.join("observer");
    let uri = |path: &str| format!("file://{}", root.join(path).display());
    let north = uri("north/src/beacon.miz");
    let south = uri("south/src/beacon.miz");
    let owner = "theorem Signal: 0 = 0 proof thus 0 = 0; end;\ntheorem Local: 0 = 0 by Signal;\n";
    let manifest = "[package]\nname='observer'\nversion='0.1.0'\nedition='2024'\n\
                    [workspace]\nmembers=['north','south','src/empty']\n\
                    [dependencies]\nnorth={path='north'}\nsouth={path='south'}\n";
    let edition = "[package.metadata.mizar]\nedition='2026'\n";
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/lib.rs"), "").unwrap();
    fs::write(root.join("Cargo.toml"), manifest).unwrap();
    fs::write(
        root.join("Cargo.lock"),
        "version = 4\n[[package]]\nname='empty'\nversion='0.1.0'\n\
         [[package]]\nname='north'\nversion='0.1.0'\n\
         [[package]]\nname='observer'\nversion='0.1.0'\ndependencies=['north','south']\n\
         [[package]]\nname='south'\nversion='0.1.0'\n",
    )
    .unwrap();
    // An indexed member under src need not own any Mizar sources yet.
    for (dir, name) in [
        ("north", "north"),
        ("south", "south"),
        ("src/empty", "empty"),
    ] {
        let package = root.join(dir);
        fs::create_dir_all(package.join("src")).unwrap();
        fs::write(package.join("src/lib.rs"), "").unwrap();
        fs::write(
            package.join("Cargo.toml"),
            format!("[package]\nname='{name}'\nversion='0.1.0'\nedition='2024'\n{edition}"),
        )
        .unwrap();
        if name != "empty" {
            fs::write(package.join("src/beacon.miz"), owner).unwrap();
        }
    }
    editor.initialize(json!(format!("file://{}", root.display())));
    for uri in [&north, &south] {
        editor.send(&frame(
            json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{
                "textDocument":{"uri":uri,"languageId":"mizar","version":1,"text":owner}
            }}),
        ));
    }
    editor.assert_silent();
    for uri in [&north, &south] {
        let local = reference_location(uri, 1, 24, 30);
        assert_eq!(
            reference_result(&mut editor, uri, 0, 8, false),
            json!([local])
        );
        assert_eq!(
            reference_result(&mut editor, uri, 0, 8, true),
            json!([reference_location(uri, 0, 8, 14), local])
        );
    }

    // The first Mizar source in the root changes the selection without a Cargo edit.
    let caller = root.join("src/caller.miz");
    let qualified = "import north.beacon as N;\ntheorem Caller: 0 = 0 by N.Signal;\n";
    fs::write(&caller, qualified).unwrap();
    for uri in [&north, &south] {
        assert_eq!(reference_result(&mut editor, uri, 0, 8, false), Value::Null);
    }
    for version in 2..=5 {
        match version {
            2 => {} // The default root edition still lacks a complete projection.
            3 => fs::write(root.join("Cargo.toml"), format!("{manifest}{edition}")).unwrap(),
            4 => fs::write(
                &caller,
                "import north.beacon as N, south.beacon as S;\ntheorem Caller: 0 = 0 by Signal;\n",
            )
            .unwrap(),
            _ => fs::write(&caller, qualified).unwrap(),
        }
        editor.send(&frame(
            json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{
                "textDocument":{"uri":north,"version":version},"contentChanges":[{"text":owner}]
            }}),
        ));
        editor.assert_silent();
        if version == 2 || version == 4 {
            for uri in [&north, &south] {
                assert_eq!(reference_result(&mut editor, uri, 0, 8, true), Value::Null);
            }
            continue;
        }
        let local = reference_location(&north, 1, 24, 30);
        let remote = reference_location(&uri("src/caller.miz"), 1, 25, 33);
        assert_eq!(
            reference_result(&mut editor, &north, 0, 8, false),
            json!([local, remote])
        );
        assert_eq!(
            reference_result(&mut editor, &north, 0, 8, true),
            json!([reference_location(&north, 0, 8, 14), local, remote])
        );
        assert_eq!(
            reference_result(&mut editor, &south, 0, 8, false),
            json!([reference_location(&south, 1, 24, 30)])
        );
    }
    editor.shutdown();
}

#[cfg(target_os = "linux")]
#[test]
fn stdio_member_references_survive_export_repair_until_first_root_caller() {
    let mut editor = Process::new(&["lsp".into()], false);
    let root = editor.root.join("observer");
    let member = root.join("north");
    let uri = |path: &str| format!("file://{}", root.join(path).display());
    let beacon = uri("north/src/beacon.miz");
    let relay = uri("north/src/relay.miz");
    let owner =
        "public theorem Signal: 0 = 0 proof thus 0 = 0; end;\ntheorem Local: 0 = 0 by Signal;\n";
    for dir in [&root, &member] {
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(dir.join("src/lib.rs"), "").unwrap();
    }
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname='observer'\nversion='0.1.0'\nedition='2024'\n\
         [package.metadata.mizar]\nedition='2026'\n[workspace]\nmembers=['north']\n\
         [dependencies]\nnorth={path='north'}\n",
    )
    .unwrap();
    fs::write(
        member.join("Cargo.toml"),
        "[package]\nname='north'\nversion='0.1.0'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n",
    )
    .unwrap();
    fs::write(
        root.join("Cargo.lock"),
        "version = 4\n[[package]]\nname='north'\nversion='0.1.0'\n\
         [[package]]\nname='observer'\nversion='0.1.0'\ndependencies=['north']\n",
    )
    .unwrap();
    fs::write(member.join("src/beacon.miz"), owner).unwrap();
    fs::write(
        member.join("src/relay.miz"),
        "import .beacon as B; export B;",
    )
    .unwrap();

    let request = |editor: &mut Process, id: u32, method: &str, params: &Value| {
        editor.send(&frame(
            json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}),
        ));
        let response = editor.response();
        assert_eq!(response["id"], id, "{response}");
        response
    };
    request(
        &mut editor,
        1,
        "initialize",
        &json!({"processId":null,"rootUri":format!("file://{}", root.display()),
            "capabilities":{"textDocument":{"codeAction":{"dataSupport":true,
                "resolveSupport":{"properties":["edit"]}}}}}),
    );
    editor.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{
            "textDocument":{"uri":beacon,"languageId":"mizar","version":1,"text":owner}
        }}),
    ));
    let declaration = reference_location(&beacon, 0, 15, 21);
    let local = reference_location(&beacon, 1, 24, 30);
    let await_references = |editor: &mut Process, expected: Value| {
        let deadline = Instant::now() + TIMEOUT;
        loop {
            let result = reference_result(editor, &beacon, 0, 15, true);
            if !result.is_null() {
                assert_eq!(result, expected);
                break;
            }
            assert!(Instant::now() < deadline, "missing references: {expected}");
            thread::sleep(Duration::from_millis(20));
        }
    };
    await_references(&mut editor, json!([declaration, local]));

    // Native diagnostics select the same member and require both sources open.
    let workspace = root.join("mizar.workspace");
    fs::write(&workspace, "[workspace]\nmembers=['north']\n").unwrap();
    fs::write(
        member.join("mizar.pkg"),
        "[package]\nname='north'\nversion='0.1.0'\n",
    )
    .unwrap();
    fs::write(
        root.join("mizar.lock"),
        "schema_version = 1\n[[package]]\nname='north'\nversion='0.1.0'\n\
         source = { kind = 'workspace', path = 'north' }\ndependencies = []\n",
    )
    .unwrap();
    let mut text = String::from("export Std definition end;");
    editor.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{
            "textDocument":{"uri":relay,"languageId":"mizar","version":7,"text":text}
        }}),
    ));
    let publication = |editor: &Process, uri: &str, version: i32| {
        let message = editor.response();
        assert_eq!(
            message["method"], "textDocument/publishDiagnostics",
            "{message}"
        );
        assert_eq!(message["params"]["uri"], uri);
        assert_eq!(message["params"]["version"], version);
        message["params"]["diagnostics"].clone()
    };
    assert_eq!(publication(&editor, &beacon, 1), json!([]));
    let diagnostics = publication(&editor, &relay, 7);
    assert_eq!(diagnostics.as_array().unwrap().len(), 1, "{diagnostics}");
    let diagnostic = &diagnostics[0];
    assert_eq!(diagnostic["code"], "E0041");
    let start = json!({"line":0,"character":11});
    assert_eq!(
        diagnostic["range"],
        json!({"start":start,"end":{"line":0,"character":21}})
    );
    let actions = request(
        &mut editor,
        2,
        "textDocument/codeAction",
        &json!({"textDocument":{"uri":relay},"range":diagnostic["range"],
            "context":{"diagnostics":diagnostics,"only":["quickfix"]}}),
    );
    assert_eq!(actions["result"].as_array().unwrap().len(), 1, "{actions}");
    let action = &actions["result"][0];
    assert_eq!(action["kind"], "quickfix");
    assert_eq!(action["data"]["id"], diagnostic["data"]["id"]);
    assert_eq!(action["data"]["snapshot"], diagnostic["data"]["snapshot"]);
    let resolved = request(&mut editor, 3, "codeAction/resolve", action);
    let edit = &resolved["result"]["edit"];
    assert_eq!(
        edit,
        &json!({"documentChanges":[{
            "textDocument":{"uri":relay,"version":7},
            "edits":[{"range":{"start":start,"end":start},"newText":";"}]
        }]})
    );
    let insertion = &edit["documentChanges"][0]["edits"][0];
    text.insert_str(11, insertion["newText"].as_str().unwrap());
    editor.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{
            "textDocument":{"uri":relay,"version":8},"contentChanges":[{"text":text}]
        }}),
    ));
    assert_eq!(publication(&editor, &beacon, 1), json!([]));
    assert_eq!(publication(&editor, &relay, 8), json!([]));
    assert_eq!(
        request(&mut editor, 4, "codeAction/resolve", action)["error"]["code"],
        -32801
    );

    // Close the unsaved overlay and reacquire the locked Cargo publication.
    fs::remove_file(workspace).unwrap();
    editor.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/didClose","params":{
            "textDocument":{"uri":relay}
        }}),
    ));
    await_references(&mut editor, json!([declaration, local]));
    fs::write(
        root.join("src/caller.miz"),
        "import north.beacon as N;\ntheorem Caller: 0 = 0 by N.Signal;\n",
    )
    .unwrap();
    assert_eq!(
        reference_result(&mut editor, &beacon, 0, 15, true),
        Value::Null
    );
    editor.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{
            "textDocument":{"uri":beacon,"version":2},"contentChanges":[{"text":owner}]
        }}),
    ));
    let remote = reference_location(&uri("src/caller.miz"), 1, 25, 33);
    await_references(&mut editor, json!([declaration, local, remote]));
    editor.shutdown();
}

#[cfg(target_os = "linux")]
#[test]
fn public_lemma_completion_references_and_doc_kind_share_original_declaration() {
    fn between<'a>(text: &'a str, left: &str, right: &str) -> &'a str {
        let (_, tail) = text.split_once(left).unwrap();
        tail.split_once(right).unwrap().0
    }

    let mut editor = Process::new(&["lsp".into()], false);
    let root = editor.root.join("survey");
    let uri = |path: &str| format!("file://{}", root.join(path).display());
    let client = uri("src/map.miz");
    let caller = "import first.entry as Dawn, first.light as Direct, second.entry as Dusk;\ntheorem Sight: 6 = 6 by Dawn.Ray, Direct.Ray, Dusk.Ray;\n";
    let disk =
        "\u{feff}import first.entry as Sun;\r\n::= 🌠 =:: lemma Trail: 6 = 6 by Sun.Ray;\r\n";
    let raw = "private lemma Veil: 6 = 6 proof thus 6 = 6; end;\npublic lemma Ray: 6 = 6 proof thus 6 = 6 by Veil; end;\n";
    for (dir, name, version, extra) in [
        (
            "",
            "survey",
            "0.4.0",
            "[workspace]\nexclude=['east','west']\n[dependencies]\nfirst={package='optics',path='east'}\nsecond={package='optics',path='west'}",
        ),
        ("east", "optics", "3.0.0", ""),
        ("west", "optics", "4.0.0", ""),
    ] {
        let package = root.join(dir);
        let src = package.join("src");
        fs::create_dir_all(&src).unwrap();
        fs::write(src.join("lib.rs"), "").unwrap();
        fs::write(package.join("Cargo.toml"), format!(
            "[package]\nname='{name}'\nversion='{version}'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n{extra}\n"
        )).unwrap();
        if !dir.is_empty() {
            fs::write(src.join("entry.miz"), "import .light as Beam; export Beam;").unwrap();
            fs::write(src.join("light.miz"), raw).unwrap();
        }
    }
    let lock = "version = 4\n[[package]]\nname='survey'\nversion='0.4.0'\ndependencies=['optics 3.0.0','optics 4.0.0']\n[[package]]\nname='optics'\nversion='3.0.0'\n[[package]]\nname='optics'\nversion='4.0.0'\n";
    fs::write(root.join("Cargo.lock"), lock).unwrap();
    fs::write(root.join("src/map.miz"), caller).unwrap();
    fs::write(root.join("src/trail.miz"), disk).unwrap();
    editor.initialize(json!(uri("")));
    editor.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{
            "textDocument":{"uri":client,"languageId":"mizar","version":1,"text":caller}
        }}),
    ));
    editor.assert_silent();

    let owners = [
        ("optics 3.0.0 · light", "east/src/light.miz"),
        ("optics 4.0.0 · light", "west/src/light.miz"),
    ];
    let line = caller.lines().nth(1).unwrap();
    let start = raw.find("lemma Ray").unwrap();
    let end = raw.trim_end().len();
    let mut sites = Vec::new();
    for (access, (owner, file)) in [
        ("Dawn.Ray", owners[0]),
        ("Direct.Ray", owners[0]),
        ("Dusk.Ray", owners[1]),
    ] {
        let column = line.find(access).unwrap() as u32;
        let cursor = column + access.find("Ray").unwrap() as u32;
        editor.send(&frame(
            json!({"jsonrpc":"2.0","id":37,"method":"textDocument/completion","params":{
                "textDocument":{"uri":client},"position":{"line":1,"character":cursor}
            }}),
        ));
        let reply = editor.response();
        assert_eq!(reply["id"], 37);
        let [item] = reply["result"].as_array().unwrap().as_slice() else {
            panic!("{reply}")
        };
        assert_eq!(item["label"], "Ray");
        assert_eq!(item["data"]["accessPath"], access);
        assert_eq!(
            item["data"]["identity"],
            json!([owner, root.join(file), start, end]).to_string()
        );
        assert_eq!(
            item["detail"],
            format!(
                "Source: {client} (version 1)\nlemma Ray : 6 = 6\nDeclared in {owner}\nAccessed as {access}"
            )
        );
        sites.push(reference_location(
            &client,
            1,
            column,
            column + access.len() as u32,
        ));
    }

    // References select the label inside the completed declaration shell.
    let trail = between(disk, "\r\n", "Sun.Ray").encode_utf16().count() as u32;
    let extra = reference_location(&uri("src/trail.miz"), 1, trail, trail + 7);
    let dawn = line.find("Dawn").unwrap() as u32;
    let direct = line.find("Direct").unwrap() as u32;
    let label = |file| reference_location(&uri(file), 1, 13, 16);
    assert_eq!(
        reference_result(&mut editor, &client, 1, dawn, false),
        json!([sites[0], sites[1], extra])
    );
    assert_eq!(
        reference_result(&mut editor, &client, 1, direct, true),
        json!([label(owners[0].1), sites[0], sites[1], extra])
    );
    assert_eq!(
        reference_result(
            &mut editor,
            &client,
            1,
            line.find("Dusk").unwrap() as u32,
            true
        ),
        json!([sites[2], label(owners[1].1)])
    );

    let output = Command::new(env!("CARGO_BIN_EXE_mizar"))
        .current_dir(&root)
        .args(["doc", "--locked", "--offline"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let page = fs::read_to_string(root.join("docs/index.html")).unwrap();
    let kinds = between(&page, "<h2>Declarations by kind</h2>", "</nav>");
    let group = between(kinds, "<summary>lemma</summary>", "</details>");
    let index = between(&page, "<h2>Declaration index</h2>", "</ul>");
    assert_eq!(group.matches(">Ray · External").count(), 2);
    for ((owner, file), aliases) in [
        (owners[0], &["Dawn", "Direct", "Sun"][..]),
        (owners[1], &["Dusk"][..]),
    ] {
        let (before, _) = group
            .split_once(&format!("\">Ray · External · {owner}</a>"))
            .unwrap();
        let (_, target) = before.rsplit_once("href=\"#").unwrap();
        let id = format!("id=\"{target}\"");
        assert_eq!(page.matches(&id).count(), 1);
        let row = between(index, &id, "</li>");
        let anchor = between(row, "href=\"#", "\"");
        assert!(row.contains(&format!(">Ray</a> · lemma · {owner} · {file}:2")));
        for name in ["Dawn", "Direct", "Sun", "Dusk"] {
            assert_eq!(
                row.contains(&format!("href=\"#{anchor}\">{name}.Ray</a>")),
                aliases.contains(&name)
            );
        }
        let id = format!("id=\"{anchor}\"");
        assert_eq!(page.matches(&id).count(), 1);
        let detail = between(&page, &format!("<div {id}>"), "</div>");
        assert!(detail.contains(&format!("href=\"../{file}\"")));
        assert!(detail.contains(&format!(
            "from {owner}<br><code>lemma Ray : 6 = 6</code> · Source: {file}:2"
        )));
        assert!(detail.contains(&format!("href=\"#{target}\">Declaration index</a>")));
        assert_eq!(fs::read_to_string(root.join(file)).unwrap(), raw);
    }
    assert!(!page.contains("Veil"));
    assert!(page.contains("Verification: unknown · Used by: unavailable"));
    assert!(page.contains("Actual usage: unavailable"));
    for (file, text) in [
        ("Cargo.lock", lock),
        ("src/map.miz", caller),
        ("src/trail.miz", disk),
    ] {
        assert_eq!(fs::read_to_string(root.join(file)).unwrap(), text);
    }
    editor.shutdown();
}

#[cfg(target_os = "linux")]
#[test]
fn saved_crlf_imports_project_original_sites_and_owners() {
    let mut editor = Process::new(&["lsp".into()], false);
    let root = editor.root.join("shore");
    let uri = |path: &str| format!("file://{}", root.join(path).display());
    let client = uri("src/surf.miz");
    let caller = "import jade.inlet as Mint, jade.wave as Real, lilac.inlet as Plum;\n::= 🐬🌊 =:: theorem Surf: 8 = 8 by Mint.Crest, Real.Crest, Plum.Crest;\n";
    let leaf = ":: lake\n::= 🐚 =:: public lemma Crest: 8 = 8 proof\n  thus 8 = 8; end;\n";
    let relay = "import .wave as Tide;\nexport Tide;\n";
    for (dir, name, version, extra) in [
        (
            "",
            "shore",
            "0.1.0",
            "[workspace]\nexclude=['bay','cape']\n[dependencies]\njade={package='lagoon',path='bay'}\nlilac={package='lagoon',path='cape'}",
        ),
        ("bay", "lagoon", "1.2.3", ""),
        ("cape", "lagoon", "4.5.6", ""),
    ] {
        let package = root.join(dir);
        let src = package.join("src");
        fs::create_dir_all(&src).unwrap();
        fs::write(src.join("lib.rs"), "").unwrap();
        fs::write(package.join("Cargo.toml"), format!(
            "[package]\nname='{name}'\nversion='{version}'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n{extra}\n"
        )).unwrap();
        if !dir.is_empty() {
            fs::write(src.join("inlet.miz"), relay).unwrap();
            fs::write(src.join("wave.miz"), leaf).unwrap();
        }
    }
    let lock = "version = 4\n[[package]]\nname='shore'\nversion='0.1.0'\ndependencies=['lagoon 1.2.3','lagoon 4.5.6']\n[[package]]\nname='lagoon'\nversion='1.2.3'\n[[package]]\nname='lagoon'\nversion='4.5.6'\n";
    fs::write(root.join("Cargo.lock"), lock).unwrap();
    let open = |editor: &mut Process, file: &str, text: &str| {
        editor.send(&frame(
            json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{
                "textDocument":{"uri":uri(file),"languageId":"mizar","version":1,"text":text}
            }}),
        ));
    };
    let change = |editor: &mut Process, version: u32, text: &str| {
        editor.send(&frame(
            json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{
                "textDocument":{"uri":client,"version":version},"contentChanges":[{"text":text}]
            }}),
        ));
        editor.assert_silent();
    };
    let query = |editor: &mut Process, method: &str, column: u32| {
        let mut params =
            json!({"textDocument":{"uri":client},"position":{"line":1,"character":column}});
        if method == "references" {
            params["context"] = json!({"includeDeclaration":true});
        }
        editor.send(&frame(json!({"jsonrpc":"2.0","id":71,"method":format!("textDocument/{method}"),"params":params})));
        let reply = editor.response();
        eprintln!("{method} {column} {reply}");
        assert_eq!(reply["id"], 71);
        reply.get("result").unwrap().clone()
    };
    let absent = |editor: &mut Process, column| {
        for method in ["definition", "hover", "references"] {
            assert_eq!(query(editor, method, column), Value::Null);
        }
        assert_eq!(query(editor, "completion", column), json!([]));
    };
    let check = |editor: &mut Process, version: u32, raw: &str| {
        let start = raw.find("lemma Crest").unwrap();
        let end = raw.trim_end().len();
        let site = |column| reference_location(&client, 1, column, column + 10);
        for (column, access, dir, package) in [
            (36, "Mint.Crest", "bay", "1.2.3"),
            (48, "Real.Crest", "bay", "1.2.3"),
            (60, "Plum.Crest", "cape", "4.5.6"),
        ] {
            let file = format!("{dir}/src/wave.miz");
            let owner = format!("lagoon {package} · wave");
            let detail = format!("lemma Crest : 8 = 8\nDeclared in {owner}\nAccessed as {access}");
            // The last character is outside the loaded site when CRLF precedes it.
            let cursor = column + 9;
            assert_eq!(
                query(editor, "definition", cursor),
                json!({"uri":uri(&file),"range":{
                    "start":{"line":1,"character":18},"end":{"line":2,"character":18}
                }})
            );
            assert_eq!(
                query(editor, "hover", cursor),
                json!({
                    "contents":{"kind":"plaintext","value":detail},"range":site(column)["range"]
                })
            );
            assert_eq!(
                query(editor, "completion", cursor),
                json!([{
                    "label":"Crest","insertText":"Crest","insertTextFormat":1,"kind":6,"sortText":"00000000",
                    "detail":format!("Source: {client} (version {version})\n{detail}"),
                    "data":{"rank":1,"identity":json!([owner,root.join(&file),start,end]).to_string(),"accessPath":access}
                }])
            );
            let label = reference_location(&uri(&file), 1, 24, 29);
            let group = if dir == "bay" {
                json!([label, site(36), site(48)])
            } else {
                json!([label, site(60)])
            };
            assert_eq!(query(editor, "references", cursor), group);
        }
        absent(editor, 46);
    };

    let input = root.join("src/surf.miz");
    let crlf = caller.replace('\n', "\r\n");
    let owner = leaf.replace('\n', "\r\n");
    fs::write(&input, &crlf).unwrap();
    editor.initialize(json!(uri("")));
    open(&mut editor, "src/surf.miz", &crlf);
    editor.assert_silent();
    check(&mut editor, 1, leaf);

    // Only the never-opened targets changed. Even the other version must go stale.
    fs::write(root.join("bay/src/wave.miz"), &owner).unwrap();
    absent(&mut editor, 69);
    fs::write(root.join("cape/src/wave.miz"), &owner).unwrap();
    change(&mut editor, 2, &crlf);
    check(&mut editor, 2, &owner);

    fs::write(&input, caller).unwrap();
    absent(&mut editor, 45);
    open(&mut editor, "bay/src/wave.miz", &owner);
    change(&mut editor, 3, caller);
    check(&mut editor, 3, &owner);

    // An unsaved newline edit has identical loaded text. Saving alone cannot
    // publish the rejected buffer. Recapture also covers a mapped re-export.
    change(&mut editor, 4, &crlf);
    absent(&mut editor, 45);
    fs::write(&input, &crlf).unwrap();
    absent(&mut editor, 45);
    let forward = root.join("bay/src/inlet.miz");
    let mixed = relay.replacen('\n', "\r\n", 1);
    fs::write(&forward, &mixed).unwrap();
    change(&mut editor, 5, &crlf);
    check(&mut editor, 5, &owner);
    let shifted = format!("{}\r\n", relay.trim_end());
    assert_eq!(mixed.len(), shifted.len());
    let (before, map) = mizar_session::normalize_source_text(&mixed);
    let (after, other) = mizar_session::normalize_source_text(&shifted);
    assert_eq!(before, after);
    assert_ne!(map, other);
    fs::write(&forward, shifted).unwrap();
    absent(&mut editor, 69);
    fs::write(&forward, mixed).unwrap();
    fs::write(root.join("Cargo.lock"), format!("{lock}\n")).unwrap();
    absent(&mut editor, 45);
    fs::write(root.join("Cargo.lock"), lock).unwrap();

    // Rebuilding while an open target has a different map from disk must
    // refuse the closure, even when both texts load to the very same lemma.
    let bay = root.join("bay/src/wave.miz");
    fs::write(&bay, owner.replacen("\r\n", "\n", 1)).unwrap();
    change(&mut editor, 6, &crlf);
    absent(&mut editor, 45);
    fs::write(&bay, &owner).unwrap();
    change(&mut editor, 7, &crlf);
    assert_eq!(
        query(&mut editor, "definition", 45)["uri"],
        uri("bay/src/wave.miz")
    );
    editor.send(&frame(
        json!({"jsonrpc":"2.0","method":"textDocument/didClose","params":{
            "textDocument":{"uri":uri("bay/src/wave.miz")}
        }}),
    ));
    editor.assert_silent();
    absent(&mut editor, 45);
    editor.shutdown();
}
