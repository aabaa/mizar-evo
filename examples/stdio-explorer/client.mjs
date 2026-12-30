// Node 22 on Linux. Saved callers, one outstanding request.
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
import { isDeepStrictEqual as equal } from 'node:util';
import { fileURLToPath, pathToFileURL } from 'node:url';

const [, , executable, workspace, caller] = process.argv;
assert(process.argv.length === 5 && isAbsolute(executable),
  'Usage: node client.mjs /absolute/path/to/mizar workspace src/caller.miz');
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
      const text = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true }).decode(readFileSync(file));
      return { text, lines: text.split(/\r\n?|\n/) };
    } finally {
      closeSync(file);
    }
  } finally {
    if (fd !== base) closeSync(fd);
  }
}

const initial = source(caller);
let activeUri = pathToFileURL(join(root, caller)).href;
const opened = new Map();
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

function filename(uri) {
  assert(uri.startsWith('file:///') && !/[?#\\]/.test(uri), 'Expected a local file URI');
  const path = fileURLToPath(uri);
  assert(path === decodeURIComponent(uri.slice(7)) && path.startsWith(root + '/'),
    'Refusing a location outside the workspace or a normalized URI');
  return path.slice(root.length + 1);
}

let probe;
function openCaller(uri, file) {
  if (opened.has(uri)) return;
  probe = undefined;
  opened.set(uri, file);
  send('textDocument/didOpen', { textDocument: { uri, languageId: 'mizar', version: 1, text: file.text } });
}

function references(params, includeDeclaration) {
  return request('textDocument/references', { ...params, context: { includeDeclaration } });
}

async function lookup(params, retry = false) {
  let hover = await request('textDocument/hover', params);
  if (retry && hover === null) {
    // Allow the server's 300 ms quiet period. Time alone cannot establish readiness.
    console.log('Waiting for publication. Retrying hover once.');
    await delay(350);
    hover = await request('textDocument/hover', params);
  }
  const definition = await request('textDocument/definition', params);
  const uses = await references(params, false);
  const all = await references(params, true);
  return { hover, definition, uses, all };
}

function unchanged(files) {
  for (const [uri, file] of files) {
    if (source(filename(uri)).text !== file.text) return false;
  }
  return true;
}

let current;
let nextRef = 1;
const stale = 'Incomplete or stale publication. Results discarded. Restart.';
async function explore(position, selected) {
  const previous = current;
  current = undefined;
  if (selected) {
    // Opening a new buffer can replace the publication. Check the issuing
    // list before that happens, even if an edit preserved every range.
    if (!equal(await lookup(previous.params), previous.result) || !unchanged(previous.files)) {
      return stale;
    }
    openCaller(selected.uri, previous.files.get(selected.uri));
  }
  const target = selected?.uri ?? activeUri;
  const params = { textDocument: { uri: target }, position };
  const result = await lookup(params, !probe);
  const { hover, definition, uses, all } = result;
  if (!selected && hover === null && definition === null && uses === null && all === null) {
    if (!probe) return 'Publication unavailable or no match. Try a known citation.';
    if (await references(probe, true) !== null) return 'Index ready. No published match here.';
    probe = undefined;
    return stale;
  }
  if (!Array.isArray(uses) || !Array.isArray(all) || Boolean(hover) !== Boolean(definition)) {
    probe = undefined;
    return stale;
  }
  if (selected) {
    const prior = previous.result;
    // Access aliases can differ. Require the same signature, versioned
    // owner, original declaration and both complete reference sets.
    if (!hover || !equal(hover.range, selected.range) ||
        hover.contents.value.split('\nAccessed as ')[0] !==
          prior.hover.contents.value.split('\nAccessed as ')[0] ||
        !equal(definition, prior.definition) || !equal(uses, prior.uses) || !equal(all, prior.all)) {
      return stale;
    }
  }
  const files = selected ? previous.files : new Map(opened);
  function location({ uri, range: { start, end } }) {
    const name = filename(uri);
    if (!files.has(uri)) files.set(uri, source(name));
    const rows = files.get(uri).lines;
    assert(valid(rows, start) && valid(rows, end) && (start.line < end.line ||
      (start.line === end.line && start.character < end.character)), 'Invalid UTF-16 range');
    return `${JSON.stringify(name)} [${start.line}:${start.character}, ${end.line}:${end.character}) ${JSON.stringify(rows[start.line])}`;
  }

  const output = ['Index ready.'];
  if (hover) {
    assert(hover.contents.kind === 'plaintext');
    output.push('Hover', ...hover.contents.value.split('\n').map(s => JSON.stringify(s)),
      location({ uri: target, range: hover.range }), 'Definition', location(definition));
  } else {
    output.push('No imported hover or definition here.');
  }
  const choices = new Map();
  output.push('References (includeDeclaration=false)');
  for (const use of uses) {
    const line = location(use);
    if (hover && use.uri !== target) {
      const command = `ref ${nextRef++}`;
      choices.set(command, use);
      output.push(`${command}  ${line}`);
      if (selected && use.uri === activeUri && equal(use.range, previous.result.hover.range)) {
        choices.set('back', use);
      }
    } else output.push(line);
  }
  output.push('References (includeDeclaration=true)', ...all.map(location));
  if (!uses.length) output.push('No callers.');
  // Neither the old list nor the new position alone proves a valid jump.
  if ((selected && !equal(await lookup(previous.params), previous.result)) ||
      !equal(await lookup(params), result) || !unchanged(files)) {
    probe = undefined;
    return stale;
  }
  activeUri = target;
  probe = params;
  current = { params, result, choices, files };
  return output.join('\n');
}

try {
  const { capabilities } = await request('initialize', {
    processId: process.pid, rootUri: pathToFileURL(root).href, capabilities: {},
  });
  assert(capabilities.positionEncoding === 'utf-16' && capabilities.hoverProvider &&
    capabilities.definitionProvider && capabilities.referencesProvider);
  send('initialized', {});
  openCaller(activeUri, initial);
  console.log('Enter line and UTF-16 column (zero-based), ref N, back or quit.');
  initial.lines.forEach((line, i) => console.log(i, JSON.stringify(line)));
  for await (const answer of answers) {
    const command = answer.trim();
    if (command === 'quit') break;
    const selected = current?.choices.get(command);
    const match = /^(\d+)\s+(\d+)$/.exec(command);
    const position = selected?.range.start ??
      (match && { line: Number(match[1]), character: Number(match[2]) });
    if (!position || (!selected && !valid(opened.get(activeUri).lines, position))) {
      console.log('Invalid position or expired selection. Use a listed ref or a valid position.');
      continue;
    }
    const result = await explore(position, selected);
    if (!current && !unchanged(opened)) {
      console.log('Stale caller. Results discarded. Restart.');
      break;
    }
    console.log(result);
  }
  for (const uri of opened.keys()) send('textDocument/didClose', { textDocument: { uri } });
  assert.equal(await request('shutdown', null), null);
  send('exit');
  server.stdin.end();
  assert.equal((await closed)[0], 0);
} finally {
  input.close();
  closeSync(base);
  if (server.exitCode === null) server.kill();
}
