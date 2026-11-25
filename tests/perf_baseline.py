#!/usr/bin/env python3
"""Opt-in Cargo baseline. Writes only to a new outside-repository output directory.

Run: python3 tests/perf_baseline.py /tmp/perf-baseline [--revision REV] [--smoke]
The source archive and target are disposable. No clean or edit touches a worktree.
GNU time RSS covers the command's process tree high-water mark, not summed RSS.
Cargo stable exposes combined rustc/codegen/link intervals; a separate linker
measurement is unavailable. Test timings are per binary, excluding doctests. A private Git index preserves
tracked-source assertions; the disposable repository has no commits or history.
The existing pinned Vampire binary is copied from this clone when available;
missing native dependencies fail their existing tests and remain visible.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import tarfile
import time


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    parser.add_argument('--revision', default='HEAD')
    parser.add_argument('--smoke', action='store_true', help='frontend only; validate method')
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    rev = subprocess.check_output(['git', 'rev-parse', args.revision], cwd=root, text=True).strip()
    out = args.output.resolve()
    if out.is_relative_to(root):
        parser.error('output must be outside the repository')
    out.mkdir(parents=True, exist_ok=False)
    source = out / 'source'
    source.mkdir()
    archive = out / 'source.tar'
    with archive.open('wb') as stream:
        subprocess.run(['git', 'archive', rev], cwd=root, stdout=stream, check=True)
    with tarfile.open(archive) as stream:
        stream.extractall(source, filter='data')
    env = dict(os.environ, CARGO_BUILD_JOBS='4', CARGO_TARGET_DIR=str(out / 'target'))
    env.pop('RUSTC_WRAPPER', None)
    env.pop('RUSTC_WORKSPACE_WRAPPER', None)
    for key in ['GIT_DIR', 'GIT_WORK_TREE', 'GIT_INDEX_FILE', 'GIT_COMMON_DIR',
                'GIT_OBJECT_DIRECTORY', 'GIT_ALTERNATE_OBJECT_DIRECTORIES']:
        env.pop(key, None)
    subprocess.run(['git', 'init', '--quiet'], cwd=source, env=env, check=True)
    subprocess.run(['git', 'add', '-f', '--all', '--', '.'], cwd=source, env=env, check=True)
    tool_relative = Path('.tools/provers/vampire-4.9/vampire')
    common = Path(subprocess.check_output(['git', 'rev-parse', '--git-common-dir'], cwd=root, text=True).strip())
    if not common.is_absolute():
        common = root / common
    native = next((p for p in [root / tool_relative, common.resolve().parent / tool_relative] if p.is_file()), None)
    native_tool = dict(available=native is not None)
    if native is not None:
        destination = source / tool_relative
        destination.parent.mkdir(parents=True)
        shutil.copy2(native, destination)
        native_tool.update(source=str(native), sha256=hashlib.sha256(native.read_bytes()).hexdigest())
    records = []

    def run(label, command):
        started = time.monotonic()
        load_before = os.getloadavg()
        utc_started = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
        with (out / f'{label}.stdout').open('w') as stdout, (out / f'{label}.stderr').open('w') as stderr:
            result = subprocess.run(['/usr/bin/time', '-v', '-o', str(out / f'{label}.resources'),
                                     *command], cwd=source, env=env, stdout=stdout, stderr=stderr)
        record = dict(label=label, command=command, wall_seconds=time.monotonic()-started,
                      exit_code=result.returncode, utc_started=utc_started, load_before=load_before,
                      load_after=os.getloadavg())
        records.append(record)
        (out / 'commands.json').write_text(json.dumps(records, indent=2) + '\n')
        print(json.dumps(record), flush=True)
        if result.returncode:
            raise SystemExit(f'{label} failed; see {out}')
        if '--timings' in command:
            shutil.copyfile(out / 'target/cargo-timings/cargo-timing.html', out / f'{label}.timings.html')
        return (out / f'{label}.stdout').read_text()

    metadata = json.loads(run('metadata', ['cargo', 'metadata', '--locked', '--no-deps', '--format-version=1']))
    (out / 'targets.json').write_text(json.dumps([
        dict(package=p['name'], targets=p['targets']) for p in metadata['packages']
    ], indent=2) + '\n')
    manifest = dict(native_tool=native_tool, collector_sha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(), revision=rev, source_archive_sha256=hashlib.sha256(archive.read_bytes()).hexdigest(),
                    host=platform.uname()._asdict(), cpu_count=os.cpu_count(),
                    toolchain=subprocess.check_output(['rustc', '-Vv'], text=True),
                    cargo=subprocess.check_output(['cargo', '-V'], text=True),
                    inherited_environment={k: env.get(k) for k in ['RUSTFLAGS', 'CARGO_ENCODED_RUSTFLAGS',
                        'CARGO_PROFILE_DEV_DEBUG', 'CARGO_PROFILE_TEST_DEBUG', 'CARGO_INCREMENTAL']},
                    jobs=4, test_threads=4, smoke=args.smoke,
                    limits=['single sequential sample; page cache not flushed; concurrent host load uncontrolled',
                            'compile/link combined in stable Cargo; linker-only unavailable',
                            'per-binary test durations; doctests not measured; RSS not aggregate concurrent memory',
                            'owner probe is a single optimization-barrier body edit, not a large algorithm edit estimate',
                            'no runtime proof/ATP/incremental/parallel coverage claimed'])
    (out / 'method.json').write_text(json.dumps(manifest, indent=2) + '\n')
    selection = ['-p', 'mizar-frontend'] if args.smoke else ['--workspace']
    build = ['cargo', 'test', '--locked', *selection, '--no-run', '--timings', '--message-format=json']
    clean = run('clean', build)
    run('unchanged', build)
    test_path = ('crates/mizar-frontend/tests/determinism.rs' if args.smoke else
                 'crates/mizar-test/src/runner/tests.rs')
    owner_path, needle, replacement = (
        ('crates/mizar-frontend/src/span_bridge.rs',
         '(start <= end).then(|| serde_json::json!([start, end]))',
         '(start <= std::hint::black_box(end)).then(|| serde_json::json!([start, end]))')
        if args.smoke else
        ('crates/mizar-checker/src/binding_env.rs',
         'String::from("binding-env-debug-v1\\n")',
         'String::from(std::hint::black_box("binding-env-debug-v1\\n"))'))
    test_original = (source / test_path).read_text()
    owner_original = (source / owner_path).read_text()
    if owner_original.count(needle) != 1:
        raise SystemExit('owner probe anchor changed; choose and review a new representative edit')
    edits = [('test-edit', test_path, test_original +
              '\n#[test]\nfn perf_a01_compile_probe() { assert_eq!(std::hint::black_box(1), 1); }\n'),
             ('owner-edit', owner_path, owner_original.replace(needle, replacement))]
    (out / 'probes.json').write_text(json.dumps(dict(test=test_path, owner=owner_path,
        owner_before=needle, owner_after=replacement), indent=2) + '\n')
    # Each edit starts from a rebuilt restored baseline, avoiding mixed invalidation.
    for label, relative, edited in edits:
        path = source / relative
        original = path.read_bytes()
        try:
            path.write_text(edited)
            run(label, build)
        finally:
            path.write_bytes(original)
        run(label + '-restore', build)
    run('clippy', ['cargo', 'clippy', '--locked', *selection, '--all-targets', '--all-features', '--', '-D', 'warnings'])
    artifacts = {}
    for line in clean.splitlines():
        message = json.loads(line)
        if message.get('reason') == 'compiler-artifact' and message.get('executable') and message['profile']['test']:
            artifacts[message['executable']] = message['target']
    inventory = []
    for index, (executable, target) in enumerate(sorted(artifacts.items())):
        label = f'target-{index:03d}'
        listing = run(label + '-list', [executable, '--list'])
        run(label + '-run', [executable, '--test-threads=4'])
        inventory.append(dict(label=label, executable=executable, target=target,
                              listed_tests=listing.count(': test\n')))
    (out / 'test-inventory.json').write_text(json.dumps(inventory, indent=2) + '\n')
    print(f'Baseline complete: {out}', flush=True)


if __name__ == '__main__':
    main()
