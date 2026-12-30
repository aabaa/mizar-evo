# Follow a Mizar citation in a locked Cargo workspace

Use Node 22 on Linux with procfs and a trusted local `mizar` from #402 R1
(`7ca954fc3`). From the repository root, with the isolated target directory
set and the server already built, run

```sh
node examples/stdio-explorer/client.mjs "$CARGO_TARGET_DIR/debug/mizar" examples/stdio-explorer/recital src/duet.miz
```

Enter one pair per line. Both numbers start at zero. Count UTF-16 code
units, including two for 🎼. The client shows the original source line as
a JSON string beside each half-open `[line:column, line:column)` range.
For a multiline declaration it shows the first line.

| Input | Expected result |
| --- | --- |
| `1 35` | Hover identifies `Horn.Pulse` as a lemma from `chime 1.2.0`. Follow the re-export in `score` to `brass/src/tone.miz` at `1:18`. Callers are in `duet` and `encore`. The latter imports `tone` directly. |
| `2 28` | `Flute.Pulse` belongs to `chime 2.1.0`. Its theorem starts at `0:18` in `wood/src/tone.miz`. Only `duet` calls it. |
| `1 17` | The local label `Lead` has no callers. Only the second references list contains its declaration. |
| `0 0` | After a successful lookup the index can be checked again. There is no published match here. |
| `quit` or EOF | Close the document and shut down the server. |

Each lookup requests hover, definition and both values of
`includeDeclaration`. Definition spans the declaration. References with
the flag set add just its label. Only an empty caller list means no uses.
The server publishes after a quiet period and sends no ready notification.
An initial null hover gets one retry. If all replies are null, the client
can distinguish a miss from lost readiness only by probing a previously
successful position. With no such position, try a known citation.

Results are checked again before display. To try invalidation, work in a
temporary copy of `recital`. After the first lookup, change a comment in
`brass/src/tone.miz` externally and repeat the lookup. Expect a stale
message and no old lines. Restart to open a new snapshot. These checks
cannot make concurrent filesystem changes atomic.

For your own project pass a trusted workspace directory with regular
`Cargo.toml` and `Cargo.lock` files and a relative path to a saved UTF-8
`.miz` caller. Use a self-contained workspace with local dependencies,
working offline Cargo metadata and no native Mizar manifest. Trust the
binary, Cargo configuration and project before running. The example
cannot authenticate or sandbox them. It launches only the explicit binary
with `lsp`. The client reads the caller and local source locations returned
by the server inside the chosen root, rejecting links and nonregular files.
It makes no edits, installs nothing and grants no proof or build credit.

## Inspect a declaration with syntax tokens

For a single view, append `--tokens LINE COLUMN` with a position anywhere
inside the declaration. Use a trusted server built from this checkout.
For example, given this saved `src/prism.miz` in your locked workspace,

```mizar
:: reflected light
::= 🔭 =:: lemma Ray: 12 = 12;
:: next observation
```

run the following from the repository root with `project` set to that workspace.

```sh
node examples/stdio-explorer/client.mjs "$CARGO_TARGET_DIR/debug/mizar" "$project" src/prism.miz --tokens 1 17
```

Expect `Ray` at `1:[17,20)`. The innermost declaration from
`documentSymbol` has a `>` beside each row and one context line on
either side where available. Ranges count zero-based UTF-16 units in
the original text before escaping or colouring. CRLF counts as one
break. A multiline comment has separate spans on each nonempty row.

The labels below each row come from `semanticTokens/full` and the
server's legend. Set `NO_COLOR=1` or pipe the output for plain text.
Unclassified text stays plain. The outline may be partial. An unavailable
reply, an empty result and a position outside the outline are distinct.

The client opens one immutable version and exits after one lookup.
Send `cancel` on stdin or interrupt before display to discard it. The
client also discards the view if the saved source differs or becomes
unreadable at the final check. Restart to read a new version.

Run `node --test examples/stdio-explorer/tokens.test.mjs` with the same
target directory. The tests create temporary offline Cargo workspaces.
