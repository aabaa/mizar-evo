#!/usr/bin/env python3
"""Opt-in PERF-A08 statement inference measurements, with no extra dependencies.

python3 tests/perf_inference.py /tmp/perf-a08 [--smoke]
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
import subprocess
import sys
import time


TEST = ('runner::proof_verification::term_proof_tests::statement_inference_benchmark::'
        'statement_inference_benchmark')


def percentiles(values):
    ordered = sorted(values)
    # Nearest-rank empirical quantiles; singleton smoke quantiles are identical.
    return {f'p{p}': ordered[max(0, math.ceil(len(ordered) * p / 100) - 1)] for p in (50, 95, 99)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    parser.add_argument('--target-dir', type=Path)
    parser.add_argument('--iterations', type=int, default=20)
    parser.add_argument('--repetitions', type=int, default=3)
    parser.add_argument('--smoke', action='store_true')
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    out = args.output.resolve()
    if out.is_relative_to(root) or args.iterations < 1 or args.repetitions < 1:
        parser.error('new output outside repository and positive iterations/repetitions required')
    out.mkdir(parents=True, exist_ok=False)
    target = (args.target_dir or Path(os.environ.get('CARGO_TARGET_DIR', root / 'target'))).resolve()
    env = dict(os.environ, CARGO_BUILD_JOBS='4', CARGO_TARGET_DIR=str(target), LC_ALL='C')
    sanitized = [key for key in env if key.startswith('MIZAR_PERF_') or key == 'MIZAR_FRONTEND_PHASE_TIMINGS']
    requested_vampire = env.get('MIZAR_PERF_A08_VAMPIRE')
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

    def run(label, command, interval, overrides=None):
        record = dict(label=label, command=command, interval=interval, environment_overrides=overrides or {},
                      utc_started=time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime()), load_before=os.getloadavg())
        started = time.monotonic()
        with (out / f'{label}.stdout').open('w') as stdout, (out / f'{label}.stderr').open('w') as stderr:
            result = subprocess.run(['/usr/bin/time', '-v', '-o', str(out / f'{label}.resources'), *command],
                                    cwd=root, env=dict(env, **(overrides or {})), stdout=stdout, stderr=stderr)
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
        for name in ['vampire', 'eprover', 'z3', 'cvc5']:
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
        save('method.json', dict(revision=git('rev-parse', 'HEAD').decode().strip(),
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
             limits=['fresh processes are process-first, not OS-cache cold; host load uncontrolled',
                     'warm iterations recreate application owners, not retained solver state',
                     'GNU time CPU/RSS include fixture setup, assertions and independent checks; RSS is tree high-water, not sum',
                     'handoff/translation APIs replay discharge; checking APIs regenerate lower/VC/encoding work; intervals are inclusive API costs, not exclusive logical phases',
                     'exclusive solver/IPC/process, extraction/replay splits and actual parallel execution unavailable',
                     'logic, rewriting, arithmetic, difficult and faithful MML context classes unavailable',
                     'source preparation includes fixture mktemp process/disk I/O, frontend/check/resolver and cleanup',
                     'total intervals include metadata formatting, oracle/assertion checks and regenerated Proof wrappers; JSON printing excluded',
                     'algorithm selected-VC acceptance is not whole-algorithm acceptance; seed/deferred fields retained',
                     'tiny native workloads do not establish MML source compatibility or a production routing policy']))
        build = run('build', ['cargo', 'test', '--release', '--locked', '-p', 'mizar-test', '--lib', '--no-run',
                             '--message-format=json'], 'release library test compilation; excluded from runtime')
        artifacts = [message['executable'] for line in build.splitlines()
                     if (message := json.loads(line)).get('reason') == 'compiler-artifact'
                     and message.get('executable') and message['target']['name'] == 'mizar_test'
                     and message.get('profile', {}).get('test')]
        if len(artifacts) != 1:
            raise RuntimeError(f'expected one mizar-test library test artifact: {artifacts}')
        binary = artifacts[0]
        listed = run('selection', [binary, '--exact', TEST, '--list'], 'exact test selection')
        if [line for line in listed.splitlines() if line.endswith(': test')] != [f'{TEST}: test']:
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
        signatures = None
        for sample in range(-1, 1 if args.smoke else args.repetitions):
            iterations = 1 if sample < 0 or args.smoke else args.iterations
            label = 'preflight' if sample < 0 else f'sample-{sample}'
            output = run(label, [binary, '--exact', TEST, '--nocapture', '--test-threads=1'],
                         'fresh process; fresh owners per iteration; includes assertions',
                         {'MIZAR_PERF_A08_ITERATIONS': str(iterations)})
            if not re.search(r'test result: ok\. 1 passed; 0 failed;', output):
                raise RuntimeError('benchmark must report exactly one passed test')
            current, seen = [], set()
            for line in output.splitlines():
                _, marker, payload = line.partition('PERF_A08_ROW:')
                if not marker:
                    continue
                row = json.loads(payload)
                required = {'case', 'variant', 'iteration', 'route', 'outcome', 'candidate_count', 'accepted_count',
                            'vc_ids', 'anchors', 'source_sha256', 'context_identity', 'target_identity',
                            'allowed_premises', 'policy', 'finder_limits', 'phase_ns', 'total_ns'}
                if not required <= row.keys():
                    raise RuntimeError(f'incomplete benchmark row: {required - row.keys()}')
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
        save('conclusions.json', dict(ranked_measured_routes=sorted(distributions, key=lambda row: row['total_ns']['p50'], reverse=True),
             ranking_scope='inclusive per-attempt medians include fixture process/I/O and oracle/assertion costs; overlapping phases cannot be summed',
             throughput='accepted proofs / all attempt time, including open/rejected/exhausted attempts; build/process overhead separate',
             backend_acceptance='backend status alone is not acceptance; accepted_count requires independent Proof checking',
             unavailable=['faithful MML imported contexts', 'logic/rewriting/arithmetic/difficult distributions',
                          'parallel execution', 'exclusive solve/IPC/extraction/replay intervals', 'retained solver state'],
             recommendation='D08: measure broader faithful contexts and matched native/backend successes before choosing a routing design'))
    finally:
        final = state()
        save('source-state-after.json', final)
        if initial != final:
            raise RuntimeError('source tree changed during measurement; evidence invalid')


if __name__ == '__main__':
    main()
