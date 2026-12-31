//! One read-only lookup against the locked Cargo stdio server.
use std::{
    collections::BTreeSet,
    fs,
    io::{BufRead, BufReader, Read, Write},
    path::Path,
    process::{Command, Stdio},
    time::Duration,
};

use mizar_session::source::file_path_from_document_uri;
use serde_json::{Value, json};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
type Position = (u32, u32);
type Location<'a> = (&'a str, Position, Position);

fn file_uri(path: &Path) -> Result<String> {
    use std::fmt::Write;
    let mut uri = String::from("file://");
    for byte in path.to_str().ok_or("expected UTF-8 path")?.bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte) {
            uri.push(char::from(byte));
        } else {
            write!(uri, "%{byte:02X}")?;
        }
    }
    Ok(uri)
}

fn location<'a>(root: &Path, value: &'a Value) -> Result<Location<'a>> {
    let uri = value["uri"].as_str().ok_or("missing URI")?;
    let path = file_path_from_document_uri(uri).ok_or("invalid file URI")?;
    let relative = path
        .strip_prefix(root)?
        .to_str()
        .ok_or("expected UTF-8 path")?;
    if !relative.ends_with(".miz")
        || relative
            .split('/')
            .any(|part| matches!(part, "" | "." | ".."))
        || file_uri(&root.join(relative))? != uri
    {
        return Err("invalid workspace location".into());
    }
    let position = |key: &str| -> Result<Position> {
        let p = &value["range"][key];
        Ok((
            serde_json::from_value(p["line"].clone())?,
            serde_json::from_value(p["character"].clone())?,
        ))
    };
    let start = position("start")?;
    let end = position("end")?;
    if start >= end {
        return Err("invalid range".into());
    }
    Ok((uri, start, end))
}

fn report(
    root: &Path,
    selected: &str,
    cursor: Position,
    [definition, uses, all]: &[Value; 3],
) -> Result<String> {
    use std::fmt::Write;
    let Some(rows) = all.as_array() else {
        return Err("references unavailable or no match".into());
    };
    let locations = rows
        .iter()
        .map(|v| location(root, v))
        .collect::<Result<BTreeSet<_>>>()?;
    if locations.is_empty() || locations.len() != rows.len() {
        return Err("empty or duplicate inclusive locations".into());
    }
    let target = (!definition.is_null())
        .then(|| location(root, definition))
        .transpose()?;
    let hits = locations
        .iter()
        .filter(|&&(file, from, to)| file == selected && from <= cursor && cursor < to)
        .count();
    // Definition covers the whole declaration. Only the references delta identifies its label.
    let mut label = None;
    if let Some(rows) = uses.as_array() {
        let callers = rows
            .iter()
            .map(|v| location(root, v))
            .collect::<Result<BTreeSet<_>>>()?;
        if hits == 1
            && callers.len() == rows.len()
            && callers.is_subset(&locations)
            && locations.len() == callers.len() + 1
        {
            label = locations
                .difference(&callers)
                .next()
                .copied()
                .filter(|&(uri, start, end)| {
                    target.is_none_or(|(file, from, to)| file == uri && from <= start && end <= to)
                });
        }
    } else if !uses.is_null() {
        return Err("invalid references response".into());
    }
    let mut output =
        String::from("Returned locations only (UTF-16). Workspace coverage unknown.\n");
    let mut previous = None;
    for site @ &(uri, (line, column), (end_line, end_column)) in &locations {
        if previous != Some(uri) {
            writeln!(output, "{uri}")?;
            previous = Some(uri);
        }
        let role = match label {
            Some(owner) if owner == *site => "declaration",
            Some(_) => "use",
            None => "unknown",
        };
        writeln!(
            output,
            "  {role} [{line}:{column}, {end_line}:{end_column})"
        )?;
    }
    Ok(output)
}

