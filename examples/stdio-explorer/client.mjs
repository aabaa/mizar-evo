// Node 22 on Linux. Saved callers, one outstanding request.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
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

const [, , executable, workspace, caller, mode, record] = process.argv;
const doc = mode === '--doc';
const symbolsOnly = doc || mode === '--symbols';
assert(process.argv.length === (doc ? 7 : symbolsOnly ? 6 : 5) && isAbsolute(executable),
  'Usage: node client.mjs /absolute/path/to/mizar workspace src/caller.miz [--symbols | --doc RECORD]');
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
function readBytes(name) {
  const parts = name.split('/');
  assert(parts.every(p => p && p !== '.' && p !== '..'), 'Expected a relative workspace path');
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
      return readFileSync(file);
    } finally {
      closeSync(file);
    }
  } finally {
    if (fd !== base) closeSync(fd);
  }
}

function source(name) {
  assert(name.endsWith('.miz'), 'Expected a .miz source');
  const text = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true }).decode(readBytes(name));
  return { text, lines: text.split(/\r\n?|\n/) };
}

// One trusted local generation. Only the explicit source and fixed metadata
// are readable. Neither the HTML nor the record supplies a path to open.
const original = doc && record.split('\n');
function sameGeneration(raw) {
  try {
    return ['Cargo.toml', 'Cargo.lock', caller, 'docs/index.html'].every((path, i) => {
      const bytes = path === caller ? raw : readBytes(path);
      return original[i] === createHash('sha256').update(bytes).digest('hex') + '  ' + path;
    });
  } catch {
    return false;
  }
}

