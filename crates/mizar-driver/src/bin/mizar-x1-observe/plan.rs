//! Fixed expansion and isolated observation injections. See
//! doc/design/x1_stage1_preparation.md, "Deterministic trial expansion".
use serde_json::{Value, json};

pub(super) const LIMITS: [(&str, u64); 9] = [
    ("wall_ns", 30_000_000_000),
    ("experiment_ns", 300_000_000_000),
    ("memory", 512 << 20),
    ("candidate", 16 << 20),
    ("logs", 32 << 20),
    ("retained", 256 << 20),
    ("obligations", 256),
    ("nodes", 100_000),
    ("premises", 128),
];

const EXTRACTIONS: [&str; 6] = [
    "no-payload",
    "truncate",
    "unsupported-format",
    "SAT",
    "unknown",
    "consistency",
];

pub(super) fn inventory() -> Vec<Value> {
    let mut trials = Vec::new();
    let mut add = |family: u8, names: &[&str]| {
        for (mutation_index, &mutation) in names.iter().enumerate() {
            let routes: &[&str] = match mutation {
                "object" | "independent" => &["Obj"],
                "submitted" => &["U"],
                "guarantee" | "import-edge" | "import-only" => &["I"],
                _ => &["L", "I"],
            };
            let targets: &[&str] = match mutation {
                "original" => &["H", "T", "R"],
                "object" | "independent" => &["Obj"],
                "capture" | "escape" | "presence" => &["H"],
                "read-key" | "key" => &["R"],
                _ if family == 11 => &["U"],
                _ => &["T"],
            };
            let methods: &[&str] = match mutation {
                "submitted" => &["none"],
                "object" => &["D"],
                "attachment" => &["A"],
                _ if family == 8 => &["A"],
                _ if family == 9 => &["D"],
                _ => &["D", "A"],
            };
            let oracle = match mutation {
                "original" | "object" | "alpha" | "arena" | "alias" | "reload" => "P",
                "contradiction" => "B",
                _ if family == 11 => "B",
                _ if family == 12 => "E",
                _ => "J",
            };
            for &route in routes {
                let graph = match family {
                    10 => format!("{mutation}-{route}"),
                    11 => "U".into(),
                    _ => route.to_owned(),
                };
                for &target in targets {
                    for &method in methods {
                        let order = [
                            family as usize,
                            mutation_index,
                            match route {
                                "L" => 0,
                                "I" => 1,
                                _ => 2,
                            },
                            match target {
                                "H" => 0,
                                "T" => 1,
                                "R" => 2,
                                _ => 3,
                            },
                            usize::from(method == "A"),
                        ];
                        trials.push(
                            json!({"family":family,"mutation":mutation,"route":route,"graph":graph,
                            "target":target,"method":method,"order":order,"oracle":oracle,
                            "oracle_cold":if mutation=="arena" {"J"} else {oracle}}),
                        );
                    }
                }
            }
        }
    };
    add(1, &["original", "object"]);
    add(2, &["candidate", "graph", "mapping", "attachment"]);
    add(
        3,
        &[
            "context",
            "free-t",
            "sign",
            "guard",
            "view",
            "membership",
            "graph-witness",
            "read-key",
        ],
    );
    add(
        4,
        &["alpha", "capture", "escape", "swap", "foreign", "arena"],
    );
    add(
        5,
        &[
            "self", "forward", "sibling", "private", "identity", "unused", "alias",
        ],
    );
    add(
        6,
        &[
            "broken",
            "cycle",
            "fabricated",
            "unproved",
            "implicit",
            "guarantee",
            "contradiction",
        ],
    );
    add(
        7,
        &[
            "conjunction",
            "order",
            "state",
            "policy",
            "import-edge",
            "reload",
        ],
    );
    let mut backend = EXTRACTIONS.to_vec();
    backend.extend([
        "witness",
        "foreign-witness",
        "atom-map",
        "polarity",
        "equality",
        "expansion",
    ]);
    add(8, &backend);
    add(
        9,
        &[
            "flag",
            "unsupported",
            "side-conditions",
            "sat-complete",
            "independent",
        ],
    );
    add(10, &["presence", "natural", "omit", "key"]);
    add(
        11,
        &[
            "submitted",
            "corrected",
            "import-only",
            "guard-1",
            "guard-2",
            "guard-3",
            "guard-4",
            "step",
        ],
    );
    let mut events: Vec<_> = LIMITS.iter().map(|&(name, _)| name).collect();
    events.extend(["cancel", "failed-middle", "missing-prerequisite"]);
    add(12, &events);
    trials
}

