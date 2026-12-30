// Node 22 on Linux. One saved caller, one outstanding request.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import {
  accessSync, closeSync, constants, existsSync, fstatSync, lstatSync, openSync,
  readFileSync, realpathSync, statSync,
} from 'node:fs';
import { basename, isAbsolute, join, resolve } from 'node:path';
import { createInterface } from 'node:readline';
import { setTimeout as delay } from 'node:timers/promises';
import { fileURLToPath, pathToFileURL } from 'node:url';

const [, , executable, workspace, caller, mode] = process.argv;
const symbols = mode === '--symbols';
assert(process.argv.length === (symbols ? 6 : 5) && isAbsolute(executable),
  'Usage: node client.mjs /absolute/path/to/mizar workspace src/caller.miz [--symbols]');
const binary = realpathSync(executable);
assert(basename(binary) === 'mizar' && statSync(binary).isFile(), 'Expected a trusted local mizar');
accessSync(binary, constants.X_OK);
const root = realpathSync(workspace);
assert(root !== '/' && root === resolve(workspace), 'Choose a canonical workspace directory');
for (const name of ['Cargo.toml', 'Cargo.lock']) assert(lstatSync(join(root, name)).isFile());
for (const name of ['mizar.pkg', 'mizar.workspace']) assert(!existsSync(join(root, name)));

// Descend one component at a time from a pinned directory. Never follow
// a workspace symlink, even if a directory is replaced between checks.
const directory = constants.O_DIRECTORY | constants.O_NOFOLLOW;
const base = openSync(root, directory);
function source(name) {
  const parts = name.split('/');
  assert(name.endsWith('.miz') && parts.every(p => p && p !== '.' && p !== '..'),
    'Expected a relative .miz path inside the workspace');
  let fd = base;
  try {
    for (const part of parts.slice(0, -1)) {
      const next = openSync(`/proc/self/fd/${fd}/${part}`, directory);
      if (fd !== base) closeSync(fd);
      fd = next;
    }
    const leaf = `/proc/self/fd/${fd}/${parts.at(-1)}`;
    assert(lstatSync(leaf).isFile(), 'Expected a regular source');
    const file = openSync(leaf, constants.O_NOFOLLOW | constants.O_NONBLOCK);
    try {
      const stat = fstatSync(file);
      assert(stat.isFile() && stat.nlink === 1, 'Expected a single regular source');
      return new TextDecoder('utf-8', { fatal: true, ignoreBOM: true }).decode(readFileSync(file));
    } finally {
      closeSync(file);
    }
  } finally {
    if (fd !== base) closeSync(fd);
  }
}

const text = source(caller);
const version = 1;
const lines = text.split(/\r\n?|\n/);
const uri = pathToFileURL(join(root, caller)).href;
const textDocument = { uri };
const server = spawn(binary, ['lsp'], { cwd: root, stdio: ['pipe', 'pipe', 'inherit'] });
const closed = once(server, 'close');
const input = createInterface({ input: process.stdin, terminal: false });
const answers = input[Symbol.asyncIterator]();

function send(method, params, id) {
  const body = JSON.stringify({ jsonrpc: '2.0', id, method, params });
  server.stdin.write(`Content-Length: ${Buffer.byteLength(body)}\r\n\r\n${body}`);
}

// Locked Cargo sends ordered replies without diagnostic notifications.
const chunks = server.stdout[Symbol.asyncIterator]();
let bytes = Buffer.alloc(0);
let sequence = 0;
async function request(method, params) {
  send(method, params, ++sequence);
  const timeout = setTimeout(() => server.kill(), 10000);
  try {
    while (true) {
      const end = bytes.indexOf('\r\n\r\n');
      if (end >= 0) {
        const header = /^Content-Length: (\d+)$/i.exec(bytes.toString('ascii', 0, end));
        assert(header, 'Invalid LSP header');
        const next = end + 4 + Number(header[1]);
        if (bytes.length >= next) {
          const reply = JSON.parse(bytes.toString('utf8', end + 4, next));
          bytes = bytes.subarray(next);
          assert(reply.jsonrpc === '2.0' && reply.id === sequence && !reply.error &&
            'result' in reply, `Unexpected reply to ${method}`);
          return reply.result;
        }
      }
      const chunk = await chunks.next();
      assert(!chunk.done, 'Server exited or timed out');
      bytes = Buffer.concat([bytes, chunk.value]);
    }
  } finally {
    clearTimeout(timeout);
  }
}

