// Node 22. One private buffer, one outstanding request and at most one insertion.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { accessSync, constants, readFileSync, realpathSync, statSync } from 'node:fs';
import { basename, isAbsolute } from 'node:path';
import { createInterface } from 'node:readline';
import { pathToFileURL } from 'node:url';
import { isDeepStrictEqual } from 'node:util';

const [, , executable, source, row, column] = process.argv;
assert(process.argv.length === 6 && isAbsolute(executable) && /^\d+$/.test(row) && /^\d+$/.test(column),
  'Usage: node client.mjs /absolute/path/to/mizar File.miz LINE UTF16_COLUMN');
const binary = realpathSync(executable);
assert(basename(binary) === 'mizar' && statSync(binary).isFile(), 'Expected a trusted local mizar');
accessSync(binary, constants.X_OK);
const file = realpathSync(source);
assert(file.endsWith('.miz') && statSync(file).isFile());
const uri = pathToFileURL(file).href;
const bytes = readFileSync(file);
const text = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true }).decode(bytes);
const position = { line: Number(row), character: Number(column) };
const textDocument = { uri };
let buffer = { uri, version: 1, text };

// Retain the original breaks. JS string offsets already count UTF-16 units.
function offset(parts, { line, character }) {
  const index = 2 * line;
  assert(Number.isInteger(line) && line >= 0 && index < parts.length &&
    Number.isInteger(character) && character >= 0 && character <= parts[index].length,
    'Position outside buffer');
  assert(parts[index].slice(0, character).isWellFormed(), 'Position splits a surrogate pair');
  return parts.slice(0, index).join('').length + character;
}

const server = spawn(binary, ['lsp'], { stdio: ['pipe', 'pipe', 'inherit'] });
const closed = once(server, 'close');
const input = createInterface({ input: process.stdin, terminal: false });
const answers = input[Symbol.asyncIterator]();
let sequence = 0;

function send(method, params, id) {
  const body = JSON.stringify({ jsonrpc: '2.0', method, params, id });
  server.stdin.write(`Content-Length: ${Buffer.byteLength(body)}\r\n\r\n${body}`);
}

// With no workspace root the syntax server sends only the requested replies.
async function request(method, params) {
  send(method, params, ++sequence);
  const timer = setTimeout(() => server.kill(), 10000);
  let bytes = Buffer.alloc(0);
  try {
    for await (const chunk of server.stdout.iterator({ destroyOnReturn: false })) {
      bytes = Buffer.concat([bytes, chunk]);
      const end = bytes.indexOf('\r\n\r\n');
      if (end < 0) continue;
      const header = /^Content-Length: (\d+)$/i.exec(bytes.toString('ascii', 0, end));
      assert(header, 'Invalid header');
      const size = end + 4 + Number(header[1]);
      if (bytes.length < size) continue;
      assert.equal(bytes.length, size, 'Unexpected extra reply');
      const reply = JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(bytes.subarray(end + 4)));
      assert(reply.jsonrpc === '2.0' && reply.id === sequence && 'result' in reply && !('error' in reply),
        `Unexpected reply to ${method}`);
      return reply.result;
    }
    throw new Error('Server exited or timed out');
  } finally {
    clearTimeout(timer);
  }
}

async function complete() {
  const snapshot = buffer;
  const parts = snapshot.text.split(/(\r\n|\r|\n)/);
  const at = offset(parts, position);
  const before = parts[2 * position.line];
  const left = before.slice(0, position.character);
  const right = before.slice(position.character);
  assert(/[ \t]being[ \t]+$/.test(left) && /^[ \t]+holds\b/.test(right),
    'Expected an empty type slot between being and holds');

  const params = { textDocument, position };
  const items = await request('textDocument/completion', params);
  assert(Array.isArray(items) && items.length, 'No syntax candidates here');
  // Accept only the complete wire shape of a plain syntax keyword. An edit,
  // command, snippet or stale metadata would change this shape.
  for (const [index, item] of items.entries()) {
    const word = item.label;
    assert(['object', 'set'].includes(word) && isDeepStrictEqual(item, {
      label: word, insertText: word, insertTextFormat: 1, kind: 14, detail: 'keyword',
      sortText: String(index).padStart(8, '0'), data: { identity: word, rank: 2 },
    }), 'Unsupported completion');
  }
  const version = `v${snapshot.version}`;
  console.log(`${version} at ${row}:${column}. Choose ${items.map(i => i.label).join(' or ')}, or cancel.`);
  const { value: choice } = await answers.next();
  if (choice === undefined || choice === 'cancel') return;
  const matches = items.filter(i => i.label === choice);
  assert.equal(matches.length, 1, 'Unknown or ambiguous candidate');
  const word = matches[0].insertText;
  console.log('-', JSON.stringify(before));
  console.log('+', JSON.stringify(left + word + right));
  const approval = `apply ${version} ${word}`;
  console.log(`Type "${approval}" to insert in memory, or cancel.`);
  const { value: answer } = await answers.next();
  if (answer === undefined || answer === 'cancel') return;
  assert.equal(answer, approval, 'Expected approval for this version and candidate');

  const fresh = await request('textDocument/completion', params);
  assert(buffer === snapshot && bytes.equals(readFileSync(file)) && isDeepStrictEqual(fresh, items),
    'Stale buffer or candidates');
  parts[2 * position.line] = left + word + right;
  buffer = { uri, version: snapshot.version + 1, text: parts.join('') };
  send('textDocument/didChange', {
    textDocument: { uri, version: buffer.version }, contentChanges: [{ text: buffer.text }],
  });
  console.log(`Inserted ${word} in memory at v${buffer.version}.`);

  const symbols = await request('textDocument/documentSymbol', { textDocument });
  assert(Array.isArray(symbols), 'Outline unavailable');
  const containing = symbols.filter(({ range }) =>
    offset(parts, range.start) <= at && at + word.length <= offset(parts, range.end));
  assert.equal(containing.length, 1, 'No unique updated top-level declaration');
  const { name, range, selectionRange } = containing[0];
  const start = offset(parts, range.start);
  const end = offset(parts, range.end);
  const a = offset(parts, selectionRange.start);
  const b = offset(parts, selectionRange.end);
  assert(start <= a && a < b && b <= end && buffer.text.slice(a, b) === name, 'Invalid name range');
  const { line, character } = selectionRange.start;
  console.log(`Go to ${JSON.stringify(name)} at ${line}:${character}`, JSON.stringify(buffer.text.slice(start, end)));
}

try {
  const { capabilities } = await request('initialize', {
    processId: process.pid, rootUri: null,
    capabilities: { textDocument: { documentSymbol: { hierarchicalDocumentSymbolSupport: true } } },
  });
  assert(capabilities.positionEncoding === 'utf-16' && capabilities.textDocumentSync.change === 1 &&
    capabilities.completionProvider && capabilities.documentSymbolProvider);
  send('initialized', {});
  send('textDocument/didOpen', { textDocument: { ...buffer, languageId: 'mizar' } });
  try {
    await complete();
    if (buffer.version === 1) console.log('Cancelled. No change.');
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
  send('textDocument/didClose', { textDocument });
  assert.equal(await request('shutdown', null), null);
  send('exit');
  server.stdin.end();
  const timer = setTimeout(() => server.kill(), 10000);
  const [code] = await closed;
  clearTimeout(timer);
  assert.equal(code, 0);
  console.log('Buffer discarded.');
} finally {
  input.close();
  if (server.exitCode === null) server.kill();
}
