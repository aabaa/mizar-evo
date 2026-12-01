#!/usr/bin/env python3
"""Opt-in PERF-A08 statement inference measurements, with no extra dependencies.

python3 tests/perf_inference.py /tmp/perf-a08 [--smoke]
python3 tests/perf_inference.py /tmp/perf-d12 --checked-replay
Output must be new and outside the repository. Build the exact release library
benchmark, then preflight and repeat fresh processes. Repeated rows use fresh
application owners, not retained solver state. OS caches are uncontrolled.
"""
import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import platform
import re
import shutil
import signal
import subprocess
import sys
import time


TEST = ('runner::proof_verification::term_proof_tests::statement_inference_benchmark::'
        'statement_inference_benchmark')
INTERFACES_TEST = TEST.rsplit('::', 1)[0] + '::persistent_atp_interfaces_readiness'


def percentiles(values):
    ordered = sorted(values)
    # Nearest-rank empirical quantiles; singleton smoke quantiles are identical.
    return {f'p{p}': ordered[max(0, math.ceil(len(ordered) * p / 100) - 1)] for p in (50, 95, 99)}


def collect_interfaces(args, root, out, env, target, initial, diff, requested_e, requested_server,
                       requested_vampire, save, git, run):
    """Private, opt-in comparison; every E invocation runs in validated isolation."""
    def executable(requested, fallback):
        path = Path(requested or shutil.which(fallback) or '')
        if not path.is_file() or not os.access(path, os.X_OK):
            raise RuntimeError(f'{fallback} executable required: {requested}')
        return path.resolve()

    e = executable(args.eprover or requested_e, 'eprover')
    server = executable(args.e_server or requested_server, 'e_deduction_server')
    bwrap = executable(args.bwrap, 'bwrap')
    source = (args.e_source or e.parent.parent).resolve()
    pin = 'f2fdf7577243e03bc6f2eaec3d8d9630e6cb881d'
    source_revision = subprocess.check_output(['git', '-C', str(source), 'rev-parse', 'HEAD'], text=True).strip()
    if source_revision != pin:
        raise RuntimeError(f'E source must be pinned to {pin}; got {source_revision}')
    source_diff = subprocess.check_output(['git', '-C', str(source), 'diff', 'HEAD', '--binary', '--no-ext-diff'])
    (out / 'e-source.diff').write_bytes(source_diff)
    if source_diff:
        raise RuntimeError('pinned E source has unreviewed changes; see e-source.diff')
    shutil.copyfile(source / 'COPYING', out / 'e-COPYING')
    common = Path(git('rev-parse', '--git-common-dir').decode().strip())
    common = common if common.is_absolute() else root / common
    candidates = [args.vampire or requested_vampire] if args.vampire or requested_vampire else []
    candidates += [root / '.tools/provers/vampire-4.9/vampire',
                   common.resolve().parent / '.tools/provers/vampire-4.9/vampire']
    vampire = next((Path(path).resolve() for path in candidates
                    if Path(path).is_file() and os.access(path, os.X_OK)), None)
    if (args.vampire or requested_vampire) and vampire != Path(args.vampire or requested_vampire).resolve():
        raise RuntimeError('explicit Vampire path is not executable')
    env.update(MIZAR_PERF_D10_E=str(e), MIZAR_PERF_D10_E_SERVER=str(server))
    if vampire:
        env['MIZAR_PERF_A08_VAMPIRE'] = str(vampire)
    wrapper = [str(bwrap), '--unshare-net', '--unshare-pid', '--ro-bind', '/', '/', '--dev-bind', '/dev', '/dev',
               '--proc', '/proc', '--bind', '/tmp', '/tmp', '--die-with-parent', '--new-session', '--']
    probe = ('import json,os,sys; actual={n:os.readlink("/proc/self/ns/"+n) for n in ("net","pid")}; '
             'assert all(actual[n]!=v for n,v in json.loads(sys.argv[1]).items()); print(json.dumps(actual))')
    namespaces = {name: os.readlink('/proc/self/ns/' + name) for name in ['net', 'pid']}
    isolation = run('isolation', [sys.executable, '-c', probe, json.dumps(namespaces)],
                    'validate private network and PID namespaces before any E execution', resource_prefix=wrapper)
    versions = {}
    for name, path in [('eprover', e), ('e_deduction_server', server), *([('vampire', vampire)] if vampire else [])]:
        versions[name] = run(f'version-{name}', [str(path), '--version'], 'excluded backend version probe',
                             resource_prefix=wrapper)
    backends = [dict(name=name, path=str(path), sha256=hashlib.sha256(path.read_bytes()).hexdigest(),
                    version=versions[name],
                    availability='available; acceptance and measured routes recorded separately')
                for name, path in [('eprover', e), ('e_deduction_server', server),
                                   *([('vampire', vampire)] if vampire else [])]]
    if not vampire:
        backends.append(dict(name='vampire', availability='unavailable for measurement'))
    limits = [
        'tiny A08 native equality only; faithful MML and broader logic/rewriting/arithmetic/difficult contexts unavailable',
        'process-first is not OS-cache cold; host load uncontrolled; repeated native routes recreate owners',
        'E server retains parsed premises and forks isolated searches; it does not retain saturation state',
        'E CLI auto and server fixed portfolio use different search/memory profiles; their ratio does not isolate residency',
        'fresh-server versus retained-server is the matched fixed-plan residency control',
        'E version probes run once per fixture process; guarded Vampire probes per call; no exclusive probe/startup inference',
        'owner preparation, translation and encoding repeat per attempt; only parsed E premises are reused',
        'native equality encodes a conjecture with no axiom records; nonempty premise retention is raw FOF control only',
        'Vampire 4.9 experimental --interactive on exists; asynchronous unframed lifecycle was not evaluated',
        'E/Vampire shared-library ABI is unestablished; this fixture does not evaluate a library or shared-memory route',
        'transport/search timing is inclusive; exclusive startup/IPC/search/extraction intervals unavailable',
        'conditional phases count actual calls; missing phases are unavailable, not zero',
        'GNU time runs inside isolation: CPU/RSS cover fixture and reaped descendants, including setup/controls/checks',
        'orphaned E search workers reaped by namespace init are excluded; full-tree CPU/RSS unavailable; RSS is not a sum',
        'lifecycle controls are correctness checks outside row latency intervals and are not solver timeout measurements',
        'unknown statuses use controlled parser inputs; raw FOF premise/goal edit controls are not native candidate coverage',
        'resident experiment is private and opt-in; default routing and architecture are unchanged']
    save('availability.json', dict(backends=backends, limits=limits))
    save('method.json', dict(mode='PERF-D10', revision=git('rev-parse', 'HEAD').decode().strip(),
         dirty_status=git('status', '--porcelain').decode(), source_sha256=initial['sha256'],
         diff_sha256=hashlib.sha256(diff).hexdigest(), collector_sha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
         e_source=dict(path=str(source), revision=source_revision, diff_sha256=hashlib.sha256(source_diff).hexdigest(),
                       license='GPL/LGPL alternatives; source COPYING saved; no upstream code copied or linked'),
         interface_commands=dict(
             e_isolated=['timeout', '--kill-after=1', '4', 'prlimit', '--as=536870912', '--', str(e),
                         '--auto', '--cpu-limit=2', '--memory-limit=256', '--tstp-format', '--proof-object', '-'],
             e_server=['prlimit', '--as=536870912', '--', str(server), str(e), '-p', '<ephemeral-port>', '-w', '2'],
             transport='one loopback TCP connection per dedicated server process group; TCP_NODELAY enabled'),
         wrapper=wrapper, isolation_namespaces=json.loads(isolation), parent_namespaces=namespaces,
         deadline_seconds=args.deadline_seconds, build_deadline_seconds=None,
         deadline_cleanup='kill process group, reap; bwrap die-with-parent and PID namespace',
         environment={key: value for key, value in env.items() if key.startswith('MIZAR_PERF_') or key in
                      ['CARGO_TARGET_DIR', 'CARGO_BUILD_JOBS', 'LC_ALL', 'RUSTFLAGS', 'CARGO_ENCODED_RUSTFLAGS', 'RUSTUP_TOOLCHAIN']},
         fixture_overrides={'MIZAR_PERF_D10_ISOLATED_NETWORK': '1'},
         rustc=subprocess.check_output(['rustc', '-Vv'], cwd=root, text=True),
         cargo=subprocess.check_output(['cargo', '-V'], cwd=root, text=True), python=sys.version,
         host=platform.uname()._asdict(), cpu_count=os.cpu_count(), jobs=4, test_threads=1, target=str(target),
         smoke=args.smoke, iterations=1 if args.smoke else args.iterations,
         repetitions=1 if args.smoke else args.repetitions, quantiles='empirical nearest rank', limits=limits))
    build = run('build', ['cargo', 'test', '--release', '--locked', '-p', 'mizar-test', '--lib', '--no-run',
                         '--message-format=json'], 'release library test compilation; excluded from runtime')
    artifacts = [message['executable'] for line in build.splitlines()
                 if (message := json.loads(line)).get('reason') == 'compiler-artifact' and message.get('executable')
                 and message['target']['name'] == 'mizar_test' and message.get('profile', {}).get('test')]
    if len(artifacts) != 1:
        raise RuntimeError(f'expected one mizar-test library test artifact: {artifacts}')
    original = Path(artifacts[0])
    executable_hash = hashlib.sha256(original.read_bytes()).hexdigest()
    binary = str(out / 'interface-test')
    shutil.copy2(original, binary)
    if hashlib.sha256(Path(binary).read_bytes()).hexdigest() != executable_hash:
        raise RuntimeError('test executable changed while being copied')
    save('test-executable.json', dict(build_path=str(original), executed_path=binary, sha256=executable_hash))
    listed = run('selection', [binary, '--exact', INTERFACES_TEST, '--list'], 'exact test selection')
    if [line for line in listed.splitlines() if line.endswith(': test')] != [f'{INTERFACES_TEST}: test']:
        raise RuntimeError('exact interface selection did not yield one expected test')
    expected = {'direct', 'finder_sufficient', 'e_isolated', 'e_server_fresh', 'e_resident', 'e_resident_exhausted'}
    if vampire:
        expected.add('vampire')
    identities = ['source_sha256', 'context_identity', 'target_identity', 'allowed_premises', 'vc_ids',
                  'formula_identity', 'encoded_problem_hash', 'policy']
    rows, controls, signatures = [], [], None
    for sample in range(-1, 1 if args.smoke else args.repetitions):
        iterations = 1 if sample < 0 or args.smoke else args.iterations
        label = 'preflight' if sample < 0 else f'sample-{sample}'
        output = run(label, [binary, '--exact', INTERFACES_TEST, '--nocapture', '--test-threads=1'],
                     'fresh process; native/fresh-server owners repeated; resident parsed premises retained',
                     {'MIZAR_PERF_D10_ITERATIONS': str(iterations), 'MIZAR_PERF_D10_ISOLATED_NETWORK': '1'},
                     resource_prefix=wrapper)
        if not re.search(r'test result: ok\. 1 passed; 0 failed;', output):
            raise RuntimeError('interface benchmark must report exactly one passed test')
        current, seen, process_controls = [], set(), []
        for line in output.splitlines():
            if 'PERF_D10_CONTROL:' in line:
                process_controls.append(json.loads(line.partition('PERF_D10_CONTROL:')[2]))
            _, marker, payload = line.partition('PERF_D10_ROW:')
            if not marker:
                continue
            row = json.loads(payload)
            required = set(identities) | {'case', 'variant', 'iteration', 'route', 'outcome', 'candidate_count',
                                         'accepted_count', 'anchors', 'finder_limits', 'phase_ns', 'total_ns'}
            if not required <= row.keys():
                raise RuntimeError(f'incomplete interface row: {required - row.keys()}')
            key = (row['route'], row['iteration'])
            if key in seen or row['route'] not in expected or not 0 <= row['iteration'] < iterations:
                raise RuntimeError(f'duplicate or invalid interface iteration: {key}')
            seen.add(key)
            if row['total_ns'] <= 0 or any(value < 0 for value in row['phase_ns'].values()):
                raise RuntimeError('nonpositive total or negative phase timing')
            if row['accepted_count'] != (0 if row['route'] == 'e_resident_exhausted' else 1):
                raise RuntimeError(f'interface independent acceptance failed: {key}')
            if row['route'] == 'e_resident_exhausted' and row['outcome'] != 'resource_exhausted':
                raise RuntimeError('exhausted route changed its nonaccepted outcome')
            if row['route'].startswith('e_') and not {'encoded_input', 'encoded_metadata_hash', 'encoded_target_binding',
                    'e_output', 'e_context_action', 'backend_status', 'backend_observed_result', 'backend_limits',
                    'e_plan', 'e_command'} <= row.keys():
                raise RuntimeError('E row lacks exact input, output, binding or plan')
            if row['route'].startswith('e_') and (row['backend_observed_result'] != 'Unsat' or
                    row['backend_status'] != ('ResourceExhausted' if row['route'] == 'e_resident_exhausted' else 'Proved')):
                raise RuntimeError('E backend status differs from observation and candidate availability')
            if row['route'].startswith('e_') and row['route'] != 'e_isolated' and 'e_session_generation' not in row:
                raise RuntimeError('E server row lacks its session generation')
            if row['route'] == 'e_resident' and row['iteration'] > 0 and row['e_context_action'] != 'reused':
                raise RuntimeError('resident repeat did not retain the prior parsed-premise session')
            row.update(sample=sample, process_label=label, state='process_first' if row['iteration'] == 0 else
                       'retained_premises' if row['route'] == 'e_resident' else 'fresh_owner_repeat')
            current.append(row)
        if seen != {(route, iteration) for route in expected for iteration in range(iterations)}:
            raise RuntimeError('missing interface rows or per-route iterations')
        if len(process_controls) != 1:
            raise RuntimeError('expected exactly one lifecycle control summary')
        control = process_controls[0]
        if not {'context_edits', 'unknown_output', 'unsupported_source', 'exhausted', 'ipc_deadline',
                'cancellation', 'crash', 'reset', 'recovery'} <= control.keys():
            raise RuntimeError('incomplete lifecycle controls')
        if any(control[name] is not True for name in ['unknown_output', 'unsupported_source', 'exhausted', 'reset', 'recovery']):
            raise RuntimeError('nonpassing lifecycle control')
        if not {'comment', 'name', 'symbol', 'policy'} <= control['context_edits'].keys():
            raise RuntimeError('incomplete context edit controls')
        if control['context_edits']['policy']['accepted_count'] != 0:
            raise RuntimeError('policy edit published a candidate')
        if any(control['context_edits'][name]['accepted_count'] != 1 for name in ['comment', 'name', 'symbol']):
            raise RuntimeError('context edit did not recover independent acceptance')
        protocol = control.get('protocol_edits', {})
        if protocol.get('kind') != 'raw_fof_transport_only' or protocol.get('positive_unsat') is not True:
            raise RuntimeError('missing positive setup for raw FOF context controls')
        for name in ['premise_removed', 'goal_changed']:
            if (protocol[name].get('stale_refused') is not True or protocol[name]['unsat'] is not False
                    or protocol[name]['candidate_count'] or protocol[name]['accepted_count']):
                raise RuntimeError(f'{name} retained stale premises or published native evidence')
        for name in ['ipc_deadline', 'cancellation', 'crash']:
            if control[name]['accepted_count'] != 0 or control[name]['candidate_count'] != 0:
                raise RuntimeError(f'{name} published a candidate')
            if control[name]['outcome'] != ('cancelled' if name == 'cancellation' else 'backend_transport_failure'):
                raise RuntimeError(f'{name} changed its terminal outcome')
            if not 0 <= control[name]['elapsed_ms'] < 2000:
                raise RuntimeError(f'{name} cleanup exceeded the fixture deadline')
        controls.append(dict(sample=sample, process_label=label, controls=control, measurement=False))
        for iteration in range(iterations):
            matched = [row for row in current if row['iteration'] == iteration]
            direct = next(row for row in matched if row['route'] == 'direct')
            if any(any(row[field] != direct[field] for field in identities) for row in matched):
                raise RuntimeError('matched route input/context/plan identity differs')
            e_rows = [row for row in matched if row['route'].startswith('e_')]
            if any(len({json.dumps(row[field], sort_keys=True) for row in e_rows}) != 1
                   for field in ['encoded_input', 'encoded_metadata_hash', 'encoded_target_binding']):
                raise RuntimeError('E CLI/server exact encoded inputs differ')
            server_rows = [row for row in e_rows if row['route'] in {'e_server_fresh', 'e_resident'}]
            if any(len({json.dumps(row[field], sort_keys=True) for row in server_rows}) != 1
                   for field in ['e_plan', 'backend_limits']):
                raise RuntimeError('fresh and retained server plans or limits differ')
        signature = [{field: row[field] for field in [*identities, 'route', 'outcome', 'accepted_count']}
                     for row in current if row['iteration'] == 0]
        if signatures is not None and signature != signatures:
            raise RuntimeError('fresh processes changed workload identity or acceptance')
        signatures = signature
        rows.extend(current)
        save('rows.json', rows)
        save('controls.json', controls)
    measured = [row for row in rows if row['sample'] >= 0]
    distributions = []
    for route, state in sorted({(row['route'], row['state']) for row in measured}):
        selected = [row for row in measured if (row['route'], row['state']) == (route, state)]
        accepted, total = sum(row['accepted_count'] for row in selected), sum(row['total_ns'] for row in selected)
        phases = sorted({phase for row in selected for phase in row['phase_ns']})
        distributions.append(dict(route=route, state=state, attempts=len(selected), accepted=accepted,
             accepted_fraction=accepted / len(selected), accepted_per_second=accepted * 1e9 / total,
             candidates=sum(row['candidate_count'] for row in selected),
             outcomes={outcome: sum(row['outcome'] == outcome for row in selected)
                       for outcome in sorted({row['outcome'] for row in selected})},
             total_ns=percentiles([row['total_ns'] for row in selected]),
             phase_ns={phase: percentiles([row['phase_ns'][phase] for row in selected if phase in row['phase_ns']])
                       for phase in phases}, phase_invocations={phase: sum(phase in row['phase_ns'] for row in selected)
                                                               for phase in phases}))
    save('distributions.json', distributions)
    save('route-throughput.json', [dict(route=route, attempts=len(selected),
         accepted=sum(row['accepted_count'] for row in selected),
         accepted_per_second=sum(row['accepted_count'] for row in selected) * 1e9 / sum(row['total_ns'] for row in selected),
         total_ns=sum(row['total_ns'] for row in selected),
         outcomes={outcome: sum(row['outcome'] == outcome for row in selected)
                   for outcome in sorted({row['outcome'] for row in selected})})
         for route in sorted(expected) if (selected := [row for row in measured if row['route'] == route])])
    save('matched-success.json', [dict(sample=row['sample'], iteration=row['iteration'], route=row['route'],
         direct_accepted=1, compared_accepted=row['accepted_count'], overlap=row['accepted_count'], marginal=0)
         for row in measured if row['route'] != 'direct'])
    save('conclusions.json', dict(ranked_measured_routes=sorted(distributions, key=lambda row: row['total_ns']['p50']),
         throughput='independently accepted proofs / all attempt time, including exhausted attempts; process resources separate',
         ranking_scope='inclusive API intervals; do not sum overlapping phases or attribute CLI/server ratio purely to residency',
         recommendation='retain isolated default; private parsed-premise residency requires broader faithful context evaluation', limits=limits))
    final_revision = subprocess.check_output(['git', '-C', str(source), 'rev-parse', 'HEAD'], text=True).strip()
    final_diff = subprocess.check_output(['git', '-C', str(source), 'diff', 'HEAD', '--binary', '--no-ext-diff'])
    if source_revision != final_revision or source_diff != final_diff:
        raise RuntimeError('E source changed during measurement; evidence invalid')
    if any(hashlib.sha256(Path(backend['path']).read_bytes()).hexdigest() != backend['sha256']
           for backend in backends if 'path' in backend):
        raise RuntimeError('backend executable changed during measurement; evidence invalid')
    if hashlib.sha256(Path(binary).read_bytes()).hexdigest() != executable_hash:
        raise RuntimeError('test executable changed during measurement; evidence invalid')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    parser.add_argument('--target-dir', type=Path)
    parser.add_argument('--iterations', type=int, default=20)
    parser.add_argument('--repetitions', type=int, default=3)
    parser.add_argument('--smoke', action='store_true')
    parser.add_argument('--atp-interfaces', action='store_true', help='opt-in PERF-D10 matched interface measurements')
    parser.add_argument('--checked-replay', action='store_true', help='PERF-D12 discovery versus checked replay')
    parser.add_argument('--eprover', type=Path)
    parser.add_argument('--e-server', type=Path)
    parser.add_argument('--e-source', type=Path)
    parser.add_argument('--vampire', type=Path)
    parser.add_argument('--bwrap', type=Path)
    parser.add_argument('--deadline-seconds', type=float, default=180)
    args = parser.parse_args()
    if args.atp_interfaces and args.checked_replay:
        parser.error('select one measurement mode')
    benchmark = TEST.rsplit('::', 1)[0] + '::checked_evidence_replay_benchmark' if args.checked_replay else TEST
    root = Path(__file__).resolve().parents[1]
    out = args.output.resolve()
    if (out.is_relative_to(root) or args.iterations < 1 or args.repetitions < 1
            or args.deadline_seconds <= 0 or not math.isfinite(args.deadline_seconds)):
        parser.error('new output outside repository and positive iterations/repetitions required')
    out.mkdir(parents=True, exist_ok=False)
    target = (args.target_dir or Path(os.environ.get('CARGO_TARGET_DIR', root / 'target'))).resolve()
    env = dict(os.environ, CARGO_BUILD_JOBS='4', CARGO_TARGET_DIR=str(target), LC_ALL='C')
    sanitized = [key for key in env if key.startswith('MIZAR_PERF_') or key == 'MIZAR_FRONTEND_PHASE_TIMINGS']
    requested_vampire = env.get('MIZAR_PERF_A08_VAMPIRE')
    requested_e = env.get('MIZAR_PERF_D10_E')
    requested_server = env.get('MIZAR_PERF_D10_E_SERVER')
    for key in sanitized:
        env.pop(key)
    records, rows = [], []

    def save(name, value):
        (out / name).write_text(json.dumps(value, indent=2) + '\n')

    def git(*arguments):
        return subprocess.check_output(['git', *arguments], cwd=root)

    def state():
        paths = sorted(set(git('ls-files', '-z', '--cached', '--others', '--exclude-standard').split(b'\0')) - {b''})
        inventory = []
        for raw in paths:
            path = root / os.fsdecode(raw)
            exists = path.exists() or path.is_symlink()
            content = os.fsencode(os.readlink(path)) if path.is_symlink() else path.read_bytes() if path.is_file() else b''
            inventory.append(dict(path=os.fsdecode(raw), exists=exists,
                                  mode=path.lstat().st_mode if exists else None,
                                  sha256=hashlib.sha256(content).hexdigest()))
        return dict(sha256=hashlib.sha256(json.dumps(inventory, sort_keys=True).encode()).hexdigest(), files=inventory)

    def run(label, command, interval, overrides=None, resource_prefix=()):
        record = dict(label=label, command=[*resource_prefix, *command], interval=interval, environment_overrides=overrides or {},
                      utc_started=time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime()), load_before=os.getloadavg())
        started = time.monotonic()
        with (out / f'{label}.stdout').open('w') as stdout, (out / f'{label}.stderr').open('w') as stderr:
            timed = [*resource_prefix, '/usr/bin/time', '-v', '-o', str(out / f'{label}.resources'), *command]
            if args.atp_interfaces:
                deadline = None if label == 'build' else args.deadline_seconds
                record['deadline_seconds'] = deadline
                process = subprocess.Popen(timed, cwd=root, env=dict(env, **(overrides or {})),
                                           stdout=stdout, stderr=stderr, start_new_session=True)
                try:
                    result = subprocess.CompletedProcess(timed, process.wait(timeout=deadline))
                except BaseException:
                    try:
                        os.killpg(process.pid, signal.SIGKILL)
                    except ProcessLookupError:
                        pass
                    process.wait()
                    record.update(exit_code=process.returncode, wall_seconds=time.monotonic() - started,
                                  error='deadline or caller interruption; process group killed and reaped')
                    records.append(record)
                    save('commands.json', records)
                    raise
            else:
                result = subprocess.run(timed, cwd=root, env=dict(env, **(overrides or {})), stdout=stdout, stderr=stderr)
        record.update(exit_code=result.returncode, wall_seconds=time.monotonic() - started, load_after=os.getloadavg())
        for line in (out / f'{label}.resources').read_text().splitlines():
            for key, field in [('User time (seconds):', 'user_seconds'), ('System time (seconds):', 'system_seconds'),
                               ('Maximum resident set size (kbytes):', 'peak_rss_kbytes')]:
                if line.strip().startswith(key):
                    record[field] = float(line.split(':', 1)[1])
        records.append(record)
        save('commands.json', records)
        print(json.dumps(record), flush=True)
        if result.returncode:
            raise RuntimeError(f'{label} exited {result.returncode}; see {out}')
        return (out / f'{label}.stdout').read_text()

    initial = state()
    save('source-state.json', initial)
    diff = git('diff', 'HEAD', '--binary', '--no-ext-diff')
    (out / 'source.diff').write_bytes(diff)
    (out / 'untracked.txt').write_bytes(git('ls-files', '--others', '--exclude-standard'))
    shutil.copyfile(__file__, out / 'collector.py')
    try:
        if args.atp_interfaces:
            collect_interfaces(args, root, out, env, target, initial, diff, requested_e, requested_server,
                               requested_vampire, save, git, run)
            return
        common = Path(git('rev-parse', '--git-common-dir').decode().strip())
        if not common.is_absolute():
            common = root / common
        pinned = Path('.tools/provers/vampire-4.9/vampire')
        candidates = [Path(requested_vampire)] if requested_vampire else []
        candidates += [root / pinned, common.resolve().parent / pinned]
        vampire = next((path.resolve() for path in candidates if path.is_file() and os.access(path, os.X_OK)), None)
        if requested_vampire and vampire != Path(requested_vampire).resolve():
            raise RuntimeError('explicit MIZAR_PERF_A08_VAMPIRE is not executable')
        if vampire:
            env['MIZAR_PERF_A08_VAMPIRE'] = str(vampire)
        backends = []
        for name in ([] if args.checked_replay else ['vampire', 'eprover', 'z3', 'cvc5']):
            paths = {str(Path(path).resolve()) for path in [shutil.which(name)] if path}
            if name == 'vampire' and vampire:
                paths.add(str(vampire))
            for path in sorted(paths):
                try:
                    probe = subprocess.run([path, '--version' if name != 'z3' else '-version'], cwd=root,
                                           env=env, capture_output=True, text=True, timeout=5)
                    version = dict(exit_code=probe.returncode, stdout=probe.stdout, stderr=probe.stderr)
                except (OSError, subprocess.TimeoutExpired) as error:
                    version = dict(error=str(error))
                backends.append(dict(name=name, path=path, sha256=hashlib.sha256(Path(path).read_bytes()).hexdigest(),
                                     availability='available-not-measured', version=version))
            if not paths:
                backends.append(dict(name=name, availability='unavailable'))
        mml_paths = sorted(entry['path'] for entry in initial['files']
                           if 'mml' in Path(entry['path']).parts or entry['path'].lower().endswith('.miz')
                           and 'mml' in Path(entry['path']).name.lower())
        availability = dict(backends=backends, mml_repository_paths=mml_paths,
             mml_context_fidelity='unavailable: no faithful imported premise/context producer in this benchmark',
             prototype='ATPK-BENCHMARK is a blocked theorem re-proving design, not an executable comparator')
        save('availability.json', availability)
        save('method.json', dict(mode='PERF-D12' if args.checked_replay else 'PERF-A08',
             revision=git('rev-parse', 'HEAD').decode().strip(),
             dirty_status=git('status', '--porcelain').decode(), source_sha256=initial['sha256'],
             diff_sha256=hashlib.sha256(diff).hexdigest(), collector_sha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
             rustc=subprocess.check_output(['rustc', '-Vv'], cwd=root, text=True),
             cargo=subprocess.check_output(['cargo', '-V'], cwd=root, text=True), python=sys.version,
             host=platform.uname()._asdict(), cpu_count=os.cpu_count(), jobs=4, test_threads=1, target=str(target),
             smoke=args.smoke, repetitions=1 if args.smoke else args.repetitions,
             iterations=1 if args.smoke else args.iterations, quantiles='empirical nearest rank',
             phase_quantiles='actual invocations only; phase_invocations reports counts',
             sanitized_environment_names=sanitized,
             environment={key: env.get(key) for key in ['RUSTFLAGS', 'CARGO_ENCODED_RUSTFLAGS', 'RUSTDOCFLAGS',
                 'RUSTC', 'RUSTDOC', 'RUSTC_WRAPPER', 'RUSTC_WORKSPACE_WRAPPER', 'RUSTUP_TOOLCHAIN',
                 'CARGO_BUILD_TARGET', 'CARGO_PROFILE_RELEASE_DEBUG', 'CARGO_INCREMENTAL', 'CARGO_TARGET_DIR',
                 'CARGO_BUILD_JOBS', 'LC_ALL', 'MIZAR_PERF_A08_VAMPIRE']},
             limits=([
                     'tiny genuine native reflexivity only; broader/MML contexts unavailable',
                     'replay avoids ATP/name discovery; Kernel checking still performs trusted SAT re-search',
                     'C03 counters are observable; internal name-generation timing/count is unavailable here',
                     'buffered temporary wire write/read without fsync is not Artifact publication or E03/E05 compressed-witness I/O',
                     'discovery includes wire production; exclusive evidence encoding is unavailable',
                     'phases are actual calls, inclusive where named; missing intervals are unavailable, not zero',
                     'reconstruction includes independently rebuilt source owners, VC/discharge and encoding',
                     'total includes assertions and row metadata; setup is excluded only for memory replay',
                     'fresh processes are not OS-cache cold; repeats retain no solver state; host load uncontrolled',
                     'GNU time CPU/RSS include fixture setup and checks; RSS is high-water, not sum',
                     'D07 certificate migration and production routing remain deferred'] if args.checked_replay else [
                     'fresh processes are process-first, not OS-cache cold; host load uncontrolled',
                     'warm iterations recreate application owners, not retained solver state',
                     'GNU time CPU/RSS include fixture setup, assertions and independent checks; RSS is tree high-water, not sum',
                     'handoff/translation APIs replay discharge; checking APIs regenerate lower/VC/encoding work; intervals are inclusive API costs, not exclusive logical phases',
                     'exclusive solver/IPC/process, extraction/replay splits and actual parallel execution unavailable',
                     'logic, rewriting, arithmetic, difficult and faithful MML context classes unavailable',
                     'source preparation includes fixture mktemp process/disk I/O, frontend/check/resolver and cleanup',
                     'total intervals include metadata formatting, oracle/assertion checks and regenerated Proof wrappers; JSON printing excluded',
                     'algorithm selected-VC acceptance is not whole-algorithm acceptance; seed/deferred fields retained',
                     'tiny native workloads do not establish MML source compatibility or a production routing policy'])))
        build = run('build', ['cargo', 'test', '--release', '--locked', '-p', 'mizar-test', '--lib', '--no-run',
                             '--message-format=json'], 'release library test compilation; excluded from runtime')
        artifacts = [message['executable'] for line in build.splitlines()
                     if (message := json.loads(line)).get('reason') == 'compiler-artifact'
                     and message.get('executable') and message['target']['name'] == 'mizar_test'
                     and message.get('profile', {}).get('test')]
        if len(artifacts) != 1:
            raise RuntimeError(f'expected one mizar-test library test artifact: {artifacts}')
        binary = artifacts[0]
        listed = run('selection', [binary, '--exact', benchmark, '--list'], 'exact test selection')
        if [line for line in listed.splitlines() if line.endswith(': test')] != [f'{benchmark}: test']:
            raise RuntimeError('exact benchmark selection did not yield one expected test')
        expected = {('native_theorem_reflexivity', variant, route)
                    for variant in ['base', 'fresh_repeat', 'comment_edit']
                    for route in ['direct', 'finder_sufficient', 'finder_absent', 'finder_exhausted']}
        expected.update({('native_theorem_reflexivity', 'policy_rejected', 'direct'),
                         ('native_theorem_distinct_equality', 'base', 'prepare_unsupported'),
                         ('native_theorem_unsupported', 'open_declaration', 'prepare_unsupported')})
        expected.update(('native_algorithm_state', 'assert_removed', route) for route in
                        ['direct', 'search_sufficient', 'search_absent', 'search_exhausted', 'deferred_termination'])
        if vampire:
            expected.update(('native_theorem_reflexivity', 'base', route) for route in ['vampire', 'vampire_exhausted'])
        if args.checked_replay:
            expected = {('native_theorem_reflexivity', variant, route)
                        for variant in ['base', 'fresh_repeat', 'comment_edit']
                        for route in ['discovery', 'memory_replay', 'reconstructed_replay', 'file_replay']}
            expected.update(('native_theorem_reflexivity', 'base', route) for route in
                            ['changed_target', 'changed_context', 'changed_policy', 'changed_profile',
                             'changed_schema', 'corrupt', 'truncated', 'discovery_absent', 'discovery_exhausted'])
            expected.update(('c03_module_reuse', 'base', route) for route in
                            ['fresh', 'reuse', 'changed_fresh', 'changed_fallback'])
        signatures = None
        for sample in range(-1, 1 if args.smoke else args.repetitions):
            iterations = 1 if sample < 0 or args.smoke else args.iterations
            label = 'preflight' if sample < 0 else f'sample-{sample}'
            output = run(label, [binary, '--exact', benchmark, '--nocapture', '--test-threads=1'],
                         'fresh process; fresh owners per iteration; includes assertions',
                         {'MIZAR_PERF_D12_ITERATIONS' if args.checked_replay else 'MIZAR_PERF_A08_ITERATIONS': str(iterations)})
            if not re.search(r'test result: ok\. 1 passed; 0 failed;', output):
                raise RuntimeError('benchmark must report exactly one passed test')
            current, seen = [], set()
            for line in output.splitlines():
                _, marker, payload = line.partition('PERF_D12_ROW:' if args.checked_replay else 'PERF_A08_ROW:')
                if not marker:
                    continue
                row = json.loads(payload)
                required = {'case', 'variant', 'iteration', 'route', 'outcome', 'candidate_count', 'accepted_count',
                            'vc_ids', 'anchors', 'source_sha256', 'context_identity', 'target_identity',
                            'allowed_premises', 'policy', 'finder_limits', 'phase_ns', 'total_ns'}
                if not required <= row.keys():
                    raise RuntimeError(f'incomplete benchmark row: {required - row.keys()}')
                if args.checked_replay:
                    if not {'evidence_sha256', 'evidence_bytes', 'discovery_calls'} <= row.keys():
                        raise RuntimeError('incomplete replay identity/accounting')
                    if row['accepted_count'] != int(row['outcome'] == 'accepted'):
                        raise RuntimeError('replay acceptance/outcome mismatch')
                    positive = row['route'] in ['discovery', 'memory_replay', 'reconstructed_replay',
                                                'file_replay', 'fresh', 'reuse', 'changed_fresh', 'changed_fallback']
                    if row['accepted_count'] != int(positive):
                        raise RuntimeError('unexpected replay acceptance/refusal')
                    if row['case'] == 'native_theorem_reflexivity':
                        identities = {'generation_schema', 'vc_schema', 'kernel_profile', 'discharge_policy',
                                      'formula_identity', 'encoded_problem_hash', 'accepted_evidence_hash'}
                        if positive:
                            identities.update(['accepted_schema_versions', 'accepted_kernel_profiles'])
                        if not identities <= row.keys():
                            raise RuntimeError('incomplete native replay configuration/identity')
                        if (not isinstance(row['evidence_bytes'], int) or row['evidence_bytes'] <= 0
                                or not re.fullmatch('[0-9a-f]{64}', row['evidence_sha256'])):
                            raise RuntimeError('invalid retained evidence identity')
                    if row['case'] == 'c03_module_reuse':
                        counts = (0, 1) if row['route'] == 'reuse' else (1, 0)
                        if (row.get('fresh_count'), row.get('replayed_count')) != counts:
                            raise RuntimeError('C03 fresh/replay accounting differs')
                    if row['route'] in ['memory_replay', 'reconstructed_replay', 'file_replay'] and row['discovery_calls'] != 0:
                        raise RuntimeError('replay performed discovery')
                key = tuple(row[field] for field in ['case', 'variant', 'route', 'iteration'])
                if key in seen or not 0 <= row['iteration'] < iterations:
                    raise RuntimeError(f'duplicate or invalid iteration: {key}')
                seen.add(key)
                if row['total_ns'] <= 0 or any(value < 0 for value in row['phase_ns'].values()):
                    raise RuntimeError('nonpositive total or negative phase timing')
                row.update(sample=sample, process_label=label, state='process_first' if row['iteration'] == 0 else 'fresh_owner_repeat')
                current.append(row)
            groups = {(row['case'], row['variant'], row['route']) for row in current}
            if groups != expected:
                raise RuntimeError(f'benchmark group mismatch; missing={sorted(expected - groups)}, unexpected={sorted(groups - expected)}')
            if len(current) != len(expected) * iterations:
                raise RuntimeError('missing benchmark rows or per-group iterations')
            if args.checked_replay:
                for iteration in range(iterations):
                    for variant in ['base', 'fresh_repeat', 'comment_edit']:
                        matched = [row for row in current if row['iteration'] == iteration
                                   and row['variant'] == variant and row['route'] in
                                   ['discovery', 'memory_replay', 'reconstructed_replay', 'file_replay']]
                        fields = ['source_sha256', 'context_identity', 'target_identity', 'allowed_premises',
                                  'vc_ids', 'policy', 'evidence_sha256', 'evidence_bytes', 'generation_schema',
                                  'vc_schema', 'kernel_profile', 'accepted_schema_versions', 'accepted_kernel_profiles',
                                  'discharge_policy', 'formula_identity', 'encoded_problem_hash', 'accepted_evidence_hash']
                        if any(any(row[field] != matched[0][field] for field in fields) for row in matched):
                            raise RuntimeError('discovery/replay matched inputs or evidence differ')
            native = [{key: value for key, value in row.items() if key not in
                       {'phase_ns', 'total_ns', 'sample', 'process_label', 'iteration', 'state'}}
                      for row in current if row['iteration'] == 0 and 'backend_status' not in row]
            if signatures is not None and native != signatures:
                raise RuntimeError('fresh native processes changed semantics or workload identity')
            signatures = native
            rows.extend(current)
            save('rows.json', rows)
        measured = [row for row in rows if row['sample'] >= 0]
        if any(row['route'].startswith('vampire') and 'backend_status' in row for row in measured):
            for backend in backends:
                if backend.get('path') == str(vampire):
                    backend['availability'] = 'measured through guarded existing adapter; acceptance recorded separately'
        save('availability.json', availability)
        distributions = []
        for key in sorted({(row['case'], row['variant'], row['route'], row['state']) for row in measured}):
            selected = [row for row in measured if (row['case'], row['variant'], row['route'], row['state']) == key]
            accepted = sum(row['accepted_count'] for row in selected)
            total = sum(row['total_ns'] for row in selected)
            distributions.append(dict(zip(['case', 'variant', 'route', 'state'], key), attempts=len(selected),
                 outcomes={outcome: sum(row['outcome'] == outcome for row in selected) for outcome in sorted({row['outcome'] for row in selected})},
                 candidates=sum(row['candidate_count'] for row in selected), accepted=accepted,
                 accepted_per_second=accepted * 1e9 / total, total_ns=percentiles([row['total_ns'] for row in selected]),
                 phase_ns={phase: percentiles([row['phase_ns'][phase] for row in selected if phase in row['phase_ns']])
                           for phase in sorted({phase for row in selected for phase in row['phase_ns']})},
                 phase_invocations={phase: sum(phase in row['phase_ns'] for row in selected)
                                    for phase in sorted({phase for row in selected for phase in row['phase_ns']})}))
        save('distributions.json', distributions)
        routes = []
        for route in sorted({row['route'] for row in measured}):
            selected = [row for row in measured if row['route'] == route]
            routes.append(dict(route=route, attempts=len(selected), accepted=sum(row['accepted_count'] for row in selected),
                 candidates=sum(row['candidate_count'] for row in selected),
                 outcomes={outcome: sum(row['outcome'] == outcome for row in selected) for outcome in sorted({row['outcome'] for row in selected})},
                 total_ns=sum(row['total_ns'] for row in selected),
                 accepted_per_second=sum(row['accepted_count'] for row in selected) * 1e9 / sum(row['total_ns'] for row in selected)))
        save('route-throughput.json', routes)
        matches = []
        for sample, iteration in sorted({(row['sample'], row['iteration']) for row in measured}):
            selected = [row for row in measured if row['sample'] == sample and row['iteration'] == iteration
                        and row['case'] == 'native_theorem_reflexivity' and row['variant'] == 'base']
            direct = next((row for row in selected if row['route'] == 'direct'), None)
            for finder in [row for row in selected if (row['route'].startswith('finder_') or row['route'].startswith('vampire'))]:
                if not direct or any(direct[field] != finder[field] for field in ['source_sha256', 'context_identity', 'target_identity', 'allowed_premises', 'vc_ids']):
                    raise RuntimeError('direct/finder matched obligation identity differs')
                matches.append(dict(sample=sample, iteration=iteration, route=finder['route'],
                     direct_accepted=direct['accepted_count'], compared_accepted=finder['accepted_count'],
                     overlap=min(direct['accepted_count'], finder['accepted_count']),
                     marginal=max(0, finder['accepted_count'] - direct['accepted_count'])))
        save('matched-success.json', matches)
        if not args.checked_replay:
            save('conclusions.json', dict(ranked_measured_routes=sorted(distributions, key=lambda row: row['total_ns']['p50'], reverse=True),
                 ranking_scope='inclusive per-attempt medians include fixture process/I/O and oracle/assertion costs; overlapping phases cannot be summed',
                 throughput='accepted proofs / all attempt time, including open/rejected/exhausted attempts; build/process overhead separate',
                 backend_acceptance='backend status alone is not acceptance; accepted_count requires independent Proof checking',
                 unavailable=['faithful MML imported contexts', 'logic/rewriting/arithmetic/difficult distributions',
                              'parallel execution', 'exclusive solve/IPC/extraction/replay intervals', 'retained solver state'],
                 recommendation='D08: measure broader faithful contexts and matched native/backend successes before choosing a routing design'))
        else:
            save('conclusions.json', dict(
                ranked_measured_routes=sorted(distributions, key=lambda row: row['total_ns']['p50'], reverse=True),
                ranking_scope='inclusive row totals have different setup scopes; compare matched phases and identities',
                throughput='accepted checks / all row time including refused controls; not independent new theorems',
                unavailable=['faithful MML/broader statement distributions', 'D07 certificate-only replay',
                             'E03/E05 compressed witness I/O', 'exclusive discovery wire encoding', 'OS-cache coldness'],
                recommendation='retain existing authority; use measured reconstruction/check/I/O costs to scope later owner work'))
    finally:
        final = state()
        save('source-state-after.json', final)
        if initial != final:
            raise RuntimeError('source tree changed during measurement; evidence invalid')


if __name__ == '__main__':
    main()
