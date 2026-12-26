//! Untrusted observation only. See doc/design/x1_stage1_preparation.md and
//! doc/design/task_contracts/en/X1-STAGE1-PREP.md. No Kernel entry.
use crate::backend::{BackendObservedResult, BackendTermination, parse_vampire_stdout};
use std::{
    io::{self, Read, Write},
    ops::Range,
    path::Path,
    process::{Command, Stdio},
    sync::mpsc,
    thread,
    time::{SystemTime, UNIX_EPOCH},
};

pub const ARGS: &[&str] = &[
    "--mode",
    "vampire",
    "--input_syntax",
    "tptp",
    "--proof",
    "tptp",
    "--output_axiom_names",
    "on",
    "--random_seed",
    "0",
    "--time_limit",
    "5",
];

/// Closed set-variable fragment. A positive arity names a predicate
/// definition, and zero denotes a theorem with its quantifiers intact.
pub fn problem(
    premises: &[(u64, usize, String)],
    goal: &str,
    mut input: impl std::fmt::Write,
) -> Result<(), String> {
    if premises.len() > 128 {
        return Err("proof.atp.axiom_budget_exceeded".into());
    }
    let mut emit = || {
        for (slot, arity, body) in premises {
            write!(input, "fof(p{slot},axiom,")?;
            if *arity > 0 {
                for i in 0..*arity {
                    write!(input, "(![X{i}]:(is_set(X{i}) => ")?;
                }
                write!(input, "(s{slot}(X0")?;
                for i in 1..*arity {
                    write!(input, ",X{i}")?;
                }
                write!(input, ") <=> {body})")?;
                for _ in 0..*arity {
                    input.write_str("))")?;
                }
            } else {
                input.write_str(body)?;
            }
            input.write_str(").\n")?;
        }
        writeln!(input, "fof(goal,conjecture,{goal}).")
    };
    emit().map_err(|_| "resource-limited: backend problem".into())
}

pub struct Capture {
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub exit: Option<i32>,
    pub limited: bool,
    pub pid: u32,
    pub start_utc_ns: u128,
    pub end_utc_ns: u128,
    pub sampled_peak: Option<String>,
}

/// One child, sharing the worker's hard address-space limit. The enclosing
/// supervisor owns the process group deadline and cancellation.
pub fn search(vampire: &Path, input: &str, logs_left: usize) -> io::Result<Capture> {
    let pinned = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../.tools/provers/vampire-4.9/vampire")
        .canonicalize()?;
    if vampire.canonicalize()? != pinned {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "unexpected X1 backend",
        ));
    }
    let utc = || {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    };
    let start_utc_ns = utc();
    let mut child = Command::new(pinned)
        .args(ARGS)
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut stdin = child.stdin.take().unwrap();
    let stdout = child.stdout.take().unwrap();
    let stderr = child.stderr.take().unwrap();
    let mut capture = Capture {
        stdout: vec![],
        stderr: vec![],
        exit: None,
        limited: false,
        pid: child.id(),
        start_utc_ns,
        end_utc_ns: 0,
        sampled_peak: None,
    };
    let result = thread::scope(|threads| {
        let (tx, rx) = mpsc::sync_channel(2);
        let streams: [Box<dyn Read + Send>; 2] = [Box::new(stdout), Box::new(stderr)];
        for (i, mut stream) in streams.into_iter().enumerate() {
            let tx = tx.clone();
            threads.spawn(move || {
                loop {
                    let mut bytes = [0; 8192];
                    let read = stream.read(&mut bytes);
                    if matches!(read, Ok(0)) || tx.send((i, bytes, read)).is_err() {
                        break;
                    }
                }
            });
        }
        drop(tx);
        let writer = threads.spawn(move || stdin.write_all(input.as_bytes()));
        let mut remaining = logs_left.min(32 * 1024 * 1024);
        let mut error = None;
        for (i, bytes, read) in rx {
            let Ok(count) = read else {
                error = read.err();
                break;
            };
            if let Ok(status) = std::fs::read_to_string(format!("/proc/{}/status", child.id()))
                && let Some(peak) = status.lines().find(|s| s.starts_with("VmHWM:"))
            {
                capture.sampled_peak = Some(peak.to_owned());
            }
            let buf = if i == 0 {
                &mut capture.stdout
            } else {
                &mut capture.stderr
            };
            buf.extend_from_slice(&bytes[..count.min(remaining)]);
            if count > remaining {
                capture.limited = true;
                break;
            }
            remaining -= count;
        }
        if capture.limited || error.is_some() {
            let _ = child.kill();
        }
        let write = writer.join().unwrap();
        if let Some(e) = error {
            return Err(e);
        }
        if !capture.limited {
            write?
        }
        Ok(())
    });
    capture.exit = child.wait()?.code();
    capture.end_utc_ns = utc();
    result?;
    Ok(capture)
}

