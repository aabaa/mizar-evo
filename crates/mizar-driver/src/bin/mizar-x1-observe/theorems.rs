//! Internal X1 Stage 1 projection of the pinned Q proof blocks.
use mizar_core::source_sequent::{DefinitionExpr as E, DefinitionSequence};
use mizar_resolve::resolved_ast::{TgDeclarationIdentity, builtin_tg_interface};
use mizar_vc::observation::theorems::{applications, closure, name};
use serde_json::{Value, json};

fn expr(x: &E) -> Value {
    match x {
        E::True => json!(["true"]),
        E::EmptySet => json!(["empty"]),
        E::It => json!(["it"]),
        E::Var(v) => json!(["var", v]),
        E::Enumeration(xs) => json!(["enum", xs.iter().map(expr).collect::<Vec<_>>()]),
        E::App(i, xs) => json!(["app", i, xs.iter().map(expr).collect::<Vec<_>>()]),
        E::All(i, x) => json!(["all", i, expr(x)]),
        E::Exists(i, x) => json!(["exists", i, expr(x)]),
        E::Not(x) => json!(["not", expr(x)]),
        E::Eq(x, y) => json!(["eq", expr(x), expr(y)]),
        E::Member(x, y) => json!(["in", expr(x), expr(y)]),
        E::And(x, y) => json!(["and", expr(x), expr(y)]),
        E::Or(x, y) => json!(["or", expr(x), expr(y)]),
        E::Implies(x, y) => json!(["implies", expr(x), expr(y)]),
        E::Iff(x, y) => json!(["iff", expr(x), expr(y)]),
        _ => unreachable!("closure refused unsupported expressions"),
    }
}
fn bound(f: &Value) -> Vec<u64> {
    let mut ids = Vec::new();
    if let Some(parts) = f.as_array() {
        if matches!(f[0].as_str(), Some("all" | "exists")) {
            ids.push(f[1].as_u64().unwrap());
        }
        ids.extend(parts.iter().flat_map(bound));
    }
    ids
}
// Display labels selected by the pinned recipe. Identity is the checked
// original declaration at the citation, never this presentation table.
fn display(s: &str) -> &str {
    match s {
        "fol_graph" => "FolGraphDef",
        "fol_value" => "FolValueDef",
        "fol_sequence" => "FolSequenceDef",
        "pilot_has" => "PilotHasDef",
        "pilot_function_at" => "PilotFunctionAtDef",
        "pilot_no_conflict" => "PilotNoConflictDef",
        _ => s,
    }
}
fn key(s: &str) -> &str {
    match s {
        "PilotFunctionNoConflict" => "H",
        "PilotSequenceNoConflict" => "T",
        "PilotSequenceGetValue" => "R",
        _ => s,
    }
}

pub(super) fn export(seq: &DefinitionSequence<'_>, target: &str) -> Result<Value, String> {
    let mut targets = json!({});
    for i in 0..seq.items().len() {
        let label = key(name(seq, i)?);
        if matches!(label, "H" | "T" | "R") {
            if !targets[label].is_null() {
                return Err("ambiguous target".into());
            }
            targets[label] = json!(i);
        }
    }
    let slot = targets[target].as_u64().ok_or("missing target")? as usize;
    let (closure, nodes) = closure(seq, slot)?;
    // Account for the input, proposed binding, emitted applications and
    // corresponding ordered operands before allocating the observation.
    let reserved = nodes * 4;
    if reserved > 100_000 {
        return Err("resource-limited: candidate node reservation".into());
    }
    let mut declarations = json!({});
    let mut apps = json!({});
    let mut dependencies = Vec::new();
    let mut premises = Vec::new();
    let mut order = Vec::new();
    for (&i, refs) in &closure {
        let row = &seq.items()[i];
        let label = display(name(seq, i)?);
        let owner = key(label);
        let cases: Vec<_> = row.cases.iter().map(|(g, v)| [expr(g), expr(v)]).collect();
        let call = |s: usize| name(seq, s).map(display).map(key);
        for &s in refs {
            dependencies.push([owner, call(s)?]);
        }
        declarations[i.to_string()] = json!({"name":label,"owner":row.symbol.local().as_str(),"module":row.symbol.module().path().as_str(),
        "kind":format!("{:?}",row.kind),"parameters":row.parameters.iter().map(expr).collect::<Vec<_>>(),
        "assumption":expr(&row.assumption),"cases":cases,"result_guard":expr(&row.result_guard),"equals":row.equals,
        "citations":row.citations,"uses":refs});
        if !matches!(owner, "H" | "T" | "R") {
            if let Some(steps) = seq.proof(i) {
                declarations[i.to_string()]["proof"] = json!(format!("{steps:?}"));
            }
            continue;
        }
        for site in applications(seq, i)? {
            order.push(site.label);
            let mut citations = Vec::new();
            for &f in &site.facts {
                dependencies.push([site.label, f]);
                citations.push(json!({"original":f,"display":f}));
            }
            for &s in site.citations {
                if i == slot {
                    premises.push(s);
                }
                let original = call(s)?;
                dependencies.push([site.label, original]);
                citations
                    .push(json!({"original":original,"display":display(name(seq,s)?),"slot":s}));
            }
            let formula = expr(site.formula);
            apps[site.label] = json!({"owner":owner,"parent":site.parent,"formula":formula,"bound":bound(&formula),
            "citations":citations,"witness":site.witness,"facts":site.facts});
        }
    }
    let mut scopes = json!({});
    let vars: &[&str] = match target {
        "H" => &["N", "t"],
        "T" => &["N", "n", "t"],
        _ => &["N", "n", "t", "a"],
    };
    for (i, v) in vars.iter().enumerate() {
        scopes[*v] = apps[target]["bound"][i].clone();
    }
    let mut binders = Vec::new();
    for &id in &order {
        binders.extend(bound(&apps[id]["formula"]));
        application(&mut apps, &declarations, id)?;
    }
    let (_, digest) = builtin_tg_interface().ok_or("missing foundation")?;
    let member = TgDeclarationIdentity::from_builtin("2026", digest, "core", "in")
        .ok_or("missing membership")?;
    let item = &seq.items()[slot];
    Ok(
        json!({"target":target,"targets":targets,"owner":item.symbol.local().as_str(),"module":item.symbol.module().path().as_str(),"slot":slot,
 "goal":{"sign":"positive","formula":apps[target]["formula"]},"scopes":scopes,"bound":binders,"order":order,
 "membership":format!("{member:?}"),"premises":premises,"applications":apps,"dependencies":dependencies,
 "declarations":declarations,"prefix":{"start":0,"end_exclusive":slot},"nodes":nodes,"reserved_nodes":reserved}),
    )
}

