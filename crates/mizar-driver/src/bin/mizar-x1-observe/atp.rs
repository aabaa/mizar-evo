//! Maps only the pinned Q set fragment to the observation-only ATP adapter.
pub(super) use mizar_atp::observation::ARGS;
use mizar_atp::{
    backend::BackendTermination,
    observation::{self, extract},
};
use serde_json::{Value, json};
use std::path::Path;

// Keep a direct occurrence map from every encoded symbol and equality
// back to its ordered operands, scoped binder and source formula.
fn render(
    e: &Value,
    path: &str,
    sites: &mut Vec<Value>,
    symbols: &mut Value,
    decls: &Value,
) -> Result<String, String> {
    let kind = e[0].as_str().ok_or("unsupported formula")?;
    let index = || e[1].as_u64().ok_or("missing scoped identity");
    match kind {
        "var" => Ok(format!("X{}", index()?)),
        "true" => Ok("$true".into()),
        "app" => {
            let slot = index()?;
            let decl = &decls[slot.to_string()];
            if decl["owner"].is_null() {
                return Err("unresolved application".into());
            }
            let name = format!("s{slot}");
            symbols[&name] = json!({"slot":slot,"owner":decl["owner"],"module":decl["module"]});
            let args = e[2].as_array().ok_or("missing actuals")?;
            let mut terms = vec![];
            for (i, arg) in args.iter().enumerate() {
                terms.push(render(
                    arg,
                    &format!("{path}/2/{i}"),
                    sites,
                    symbols,
                    decls,
                )?);
            }
            sites.push(
                json!({"site":path,"slot":slot,"origin":decl["name"],"actuals":args,
                "simultaneous":args.iter().enumerate().collect::<Vec<_>>()}),
            );
            Ok(if terms.is_empty() {
                name
            } else {
                format!("{name}({})", terms.join(","))
            })
        }
        "all" | "exists" => {
            let id = index()?;
            let body = render(&e[2], &format!("{path}/2"), sites, symbols, decls)?;
            sites.push(json!({"site":path,"bound":id,"symbol":format!("X{id}"),"guard":"set"}));
            let (q, op) = if kind == "all" {
                ("!", "=>")
            } else {
                ("?", "&")
            };
            Ok(format!("({q}[X{id}]:(is_set(X{id}) {op} {body}))"))
        }
        "not" => Ok(format!(
            "(~{})",
            render(&e[1], &format!("{path}/1"), sites, symbols, decls)?
        )),
        "and" | "or" | "eq" | "in" | "implies" | "iff" => {
            let x = render(&e[1], &format!("{path}/1"), sites, symbols, decls)?;
            let y = render(&e[2], &format!("{path}/2"), sites, symbols, decls)?;
            let op = match kind {
                "in" => return Ok(format!("member({x},{y})")),
                "eq" => {
                    sites.push(json!({"site":path,"root":"equality","actuals":[e[1],e[2]]}));
                    "="
                }
                "and" => "&",
                "or" => "|",
                "implies" => "=>",
                _ => "<=>",
            };
            Ok(format!("({x} {op} {y})"))
        }
        _ => Err(format!("unsupported FOF shape {kind}")),
    }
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

pub(super) fn attempt(binding: &Value, vampire: &Path) -> Result<Value, String> {
    // Reserve a conservative factor for the FOF guards, indexed sites
    // and scoped maps before constructing the encoded problem.
    let source_nodes = binding["nodes"].as_u64().ok_or("missing source count")?;
    if source_nodes > 100_000 / 16 {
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
        let body = render(
            &declaration["cases"][0][1],
            &path,
            &mut sites,
            &mut symbols,
            decls,
        )?;
        symbols[format!("p{slot}")] = json!({"slot":slot,"owner":declaration["owner"],"module":declaration["module"],"site":path});
        premises.push((slot, parameters.len(), body));
    }
    if binding["goal"]["sign"] != "positive" {
        return Err("unsupported claim polarity".into());
    }
    let goal = render(
        &binding["goal"]["formula"],
        "/goal/formula",
        &mut sites,
        &mut symbols,
        decls,
    )?;
    let input = observation::problem(&premises, &goal)?;
    let problem_hash = blake3::hash(input.as_bytes()).to_hex().to_string();
    let output = observation::search(vampire, &input).map_err(|e| format!("Vampire: {e}"))?;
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
    let exhausted = nodes > 100_000;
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

        let digest=blake3::hash(&output.stdout[span.clone()]).to_hex().to_string();
        Some(json!({"transformations":transformations,"binding":binding,"applications":binding["applications"],"dependencies":binding["dependencies"],
            "formula_refs":symbols,"sites":sites,"input_blake3":problem_hash,
            "support":"conservative superset","witness":{"format":"TPTP FOF","stream":"backend.stdout",
            "start":span.start,"end":span.end,"blake3":digest,"trust":"untrusted"},
            "exact_cnf_witness":"absent","atom_map":"unsupported","polarity":"unsupported",
            "stage2_blocker":"no independent exact-CNF witness consumer","admission_credit":false,
            "independent_evidence":"absent/unmeasured"}))
    });
    let outcome = if candidate.is_none() && outcome == "generated" {
        "extraction-incomplete"
    } else {
        outcome
    };
    let stream = |bytes: &[u8]| match std::str::from_utf8(bytes) {
        Ok(text) => json!(text),
        Err(_) => json!({"encoding":"hex","octets":mizar_session::lower_hex(bytes)}),
    };
    Ok(
        json!({"outcome":outcome,"candidate":candidate,"backend":{"input":input,"input_blake3":problem_hash,
        "symbols":symbols,"node_upper_bound":nodes,"trace_budget_exhausted":exhausted,"args":ARGS,"exit":output.exit,"truncated":output.limited,
        "termination":if output.limited{"resource-limited"}else if output.exit.is_some(){"exited"}else{"signal"},
        "stdout":stream(&output.stdout),"stderr":stream(&output.stderr)}}),
    )
}

pub(super) fn inject(parent: &Value, event: &str) -> Value {
    use mizar_atp::backend::BackendObservedResult::{Sat, Unknown, Unsat};
    let raw = parent["backend"]["stdout"].as_str().unwrap_or_default();
    let witness = &parent["candidate"]["witness"];
    let span = witness["start"].as_u64().zip(witness["end"].as_u64());
    let proof = span.and_then(|(from, to)| raw.get(from as usize..to as usize));
    let (status, format, payload) = match event {
        "no-payload" => (Unsat, "TPTP FOF", ""),
        "truncate" | "unsupported-format" => {
            let Some(proof) = proof.filter(|p| p.ends_with('.')) else {
                return json!({"outcome":"unsupported","candidate":null,"reason":"missing proof attachment"});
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
    json!({"event":event,"outcome":outcome,"candidate":null,"termination":"exited","format":format,
           "payload_octets":payload.len(),"status":format!("{status:?}")})
}
