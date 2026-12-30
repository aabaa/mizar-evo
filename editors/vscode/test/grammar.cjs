const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');
const { join } = require('node:path');
const config = require('../language-configuration.json');
const grammar = require('../syntaxes/mizar.tmLanguage.json');
const read = path => readFileSync(join(__dirname, path), 'utf8');
const boundaries = read('fixtures/boundaries.miz').split('\r\n');
const literals = read('fixtures/literals.miz').split('\n');
assert.equal(boundaries.length, 8);
assert(!boundaries.join('').match(/[\r\n]/));
assert(!literals.join('').includes('\r'));
assert.equal(grammar.scopeName, 'source.mizar');

// Isolated expressions only. A real registry below checks priority and cross-line state.
const { comments, argument, tokens } = grammar.repository;
const [keyword, identifier, numeral, punctuation] = tokens.patterns;
const prefix = (pattern, text) => new RegExp('^(?:' + pattern + ')').exec(text)?.[0];
const chapter = read('../../../doc/spec/en/02.lexical_structure.md');
const appendix = read('../../../doc/spec/en/appendix_a.grammar_summary.md');
const words = chapter.split('## 2.4 Reserved Words')[1].split('```mizar\n')[1].split('```')[0].trim().split(/\s+/);
const symbols = chapter.split('### 2.5.1 Reserved Special Symbols')[1].split('```mizar\n')[1].split('```')[0].trim().split(/\s+/);
const tables = appendix.split('## A.2 Lexical Structure')[1].split('```text\n');
assert.deepEqual(words, tables[1].split('```')[0].trim().split(/\s+/));
assert.deepEqual(symbols, tables[2].split('```')[0].trim().split(/\s+/));
assert.deepEqual(keyword.match.slice(3, keyword.match.indexOf(')')).split('|'), words);
for (const word of words) {
  assert.equal(prefix(keyword.match, word + ';'), word);
  for (const suffix of ["'", '2', '_', 'a', 'Z']) {
    assert.equal(prefix(keyword.match, word + suffix), undefined);
    assert.equal(prefix(identifier.match, word + suffix), word + suffix);
  }
}
for (const name of ['Theorem', '_end', 'solver', 'result', 'run', 'claim', 'proof_hint']) {
  assert.equal(prefix(keyword.match, name), undefined);
}
for (const symbol of symbols) {
  assert.equal(prefix(symbol === '@[' ? grammar.patterns[2].begin : punctuation.match, symbol), symbol);
}
assert.equal(prefix(numeral.match, '3.0'), '3');
assert.equal(prefix(identifier.match, 'λ'), undefined);
assert.equal(prefix(argument.end, '"bad\\n"'), '');
assert.equal(prefix(argument.end, "'unfinished"), '');
assert.deepEqual(config.comments, { lineComment: '::', blockComment: ['::=', '=::'] });
assert.deepEqual(config.brackets, [['(', ')'], ['[', ']'], ['{', '}']]);
assert.deepEqual(config.autoClosingPairs.map(p => [p.open, p.close]), config.brackets);
const increase = new RegExp(config.indentationRules.increaseIndentPattern);
const decrease = new RegExp(config.indentationRules.decreaseIndentPattern);
for (const line of [boundaries[4], literals[4], literals[10], 'while thesis do', 'struct Box where', 'else']) assert(increase.test(line), line);
for (const line of [boundaries[2], literals[8], 'proof2', "proof'", ':: proof', 'if x :: do']) assert(!increase.test(line), line);
assert(decrease.test(boundaries[7]) && decrease.test('  else'));
assert(!decrease.test('end2') && !decrease.test("end'") && !decrease.test(':: end;'));
console.log('PASS isolated expressions and configuration, %d words, %d symbols', words.length, symbols.length);

