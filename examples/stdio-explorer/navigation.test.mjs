import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { once } from 'node:events';
import { appendFileSync, cpSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createInterface } from 'node:readline';
import test from 'node:test';

const entry = 'import alto.score as Red, bass.score as Blue;\n' +
  '::= 🎧 =:: lemma Start: 3 = 3 by Red.Pulse, Blue.Pulse;\n';
const echo = 'import bass.tone as Reed, alto.tone as Key;\n' +
  '::= 🪘 =:: lemma Echo: 3 = 3 by Reed.Pulse, Key.Pulse;\n';

function session(t, commands, { target = echo, ...options } = {}) {
  const root = mkdtempSync(join(tmpdir(), 'caller-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  for (const path of ['Cargo.toml', 'Cargo.lock', 'brass', 'wood', 'src/lib.rs']) {
    cpSync(join(import.meta.dirname, 'recital', path), join(root, path), { recursive: true });
  }
  writeFileSync(join(root, 'src/entry.miz'), entry);
  writeFileSync(join(root, 'src/echo.miz'), target);
  return run(root, 'src/entry.miz', commands, options);
}

async function run(root, caller, commands, { editAfter, edit, next } = {}) {
  const child = spawn(process.execPath, [
    join(import.meta.dirname, 'client.mjs'), join(process.env.CARGO_TARGET_DIR, 'debug/mizar'),
    root, caller,
  ], { stdio: ['pipe', 'pipe', 'inherit'], timeout: 15000 });
  const closed = once(child, 'close');
  const lines = [];
  child.stdin.write(commands + '\n');
  if (!editAfter) child.stdin.end('quit\n');
  for await (const line of createInterface({ input: child.stdout })) {
    lines.push(line);
    if (editAfter && line.startsWith(editAfter)) {
      appendFileSync(join(root, edit), ':: edit\n');
      child.stdin.end(next + '\nquit\n');
    }
  }
  assert.deepEqual(await closed, [0, null]);
  const output = lines.join('\n');
  assert.doesNotMatch(output, /No callers|No published match/);
  return output;
}

test('follow a returned caller and back for each version, expiring previous lists', async t => {
  const out = await session(t, '1 35\nref 1\nback\n1 44\nref 3\nref 99\nref ../outside.miz\nref 4\nback');
  const results = out.split('Index ready.\n').slice(1);
  assert.equal(results.length, 6);
  assert.equal((out.match(/expired selection/g) ?? []).length, 3);
  for (const [i, alias] of ['Red', 'Key', 'Red', 'Blue', 'Reed', 'Blue'].entries()) {
    const first = i < 3;
    const result = results[i];
    assert.ok(result.includes(first ? '"lemma Pulse : 3 = 3"\n"Declared in chime 1.2.0 · tone"'
      : '"theorem Pulse : 6 = 6"\n"Declared in chime 2.1.0 · tone"'));
    assert.ok(result.includes(first ? 'Definition\n"brass/src/tone.miz" [1:18, 1:59)'
      : 'Definition\n"wood/src/tone.miz" [0:18, 0:61)'));
    const from = first ? '"src/entry.miz" [1:33, 1:42)' : '"src/entry.miz" [1:44, 1:54)';
    const to = first ? '"src/echo.miz" [1:44, 1:53)' : '"src/echo.miz" [1:32, 1:42)';
    const away = i % 3 === 1;
    assert.ok(result.includes(`"Accessed as ${alias}.Pulse"\n${away ? to : from}`));
    assert.ok(result.includes(`ref ${i + 1}  ${away ? from : to}`));
  }
});

test('an edit preserving the selected range invalidates the list before opening', async t => {
  const out = await session(t, '1 35', {
    editAfter: 'ref 1 ', edit: 'src/echo.miz', next: 'ref 1\nref 1',
  });
  assert.match(out, /stale publication.*\nInvalid position or expired selection/);
  assert.doesNotMatch(out, /Accessed as Key/);
});

test('back refuses an edited original caller', async t => {
  const out = await session(t, '1 35\nref 1', {
    editAfter: 'ref 2 ', edit: 'src/entry.miz', next: 'back',
  });
  assert.match(out, /Accessed as Key.*Stale caller/s);
  assert.equal(out.match(/Accessed as Red/g).length, 1);
});

test('a listed CRLF caller without published imported hover cannot be followed', async t => {
  const out = await session(t, '1 35\nref 1\nback', { target: echo.replaceAll('\n', '\r\n') });
  assert.match(out, /ref 1  "src\/echo.miz".*stale publication.*\nInvalid position or expired selection/s);
  assert.equal(out.match(/Index ready/g).length, 1);
});

test('caller outline returns to the citation only while both callers are current', async t => {
  const root = mkdtempSync(join(tmpdir(), 'harbor-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  for (const name of ['harbor', 'beacon']) {
    const dir = name === 'harbor' ? root : join(root, name);
    mkdirSync(join(dir, 'src'), { recursive: true });
    writeFileSync(join(dir, 'src/lib.rs'), '');
    writeFileSync(join(dir, 'Cargo.toml'),
      `[package]\nname = "${name}"\nversion = "0.1.0"\nedition = "2024"\n` +
      '[package.metadata.mizar]\nedition = "2026"\n');
  }
  appendFileSync(join(root, 'Cargo.toml'), '[dependencies]\nbeacon = { path = "beacon" }\n');
  execFileSync('cargo', ['generate-lockfile', '--offline'], { cwd: root });
  writeFileSync(join(root, 'beacon/src/light.miz'), 'public lemma Signal: 7 = 7 proof thus 7 = 7; end;\n');
  writeFileSync(join(root, 'src/launch.miz'), 'import beacon.light as East;\nlemma Launch: 7 = 7 by East.Signal;\n');
  writeFileSync(join(root, 'src/dock.miz'), 'import beacon.light as West;\n' +
    '::= 🚢 =:: theorem Dock: 7 = 7 by West.Signal;\nlemma Berth: 8 = 8;\n');
  const commands = '1 26\nref 1\nsymbols\ngo 2 6';
  const out = await run(root, 'src/launch.miz', commands + '\nreturn\nback');
  assert.match(out, /Accessed as West.Signal.*Syntax outline for "src\/dock.miz".*"Dock" theorem .*\[1:19, 1:23\)/s);
  assert.ok(out.includes('Declaration "lemma Berth: 8 = 8;"\nReturned to "src/dock.miz" at 1:34 '));
  assert.match(out, /Returned to .*Index ready.*Accessed as East.Signal/s);
  for (const edit of ['src/dock.miz', 'src/launch.miz']) {
    const stale = await run(root, 'src/launch.miz', commands, {
      editAfter: 'Declaration ', edit, next: 'return\nback',
    });
    assert.match(stale, /Declaration .*\nStale .*Results discarded\. Restart\.$/);
    assert.doesNotMatch(stale, /Returned to/);
  }
});
