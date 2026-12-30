import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { once } from 'node:events';
import {
  appendFileSync, cpSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createInterface } from 'node:readline';
import test from 'node:test';

const entry = 'import alto.score as Red, bass.score as Blue;\n' +
  '::= 🎧 =:: lemma Start: 3 = 3 by Red.Pulse, Blue.Pulse;\n';
const echo = 'import bass.tone as Reed, alto.tone as Key;\n' +
  '::= 🪘 =:: lemma Echo: 3 = 3 by Reed.Pulse, Key.Pulse;\n';

function session(t, commands, { target = echo, ...options } = {}) {
  return run(recital(t, target), 'src/entry.miz', commands, options);
}

function recital(t, target) {
  const root = mkdtempSync(join(tmpdir(), 'caller-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  for (const path of ['Cargo.toml', 'Cargo.lock', 'brass', 'wood', 'src/lib.rs']) {
    cpSync(join(import.meta.dirname, 'recital', path), join(root, path), { recursive: true });
  }
  writeFileSync(join(root, 'src/entry.miz'), entry);
  writeFileSync(join(root, 'src/echo.miz'), target);
  return root;
}

async function run(root, caller, commands, { editAfter, edit, lfOnly, next, record } = {}) {
  const child = spawn(process.execPath, [
    join(import.meta.dirname, 'client.mjs'), join(process.env.CARGO_TARGET_DIR, 'debug/mizar'),
    root, caller, ...(record ? ['--doc', record] : []),
  ], { stdio: ['pipe', 'pipe', 'inherit'], timeout: 15000 });
  const closed = once(child, 'close');
  const lines = [];
  child.stdin.write(commands + '\n');
  if (!editAfter) child.stdin.end('quit\n');
  for await (const line of createInterface({ input: child.stdout })) {
    lines.push(line);
    if (editAfter && line.startsWith(editAfter)) {
      const file = join(root, edit);
      if (lfOnly) {
        const raw = readFileSync(file, 'utf8');
        assert.ok(raw.includes('\r\n'));
        writeFileSync(file, raw.replaceAll('\r\n', '\n'));
      } else appendFileSync(file, ':: edit\n');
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

const savedEcho = echo.replaceAll('\n', '\r\n');
const brass = 'brass/src/tone.miz';

function pulse(alias, number, raw) {
  const red = `"src/entry.miz" [1:33, 1:42) ${JSON.stringify(entry.split('\n')[1])}`;
  const key = `"src/echo.miz" [1:44, 1:53) ${JSON.stringify(echo.split('\n')[1])}`;
  const lines = raw.trimEnd().split(/\r?\n/);
  const line = lines.findIndex(s => s.includes('lemma Pulse'));
  const start = lines[line].indexOf('lemma Pulse');
  const name = lines[line].indexOf('Pulse');
  const excerpt = JSON.stringify(lines[line]);
  const definition = `"${brass}" [${line}:${start}, ${lines.length - 1}:${lines.at(-1).length}) ${excerpt}`;
  const label = `"${brass}" [${line}:${name}, ${line}:${name + 'Pulse'.length}) ${excerpt}`;
  return [
    'Index ready.', 'Hover', '"lemma Pulse : 3 = 3"', '"Declared in chime 1.2.0 · tone"',
    `"Accessed as ${alias}.Pulse"`, alias === 'Red' ? red : key, 'Definition', definition,
    'References (includeDeclaration=false)',
    alias === 'Red' ? `ref ${number}  ${key}` : key, alias === 'Key' ? `ref ${number}  ${red}` : red,
    'References (includeDeclaration=true)', label, key, red,
  ].join('\n');
}

function replies(out) {
  // Omit the prompt, initial source listing and optional retry notice only.
  return out.split('\n').slice(1 + entry.split('\n').length)
    .filter(line => line !== 'Waiting for publication. Retrying hover once.').join('\n');
}

test('saved CRLF caller follows Red.Pulse to Key.Pulse and back to Red.Pulse', async t => {
  const root = recital(t, savedEcho);
  const raw = readFileSync(join(root, brass), 'utf8');
  const out = await run(root, 'src/entry.miz', '1 35\nref 1\nback');
  assert.equal(readFileSync(join(root, 'src/echo.miz'), 'utf8'), savedEcho);
  assert.equal(replies(out), [pulse('Red', 1, raw), pulse('Key', 2, raw), pulse('Red', 3, raw)].join('\n'));
});

test('saved CRLF initial null is inconclusive and a raw edit expires the published selection', async t => {
  const root = recital(t, savedEcho);
  const raw = readFileSync(join(root, brass), 'utf8');
  const out = await run(root, 'src/entry.miz', '0 0\n1 35', {
    editAfter: 'ref 1 ', edit: 'src/echo.miz', lfOnly: true, next: 'ref 1\nref 1',
  });
  assert.equal(readFileSync(join(root, 'src/echo.miz'), 'utf8'), echo);
  assert.equal(replies(out), [
    'Publication unavailable or no match. Try a known citation.',
    pulse('Red', 1, raw),
    'Incomplete or stale publication. Results discarded. Restart.',
    'Invalid position or expired selection. Use a listed ref or a valid position.',
  ].join('\n'));
});

test('saved CRLF caller loses its saved citation position on a newline-only edit', async t => {
  const root = recital(t, savedEcho);
  const raw = readFileSync(join(root, brass), 'utf8');
  const out = await run(root, 'src/entry.miz', '1 35\nref 1\nsymbols', {
    editAfter: '"Echo" lemma ', edit: 'src/echo.miz', lfOnly: true, next: 'return\nback',
  });
  const [before, ...outline] = replies(out).split('\nSyntax outline for ');
  assert.equal(before, [pulse('Red', 1, raw), pulse('Key', 2, raw)].join('\n'));
  assert.equal(outline.length, 1);
  assert.match(outline[0], /^"src\/echo\.miz" v1\./);
  assert.match(outline[0], /"Echo" lemma .*\nStale or unreadable source or outline\. Results discarded\. Restart\.$/);
});

test('saved CRLF Doc and explorer identify the same original Pulse across versions', async t => {
  const root = recital(t, savedEcho);
  const file = join(root, brass);
  const raw = ':: Brass section\r\n::= 🎺🎵 =:: public lemma Pulse: 3\r\n  = 3 proof thus 3 = 3; end;\r\n';
  writeFileSync(file, raw);
  const binary = join(process.env.CARGO_TARGET_DIR, 'debug/mizar');
  const html = join(root, 'docs/index.html');
  execFileSync(binary, ['doc', '--locked', '--offline'], { cwd: root });
  const original = readFileSync(html);
  // Keep the first page beyond recital's workspace cleanup, even if regeneration fails.
  const evidence = join(mkdtempSync(join(tmpdir(), 'pulse-crlf-')), 'index.html');
  writeFileSync(evidence, original);
  t.diagnostic(`Original CRLF HTML saved at ${evidence}`);
  assert.deepEqual(readFileSync(evidence), original);
  const page = original.toString('utf8');
  const rows = [...page.matchAll(/<li><a id="index-(source-\d+)" href="#\1">Pulse<\/a> · (.*?)<\/li>/g)];
  assert.equal(rows.length, 2);
  const owner = 'chime 1.2.0 · tone';
  const start = raw.indexOf('lemma Pulse');
  // Doc counts scalars from one. pulse() counts UTF-16 units from zero in the saved lines.
  const prefix = raw.slice(0, start).split('\r\n');
  const location = `${owner} · ${brass}:${prefix.length}`;
  const column = [...prefix.at(-1)].length + 1;
  const heading = raw.slice(start, raw.indexOf(' proof'));
  const [, anchor, row] = rows.find(([, , text]) => text.startsWith(`lemma · ${location}<br>`));
  const [, other, wood] = rows.find(([, , text]) =>
    text.startsWith('theorem · chime 2.1.0 · tone · wood/src/tone.miz:1<br>'));
  assert.notEqual(anchor, other);
  for (const [id, text, direct, via] of [[anchor, row, 'Key', 'Red'], [other, wood, 'Reed', 'Blue']]) {
    assert.equal(text.split('<br>In ').length, 3);
    assert.ok(text.includes(`In echo: <a href="#${id}">${direct}.Pulse</a> · `));
    assert.ok(text.includes(`In entry: <a href="#${id}">${via}.Pulse</a> (re-export via score)`));
  }
  const parts = page.split(`<div id="${anchor}">`);
  assert.equal(parts.length, 2);
  const detail = parts[1].split('</div>')[0];
  assert.ok(detail.includes(`Original declaration · ${location}:${column}</summary><pre><code>${heading}</code>`));
  for (const alias of ['Red', 'Key']) {
    assert.ok(page.includes(`href="../${brass}">${alias}.Pulse</a> from ${owner}<br><code>lemma Pulse : 3 = 3</code>`));
  }

  assert.equal(readFileSync(file, 'utf8'), raw);
  const out = await run(root, 'src/entry.miz', '1 35\nref 1', {
    editAfter: 'ref 2 ', edit: brass, lfOnly: true, next: 'back',
  });
  assert.equal(replies(out), [pulse('Red', 1, raw), pulse('Key', 2, raw),
    'Incomplete or stale publication. Results discarded. Restart.'].join('\n'));
  // The old static page still exists, but its CRLF heading no longer witnesses this source.
  assert.equal(readFileSync(file, 'utf8'), raw.replaceAll('\r\n', '\n'));
  assert.equal(readFileSync(html, 'utf8'), page);
  const archive = join(root, 'docs-crlf');
  assert.equal(lstatSync(archive, { throwIfNoEntry: false }), undefined);
  renameSync(join(root, 'docs'), archive);
  const archived = join(archive, 'index.html');
  assert.deepEqual(readFileSync(archived), original);
  execFileSync(binary, ['doc', '--locked', '--offline'], { cwd: root });
  assert.deepEqual(readFileSync(archived), original);
  const current = readFileSync(html, 'utf8');
  assert.ok(!current.includes(heading));
  const refreshed = heading.replace('\r\n', '\n');
  assert.ok(current.includes(`Original declaration · ${location}:${column}</summary><pre><code>${refreshed}</code>`));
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

test('original Doc positions select only the saved public headings in their own outline', async t => {
  const root = mkdtempSync(join(tmpdir(), 'lantern-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  mkdirSync(join(root, 'src'));
  writeFileSync(join(root, 'src/lib.rs'), '');
  writeFileSync(join(root, 'Cargo.toml'),
    '[package]\nname = "beacon"\nversion = "0.3.0"\nedition = "2024"\n\n[package.metadata.mizar]\nedition = "2026"\n');
  execFileSync('cargo', ['generate-lockfile', '--offline'], { cwd: root });
  const file = 'src/lantern.miz';
  const north = 'lemma North: 9\r\n  = 9', south = 'theorem South: 8 = 8';
  const first = `public ${north} proof thus 9 = 9; end;`;
  const second = `public ${south} proof thus 8 = 8; end;`;
  const raw = `:: Lights\r\n::= 🧭🌟 =:: ${first}\r\n${second}\r\n`;
  writeFileSync(join(root, file), raw);
  const inputs = ['Cargo.toml', 'Cargo.lock', file];
  const before = execFileSync('sha256sum', inputs, { cwd: root });
  const binary = join(process.env.CARGO_TARGET_DIR, 'debug/mizar');
  execFileSync(binary, ['doc', '--locked', '--offline'], { cwd: root });
  assert.deepEqual(execFileSync('sha256sum', inputs, { cwd: root }), before);
  const page = readFileSync(join(root, 'docs/index.html'), 'utf8');
  const entries = [[2, 19, 'North', north], [4, 8, 'South', south]];
  for (const [line, column, label, heading] of entries) {
    assert.ok(page.includes(`>${label}</a> · `));
    assert.ok(page.includes(`Original declaration · beacon 0.3.0 · lantern · ${file}:${line}:${column}` +
      `</summary><pre><code>${heading}</code>`));
  }
  const sums = before.toString() + execFileSync('sha256sum', ['docs/index.html'], { cwd: root });
  const record = sums + JSON.stringify(entries);
  const out = await run(root, file, '2:19 South\n2:21 North\n2:19 North\n4:8 South', { record });
  assert.ok(out.endsWith([
    'Unsupported or ambiguous Doc entry.', 'Unsupported or ambiguous Doc entry.',
    `Heading ${JSON.stringify(north)} selectionRange [1:26, 1:31) range [1:13, 2:28)`,
    `Declaration ${JSON.stringify(first)}`,
    `Heading "${south}" selectionRange [3:15, 3:20) range [3:0, 3:50)`,
    `Declaration "${second}"`,
  ].join('\n')));
  assert.ok(!out.includes(root));
  const wrong = await run(root, file, '2:19 North\n4:8 South', {
    record: sums + JSON.stringify([[2, 19, 'North', north.replace('9', '8')], entries[1], entries[1]]),
  });
  assert.match(wrong, /No unique matching declaration.*\nUnsupported or ambiguous Doc entry\.$/);
  assert.doesNotMatch(wrong, /Heading |Declaration /);
  const stale = await run(root, file, '4:8 South', {
    record, editAfter: 'Declaration ', edit: file, lfOnly: true, next: '2:19 North',
  });
  assert.match(stale, /Declaration "public theorem South.*\nStale Doc or source\. Results discarded\. Restart\.$/);
  assert.doesNotMatch(stale, /North/);
  assert.equal(readFileSync(join(root, file), 'utf8'), raw.replaceAll('\r\n', '\n'));
  for (const changed of [file, 'Cargo.toml']) {
    if (changed === 'Cargo.toml') {
      writeFileSync(join(root, file), raw);
      const manifest = join(root, changed);
      writeFileSync(manifest, readFileSync(manifest, 'utf8').replace('0.3.0', '0.4.0'));
    }
    assert.throws(() => execFileSync(process.execPath, [
      join(import.meta.dirname, 'client.mjs'), binary, root, file, '--doc', record,
    ], { input: '2:19 North\nquit\n', timeout: 15000 }), error =>
      error.status === 1 && error.stdout.toString() === 'Stale or unsupported Doc generation. No declaration selected.\n');
  }
});
