//! Maps only the pinned Q set fragment to the observation-only ATP adapter.
use super::Output;
pub(super) use mizar_atp::observation::ARGS;
use mizar_atp::{
    backend::BackendTermination,
    observation::{self, extract},
};
use serde_json::{Value, json};
use std::fmt::Write;

// Keep a direct occurrence map from every encoded symbol and equality
// back to its ordered operands, scoped binder and source formula.
fn render(
    e: &Value,
    path: &str,
    sites: &mut Vec<Value>,
    symbols: &mut Value,
    decls: &Value,
    buf: &mut Output,
) -> Result<(), String> {
    let kind = e[0].as_str().ok_or("unsupported formula")?;
    let index = || e[1].as_u64().ok_or("missing scoped identity");
    let full = |_| "resource-limited: FOF formula";
    match kind {
        "var" => write!(buf, "X{}", index()?).map_err(full)?,
        "true" => buf.write_str("$true").map_err(full)?,
        "app" => {
            let slot = index()?;
            let decl = &decls[slot.to_string()];
            if decl["owner"].is_null() {
                return Err("unresolved application".into());
            }
            let name = format!("s{slot}");
            symbols[&name] = json!({"slot":slot,"owner":decl["owner"],"module":decl["module"]});
            let args = e[2].as_array().ok_or("missing actuals")?;
            buf.write_str(&name).map_err(full)?;
            for (i, arg) in args.iter().enumerate() {
                buf.write_str(if i == 0 { "(" } else { "," })
                    .map_err(full)?;
                render(arg, &format!("{path}/2/{i}"), sites, symbols, decls, buf)?;
            }
            if !args.is_empty() {
                buf.write_str(")").map_err(full)?;
            }
            sites.push(
                json!({"site":path,"slot":slot,"origin":decl["name"],"actuals":args,
                "simultaneous":args.iter().enumerate().collect::<Vec<_>>()}),
            );
        }
        "all" | "exists" => {
            let id = index()?;
            let (q, op) = if kind == "all" {
                ("!", "=>")
            } else {
                ("?", "&")
            };
            write!(buf, "({q}[X{id}]:(is_set(X{id}) {op} ").map_err(full)?;
            render(&e[2], &format!("{path}/2"), sites, symbols, decls, buf)?;
            sites.push(json!({"site":path,"bound":id,"symbol":format!("X{id}"),"guard":"set"}));
            buf.write_str("))").map_err(full)?;
        }
        "not" => {
            buf.write_str("(~").map_err(full)?;
            render(&e[1], &format!("{path}/1"), sites, symbols, decls, buf)?;
            buf.write_str(")").map_err(full)?;
        }
        "and" | "or" | "eq" | "in" | "implies" | "iff" => {
            buf.write_str(if kind == "in" { "member(" } else { "(" })
                .map_err(full)?;
            render(&e[1], &format!("{path}/1"), sites, symbols, decls, buf)?;
            let op = match kind {
                "in" => ",",
                "eq" => " = ",
                "and" => " & ",
                "or" => " | ",
                "implies" => " => ",
                _ => " <=> ",
            };
            buf.write_str(op).map_err(full)?;
            render(&e[2], &format!("{path}/2"), sites, symbols, decls, buf)?;
            if kind == "eq" {
                sites.push(json!({"site":path,"root":"equality","actuals":[e[1],e[2]]}));
            }
            buf.write_str(")").map_err(full)?;
        }
        _ => return Err(format!("unsupported FOF shape {kind}")),
    }
    Ok(())
}

