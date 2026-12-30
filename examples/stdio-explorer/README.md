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

## Navigate between open documents

Start a separate read-only session with the caller followed by `--history`
and the other saved files to open. From the repository root run

```sh
node examples/stdio-explorer/client.mjs "$CARGO_TARGET_DIR/debug/mizar" examples/stdio-explorer/recital src/duet.miz --history brass/src/tone.miz wood/src/tone.miz src/encore.miz
```

The client numbers these documents from 1 in argument order. Use
`go DOCUMENT LINE COLUMN` with a zero-based UTF-16 position inside a
citation. Only a definition in another open document can be selected.

| Input | Where you land |
| --- | --- |
| `go 1 1 35` | The brass definition of `Pulse` in document 2 |
| `back` | The original cursor inside `Horn.Pulse` in document 1 |
| `forward` | The same brass declaration |
| `back`, then `go 1 2 28` | The wood definition of `Pulse` in document 3 |
| `forward` | No forward entry remains after the new jump |
| `go 4 1 37`, then `back` | The brass declaration, then `Solo.Pulse` in document 4 |
| `close 2` | Clears history in both directions. Other numbers stay fixed. |

Each line shows the URI, buffer version, half-open range, cursor and raw
source line. Both versions of the package can have a buffer at version 1.
The client opens each file once and never edits or reopens it. It checks
the original hover and definition again before displaying a history entry.
A changed or missing open source, even a line ending change, ends navigation
on the next attempted move. Restart for a new snapshot. Use `quit` or EOF
to close the remaining documents.

With the same server built, run `node --test examples/stdio-explorer/history.test.mjs`
for the history cases. Only the tests edit temporary copies.
