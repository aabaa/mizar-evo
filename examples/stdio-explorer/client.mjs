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

const [, , executable, workspace, caller, option] = process.argv;
const neighbors = option === '--neighbors';
assert(process.argv.length === (neighbors ? 6 : 5) && isAbsolute(executable),
  'Usage: node client.mjs /absolute/path/to/mizar workspace src/caller.miz [--neighbors]');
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

async function citations() {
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

function neighborhood(outline, mode, position) {
  if (outline === null) return 'Outline unavailable.';
  if (Array.isArray(outline) && !outline.length) return 'Outline empty.';
  const compare = (a, b) => a.line - b.line || a.character - b.character;
  const span = r => r?.start && r.end && valid(lines, r.start) && valid(lines, r.end) &&
    compare(r.start, r.end) < 0;
  const contains = r => compare(r.start, position) <= 0 && compare(position, r.end) < 0;

  // Only children establish nesting. Check the entire outline before displaying any part.
  let hit;
  function visit(items, parent) {
    if (!Array.isArray(items)) return 'Invalid outline.';
    for (const [i, item] of items.entries()) {
      if (typeof item?.detail !== 'string') return 'Invalid outline.';
      const { range, selectionRange: name } = item;
      if (!span(range) || !span(name) || compare(range.start, name.start) > 0 ||
          compare(name.end, range.end) > 0 || name.start.line !== name.end.line ||
          lines[name.start.line].slice(name.start.character, name.end.character) !== item.name ||
          (parent && (compare(parent.selectionRange.end, range.start) > 0 ||
            compare(range.end, parent.range.end) > 0))) return 'Invalid outline range.';
      if (i && compare(items[i - 1].range.end, range.start) > 0) {
        return 'Ambiguous outline. Overlapping or unordered siblings.';
      }
      if (contains(mode === 'select' ? name : range)) {
        hit = [item, parent, items[i - 1], items[i + 1]];
      }
      if (item.children !== undefined) {
        const error = visit(item.children, item);
        if (error) return error;
      }
    }
  }
  const error = visit(outline);
  if (error) return error;
  if (!hit) return mode === 'select' ? 'No name here.' : 'No declaration here.';
  const format = ({ start, end }) => `[${start.line}:${start.character}, ${end.line}:${end.character})`;
  const labels = ['Current', 'Parent', 'Previous', 'Next'];
  return hit.map((item, i) => item
    ? `${labels[i]} ${JSON.stringify(item.name)} ${JSON.stringify(item.detail)} ` +
      `selectionRange ${format(item.selectionRange)} range ${format(item.range)}`
    : `${labels[i]} none`).join('\n');
}

async function declarations() {
  console.log(JSON.stringify(uri), 'v1. Syntax outline may be partial.');
  console.log('select LINE COLUMN | contain LINE COLUMN | quit');
  for await (const answer of answers) {
    if (answer.trim() === 'quit') break;
    const match = /^(select|contain)\s+(\d+)\s+(\d+)$/.exec(answer.trim());
    const position = match && { line: Number(match[2]), character: Number(match[3]) };
    if (!position || !valid(lines, position)) {
      console.log('Invalid command or UTF-16 position.');
      continue;
    }
    const outline = await request('textDocument/documentSymbol', { textDocument });
    const result = neighborhood(outline, match[1], position);
    let current;
    try {
      if (realpathSync(`/proc/self/fd/${base}`) === root) current = source(caller);
    } catch { /* Missing or unsafe source. */ }
    if (current !== text) {
      console.log('Stale or unavailable source. Results discarded. Restart.');
      break;
    }
    console.log(result);
  }
}

try {
  const { capabilities } = await request('initialize', {
    processId: process.pid, rootUri: pathToFileURL(root).href,
    capabilities: neighbors ? { textDocument: { documentSymbol: { hierarchicalDocumentSymbolSupport: true } } } : {},
  });
  assert(capabilities.positionEncoding === 'utf-16' && (neighbors ? capabilities.documentSymbolProvider :
    capabilities.hoverProvider && capabilities.definitionProvider && capabilities.referencesProvider));
  send('initialized', {});
  send('textDocument/didOpen', { textDocument: { uri, languageId: 'mizar', version: 1, text } });
  if (neighbors) await declarations();
  else await citations();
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