// Vampire 4.9 prints a conjunction as a flattened list in reverse order.
// Keep the source unchanged. At each conjunction boundary record which
// original occurrence each printed operand denotes, including set guards.
fn structure(s: &str, limit: u8, printed: bool, sites: &mut Vec<Value>) -> Option<String> {
    fn operands(s: &str, limit: u8, printed: bool, sites: &mut Vec<Value>) -> Option<Vec<String>> {
        let next = limit.checked_sub(1)?;
        let mut level = 0usize;
        let mut split = None;
        let mut end = 0;
        for (i, b) in s.bytes().enumerate() {
            if i < end {
                continue;
            }
            match b {
                b'(' => level += 1,
                b')' => level = level.checked_sub(1)?,
                _ if level == 0 => {
                    // Equality binds more tightly than a conjunction.
                    if let Some((p, op)) = ["<=>", "=>", "|", "&", "!=", "="]
                        .into_iter()
                        .enumerate()
                        .find(|(_, op)| s[i..].starts_with(op))
                    {
                        end = i + op.len();
                        if split.is_none_or(|(priority, _, _)| p < priority) {
                            split = Some((p, i, op));
                        }
                    }
                }
                _ => (),
            }
        }
        if level != 0 || s.is_empty() {
            return None;
        }
        let scalar = if let Some((_, i, op)) = split {
            if op == "&" {
                let mut xs = operands(&s[..i], next, printed, sites)?;
                xs.extend(operands(&s[i + 1..], next, printed, sites)?);
                return Some(xs);
            }
            let left = structure(&s[..i], next, printed, sites)?;
            let right = structure(&s[i + op.len()..], next, printed, sites)?;
            if op == "!=" {
                format!("~({left}={right})")
            } else {
                format!("({left}{op}{right})")
            }
        } else if let Some(body) = s.strip_prefix('(') {
            return operands(body.strip_suffix(')')?, next, printed, sites);
        } else if let Some(body) = s.strip_prefix('~') {
            format!("~{}", structure(body, next, printed, sites)?)
        } else if s.starts_with(['!', '?']) {
            let (prefix, body) = s.split_once(':')?;
            format!("{prefix}:{}", structure(body, next, printed, sites)?)
        } else {
            s.to_owned()
        };
        Some(vec![scalar])
    }
    let mut xs = operands(s, limit, printed, sites)?;
    if xs.len() == 1 {
        return xs.pop();
    }
    if printed {
        sites.push(json!({"printed":s,"source_ordinals":(0..xs.len()).rev().collect::<Vec<_>>()}));
        xs.reverse();
    }
    Some(format!("({})", xs.join("&")))
}

// Resolve the reported input variables against the ordered operands of
// the actual encoding. Alpha display changes never identify a free term.
fn correspondence(encoded: &str, reported: &str) -> Option<(Value, Vec<Value>)> {
    fn terms(text: &str) -> impl Iterator<Item = &str> {
        text.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .filter(|w| !w.is_empty())
    }
    let compact = |s: &str| {
        s.chars()
            .filter(|c| !c.is_ascii_whitespace())
            .collect::<String>()
    };
    if !encoded.is_ascii() || !reported.is_ascii() {
        return None;
    }
    let encoded = structure(&compact(encoded), 64, false, &mut vec![])?;
    let reported = compact(reported);
    let shape = |text: &str| {
        let mut out = String::new();
        let mut variable = false;
        for ch in text.chars() {
            if variable && ch.is_ascii_digit() {
                continue;
            }
            variable = ch == 'X';
            out.push(ch);
        }
        out
    };
    [false, true].into_iter().find_map(|reverse| {
        let mut sites = vec![];
        let reported = structure(&reported, 64, reverse, &mut sites)?;
        if shape(&encoded) != shape(&reported) {
            return None;
        }
        let mut mapping = json!({});
        let mut back = json!({});
        let mut ys = terms(&reported);
        for x in terms(&encoded) {
            let y = ys.next()?;
            if x.starts_with('X') && y.starts_with('X') {
                if (!mapping[y].is_null() && mapping[y] != x)
                    || (!back[x].is_null() && back[x] != y)
                {
                    return None;
                }
                mapping[y] = json!(x);
                back[x] = json!(y);
            } else if x != y {
                return None;
            }
        }
        ys.next().is_none().then_some((mapping, sites))
    })
}