fn application(apps: &mut Value, decls: &Value, id: &str) -> Result<(), String> {
    let a = &apps[id];
    let outer = &apps[a["owner"].as_str().ok_or("owner")?]["bound"];
    let n = &outer[0];
    let t = &outer[2];
    let mut mapping = Vec::new();
    let mut actuals = Vec::new();
    let mut extra = json!({});
    let rule = match id {
        "Input" | "Single" | "Clash" | "Row" => "assume",
        "Here" | "Exclude" | "Safe" | "Read" | "Slots" | "Lookup" => {
            let cited = &a["citations"][0];
            let original = if let Some(slot) = cited["slot"].as_u64() {
                &decls[slot.to_string()]["cases"][0][1]
            } else {
                &apps[cited["original"].as_str().ok_or("claim")?]["formula"]
            };
            let formals = bound(original);
            let terms = match id {
                "Exclude" => vec![n, t],
                "Read" => vec![n, t, &outer[3]],
                "Slots" | "Lookup" => (0..3).map(|i| &a["bound"][i]).collect(),
                _ => vec![n, &outer[1], t],
            };
            if formals.len() < terms.len() {
                return Err("missing original binders".into());
            }
            for (v, term) in formals.iter().zip(terms) {
                actuals.push(term.clone());
                mapping.push(json!([v, term]));
            }
            "universal instance"
        }
        "Graph" | "Compare" | "Stored" => {
            let witness = &a["witness"];
            if witness.is_null() {
                return Err("missing witness".into());
            }
            actuals.push(witness[1].clone());
            mapping.push(witness.clone());
            let site = if id == "Graph" { vec![0, 0] } else { vec![0] };
            extra["equality"] = json!({"rule":"reflexivity","actuals":[witness[1]],"site":site});

            "existential introduction"
        }
        "Rows" => {
            let slot = a["citations"][1]["slot"]
                .as_u64()
                .ok_or("missing conflict definition")?;
            let witnesses = bound(&decls[slot.to_string()]["cases"][0][1]);
            for (v, x) in witnesses
                .iter()
                .zip(a["bound"].as_array().ok_or("missing rows")?)
            {
                actuals.push(x.clone());
                mapping.push(json!([v, x]));
            }
            if actuals.len() != 2 {
                return Err("unsupported conflict shape".into());
            }
            extra["enumerations"] = json!([[outer[1], actuals[0]], [outer[1], actuals[1]]]);
            "double negation and enumeration introduction"
        }
        "Impossible" => {
            for i in 0..2 {
                let x = &apps["Rows"]["bound"][i];
                actuals.push(x.clone());
                mapping.push(json!([apps["Compare"]["bound"][i + 1], x]));
            }
            "local existential elimination and contradiction"
        }
        "H" => {
            extra["equality"] =
                json!({"rule":"reflexivity","actuals":[outer[1]],"site":["Impossible",1,0]});
            "contradiction by reflexivity"
        }
        "T" | "R" => {
            let from = if id == "T" { "Graph" } else { "Stored" };
            extra["elimination"] =
                json!({"origin":from,"substitution":apps[from]["witness"],"local":true});
            "existential elimination and equality substitution"
        }
        _ => return Err("unsupported site".into()),
    };
    // Record the exact signed formula occurrence and simultaneous formal
    // mapping for each cited definition in these three proof blocks.
    let mut expansions = Vec::new();
    for citation in a["citations"].as_array().ok_or("missing citations")? {
        let Some(slot) = citation["slot"].as_u64() else {
            continue;
        };
        let declaration = &decls[slot.to_string()];
        if declaration["kind"] != "Predicate" {
            continue;
        }
        let source = match id {
            "Compare" => "Single",
            "Rows" if citation["original"] == "PilotNoConflictDef" => "Clash",
            "Graph" => "Input",
            _ => id,
        };
        let mut pending = vec![(&apps[source]["formula"], String::new())];
        while let Some((e, path)) = pending.pop() {
            if e[0] == "app" && e[1] == slot {
                let operands = e[2].as_array().ok_or("missing predicate operands")?;
                let mut expansion = json!({"origin":citation["original"],"slot":slot,"site":[source,path],
                "actuals":operands,"mapping":operands.iter().enumerate().collect::<Vec<_>>()});
                if id == "Compare" {
                    let formals = bound(&declaration["cases"][0][1]);
                    expansion["instantiate"] = json!(
                        formals
                            .iter()
                            .zip(&a["bound"].as_array().ok_or("missing nested binders")?[1..])
                            .collect::<Vec<_>>()
                    );
                }
                expansions.push(expansion);
            }
            if let Some(xs) = e.as_array() {
                for (i, x) in xs.iter().enumerate().rev().filter(|(_, x)| x.is_array()) {
                    pending.push((x, format!("{path}/{i}")));
                }
            }
        }
    }
    if id == "Graph" && expansions.len() == 1 {
        extra["expansion"] = expansions.remove(0);
    } else {
        extra["expansions"] = json!(expansions);
    }
    extra["side_conditions"] =
        json!({"scope":a["parent"],"set_actuals":actuals,"guards":a["facts"]});
    let out = apps[id].as_object_mut().ok_or("application")?;
    out.extend(extra.as_object().unwrap().clone());
    out.insert("rule".into(), json!(rule));
    out.insert("actuals".into(), json!(actuals));
    out.insert("mapping".into(), json!(mapping));
    Ok(())
}

