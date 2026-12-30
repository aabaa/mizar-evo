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

## Find a declaration and its neighbors

Use the same setup with a server that provides hierarchical document symbols.

```sh
node examples/stdio-explorer/client.mjs "$CARGO_TARGET_DIR/debug/mizar" examples/stdio-explorer/recital src/duet.miz --neighbors
```

Enter `select 1 17` to find `Lead` by its name. Try `select 1 35` inside the
citation and expect no name there. At that same position `contain 1 35`
finds the enclosing lemma. Its next declaration is `Reply`. Enter
`select 2 6` to visit it and see `Lead` as its previous neighbor.

Both commands use zero-based UTF-16 and exclude the end of each range.
`select` uses the name's `selectionRange`. `contain` uses the innermost
declaration's full `range`. For a field, Parent is its structure. Previous
and Next stay within that structure's returned children, even if another
structure has an identically named field. Top-level declarations have no
parent. Use a result's selection start for the next lookup.

Each lookup reads the open v1 syntax outline. Recovery and unsupported
syntax can leave gaps. An unavailable outline, an empty outline and a
miss are distinct. Invalid spans and overlapping or unordered siblings
discard the result. If the saved source changes or disappears, restart
to open a fresh snapshot. Enter `quit` or send EOF to finish.
