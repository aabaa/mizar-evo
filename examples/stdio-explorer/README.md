# Follow a Mizar citation in a locked Cargo workspace

Use Node 22 on Linux with procfs and a trusted local `mizar` from #402 R1
(`7ca954fc3`). From the repository root, with the isolated target directory
set and the server already built, run

```sh
node examples/stdio-explorer/client.mjs "$CARGO_TARGET_DIR/debug/mizar" examples/stdio-explorer/recital src/duet.miz
```

Enter a position as a pair on one line. Both numbers start at zero. Count UTF-16 code
units, including two for 🎼. The client shows the original source line as
a JSON string beside each half-open `[line:column, line:column)` range.
For a multiline declaration it shows the first line.

| Input | Expected result |
| --- | --- |
| `1 35` | Hover identifies `Horn.Pulse` as a lemma from `chime 1.2.0`. Follow the re-export in `score` to `brass/src/tone.miz` at `1:18`. Callers are in `duet` and `encore`. The latter imports `tone` directly. |
| `2 28` | `Flute.Pulse` belongs to `chime 2.1.0`. Its theorem starts at `0:18` in `wood/src/tone.miz`. Only `duet` calls it. |
| `1 17` | The local label `Lead` has no callers. Only the second references list contains its declaration. |
| `0 0` | After a successful lookup the index can be checked again. There is no published match here. |
| `quit` or EOF | Close all open documents and shut down the server. |

After `1 35`, enter the `ref N` printed beside `encore` in the first list.
The client opens that saved caller and queries the start of `Solo.Pulse`.
Expect the same lemma, version and definition, with the direct access path.
Positions now refer to `encore`. Enter `back` to follow the reverse reference
to `Horn.Pulse`, then try `2 28` in `duet`. Numbers expire on the next
lookup. Only other callers in the latest list are selectable, including
the return jump. A path, URI or declaration cannot be used as a selection.

Each lookup requests hover, definition and both values of
`includeDeclaration`. Definition spans the declaration. References with
the flag set add just its label. Only an empty caller list means no uses.
The server publishes after a quiet period and sends no ready notification.
An initial null hover gets one retry. If all replies are null, the client
can distinguish a miss from lost readiness only by probing a previously
successful position. With no such position, try a known citation.

Before a jump the client rechecks the issuing result and saved sources.
Before display it checks both positions again, including the selected
UTF-16 range, hover, definition and both lists. A missing imported hover
at the selected caller stops the jump. To try invalidation in a temporary
copy of `recital`, edit `src/encore.miz` externally after the first lookup
and select its number. Expect a stale message and no old lines. Restart
to open a new snapshot. These checks cannot make concurrent filesystem
changes atomic.

For your own project pass a trusted workspace directory with regular
`Cargo.toml` and `Cargo.lock` files and a relative path to a saved UTF-8
`.miz` caller. Use a self-contained workspace with local dependencies,
working offline Cargo metadata and no native Mizar manifest. Trust the
binary, Cargo configuration and project before running. The example
cannot authenticate or sandbox them. It launches only the explicit binary
with `lsp`. The client reads the caller and local source locations returned
by the server inside the chosen root, rejecting links and nonregular files.
It makes no edits, installs nothing and grants no proof or build credit.

Run `node --test examples/stdio-explorer/navigation.test.mjs` with the
same target directory for the caller navigation checks. The tests create
temporary workspaces with two new callers and edit only those copies.