/// Untrusted source records, including the transformation's parent labels.
/// Reject disconnected output even if it contains an SZS success marker.
pub fn trace(payload: &str) -> Option<Vec<[String; 4]>> {
    use crate::backend::vampire_record_fields as fields;
    use std::collections::{BTreeMap, BTreeSet};
    let mut rows = BTreeMap::new();
    let mut root = None;
    let mut goal = None;
    let mut record = String::new();
    for line in payload
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.starts_with('%'))
    {
        record.push_str(line);
        if !line.ends_with('.') {
            continue;
        }
        let parts = fields(record.strip_prefix("fof(")?.strip_suffix(").")?).ok()?;
        let &[id, role, formula, source] = parts.as_slice() else {
            return None;
        };
        let formula = formula.trim();
        let source = source.trim();
        let (origin, parents) = if let Some(args) = source.strip_prefix("inference(") {
            let parts = fields(args.strip_suffix(')')?).ok()?;
            let &[rule, _, refs] = parts.as_slice() else {
                return None;
            };
            let refs = refs.trim().strip_prefix('[')?.strip_suffix(']')?;
            if refs.is_empty() {
                return None;
            }
            (rule, refs)
        } else if let Some(file) = source.strip_prefix("file(unknown,") {
            let label = file.strip_suffix(')')?;
            if role == "conjecture" && label == "goal" {
                if goal.replace(id.to_owned()).is_some() {
                    return None;
                }
            } else if role != "axiom" || label.strip_prefix('p')?.parse::<usize>().is_err() {
                return None;
            }
            (label, "")
        } else if source.starts_with("introduced(") {
            (source, "")
        } else {
            return None;
        };
        if matches!(formula, "($false)" | "$false") && !parents.is_empty() {
            root = Some(id.to_owned())
        }
        if rows
            .insert(
                id.to_owned(),
                [id, formula, origin, parents].map(str::to_owned),
            )
            .is_some()
        {
            return None;
        }
        record.clear();
    }
    if !record.is_empty() {
        return None;
    }
    let mut needed = vec![root?.to_owned()];
    let mut seen = BTreeSet::new();
    while let Some(id) = needed.pop() {
        if !seen.insert(id.clone()) {
            continue;
        }
        let refs = &rows.get(&id)?[3];
        if !refs.is_empty() {
            // In this pinned proof format fN premises must predate
            // their consumer even when records arrive in reverse order.
            let ordinal = |key: &str| key.strip_prefix('f')?.parse::<u64>().ok();
            for parent in refs.split(',').map(str::trim) {
                if ordinal(parent)? >= ordinal(&id)? {
                    return None;
                }
                needed.push(parent.to_owned());
            }
        }
    }
    if !seen.contains(&goal?) || seen.len() != rows.len() {
        return None;
    }
    Some(rows.into_values().collect())
}

