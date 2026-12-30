// Node 22 on Linux. One outstanding request.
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

const [, , executable, workspace, caller, mode, ...others] = process.argv;
assert(caller && isAbsolute(executable) && (mode === undefined ||
  (mode === '--history' && others.length && new Set([caller, ...others]).size === others.length + 1)),
  'Usage: node client.mjs /absolute/path/to/mizar workspace src/caller.miz [--history other.miz ...]');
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

const documents = [caller, ...others].map(name => {
  const text = source(name);
  return { name, text, lines: text.split(/\r\n?|\n/), uri: pathToFileURL(join(root, name)).href, version: 1 };
});
const { text, lines, uri } = documents[0];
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

async function history() {
  // Each open has one immutable version. Neither Location nor Hover carries it.
  const entries = [];
  let current = -1;
  const pinned = fstatSync(base);
  function saved() {
    try {
      const now = statSync(root);
      return realpathSync(root) === root && now.dev === pinned.dev && now.ino === pinned.ino &&
        documents.every(doc => !doc || source(doc.name) === doc.text);
    } catch {
      return false;
    }
  }
  function before(a, b) {
    return a.line < b.line || (a.line === b.line && a.character < b.character);
  }
  function span(doc, range) {
    return range?.start && range.end && valid(doc.lines, range.start) &&
      valid(doc.lines, range.end) && before(range.start, range.end);
  }
  async function lookup(from, position) {
    const params = { textDocument: { uri: from.uri }, position };
    const hover = await request('textDocument/hover', params);
    const definition = await request('textDocument/definition', params);
    return { hover, definition };
  }

  documents.forEach((doc, i) => console.log(i + 1, JSON.stringify(doc.uri), 'version', doc.version));
  console.log('go DOCUMENT LINE COLUMN | back | forward | close DOCUMENT | quit');
  for await (const answer of answers) {
    const command = answer.trim();
    if (command === 'quit') break;
    const close = /^close (\d+)$/.exec(command);
    if (close && documents[close[1] - 1]) {
      const index = close[1] - 1;
      send('textDocument/didClose', { textDocument: { uri: documents[index].uri } });
      documents[index] = null; // Keep the remaining document numbers stable.
      entries.length = 0;
      current = -1;
      console.log('Document closed. History cleared.');
      continue;
    }
    if (!saved()) return console.log('Saved source changed or unavailable. History discarded.');
    const go = /^go (\d+) (\d+) (\d+)$/.exec(command);
    if (go) {
      const from = documents[go[1] - 1];
      const position = { line: Number(go[2]), character: Number(go[3]) };
      if (!from || !valid(from.lines, position)) {
        console.log('Invalid open document or UTF-16 position.');
        continue;
      }
      let result = await lookup(from, position);
      if (!entries.length && result.hover === null) {
        await delay(350);
        result = await lookup(from, position);
      }
      const { hover, definition } = result;
      const to = documents.find(doc => doc && doc.uri === definition?.uri);
      if (!to || to === from || !span(from, hover?.range) || before(position, hover.range.start) ||
          !before(position, hover.range.end) || !span(to, definition.range)) {
        console.log('No confirmed definition in an open document.');
        continue;
      }
      const jump = { from, position, result };
      const here = entries[current];
      if (here?.doc === from && here.jump.from === from &&
          here.jump.position.line === position.line && here.jump.position.character === position.character) {
        current--;
      }
      entries.length = current + 1;
      entries.push({ jump, doc: from, range: hover.range }, { jump, doc: to, range: definition.range });
      current = entries.length - 1;
    } else if (command === 'back' || command === 'forward') {
      const next = current + (command === 'back' ? -1 : 1);
      if (!entries[next]) {
        console.log('No history in that direction.');
        continue;
      }
      current = next;
    } else {
      console.log('Invalid history command.');
      continue;
    }
    const { jump, doc, range: { start, end } } = entries[current];
    const fresh = await lookup(jump.from, jump.position);
    if (JSON.stringify(fresh) !== JSON.stringify(jump.result) || !saved()) {
      return console.log('Stale navigation. History discarded.');
    }
    const cursor = doc === jump.from ? jump.position : start;
    console.log(JSON.stringify(doc.uri), 'version', doc.version,
      `[${start.line}:${start.character}, ${end.line}:${end.character})`,
      `at ${cursor.line}:${cursor.character}`, JSON.stringify(doc.lines[cursor.line]));
  }
}

try {
  const { capabilities } = await request('initialize', {
    processId: process.pid, rootUri: pathToFileURL(root).href, capabilities: {},
  });
  assert(capabilities.positionEncoding === 'utf-16' && capabilities.hoverProvider &&
    capabilities.definitionProvider && capabilities.referencesProvider);
  send('initialized', {});
  for (const { uri, version, text } of documents) {
    send('textDocument/didOpen', { textDocument: { uri, languageId: 'mizar', version, text } });
  }
  if (mode === '--history') await history();
  else await citations();
  for (const doc of documents) {
    if (doc) send('textDocument/didClose', { textDocument: { uri: doc.uri } });
  }
  assert.equal(await request('shutdown', null), null);
  send('exit');
  server.stdin.end();
  assert.equal((await closed)[0], 0);
} finally {
  input.close();
  closeSync(base);
  if (server.exitCode === null) server.kill();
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