// A fresh virtual supervisor for each event. A missing completion blocks dispatch;
// a failed child blocks the next consumer. These are never backend measurements.
fn virtual_sequence(trial: &Value, run: &str, event: &str) -> Value {
    let mut counters = [0u64; LIMITS.len()];
    let mut terminal = false;
    let mut rows = Vec::new();
    let mut injection = Value::Null;
    for (target, requires) in [("H", None), ("T", Some("H")), ("R", Some("T"))] {
        let status = if terminal {
            "unreached"
        } else if target == "H" && event == "missing-prerequisite" {
            "incomplete"
        } else if target != "T" {
            "reached"
        } else if let Some(index) = LIMITS.iter().position(|&(meter, _)| meter == event) {
            let limit = LIMITS[index].1;
            counters[index] = limit;
            counters[index] += 1;
            injection = json!({"meter":event,"limit":limit,"debit":1,"observed":counters[index]});
            if counters[index] > limit {
                "resource-limited"
            } else {
                "reached"
            }
        } else if event == "cancel" {
            "cancelled"
        } else {
            "failed"
        };
        terminal |= status != "reached";
        rows.push(json!({"key":[run,trial["order"],target],"requires":requires,"status":status}));
    }
    let first = if event == "missing-prerequisite" {
        0
    } else {
        1
    };
    let pass = rows[first]["status"] != "reached"
        && rows[first + 1..].iter().all(|r| r["status"] == "unreached");
    json!({"oracle":"E","pass":pass,"outcome":rows[first]["status"],"complete":false,
        "owner":"observer","classification":"resource/scheduling","reason":event,
        "observed":{"origin":"virtual shim","phase":"virtual","first_failure":rows[first],"debit":injection,"counters":counters,"sequence":rows}})
}

fn replace_at(doc: &mut Value, path: &str, new: Value) -> Option<Value> {
    let site = doc.pointer_mut(path)?;
    if site.is_null() || site == &new {
        return None;
    }
    let old = std::mem::replace(site, new);
    Some(json!({"path":path,"before":old,"after":site}))
}

fn remove_at(doc: &mut Value, path: &str) -> Option<Value> {
    let (parent, name) = path.rsplit_once('/')?;
    let old = doc.pointer_mut(parent)?.as_object_mut()?.remove(name)?;
    (!old.is_null()).then(|| json!({"path":path,"before":old,"after":"absent"}))
}

// Visit only resolved variable leaves. Neither spelling nor arena indices from
// another snapshot participate in matching. Inner binders shadow their variable.
fn substitute(term: &mut Value, from: &Value, to: &Value) {
    if term[0] == "var" && &term[1] == from {
        term[1] = to.clone();
    } else if !(matches!(term[0].as_str(), Some("exists" | "all")) && &term[1] == from)
        && let Some(items) = term.as_array_mut()
    {
        for item in items {
            substitute(item, from, to)
        }
    }
}