fn main() -> Result<()> {
    let args = std::env::args().collect::<Vec<_>>();
    let [_, binary, workspace, caller, line, column] = args.as_slice() else {
        return Err(
            "usage: references /absolute/path/to/mizar workspace src/file.miz line column".into(),
        );
    };
    let binary = Path::new(binary);
    let root = fs::canonicalize(workspace)?;
    let path = root.join(caller);
    let cursor: Position = (line.parse()?, column.parse()?);
    if !binary.is_absolute()
        || !binary.canonicalize()?.ends_with("mizar")
        || !binary.is_file()
        || root.parent().is_none()
        || root != std::path::absolute(workspace)?
        || !root.join("Cargo.toml").symlink_metadata()?.is_file()
        || !root.join("Cargo.lock").symlink_metadata()?.is_file()
        || root.join("mizar.pkg").try_exists()?
        || root.join("mizar.workspace").try_exists()?
        || !caller.ends_with(".miz")
        || caller.split('/').any(|s| matches!(s, "" | "." | ".."))
    {
        return Err(
            "expected trusted mizar, locked Cargo workspace and relative .miz source".into(),
        );
    }
    let read = || -> Result<String> {
        if path.canonicalize()? != path || !path.symlink_metadata()?.is_file() {
            return Err("expected regular saved source".into());
        }
        let file = fs::File::open(&path)?;
        #[cfg(target_os = "linux")]
        {
            use std::os::{fd::AsRawFd, unix::fs::MetadataExt};
            let fd = format!("/proc/self/fd/{}", file.as_raw_fd());
            if fs::read_link(fd)? != path || file.metadata()?.nlink() != 1 {
                return Err("linked or replaced source".into());
            }
        }
        std::io::read_to_string(file).map_err(Into::into)
    };
    let text = read()?;
    let uri = file_uri(&path)?;
    let mut server = Command::new(binary)
        .arg("lsp")
        .current_dir(&root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let result = (|| -> Result<_> {
        let mut input = server.stdin.take().unwrap();
        let mut output = BufReader::new(server.stdout.take().unwrap());
        let mut sequence = 0;
        let mut send = |method: &str, params: Value, request: bool| -> Result<Value> {
            let mut message = json!({"jsonrpc":"2.0", "method":method, "params":params});
            if request {
                sequence += 1;
                message["id"] = json!(sequence);
            }
            let body = message.to_string();
            write!(input, "Content-Length: {}\r\n\r\n{body}", body.len())?;
            if !request {
                return Ok(Value::Null);
            }
            let mut header = String::new();
            let mut bounded = output.by_ref().take(8192);
            bounded.read_line(&mut header)?;
            bounded.read_line(&mut header)?;
            let size = header
                .strip_prefix("Content-Length: ")
                .and_then(|s| s.strip_suffix("\r\n\r\n"))
                .ok_or("bad LSP header")?
                .parse::<usize>()?;
            if size > 16 * 1024 * 1024 {
                return Err("oversized reply".into());
            }
            let mut bytes = vec![0; size];
            output.read_exact(&mut bytes)?;
            let mut reply: Value = serde_json::from_slice(&bytes)?;
            if reply["jsonrpc"] != "2.0" || reply["id"] != sequence || reply.get("error").is_some()
            {
                return Err(format!("unexpected reply to {method}").into());
            }
            Ok(reply.get_mut("result").ok_or("missing result")?.take())
        };
        let init = send(
            "initialize",
            json!({"processId":std::process::id(), "rootUri":file_uri(&root)?, "capabilities":{}}),
            true,
        )?;
        let caps = &init["capabilities"];
        if caps["positionEncoding"] != "utf-16"
            || caps["definitionProvider"] != true
            || caps["referencesProvider"] != true
        {
            return Err("missing navigation capabilities".into());
        }
        send("initialized", json!({}), false)?;
        send(
            "textDocument/didOpen",
            json!({"textDocument":{"uri":uri,"languageId":"mizar","version":1,"text":text}}),
            false,
        )?;
        let mut lookup = || -> Result<_> {
            let mut params = json!({"textDocument":{"uri":uri},"position":{"line":cursor.0,"character":cursor.1}});
            let definition = send("textDocument/definition", params.clone(), true)?;
            params["context"] = json!({"includeDeclaration":false});
            let uses = send("textDocument/references", params.clone(), true)?;
            params["context"]["includeDeclaration"] = json!(true);
            Ok([
                definition,
                uses,
                send("textDocument/references", params, true)?,
            ])
        };
        let mut replies = lookup()?;
        if replies.iter().all(Value::is_null) {
            std::thread::sleep(Duration::from_millis(350));
            replies = lookup()?;
        }
        let unchanged = replies == lookup()?;
        send(
            "textDocument/didClose",
            json!({"textDocument":{"uri":uri}}),
            false,
        )?;
        if !send("shutdown", Value::Null, true)?.is_null() {
            return Err("shutdown failed".into());
        }
        send("exit", Value::Null, false)?;
        Ok((replies, unchanged))
    })();
    if result.is_err() {
        let _ = server.kill();
    }
    let status = server.wait()?;
    let (replies, unchanged) = result?;
    if !status.success() || !unchanged || read()? != text {
        return Err(
            "server failed or navigation inputs or replies changed, results discarded".into(),
        );
    }
    print!("{}", report(&root, &uri, cursor, &replies)?);
    Ok(())
}

#[cfg(target_os = "linux")]
#[test]
fn roles_require_consistent_locations_at_the_selected_position() {
    let root = Path::new("/work");
    let file = "file:///work/a.miz";
    let site = |uri: &str, start, end| {
        json!({"uri":uri, "range":{
            "start":{"line":0,"character":start}, "end":{"line":0,"character":end}
        }})
    };
    let owner = "file:///work/b.miz";
    let definition = site(owner, 0, 40);
    let label = site(owner, 6, 10);
    let uses = json!([site(file, 16, 20), site(file, 6, 10)]);
    let all = json!([uses[0], label, uses[1]]);
    let show = |target, callers, column| {
        report(root, file, (0, column), &[target, callers, all.clone()]).unwrap()
    };
    let output = show(definition.clone(), uses.clone(), 6);
    assert!(output.ends_with(concat!(
        "file:///work/a.miz\n  use [0:6, 0:10)\n  use [0:16, 0:20)\n",
        "file:///work/b.miz\n  declaration [0:6, 0:10)\n",
    )));
    for ambiguous in [
        show(definition.clone(), Value::Null, 6),
        show(definition.clone(), json!([uses[0]]), 6),
        show(definition, uses.clone(), 10),
        show(site(file, 0, 40), uses, 6),
    ] {
        assert_eq!(ambiguous.matches("  unknown ").count(), 3);
    }
    let direct = report(
        root,
        owner,
        (0, 6),
        &[Value::Null, json!([]), json!([label])],
    )
    .unwrap();
    assert!(direct.ends_with("  declaration [0:6, 0:10)\n"));
    assert!(report(root, owner, (0, 6), &Default::default()).is_err());
}
