#!/usr/bin/env python3
"""Opt-in SMT-05 comparison: python3 tests/perf_smt.py /tmp/smt05 --solver /absolute/cvc5.

Build time is separate. Cold is the first fresh application invocation; warm
repeats the same workload in fresh invocations, with residency only inside each
bounded batch. Neither label asserts cold OS caches. Edit changes the dependency
context. All logs/resources/provenance go to a new directory outside the repo.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import shlex
import statistics
import subprocess
import time


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    parser.add_argument('--solver', required=True, type=Path)
    parser.add_argument('--repetitions', type=int, default=5)
    parser.add_argument('--size', type=int, default=8)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    out = args.output.resolve()
    solver = args.solver.resolve(strict=True)
    if out.is_relative_to(root) or args.repetitions < 1 or args.size < 1:
        parser.error('use an external new output directory and positive repetitions/size')
    out.mkdir(parents=True, exist_ok=False)
    env = dict(os.environ, CARGO_BUILD_JOBS='4', RUST_TEST_THREADS='1', LC_ALL='C')

    def git(*command):
        return subprocess.check_output(['git', *command], cwd=root)

    def state():
        digest = hashlib.sha256(git('diff', '--binary', 'HEAD'))
        for raw in sorted(git('ls-files', '-z', '--others', '--exclude-standard').split(b'\0')):
            if raw:
                path = root / os.fsdecode(raw)
                digest.update(raw + b'\0' + path.read_bytes())
        return dict(revision=git('rev-parse', 'HEAD').decode().strip(),
                    dirty_sha256=digest.hexdigest())

    initial = state()
    records = []

    def save(name, value):
        (out / name).write_text(json.dumps(value, indent=2) + '\n')

    def run(label, command, overrides=None):
        started = time.monotonic()
        with (out / f'{label}.stdout').open('w') as stdout, (out / f'{label}.stderr').open('w') as stderr:
            result = subprocess.run(['/usr/bin/time', '-v', '-o', str(out / f'{label}.resources'),
                                     *command], cwd=root, env=dict(env, **(overrides or {})),
                                    stdout=stdout, stderr=stderr, check=False)
        record = dict(label=label, command=command, overrides=overrides or {},
                      wall_seconds=time.monotonic() - started, exit_code=result.returncode)
        records.append(record)
        save('commands.json', records)
        if result.returncode:
            raise RuntimeError(f'{label} failed ({result.returncode}); see {out}')
        return (out / f'{label}.stdout').read_text()

    save('provenance.json', dict(**initial, host=platform.uname()._asdict(),
         utc_started=time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime()),
         cpu_count=os.cpu_count(), jobs=4, rust_test_threads=1,
         target_dir=env.get('CARGO_TARGET_DIR', str(root / 'target')),
         rustc=subprocess.check_output(['rustc', '-Vv'], text=True),
         cargo=subprocess.check_output(['cargo', '--version'], text=True),
         solver=str(solver), solver_wrapper_sha256=hashlib.sha256(solver.read_bytes()).hexdigest(),
         repetitions=args.repetitions, size=args.size, limits=[
             'OS caches and host load uncontrolled; warm repeats fresh application invocations',
             'context reuse exists only inside each bounded batch; no cross-call residency',
             'per-solver GNU time includes startup, parsing and solve; exclusive solve time unavailable',
             'version probe is a startup proxy, not an exclusive solver initialization measurement',
             'per-solver GNU time wall/CPU resolution is 10ms; zero means below resolution, not zero cost',
             'RSS is each solver high-water, not aggregate concurrent memory; resources include instrumentation',
             'models are shape/target checked unvalidated projections, never proof evidence']))
    run('version', [str(solver), '--version'])
    build = run('build', ['cargo', 'test', '-p', 'mizar-atp', '--lib', '--no-run',
                          '--message-format=json'])
    binaries = [row['executable'] for line in build.splitlines()
                if (row := json.loads(line)).get('reason') == 'compiler-artifact'
                and row.get('executable') and row['target']['name'] == 'mizar_atp']
    if len(binaries) != 1:
        raise RuntimeError(f'expected one ATP test executable, got {binaries}')
    binary = binaries[0]
    save('binary.json', dict(path=binary, sha256=hashlib.sha256(Path(binary).read_bytes()).hexdigest()))
    samples = []
    scenarios = [('cold', 0, 1), ('warm', 0, args.repetitions), ('edit', 1, args.repetitions)]
    for scenario, edited, count in scenarios:
        for repetition in range(count):
            # Alternate order to expose rather than consistently bias host/cache effects.
            modes = ['isolated', 'batched'] if repetition % 2 == 0 else ['batched', 'isolated']
            for mode in modes:
                label = f'{scenario}-{repetition}-{mode}'
                sample_dir = out / label
                sample_dir.mkdir()
                wrapper = sample_dir / 'cvc5'
                wrapper.write_text('#!/bin/sh\n'
                    f'printf "%s\\n" "$*" >> {shlex.quote(str(sample_dir / "calls"))}\n'
                    'if [ "${1-}" = "--version" ]; then phase=probe; else phase=solve; fi\n'
                    f'log=$(/usr/bin/mktemp {shlex.quote(str(sample_dir))}/"$phase".XXXXXX)\n'
                    f'exec /usr/bin/time -f "%e %U %S %M" -o "$log" {shlex.quote(str(solver))} "$@"\n')
                wrapper.chmod(0o755)
                output = run(label, [binary, '--ignored', '--exact',
                    'backend::smt_model::tests::measure_smt_sessions', '--nocapture'], dict(
                    MIZAR_CVC5_1_1_2=str(wrapper), MIZAR_SMT05_MODE=mode,
                    MIZAR_SMT05_EDIT=str(edited), MIZAR_SMT05_SIZE=str(args.size)))
                rows = [json.loads(line.split('SMT05 ', 1)[1]) for line in output.splitlines()
                        if 'SMT05 ' in line]
                if len(rows) != 1:
                    raise RuntimeError(f'{label} did not emit exactly one measurement')
                row = rows[0]
                if row['mode'] != mode or row['edit'] != bool(edited) or row['size'] != args.size or row['errors']:
                    raise RuntimeError(f'invalid or failed measurement: {row}')
                if row['checked_models'] != row['sat'] or row['validated_models'] != 0:
                    raise RuntimeError(f'model boundary/check mismatch: {row}')
                if len(row['status_signature']) != args.size or set(row['status_signature']) - set('SNUT'):
                    raise RuntimeError(f'invalid ordered status signature: {row}')
                if sum(row[key] for key in ['sat', 'unsat', 'unknown', 'timeout', 'errors']) != args.size:
                    raise RuntimeError(f'outcome cardinality mismatch: {row}')
                resources = []
                for path in sorted(sample_dir.glob('*.*')):
                    wall, user, system, rss = map(float, path.read_text().split())
                    resources.append(dict(phase=path.name.split('.')[0], wall_seconds=wall,
                                          user_seconds=user, system_seconds=system, peak_rss_kbytes=rss))
                if not resources or not any(item['phase'] == 'solve' for item in resources):
                    raise RuntimeError(f'{label}: no genuine solver resources')
                samples.append(dict(scenario=scenario, repetition=repetition, **row, resources=resources))
                save('samples.json', samples)
    summary = []
    for scenario, _, _ in scenarios:
        group = [row for row in samples if row['scenario'] == scenario]
        signatures = {tuple(row[key] for key in ['sat', 'unsat', 'unknown', 'timeout',
                                               'errors', 'checked_models', 'validated_models',
                                               'status_signature']) for row in group}
        if len(signatures) != 1:
            raise RuntimeError(f'{scenario}: unstable outcomes/validation: {signatures}')
        medians = {mode: statistics.median(row['elapsed_seconds'] for row in group if row['mode'] == mode)
                   for mode in ['isolated', 'batched']}
        resources_by_mode = {}
        for mode in medians:
            matched = [row for row in group if row['mode'] == mode]
            resources_by_mode[mode] = dict(
                success_rate=sum(row['sat'] + row['unsat'] for row in matched) / (len(matched) * args.size),
                unknown_rate=sum(row['unknown'] for row in matched) / (len(matched) * args.size),
                timeout_rate=sum(row['timeout'] for row in matched) / (len(matched) * args.size),
                error_rate=sum(row['errors'] for row in matched) / (len(matched) * args.size),
                median_solve_processes=statistics.median(
                    sum(item['phase'] == 'solve' for item in row['resources']) for row in matched),
                median_probe_processes=statistics.median(
                    sum(item['phase'] == 'probe' for item in row['resources']) for row in matched),
                median_probe_seconds=statistics.median(
                    sum(item['wall_seconds'] for item in row['resources'] if item['phase'] == 'probe')
                    for row in matched),
                median_solve_process_seconds=statistics.median(
                    sum(item['wall_seconds'] for item in row['resources'] if item['phase'] == 'solve')
                    for row in matched),
                max_solver_rss_kbytes=max(item['peak_rss_kbytes'] for row in matched for item in row['resources']))
        summary.append(dict(scenario=scenario, median_seconds=medians, resources=resources_by_mode,
                            relative_reduction=1 - medians['batched'] / medians['isolated'],
                            outcome_signature=list(next(iter(signatures)))))
    if state() != initial:
        raise RuntimeError('source tree changed during measurement')
    save('summary.json', summary)
    print(json.dumps(summary, indent=2))


if __name__ == '__main__':
    main()