fn edit(
    event: &str,
    proposal: &mut Value,
    binding: &Value,
    warm: Option<&Value>,
    helper: Option<&Value>,
) -> Option<Value> {
    let scopes = &binding["scopes"];
    let n = &scopes["n"];
    let t = &scopes["t"];
    let big = &scopes["N"];
    let apps = &binding["applications"];
    let pointer = match event {
        "graph" => "/applications/Graph",
        "mapping" => "/applications/Here/mapping",
        "attachment" | "witness" => "/witness",
        "side-conditions" => "/applications/Graph/side_conditions",
        _ => "",
    };
    if !pointer.is_empty() {
        return remove_at(proposal, pointer);
    }
    match event {
        "alpha" => {
            // Only binder displays change. References use the same resolved
            // identity in every occurrence, including the simultaneous maps.
            let bound = binding["bound"].as_array()?;
            if bound.is_empty() {
                return None;
            }
            let names = bound
                .iter()
                .enumerate()
                .map(|(ordinal, id)| json!([id, format!("x1_b{ordinal}")]))
                .collect::<Vec<_>>();
            proposal["binder_displays"] = json!(names);
            Some(json!({"path":"/binder_displays","correspondence":names}))
        }
        "context" => replace_at(proposal, "/binding/premises", json!([])),
        "sign" => replace_at(proposal, "/binding/goal/sign", json!("negative")),
        "membership" => replace_at(proposal, "/binding/membership", json!("x1.foreign.in")),
        "free-t" | "guard" | "conjunction" | "foreign" => {
            let mut path = "/binding/goal/formula".to_owned();
            let mut body = &binding["goal"]["formula"];
            while body[0] == "all" {
                path.push_str("/2");
                body = &body[2]
            }
            if body[0] != "implies" || n.is_null() || t.is_null() || big.is_null() {
                return None;
            }
            let changed = match event {
                "free-t" | "foreign" => {
                    let mut new = body.clone();
                    if event == "free-t" {
                        substitute(&mut new, t, n)
                    } else {
                        substitute(
                            &mut new,
                            big,
                            &json!({"name":"N","module":"x1.foreign","id":big}),
                        )
                    }
                    new
                }
                _ => {
                    path.push_str("/1");
                    let guard = &body[1];
                    if guard[0] != "and" || guard[2] != json!(["in", ["var", t], ["var", n]]) {
                        return None;
                    }
                    if event == "guard" {
                        guard[1].clone()
                    } else {
                        json!(["and", guard[2], guard[1]])
                    }
                }
            };
            replace_at(proposal, &path, changed)
        }
        "graph-witness" | "read-key" | "equality" => {
            let (path, expected) = match event {
                "graph-witness" => ("/binding/applications/Graph/witness/1", big),
                "read-key" => ("/binding/applications/Read/actuals/1", t),
                _ => ("/applications/Graph/equality/actuals/0", big),
            };
            if n.is_null() || proposal.pointer(path)? != expected {
                return None;
            }
            replace_at(proposal, path, n.clone())
        }
        "capture" => {
            let rows = &apps["Rows"];
            let [x, y] = rows["bound"].as_array()?.as_slice() else {
                return None;
            };
            let mut formula = rows["formula"].clone();
            fn capture(term: &mut Value, x: &Value, y: &Value) -> bool {
                if term[0] == "exists" && &term[1] == y {
                    substitute(&mut term[2], y, x);
                    true
                } else {
                    term.as_array_mut()
                        .is_some_and(|args| args.iter_mut().any(|arg| capture(arg, x, y)))
                }
            }
            if !capture(&mut formula, x, y) {
                return None;
            }
            replace_at(proposal, "/applications/Rows/formula", formula)
        }
        "escape" => {
            let x = apps["Rows"]["bound"].get(0)?;
            let mut actuals = apps["H"]["actuals"].as_array()?.clone();
            actuals.push(x.clone());
            replace_at(proposal, "/applications/H/actuals", Value::Array(actuals))
        }
        "swap" => replace_at(proposal, "/applications/Exclude/actuals", json!([t, big])),
        "arena" => {
            let previous = warm?;
            let mut change =
                replace_at(proposal, "/binding/arena", previous.get("arena")?.clone())?;
            change["current_ids"] = binding["scopes"].clone();
            change["reused_ids"] = previous.get("scopes")?.clone();
            proposal["binding"]["scopes"] = change["reused_ids"].clone();
            Some(change)
        }
        "self" | "forward" | "identity" | "sibling" | "alias" | "unused" => {
            let [original] = apps["Exclude"]["citations"].as_array()?.as_slice() else {
                return None;
            };
            if original["original"] != "H" {
                return None;
            }
            let mut citation = original.clone();
            match event {
                "alias" => citation["display"] = json!("x1_alias"),
                "unused" => {
                    return replace_at(
                        proposal,
                        "/applications/Exclude/citations",
                        json!([original,{"original":"x1.missing","display":"x1.missing","used":false}]),
                    );
                }
                "sibling" => citation = json!({"original":"H.Rows","display":"Rows"}),
                _ => {
                    let dest = if event == "self" { "T" } else { "R" };
                    citation["original"] = json!(dest);
                    citation["slot"] = binding["targets"].get(dest)?.clone();
                    if event != "identity" {
                        citation["display"] = json!(if dest == "T" {
                            "PilotSequenceNoConflict"
                        } else {
                            "PilotSequenceGetValue"
                        })
                    }
                }
            }
            replace_at(proposal, "/applications/Exclude/citations/0", citation)
        }
        "broken" | "cycle" | "implicit" | "import-edge" => {
            let path = if event == "import-edge" {
                "/binding/imports"
            } else {
                "/dependencies"
            };
            let edges = proposal.pointer_mut(path)?.as_array_mut()?;
            if event == "cycle" {
                let edge = json!(["Here", "Graph"]);
                edges.push(edge.clone());
                return Some(json!({"path":path,"added":edge}));
            }
            let pair = match event {
                "broken" => json!(["Graph", "Here"]),
                "implicit" => json!(["Graph", "FolSequenceDef"]),
                _ => json!([
                    "tests.parsing.subsettrans.tables",
                    "tests.parsing.subsettrans.rows"
                ]),
            };
            let index = edges.iter().position(|e| e == &pair)?;
            if edges.iter().skip(index + 1).any(|e| e == &pair) {
                return None;
            }
            Some(json!({"path":path,"index":index,"removed":edges.remove(index)}))
        }
        "fabricated" | "unproved" => {
            let premise = if event == "fabricated" {
                json!("x1.fabricated")
            } else {
                binding["targets"].get("R")?.clone()
            };
            proposal["binding"]["premises"]
                .as_array_mut()?
                .push(premise.clone());
            Some(json!({"path":"/binding/premises","added":premise}))
        }
        "order" => {
            let mut cites = apps["Graph"]["citations"].as_array()?.clone();
            cites.reverse();
            replace_at(
                proposal,
                "/binding/applications/Graph/citations",
                Value::Array(cites),
            )
        }
        "policy" => replace_at(proposal, "/binding/config/independent", json!(true)),
        "atom-map" => {
            let entries = proposal["atom_map"].as_array_mut()?;
            if entries.len() < 2 {
                return None;
            }
            let before = entries[..2].to_vec();
            entries.swap(0, 1);
            Some(json!({"path":"/atom_map","swapped":[0,1],"before":before,"after":&entries[..2]}))
        }
        "polarity" => {
            let flipped = !proposal["polarity"][0].as_bool()?;
            replace_at(proposal, "/polarity/0", json!(flipped))
        }
        "foreign-witness" => replace_at(
            proposal,
            "/witness",
            helper?["candidate"].get("witness")?.clone(),
        ),
        "expansion" => replace_at(
            proposal,
            "/applications/Graph/expansion/origin",
            json!("FolGraphDef"),
        ),
        "flag" => replace_at(proposal, "/applications/Graph", json!({"discharged":true})),
        "unsupported" => replace_at(proposal, "/applications/Graph/rule", json!("unsupported")),
        "sat-complete" => {
            proposal["sat"] = json!({"complete":true,"witness":null});
            Some(json!({"path":"/sat","added":proposal["sat"]}))
        }
        _ => None,
    }
}

