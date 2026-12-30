import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createInterface } from 'node:readline';
import test from 'node:test';
import { pathToFileURL } from 'node:url';

const files = ['src/round.miz', 'src/coda.miz', 'brass/src/tone.miz', 'wood/src/tone.miz'];
const declaration = '::= 🔔 =:: public lemma Ring: 7 = 7 proof';
const calls = ['Round', 'Final'].map(label => `::= 🎶 =:: lemma ${label}: 7 = 7 by Sun.Ring, Sky.Ring;`);
const empty = 'No history in that direction.';

async function session(t, commands, edit) {
  const root = mkdtempSync(join(tmpdir(), 'quartet-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  for (const name of ['Cargo.toml', 'Cargo.lock', 'brass', 'wood', 'src/lib.rs']) {
    cpSync(join(import.meta.dirname, 'recital', name), join(root, name), { recursive: true });
  }
  files.forEach((name, i) => writeFileSync(join(root, name), i < 2
    ? `import alto.tone as Sun, bass.tone as Sky;\r\n${calls[i]}\r\n`
    : `${declaration}\r\n  thus 7 = 7; end;\r\n`));
  const child = spawn(process.execPath, [
    join(import.meta.dirname, 'client.mjs'), join(process.env.CARGO_TARGET_DIR, 'debug/mizar'),
    root, files[0], '--history', ...files.slice(1),
  ], { stdio: ['pipe', 'pipe', 'inherit'], timeout: 15000 });
  const closed = once(child, 'close');
  child.stdin.write(commands + '\n');
  if (!edit) child.stdin.end('quit\n');
  const output = [];
  for await (const line of createInterface({ input: child.stdout })) {
    output.push(line.replace(pathToFileURL(root).href + '/', ''));
    if (edit && line.includes(' at 0:18 ')) {
      const path = join(root, edit);
      writeFileSync(path, readFileSync(path, 'utf8').replaceAll('\r\n', '\n'));
      child.stdin.end('back\nquit\n');
    }
  }
  assert.deepEqual(await closed, [0, null]);
  assert.deepEqual(output.splice(0, 5), [
    ...files.map((name, i) => `${i + 1} "${name}" version 1`),
    'go DOCUMENT LINE COLUMN | back | forward | close DOCUMENT | quit',
  ]);
  return output;
}

const brass = `"brass/src/tone.miz" version 1 [0:18, 1:18) at 0:18 "${declaration}"`;
const wood = `"wood/src/tone.miz" version 1 [0:18, 1:18) at 0:18 "${declaration}"`;
const round = `"src/round.miz" version 1 [1:33, 1:41) at 1:36 "${calls[0]}"`;
const coda = `"src/coda.miz" version 1 [1:43, 1:51) at 1:46 "${calls[1]}"`;

test('history forks across identical declarations and returns to the exact caller', async t => {
  assert.deepEqual(await session(t,
    'go 1 1 36\nback\nforward\ngo 2 1 46\nback\nback\nforward\nback\ngo 1 1 50\nforward\nback\nback'),
  [brass, round, brass, wood, coda, brass, coda, brass, wood, empty,
    `"src/round.miz" version 1 [1:43, 1:51) at 1:50 "${calls[0]}"`, brass]);
});

test('split surrogate and closed files supply no lines and close drops both directions', async t => {
  assert.deepEqual(await session(t,
    'go 1 1 5\ngo 2 1 46\ngo 1 1 36\nback\nclose 3\nforward\nback\ngo 3 0 18\ngo 1 1 36'),
  ['Invalid open document or UTF-16 position.', wood, brass, round, 'Document closed. History cleared.',
    empty, empty, 'Invalid open document or UTF-16 position.', 'No confirmed definition in an open document.']);
});

for (const name of [files[0], files[2]]) {
  test(`back discards history on a newline-only edit to ${name}`, async t => {
    assert.deepEqual(await session(t, 'go 1 1 36', name),
      [brass, 'Saved source changed or unavailable. History discarded.']);
  });
}
