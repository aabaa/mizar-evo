# Why did the same characters parse differently?

[demo.miz](src/demo.miz) uses `a++~b!++c` twice. Between the two uses it
declares a longer symbol. Run this from the repository root to compare both
uses and follow a token back to the source in a single session.

```sh
cargo run --locked -p mizar-frontend --example explain_lexing -- lexing examples/lexing/src/demo.miz - <<'EOF_QUERIES'
?a++~b!++c
306..309
#84
222..226
=++
@222..226
parents@222..226
?inspect
EOF_QUERIES
```

| Query | What to look for |
| --- | --- |
| `?a++~b!++c` | At bytes `305..314` the parser puts `b!` inside `~b!`. At `402..411` the lexer emits one `++~` and the parser gives it the right operand `b!++c`. |
| `306..309` | The first three punctuation bytes overlap two final tokens, `#84` and `#85`. Try `403..406` for the second use. |
| `#84` | Return to line 13 and the exact range of `++`. Follow any non-empty child range in the output with another byte query; zero-width recovery nodes are not byte-query targets. |
| `222..226` | Follow the `available Infix(Left)` entry back to the quoted spelling. Here the final token is a string inside an operator declaration. |
| `=++` | Compare the declaration pattern, the earlier non-associative use at precedence 64 and later left-associative uses at 80. |
| `@222..226` | Select the quoted `"++"` declaration. Tokens `#84`, `#88` and `#119` see both its left-associative metadata and the default. Tokens `#21` and `#54` precede its activation. |
| `parents@222..226` | Select `305..311` for `#84`, `305..314` for `#88` and `406..411` for `#119`. The second range contains `#84`, but only `#88` is a direct child of that expression. |
| `?inspect` | The text exists in a comment and has no final token. A missing literal reports `no source match`. |

Pass the package name and an import-free UTF-8 file under its `src/` directory.
The [example](../../crates/mizar-frontend/examples/explain_lexing.rs) uses the
nearest `src/`, edition 2026 and a standalone session without manifest discovery
or dependency resolution. Omit the last argument for the whole stream, quote
one query for a single result, or use `-` to read queries until EOF. The file
is read once. Start a new session after edits.

Token indices and byte offsets start at zero. Ranges exclude their end and
count original bytes including a leading BOM and CRLF. Literal searches use
non-overlapping matches in the loaded text. Only `lexical=` uses the
preprocessed text, where removing comments can shift offsets.

## Reading the evidence

- `environment` identifies the initial lexical environment. `visible` lists
  local candidates with this spelling at the token position. `binding` reports
  the final scope view. The numbered row gives the actual token kind.
- An operator's `boundary` is its declaration completion point. `listed` checks
  whether the environment retained that declaration's operator metadata.
  Missing metadata is reported separately. The `parser input` rows show all
  fixities passed to the parser, including defaults. `available` gives the
  metadata visible for that spelling at this token, with declaration ranges.
- For `@START..END`, copy the exact original range from one local `operator`
  row. A missing or ambiguous range or missing metadata rejects the query.
  Visibility requires the same declaration span, activation point, module,
  spelling, fixity (including associativity) and precedence at the final token.
  Each group lists tokens in source order. `not-visible` has the same spelling
  without that candidate. `unknown` means the token lacks a direct inverse to
  lexical bytes. Comments, string literals and longer tokens like `++~` do
  not count as occurrences of `++`.
- `parents@START..END` groups the visible tokens by direct grammar parent.
  Each parent appears once with its original byte range and loaded text.
  Under it, use any listed `#INDEX` to return to a matching final token.
  Tokens without a matching parser leaf or direct parent contribute no range.
- Grammar parents and ordered children come from the parser's surface tree.
  A dangling operator can survive as a token without a direct grammar parent.
  Read diagnostics alongside the tree, including recovery children. These
  records do not establish an overload winner, proof status or a trace of
  rejected lexer alternatives.

See [lexical preprocessing](../../doc/spec/en/02.lexical_structure.md#210-lexical-preprocessing)
and [term operators](../../doc/spec/en/appendix_b.operator_precedence.md#b2-term-operators).

Run the focused checks with Python 3 after building the example.

```sh
cargo build --locked -p mizar-frontend --example explain_lexing
python3 examples/lexing/check.py "${CARGO_TARGET_DIR:-target}/debug/examples/explain_lexing" -v
```