/// Successful process termination is insufficient. Keep a complete proof
/// attachment as untrusted provenance, never as a checked derivation.
pub fn convert(
    status: BackendObservedResult,
    format: &str,
    payload: &str,
    consistency: bool,
) -> &'static str {
    match status {
        BackendObservedResult::Sat | BackendObservedResult::CounterSatisfiable => "SAT",
        BackendObservedResult::Unknown => "unknown",
        BackendObservedResult::Unsat if consistency => "consistency-only",
        BackendObservedResult::Unsat if format == "TPTP FOF" && trace(payload).is_some() => {
            "generated"
        }
        BackendObservedResult::Unsat => "extraction-incomplete",
        _ => "malformed",
    }
}

/// Only return an opaque byte range. Discard advisory premise lists in
/// their entirety. Timeout and resource reports precede exit classification.
pub fn extract(
    termination: BackendTermination,
    ok: bool,
    stdout: &[u8],
) -> (&'static str, Option<Range<usize>>) {
    match termination {
        BackendTermination::Cancelled => return ("cancelled", None),
        BackendTermination::Timeout => return ("timeout", None),
        BackendTermination::Exited => {}
        _ => return ("process-error", None),
    }
    let Ok(text) = std::str::from_utf8(stdout) else {
        return ("malformed", None);
    };
    let Ok((status, _)) = parse_vampire_stdout(text) else {
        return ("malformed", None);
    };
    match text.lines().find_map(|l| {
        l.trim()
            .strip_prefix("% SZS status ")?
            .split_whitespace()
            .next()
    }) {
        Some("Timeout") => return ("timeout", None),
        Some("ResourceOut") => return ("resource-limited", None),
        _ => {}
    }
    if !ok && status == BackendObservedResult::Unsat {
        return ("process-error", None);
    }
    let span = text
        .find("% SZS output start Proof")
        .zip(text.find("% SZS output end Proof"))
        .and_then(|(start, end)| Some(start..start + text.get(start..end)?.trim_end().len()));
    let payload = span.clone().map_or("", |range| &text[range]);
    let outcome = convert(status, "TPTP FOF", payload, false);
    (outcome, span.filter(|_| outcome == "generated"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use BackendTermination::{Cancelled, Exited, Timeout};
    #[test]
    fn x1_fof_attachment_is_required() {
        let proof = "% SZS status Theorem for x\n% SZS output start Proof for x\nfof(f1,conjecture,p,file(unknown,goal)).\nfof(f2,plain,$false,inference(test,[],[f1])).\n% SZS output end Proof for x\n";
        assert!(trace(&proof.replace("[f1]", "[f3]")).is_none());
        assert!(trace(&proof.replace("[f1]", "[f1,f2]")).is_none());
        let (status, range) = extract(Exited, true, proof.as_bytes());
        assert_eq!(status, "generated");
        let payload = &proof[range.unwrap()];
        for (format, data) in [
            ("TPTP FOF", &payload[..payload.len() - 1]),
            ("unsupported", payload),
        ] {
            assert_eq!(
                convert(BackendObservedResult::Unsat, format, data, false),
                "extraction-incomplete"
            );
        }
        assert_eq!(
            convert(BackendObservedResult::Unsat, "TPTP FOF", payload, true),
            "consistency-only"
        );
        assert_eq!(
            extract(Exited, false, proof.as_bytes()),
            ("process-error", None)
        );
    }
    #[test]
    fn x1_termination_and_incomplete_success() {
        for (termination, output, expected) in [
            (Timeout, "", "timeout"),
            (Cancelled, "", "cancelled"),
            (Exited, "% SZS status Theorem for ", "extraction-incomplete"),
            (Exited, "% SZS status Satisfiable for ", "SAT"),
            (Exited, "% SZS status Unknown for ", "unknown"),
            (Exited, "% SZS status Timeout for ", "timeout"),
            (
                Exited,
                "% SZS status Unknown\n% SZS status Theorem",
                "malformed",
            ),
            (Exited, "broken", "malformed"),
        ] {
            assert_eq!(
                extract(termination, true, output.as_bytes()),
                (expected, None)
            )
        }
    }
}
