// Node 22, one open native source, one outstanding request at a time.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { accessSync, constants, readFileSync, realpathSync, statSync } from 'node:fs';
import { basename, dirname, isAbsolute, join } from 'node:path';
import { createInterface } from 'node:readline';
import { pathToFileURL } from 'node:url';

function identity(path) {
  const stat = statSync(path, { bigint: true });
  assert(stat.isFile(), 'Expected a regular file');
  return [stat.dev, stat.ino, stat.ctimeNs];
}

const [, , executable, source] = process.argv;
assert(process.argv.length === 4 && isAbsolute(executable),
  'Usage: node client.mjs /absolute/path/to/mizar workspace/src/Module.miz');
const binary = realpathSync(executable);
assert(basename(binary) === 'mizar', 'Expected a trusted local mizar');
const trusted = identity(binary);
accessSync(binary, constants.X_OK);
const file = realpathSync(source);
assert(basename(dirname(file)) === 'src' && file.endsWith('.miz'));
const root = dirname(dirname(file));
for (const name of ['mizar.pkg', 'mizar.lock']) assert(statSync(join(root, name)).isFile());
const uri = pathToFileURL(file).href;
const opened = identity(file);
const saved = readFileSync(file);
let text = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true }).decode(saved);
let version = 1;

function checkSource() {
  const reason = 'Source changed on disk. Refusing to edit. Reopen the file.';
  assert.equal(realpathSync(source), file, reason);
  assert.deepEqual(identity(file), opened, reason);
  assert(readFileSync(file).equals(saved), reason);
}

let server;
let messages;
const input = createInterface({ input: process.stdin, terminal: false });
const answers = input[Symbol.asyncIterator]();

function send(method, params, id) {
  const body = JSON.stringify({ jsonrpc: '2.0', id, method, params });
  server.stdin.write(`Content-Length: ${Buffer.byteLength(body)}\r\n\r\n${body}`);
}

// Headers count bytes. A pipe read can split a character or contain several frames.
async function* frames() {
  let bytes = Buffer.alloc(0);
  for await (const chunk of server.stdout) {
    bytes = Buffer.concat([bytes, chunk]);
    while (true) {
      const end = bytes.indexOf('\r\n\r\n');
      if (end < 0) break;
      const header = /^Content-Length: (\d+)$/i.exec(bytes.toString('ascii', 0, end));
      assert(header, 'Invalid LSP header');
      const next = end + 4 + Number(header[1]);
      if (bytes.length < next) break;
      yield JSON.parse(bytes.toString('utf8', end + 4, next));
      bytes = bytes.subarray(next);
    }
  }
}

async function receive() {
  const timeout = setTimeout(() => server.kill(), 10000);
  try {
    const { value } = await messages.next();
    assert(value?.jsonrpc === '2.0', 'Invalid reply, timeout or server exit');
    return value;
  } finally {
    clearTimeout(timeout);
  }
}

let sequence = 0;
async function request(method, params) {
  send(method, params, ++sequence);
  const reply = await receive();
  assert.equal(reply.id, sequence, `Unexpected response to ${method}`);
  assert(!reply.error && 'result' in reply, JSON.stringify(reply.error));
  return reply.result;
}

async function syncBuffer(next) {
  checkSource();
  if (next === undefined) {
    console.log('Opening', uri);
    send('textDocument/didOpen', { textDocument: { uri, languageId: 'mizar', version, text } });
  } else {
    text = next;
    send('textDocument/didChange', {
      textDocument: { uri, version: ++version }, contentChanges: [{ text }],
    });
  }
  const { method, params } = await receive();
  assert.equal(method, 'textDocument/publishDiagnostics');
  assert.equal(params.uri, uri);
  assert.equal(params.version, version);
  const symbols = await request('textDocument/documentSymbol', { textDocument: { uri } });
  checkSource();
  console.log(`Diagnostics v${version}`, params.diagnostics.map(d => [d.code, d.message]));
  console.log(`Outline v${version}`, symbols.map(s => [s.name, s.selectionRange.start]));
  return params.diagnostics;
}

