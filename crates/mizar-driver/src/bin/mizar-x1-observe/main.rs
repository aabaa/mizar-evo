//! Opt-in X1 Stage 1 experiment. The fixed inventory and observations are
//! private to this binary (doc/design/x1_stage1_preparation.md).
mod atp;
mod plan;
mod source;
mod theorems;

use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fmt::{self, Write},
    io::{self, BufRead},
    path::Path,
};

// Count the exact compact JSON with the same Display implementation used
// on the wire. For FOF, retain only chunks admitted by this same check.
struct Output {
    left: usize,
    text: Option<String>,
}

impl fmt::Write for Output {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.left = self.left.checked_sub(s.len()).ok_or(fmt::Error)?;
        if let Some(text) = &mut self.text {
            text.push_str(s);
        }
        Ok(())
    }
}

fn frames(
    msg: &Value,
    mut parent: Value,
    observation: &Value,
    mut out: impl io::Write,
) -> Result<(), String> {
    let logs = parent
        .get_mut("backend")
        .map(Value::take)
        .unwrap_or_default();
    let candidate = format_args!("{{\"observation\":{observation},\"parent\":{parent}}}\n");
    for (field, frame) in [
        ("candidate_left", candidate),
        ("logs_left", format_args!("{logs}\n")),
    ] {
        let mut count = Output {
            left: msg[field].as_u64().unwrap_or(0) as usize,
            text: None,
        };
        count
            .write_fmt(frame)
            .map_err(|_| format!("resource-limited: {field}"))?;
    }
    writeln!(out, "{candidate}{logs}").map_err(|e| e.to_string())
}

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
                    msg["candidate_left"].as_u64().unwrap_or(0) as usize,
                    msg["logs_left"].as_u64().unwrap_or(0) as usize,
                    |input, left| mizar_atp::observation::search(vampire, input, left),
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
        frames(&msg, parent, &observation, io::stdout().lock())?;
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
fn x1_worker_byte_allowances() {
    let logs = json!({"stdout":"λ\n\"","stderr":""});
    let parent = json!({"outcome":"generated","candidate":["λ",true],"backend":logs});
    let obs = json!({"complete":true});
    let mut old = parent.clone();
    old["backend"] = Value::Null;
    let first = format!("{}\n", json!({"parent":old,"observation":obs}));
    let second = format!("{logs}\n");
    let exact = json!({"candidate_left":first.len(),"logs_left":second.len()});
    let mut bytes = vec![];
    for field in ["candidate_left", "logs_left"] {
        let mut msg = exact.clone();
        msg[field] = json!(exact[field].as_u64().unwrap() - 1);
        assert_eq!(
            frames(&msg, parent.clone(), &obs, &mut bytes).unwrap_err(),
            format!("resource-limited: {field}")
        );
        assert!(bytes.is_empty());
    }
    frames(&exact, parent, &obs, &mut bytes).unwrap();
    assert_eq!(bytes, format!("{first}{second}").as_bytes());
    let binding = json!({"nodes":1,"premises":[],"goal":{"sign":"positive","formula":["true"]}});
    let problem = "fof(goal,conjecture,$true).\n";
    let error = atp::attempt(&binding, 100_000, problem.len() - 1, 1024, |_, _| {
        panic!("oversized problem submitted")
    })
    .unwrap_err();
    assert_eq!(error, "resource-limited: backend problem");
    let mut input = String::new();
    mizar_atp::observation::problem(&[(7, 2, "member(X0,X1)".into())], "$true", &mut input)
        .unwrap();
    assert_eq!(
        input,
        format!(
            "fof(p7,axiom,(![X0]:(is_set(X0) => (![X1]:(is_set(X1) => (s7(X0,X1) <=> member(X0,X1))))))).\n{problem}"
        )
    );
    let search = |_: &str, _| {
        Ok(mizar_atp::observation::Capture {
            stdout: b"\"\n".to_vec(),
            stderr: vec![0xff],
            exit: Some(1),
            limited: false,
            pid: 7,
            start_utc_ns: 1,
            end_utc_ns: 2,
            sampled_peak: None,
        })
    };
    let reply = atp::attempt(&binding, 100_000, problem.len(), 1024, search).unwrap();
    let raw = &reply["backend"];
    assert_eq!(raw["input"], problem);
    assert_eq!(raw["stderr"]["octets"], "ff");
    let size = format!("{raw}\n").len();
    assert_eq!(
        atp::attempt(&binding, 100_000, 1024, size, search).unwrap(),
        reply
    );
    assert_eq!(
        atp::attempt(&binding, 100_000, 1024, size - 1, search).unwrap_err(),
        "resource-limited: backend logs"
    );
}

