import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';

function view(t, text, line, column, input = '') {
  const root = mkdtempSync(join(tmpdir(), 'lantern-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  mkdirSync(join(root, 'src'));
  writeFileSync(join(root, 'Cargo.toml'), `[package]
name = "lantern"
version = "0.1.0"
edition = "2024"
[package.metadata.mizar]
edition = "2026"
`);
  writeFileSync(join(root, 'src/lib.rs'), '');
  execFileSync('cargo', ['generate-lockfile', '--offline'], { cwd: root });
  const file = join(root, 'src/glow.miz');
  writeFileSync(file, text);
  const output = execFileSync(process.execPath, [
    join(import.meta.dirname, 'client.mjs'), join(process.env.CARGO_TARGET_DIR, 'debug/mizar'),
    root, 'src/glow.miz', '--tokens', String(line), String(column),
  ], { input, encoding: 'utf8', timeout: 15000 });
  assert.equal(readFileSync(file, 'utf8'), text);
  return output;
}

test('raw UTF-16 declaration and context retain only the returned syntax spans', t => {
  const text = ':: outside above\n:: lamp 🏮\t\x1b[31m\x7f\x9b\u202e\u2066\u2028\u2029\r\n' +
    '::= 🪔 =:: theorem Wick:\r\n  37 ::= light 🕯\r\n  lantern\r\n  🔥 =:: = 37;\r\n' +
    'lemma Shade: 9 = 9;\n:: outside below\n';
  assert.equal(view(t, text, 4, 5), String.raw`"src/glow.miz" v1  "Wick" "theorem" (14)  Syntax tokens.
Name 2:[19,23)  Declaration [2:11, 5:14)
  1  ":: lamp 🏮\t\u001b[31m\u007f\u009b\u202e\u2066\u2028\u2029"
     [0,22) comment
> 2  "::= 🪔 =:: theorem Wick:"
     [0,10) comment  [11,18) keyword
> 3  "  37 ::= light 🕯"
     [2,4) number  [5,17) comment
> 4  "  lantern"
     [0,9) comment
> 5  "  🔥 =:: = 37;"
     [0,8) comment  [9,10) operator
  6  "lemma Shade: 9 = 9;"
     [0,5) keyword  [13,14) number  [15,16) operator
`);
});

test('select the inner declaration and exclude its end', t => {
  const text = 'definition\r\n  struct Beam where\r\n    field lens -> set;\r\n  end;\r\nend;\r\n';
  assert.match(view(t, text, 2, 4), /"lens" "field" .*\nName 2:\[10,14\)  Declaration \[2:4, 2:22\)/);
  assert.match(view(t, text, 2, 22), /"Beam" "struct"/);
});

test('empty responses and cancellation are separate outcomes', t => {
  assert.equal(view(t, 'Moonglow', 0, 0), 'Outline empty. Tokens empty.\n');
  assert.equal(view(t, ':: no declarations here 🛶\r\n', 0, 0), 'Outline empty. Syntax tokens.\n');
  assert.equal(view(t, 'lemma Spark: thesis;', 0, 6, 'cancel\n'), 'Cancelled. Results discarded.\n');
});
