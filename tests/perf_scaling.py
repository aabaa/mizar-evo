#!/usr/bin/env python3
"""Opt-in PERF-A06/A07 baseline; output must be new and outside the source tree.

Run: python3 tests/perf_scaling.py /tmp/perf-a06 [--smoke]
Use --storage for PERF-A07 publication/Doc import and synthetic codec/query
comparisons. This builds only the Driver target and retains genuine fixtures.
Use --target-dir /tmp/perf-target for a dedicated target; otherwise inherit
CARGO_TARGET_DIR or use this worktree's target. Jobs remain four. --smoke only
preflights singleton publication and Criterion assertions. Normal runs preflight
before measuring; --seconds controls each warmed Criterion measurement interval.
Fresh processes/application state do not imply cold OS caches. Independent
component distributions are not exclusive end-to-end phase timings. Raw logs,
GNU time process-tree high-water RSS, Criterion samples, and provenance stay in
output. This measures the in-place tree, detects drift, and creates no archive.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import time

sys.dont_write_bytecode = True
from perf_storage import FORMATS


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    parser.add_argument('--target-dir', type=Path)
    parser.add_argument('--smoke', action='store_true')
    parser.add_argument('--storage', action='store_true')
    parser.add_argument('--seconds', type=float, default=0.2)
    parser.add_argument('--repetitions', type=int, default=3)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    out = args.output.resolve()
    if out.is_relative_to(root) or args.seconds <= 0 or args.repetitions < 1:
        parser.error('output must be outside repository; seconds/repetitions must be positive')
    out.mkdir(parents=True, exist_ok=False)
    target = (args.target_dir or Path(os.environ.get('CARGO_TARGET_DIR', root / 'target'))).resolve()
    env = dict(os.environ, CARGO_BUILD_JOBS='4', CARGO_TARGET_DIR=str(target),
               CRITERION_HOME=str(out / 'criterion'), LC_ALL='C')
    sanitized = [key for key in env if key.startswith(('MIZAR_PERF_A06', 'MIZAR_PERF_A07'))
                 or key == 'MIZAR_FRONTEND_PHASE_TIMINGS']
    for key in sanitized:
        env.pop(key, None)
    records = []

    def save(name, value):
        (out / name).write_text(json.dumps(value, indent=2) + '\n')

    def git(*arguments):
        return subprocess.check_output(['git', *arguments], cwd=root)

    def source_state():
        paths = sorted(set(git('ls-files', '-z', '--cached', '--others', '--exclude-standard').split(b'\0')) - {b''})
        inventory = []
        for raw in paths:
            path = root / os.fsdecode(raw)
            content = os.fsencode(os.readlink(path)) if path.is_symlink() else path.read_bytes() if path.is_file() else b''
            inventory.append(dict(path=os.fsdecode(raw), exists=path.exists(),
                                  mode=path.lstat().st_mode if path.exists() else None,
                                  sha256=hashlib.sha256(content).hexdigest()))
        return dict(sha256=hashlib.sha256(json.dumps(inventory, sort_keys=True).encode()).hexdigest(), files=inventory)

    def run(label, command, overrides=None, interval='command'):
        command_env = dict(env, **(overrides or {}))
        start = time.monotonic()
        record = dict(label=label, command=command, environment_overrides=overrides or {},
                      interval=interval, utc_started=time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime()),
                      load_before=os.getloadavg())
        with (out / f'{label}.stdout').open('w') as stdout, (out / f'{label}.stderr').open('w') as stderr:
            process = subprocess.Popen(['/usr/bin/time', '-v', '-o', str(out / f'{label}.resources'),
                                        *command], cwd=root, env=command_env, stdout=stdout, stderr=stderr)
            samples, peak_pss = 0, None
            while True:
                # Sum observable descendants, including GNU time. Short-lived processes
                # may escape sampling; this is a sampled peak, never a high-water mark.
                pending, visited, pss, complete = [process.pid], set(), 0, True
                while pending:
                    pid = pending.pop()
                    if pid in visited:
                        continue
                    visited.add(pid)
                    try:
                        proc = Path('/proc') / str(pid)
                        pending.extend({int(child) for task in (proc / 'task').iterdir()
                                        for child in (task / 'children').read_text().split()})
                        pss += int(next(line.split()[1] for line in (proc / 'smaps_rollup').read_text().splitlines()
                                        if line.startswith('Pss:')))
                    except (OSError, StopIteration):
                        complete = False
                if complete and len(visited) > 1:
                    samples += 1
                    peak_pss = max(peak_pss or 0, pss)
                try:
                    process.wait(timeout=0.01)
                    break
                except subprocess.TimeoutExpired:
                    pass
        record.update(exit_code=process.returncode, wall_seconds=time.monotonic() - start,
                      sampled_peak_tree_pss_kbytes=peak_pss, pss_samples=samples,
                      load_after=os.getloadavg())
        for line in (out / f'{label}.resources').read_text().splitlines():
            for key, field in [('User time (seconds):', 'user_seconds'), ('System time (seconds):', 'system_seconds'),
                               ('Maximum resident set size (kbytes):', 'peak_rss_kbytes')]:
                if line.strip().startswith(key):
                    record[field] = float(line.split(':', 1)[1])
        records.append(record)
        save('commands.json', records)
        print(json.dumps(record), flush=True)
        if process.returncode:
            raise RuntimeError(f'{label} exited {process.returncode}; see {out}')
        return (out / f'{label}.stdout').read_text()

    initial = source_state()
    save('source-state.json', initial)
    diff = git('diff', 'HEAD', '--binary', '--no-ext-diff')
    (out / 'source.diff').write_bytes(diff)
    (out / 'untracked.txt').write_bytes(git('ls-files', '--others', '--exclude-standard'))
    shutil.copyfile(__file__, out / 'collector.py')
    try:
        save('method.json', dict(revision=git('rev-parse', 'HEAD').decode().strip(),
             dirty_status=git('status', '--porcelain').decode(), diff_sha256=hashlib.sha256(diff).hexdigest(),
             source_sha256=initial['sha256'], collector_sha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
             host=platform.uname()._asdict(), cpu_count=os.cpu_count(), jobs=4, target=str(target),
             rustc=subprocess.check_output(['rustc', '-Vv'], cwd=root, text=True),
             cargo=subprocess.check_output(['cargo', '-V'], cwd=root, text=True),
             sanitized_environment_names=sanitized,
             environment={key: env.get(key) for key in ['RUSTFLAGS', 'CARGO_ENCODED_RUSTFLAGS',
                 'RUSTDOCFLAGS', 'RUSTC', 'RUSTDOC', 'RUSTC_WRAPPER', 'RUSTC_WORKSPACE_WRAPPER',
                 'RUSTUP_TOOLCHAIN', 'CARGO_BUILD_TARGET', 'CARGO_PROFILE_BENCH_DEBUG',
                 'CARGO_PROFILE_RELEASE_DEBUG', 'CARGO_INCREMENTAL', 'CARGO_TARGET_DIR', 'CARGO_BUILD_JOBS',
                 'CRITERION_HOME', 'LC_ALL']},
             smoke=args.smoke, seconds=args.seconds, repetitions=args.repetitions,
             storage=args.storage, python=sys.version,
             limits=['OS caches and concurrent host load uncontrolled; fresh process is not cold cache',
                     'Criterion warmed component distributions are independent, not E2E phases',
                     'GNU time RSS is process-tree high-water, not aggregate concurrent memory',
                     'PSS is a 10ms sampled sum of observable descendants incl GNU time, not an exact peak',
                     'resource peaks include setup, reference oracles, assertions and timed operations',
                     'exclusive E2E phase timing unavailable; pending A01 observation covers five frontend stages only',
                     'stage dispatch counts do not expose internal replay/clone/allocation/ATP/Kernel/SAT counts',
                     'algorithm-to-artifact, general proofs/imports, incremental reuse and parallelism remain owner-gated']))
        executables = {}
        targets = [('mizar-driver', 'source_pipeline')] if args.storage else [
            ('mizar-lexer', 'lexer_pipeline'), ('mizar-frontend', 'frontend_pipeline'),
            ('mizar-driver', 'source_pipeline')]
        for package, bench in targets:
            output = run(f'build-{package}', ['cargo', 'bench', '--locked', '-p', package, '--bench', bench,
                         '--no-run', '--message-format=json'], interval='release benchmark build')
            candidates = [message['executable'] for line in output.splitlines()
                          if (message := json.loads(line)).get('reason') == 'compiler-artifact'
                          and message.get('executable') and message['target']['name'] == bench]
            if len(candidates) != 1:
                raise RuntimeError(f'expected one executable for {bench}: {candidates}')
            executables[package] = candidates[0]
        save('executables.json', executables)
        driver = executables['mizar-driver']

        def probe(label, modules, rejected=False):
            output = run(label, [driver], {'MIZAR_PERF_A06_PROBE': '1', 'MIZAR_PERF_A06_MODULES': str(modules),
                         'MIZAR_PERF_A06_REJECTED': '1' if rejected else '0'},
                         interval='process-first invocation; OS cache uncontrolled')
            result = json.loads(output)
            if result['modules'] != modules or result['rejected'] != rejected or result['elapsed_ns'] <= 0:
                raise RuntimeError(f'invalid probe output: {result}')
            save(f'{label}.pipeline.json', result)
            return result

        if args.storage:
            storage = []
            worker = root / 'tests/perf_storage.py'
            shutil.copyfile(worker, out / 'storage-worker.py')
            # Singleton setup and genuine Doc readback must succeed before any
            # codec comparison or expansion to independent modules.
            for modules in ([1] if args.smoke else [1, 2, 4]):
                fixture = out / f'fixture-{modules}'
                descriptor = fixture / 'descriptor.json'
                published = json.loads(run(f'publication-{modules}', [driver], {
                    'MIZAR_PERF_A07_FIXTURE': str(fixture), 'MIZAR_PERF_A07_MODULES': str(modules)},
                    interval='genuine fresh source setup/publication/validated readback; no incremental reuse'))
                if published['modules'] != modules or published['witness_files'] != modules:
                    raise RuntimeError('invalid genuine storage fixture')
                imports = []
                for repeat in range(1 if args.smoke else args.repetitions):
                    imports.append(json.loads(run(f'doc-import-{modules}-{repeat}', [driver], {
                        'MIZAR_PERF_A07_IMPORT': str(descriptor)},
                        interval='genuine Doc first-process and repeated imports; OS caches uncontrolled')))
                persisted = {path.resolve() for entry in published['publications']
                             for path in (fixture / entry['root']).rglob('*') if path.is_file()}
                genuine_bytes = sum(path.stat().st_size for path in persisted)
                binary_bytes = sum(path.stat().st_size for path in persisted
                                   if path.read_bytes().startswith(b'MIZBIN\0\0'))
                storage.append(dict(kind='genuine_publication', modules=modules, total_bytes=genuine_bytes,
                                    binary_bytes=binary_bytes, legacy_json_bytes=genuine_bytes - binary_bytes,
                                    publication=published, imports=imports))
                for repeat in range(1 if args.smoke else args.repetitions):
                    for form in FORMATS:
                        label = f'synthetic-{modules}-{repeat}-{form}'
                        directory = out / label
                        built = json.loads(run(f'{label}-build', [sys.executable, str(worker), 'build',
                            str(descriptor), form, str(directory)], interval='synthetic encode/write and replacement/rebuild'))
                        loaded = json.loads(run(f'{label}-load', [sys.executable, str(worker), 'load',
                            str(descriptor), form, str(directory)], interval='synthetic first-process/repeated load and exact file-key retrieval'))
                        if built['genuine_bytes'] != genuine_bytes:
                            raise RuntimeError('synthetic fixture omitted publication bytes')
                        storage.append(dict(kind='synthetic', modules=modules, repeat=repeat,
                                            format=form, build=built, load=loaded))
                save('storage.json', storage)
            save('storage-conclusions.json', dict(
                supported='Genuine source publication and validating Doc metadata import use the production binary codec, including selected cold compression; canonical JSON is an explicit export.',
                observations='storage.json records measured bytes/costs and exact hit/miss distributions; commands.json records CPU/RSS/sampled PSS.',
                scope='Independent singleton reflexivity modules only. Synthetic Python codecs query whole publication-file keys, not theorem/structural relations.',
                proof='Fixture source pipeline accepts and validates witnesses; metadata reads and synthetic codecs grant no proof acceptance.',
                gaps=['persistent semantic-bank DAG/indexed/mapped imports and their proof outcomes unavailable',
                      'true OS-cache cold import, native incremental updates and durability/fsync costs unmeasured',
                      'Doc export index is built in memory; no persisted native index bytes',
                      'tiny fixtures, Python implementations and setup-inclusive resource peaks do not establish general performance'],
                decision='Production JSON/binary costs are measured separately; no alternative codec/index decision follows from synthetic comparisons.'))
        else:
            probe('preflight-singleton', 1)
        for package, executable in ([] if args.storage else executables.items()):
            arguments = [] if package == 'mizar-driver' else ['perf_a06', '--test']
            run(f'preflight-{package}', [executable, *arguments], interval='assertion preflight')
        if not args.smoke and not args.storage:
            for package, executable in executables.items():
                if package == 'mizar-driver':
                    continue
                run(f'criterion-{package}', [executable, 'perf_a06', '--bench', '--sample-size', '10',
                    '--warm-up-time', '0.1', '--measurement-time', str(args.seconds)],
                    interval='process-first total including warmed Criterion distributions')
            observations, stable = [], {}
            for modules, rejected in [(1, False), (2, False), (4, False), (1, True)]:
                for repeat in range(args.repetitions):
                    result = probe(f'pipeline-{modules}-{int(rejected)}-{repeat}', modules, rejected)
                    semantic = {key: value for key, value in result.items() if key != 'elapsed_ns'}
                    key = (modules, rejected)
                    if key in stable and stable[key] != semantic:
                        raise RuntimeError(f'fresh runs changed semantic outputs or stage counts: {key}')
                    stable[key] = semantic
                    observations.append(result)
            save('pipelines.json', observations)
            groups = [out / 'criterion' / f'perf_a06_{name}'
                      for name in ['lexer', 'frontend']]
            if not all(any(group.rglob('new/estimates.json')) for group in groups):
                raise RuntimeError('Criterion estimates were not produced')
        final = source_state()
        save('source-state-after.json', final)
        if initial != final:
            raise RuntimeError('source tree changed during measurement; baseline invalid')
    except Exception as error:
        save('failure.json', dict(error=str(error)))
        raise SystemExit(str(error)) from error
    print(f'Baseline complete: {out}', flush=True)


if __name__ == '__main__':
    main()