const version = 1;
let initial, headings;
try {
  initial = source(caller);
  if (doc) {
    assert(original.length === 5 && sameGeneration(initial.text));
    headings = JSON.parse(original[4]);
    assert(Array.isArray(headings) && headings.every(entry =>
      Array.isArray(entry) && entry.length === 4 && Number.isSafeInteger(entry[0]) &&
      Number.isSafeInteger(entry[1]) && typeof entry[2] === 'string' && typeof entry[3] === 'string'));
  }
} catch (error) {
  if (!doc) throw error;
  console.log('Stale or unsupported Doc generation. No declaration selected.');
  process.exit(1);
}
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
  send('textDocument/didOpen', { textDocument: { uri, languageId: 'mizar', version, text: file.text } });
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
  try {
    for (const [uri, file] of files) {
      if (source(filename(uri)).text !== file.text) return false;
    }
    return realpathSync(`/proc/self/fd/${base}`) === root;
  } catch {
    return false;
  }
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
    if (!unchanged(previous.files) || !equal(await lookup(previous.params), previous.result) ||
        !unchanged(previous.files)) {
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

async function browseSymbols() {
  const textDocument = { uri: activeUri };
  const { text, lines } = opened.get(activeUri);
  const files = current?.files ?? opened;
  const name = JSON.stringify(filename(activeUri));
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

  if (doc) {
    console.log(`Original declaration in ${name} v${version}. Enter LINE:COLUMN NAME from Doc or quit.`);
    for await (const answer of answers) {
      const query = answer.trim();
      if (query === 'quit') break;
      const entries = headings.filter(([line, column, label]) => query === `${line}:${column} ${label}`);
      if (entries.length !== 1) {
        console.log('Unsupported or ambiguous Doc entry.');
        continue;
      }
      const [line, column, label, heading] = entries[0];
      const row = lines[line - 1];
      if (!row || column < 1 || column > [...row].length) {
        console.log('Invalid Doc position.');
        continue;
      }
      const at = starts[line - 1] + [...row].slice(0, column - 1).join('').length;
      const result = await request('textDocument/documentSymbol', { textDocument });
      const matches = result?.filter(({ name, detail, range, selectionRange }) => {
        const from = offset(range.start), to = offset(range.end);
        const start = offset(selectionRange.start), end = offset(selectionRange.end);
        // Doc starts at the keyword. The outline includes the visibility modifier.
        return name === label && (detail === 'lemma' || detail === 'theorem') &&
          text.slice(from, at) === 'public ' && start === at + detail.length + 1 &&
          heading.startsWith(`${detail} ${label}:`) && text.slice(start, end) === label &&
          text.slice(at, to).startsWith(heading + ' proof ');
      });
      if (!unchanged(files) || !sameGeneration(text)) {
        console.log('Stale Doc or source. Results discarded. Restart.');
        break;
      }
      if (matches?.length !== 1) {
        console.log('No unique matching declaration in the current outline.');
        continue;
      }
      const { range, selectionRange } = matches[0];
      console.log(`Heading ${JSON.stringify(heading)} selectionRange ${span(selectionRange)} range ${span(range)}`);
      console.log('Declaration', JSON.stringify(text.slice(offset(range.start), offset(range.end))));
    }
    return;
  }

  console.log(`Syntax outline for ${name} v${version}. Recovery and unsupported syntax may leave it partial.`);
  console.log('Enter list [NAME|* [KIND]], go LINE COLUMN (zero-based UTF-16 inside a name), ' +
    (symbolsOnly ? 'or quit.' : 'return or quit.'));
  let outline;
  // Share the input iterator with citation navigation without closing it on return.
  for (let query = symbolsOnly ? undefined : 'list'; ; query = undefined) {
    query ??= (await answers.next()).value?.trim();
    if (query === undefined || query === 'quit') return false;
    const returning = !symbolsOnly && query === 'return';
    const list = /^list(?:\s+(\S+)(?:\s+(\S+))?)?$/.exec(query);
    const go = /^go\s+(\d+)\s+(\d+)$/.exec(query);
    const position = go && { line: Number(go[1]), character: Number(go[2]) };
    if (!returning && !list && (!position || !valid(lines, position))) {
      console.log('Invalid command or UTF-16 position.');
      continue;
    }
    const result = await request('textDocument/documentSymbol', { textDocument });
    // Replies are unversioned. Check both snapshots before sending a saved position.
    if (!unchanged(files) || (outline !== undefined && !equal(result, outline))) {
      console.log('Stale or unreadable source or outline. Results discarded. Restart.');
      return false;
    }
    if (returning) {
      if (!outline?.length || !equal(await lookup(current.params), current.result) || !unchanged(files)) {
        console.log(stale);
        return false;
      }
      const { line, character } = current.params.position;
      console.log(`Returned to ${name} at ${line}:${character} ${JSON.stringify(lines[line])}`);
      return true;
    }
    if (!symbolsOnly) outline = result;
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
    if (result !== null) visit(result);
    if (result === null) console.log('Outline unavailable.');
    else if (!result.length) console.log('Empty outline. No symbols returned.');
    else if (!matches.length) console.log('No match in the returned outline.');
    else if (go && matches.length !== 1) console.log('Ambiguous position. No declaration selected.');
    else console.log(matches.join('\n'));
  }
}

async function browseCitations(capabilities) {
  console.log('Enter line and UTF-16 column (zero-based), ref N, symbols, back or quit.');
  initial.lines.forEach((line, i) => console.log(i, JSON.stringify(line)));
  for await (const answer of answers) {
    const command = answer.trim();
    if (command === 'quit') break;
    if (command === 'symbols') {
      if (!current?.result.hover || !capabilities.documentSymbolProvider) {
        console.log('Requires a current citation and document symbol support.');
      } else if (!await browseSymbols()) break;
      continue;
    }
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
}

try {
  const { capabilities } = await request('initialize', {
    processId: process.pid, rootUri: pathToFileURL(root).href,
    capabilities: { textDocument: { documentSymbol: { hierarchicalDocumentSymbolSupport: true } } },
  });
  assert(capabilities.positionEncoding === 'utf-16');
  if (symbolsOnly) assert(capabilities.documentSymbolProvider);
  else assert(capabilities.hoverProvider && capabilities.definitionProvider && capabilities.referencesProvider);
  send('initialized', {});
  openCaller(activeUri, initial);
  if (symbolsOnly) await browseSymbols();
  else await browseCitations(capabilities);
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
