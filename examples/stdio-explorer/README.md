# Explore a saved Mizar file in a locked Cargo workspace

Run from the repository root on Linux with procfs, an absolute isolated
`CARGO_TARGET_DIR` and a trusted local `mizar`. The interactive examples
below the Rust client also need Node 22.

## Group returned references by file with Rust

The [Rust client](../../crates/mizar-lsp/examples/references.rs) opens one
saved file at version 1. Select a declaration label or citation by zero-based
line and UTF-16 column. Use a trusted, unchanged local workspace as described
under [Use your own workspace](#use-your-own-workspace).

```sh
cargo build --locked --offline -p mizar-lsp --bin mizar --example references
"$CARGO_TARGET_DIR/debug/examples/references" "$CARGO_TARGET_DIR/debug/mizar" examples/stdio-explorer/recital brass/src/tone.miz 1 24
```

Expect the brass declaration at `[1:24, 1:29)` and uses in `src/duet.miz`
and `src/encore.miz`. Selecting `src/duet.miz 1 35` gives the same group.
Try `src/duet.miz 2 28` for the wood declaration and its one returned use.

The client compares exact file URIs and half-open ranges from both
`includeDeclaration` settings. The single extra location is the label.
An available definition must contain it in the same file. A direct label
selection can have a null definition. Missing or inconsistent role evidence
gives `unknown`. A null inclusive list means unavailable or no match.
Only returned locations are shown. Names, workspace coverage and proof
status play no part in the result.

The client repeats the requests and rechecks the opened bytes before
display. It never opens returned URIs. Equal replies cannot establish a
shared snapshot, origin identity or freshness. Retry if publication is
unavailable or a change is detected.

## Find a declaration in the current file

Append `--symbols` after the relative path of any saved `.miz` file to
query only `textDocument/documentSymbol`. This works independently of
import resolution and index publication. The following shell commands
create a temporary workspace. The client itself only reads the file.

```sh
work=$(mktemp -d)
cp -R examples/stdio-explorer/recital "$work/"
file="$work/recital/src/coast.miz"
printf '\357\273\277::= 🪸 =:: lemma Tide: 2 = 2;\r:: coastline\n::= 🌊 =:: theorem Tide:\r\n  1 = 1;\nlemma Drift: ' > "$file"
node examples/stdio-explorer/client.mjs "$CARGO_TARGET_DIR/debug/mizar" "$work/recital" src/coast.miz --symbols
```

| Input | Expected result |
| --- | --- |
| `list` or `list Tide` | Both names appear in source order. The unfinished `Drift` is omitted. |
| `list * 14` | Both have LSP kind 14. Use `list Tide theorem` to narrow by the server's detail. |
| `go 0 18` | The lemma has `selectionRange [0:18, 0:22)`. The BOM counts once and 🪸 twice. |
| `go 2 19` | The theorem has `selectionRange [2:19, 2:23)` and excerpt `"theorem Tide:\r\n  1 = 1;"`. |
| `go 2 23` | No match. The end of the name is excluded. |

Use `list [NAME [KIND]]` with an exact, case-sensitive name or `*`. For a
member displayed as `Parent.member`, filter by `member`. Each `go` requests
a fresh outline and selects only a unique name at the given zero-based
UTF-16 position. CRLF, CR and LF each count as one line break. The JSON
excerpt covers the full declaration range, preserving original breaks.
An unavailable outline (`null`), an empty outline (`[]`) and no match in a
nonempty outline are distinct. Recovery can leave only some declarations.
The server gives no completeness or proof status.

The client opens the saved text once at version 1. To try a stale selection,
change just a line ending in the temporary file from another terminal, then
repeat `go 2 19`. The client rechecks the raw file before display and discards
the result. Restart to load the changed file. Use `quit` or EOF to exit.

## Follow a citation

For the original citation workflow (#402 R1, `7ca954fc3`), run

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
Positions now refer to `encore`. Enter `symbols` to list that caller's
declarations in the same session. Try `go 1 19` to read `Again`, then
`return` to resume at `Solo.Pulse`. Enter `back` to follow the reverse
reference to `Horn.Pulse`, then try `2 28` in `duet`. Numbers expire on the next
lookup. Only other callers in the latest list are selectable, including
the return jump. A path, URI or declaration cannot be used as a selection.

After a successful imported hover, `symbols` uses the same `list` and `go`
commands as `--symbols`. Before using the saved citation position, `return`
requires an unchanged, nonempty outline and unchanged raw sources, including
both callers. It rechecks the citation and its reference lists before
showing the line. If these checks fail, restart with the saved files.

Each lookup requests hover, definition and both values of
`includeDeclaration`. Definition spans the declaration. References with
the flag set add just its label. Only an empty caller list means no uses.
The server publishes after a quiet period and sends no ready notification.
An initial null hover gets one retry. If all replies are null, the client
can distinguish a miss from lost readiness only by probing a previously
successful position. With no such position, try a known citation.

Saved CRLF callers work across direct imports and re-exports. Run
`node --test --test-name-pattern='^saved CRLF ' examples/stdio-explorer/navigation.test.mjs`
to follow `Red.Pulse` to `Key.Pulse` and back in a temporary workspace.
Both paths lead to the same `chime 1.2.0` lemma in `brass/src/tone.miz`.
Changing only CRLF to LF invalidates the client's saved selection and
return position. This rejection says nothing about server readiness.

The Doc check puts 🎺🎵 before that lemma and runs `mizar doc --locked --offline`.
The original heading starts at line 2, column 19 in one-based Unicode scalars.
The explorer shows the definition starting at `1:20` in zero-based UTF-16
and the name alone at `[1:26, 1:31)`. Regenerate the static HTML after
changing the saved source, even when only the line endings changed.

Before a jump the client rechecks the issuing result and saved sources.
Before display it checks both positions again, including the selected
UTF-16 range, hover, definition and both lists. A missing imported hover
at the selected caller stops the jump. To try invalidation in a temporary
copy of `recital`, edit `src/encore.miz` externally after the first lookup
and select its number. Expect a stale message and no old lines. Restart
to open a new snapshot. These checks cannot make concurrent filesystem
changes atomic.

## Use your own workspace

For your own project pass a trusted workspace directory with regular
`Cargo.toml` and `Cargo.lock` files and a relative path to a saved UTF-8
`.miz` file. Use a self-contained workspace with local dependencies,
working offline Cargo metadata and no native Mizar manifest. Trust the
binary, Cargo configuration and project before running. The example
cannot authenticate or sandbox them. It launches only the explicit binary
with `lsp`. The client reads the caller and local source locations returned
by the server inside the chosen root, rejecting links and nonregular files.
It makes no edits, installs nothing and grants no proof or build credit.

Run `node --test --test-name-pattern='caller outline' examples/stdio-explorer/navigation.test.mjs`
with the same target directory for the round trip and stale return checks.
Omit the name filter for all caller navigation checks. The tests edit only
temporary workspaces.
