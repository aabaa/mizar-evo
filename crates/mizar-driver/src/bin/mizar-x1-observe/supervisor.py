"""Linux process supervision for mizar-x1-observe. Embedded in the pinned binary."""
import ctypes
import hashlib
import json
import os
import selectors
import signal
import subprocess
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
from pathlib import Path

# Never enter Event.set (or any other lock) from an interrupted thread.
cancelled = False


def cancel(signum, frame):
    global cancelled
    cancelled = True


signal.signal(signal.SIGTERM, cancel)
signal.signal(signal.SIGINT, cancel)
started = time.time_ns()
begin_ns = time.monotonic_ns()
exe, stage, output, bindings = map(Path, sys.argv[1:5])
plan = json.loads(sys.argv[5])
limits = plan['limits']
inventory = plan['inventory']
runs = ['W1', 'W2', 'C', 'V']
exit_bound = 4096
compact_bound = 96  # run <= 2, attempt <= 282, longest status "incomplete", including LF
terminal_floor = exit_bound + compact_bound * len(runs) * len(inventory)
graphs = list(dict.fromkeys(t['graph'] for t in inventory))
env = {k: os.environ[k] for k in ('HOME', 'PATH', 'CARGO_TARGET_DIR', 'CARGO_BUILD_JOBS') if k in os.environ}
env.update(CARGO_NET_OFFLINE='true', LC_ALL='C', MALLOC_ARENA_MAX='1')
deadline = begin_ns + limits['experiment_ns']
output.mkdir(exist_ok=False)
libc = ctypes.CDLL(None, use_errno=True)
lock = threading.RLock()
used = 0
live = set()
waited = {}
uncertain = set()
reaped = []
pending_backend = {}
finished = set()
dispatched = set()
budgets = {}

failures = []
history = {}
stop = threading.Event()


def encode(obj):
    return (json.dumps(obj, sort_keys=True, separators=(',', ':'), ensure_ascii=False)+'\n').encode()


def json_size(obj):
    # Compact ensure_ascii=False JSON, without the framing LF. iterencode
    # alone can still materialize an entire escaped string in one chunk.
    if isinstance(obj, str):
        return 2 + sum(2 if c in '"\\\b\f\n\r\t' else 6 if c < ' ' else len(c.encode()) for c in obj)
    if isinstance(obj, dict):
        body = sum(json_size(k) + 1 + json_size(v) for k, v in obj.items())
    elif isinstance(obj, (list, tuple)):
        body = sum(map(json_size, obj))
    else:
        return len(json.dumps(obj))
    return 2 + max(0, len(obj)-1) + body


def digest(data):
    return hashlib.sha256(data).hexdigest()


def excerpt(value):
    # Slice before formatting, even for implicit errors with arbitrary arguments.
    if not isinstance(value, str):
        return type(value).__name__[:64]
    text = value[:384].encode('ascii', 'replace').decode()
    return ''.join(c if ' ' <= c <= '~' else '?' for c in text)


def summary(value):
    # Only for repeated metadata. The referenced raw record and semantic
    # comparison still use the original value.
    size = json_size(value)
    return value if size <= 1024 else dict(omitted_json_bytes=size)