// Resolve the prescribed simultaneous instance directly from an original
// universal statement. Q has no nested binders after these introductions.
fn instance(original: &Value, site: &Value) -> bool {
    fn substitute(term: &mut Value, mapping: &[Value]) {
        if term[0] == "var" {
            if let Some(pair) = mapping.iter().find(|p| p[0] == term[1]) {
                term[1] = pair[1].clone();
            }
        } else if let Some(xs) = term.as_array_mut() {
            for x in xs {
                substitute(x, mapping);
            }
        }
    }
    let Some(mapping) = site["mapping"].as_array() else {
        return false;
    };
    let mut body = original;
    for pair in mapping {
        if body[0] != "all" || pair[0] != body[1] {
            return false;
        }
        body = &body[2];
    }
    let mut result = body.clone();
    substitute(&mut result, mapping);
    result == site["formula"]
}

pub(super) fn deterministic(binding: &Value) -> Result<Value, String> {
    let a = &binding["applications"];
    let k = binding["target"].as_str().ok_or("missing target")?;
    for (from, to) in [
        ("Slots", "Here"),
        ("H", "Exclude"),
        ("T", "Safe"),
        ("Lookup", "Read"),
    ] {
        if !a[to].is_null() && !instance(&a[from]["formula"], &a[to]) {
            return Err(format!("NeedsAtp: unsupported instance at {to}"));
        }
    }
    if !(match k {
        "H" => {
            a["Compare"]["expansions"]
                .as_array()
                .is_some_and(|x| x.len() == 1)
                && a["Single"]["formula"][1] == a["Compare"]["citations"][1]["slot"]
        }
        "T" => {
            !a["Graph"]["expansion"].is_null()
                && a["T"]["facts"] == json!(["Graph", "Exclude"])
                && a["Input"]["formula"][1][1] == a["Graph"]["citations"][2]["slot"]
        }
        "R" => a["R"]["formula"][2][2][2][2][2] == a["Read"]["formula"][2],
        _ => false,
    }) {
        return Err("NeedsAtp: unsupported changed derivation".into());
    }
    Ok(
        json!({"binding":binding,"applications":a,"dependencies":binding["dependencies"],"support":"conservative superset",
 "independent_evidence":"absent/unmeasured","admission_credit":false}),
    )
}

#[test]
fn x1_nonconsecutive_actuals_are_simultaneous() {
    let formula = json!(["all", 4, ["all", 7, ["eq", ["var", 4], ["var", 7]]]]);
    let mut site = json!({"mapping":[[4,7],[7,9]],"formula":["eq",["var",7],["var",9]]});
    assert!(instance(&formula, &site));
    site["mapping"][0][1] = json!(8);
    assert!(!instance(&formula, &site));
}