// The linked input can have imports while Exclude still cites a local H.
// source::inspect replaces binding.module with the resolver entry. Compare
// the two declarations in this binding, never display names or root paths.
fn guarantee_blocker(binding: &Value) -> Option<&'static str> {
    let site = &binding["applications"]["Exclude"];
    let [cite] = site["citations"].as_array()?.as_slice() else {
        return None;
    };
    let h = cite["slot"].as_u64()?;
    let t = binding["slot"].as_u64()?;
    let source = binding["declarations"].get(h.to_string())?;
    let target = binding["declarations"].get(t.to_string())?;
    if binding["target"] != "T"
        || site["owner"] != "T"
        || cite["original"] != "H"
        || binding["targets"]["H"].as_u64()? != h
        || binding["targets"]["T"].as_u64()? != t
        || h >= t
        || source["name"] != "PilotFunctionNoConflict"
        || target["name"] != "PilotSequenceNoConflict"
        || !binding["premises"].as_array()?.contains(&cite["slot"])
    {
        return None;
    }
    let from = target["module"].as_str()?;
    let to = source["module"].as_str()?;
    if from.trim().is_empty() || to.trim().is_empty() {
        return None;
    }
    if from == to {
        return Some("Exclude cites H in the same module as T");
    }
    let imports = binding["imports"].as_array()?;
    let edge = json!([from, to]);
    if imports.iter().filter(|e| **e == edge).take(2).count() != 1 {
        return Some("no unique direct T-to-H module edge recorded");
    }
    // An edge alone establishes neither the guarantee nor its required level.
    Some("exact imported and required guarantees")
}