function valid(rows, { line, character }) {
  return Number.isSafeInteger(line) && line >= 0 && line < rows.length &&
    Number.isSafeInteger(character) && character >= 0 && character <= rows[line].length &&
    !/[\uDC00-\uDFFF]/.test(rows[line].charAt(character));
}

async function browseSymbols() {
  // JS offsets count UTF-16 units. Keep the original breaks for multiline excerpts.
  const starts = [0];
  for (const match of text.matchAll(/\r\n?|\n/g)) starts.push(match.index + match[0].length);
  function offset(position) {
    assert(valid(lines, position), 'Invalid UTF-16 endpoint');
    return starts[position.line] + position.character;
  }
  function span({ start, end }) {
    return `[${start.line}:${start.character}, ${end.line}:${end.character})`;
  }

  console.log(`Syntax outline for ${JSON.stringify(caller)} v${version}. Recovery and unsupported syntax may leave it partial.`);
  console.log('Enter list [NAME|* [KIND]], go LINE COLUMN (zero-based UTF-16 inside a name), or quit.');
  for await (const answer of answers) {
    const query = answer.trim();
    if (query === 'quit') break;
    const list = /^list(?:\s+(\S+)(?:\s+(\S+))?)?$/.exec(query);
    const go = /^go\s+(\d+)\s+(\d+)$/.exec(query);
    const position = go && { line: Number(go[1]), character: Number(go[2]) };
    if (!list && (!position || !valid(lines, position))) {
      console.log('Invalid command or UTF-16 position.');
      continue;
    }
    const [, nameFilter = '*', kindFilter] = list ?? [];
    const cursor = position && offset(position);
    const matches = [];
    function visit(items, parent = '') {
      assert(Array.isArray(items), 'Expected hierarchical document symbols');
      for (const { name, kind, detail, range, selectionRange, children } of items) {
        const from = offset(range.start), to = offset(range.end);
        const start = offset(selectionRange.start), end = offset(selectionRange.end);
        assert(from <= start && start < end && end <= to && text.slice(start, end) === name,
          'Invalid symbol range or name');
        const filtered = (nameFilter === '*' || nameFilter === name) &&
          (!kindFilter || kindFilter === detail || kindFilter === String(kind));
        if (go ? start <= cursor && cursor < end : filtered) {
          const label = `${JSON.stringify(parent + name)} ${detail} (${kind})`;
          matches.push(`${label} selectionRange ${span(selectionRange)} range ${span(range)}` +
            (go ? `\nDeclaration ${JSON.stringify(text.slice(from, to))}` : ''));
        }
        if (children !== undefined) visit(children, parent + name + '.');
      }
    }
    const result = await request('textDocument/documentSymbol', { textDocument });
    if (result !== null) visit(result);
    // Replies are unversioned. We open one immutable version and recheck its raw source.
    let current;
    try {
      current = source(caller) === text && realpathSync(`/proc/self/fd/${base}`) === root;
    } catch {
      current = false;
    }
    if (!current) {
      console.log('Stale or unreadable source. Results discarded. Restart.');
      break;
    }
    if (result === null) console.log('Outline unavailable.');
    else if (!result.length) console.log('Empty outline. No symbols returned.');
    else if (!matches.length) console.log('No match in the returned outline.');
    else if (go && matches.length !== 1) console.log('Ambiguous position. No declaration selected.');
    else console.log(matches.join('\n'));
  }
}

function references(position, includeDeclaration) {
  return request('textDocument/references', { textDocument, position, context: { includeDeclaration } });
}