class Budget:
    # One balance per run and obligation. Charge each active phase, including
    # both methods when a pair shares the key, but not idle queue time.
    def __init__(self):
        self.left = limits.copy()
        self.active = 0
        self.last = time.monotonic_ns()
        self.lock = threading.Lock()

    def check(self, change=0):
        with self.lock:
            now = time.monotonic_ns()
            self.left['wall_ns'] -= (now - self.last) * self.active
            self.last = now
            self.active += change
            return remaining(now + self.left['wall_ns'] // max(1, self.active))

    def debit(self, meter, size):
        with self.lock:
            if size > self.left[meter]:
                raise RuntimeError(f'{meter} ceiling')
            self.left[meter] -= size


def budget_for(run, trial):
    key = (run, *trial['order'][:-1])
    with lock:
        if key not in budgets:
            budgets[key] = Budget()
        return budgets[key]


def fail(exc):
    # Publish the cause and stop atomically with respect to dispatch and writes.
    with lock:
        if not failures:
            detail = excerpt(exc.args[0]) if exc.args else ''
            failures.append((excerpt(type(exc).__name__)[:64], detail))
        stop.set()


@contextmanager
def stop_on_error():
    try:
        yield
    except BaseException as exc:
        fail(exc)
        raise RuntimeError(failures[0][1]) from None


def retained_left(size, final=False):
    # Under lock. Leave room for terminal records after genuine exhaustion.
    left = limits['retained'] - used - (0 if final else 2 << 20) - size
    if left < 0:
        exc = RuntimeError('retained output ceiling')
        fail(exc)
        raise exc
    return left


def store(name, obj, *, append=False, final=False, budget=None, meter='logs'):
    global used
    size = json_size(obj) + 1
    if budget:
        budget.check()
    with lock:
        if name in uncertain:
            raise RuntimeError('uncertain record boundary')
        if not final:
            remaining(deadline)
        retained_left(size, final)
        if budget and size > budget.left[meter]:
            raise RuntimeError(f'{meter} ceiling')
        data = encode(obj)
        decision = name == 'exit.json'
        path = output/('.exit.pending' if decision else name)
        offset = None
        # Final accounting can outlive the experiment. Bound even a wedged
        # filesystem with a last-resort process alarm, never a lock-taking handler.
        if final:
            signal.alarm(5)
        try:
            path.parent.mkdir(parents=True, exist_ok=True)
            with path.open('ab' if append else 'xb') as file:
                offset = file.tell() if append else 0
                if file.write(data) != size:
                    raise OSError('short record write')
            if decision:
                # Decide after all data I/O and close, then atomically publish
                # without replacing another writer (AT_FDCWD, RENAME_NOREPLACE).
                publish = libc.renameat2
                source, target = os.fsencode(path), os.fsencode(output/name)
                if not obj['exit'] and time.monotonic_ns() >= deadline:
                    raise expired_exit
                if cancelled and not obj.get('cancelled'):
                    raise cancelled_exit
                if publish(-100, source, -100, target, 1):
                    raise OSError(ctypes.get_errno(), 'exit publication')
        except BaseException:
            # A failed flush or close may already have appended bytes. Only
            # release the reservation for retry after restoring the old EOF.
            if offset is not None:
                try:
                    os.truncate(path, offset)
                    if decision:
                        path.unlink()  # Only our rolled-back exclusive creation.
                except BaseException:
                    uncertain.add(name)
                    used += size
                    raise
            raise
        finally:
            if final:
                signal.alarm(0)
        used += size
        if budget:
            budget.debit(meter, size)
        return dict(path=name, sha256=digest(data), bytes=len(data))


def remaining(end):
    left = (min(deadline, end)-time.monotonic_ns())/1e9
    if cancelled or stop.is_set():
        raise RuntimeError('cancelled')
    if left <= 0:
        raise TimeoutError('aggregate deadline' if deadline <= end else 'obligation wall deadline')
    return left


def wait_for(operation, end):
    while True:
        try:
            return operation(timeout=min(.1, remaining(end)))
        except subprocess.TimeoutExpired:
            if end < deadline and time.monotonic_ns() >= end:
                raise


def terminate(child):
    begin = time.time_ns()
    try:
        os.killpg(child.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    until = time.monotonic() + 5
    child.wait(timeout=5)
    # The supervisor is a subreaper. Collect even an interrupted backend.
    while True:
        try:
            pid, status = os.waitpid(-child.pid, os.WNOHANG)
            if not pid:
                if time.monotonic() >= until:
                    raise TimeoutError('descendant reap')
                time.sleep(.01)
                continue
            reaped.append(dict(pid=pid, exit=os.waitstatus_to_exitcode(status), group=child.pid))
        except ChildProcessError:
            break
    live.discard(child)
    reaped.append(dict(pid=child.pid, exit=child.returncode, start_utc_ns=begin, end_utc_ns=time.time_ns()))


def cleanup(run):
    begin = time.time_ns()
    exits = waited.get(run, [])
    try:
        for child in list(live):
            if run is None or cancelled or stop.is_set():
                terminate(child)
            elif run != 'W1':
                child.stdin.close()
                wait_for(child.wait, deadline)
                exits.append(dict(pid=child.pid, exit=child.returncode))
                waited[run] = exits
                live.discard(child)
            else:
                exits.append(dict(pid=child.pid, exit='warm pair retained'))
    finally:
        reaped.extend(pending_backend.values())
        pending_backend.clear()
        record = dict(run=run, plan=identity, start_utc_ns=begin, end_utc_ns=time.time_ns(),
                      children=exits, reaped=reaped)
        final = run is None or cancelled or stop.is_set()
        if json_size(record)+1 > min(65536, limits['retained']-used-terminal_floor):
            raise RuntimeError('terminal cleanup space')
        before = used
        refusal = None
        for protected in (final, True):
            try:
                store('cleanup.jsonl', record, append=True, final=protected)
                break
            except BaseException as exc:
                # A charged failure also bars any later sweep of this path.
                if used != before:
                    uncertain.add('cleanup.jsonl')
                    raise
                if protected:
                    raise
                fail(exc)
                refusal = exc
        waited.pop(run, None)
        reaped.clear()
        if refusal is not None:
            raise refusal


def start(role, arg, cwd):
    cwd.mkdir(parents=True, exist_ok=True)
    cmd = [str(exe), '--x1-'+role, str(stage), str(arg)]
    if role == 'worker':
        half = limits['memory']//2
        cmd = ['/usr/bin/prlimit', f'--as={half}:{half}', '--', *cmd]
    remaining(deadline)
    child = subprocess.Popen(cmd, cwd=cwd, env=env, start_new_session=True, stdin=subprocess.PIPE,
                             stdout=subprocess.PIPE, stderr=subprocess.PIPE, bufsize=0)
    live.add(child)
    return child


def exchange(child, request=None):
    try:
        budget = None if request is None else budget_for(request['run'], request['trial'])
        return capture(child, request, budget)
    except BaseException as exc:
        fail(exc)
        terminate(child)
        raise


def capture(child, request, budget):
    start_ns = time.monotonic_ns()
    if budget:
        budget.check(1)
        request.update(candidate_left=budget.left['candidate'], logs_left=budget.left['logs'])
    utc = time.time_ns()
    out, err, logs = bytearray(), bytearray(), bytearray()
    data = memoryview(encode(request)) if request is not None else None
    with selectors.DefaultSelector() as sel:
        for stream in (child.stdout, child.stderr):
            sel.register(stream, selectors.EVENT_READ)
        if data:
            sel.register(child.stdin, selectors.EVENT_WRITE)
        while sel.get_map():
            for key, _ in sel.select(min(.1, budget.check() if budget else remaining(deadline))):
                stream = key.fileobj
                if stream is child.stdin:
                    data = data[os.write(key.fd, data[:4096]):]
                    if not data:
                        sel.unregister(stream)
                    continue
                first = stream is child.stdout and not out.endswith(b'\n')
                count = 65536
                if budget:
                    # One overflow byte. A stdout read can straddle the LF.
                    count = min(count, budget.left['logs'] + 1)
                    if first:
                        count = min(count, budget.left['candidate'] + 1)
                    packet = os.read(key.fd, count)
                else:
                    # One shared allowance across stdout, its remainder and stderr.
                    with lock:
                        buffered = len(out) + len(logs) + len(err)
                        left = retained_left(buffered)
                        packet = os.read(key.fd, min(count, left + 1))
                        retained_left(buffered + len(packet))
                if not packet:
                    sel.unregister(stream)
                    continue
                if stream is child.stderr:
                    if budget:
                        budget.debit('logs', len(packet))
                    err.extend(packet)
                    continue
                if first:
                    body, sep, packet = packet.partition(b'\n')
                    if budget:
                        budget.debit('candidate', len(body)+len(sep))
                    out.extend(body+sep)
                if budget:
                    budget.debit('logs', len(packet))
                logs.extend(packet)
            if request is not None and logs.endswith(b'\n'):
                break
    status = wait_for(child.wait, deadline) if request is None else child.poll()
    if not out or (request is not None and status is not None):
        raise RuntimeError(f'child stopped {status}: stderr bytes={len(err)} sha256={digest(err)}')
    if budget:
        result = json.loads(out)
    else:
        with lock:
            retained_left(len(out) + len(logs) + len(err))
            result = json.loads(out)
    parent = result.get('parent') or {}
    raw = (json.loads(logs) or {}) if request is not None else {}
    if raw:
        parent['backend']=raw
        if 'pid' in raw:
            # The worker has waited this backend. Its peer can stop release
            # before execute even reaches this reply's ordinary raw store.
            pending_backend[child.pid] = dict(pid=raw['pid'], group=child.pid,
                exit=raw['exit'], termination=raw['termination'])
    log_bytes = len(err)+sum(len(raw.get(k,'').encode()) if isinstance(raw.get(k,''),str) else len(raw[k]['octets'])//2 for k in ('stdout','stderr'))
    memory = 'unobserved: process exited'
    try:
        memory=next(line for line in Path(f"/proc/{child.pid}/status").read_text().splitlines() if line.startswith("VmHWM:"))
    except (OSError, StopIteration):
        pass
    if budget:
        budget.check(-1)
    else:
        remaining(deadline)
    measurement = dict(worker_peak=memory,start_utc_ns=utc, end_utc_ns=time.time_ns(), elapsed_ns=time.monotonic_ns()-start_ns,
        pid=child.pid, exit=status if request is None else 'persistent worker', captured_bytes=len(out),
        log_bytes=log_bytes, stderr_bytes=len(err), stderr_sha256=digest(err))
    if request is None and logs:
        measurement.update(remainder_bytes=len(logs), remainder_sha256=digest(logs))
    return result, measurement, err


@stop_on_error()
def inspect(role, run):
    results = {}
    for graph in graphs:
        remaining(deadline)
        child = start(role, graph, output/run/role/graph)
        try:
            value, measurement, err = exchange(child)
            if measurement['exit'] != 0:
                raise RuntimeError(f"{role}/{excerpt(graph)} unsuccessful exit {measurement['exit']} "
                    f"stderr bytes={len(err)} sha256={measurement['stderr_sha256']} "
                    f"remainder bytes={measurement.get('remainder_bytes',0)} sha256={measurement.get('remainder_sha256','-')}")
            if 'resource-limited' in value.get('blocked',''):
                raise RuntimeError(excerpt(value['blocked']))
            if role == 'project' and graph not in ('Obj','U'):
                for t in ('H','T','R'):
                    if t in value:
                        value[t]['arena'] = run
                        if value[t]['nodes'] > limits['nodes'] or len(value[t]['premises']) > limits['premises']:
                            raise RuntimeError('formula or assembly ceiling')
            measurement['stderr'] = err.decode(errors='backslashreplace')
            ref = store(f'{run}/{role}/{graph}/record.json', dict(result=value, measurement=measurement))
            results[graph] = value, ref
        except BaseException as exc:
            fail(exc)
            raise
        finally:
            if child in live:
                terminate(child)
    return results


def semantic(value):
    if isinstance(value, dict):
        return {k: semantic(v) for k,v in value.items() if k!='arena'}
    if isinstance(value, list):
        return [semantic(v) for v in value]
    return value


def compare(run, index, trial, item, native, position):
    budget = budget_for(run, trial)
    budget.check(1)
    obs = item['observation']
    value, ref = native[trial['graph']]
    graph_verdict = value.get('verdict', 'unobserved')
    verdict = 'unobserved' if graph_verdict=='refuse' else graph_verdict
    pair = [verdict, 'present' if item['present'] else 'absent']
    mismatch = [graph_verdict,pair[1]] in (['accept','absent'], ['refuse','present'])
    claim = dict(graph_verdict=graph_verdict,production=item['production'], candidate=item['semantic'], comparison=obs,
                 native=verdict, first_failure=value.get('first_failure',value.get('blocked')))
    detail = obs['observed'] if trial['family'] == 12 else {}
    if trial['family'] == 12:
        # Normalize only the fingerprint, preserving the actual failure key.
        claim = json.loads(encode(claim))
        virtual = claim['comparison']['observed']
        claim['production'] = virtual['phase']
        for row in [*virtual['sequence'], virtual['first_failure']]:
            row['key'][0] = 'run'
    control = trial['mutation'] == 'arena' and run in ('C','V')
    if control and obs.get('observed',{}).get('change',{}).get('path')=='/binding/arena':
        claim = json.loads(encode(claim))
        claim['comparison']['observed']['change']['before']='fresh arena'
    fingerprint = digest(encode(claim))
    stable = history.setdefault((index,control),fingerprint) == fingerprint
    disagreement = mismatch or not stable or not obs['pass'] or verdict == 'unobserved'
    category = ('resource/scheduling' if not stable else
                'native-result combination' if mismatch else obs['classification'])
    record = dict(plan=identity, run=run, obligation=trial['order'][:-1], attempt=index, seed=0,
        method=trial['method'],route=trial['route'],family=trial['family'],mutation=trial['mutation'],
        arrival=position, expected=obs['oracle'], observed=obs['outcome'], semantic=fingerprint,
        stable=stable, combination=pair, graph_combination=[graph_verdict,pair[1]],native=ref, candidate=item['record'], parent=item['parent'],
        authority=item['authority'], origin=detail.get('origin','retained' if trial['graph']=='U' else 'new'),
        phases=[value.get('phase','unobserved'),claim['production'],obs['observed'].get('outcome', obs['outcome'])],
        first_failure=[claim['first_failure'],detail.get('first_failure', None if obs['pass'] else obs['reason'])],
        blocked_consumers=['authentication','admission'],independent='unmeasured',admission_credit=False,
        native_support='unobserved: no native support API',complete=obs['complete'],
        oracle_met=obs['pass'], classification=category, disagreement=disagreement,
        disposition={'owner':obs['owner'],'reason':obs['reason'],'action':'retain for review'},
        **item['measurement'])
    record = {k: summary(v) for k,v in record.items()}
    store('comparisons.jsonl',record,append=True,budget=budget)
    if disagreement:
        store('disagreements.jsonl',record,append=True,budget=budget)
    budget.check(-1)
    if position is not None:
        finished.add((run,index))


@stop_on_error()
def execute(run, pool, workers, sources, warm):
    remaining(deadline)
    native = pool.submit(inspect,'native',run)
    parents = {}
    spool = []
    for start_index in range(0,len(inventory),2):
        scheduled = []
        for slot, t in enumerate(inventory[start_index:start_index+2]):
            g, target, method = t['graph'],t['target'],t['method']
            key = (g,target,method)
            binding = sources[g][0].get(target,sources[g][0])
            produce = t['family'] in (1,10)
            parent, ref = parents.get(key, ({},None))
            message = dict(run=run, trial=t, binding=binding, parent=parent, produce=produce)
            if produce:
                budget = budget_for(run, t)
                if method == 'D' and 'nodes' in binding:
                    budget.debit('nodes', binding['reserved_nodes'])
                if method == 'A':
                    message['nodes_left'] = budget.left['nodes']
            if t['mutation']=='arena':
                message['warm']=warm[g][0][target]
            if t['mutation']=='foreign-witness':
                message['helper']=parents[g,'H',method][0]
            if t['family']==10:
                message['helper']={'binding':sources[t['route']][0][target]}
            # Never issue the same byte balance twice. Independent keys can
            # overlap; the second method sees all first-method debits.
            shared = slot and t['order'][:-1] == inventory[start_index]['order'][:-1]
            with lock:
                remaining(deadline)
                job = None if shared else pool.submit(exchange, workers[slot], message)
                if job:
                    dispatched.add((run, start_index + slot))
            scheduled.append((job,key,ref,produce,parent,message))
        for job,key,ref,produce,parent,message in scheduled:
            if job is None:
                with lock:
                    remaining(deadline)
                    job = pool.submit(exchange, workers[1], message)
                    dispatched.add((run, start_index + 1))
            reply, measurement, err = job.result(timeout=remaining(deadline))
            index = len(spool)
            budget = budget_for(run, inventory[index])
            budget.check(1)
            g,target,method=key
            obs = reply['observation']
            if produce:
                parent = reply.pop('parent')
                backend_result=parent.get('backend')
                if backend_result:
                    nodes = backend_result['node_upper_bound']
                    if nodes > budget.left['nodes']:
                        parent.update(outcome='resource-limited', candidate=None, reason='nodes ceiling')
                    else:
                        budget.debit('nodes', nodes)
                    raw=store(f'{run}/backend/{index}.json',backend_result,budget=budget)
                    pending_backend.pop(measurement['pid'],None)
                ref=store(f'{run}/candidates/{index}.json', {**parent,'backend':raw if backend_result else 'not invoked'},budget=budget,meter='candidate')
                parents[key]=parent,ref
            injection = obs['outcome'] == 'backend injection'
            deficient = inventory[index]['family'] in (2,9)
            production = obs['outcome'] if injection or deficient else parent.get('outcome','not applicable')
            exhausted = production in ('resource-limited', 'timeout')
            if exhausted:
                obs.update(outcome=production, complete=False, reason=parent.get('reason', production),
                           observed=dict(production=production), **{'pass': False})
            sealed = store(f'{run}/spool/{index}.json',dict(trial=inventory[index],result=obs,production=summary(production),
                measurement=dict(measurement,stderr=err.decode(errors='backslashreplace')),
                parent=ref,authority=sources[g][1]),budget=budget,meter='candidate')
            store('attempts.jsonl',dict(run=run,plan=identity,attempt=index,obligation=inventory[index]['order'][:-1],
                trial=inventory[index],worker=index%2,record=sealed,origin='virtual' if inventory[index]['family']==12 else
                'retained' if g=='U' else 'new',seed=0,complete=summary(obs['complete']),outcome=summary(obs['outcome']),
                production=summary(production),phase='unreached' if g=='U' else 'observed',**measurement),append=True,budget=budget)
            candidate=parent.get('candidate')
            if inventory[index]['family']==12 or injection:
                candidate=None
            spool.append(dict(observation=obs,record=sealed,parent=ref or sealed,authority=sources[g][1],
                semantic=digest(encode(semantic(candidate))),production=production,
                present=bool(candidate) and obs['outcome']!='absent',measurement=measurement))
            budget.check(-1)
            if exhausted:
                # No native release or completion credit for the interrupted pair.
                compare(run,index,inventory[index],spool[-1],{g: ({},None)},None)
                raise RuntimeError(f"{production} at {run}/{index}: {excerpt(obs['reason'])}")
    baseline = native.result(timeout=remaining(deadline))
    indices = list(range(len(spool)))
    if run=='V':
        indices.reverse()
    for position,index in enumerate(indices):
        remaining(deadline)
        compare(run,index,inventory[index],spool[index],baseline,position)


def seal_inputs():
    hashes = {}
    for path in [exe,backend,bindings,*sorted(stage.rglob('*'))]:
        remaining(deadline)
        if path.is_file():
            hashes[str(path)]=digest(path.read_bytes())
    return hashes


identity=None
active_run=None
workers=[]
try:
    config = json.loads(bindings.read_bytes())
    remaining(deadline)
    identity=digest(encode([config,plan]))
    store('inventory.json',dict(plan=identity,inventory=inventory,runs=runs,limits=limits))
    if libc.prctl(36,1,0,0,0)!=0:  # PR_SET_CHILD_SUBREAPER
        raise RuntimeError('cannot enforce descendant reaping')
    if len({tuple(t['order'][:-1]) for t in inventory})>limits['obligations']:
        raise RuntimeError('inventory ceiling')
    if (not isinstance(config,dict) or not isinstance(config.get('inputs'),dict)
            or not all(isinstance(config.get(k),str) and config[k] for k in ('backend','sha256','backend_sha256'))):
        raise ValueError('invalid experiment bindings')
    backend = Path(config['backend'])
    hashes=seal_inputs()
    if config['sha256']!=hashes[str(exe)] or config['backend_sha256']!=hashes[str(backend)]:
        raise RuntimeError('executable drift')
    if {str(p.relative_to(stage)):hashes[str(p)] for p in stage.rglob('*') if p.is_file()}!=config['inputs']:
        raise RuntimeError('staging drift')
    remaining(deadline)
    active_run='W1'
    probe = subprocess.Popen([backend,'--version'],env={},start_new_session=True,
                             stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    try:
        version,probe_stderr=wait_for(probe.communicate, time.monotonic_ns()+5_000_000_000)
    finally:
        terminate(probe)
        reaped[-1]['role']='version'
    remaining(deadline)
    if probe.returncode or not version.startswith(b'Vampire 4.9 '):
        raise RuntimeError('backend pin')
    warm=inspect('project','W1')
    manifest=dict(plan,identity=identity,bindings=config,files=hashes,seed=0,start_utc_ns=started,
        version=version.decode(),probe_stderr=probe_stderr.decode(),env=env,backend_env={},
        arguments=[str(exe),'--experiment',str(stage),str(output),str(bindings)],runs=runs,
        commands={r:[[str(exe),'--x1-'+r,str(stage),g] for g in graphs] for r in ('project','native')},
        workers=['/usr/bin/prlimit','--as=268435456:268435456','--',str(exe),'--x1-worker',str(stage),str(backend)],
        solver=[str(backend),*plan['backend_args']],probe=[str(backend),'--version'],
        native_order=graphs,worker_memory=limits['memory']//2,backend_memory='inherited hard RLIMIT_AS',
        snapshots={g:ref for g,(_,ref) in warm.items()})
    store('manifest.json',manifest)
    with ThreadPoolExecutor(max_workers=3) as pool:
        for run in runs:
            active_run=run
            utc=time.time_ns()
            sources=warm if run in ('W1','W2') else inspect('project',run)
            for g in graphs:
                if semantic(sources[g][0])!=semantic(warm[g][0]):
                    raise RuntimeError(f'cold scoped correspondence failed: {run}/{excerpt(g)}')
            if run!='W2':
                workers=[start('worker',backend,output/run/f'worker{i}') for i in range(2)]
            execute(run,pool,workers,sources,warm)
            cleanup(run)
            exits=[]
            if run!='W1':
                exits=[child.returncode for child in workers]
                if any(exits):
                    raise RuntimeError(f'worker shutdown {exits}')
            store('runs.jsonl',dict(plan=identity,run=run,seed=0,workers=[w.pid for w in workers],
                start_utc_ns=utc,end_utc_ns=time.time_ns(),exit=exits or 'warm pair retained',
                attempts=len(inventory),artifacts='recorded'),append=True)
            active_run=None
    if hashes!=seal_inputs():
        raise RuntimeError('input drift during experiment')
    remaining(deadline)
except BaseException as exc:
    fail(exc)
finally:
    # The executor has drained, including any interrupted exchanges.
    cleanup_errors = row_errors = unwritten = 0
    # Keep the active owner on the last sweep if its facts are still pending.
    pending = active_run if live or reaped or waited or pending_backend else None
    for _ in range(2 if pending is not None else 1):
        try:
            cleanup(pending)
        except BaseException as exc:
            fail(exc)
            cleanup_errors += 1
        if not (live or reaped or waited or pending_backend):
            pending = None
    missing=[(run,i) for run in runs for i in range(len(inventory)) if (run,i) not in finished]
    try:
        # The compact keys resolve through inventory.json and exit.failures[0].
        # Reserve the longest order and status even for a short suffix.
        balance = limits['retained'] - used
        full_bound = compact_bound + max((json_size(dict(order=inventory[i]['order'],plan=identity))
                                          for _,i in missing), default=0)
        compact = len(missing)*full_bound + exit_bound > balance
        if len(missing)*compact_bound + exit_bound > balance:
            raise RuntimeError('terminal reserve exhausted')
        for run,i in missing:
            row = dict(run=run,attempt=i,status='incomplete' if (run,i) in dispatched else 'unreached',
                       failure=0,complete=False)
            before = used
            try:
                store('unreached.jsonl',row if compact else dict(row,order=inventory[i]['order'],plan=identity),
                      append=True,final=True)
            except BaseException as exc:
                fail(exc)
                row_errors += 1
                if used != before:  # Rollback failed. Do not append a duplicate.
                    unwritten += 1
                    continue
                try:
                    store('unreached.jsonl',row,append=True,final=True)
                except BaseException:
                    unwritten += 1
    except BaseException as exc:
        fail(exc)
        unwritten = len(missing)
    finally:
        cancelled_exit = RuntimeError('cancelled')
        expired_exit = TimeoutError('aggregate deadline')
        retry = True
        while True:
            if not failures:
                if cancelled or stop.is_set():
                    fail(cancelled_exit)
                elif time.monotonic_ns() >= deadline:
                    fail(expired_exit)
            decision = dict(start_utc_ns=started,end_utc_ns=time.time_ns(),started=True,exit=int(bool(failures)),
                failures=[f'{kind}({detail!r})' for kind,detail in failures],measured=len(finished),
                missing=len(missing),retained_before_exit=used,cleanup_errors=cleanup_errors,
                row_errors=row_errors,unwritten=unwritten,
                artifact_complete=not failures and not missing,review='independent N1 pending',
                limitations=['no authentication or admission','no exact-CNF witness checker','Formal #133 blocked','C4 HOLD'])
            if failures and cancelled:
                decision['cancelled'] = True
            before = used
            try:
                store('exit.json',decision,final=True)
                break
            except BaseException as exc:
                # A new cancellation fact or expiry invalidates the proposal
                # independently of the one unchanged-charge storage retry.
                if used != before:
                    raise
                if exc is not cancelled_exit and exc is not expired_exit:
                    if not retry:
                        raise
                    retry = False
                fail(exc)
sys.exit(int(bool(failures)))
