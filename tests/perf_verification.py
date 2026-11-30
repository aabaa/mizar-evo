#!/usr/bin/env python3
"""Opt-in PERF-C05 native incremental/admission-width baseline.

python3 tests/perf_verification.py /tmp/perf-c05 --a06-baseline /tmp/perf-a06
Use --smoke for singleton setup/assertions only; normal runs require the output
of PERF-A06's collector. Output must be new and outside the repository. Jobs=4;
inherit CARGO_TARGET_DIR or select --target-dir. Fresh process/application state
does not imply cold OS caches. Prefix RSS/CPU cover the entire process including
cache population and independent clean oracles, not individual request phases.
Worker count is admission width: cached prefix requests and the theorem route
dispatch synchronously; cache-disabled prefix oracles are eligible for captured
SourceLoad/Frontend workers. Actual prefix overlap is unmeasured. Use
--extended-scale for generated counts 1/2/4/8/16 (default: 1/2/4).
"""
import argparse
import hashlib
import io
import json
import os
from pathlib import Path
import platform
import shutil
import statistics
import subprocess
import tarfile
import time


A06 = '8199ef564f0aa60f48013fa85352623532a4acb6'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    parser.add_argument('--target-dir', type=Path)
    parser.add_argument('--a06-baseline', type=Path)
    parser.add_argument('--repetitions', type=int, default=3)
    parser.add_argument('--smoke', action='store_true')
    parser.add_argument('--extended-scale', action='store_true')
    args = parser.parse_args()
    counts = [1, 2, 4, 8, 16] if args.extended_scale else [1, 2, 4]
    worker_widths = [1, 2, 4]
    root = Path(__file__).resolve().parents[1]
    out = args.output.resolve()
    if out.is_relative_to(root) or args.repetitions < 1 or (not args.smoke and not args.a06_baseline):
        parser.error('new output outside repository, positive repetitions and A06 baseline required (except smoke)')
    out.mkdir(parents=True, exist_ok=False)
    target = (args.target_dir or Path(os.environ.get('CARGO_TARGET_DIR', root / 'target'))).resolve()
    env = dict(os.environ, CARGO_BUILD_JOBS='4', CARGO_TARGET_DIR=str(target), LC_ALL='C')
    sanitized = [key for key in env if key.startswith(('MIZAR_PERF_', 'MIZAR_FRONTEND_PHASE_TIMINGS'))]
    for key in sanitized:
        env.pop(key)
    records = []

    def save(name, value):
        (out / name).write_text(json.dumps(value, indent=2) + '\n')

    def git(*arguments):
        return subprocess.check_output(['git', *arguments], cwd=root)

    def state():
        paths = sorted(set(git('ls-files', '-z', '--cached', '--others', '--exclude-standard').split(b'\0')) - {b''})
        inventory = []
        for raw in paths:
            path = root / os.fsdecode(raw)
            content = os.fsencode(os.readlink(path)) if path.is_symlink() else path.read_bytes() if path.is_file() else b''
            inventory.append(dict(path=os.fsdecode(raw), exists=path.exists(),
                                  mode=path.lstat().st_mode if path.exists() else None,
                                  sha256=hashlib.sha256(content).hexdigest()))
        return dict(sha256=hashlib.sha256(json.dumps(inventory, sort_keys=True).encode()).hexdigest(), files=inventory)

    def run(label, command, interval):
        record = dict(label=label, command=command, interval=interval,
                      utc_started=time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime()), load_before=os.getloadavg())
        started = time.monotonic()
        with (out / f'{label}.stdout').open('w') as stdout, (out / f'{label}.stderr').open('w') as stderr:
            result = subprocess.run(['/usr/bin/time', '-v', '-o', str(out / f'{label}.resources'), *command],
                                    cwd=root, env=env, stdout=stdout, stderr=stderr)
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
    shutil.copyfile(__file__, out / 'collector.py')
    try:
        method = dict(revision=git('rev-parse', 'HEAD').decode().strip(),
                      dirty_status=git('status', '--porcelain').decode(), diff_sha256=hashlib.sha256(diff).hexdigest(),
                      source_sha256=initial['sha256'], host=platform.uname()._asdict(), jobs=4, target=str(target),
                      rustc=subprocess.check_output(['rustc', '-Vv'], text=True),
                      cargo=subprocess.check_output(['cargo', '-V'], text=True),
                      environment={key: env.get(key) for key in ['RUSTFLAGS', 'CARGO_ENCODED_RUSTFLAGS', 'RUSTDOCFLAGS',
                          'RUSTC', 'RUSTDOC', 'RUSTC_WRAPPER', 'RUSTC_WORKSPACE_WRAPPER', 'RUSTUP_TOOLCHAIN',
                          'CARGO_BUILD_TARGET', 'CARGO_PROFILE_BENCH_DEBUG', 'CARGO_PROFILE_RELEASE_DEBUG',
                          'CARGO_INCREMENTAL', 'CARGO_TARGET_DIR', 'CARGO_BUILD_JOBS', 'LC_ALL']},
                      sanitized_environment_names=sanitized, smoke=args.smoke, repetitions=args.repetitions,
                      counts=counts, worker_widths=worker_widths,
                      limits=['OS caches/concurrent host load uncontrolled; fresh state is not OS-cold',
                              'worker counts are admission widths; cached prefix requests and theorem dispatch synchronously',
                              'cache-disabled prefix clean oracles are eligible for captured workers; actual overlap unmeasured',
                              'prefix CPU/RSS include cache seeding, all requests and independent clean oracles',
                              'GNU time RSS is process-tree high-water, not aggregate concurrent memory',
                              'Frontend hit preparation performs full analysis; dispatch skipped is not parsing avoided',
                              'module/VC proof reuse, internal ATP/Kernel/SAT/clone/allocation counts and cache reasons unavailable',
                              'A06 component distributions are separate workloads, not exclusive phases of this pipeline'])
        save('method.json', method)
        reference = None
        if args.a06_baseline:
            reference = args.a06_baseline.resolve()
            baseline_method = json.loads((reference / 'method.json').read_text())
            before = json.loads((reference / 'source-state.json').read_text())
            after = json.loads((reference / 'source-state-after.json').read_text())
            if (before != after or before['sha256'] != baseline_method['source_sha256']
                    or before['sha256'] != hashlib.sha256(json.dumps(before['files'], sort_keys=True).encode()).hexdigest()):
                raise RuntimeError('A06 source inventory changed or has invalid digest')
            if any(item['exit_code'] for item in json.loads((reference / 'commands.json').read_text())):
                raise RuntimeError('A06 baseline contains failed commands')
            for key in ['host', 'rustc', 'cargo', 'jobs']:
                if method[key] != baseline_method[key]:
                    raise RuntimeError(f'A06 comparison environment differs: {key}')
            for key, value in method['environment'].items():
                if key != 'CARGO_TARGET_DIR' and value != baseline_method['environment'].get(key):
                    raise RuntimeError(f'A06 comparison environment differs: {key}')
            inventory = {entry['path']: entry for entry in before['files']}
            # Check all baseline build inputs against the pinned dependency, not its dirty HEAD label.
            with tarfile.open(fileobj=io.BytesIO(git('archive', A06))) as archive:
                expected = {}
                for member in archive:
                    name = member.name
                    if member.isfile() and (name.startswith(('crates/', '.cargo/')) or name.startswith(('Cargo.', 'rust-toolchain'))):
                        expected[name] = hashlib.sha256(archive.extractfile(member).read()).hexdigest()
            actual = {name: entry['sha256'] for name, entry in inventory.items()
                      if name.startswith(('crates/', '.cargo/', 'Cargo.', 'rust-toolchain')) and entry['exists']}
            if actual != expected:
                raise RuntimeError('A06 measured build inputs differ from pinned dependency')
            for name in ['method.json', 'source-state.json', 'source-state-after.json', 'commands.json', 'pipelines.json', 'conclusions.json']:
                if (reference / name).exists():
                    shutil.copyfile(reference / name, out / f'a06-{name}')
            save('reference.json', dict(commit=A06, path=str(reference), build_inputs_match=True,
                                       method_sha256=hashlib.sha256((reference / 'method.json').read_bytes()).hexdigest()))

        build = run('build-driver', ['cargo', 'bench', '--locked', '-p', 'mizar-driver', '--bench', 'verification_scaling',
                                    '--no-run', '--message-format=json'], 'release benchmark build')
        executables = [message['executable'] for line in build.splitlines()
                       if (message := json.loads(line)).get('reason') == 'compiler-artifact'
                       and message.get('executable') and message['target']['name'] == 'verification_scaling']
        if len(executables) != 1:
            raise RuntimeError(f'expected one benchmark executable: {executables}')
        executable = executables[0]
        observations = []
        stable = {}

        def semantic(value):
            if isinstance(value, dict):
                return {key: semantic(item) for key, item in value.items()
                        if not key.endswith('elapsed_ns') and key != 'workers'}
            if isinstance(value, list):
                return [semantic(item) for item in value]
            return value

        def probe(profile, count, workers, repeat, rejected=False):
            label = f'{profile}-{count}-{workers}-{int(rejected)}-{repeat}'
            command = [executable, profile, str(count), str(workers)] + (['rejected'] if rejected else [])
            result = json.loads(run(label, command, 'fresh-process suite; request intervals reported inside JSON'))
            key = (profile, count, rejected)
            projection = semantic(result)
            if key in stable and stable[key] != projection:
                raise RuntimeError(f'worker/repeat semantic, diagnostic, status or work-count mismatch: {key}')
            stable[key] = projection
            observations.append(dict(label=label, result=result))
            save('observations.json', observations)
            return result

        # Confirm the shared genuine cache fixture before expanding its cases.
        probe('prefix', 1, 1, 'preflight')
        probe('theorem', 1, 1, 'preflight')
        probe('theorem', 1, 1, 'rejection-preflight', True)
        if not args.smoke:
            for count in counts:
                for workers in worker_widths:
                    for profile, rejected in [('prefix', False), ('theorem', False)] + ([('theorem', True)] if count == 1 else []):
                        for repeat in range(args.repetitions):
                            probe(profile, count, workers, repeat, rejected)
            baseline = json.loads((reference / 'pipelines.json').read_text())
            comparisons = []
            for count in [1, 2, 4]:
                samples = [item for item in observations if item['label'].startswith(f'theorem-{count}-1-0-') and 'preflight' not in item['label']]
                old = [item for item in baseline if item['modules'] == count and not item['rejected']]
                if not old:
                    raise RuntimeError(f'missing A06 theorem baseline for {count}')
                for item in samples:
                    for field in ['semantic_digest', 'stage_dispatch_counts', 'manifests', 'artifacts', 'witness_files']:
                        if item['result'][field] != old[0][field]:
                            raise RuntimeError(f'A06 equivalence differs: {count}, {field}')
                current_ns = statistics.median(item['result']['elapsed_ns'] for item in samples)
                old_ns = statistics.median(item['elapsed_ns'] for item in old)
                comparisons.append(dict(modules=count, c05_median_ns=current_ns, a06_median_ns=old_ns,
                                        ratio=current_ns / old_ns, semantic_equivalence=True))
            save('comparison.json', dict(theorem=comparisons, limits=method['limits'],
                                        unavailable=[dict(modules=count, reason='A06 reference unavailable')
                                                     for count in counts if count not in [1, 2, 4]]))
            summary = []
            for count in counts:
                for workers in worker_widths:
                    for profile in ['prefix', 'theorem']:
                        selected = [item for item in observations
                                    if item['label'].startswith(f'{profile}-{count}-{workers}-0-')
                                    and 'preflight' not in item['label']]
                        resources = [item for item in records if item['label'] in {sample['label'] for sample in selected}]
                        row = dict(profile=profile, count=count, workers=workers, repetitions=len(selected),
                                   process_wall_median_s=statistics.median(item['wall_seconds'] for item in resources),
                                   process_cpu_median_s=statistics.median(item['user_seconds'] + item['system_seconds'] for item in resources),
                                   process_peak_rss_median_kbytes=statistics.median(item['peak_rss_kbytes'] for item in resources))
                        if profile == 'prefix':
                            row['requests'] = {name: dict(
                                median_ns=statistics.median(next(sample['result']['elapsed_ns'] for sample in item['result']['samples']
                                                               if sample['name'] == name) for item in selected),
                                counts=next(sample['result']['counts'] for sample in selected[0]['result']['samples'] if sample['name'] == name))
                                for name in ['cold', 'warm', 'importer_edit', 'leaf_edit']}
                        else:
                            row['request_median_ns'] = statistics.median(item['result']['elapsed_ns'] for item in selected)
                        summary.append(row)
            save('summary.json', summary)
        final = state()
        save('source-state-after.json', final)
        if initial != final:
            raise RuntimeError('source tree changed during measurement; baseline invalid')
    except Exception as error:
        save('failure.json', dict(error=str(error)))
        raise SystemExit(str(error)) from error
    print(f'Baseline complete: {out}', flush=True)


if __name__ == '__main__':
    main()
