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
outermost@222..226#119,84,88,84
slices@222..226#119,84,88,84
fold@222..226#119,84,88,84/p1
click@222..226#119,84,88,84/p1/4,304,305,306,307,308,309,310,311,312,403,404,405,406,407,408,409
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
| `outermost@222..226#119,84,88,84` | Keep `305..314` and `406..411`. Follow `#84` from its direct parent `305..311` to `305..314`. The repeated `#84` contributes once. |
| `slices@222..226#119,84,88,84` | Join the inner `a++~b!` at `305..311` and the outer-exclusive `++c` at `311..314` to recover `305..314`. Keep `b!++c` at `406..411` separate. |
| `fold@222..226#119,84,88,84/p1` | Reopen `<p1>` at `305..314` to see `<p0>++c`. The child at `305..311` stays folded, `311..314` is original text and `<p2>` at `406..411` stays folded independently. |
| `click@…/p1/…` | In `<p0>++c`, bytes `305..309` select parent `p0` at `305..311` for `#84`. Bytes `309..312` map to `311..314`. Farther along, `404..408` selects `p2` at `406..411` for `#119`. |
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
- For `outermost@START..END#INDEX,...`, choose visible tokens of that declaration.
  Any other index rejects the query. Only their direct parents compete by
  strict range containment. Each `p` number identifies one such node in this
  result. Follow the arrows to every retained unit covering a dropped parent.
  Distinct nodes with equal spans (`same-span`) or partial overlap (`crossing`)
  never suppress each other. `recovered` and `missing` rows contribute no unit.
  This selection makes no claim about semantic independence.
- `slices@START..END#INDEX,...` splits each outermost unit at its selected
  inner parents. Concatenating the pieces in order reproduces that unit's
  original bytes. A unit without inner selections stays whole. The query
  rejects missing or recovered leaves or parents, equal or crossing spans,
  overlapping inner selections, and ranges without exact source bytes
  (including a CRLF normalized inside a unit).
- `fold@START..END#INDEX,.../pN` uses the same selections and checks as
  `slices`. Choose an outermost ID from that selection for `/pN`. The three
  JSON strings show the whole file folded, with only that parent reopened, and
  fully expanded. Each fold keeps its inner IDs. The example uses byte
  ranges without searching for marker text and checks the final bytes
  against the original snapshot in memory. It never edits the file.
- `click@START..END#INDEX,.../pN/BYTE,...` takes zero-based byte offsets in
  the decoded `reopened` string. Each visible byte gives its original offset.
  Every byte of a recorded marker gives the same direct parent range, selected
  token indices (`tokens`) and nested parent numbers (`inner`). No point inside
  the hidden text is inferred. An offset at or beyond the end rejects the query.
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