// Keep only a position to probe readiness after a miss. Never reuse old results.
let probe;
async function explore(position) {
  const params = { textDocument, position };
  let hover = await request('textDocument/hover', params);
  if (!probe && hover === null) {
    // Allow the server's 300 ms quiet period. Time alone cannot establish readiness.
    console.log('Waiting for publication. Retrying hover once.');
    await delay(350);
    hover = await request('textDocument/hover', params);
  }
  const definition = await request('textDocument/definition', params);
  const uses = await references(position, false);
  const all = await references(position, true);
  if (hover === null && definition === null && uses === null && all === null) {
    if (!probe) return 'Publication unavailable or no match. Try a known citation.';
    if (await references(probe, true) !== null) return 'Index ready. No published match here.';
    probe = undefined;
    return 'Stale publication. Discard results and restart.';
  }
  if (!uses || !all || Boolean(hover) !== Boolean(definition)) {
    probe = undefined;
    return 'Incomplete or stale publication. Results discarded.';
  }
  const files = new Map([[caller, lines]]);
  function location({ uri, range: { start, end } }) {
    assert(uri.startsWith('file:///') && !/[?#\\]/.test(uri), 'Expected a local file URI');
    const path = fileURLToPath(uri);
    assert(path === decodeURIComponent(uri.slice(7)) && path.startsWith(root + '/'),
      'Refusing a location outside the workspace or a normalized URI');
    const name = path.slice(root.length + 1);
    if (!files.has(name)) files.set(name, source(name).split(/\r\n?|\n/));
    const rows = files.get(name);
    assert(valid(rows, start) && valid(rows, end) && (start.line < end.line ||
      (start.line === end.line && start.character < end.character)), 'Invalid UTF-16 range');
    return `${JSON.stringify(name)} [${start.line}:${start.character}, ${end.line}:${end.character}) ${JSON.stringify(rows[start.line])}`;
  }

  const output = ['Index ready.'];
  if (hover) {
    assert(hover.contents.kind === 'plaintext');
    output.push('Hover', ...hover.contents.value.split('\n').map(s => JSON.stringify(s)),
      location({ uri, range: hover.range }), 'Definition', location(definition));
  } else {
    output.push('No imported hover or definition here.');
  }
  output.push('References (includeDeclaration=false)', ...uses.map(location),
    'References (includeDeclaration=true)', ...all.map(location));
  if (!uses.length) output.push('No callers.');
  // Recheck the complete index after reading the lines, before showing any of them.
  if (JSON.stringify(await references(position, true)) !== JSON.stringify(all)) {
    probe = undefined;
    return 'Stale publication. Results discarded. Restart.';
  }
  probe = position;
  return output.join('\n');
}

async function browseCitations() {
  console.log('Enter line and UTF-16 column (zero-based), or quit.');
  lines.forEach((line, i) => console.log(i, JSON.stringify(line)));
  for await (const answer of answers) {
    if (answer.trim() === 'quit') break;
    const match = /^(\d+)\s+(\d+)$/.exec(answer.trim());
    const position = match && { line: Number(match[1]), character: Number(match[2]) };
    if (!position || !valid(lines, position)) {
      console.log('Invalid position. Enter line and UTF-16 column.');
      continue;
    }
    const result = await explore(position);
    if (source(caller) !== text) {
      console.log('Stale caller. Results discarded. Restart.');
      break;
    }
    console.log(result);
  }
}

try {
  const { capabilities } = await request('initialize', {
    processId: process.pid, rootUri: pathToFileURL(root).href,
    capabilities: symbols ? { textDocument: { documentSymbol: { hierarchicalDocumentSymbolSupport: true } } } : {},
  });
  assert(capabilities.positionEncoding === 'utf-16');
  if (symbols) assert(capabilities.documentSymbolProvider);
  else assert(capabilities.hoverProvider && capabilities.definitionProvider && capabilities.referencesProvider);
  send('initialized', {});
  send('textDocument/didOpen', { textDocument: { uri, languageId: 'mizar', version, text } });
  if (symbols) await browseSymbols();
  else await browseCitations();
  send('textDocument/didClose', { textDocument });
  assert.equal(await request('shutdown', null), null);
  send('exit');
  server.stdin.end();
  assert.equal((await closed)[0], 0);
} finally {
  input.close();
  closeSync(base);
  if (server.exitCode === null) server.kill();
}
