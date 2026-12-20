//! Opt-in X1 Stage 1 experiment. The fixed inventory and observations are
//! private to this binary (doc/design/x1_stage1_preparation.md).
mod atp;
mod plan;
mod source;
mod theorems;

use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    io::{self, BufRead},
    path::Path,
};

fn worker(root: &Path, vampire: &Path) -> Result<(), String> {
    let mut inputs = BTreeMap::new();
    let mut obj = None;
    for line in io::stdin().lock().lines() {
        let msg: Value =
            serde_json::from_str(&line.map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        let trial = &msg["trial"];
        let graph = trial["graph"].as_str().ok_or("missing graph")?;
        let target = trial["target"].as_str().ok_or("missing target")?;
        let binding = inputs
            .entry((graph.to_owned(), target.to_owned()))
            .or_insert_with(|| msg["binding"].clone());
        if *binding != msg["binding"] {
            return Err("warm snapshot drift".into());
        }
        let mut parent = msg["parent"].clone();
        let produce = msg["produce"] == true;
        if produce {
            let result = match (target, trial["method"].as_str()) {
                ("Obj", Some("D")) => {
                    if obj.is_none() {
                        obj = Some(source::object(&root.join("Obj"))?);
                    }
                    let (authority, original) = obj.as_ref().unwrap();
                    Ok(
                        json!({"outcome":"generated","candidate":source::reflexivity(authority,original)}),
                    )
                }
                (_, _) if !binding["blocked"].is_null() => Err(binding["blocked"].to_string()),
                (_, Some("D")) => theorems::deterministic(binding)
                    .map(|candidate| json!({"outcome":"generated","candidate":candidate})),
                (_, Some("A")) => atp::attempt(binding, vampire),
                _ => Err("unsupported method".to_owned()),
            };
            parent=result.unwrap_or_else(|reason|json!({"outcome":if reason.contains("resource-limited"){"resource-limited"}else{"unsupported"},"reason":reason,"candidate":null}));
        }
        let observation = plan::observe(
            trial,
            msg["run"].as_str().ok_or("missing run")?,
            binding,
            &parent,
            msg.get("warm"),
            msg.get("helper"),
        );
        if !produce {
            parent = Value::Null
        }
        // Frame the raw backend streams separately from the proposal.
        let logs = parent.get_mut("backend").map(Value::take);
        println!("{}", json!({"parent":parent,"observation":observation}));
        println!("{}", json!(logs));
    }
    Ok(())
}

fn main() -> Result<(), String> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
        [flag, stage, out, base] if flag == "--experiment" => {
            use std::os::unix::process::CommandExt;
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let plan = json!({"inventory":plan::inventory(),"limits":plan::LIMITS.into_iter().collect::<BTreeMap<_,_>>(),"backend_args":atp::ARGS});
            return Err(std::process::Command::new("/usr/bin/python3")
                .args(["-I", "-B", "-c", include_str!("supervisor.py")])
                .arg(exe)
                .args([stage, out, base, &plan.to_string()])
                .exec()
                .to_string());
        }
        [flag, stage, vampire] if flag == "--x1-worker" => {
            worker(Path::new(stage), Path::new(vampire))?
        }
        [flag, stage, graph] if matches!(flag.as_str(), "--x1-project" | "--x1-native") => {
            let result =
                source::inspect(&Path::new(stage).join(graph), graph, flag == "--x1-native");
            println!(
                "{}",
                result.unwrap_or_else(
                    |e| json!({"blocked":e,"phase":"intake","verdict":"unobserved"})
                )
            );
        }
        _ => {
            return Err("usage: mizar-x1-observe --experiment STAGING OUTPUT BINDINGS.json".into());
        }
    }
    Ok(())
}

#[test]
fn x1_supervision_and_comparator() {
    // Exercise the embedded supervisor with virtual deadlines and no backend.
    let script = include_str!("supervisor.py");
    let (lib, _) = script.split_once("signal.signal(").unwrap();
    let check = r#"
identity = 'fixture'
child = start('worker','unused',output/'tmp')
limits['wall_ns']=0
try:
    exchange(child, {})
    raise AssertionError('deadline not enforced')
except TimeoutError:
    assert child.poll() is not None and child not in live
item=dict(production='generated', semantic='fixture', present=True, authority={}, record={}, parent={},
    measurement={}, observation=dict(oracle='P', classification='support', observed={},
    outcome='generated',complete=True, owner='test',reason='test'))
item['observation']['pass']=True
for i,verdict in enumerate(('refuse','accept')):
    item['present']=not i
    compare('W1',i,inventory[i],item,{'L':({'verdict':verdict},{})},i)
rows=list(map(json.loads,(output/'disagreements.jsonl').read_bytes().splitlines()))
assert rows[0]['combination']==['unobserved','present']
assert rows[0]['graph_combination']==['refuse','present']
assert rows[1]['combination']==['accept','absent']
assert all(r['classification']=='native-result combination' and not r['admission_credit'] for r in rows)
"#;
    let dir = std::env::temp_dir().join(format!("x1-supervision-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let config = dir.join("config");
    std::fs::write(&config, r#"{"backend":"/bin/false"}"#).unwrap();
    let plan = json!({"inventory":plan::inventory(),"limits":plan::LIMITS.into_iter().collect::<BTreeMap<_,_>>()});
    let result = std::process::Command::new("/usr/bin/python3")
        .args(["-I", "-B", "-c", &format!("{lib}\n{check}"), "/bin/false"])
        .arg(&dir)
        .arg(dir.join("test"))
        .arg(config)
        .arg(plan.to_string())
        .env("CARGO_BUILD_JOBS", "4")
        .env("CARGO_TARGET_DIR", &dir)
        .status()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(result.success());
}