const [block, doc, line] = comments.patterns;
assert.equal(block.begin, '::=');
assert.equal(block.end, '=::');
assert.equal(block.patterns, undefined);
const body = boundaries.slice(1, 4).join('\r\n').slice(block.begin.length);
assert.equal(body.slice(body.indexOf(block.end)), boundaries[3]);
assert.equal(prefix(line.match, boundaries[0]), undefined);
assert.equal(prefix(line.match, boundaries[1]), undefined);
assert.equal(prefix(grammar.patterns[1].begin, "fail'"), undefined);
assert.equal(prefix(grammar.patterns[1].begin, 'fail2'), undefined);
assert.equal(prefix(grammar.patterns[1].begin, 'f"'), undefined);
assert.equal(prefix(grammar.patterns[3].match, literals[17]), '@eval');
const probes = [
  [boundaries, 1, boundaries[0], doc.name],
  [boundaries, 2, boundaries[1], block.name],
  [boundaries, 3, boundaries[2], block.name],
  [boundaries, 4, '=::', block.name],
  [boundaries, 4, 'theorem', keyword.name],
  [boundaries, 4, 'Theorem', identifier.name],
  [boundaries, 4, "proof'", identifier.name],
  [boundaries, 4, '_end', identifier.name],
  [boundaries, 4, 'theorem2', identifier.name],
  [boundaries, 5, ':: τέλος', line.name],
  [boundaries, 7, '::=α=::', block.name],
  [boundaries, 8, 'end', keyword.name],
  [boundaries, 8, ':: no newline', line.name],
  [literals, 1, '"α,()[];::: =::"', 'string.quoted.double.mizar'],
  [literals, 1, '7', numeral.name],
  [literals, 1, "'::= β'", 'string.quoted.single.mizar'],
  [literals, 2, '"+"', 'string.quoted.double.mizar'],
  [literals, 3, "'~'", 'string.quoted.single.mizar'],
  [literals, 4, "'\"'", 'string.quoted.single.mizar'],
  [literals, 7, literals[6].slice(9, -1), 'string.quoted.double.mizar'],
  [literals, 8, 'equals', keyword.name],
  [literals, 12, ':: between arguments', line.name],
  [literals, 13, literals[12].trim().slice(0, -5), 'string.quoted.single.mizar'],
  [literals, 13, '42', numeral.name],
  [literals, 14, '::= gap =::', block.name],
  [literals, 15, literals[14].trim().split(');')[0], 'string.quoted.double.mizar'],
  [literals, 15, ':: after', line.name],
  [literals, 19, '.{', punctuation.name],
  [literals, 19, 'by', keyword.name],
  [literals, 19, '.*', punctuation.name]
];

for (const [sample, number, text, scope] of probes) {
  const source = sample[number - 1];
  const start = source.indexOf(text);
  assert(start >= 0 && text.length > 0, text);
  if (scope === block.name) continue;
  const rule = [doc, line, ...tokens.patterns].find(rule => rule.name === scope);
  assert.equal(prefix(rule ? rule.match : argument.end, source.slice(start)), text);
}
console.log('PASS fixture fragments and non-nesting delimiter checks');

async function checkScopes() {
  try {
    require.resolve('vscode-textmate');
    require.resolve('vscode-oniguruma/release/onig.wasm');
  } catch (error) {
    if (error.code !== 'MODULE_NOT_FOUND') throw error;
    console.log('UNKNOWN TextMate host unavailable');
    return;
  }
  const tm = require('vscode-textmate');
  const onig = require('vscode-oniguruma');
  const wasm = readFileSync(require.resolve('vscode-oniguruma/release/onig.wasm'));
  await onig.loadWASM(wasm.buffer.slice(wasm.byteOffset, wasm.byteOffset + wasm.byteLength));
  const registry = new tm.Registry({
    onigLib: Promise.resolve(onig),
    loadGrammar: async name => name === grammar.scopeName ? grammar : null
  });
  const loaded = await registry.loadGrammar(grammar.scopeName);
  for (const sample of [boundaries, literals]) {
    let stack = tm.INITIAL;
    for (const [i, source] of sample.entries()) {
      const result = loaded.tokenizeLine(source, stack);
      stack = result.ruleStack;
      for (const [file, number, text, scope] of probes) {
        if (file !== sample || number !== i + 1) continue;
        const start = source.indexOf(text);
        // TextMate may split a single block into delimiter and content tokens.
        for (let j = start; j < start + text.length; j++) {
          const token = result.tokens.find(t => t.startIndex <= j && j < t.endIndex);
          assert(token?.scopes.includes(scope), JSON.stringify({ number, text, scope, token }));
        }
      }
      if (sample === literals && [8, 18, 19].includes(i + 1)) {
        assert(!result.tokens.some(t => t.scopes.some(s => s.startsWith('string.'))), source);
      }
    }
  }
  console.log('PASS TextMate fixture scopes');
}
checkScopes().catch(error => { console.error(error); process.exitCode = 1; });