#[test]
fn x1_supervision_and_comparator() {
    // Exercise the embedded supervisor with virtual deadlines and no backend.
    let script = include_str!("supervisor.py");
    let (lib, _) = script.split_once("try:\n    config =").unwrap();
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
limits.update(candidate=1,logs=1)
child = subprocess.Popen([sys.executable,'-c','import sys; print("{}"); print("err",file=sys.stderr)'],
    stdout=subprocess.PIPE,stderr=subprocess.PIPE,start_new_session=True)
live.add(child)
value, measured, stderr = exchange(child)
assert stderr==b'err\n'
assert measured['elapsed_ns']>limits['wall_ns'] and measured['captured_bytes']>limits['candidate']
assert measured['log_bytes']>limits['logs']
store('native/record.json',dict(result=value,measurement=measured))
assert json.loads((output/'native/record.json').read_bytes())['result']=={}
terminate(child)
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
read = os.read
for stream, payload in [('stdout',b'12345'),('stdout',b'{}\n12345'),('stderr',b'12345')]:
    child = subprocess.Popen([sys.executable,'-c',f'import sys; sys.stdin.readline(); sys.{stream}.buffer.write({payload!r})'],
        stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE,start_new_session=True)
    budget=Budget()
    budget.left.update(candidate=4,logs=4)
    def capped(fd, size):
        assert size<=5
        return read(fd,size)
    os.read=capped
    try:
        capture(child,{},budget)
        raise AssertionError('oversized read')
    except RuntimeError as error:
        meter='candidate' if stream=='stdout' and b'\n' not in payload else 'logs'
        assert str(error)==meter+' ceiling' and budget.left[meter]>=0
    finally:
        os.read=read
        terminate(child)
budget = budget_for('C',inventory[13])
budget.left['candidate']=len(encode(item))
store('first',item,budget=budget,meter='candidate')
original_encode=encode
def encode(obj):
    raise AssertionError('serialized rejected record')
before=used
try:
    store('overflow',{},budget=budget_for('C',inventory[14]),meter='candidate')
    raise AssertionError('spool')
except RuntimeError as error:
    assert str(error)=='candidate ceiling' and not (output/'overflow').exists()
    assert used==before and budget.left['candidate']==0
    print('spool', str(error))
retained=limits['retained']
limits['retained']=used+(2<<20)
logs_left=budget.left['logs']
try:
    store('excess',item,budget=budget)
    raise AssertionError('retained ceiling')
except RuntimeError as error:
    assert str(error)=='retained output ceiling' and not (output/'excess').exists()
    assert used==before and budget.left['logs']==logs_left
assert stop.is_set()
stop.clear()
failures.clear()
limits['retained']=retained
encode=original_encode
sample={'λ':[True,None,17,'\n\r\t\x00\x1f"\\🤔']}
assert json_size(sample)+1==len(encode(sample))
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
elif sys.argv[1]=='--x1-native':
    mode=Path.cwd().parents[2].name
    if mode.startswith('term-'):
        if mode=='term-malformed':
            print('E'*245760)
            sys.exit(1)
        if mode=='term-block':
            print(json.dumps(dict(blocked='resource-limited '+'E'*245760)))
            sys.exit(0)
        if mode!='term-stopped':
            print('{"verdict":"accept"}',flush=True)
        stream=sys.stdout if mode=='term-stdout' else sys.stderr
        stream.write('E'*(491520 if mode=='term-double' else 245760))
        stream.flush()
        if mode=='term-deadline':
            signal.pause()
        sys.exit(0 if mode=='term-retained' else 1)
    elif mode in ('large','compact'):
        value=dict(verdict='accept',pad='') if mode=='large' else dict(
            phase='AlgorithmPostcondition',verdict='Open',binding=dict(target='Obj'),pad='')
        size=2200032 if mode=='large' else 1859
        value['pad']='x'*(size-len(json.dumps(value,separators=(',',':')))-1)
        print(json.dumps(value,separators=(',',':')))
    elif mode=='blocked':
        print(json.dumps(dict(blocked='resource-limited native')))
    elif mode in ('clean','retain'):
        print('{"verdict":"accept"}')
    else:
        print('{}')
elif sys.argv[1]=='--x1-project':
    print('{"verdict":"accept"}' if Path.cwd().parents[2].name in ('clean','retain') else
          '{}' if Path.cwd().parents[2].name.startswith('term-') else
          json.dumps(dict(T=dict(nodes=481,reserved_nodes=1924,premises=[]))))
elif sys.argv[1]=='--x1-worker' and mode.startswith('term-'):
    sys.stdin.readline()
    signal.pause()
elif sys.argv[1]=='--x1-worker' and mode!='signal':
    for line in sys.stdin:
        msg=json.loads(line)
        parent=dict(outcome='generated',candidate={'fixture':True})
        raw=None
        if msg['trial']['method']=='A':
            assert msg['nodes_left']==98076
            assert 0<msg['candidate_left']<16<<20 and 0<msg['logs_left']<32<<20
            raw=dict(node_upper_bound=98077 if mode=='overflow' else 98076)
            if mode in ('backend','warm','partial'):
                raw.update(pid=9999999,exit=7,termination='exited')
            if mode in ('timeout','resource-limited'):
                parent.update(outcome=mode,candidate=None)
                if mode=='resource-limited':
                    parent.update(reason='E'*245760)
                if mode=='timeout':
                    raw.update(stdout='% SZS status Timeout for test',exit=1,termination='exited')
        obs=dict(oracle='P',classification='support',observed={},owner='test',reason='fixture',
                 outcome=parent['outcome'],complete=bool(parent['candidate']))
        obs['pass']=obs['complete']
        if not msg['produce']:
            parent=None
            obs.update(oracle='J',complete=False,outcome='difference')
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
keys=[(run,i) for run in runs for i in range(283)]
def check_terminal(folder,end,expected):
    lines=(folder/'unreached.jsonl').read_bytes().splitlines(keepends=True)
    rows=list(map(decode,lines))
    assert [(r['run'],r['attempt']) for r in rows]==expected
    assert end['exit']==1 and not end['artifact_complete'] and not end['unwritten']
    assert end['missing']==len(expected) and end['measured']==1132-len(expected)
    assert len(end['failures'])==1 and len(end['failures'][0])<=836
    assert all(not r['complete'] and r['failure']==0 and r['status'] in ('incomplete','unreached') for r in rows)
    sizes=list(map(len,lines))
    exit_size=(folder/'exit.json').stat().st_size
    assert max(sizes)<=196 and exit_size<=4096 and end['retained_before_exit']+exit_size<=268435456
    print(folder.name,len(rows),max(sizes),sum(sizes),exit_size,end['failures'][0][:78])
    return rows,sizes,sum(sizes)+exit_size

for mode in ('empty','signal','exact','labels','overflow','timeout','resource-limited',
             'term-stderr','term-double','term-stdout','term-block','term-stopped','term-malformed'):
    folder = output/mode
    fixture = dict(plan,backend_args=[])
    if mode=='signal':
        fixture['inventory']=inventory[:1]
    elif mode=='labels':
        fixture['inventory']=[inventory[i] for i in (2,13,183)]
    elif mode!='empty' and not mode.startswith('term-'):
        fixture['inventory']=inventory[2:5]
    bindings.write_bytes(encode({} if mode=='empty' else
        dict(backend=str(shim),sha256=pin,backend_sha256=pin,inputs={})))
    proc = subprocess.run([sys.executable,'-I','-B',str(output.parent/'supervisor.py'),shim,stage,
        folder,bindings,encode(fixture)],capture_output=True,timeout=10)
    assert proc.returncode==int(mode not in ('exact','labels')) and not proc.stderr,proc.stderr
    end = decode((folder/'exit.json').read_bytes())
    clean=list(map(decode,(folder/'cleanup.jsonl').read_bytes().splitlines()))
    if mode=='labels':
        assert [r['run'] for r in clean]==runs+[None]
        assert all(r['start_utc_ns']<=r['end_utc_ns'] for r in clean)
        assert [c['exit'] for r in clean for c in r['children']]==['warm pair retained']*2+[0]*6
        for name in ('attempts','comparisons'):
            rows=list(map(decode,(folder/(name+'.jsonl')).read_bytes().splitlines()))
            for r in rows:
                i=r['attempt']
                label='difference' if i else 'generated'
                spool=decode((folder/r['run']/'spool'/f'{i}.json').read_bytes())
                assert spool['production']==label
                assert (r['production'] if name=='attempts' else r['phases'][1])==label
                if i:
                    assert 'generated' not in str([r,spool]) and not r['complete']
        continue
    if mode=='exact':
        assert end['artifact_complete'] and end['measured']==12 and not end['missing']
        print(mode,end)
        continue
    assert [r['run'] for r in clean]==([None] if mode=='empty' else ['W1',None])
    assert not clean[-1]['children'] and not clean[-1]['reaped']
    ledger = list(map(decode,(folder/'unreached.jsonl').read_bytes().splitlines()))
    assert end['missing']==len(ledger)==4*len(fixture['inventory']) and not end['artifact_complete']
    if mode.startswith('term-'):
        rows,sizes,total=check_terminal(folder,end,keys)
        assert all(r['order']==inventory[r['attempt']]['order'] and len(r['plan'])==64 for r in rows)
        assert all(r['status']=='unreached' for r in rows[1:])
        cause=end['failures'][0]
        if mode=='term-block':
            assert 'resource-limited' in cause
        elif mode=='term-malformed':
            assert 'JSONDecodeError' in cause
        elif mode=='term-stopped':
            assert 'child stopped 1' in cause
        else:
            size=491520 if mode=='term-double' else 245760
            assert 'unsuccessful exit 1' in cause and digest(b'E'*size) in cause
            assert ('remainder' if mode=='term-stdout' else 'stderr')+f' bytes={size}' in cause
            if mode=='term-stderr':
                baseline=sizes,total
                def reconciles(records,exit_record):
                    return (exit_record is not None and exit_record['missing']==len(records)
                            and [(r['run'],r['attempt']) for r in records]==keys)
                swapped=[dict(r) for r in rows]
                swapped[0]['run'],swapped[-1]['run']=swapped[-1]['run'],swapped[0]['run']
                assert reconciles(rows,end) and not reconciles(rows[:-1]+[rows[-2]],end)
                assert not reconciles(swapped,end) and not reconciles(rows,None)
                print('reconciliation rejected duplicate, swapped runs and missing exit')
            elif mode=='term-double':
                assert (sizes,total)==baseline
        continue
    if mode in ('overflow','timeout','resource-limited'):
        reason='timeout' if mode=='timeout' else 'resource-limited'
        assert reason in str(end['failures']) and 'W1/1' in str(end['failures'])
        assert [r['status'] for r in ledger]==['incomplete']*2+['unreached']*10
        assert len(end['failures'])==1 and all(not r['complete'] and r['failure']==0 for r in ledger)
        first,last=map(decode,(folder/'attempts.jsonl').read_bytes().splitlines())
        assert first['production']=='generated' and last['production']==reason and not last['complete']
        parent=decode((folder/'W1/candidates/1.json').read_bytes())
        assert parent['outcome']==reason and parent['candidate'] is None
        row=decode((folder/'comparisons.jsonl').read_bytes())
        assert row['attempt']==1 and row['phases'][1]==reason and not row['complete']
        assert not row['oracle_met'] and row['combination']==['unobserved','absent']
        if mode=='resource-limited':
            assert parent['reason']=='E'*245760 and len(end['failures'][0])==400
            assert row['disposition']['omitted_json_bytes']>245760
            assert row['first_failure']['omitted_json_bytes']>245760
        print(mode,end)
        continue
    if mode=='signal':
        assert 'cancelled' in str(end['failures']) and 'deadline' not in str(end['failures'])
        assert [r['run'] for r in ledger]==runs and ledger[0]['status']=='incomplete'
        pids=(folder/'W1/worker0/pids').read_text().split()
        assert all(not Path('/proc',pid).exists() for pid in pids)
        assert set(map(int,pids))<={r['pid'] for r in clean[0]['reaped']}
        print('reaped',pids)
    else:
        assert 'invalid experiment bindings' in str(end['failures'])
    assert all(r['status']=='unreached' for r in ledger[int(mode=='signal'):])
    print(mode,end,[r['status'] for r in ledger[:4]])

# The first line, stdout remainder and stderr share one retained allowance.
for usable in (7,6):
    child=subprocess.Popen([sys.executable,'-c','import sys; print("{}"); print("x"); print("y",file=sys.stderr)'],
        stdout=subprocess.PIPE,stderr=subprocess.PIPE,start_new_session=True)
    limits['retained']=used+(2<<20)+usable
    try:
        value,measurement,stderr=exchange(child)
        assert usable==7 and value=={} and measurement['log_bytes']==2
        terminate(child)
    except RuntimeError as exc:
        assert usable==6 and str(exc)=='retained output ceiling' and stop.is_set()
limits['retained']=retained
stop.clear()
failures.clear()

script=(output.parent/'supervisor.py').read_text()
split=script.index('try:\n    config =')
# T3. Inject only the secondary fault or the balance/clock at the pipe boundary.
for mode in ('term-retained','term-deadline','term-cleanup','term-launch'):
    folder=output/mode
    sys.argv[1:]=[shim,stage,folder,bindings,encode(dict(plan,backend_args=[]))]
    probe={}
    exec(script[:split],probe)
    original_start,original_store=probe['start'],probe['store']
    consumed=0
    wrapped=[]
    def interrupted(fd,n):
        global consumed
        packet=read(fd,n)
        consumed+=packet.count(b'E')
        if consumed>=245760:
            probe['deadline']=0
        return packet
    def launch(role,*args):
        if role=='native' and mode=='term-launch':
            raise OSError('launch '+'\\'*245760)
        child=original_start(role,*args)
        if role=='native':
            if mode=='term-retained':
                probe['used']=retained-(2<<20)-245760-len(b'{"verdict":"accept"}\n')
            if mode=='term-deadline':
                os.read=interrupted
        return child
    def write(name,obj,**options):
        if mode=='term-retained' and '/native/' in name:
            wrapped.append(len(obj['measurement']['stderr']))
        if mode=='term-cleanup':
            if name=='cleanup.jsonl' and obj['run']=='W1':
                raise OSError('cleanup '+'E'*245760)
            if name=='unreached.jsonl' and obj['attempt']==2 and 'order' in obj:
                raise RuntimeError('retained output ceiling')
            if name=='unreached.jsonl' and obj['attempt'] in (3,4) and 'order' in obj:
                real_open=Path.open
                @contextmanager
                def broken(path,mode):
                    with real_open(path,mode) as f:
                        offset=f.tell()
                        yield f
                        if obj['attempt']==3:
                            f.truncate(offset+7)
                    raise OSError('append failed before charge')
                Path.open=broken
                try:
                    return original_store(name,obj,**options)
                finally:
                    Path.open=real_open
        return original_store(name,obj,**options)
    probe.update(start=launch,store=write)
    try:
        exec(script[split:],probe)
    except SystemExit as exit:
        assert exit.code==1
    finally:
        os.read=read
    end=decode((folder/'exit.json').read_bytes())
    rows,_,_=check_terminal(folder,end,keys)
    assert not probe['live']
    cause=end['failures'][0]
    if mode=='term-cleanup':
        # Both sweep slots retain W1 ownership, so both meet the persistent refusal.
        assert 'unsuccessful exit 1' in cause and end['cleanup_errors']==2 and end['row_errors']==12
        assert all(('order' not in r)==(r['attempt'] in (2,3,4)) for r in rows)
        assert probe['used']==sum(p.stat().st_size for p in folder.rglob('*') if p.is_file())
    elif mode=='term-retained':
        assert wrapped==[245760] and 'retained output ceiling' in cause
        assert not (folder/'W1/native/L/record.json').exists()
    elif mode=='term-deadline':
        assert consumed==245760 and 'aggregate deadline' in cause
    else:
        assert 'launch' in cause

# T4. Seed the finished prefix in actual release order, then exhaust ordinary
# storage. Also force exactly the compact bound, below ordinary headroom.
release=keys[:849]+keys[849:][::-1]
for count in (1,566,1132):
    for tight in (False,True):
        folder=output/f'suffix-{count}-{tight}'
        sys.argv[1:]=[shim,stage,folder,bindings,encode(dict(plan,backend_args=[]))]
        probe={}
        exec(script[:split],probe)
        probe['finished'].update(release[:-count])
        probe['dispatched'].add(release[-count])
        probe['used']=retained-(4096+96*count if tight else 2<<20)
        try:
            exec(script[split:],probe)
        except SystemExit as exit:
            assert exit.code==1
        end=decode((folder/'exit.json').read_bytes())
        rows,sizes,_=check_terminal(folder,end,[key for key in keys if key not in probe['finished']])
        assert 'retained output ceiling' in end['failures'][0] and end['row_errors']==0
        assert all((r['status']=='incomplete')==((r['run'],r['attempt'])==release[-count]) for r in rows)
        assert all(('order' not in r)==('plan' not in r)==tight for r in rows)
        assert max(sizes)<=(96 if tight else probe['full_bound'])

# Hold D in flight until the native refusal. Run the real dispatch and terminal
# ledger in an isolated namespace so the test can observe the submission set.
for mode,usable in [('large',65536),('compact',2000),('blocked',None),('D',None),('A',None)]:
    folder=output/mode
    trials=inventory[2:6]
    if mode=='compact':
        trials=[dict(t,graph='Obj') for t in trials]
    fixture=dict(plan,inventory=trials,backend_args=[])
    assert limits['retained']==268435456
    sys.argv[1:]=[shim,stage,folder,bindings,encode(fixture)]
    probe={}
    exec(script[:split],probe)
    entered=threading.Event()
    consumed=0
    decoded=[]
    surfaced=[]
    def observed(child,request,budget):
        global consumed
        if request is not None:
            if request['trial']['method']==mode:
                raise RuntimeError('injected exchange refusal')
            if usable:
                entered.set()
                assert probe['stop'].wait(5)
                raise RuntimeError('later candidate error')
        if request is not None or not probe['workers'] or mode in ('D','A'):
            return real_capture(child,request,budget)
        assert entered.wait(5)
        if mode=='blocked':
            return real_capture(child,request,budget)
        def bounded(fd,count):
            global consumed
            assert count<=usable-consumed+1
            packet=read(fd,count)
            consumed+=len(packet)
            return packet
        os.read=bounded
        json.loads=lambda buf: decoded.append(len(buf)) or decode(buf)
        try:
            return real_capture(child,request,budget)
        finally:
            os.read=read
            json.loads=decode
    def checked(*args):
        if usable:
            probe['used']=limits['retained']-(2<<20)-usable
        try:
            real_execute(*args)
        except RuntimeError as exc:
            surfaced.append(str(exc))
            raise
    real_capture,real_execute=probe['capture'],probe['execute']
    probe.update(capture=observed,execute=checked)
    if mode=='blocked':
        # Fail after the last D debit, immediately before the deferred A submit.
        check_budget=probe['Budget'].check
        def after_debit(self,change=0):
            left=check_budget(self,change)
            if change==-1 and (folder/'attempts.jsonl').exists():
                entered.set()
                assert probe['stop'].wait(5)
            return left
        probe['Budget'].check=after_debit
    try:
        exec(script[split:],probe)
    except SystemExit as exit:
        assert exit.code==1
    end=decode((folder/'exit.json').read_bytes())
    reason='retained output ceiling' if usable else (
        'resource-limited native' if mode=='blocked' else 'injected exchange refusal')
    assert surfaced==[reason] and end['failures']==[repr(RuntimeError(reason))],(surfaced,end)
    assert probe['stop'].is_set() and not probe['live']
    submitted=2 if mode=='A' else 1
    assert probe['dispatched']=={('W1',i) for i in range(submitted)}
    if usable:
        assert (consumed,decoded)==((65537,[]) if mode=='large' else (1859,[1859]))
        assert not list((folder/'W1/native').rglob('record.json'))
        assert not (folder/'W1/candidates').exists()
    observed_indices=[0] if mode in ('A','blocked') else []
    assert [int(f.stem) for f in folder.glob('*/spool/*.json')]==observed_indices
    attempts=folder/'attempts.jsonl'
    rows=attempts.read_bytes().splitlines() if attempts.exists() else []
    assert [decode(r)['attempt'] for r in rows]==observed_indices
    ledger=list(map(decode,(folder/'unreached.jsonl').read_bytes().splitlines()))
    assert [r['status'] for r in ledger]==['incomplete']*submitted+['unreached']*(16-submitted)
    assert all(r['failure']==0 and not r['complete'] for r in ledger)
    print(mode,consumed,decoded,surfaced)

# P1. Real ordinary writes through W2 comparison, then refuse its cleanup.
lost=[]
config=decode(bindings.read_bytes())
config['pad']=''
for mode,cap in [('clean',retained),('retain',2108681)]:
    folder=output/mode
    bindings.write_bytes(encode(config))
    fixture=dict(inventory=inventory[:1],limits=dict(limits,retained=cap),backend_args=[])
    proc=subprocess.run([sys.executable,'-I','-B',output.parent/'supervisor.py',shim,'stage',
        mode,'../config',encode(fixture)],cwd=output,env={},capture_output=True,timeout=10)
    assert proc.returncode==int(mode=='retain') and not proc.stderr,proc.stderr
    end=decode((folder/'exit.json').read_bytes())
    clean=list(map(decode,(folder/'cleanup.jsonl').read_bytes().splitlines()))
    warm=clean[0]['children']
    assert len(warm)==2 and all(c['exit']=='warm pair retained' for c in warm)
    pids={c['pid'] for c in warm}
    assert len(pids)==2
    statuses=[(r['run'],c['pid'],c['exit']) for r in clean for c in r['children']+r['reaped']
              if c['pid'] in pids and isinstance(c['exit'],int)]
    before=sum((folder/f).stat().st_size for f in ('inventory.json','manifest.json'))
    before+=sum(p.stat().st_size for r in runs[:2] for p in (folder/r).rglob('*.json'))
    for f,n in [('attempts',2),('comparisons',2),('runs',1),('cleanup',1)]:
        before+=sum(map(len,(folder/(f+'.jsonl')).read_bytes().splitlines(keepends=True)[:n]))
    print('P1',mode,before,statuses,end)
    if mode=='clean':
        # Compensate for path lengths, two shorter cap fields and the folder name.
        config['pad']='x'*(11443+3-before)
    if mode=='retain':
        assert 0<=cap-(2<<20)-before<220
        assert (end['measured'],end['missing'],end['exit'])==(2,2,1)
        assert 'retained output ceiling' in str(end['failures']) and not end['artifact_complete']
        assert [decode(r)['run'] for r in (folder/'runs.jsonl').read_bytes().splitlines()]==['W1']
        assert [decode(r)['run'] for r in (folder/'unreached.jsonl').read_bytes().splitlines()]==['C','V']
        assert not (end['cleanup_errors'] or end['row_errors'] or end['unwritten'])
    assert all(r['plan']==clean[0]['plan'] for r in clean)
    if (sorted(statuses)!=sorted(('W2',pid,0) for pid in pids)
            or not any(r['run']=='W2' and len(r['reaped'])==1 and r['reaped'][0]['exit']==0 for r in clean)):
        lost.append(mode)

# P2/P3. Run the production final sweep after ordinary cleanup, with no active run.
import errno, resource
from unittest.mock import patch
sweep='try:\n    pass\n'+script[script.index('finally:\n    # The executor'):]
faults={'efbig':errno.EFBIG,'short':None,'enospc':errno.ENOSPC}
for run,left in [('W2',0),('W2',140),('W2',4000),*(('W2',f) for f in faults),('W2','interrupted'),
                 *((r,'last') for r in runs[1:]),('V','signal'),('V','late')]:
    folder=output/f'cleanup-{run}-{left}'
    sys.argv[1:]=[shim,stage,folder,bindings,encode(plan)]
    probe=dict()
    exec(script[:split],probe)
    probe.update(identity=pin,active_run=None)
    done=283*(runs.index(run)+1)
    probe['finished'].update(keys[:done])
    original_store=probe['store']
    attempts=[]
    def boundary(name,obj,**options):
        if name=='cleanup.jsonl':
            if left=='interrupted' and obj['run']==run:
                assert options['final']
                attempts.append(encode(obj['children']))
                if len(attempts)==1:
                    raise OSError(errno.ENOSPC,'interrupted cleanup')
            if left in faults and obj['run']==run:
                attempts.append((options['final'],probe['stop'].is_set(),probe['used'],encode(obj)))
                if not options['final']:
                    # Fail the actual append once, including buffered flush on EFBIG.
                    if left=='efbig':
                        old=resource.getrlimit(resource.RLIMIT_FSIZE)
                        try:
                            resource.setrlimit(resource.RLIMIT_FSIZE,(15,old[1]))
                            return original_store(name,obj,**options)
                        finally:
                            resource.setrlimit(resource.RLIMIT_FSIZE,old)
                    with (folder/name).open('ab') as f, patch.object(Path,'open',return_value=f):
                        write=f.write
                        def fault(data):
                            if left=='short':
                                return write(data[:15])
                            raise OSError(errno.ENOSPC,'no space')
                        f.write=fault
                        return original_store(name,obj,**options)
            if left=='last' and not options['final']:
                assert retained-(2<<20)-probe['used']==len(encode(obj))-1
            if left=='signal':
                os.kill(os.getpid(),signal.SIGTERM)
        if left=='late' and name=='exit.json' and not attempts:
            attempts.append(name)
            os.kill(os.getpid(),signal.SIGTERM)
        return original_store(name,obj,**options)
    probe['store']=boundary
    if left in ('signal','late'):
        signal.signal(signal.SIGTERM,probe['cancel'])
        probe['remaining'](probe['deadline'])
    else:
        workers=[subprocess.Popen([sys.executable,'-c',f'import sys; sys.stdin.read(); sys.exit({code})'],
            stdin=subprocess.PIPE,start_new_session=True) for code in (0,7)]
        probe['live'].update(workers)
        if left=='interrupted':
            probe['active_run']=run
            signal.signal(signal.SIGTERM,probe['cancel'])
            waited_pids=[]
            def interrupt(child):
                wait=child.wait
                def after_wait(**kwargs):
                    code=wait(**kwargs)
                    waited_pids.append(child.pid)
                    if len(waited_pids)==2:
                        os.kill(os.getpid(),signal.SIGTERM)
                    return code
                child.wait=after_wait
            for child in workers:
                interrupt(child)
        elif left=='last':
            probe['reaped'].append(dict(pid=9999999,exit=-9,group=workers[0].pid))
            sample=dict(run=run,plan=pin,start_utc_ns=started,end_utc_ns=started,reaped=probe['reaped'],
                        children=[dict(pid=w.pid,exit=c) for w,c in zip(workers,(0,7))])
            probe['used']=retained-(2<<20)-len(encode(sample))+1
        elif left not in faults:
            probe['used']=retained-(2<<20)-left
        try:
            probe['cleanup'](run)
        except OSError as exc:
            assert exc.errno==(errno.ENOSPC if left=='interrupted' else faults[left]) and (left!='short' or str(exc)=='short record write')
            probe['fail'](exc)
        except RuntimeError as exc:
            assert left!=4000 and str(exc)=='retained output ceiling'
            probe['fail'](exc)
        else:
            assert left==4000
            probe['fail'](RuntimeError('synthetic stop'))
        assert [w.returncode for w in workers]==[0,7]
    try:
        exec(sweep,probe)
    except SystemExit as exit:
        code=exit.code
    end=decode((folder/'exit.json').read_bytes())
    assert code==end['exit'] and end['measured']==done and end['missing']==1132-done
    assert not (end['cleanup_errors'] or end['row_errors'] or end['unwritten'] or probe['live'])
    if left in ('signal','late'):
        print('final SIGTERM',end)
        if not (probe['stop'].is_set() and code==1 and not end['artifact_complete']
                and end['failures']==[repr(RuntimeError('cancelled'))]):
            lost.append(left)
        continue
    if done<1132:
        check_terminal(folder,end,keys[done:])
    assert code==1 and not end['artifact_complete']
    clean=list(map(decode,(folder/'cleanup.jsonl').read_bytes().splitlines()))
    assert all(r['plan']==pin for r in clean)
    actual=[(r['run'],c['pid'],c['exit']) for r in clean for c in r['children']+r['reaped']]
    expected=[(run,w.pid,w.returncode) for w in workers]
    if left=='last':
        expected.append((run,9999999,-9))
    if left=='interrupted':
        assert len(attempts)==2 and attempts[0]==attempts[1]
        assert end['cancelled'] and end['failures']==["OSError('int')"]
    if left in faults:
        assert end['failures']==["OSError('short record write')" if left=='short' else "OSError('int')"]
        data=attempts[0][3]
        if attempts!=[(False,False,0,data),(True,True,0,data)]:
            lost.append(left)
    print('P2/P3',run,left,expected,actual)
    if sorted(actual)!=sorted(expected):
        lost.append((run,left))

# A rolled-back exit must still resolve every reference, even if repeated
# notifications arrive inside stop publication while its condition is locked.
folder=output/'exit-short'
sys.argv[1:]=[shim,stage,folder,bindings,encode(plan)]
probe={}
exec(script[:split],probe)
probe.update(identity=pin,active_run='W1')
probe['reaped'].append(dict(pid=9999999,exit=0,role='version'))
probe['fail'](RuntimeError('backend pin'))
opened=Path.open
faulted=[]
def transient(path,*args,**kwargs):
    f=opened(path,*args,**kwargs)
    if path.name in ('cleanup.jsonl','.exit.pending') and path.name not in faulted:
        faulted.append(path.name)
        write=f.write
        f.write=lambda b: write(b[:15])
    return f
condition=probe['stop']._cond
notify=condition.notify_all
def interrupt_stop():
    if '.exit.pending' in faulted:
        assert condition._lock.locked()
        os.kill(os.getpid(),signal.SIGTERM)
        os.kill(os.getpid(),signal.SIGINT)
    notify()
import faulthandler
faulthandler.dump_traceback_later(5,exit=True)
with patch.object(Path,'open',transient), patch.object(condition,'notify_all',interrupt_stop):
    try:
        exec(sweep,probe)
    except SystemExit as exit:
        assert exit.code==1
    finally:
        faulthandler.cancel_dump_traceback_later()
assert faulted==['cleanup.jsonl','.exit.pending']
end=decode((folder/'exit.json').read_bytes())
check_terminal(folder,end,keys)
assert end['cancelled'] and end['failures']==["RuntimeError('backend pin')"] and end['cleanup_errors']==1
assert probe['used']==sum(p.stat().st_size for p in folder.iterdir())
assert [(r['run'],c['exit']) for r in map(decode,(folder/'cleanup.jsonl').read_bytes().splitlines())
        for c in r['reaped']]==[('W1',0)]

# No success through expiry at close, or readable proposal on failed rollback.
for mode in ('sweep','close','truncate','unlink'):
    folder=output/('decision-'+mode)
    sys.argv[1:]=[shim,stage,folder,bindings,encode(plan)]
    probe={}
    exec(script[:split],probe)
    probe.update(identity=pin,finished=set(keys))
    path=folder/'exit.json'
    def delayed(p,*args,**kwargs):
        f=opened(p,*args,**kwargs)
        close=f.close
        def finish():
            close()
            if mode in ('sweep','close'):
                probe['deadline']=time.monotonic_ns()
            else:
                os.kill(os.getpid(),signal.SIGTERM)
        if p.name==('cleanup.jsonl' if mode=='sweep' else '.exit.pending'):
            f.close=finish
        return f
    def uncertain(*args):
        raise OSError(errno.EIO,'rollback')
    with patch.object(Path,'open',delayed), patch.object(os,'truncate',uncertain if mode=='truncate' else os.truncate), \
            patch.object(Path,'unlink',uncertain if mode=='unlink' else Path.unlink):
        try:
            exec(sweep,probe)
        except SystemExit as exit:
            assert exit.code==1 and mode in ('sweep','close')
        except OSError as exc:
            assert exc.errno==errno.EIO and 'exit.json' in probe['uncertain']
    if mode in ('sweep','close'):
        end=decode(path.read_bytes())
        assert end['exit']==1 and not end['artifact_complete'] and 'aggregate deadline' in end['failures'][0]
    else:
        assert not path.exists() and probe['used']>=(folder/'.exit.pending').stat().st_size

# A failed rollback must keep the charge even for a non-OS exception.
folder=output/'rollback'
sys.argv[1:]=[shim,stage,folder,bindings,encode(plan)]
probe=dict()
exec(script[:split],probe)
probe.update(identity=pin)
with (folder/'cleanup.jsonl').open('ab') as f, patch.object(Path,'open',return_value=f) as opened:
    f.write=lambda data: 0
    with patch.object(os,'truncate',side_effect=ValueError('unknown EOF')):
        try:
            probe['cleanup']('W2')
        except ValueError as exc:
            assert str(exc)=='unknown EOF' and probe['used']>0 and opened.call_count==1
        else:
            raise AssertionError('rollback failure suppressed')

# Refuse version/worker evidence hand-offs and expire between the W2 waits.
for mode,target in [('version','manifest.json'),('backend','W1/backend/1.json'),
                    ('warm','runs.jsonl'),('partial',None)]:
    folder=output/mode
    sys.argv[1:]=[shim,stage,folder,bindings,encode(dict(plan,inventory=inventory[2:4],backend_args=[]))]
    probe={}
    exec(script[:split],probe)
    original_store,original_remaining=probe['store'],probe['remaining']
    def refuse(name,obj,**options):
        if name==target and not options.get('final'):
            probe['used']=retained-(2<<20)
        return original_store(name,obj,**options)
    def expire(end):
        if mode=='partial' and probe.get('run')=='W2' and len(probe['live'])==1:
            probe['deadline']=0
        return original_remaining(end)
    probe.update(store=refuse,remaining=expire)
    try:
        exec(script[split:],probe)
    except SystemExit as exit:
        assert exit.code==1
    end=decode((folder/'exit.json').read_bytes())
    assert ('aggregate deadline' if mode=='partial' else 'retained output ceiling') in str(end['failures'])
    assert not (probe['live'] or end['cleanup_errors'] or end['artifact_complete'])
    clean=list(map(decode,(folder/'cleanup.jsonl').read_bytes().splitlines()))
    records=[(r['run'],c) for r in clean for c in r['reaped']+r['children']]
    if mode=='version':
        ok=any(r=='W1' and c.get('role')=='version' and c['exit']==0 for r,c in records)
    else:
        owner='W2' if mode=='partial' else 'W1'
        ok=all([(r,c['exit']) for r,c in records if c['pid']==w.pid and isinstance(c['exit'],int)]
               ==[(owner,w.returncode)] for w in probe['workers'])
        assert (folder/'W1/backend/1.json').is_file()==(mode!='backend')
        ok &= [(r,c['exit']) for r,c in records if c['pid']==9999999]==([('W1',7)] if mode=='backend' else [])
    print('handoff',mode,ok)
    if not ok:
        lost.append(mode)
assert not lost,lost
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
