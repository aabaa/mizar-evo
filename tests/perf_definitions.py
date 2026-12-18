#!/usr/bin/env python3
"""D8: collect the compiled definition_scaling bench in fresh processes.

CARGO_BUILD_JOBS=4 cargo build --release --locked -p mizar-driver --bench definition_scaling
python3 tests/perf_definitions.py /tmp/d8-results --binary target/release/deps/definition_scaling-HASH
Output must be new and outside the repository. A deadline is a censored
measurement, never proof success. No full regression or solver is invoked.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import subprocess
import time


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    parser.add_argument('--binary', type=Path, required=True)
    parser.add_argument('--repetitions', type=int, default=3)
    parser.add_argument('--deadline', type=int, default=30)
    parser.add_argument('--declarations', type=int, nargs='+', default=[100, 1000, 10000])
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    out, binary = args.output.resolve(), args.binary.resolve()
    if (out.is_relative_to(root) or args.repetitions < 1 or args.deadline < 1
            or not binary.is_file() or any(n < 3 for n in args.declarations)):
        parser.error('require new external output, executable binary, positive repetitions/deadline')
    out.mkdir(parents=True, exist_ok=False)
    env = dict(os.environ, CARGO_BUILD_JOBS='4', LC_ALL='C')

    def save(name, value):
        (out / name).write_text(json.dumps(value, indent=2) + '\n')

    def git(*args):
        return subprocess.check_output(['git', *args], cwd=root)

    def identity():
        paths = sorted(set(git('ls-files', '-z', '--cached', '--others', '--exclude-standard').split(b'\0')) - {b''})
        return {os.fsdecode(p): hashlib.sha256((root / os.fsdecode(p)).read_bytes()).hexdigest()
                for p in paths if (root / os.fsdecode(p)).is_file()}

    before = identity()
    save('source-before.json', before)
    (out / 'source.diff').write_bytes(git('diff', 'HEAD', '--binary'))
    for path in ['tests/perf_definitions.py', 'crates/mizar-driver/benches/definition_scaling.rs']:
        (out / Path(path).name).write_bytes((root / path).read_bytes())
    binary_hash = hashlib.sha256(binary.read_bytes()).hexdigest()
    save('method.json', dict(revision=git('rev-parse', 'HEAD').decode().strip(),
         tree=git('rev-parse', 'HEAD^{tree}').decode().strip(), binary=str(binary), binary_sha256=binary_hash,
         host=platform.uname()._asdict(), affinity=sorted(os.sched_getaffinity(0)),
         rustc=subprocess.check_output(['rustc', '-Vv'], text=True),
         cargo=subprocess.check_output(['cargo', '-V'], text=True),
         environment={k: env.get(k) for k in ['CARGO_BUILD_JOBS', 'LC_ALL', 'RUSTFLAGS',
                     'CARGO_ENCODED_RUSTFLAGS', 'RUSTUP_TOOLCHAIN', 'CARGO_TARGET_DIR']},
         repetitions=args.repetitions, deadline_seconds=args.deadline, declarations=args.declarations,
         limits=['synthetic supported flat definitions; no representative Formal/MML claim',
                 'fresh application state is not OS-cache cold; host load uncontrolled',
                 'split Checker/Kernel calls are separate from whole Proof calls',
                 'imported_items is derived visits for each successful direct Kernel call; Proof repeats it',
                 'RSS/CPU cover full process including fixture, baseline preparation and selected mode',
                 'local edit changes first assertion actual; dependency edit alpha-renames cited theorem',
                 'unchanged retains graph; edits include stale check and graph reload, without reuse cache']))
    records, censored = [], set()
    for rep in range(args.repetitions):
        for declarations in args.declarations:
            for assertions in [1, 10, 100, 1000]:
                modes = ['unchanged', 'local', 'dependency']
                for mode in modes if rep % 2 == 0 else modes[::-1]:
                    # One bounded attempt suffices to establish censoring;
                    # repeating an already censored profile adds no latency distribution.
                    key = (declarations, assertions, mode)
                    if key in censored:
                        continue
                    label = f'r{rep}-d{declarations}-a{assertions}-{mode}'
                    command = ['/usr/bin/time', '-v', '-o', str(out / f'{label}.resources'),
                               'timeout', '--kill-after=2', str(args.deadline), str(binary),
                               str(out / f'{label}-fixture'), str(declarations), str(assertions), mode]
                    record = dict(label=label, declarations=declarations, assertions=assertions,
                                  mode=mode, repetition=rep, command=command,
                                  utc=time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime()), load_before=os.getloadavg())
                    started = time.monotonic()
                    with (out / f'{label}.jsonl').open('w') as stdout, (out / f'{label}.stderr').open('w') as stderr:
                        result = subprocess.run(command, cwd=root, env=env, stdout=stdout, stderr=stderr)
                    record.update(exit_code=result.returncode, wall_seconds=time.monotonic() - started,
                                  load_after=os.getloadavg(), censored=result.returncode == 124)
                    rows = [json.loads(line) for line in (out / f'{label}.jsonl').read_text().splitlines()]
                    completed = [r for r in rows if r['phase'] == 'assertion']
                    record['completed_assertions'] = len(completed)
                    records.append(record)
                    save('commands.json', records)
                    print(json.dumps(record), flush=True)
                    if result.returncode not in [0, 124]:
                        raise RuntimeError(f'{label} failed; preserve evidence and investigate')
                    if record['censored']:
                        censored.add(key)
                    if result.returncode == 0:
                        loads = [r for r in rows if r['phase'] == 'load']
                        definitions = [r for r in rows if r['phase'] == 'definitions']
                        assert len(loads) == len(definitions) == 1
                        assert loads[0]['declarations'] == declarations and loads[0]['assertions'] == assertions
                        assert definitions[0]['mode'] == mode and definitions[0]['items'] == declarations
                        assert len(completed) == assertions and [r['index'] for r in completed] == list(range(assertions))
                        assert all(r['imported_items'] == declarations and r['mode'] == mode for r in completed)
    save('source-after.json', identity())
    assert before == identity(), 'source changed during collection'
    assert binary_hash == hashlib.sha256(binary.read_bytes()).hexdigest(), 'binary changed during collection'


if __name__ == '__main__':
    main()