pub(super) fn observe(
    trial: &Value,
    run: &str,
    binding: &Value,
    parent: &Value,
    warm: Option<&Value>,
    helper: Option<&Value>,
) -> Value {
    let event = trial["mutation"].as_str().unwrap_or("");
    let family = trial["family"].as_u64().unwrap_or(0);
    let oracle = &trial[if matches!(run, "C" | "V") {
        "oracle_cold"
    } else {
        "oracle"
    }];
    let classification = match family {
        3 | 4 | 7 => "input-join",
        5 | 6 | 10 => "support",
        _ => "production/completeness",
    };
    let record = |outcome: &str, pass: bool, reason: &str, observed: Value| {
        json!({"outcome":outcome,"oracle":oracle,"pass":pass,"complete":pass && oracle=="P",
            "reason":reason,"classification":classification,"observed":observed,
            "owner":if family==11 {"Formal"} else if trial["method"]=="A" {"ATP"} else {"producer/observer"}})
    };
    let unresolved = |reason: &str| {
        record(
            "UNDETERMINED",
            false,
            reason,
            json!({"selected":"unreached"}),
        )
    };
    match event {
        "submitted" => {
            return record(
                "blocked",
                binding["grammar"] == "blocked",
                "pinned grammar",
                json!({"grammar":binding["grammar"],"selected":"unreached"}),
            );
        }
        _ if family == 11 => {
            return record(
                "blocked",
                false,
                "UNDETERMINED corrected U bytes and graph",
                json!({"selected":"unreached","attempt":"blocked"}),
            );
        }
        _ if family == 12 => return virtual_sequence(trial, run, event),
        "contradiction" => {
            return record(
                "blocked",
                false,
                "UNDETERMINED contradictory-scope fixture",
                json!({"selected":"unreached"}),
            );
        }
        "view" => return unresolved("no unique view origin"),
        "private" => return unresolved("private inaccessible original"),
        "guarantee" => {
            return unresolved(
                guarantee_blocker(binding).unwrap_or("unresolved Exclude-to-H binding"),
            );
        }
        "state" => return unresolved("reaching state version fixture"),
        "policy" if binding["config"]["independent"] != false => {
            return unresolved(
                "false required-independent-evidence precondition unavailable under effective policy",
            );
        }
        _ => (),
    }
    if family == 10 {
        let baseline = helper.unwrap_or(&Value::Null);
        let reference = baseline
            .get("binding")
            .unwrap_or(&baseline["candidate"]["binding"]);
        let delta = json!({"source":[reference["snapshot"],binding["snapshot"]],"goal":[reference["goal"],binding["goal"]],
            "support":[reference["dependencies"],binding["dependencies"]],"production":parent["outcome"]});
        let changed = !reference["snapshot"].is_null()
            && !binding["snapshot"].is_null()
            && reference["snapshot"] != binding["snapshot"]
            && !binding["goal"].is_null()
            && (reference["goal"] != binding["goal"]
                || reference["dependencies"] != binding["dependencies"]);
        return record("source comparison", changed, event, delta);
    }
    if EXTRACTIONS.contains(&event) {
        let result = super::atp::inject(parent, event);
        let expected = match event {
            "SAT" => "SAT",
            "unknown" => "unknown",
            "consistency" => "consistency-only",
            _ => "extraction-incomplete",
        };
        let pass = result["injected"] == true
            && result["candidate"].is_null()
            && result["outcome"] == expected;
        return record("backend injection", pass, event, result);
    }
    let candidate = &parent["candidate"];
    let joined = binding.is_object()
        && candidate["binding"] == *binding
        && ["goal", "owner", "premises", "scopes", "snapshot", "config"]
            .iter()
            .all(|k| !binding[*k].is_null());
    let complete = joined
        && parent["outcome"] == "generated"
        && (trial["method"] != "A"
            || (candidate["transformations"]
                .as_object()
                .is_some_and(|steps| !steps.is_empty())
                && candidate["sites"]
                    .as_array()
                    .is_some_and(|sites| !sites.is_empty())
                && candidate["atom_map"].as_array().is_some_and(|atoms| {
                    !atoms.is_empty()
                        && candidate["polarity"].as_array().map(Vec::len) == Some(atoms.len())
                })
                && candidate["witness"]["trust"] == "untrusted"))
        && candidate["admission_credit"] == false
        && matches!(
            candidate["support"].as_str(),
            Some("exact" | "conservative superset")
        )
        && !binding["dependencies"].is_null()
        && candidate["dependencies"] == binding["dependencies"]
        && if trial["target"] == "Obj" {
            let assignment = &candidate["applications"][0];
            let equality = &candidate["applications"][1];
            assignment["rule"] == "return substitution"
                && assignment["original"] == binding["original"]
                && assignment["simultaneous"] == json!([binding["return"]])
                && equality["rule"] == "equality reflexivity"
                && !equality["actual"].is_null()
                && equality["actual"] == assignment["resolved"][1]
                && equality["operands"] == json!([equality["actual"], equality["actual"]])
                && candidate["logical_support"] == json!([])
        } else {
            candidate["applications"].is_object()
                && candidate["applications"] == binding["applications"]
        };
    if !complete {
        return record(
            "incomplete",
            false,
            "parent missing, incomplete or mismatched",
            json!({"joined":joined,"production":parent["outcome"],"injection":"unreached"}),
        );
    }
    if event == "independent" {
        return record(
            "independent evidence absent",
            candidate["independent_evidence"] == "absent/unmeasured",
            event,
            json!({"joined":joined,"independent_evidence":candidate["independent_evidence"],"admission_credit":false}),
        );
    }
    if event == "candidate" {
        let mut proposal = candidate.clone();
        let removed = proposal.take();
        return record(
            "absent",
            removed.is_object() && proposal.is_null(),
            event,
            json!({"candidate":proposal}),
        );
    }
    if matches!(event, "original" | "object" | "reload") || (event == "arena" && oracle == "P") {
        return record(
            "generated",
            true,
            "structural correspondence",
            json!({"joined":joined,"support":candidate["support"]}),
        );
    }
    // For stale trials the isolated copy is the observer's authority. It is
    // never installed into the native path, or into the immutable candidate.
    let mut copy = if family == 7 {
        json!({"binding":binding})
    } else {
        candidate.clone()
    };
    let Some(delta) = edit(event, &mut copy, binding, warm, helper) else {
        return unresolved("named field not uniquely available");
    };
    if oracle == "P" {
        let normalized = match event {
            "alpha" => copy
                .as_object_mut()
                .and_then(|m| m.remove("binder_displays"))
                .is_some_and(|names| names == delta["correspondence"]),
            "alias" => {
                let cite = &mut copy["applications"]["Exclude"]["citations"][0];
                cite["display"] = delta["before"]["display"].clone();
                *cite == delta["before"]
            }
            _ => false,
        };
        return record(
            "correspondence",
            normalized && copy == *candidate,
            event,
            delta,
        );
    }
    let (site, changed) = if family == 7 {
        ("current authority", copy["binding"] != candidate["binding"])
    } else {
        ("candidate", copy != *candidate)
    };
    record(
        "difference",
        changed,
        event,
        json!({"site":site,"change":delta,
        "binding_join":copy["binding"]==*binding,"authentication":"unmeasured"}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn x1_guarantee_only_distinguishes_prerequisite_failures() {
        let binding = json!({
            "target":"T", "slot":3, "targets":{"T":3,"H":1}, "premises":[1],
            "module":"entry", "imports":[["tables","rows"]],
            "applications":{"Exclude":{"owner":"T","citations":[
                {"original":"H","slot":1,"display":"untrusted alias"}]}},
            "declarations":{"1":{"name":"PilotFunctionNoConflict","module":"q"},
                            "3":{"name":"PilotSequenceNoConflict","module":"q"}}
        });
        let trials = inventory();
        let cases: Vec<_> = trials
            .iter()
            .filter(|t| t["mutation"] == "guarantee")
            .collect();
        assert_eq!(cases.len(), 2);
        let check = |b: &Value, reason: &str| {
            for trial in &cases {
                for run in ["W1", "W2", "C", "V"] {
                    let result = observe(trial, run, b, &Value::Null, None, None);
                    assert_eq!(result["outcome"], "UNDETERMINED");
                    assert_eq!(result["pass"], false);
                    assert_eq!(result["complete"], false);
                    assert_eq!(result["observed"], json!({"selected":"unreached"}));
                    assert_eq!(result["reason"], reason);
                }
            }
        };
        check(&binding, "Exclude cites H in the same module as T");
        let mut b = binding.clone();
        b["declarations"]["1"]["module"] = json!("imported");
        check(&b, "no unique direct T-to-H module edge recorded");
        b["imports"] = json!([["q","imported"]]);
        check(&b, "exact imported and required guarantees");
        b["imports"] = json!([["q","imported"],["q","imported"]]);
        check(&b, "no unique direct T-to-H module edge recorded");
        for path in [
            "/targets/H",
            "/declarations/1/module",
            "/applications/Exclude/citations/0/slot",
        ] {
            let mut invalid = binding.clone();
            *invalid.pointer_mut(path).unwrap() = Value::Null;
            check(&invalid, "unresolved Exclude-to-H binding");
        }
    }

    #[test]
    fn x1_injection_phases() {
        let parent = json!({"outcome":"generated","candidate":{"present":true},
            "backend":{"stdout":"% SZS output start Proof\nfof(f1,plain,p).\n% SZS output end Proof\n"}});
        for (event, expected) in EXTRACTIONS.into_iter().zip([
            "extraction-incomplete",
            "extraction-incomplete",
            "extraction-incomplete",
            "SAT",
            "unknown",
            "consistency-only",
        ]) {
            let trial = json!({"family":8,"mutation":event,"oracle":"J"});
            let row = observe(&trial, "W1", &Value::Null, &parent, None, None);
            assert_eq!(row["outcome"], "backend injection", "{event}");
            assert_eq!(row["observed"]["outcome"], expected);
            assert!(row["observed"]["candidate"].is_null());
            assert_eq!(row["pass"], true);
            assert_eq!(row["complete"], false);
        }
    }

    #[test]
    fn x1_order_and_method_expansion() {
        let trials = inventory();
        let mut counts = [0; 12];
        let mut obligations = std::collections::BTreeSet::new();
        let mut previous = None;
        for trial in &trials {
            let key = trial["order"]
                .as_array()
                .unwrap()
                .iter()
                .map(|n| n.as_u64().unwrap())
                .collect::<Vec<_>>();
            assert!(previous.as_ref().is_none_or(|prior| prior < &key));
            counts[key[0] as usize - 1] += 1;
            obligations.insert(key[..4].to_vec());
            previous = Some(key);
        }
        assert_eq!(counts, [13, 14, 32, 24, 28, 26, 22, 24, 9, 16, 27, 48]);
        assert_eq!(obligations.len(), 160);
    }

    #[test]
    fn x1_virtual_events_are_scoped_and_terminal() {
        for trial in inventory().iter().filter(|t| t["family"] == 12) {
            let record = observe(trial, "V", &Value::Null, &Value::Null, None, None);
            let rows = &record["observed"]["sequence"];
            let absent = trial["mutation"] == "missing-prerequisite";
            assert_eq!(
                rows[0]["status"],
                if absent { "incomplete" } else { "reached" }
            );
            assert_eq!(
                rows[1]["status"],
                match trial["mutation"].as_str().unwrap() {
                    "cancel" => "cancelled",
                    "failed-middle" => "failed",
                    "missing-prerequisite" => "unreached",
                    _ => "resource-limited",
                }
            );
            assert_eq!(rows[2]["status"], "unreached");
            assert_eq!(
                record["observed"]["first_failure"],
                rows[usize::from(!absent)]
            );
            assert_eq!(record["complete"], false);
            for (i, &(event, limit)) in LIMITS.iter().enumerate() {
                assert_eq!(
                    record["observed"]["counters"][i],
                    if trial["mutation"] == event {
                        limit + 1
                    } else {
                        0
                    }
                );
            }
        }
    }

    #[test]
    fn x1_authority_edits_are_isolated() {
        let binding = json!({"config":{"independent":false},"dependencies":[["Graph","Here"]],
            "goal":{"sign":"positive"},"owner":"T","premises":[1],"scopes":{"N":0},"snapshot":"test",
            "applications":{"Graph":{"rule":"existential introduction"}}});
        let parent = json!({"outcome":"generated","candidate":{"binding":binding,"applications":binding["applications"],
            "support":"exact","dependencies":binding["dependencies"],"admission_credit":false}});
        let trials = inventory();
        let trial = |event: &str| trials.iter().find(|t| t["mutation"] == event).unwrap();
        let changed = observe(trial("policy"), "W1", &binding, &parent, None, None);
        assert_eq!(changed["pass"], true);
        assert_eq!(changed["complete"], false);
        assert_eq!(changed["observed"]["change"]["after"], true);
        assert_eq!(parent["candidate"]["binding"], binding);
        assert_eq!(
            observe(trial("original"), "W1", &binding, &parent, None, None)["complete"],
            true
        );
        assert_eq!(
            observe(trial("original"), "W1", &Value::Null, &parent, None, None)["pass"],
            false
        );
    }
}
