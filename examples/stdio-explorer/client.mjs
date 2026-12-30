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

const [, , executable, workspace, caller, mode, row, column] = process.argv;
const tokens = mode === '--tokens';
const colors = new Map([['keyword', 36], ['operator', 33], ['number', 35], ['comment', 32]]);
assert((process.argv.length === 5 || (tokens && process.argv.length === 8 &&
  /^\d+$/.test(row) && /^\d+$/.test(column))) && isAbsolute(executable),
  'Usage: node client.mjs /absolute/path/to/mizar workspace src/caller.miz [--tokens LINE COLUMN]');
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
const version = 1;
const cursor = { line: Number(row), character: Number(column) };
if (tokens) assert(valid(lines, cursor), 'Invalid UTF-16 position');
const server = spawn(binary, ['lsp'], { cwd: root, stdio: ['pipe', 'pipe', tokens ? 'ignore' : 'inherit'] });
const closed = once(server, 'close');
const input = createInterface({ input: process.stdin, terminal: false });
const answers = tokens ? null : input[Symbol.asyncIterator]();
let cancelled = false;
if (tokens) {
  process.on('SIGINT', () => { cancelled = true; });
  input.on('line', line => { if (line.trim() === 'cancel') cancelled = true; });
}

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

function quote(value) {
  // JSON already escapes C0. Also neutralize terminal, bidi and line controls.
  return JSON.stringify(value).replace(/[\x7f-\x9f\u2028\u2029\p{Cf}]/gu,
    c => c.split('').map(unit => '\\u' + unit.charCodeAt(0).toString(16).padStart(4, '0')).join(''));
}

function display(outline, result, legend) {
  const before = (a, b) => a.line < b.line || (a.line === b.line && a.character < b.character);
  let selected;
  for (let items = outline; items != null; items = selected.children) {
    assert(Array.isArray(items), 'Expected hierarchical document symbols');
    const matches = items.filter(({ range: { start, end } }) => {
      assert(valid(lines, start) && valid(lines, end) && before(start, end));
      return !before(cursor, start) && before(cursor, end);
    });
    if (!matches.length) break;
    assert(matches.length === 1, 'Ambiguous declaration');
    selected = matches[0];
  }

  const data = result === null ? [] : result.data;
  assert(Array.isArray(data) && data.length % 5 === 0 &&
    data.every(n => Number.isInteger(n) && n >= 0 && n <= 0x7fffffff));
  const status = result === null ? 'Tokens unavailable.' : data.length ? 'Syntax tokens.' : 'Tokens empty.';
  if (!selected) {
    const reason = outline === null ? 'Outline unavailable.' :
      outline.length ? 'No declaration here.' : 'Outline empty.';
    return `${reason} ${status}`;
  }

  const { name, detail, kind, range, selectionRange: { start, end } } = selected;
  assert(Number.isInteger(kind) && valid(lines, start) && valid(lines, end) &&
    start.line === end.line && before(start, end) &&
    !before(start, range.start) && !before(range.end, end) &&
    lines[start.line].slice(start.character, end.character) === name);
  const first = Math.max(0, range.start.line - 1);
  const last = range.end.line - Number(range.end.character === 0);
  const annotations = lines.slice(first, last + 2).map(() => []);
  // Same-line offsets count from the previous start. A new line resets the column.
  let line = 0, character = 0, previousEnd = 0;
  for (let i = 0; i < data.length; i += 5) {
    const [delta, offset, length, type, modifiers] = data.slice(i, i + 5);
    line += delta;
    character = delta ? offset : character + offset;
    assert(length && (delta || character >= previousEnd) && valid(lines, { line, character }));
    previousEnd = character + length;
    assert(valid(lines, { line, character: previousEnd }) && modifiers === 0 &&
      typeof legend.tokenTypes[type] === 'string');
    const label = legend.tokenTypes[type];
    if (colors.has(label)) annotations[line - first]?.push({ from: character, to: previousEnd, label });
  }
  const output = [
    `${quote(caller)} v${version}  ${quote(name)} ${quote(detail)} (${kind})  ${status}`,
    `Name ${start.line}:[${start.character},${end.character})  ` +
      `Declaration [${range.start.line}:${range.start.character}, ${range.end.line}:${range.end.character})`,
  ];
  annotations.forEach((spans, i) => {
    const n = first + i;
    let source = quote(lines[n]);
    if (process.stdout.isTTY && !process.env.NO_COLOR) {
      // Slice before escaping. Only fixed client styles may emit terminal controls.
      const part = (a, b) => quote(lines[n].slice(a, b)).slice(1, -1);
      let at = 0;
      source = '"';
      for (const { from, to, label } of spans) {
        source += part(at, from) + `\x1b[${colors.get(label)}m${part(from, to)}\x1b[0m`;
        at = to;
      }
      source += part(at) + '"';
    }
    output.push(`${n >= range.start.line && n <= last ? '>' : ' '} ${n}  ${source}`);
    if (spans.length) output.push('     ' + spans.map(s => `[${s.from},${s.to}) ${s.label}`).join('  '));
  });
  return output.join('\n');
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
    capabilities: tokens ? { textDocument: {
      documentSymbol: { hierarchicalDocumentSymbolSupport: true },
      semanticTokens: { requests: { full: true }, formats: ['relative'],
        tokenTypes: [...colors.keys()], tokenModifiers: [] },
    } } : {},
  });
  assert(capabilities.positionEncoding === 'utf-16');
  if (!tokens) assert(capabilities.hoverProvider && capabilities.definitionProvider && capabilities.referencesProvider);
  send('initialized', {});
  send('textDocument/didOpen', { textDocument: { uri, languageId: 'mizar', version, text } });
  let output;
  if (tokens) {
    // Both replies are unversioned. No change or reopen can intervene on this connection.
    const provider = capabilities.semanticTokensProvider;
    const outline = !cancelled && capabilities.documentSymbolProvider
      ? await request('textDocument/documentSymbol', { textDocument }) : null;
    const result = !cancelled && provider?.full
      ? await request('textDocument/semanticTokens/full', { textDocument }) : null;
    if (!cancelled) output = display(outline, result, provider?.legend);
  } else await browseCitations();
  send('textDocument/didClose', { textDocument });
  assert.equal(await request('shutdown', null), null);
  send('exit');
  server.stdin.end();
  assert.equal((await closed)[0], 0);
  if (tokens) {
    let current = false;
    try {
      current = source(caller) === text && realpathSync(`/proc/self/fd/${base}`) === root;
    } catch { /* Missing, replaced or unreadable source. */ }
    if (cancelled) console.log('Cancelled. Results discarded.');
    else if (!current) console.log('Stale buffer. Results discarded.');
    else console.log(output);
  }
} finally {
  input.close();
  closeSync(base);
  if (server.exitCode === null) server.kill();
}