fn extract_sites(proof: &str, input: &str, symbols: &Value) -> Option<Value> {
    let mut steps = json!({});
    for [id, formula, origin, parents] in observation::trace(proof)? {
        let mut step = json!({"origin":origin,"operands":parents.split(',').filter(|p|!p.is_empty()).collect::<Vec<_>>()});
        if parents.is_empty() && !origin.starts_with("introduced(") {
            let encoded = input
                .lines()
                .find_map(|l| l.strip_prefix(&format!("fof({origin},")))?
                .split_once(',')?
                .1
                .strip_suffix(").")?;
            if symbols[&origin].is_null() {
                return None;
            }
            step["source"] = symbols[&origin].clone();
            let (mapping, permutations) = correspondence(encoded, &formula)?;
            step["simultaneous"] = mapping;
            step["conjunctions"] = json!(permutations);
        }
        // Record ordered applications at
        // their offsets in this specific transformation, including Skolems.
        let mut sites = vec![];
        for (at, _) in formula.match_indices('(') {
            let root = formula[..at]
                .rsplit(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                .next()?;
            if root.is_empty() {
                continue;
            }
            let mut depth = 0;
            let mut begin = at + 1;
            let mut actuals = vec![];
            for (i, c) in formula[begin..].char_indices() {
                let end = at + 1 + i;
                match c {
                    '(' => depth += 1,
                    ')' | ',' if depth == 0 => {
                        actuals.push(formula[begin..end].trim());
                        begin = end + 1;
                        if c == ')' {
                            break;
                        }
                    }
                    ')' => depth -= 1,
                    _ => (),
                }
            }
            sites.push(json!({"at":at,"root":root,"actuals":actuals}));
        }
        step["applications"] = json!(sites);
        step["formula"] = json!(formula);
        steps[id] = step;
    }
    Some(steps)
}

#[test]
fn x1_printed_occurrences_keep_source_order() {
    let source = "![X7]:(g(X7) => (?[X8]:(g(X8) & ((p(X7,X8) & q(X7)) & (~(X7 = X8))))))";
    let printed = "! [X0] : (g(X0) => ? [X1] : (X0 != X1 & q(X0) & p(X0,X1) & g(X1)))";
    assert!(correspondence(source, source).unwrap().1.is_empty());
    let (mapping, sites) = correspondence(source, printed).unwrap();
    assert_eq!(mapping, json!({"X0":"X7","X1":"X8"}));
    assert_eq!(sites[0]["source_ordinals"], json!([3, 2, 1, 0]));
    for foreign in [
        printed.replace("p(X0,X1)", "p(X1,X0)"),
        printed.replace("!=", "="),
        printed.replace("q(X0) & ", ""),
        printed.replace("g(X1)", "g(X0)"),
    ] {
        assert!(correspondence(source, &foreign).is_none());
    }
}

#[test]
fn x1_extract_variable_join() {
    assert_eq!(
        correspondence("p(X8,X9,X8)", "p(X0,X1,X0)"),
        Some((json!({"X0":"X8","X1":"X9"}), vec![]))
    );
    assert!(correspondence("p(X8,X9)", "p(X0,X0)").is_none());
    for (source, foreign) in [
        ("p(X8)", "~p(X1)"),
        ("p(X1)&q(X2)", "p(X3)|q(X4)"),
        ("![X1]:p(X1)", "?[X2]:p(X2)"),
        ("p(X1,f(X2))", "p(f(X3),X4)"),
        ("(p&q)|r", "p&(q|r)"),
    ] {
        assert!(correspondence(source, foreign).is_none());
    }
    assert!(correspondence("~(X1=X2)", "(X0 != X1)").is_some());
}

// Map literal occurrences only in Vampire's own clausification steps.
// A variable is local to its step. This is not the Kernel's atom numbering.
fn clause_atoms(steps: &Value) -> Option<(Vec<Value>, Vec<bool>)> {
    let mut atoms = vec![];
    let mut positive = vec![];
    for (id, step) in steps.as_object()? {
        if step["origin"] != "cnf_transformation" {
            continue;
        }
        fn ungroup(s: &str) -> Option<&str> {
            s.trim().strip_prefix('(')?.strip_suffix(')').map(str::trim)
        }
        let mut clause = ungroup(step["formula"].as_str()?)?;
        if clause.starts_with('(') {
            let quantified = ungroup(clause)?.strip_prefix("! [")?;
            clause = ungroup(quantified.split_once("] :")?.1)?;
        }
        for (index, literal) in clause.split('|').map(str::trim).enumerate() {
            let (atom, sign) = if let Some(body) = literal.strip_prefix('~') {
                (body.to_owned(), false)
            } else {
                (literal.replace(" != ", " = "), !literal.contains(" != "))
            };
            if atom.is_empty() || atom.contains(['!', '~', '&', '?', '>', '<', ':']) {
                return None;
            }
            atoms.push(json!({"step":id,"literal":index,"atom":atom}));
            positive.push(sign);
        }
    }
    (!atoms.is_empty()).then_some((atoms, positive))
}

pub(super) fn attempt(
    binding: &Value,
    nodes_left: u64,
    candidate_left: usize,
    logs_left: usize,
    search: impl FnOnce(&str, usize) -> std::io::Result<observation::Capture>,
) -> Result<Value, String> {
    // Reserve a conservative factor for the FOF guards, indexed sites
    // and scoped maps before constructing the encoded problem.
    let source_nodes = binding["nodes"].as_u64().ok_or("missing source count")?;
    let limit = nodes_left.min(100_000);
    if source_nodes > limit / 16 {
        return Err("resource-limited: FOF reservation".into());
    }
    let decls = &binding["declarations"];
    let mut sites = vec![];
    let mut symbols =
        json!({"member":binding["membership"],"is_set":"core.set","goal":binding["owner"]});
    let mut premises = vec![];
    let slots = binding["premises"]
        .as_array()
        .ok_or("missing premise context")?;
    if slots.len() > 128 {
        return Err("resource-limited: premise budget".into());
    }
    let bytes = candidate_left.min(logs_left);
    let mut buf = Output {
        left: bytes,
        text: Some(String::new()),
    };
    for id in slots {
        let slot = id.as_u64().ok_or("missing premise slot")?;
        let declaration = &decls[slot.to_string()];
        let parameters = declaration["parameters"]
            .as_array()
            .ok_or("missing parameters")?;
        if declaration["assumption"] != json!(["true"])
            || parameters.iter().any(|g| *g != json!(["true"]))
            || declaration["cases"].as_array().map(Vec::len) != Some(1)
            || declaration["cases"][0][0] != json!(["true"])
            || !matches!(
                (declaration["kind"].as_str(), parameters.len()),
                (Some("Theorem"), 0) | (Some("Predicate"), 1..)
            )
        {
            return Err("unsupported citation shape".into());
        }
        if !parameters.is_empty() {
            symbols[format!("s{slot}")] =
                json!({"slot":slot,"owner":declaration["owner"],"module":declaration["module"]});
        }
        let path = format!("/declarations/{slot}/cases/0/1");
        render(
            &declaration["cases"][0][1],
            &path,
            &mut sites,
            &mut symbols,
            decls,
            &mut buf,
        )?;
        let body = std::mem::take(buf.text.as_mut().unwrap());
        symbols[format!("p{slot}")] = json!({"slot":slot,"owner":declaration["owner"],"module":declaration["module"],"site":path});
        premises.push((slot, parameters.len(), body));
    }
    if binding["goal"]["sign"] != "positive" {
        return Err("unsupported claim polarity".into());
    }
    render(
        &binding["goal"]["formula"],
        "/goal/formula",
        &mut sites,
        &mut symbols,
        decls,
        &mut buf,
    )?;
    let goal = std::mem::take(buf.text.as_mut().unwrap());
    buf.left = bytes;
    observation::problem(&premises, &goal, &mut buf)?;
    let input = buf.text.unwrap();
    let problem_hash = blake3::hash(input.as_bytes()).to_hex().to_string();
    let output = search(&input, logs_left).map_err(|e| format!("Vampire: {e}"))?;
    // Count lexical nodes before parsing. Include both encoded operands and
    // the untrusted trace, excluding whitespace and performance comments.
    let mut nodes = source_nodes * 16;
    for line in input
        .as_bytes()
        .split(|&b| b == b'\n')
        .chain(output.stdout.split(|&b| b == b'\n'))
    {
        if line.starts_with(b"%") {
            continue;
        }
        let mut word = false;
        for &b in line {
            let id = b.is_ascii_alphanumeric() || b == b'_' || b == b'$';
            if (id && !word) || b"=~&|!?<>".contains(&b) {
                nodes += 1;
            }
            word = id;
        }
    }
    let exhausted = nodes > limit;
    let (outcome, proof) = if output.limited || exhausted {
        ("resource-limited", None)
    } else {
        extract(
            BackendTermination::Exited,
            output.exit == Some(0),
            &output.stdout,
        )
    };
    // Associate the complete input set, regardless of advisory used-axiom
    // labels. Proof-child sites come from the source projection, never D's result.
    let candidate = proof.and_then(|span| {
        let transformations=extract_sites(std::str::from_utf8(&output.stdout[span.clone()]).ok()?,&input,&symbols)?;

        let (atoms, positive) = clause_atoms(&transformations)?;
        let digest=blake3::hash(&output.stdout[span.clone()]).to_hex().to_string();
        Some(json!({"transformations":transformations,"binding":binding,"applications":binding["applications"],"dependencies":binding["dependencies"],
            "formula_refs":symbols,"sites":sites,"input_blake3":problem_hash,
            "support":"conservative superset","witness":{"format":"TPTP FOF","stream":"backend.stdout",
            "start":span.start,"end":span.end,"blake3":digest,"trust":"untrusted"},
            "atom_map":atoms,"polarity":positive,"atom_source":"untrusted Vampire cnf_transformation literals",
            "exact_cnf_witness":"absent","exact_cnf_atom_map":"unsupported","exact_cnf_polarity":"unsupported",
            "stage2_blocker":"no independent exact-CNF witness consumer","admission_credit":false,
            "independent_evidence":"absent/unmeasured"}))
    });
    let outcome = if candidate.is_none() && outcome == "generated" {
        "extraction-incomplete"
    } else {
        outcome
    };
    let mut backend = json!({"input_blake3":problem_hash,
        "node_upper_bound":nodes,"trace_budget_exhausted":exhausted,"args":ARGS,"exit":output.exit,"truncated":output.limited,
        "termination":if output.limited{"resource-limited"}else if output.exit.is_some(){"exited"}else{"signal"}});
    backend["input"] = Value::String(input);
    backend["symbols"] = symbols;
    if output.pid != 0 {
        backend["pid"] = json!(output.pid);
        backend["start_utc_ns"] = json!(output.start_utc_ns);
        backend["end_utc_ns"] = json!(output.end_utc_ns);
        backend["sampled_peak"] = json!(
            output
                .sampled_peak
                .as_deref()
                .unwrap_or("unobserved: no VmHWM sample")
        );
    }
    // Count escaped UTF-8 and reserve hex expansion before creating octets.
    let mut left = Output {
        left: logs_left,
        text: None,
    };
    let mut hex = vec![];
    for (key, bytes) in [("stdout", output.stdout), ("stderr", output.stderr)] {
        match String::from_utf8(bytes) {
            Ok(text) => backend[key] = Value::String(text),
            Err(e) => {
                left.left = left
                    .left
                    .checked_sub(e.as_bytes().len() * 2)
                    .ok_or("resource-limited: backend hex")?;
                backend[key] = json!({"encoding":"hex","octets":""});
                hex.push((key, e.into_bytes()));
            }
        }
    }
    writeln!(left, "{backend}").map_err(|_| "resource-limited: backend logs")?;
    for (key, bytes) in hex {
        backend[key]["octets"] = Value::String(mizar_session::lower_hex(&bytes));
    }
    let mut parent = json!({"outcome":outcome});
    parent["candidate"] = candidate.unwrap_or_default();
    parent["backend"] = backend;
    Ok(parent)
}

pub(super) fn inject(parent: &Value, event: &str) -> Value {
    use mizar_atp::backend::BackendObservedResult::{Sat, Unknown, Unsat};
    let raw = parent["backend"]["stdout"].as_str().unwrap_or_default();
    let (status, format, payload) = match event {
        "no-payload" => (Unsat, "TPTP FOF", ""),
        "truncate" | "unsupported-format" => {
            let proof = raw
                .find("% SZS output start Proof")
                .and_then(|start| raw[start..].split_once("% SZS output end Proof"))
                .map(|(body, _)| body.trim_end());
            let Some(proof) = proof.filter(|p| p.ends_with('.')) else {
                return json!({"outcome":"unsupported","candidate":null,"reason":"missing delimited backend proof"});
            };
            if event == "truncate" {
                (Unsat, "TPTP FOF", &proof[..proof.len() - 1])
            } else {
                (Unsat, "unsupported", proof)
            }
        }
        "SAT" => (Sat, "TPTP FOF", ""),
        "unknown" => (Unknown, "TPTP FOF", ""),
        "consistency" => (Unsat, "TPTP FOF", ""),
        _ => return json!({"outcome":"unsupported","candidate":null}),
    };
    let outcome = observation::convert(status, format, payload, event == "consistency");
    json!({"event":event,"injected":true,"outcome":outcome,"candidate":null,"termination":"exited","format":format,
           "payload_octets":payload.len(),"status":format!("{status:?}")})
}

#[test]
fn x1_backend_defects_precede_extraction() {
    let proof = "% SZS output start Proof\nfof(f1,plain,p).";
    let parent =
        json!({"candidate":null,"backend":{"stdout":format!("{proof}\n% SZS output end Proof\n")}});
    for event in ["truncate", "unsupported-format"] {
        let trial = json!({"family":8,"mutation":event,"oracle":"J"});
        let record = super::plan::observe(&trial, "W1", &Value::Null, &parent, None, None);
        assert_eq!(record["outcome"], "backend injection");
        assert_eq!(record["pass"], true);
        assert_eq!(record["observed"]["event"], event);
        assert_eq!(
            record["observed"]["payload_octets"],
            proof.len() - usize::from(event == "truncate")
        );
        assert_eq!(record["observed"]["outcome"], "extraction-incomplete");
    }
}

#[test]
fn x1_clause_provenance() {
    let steps = json!({"f2":{"origin":"cnf_transformation","formula":"(( ! [X1] : (~p(X1) | X1 != a | q(X1)) ))"}});
    let (atoms, signs) = clause_atoms(&steps).unwrap();
    assert_eq!(atoms[1], json!({"step":"f2","literal":1,"atom":"X1 = a"}));
    assert_eq!(signs, [false, false, true]);
    assert!(clause_atoms(&json!({})).is_none());

    // The original proof streams are retained outside the repository.
    if let Some(root) = std::env::var_os("X1_RETAINED_EXPERIMENT") {
        let trials = super::plan::inventory();
        for run in ["W1", "W2", "C", "V"] {
            let load = |path: &str| -> Value {
                let path = std::path::Path::new(&root).join(path);
                serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
            };
            for index in [1, 3, 5, 7, 9, 11] {
                let trial = &trials[index];
                let spool = load(&format!("{run}/spool/{index}.json"));
                assert_eq!(spool["trial"], *trial);
                let snapshot = load(spool["authority"]["path"].as_str().unwrap());
                let binding = &snapshot["result"][trial["target"].as_str().unwrap()];
                let raw = load(&format!("{run}/backend/{index}.json"));
                let stdout = raw["stdout"].as_str().unwrap().as_bytes();
                let proposal = attempt(binding, 100_000, 16 << 20, 32 << 20, |input, _| {
                    assert_eq!(input, raw["input"]);
                    Ok(observation::Capture {
                        pid: raw["pid"].as_u64().unwrap_or_default() as u32,
                        start_utc_ns: raw["start_utc_ns"].as_u64().unwrap_or_default() as u128,
                        end_utc_ns: raw["end_utc_ns"].as_u64().unwrap_or_default() as u128,
                        sampled_peak: raw["sampled_peak"].as_str().map(str::to_owned),
                        stdout: stdout.to_vec(),
                        stderr: raw["stderr"].as_str().unwrap().as_bytes().to_vec(),
                        exit: raw["exit"].as_i64().map(|code| code.try_into().unwrap()),
                        limited: raw["truncated"].as_bool().unwrap(),
                    })
                })
                .unwrap();
                assert_eq!(proposal["backend"], raw);
                let obs = super::plan::observe(trial, run, binding, &proposal, None, None);
                assert_eq!(obs["complete"], true, "{run}/{index}");
                let c = &proposal["candidate"];
                assert_eq!(c["exact_cnf_witness"], "absent");
                assert_eq!(c["formula_refs"], raw["symbols"]);
                let offset = |field: &str| c["witness"][field].as_u64().unwrap() as usize;
                let proof = &stdout[offset("start")..offset("end")];
                assert_eq!(
                    c["witness"]["blake3"],
                    blake3::hash(proof).to_hex().to_string()
                );
                assert!(c["polarity"].as_array().unwrap().contains(&json!(false)));
                println!(
                    "{}",
                    json!({"run":run,"index":index,"observation":obs,"candidate":c})
                );
            }
        }
    }
}
