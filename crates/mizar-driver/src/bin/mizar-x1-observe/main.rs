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
                (_, Some("A")) => atp::attempt(
                    binding,
                    msg["nodes_left"].as_u64().unwrap_or(100_000),
                    |input| mizar_atp::observation::search(vampire, input),
                ),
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
    let check = r##"
identity = 'fixture'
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
child = start('worker','unused',output/'tmp')
limits['wall_ns']=0
try:
    exchange(child, dict(run="C",trial=inventory[0]))
    raise AssertionError('deadline not enforced')
except TimeoutError:
    assert child.poll() is not None and child not in live
stop.clear()
failures.clear()
limits['wall_ns']=30_000_000_000
# Each response advances the virtual clock by 16s at decode.
clock = time.monotonic_ns
decode = json.loads
offset = 0
def advance(data):
    global offset
    if b'padding' in data:
        offset += 16_000_000_000
    return decode(data)
time.monotonic_ns = lambda: clock()+offset
json.loads = advance
for meter in ('wall_ns','candidate','logs'):
    limits.update(candidate=64 if meter=='candidate' else 1024, logs=32 if meter=='logs' else 1024)
    budgets.clear()
    stop.clear()
    child = subprocess.Popen([sys.executable,'-u','-c',"""
import sys
for line in sys.stdin:
    print('{"padding":"01234567890123456789012345"}')
    print('null              ')
"""], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, start_new_session=True)
    live.add(child)
    for i in (13,15):
        exchange(child,dict(run='W1',trial=inventory[i]))
    try:
        exchange(child,dict(run='W1',trial=inventory[14]))
        raise AssertionError(meter)
    except (TimeoutError,RuntimeError) as error:
        assert ('obligation wall deadline' if meter=='wall_ns' else meter+' ceiling') in str(error)
        assert child.poll() is not None and child not in live
        print(meter, str(error), 'different key passed, shared key stopped, reaped')
json.loads = decode
time.monotonic_ns = clock
stop.clear()
budget = budget_for('C',inventory[13])
budget.left['candidate']=len(encode(item))
store('first',item,budget=budget,meter='candidate')
try:
    store('overflow',{},budget=budget_for('C',inventory[14]),meter='candidate')
    raise AssertionError('spool')
except RuntimeError as error:
    assert str(error)=='candidate ceiling' and not (output/'overflow').exists()
    print('spool', str(error))
limits.update(candidate=16<<20,logs=32<<20)
budgets.clear()
budget_for('W1',inventory[2]).debit('nodes',1924)
assert budget_for('W1',inventory[3]).left['nodes']==98076
assert budget_for('W1',inventory[4]).left['nodes']==100000
assert budget_for('W2',inventory[3]).left['nodes']==100000
budget_for('W1',inventory[3]).debit('nodes',98076)
assert budget_for('W1',inventory[2]).left['nodes']==0
item.update(observation=plan['virtual'], present=False)
compare('W1',235,inventory[235],item,{'L':({'verdict':'accept'},{})},235)
row = decode((output/'comparisons.jsonl').read_bytes().splitlines()[-1])
assert row['origin']=='virtual shim' and row['phases'][1]=='virtual'
assert row['first_failure'][1]==plan['virtual']['observed']['sequence'][1]
print('virtual',row['first_failure'][1])