async function edit() {
  let diagnostics = await syncBuffer();
  if (version > 1) assert.equal(diagnostics.length, 1, 'Expected the export error after undo');
  while (diagnostics.length) {
    const [d] = diagnostics;
    assert(diagnostics.length === 1 && d.code === 'E0041', 'Expected one export terminator error');
    const { snapshot, id } = d.data;
    const why = await request('mizar/explain', { snapshot, diagnosticId: id });
    assert(why.status === 'available' && why.freshness === 'current' && why.snapshot === snapshot);
    assert.deepEqual(why.locations, [{ uri, version, range: d.range }]);
    assert(why.payload.format === 'structured_text' && why.payload.truncated === false);
    console.log('Explanation', JSON.parse(why.payload.text));

    const actions = await request('textDocument/codeAction', {
      textDocument: { uri }, range: d.range, context: { diagnostics: [d], only: ['quickfix'] },
    });
    const [action] = actions;
    assert(actions.length === 1 && action.kind === 'quickfix' && !('command' in action) && !('edit' in action));
    assert(action.data.snapshot === snapshot && action.data.id === id);
    assert(action.data.uri === uri && action.data.version === version, 'Wrong action source');
    const fix = await request('codeAction/resolve', action);
    assert.deepEqual(fix, { ...action, edit: fix.edit });
    const [change] = fix.edit.documentChanges;
    const { line, character } = d.range.start;
    // Only accept the single, versioned insertion at this diagnostic's raw UTF-16 start.
    assert.deepEqual(fix.edit, { documentChanges: [{
      textDocument: { uri, version },
      edits: [{ range: { start: d.range.start, end: d.range.start }, newText: ';' }],
    }] });
    // Keep each raw line break in an odd slot so the preview replaces only the row.
    const before = text;
    const parts = before.split(/(\r\n|[\r\n])/);
    const index = 2 * line;
    assert(Number.isInteger(line) && line >= 0 && index < parts.length);
    const row = parts[index];
    assert(Number.isInteger(character) && character >= 0 && character <= row.length);
    const prefix = row.slice(0, character);
    assert(prefix.isWellFormed(), 'Position splits a UTF-16 surrogate pair');
    const insertion = change.edits[0].newText;
    const preview = prefix + insertion + row.slice(character);
    checkSource();
    console.log(fix.title, { version, line, character });
    console.log('-', JSON.stringify(row));
    console.log('+', JSON.stringify(preview));

    console.log('Type "apply", "note <comment>" to edit first, or "quit". All edits stay in memory.');
    const { value: answer } = await answers.next();
    if (answer?.startsWith('note ')) {
      diagnostics = await syncBuffer(`:: ${answer.slice(5)}\n${text}`);
      console.log('Type apply to try the pending fix, or quit.');
      if ((await answers.next()).value !== 'apply') return;
    } else if (answer !== 'apply') return;

    if (change.textDocument.version !== version) {
      console.log(`Refused stale v${change.textDocument.version} fix for v${version}. Requesting a fresh fix.`);
      continue;
    }
    assert(text === before, 'Buffer changed since preview');
    // Undo belongs only to this approval. Preserve any note from an earlier version.
    parts[index] = preview;
    const repaired = parts.join('');
    const repairedVersion = version + 1;
    diagnostics = await syncBuffer(repaired);
    assert.equal(diagnostics.length, 0, 'Edited buffer still has diagnostics');

    console.log('Type "undo" to remove this insertion, or "quit" to discard the buffer.');
    if ((await answers.next()).value !== 'undo') return;
    assert(version === repairedVersion && text === repaired, 'Refused stale undo');
    checkSource();
    return before;
  }
}

async function session() {
  checkSource();
  assert.deepEqual(identity(binary), trusted, 'Server binary changed');
  server = spawn(binary, ['lsp'], { cwd: root, stdio: ['pipe', 'pipe', 'inherit'] });
  const closed = once(server, 'close');
  messages = frames();
  const { capabilities } = await request('initialize', {
    processId: process.pid, rootUri: pathToFileURL(root).href,
    capabilities: {
      workspace: { workspaceEdit: { documentChanges: true } },
      textDocument: {
        documentSymbol: { hierarchicalDocumentSymbolSupport: true },
        publishDiagnostics: { versionSupport: true, dataSupport: true },
        codeAction: { dataSupport: true, resolveSupport: { properties: ['edit'] } },
      },
    },
  });
  assert(capabilities.positionEncoding === 'utf-16' && capabilities.codeActionProvider.resolveProvider);
  send('initialized', {});
  const restored = await edit();
  send('textDocument/didClose', { textDocument: { uri } });
  assert.equal(await request('shutdown', null), null);
  send('exit');
  server.stdin.end();
  const timeout = setTimeout(() => server.kill(), 10000);
  const [code] = await closed;
  clearTimeout(timeout);
  assert.equal(code, 0);
  return restored;
}

try {
  // A superseded content snapshot cannot be published again in the same server.
  // Carry only the restored buffer into a fresh session at a higher version.
  while (true) {
    const restored = await session();
    if (restored === undefined) break;
    text = restored;
    version++;
    console.log(`Undo v${version}. Reopening the buffer for fresh diagnostics and outline.`);
  }
  console.log('Server exited cleanly. Buffer discarded.');
} finally {
  input.close();
  if (server?.exitCode === null) server.kill();
}
