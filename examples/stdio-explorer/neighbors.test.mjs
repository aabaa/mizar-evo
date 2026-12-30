import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createInterface } from 'node:readline';
import test from 'node:test';
import { pathToFileURL } from 'node:url';

async function session(t, text, commands, edit = text) {
  const root = mkdtempSync(join(tmpdir(), 'neighbors-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  cpSync(join(import.meta.dirname, 'recital'), root, { recursive: true });
  const file = join(root, 'src/parts.miz');
  writeFileSync(file, text);
  const child = spawn(process.execPath, [
    join(import.meta.dirname, 'client.mjs'), join(process.env.CARGO_TARGET_DIR, 'debug/mizar'),
    root, 'src/parts.miz', '--neighbors',
  ], { stdio: ['pipe', 'pipe', 'inherit'], timeout: 15000 });
  const closed = once(child, 'close');
  const output = [];
  for await (const line of createInterface({ input: child.stdout })) {
    output.push(line);
    if (line === 'select LINE COLUMN | contain LINE COLUMN | quit') {
      if (edit !== text) writeFileSync(file, edit);
      child.stdin.end(commands + '\nquit\n');
    }
  }
  assert.deepEqual(await closed, [0, null]);
  assert.equal(readFileSync(file, 'utf8'), edit);
  assert.deepEqual(output.splice(0, 2), [
    JSON.stringify(pathToFileURL(file).href) + ' v1. Syntax outline may be partial.',
    'select LINE COLUMN | contain LINE COLUMN | quit',
  ]);
  return output;
}

test('equal field names keep their own parents and immediate siblings', async t => {
  const text = 'definition\r\n  struct Harp where\r\n    field tone -> set;\r\n    field cord -> set;\r\n' +
    '  end;\r\n  struct Horn where\r\n    field tone -> set;\r\n  end;\r\nend;\r\n';
  const harp = '"Harp" "struct" selectionRange [1:9, 1:13) range [1:2, 4:6)';
  const horn = '"Horn" "struct" selectionRange [5:9, 5:13) range [5:2, 7:6)';
  const tone = '"tone" "field" selectionRange [2:10, 2:14) range [2:4, 2:22)';
  const cord = '"cord" "field" selectionRange [3:10, 3:14) range [3:4, 3:22)';
  assert.deepEqual(await session(t, text,
    'select 2 10\nselect 2 14\ncontain 3 14\ncontain 2 22\nselect 6 11\ncontain 7 6'), [
    'Current ' + tone, 'Parent ' + harp, 'Previous none', 'Next ' + cord,
    'No name here.',
    'Current ' + cord, 'Parent ' + harp, 'Previous ' + tone, 'Next none',
    'Current ' + harp, 'Parent none', 'Previous none', 'Next ' + horn,
    'Current "tone" "field" selectionRange [6:10, 6:14) range [6:4, 6:22)',
    'Parent ' + horn, 'Previous none', 'Next none',
    'No declaration here.',
  ]);
});

test('raw UTF-16 distinguishes duplicate labels, misses and invalid positions', async t => {
  const text = '::= 🎺 =:: lemma Tune: 3 = 3;\r\ntheorem Tune: 6 = 6;\n';
  const invalid = 'Invalid command or UTF-16 position.';
  assert.deepEqual(await session(t, text, 'select 0 5\ncontain 3 0\nselect 1 99\ncontain 0 6\nselect 1 8'), [
    invalid, invalid, invalid, 'No declaration here.',
    'Current "Tune" "theorem" selectionRange [1:8, 1:12) range [1:0, 1:20)',
    'Parent none', 'Previous "Tune" "lemma" selectionRange [0:17, 0:21) range [0:11, 0:29)', 'Next none',
  ]);
});

test('a newline-only edit after opening discards the whole neighborhood', async t => {
  const text = 'lemma Beat: 4 = 4;\r\nlemma Rest: 5 = 5;\r\n';
  assert.deepEqual(await session(t, text, 'contain 0 1', text.replaceAll('\r\n', '\n')),
    ['Stale or unavailable source. Results discarded. Restart.']);
});