# Run the complete supervisor on one synthetic key, with no real backend.
stage = output/'stage'
stage.mkdir()
shim = output/'shim'
shim.write_text("""#!/usr/bin/python3
import json, os, signal, subprocess, sys
from pathlib import Path
mode = Path.cwd().parents[1].name
if sys.argv[1]=='--version':
    print('Vampire 4.9 fixture')
elif sys.argv[1]=='--x1-project':
    print(json.dumps(dict(T=dict(nodes=481,reserved_nodes=1924,premises=[]))))
elif sys.argv[1]=='--x1-worker' and mode!='signal':
    for line in sys.stdin:
        msg=json.loads(line)
        parent=dict(outcome='generated',candidate={'fixture':True})
        raw=None
        if msg['trial']['method']=='A':
            assert msg['nodes_left']==98076
            raw=dict(node_upper_bound=98077 if mode=='overflow' else 98076)
            if mode in ('timeout','resource-limited'):
                parent.update(outcome=mode,candidate=None)
                if mode=='timeout':
                    raw.update(stdout='% SZS status Timeout for test',exit=1,termination='exited')
        obs=dict(oracle='P',classification='support',observed={},owner='test',reason='fixture',
                 outcome=parent['outcome'],complete=bool(parent['candidate']))
        obs['pass']=obs['complete']
        print(json.dumps(dict(observation=obs,parent=parent)))
        print(json.dumps(raw),flush=True)
elif sys.argv[1]=='--x1-worker':
    if sys.stdin.readline():
        child=subprocess.Popen(['/bin/sleep','30'])
        with open('pids','w') as f: print(os.getpid(),child.pid,file=f)
        os.kill(os.getppid(),signal.SIGTERM)
        child.wait()
else:
    print('{}')
""")
shim.chmod(0o700)
pin = digest(shim.read_bytes())
for mode in ('empty','signal','exact','overflow','timeout','resource-limited'):
    folder = output/mode
    fixture = dict(plan,backend_args=[])
    if mode=='signal':
        fixture['inventory']=inventory[:1]
    elif mode!='empty':
        fixture['inventory']=inventory[2:5]
    bindings.write_bytes(encode({} if mode=='empty' else
        dict(backend=str(shim),sha256=pin,backend_sha256=pin,inputs={})))
    proc = subprocess.run([sys.executable,'-I','-B',str(output.parent/'supervisor.py'),shim,stage,
        folder,bindings,encode(fixture)],capture_output=True,timeout=10)
    assert proc.returncode==int(mode!='exact') and not proc.stderr,proc.stderr
    end = decode((folder/'exit.json').read_bytes())
    if mode=='exact':
        assert end['artifact_complete'] and end['measured']==12 and not end['missing']
        print(mode,end)
        continue
    ledger = list(map(decode,(folder/'unreached.jsonl').read_bytes().splitlines()))
    assert end['missing']==len(ledger)==4*len(fixture['inventory']) and not end['artifact_complete']
    if mode in ('overflow','timeout','resource-limited'):
        reason='timeout' if mode=='timeout' else 'resource-limited'
        assert reason in str(end['failures']) and 'W1/1' in str(end['failures'])
        assert [r['status'] for r in ledger]==['incomplete']*2+['unreached']*10
        assert all(not r['complete'] and r['failure']==end['failures'] for r in ledger)
        first,last=map(decode,(folder/'attempts.jsonl').read_bytes().splitlines())
        assert first['production']=='generated' and last['production']==reason and not last['complete']
        parent=decode((folder/'W1/candidates/1.json').read_bytes())
        assert parent['outcome']==reason and parent['candidate'] is None
        row=decode((folder/'comparisons.jsonl').read_bytes())
        assert row['attempt']==1 and row['phases'][1]==reason and not row['complete']
        assert not row['oracle_met'] and row['combination']==['unobserved','absent']
        print(mode,end)
        continue
    if mode=='signal':
        assert 'cancelled' in str(end['failures']) and 'deadline' not in str(end['failures'])
        assert [r['run'] for r in ledger]==runs and ledger[0]['status']=='incomplete'
        pids=(folder/'W1/worker0/pids').read_text().split()
        assert all(not Path('/proc',pid).exists() for pid in pids)
        print('reaped',pids)
    else:
        assert 'invalid experiment bindings' in str(end['failures'])
    assert all(r['status']=='unreached' for r in ledger[int(mode=='signal'):])
    print(mode,end,[r['status'] for r in ledger[:4]])
"##;
    let dir = std::env::temp_dir().join(format!("x1-supervision-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let config = dir.join("config");
    std::fs::write(dir.join("supervisor.py"), script).unwrap();
    let trials = plan::inventory();
    let plan = json!({"inventory":trials, "virtual":plan::observe(&trials[235], "W1", &Value::Null, &Value::Null, None, None), "limits":plan::LIMITS.into_iter().collect::<BTreeMap<_,_>>()});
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
