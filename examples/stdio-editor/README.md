# Preview and undo a Mizar export repair in a terminal

This development example uses Node 22 built-ins and a trusted local Linux
`mizar lsp` built from this checkout. It opens a real file in
a private buffer. Nothing is saved. Only run a binary you trust. The client
checks its absolute path and filename and cannot verify its provenance.

From the repository root, with the isolated Cargo target directory set and
dependencies already cached, build just the server if needed.

```sh
CARGO_BUILD_JOBS=4 cargo build --locked --offline -p mizar-lsp --bin mizar
node examples/stdio-editor/client.mjs "$CARGO_TARGET_DIR/debug/mizar" examples/stdio-editor/compass/src/Bearings.miz
```

Read the E0041 explanation and compare the two lines in the preview. Type
`apply` to accept the insertion in memory. The server places the semicolon
immediately before `theorem`. Check for empty diagnostics and the refreshed
`BearingIdentity` outline. Its name moves from character 31 to 32 on line 1
(zero-based UTF-16). The compass emoji takes two units. The explanation's
byte offset is for context only.

To try an intervening edit, start again and type `note Check north` at the
first prompt. This prepends a comment. Type `apply` to see the client refuse
the old version and fetch a new preview one line lower. Only another
`apply` accepts that preview. Type `quit` or send EOF at any prompt to
discard the buffer. The client closes the document and shuts down the server.

### Undo one approved repair

Try this in a fresh workspace with a second declaration as a reference.

```sh
work=$(mktemp -d)
mkdir "$work/src"
cp examples/stdio-editor/compass/mizar.pkg examples/stdio-editor/compass/mizar.lock "$work/"
file="$work/src/Orbit.miz"
printf ':: Orbit\r:: Transit\r\nexport core ::= 🪐 orbit =:: theorem Transit: for t being object holds t = t;\nlemma Zenith: for z being object holds z = z;\n' > "$file"
node examples/stdio-editor/client.mjs "$CARGO_TARGET_DIR/debug/mizar" "$file"
```

1. At v1, check E0041 and the proposed insertion at (2, 29). Type `apply`.
2. At v2, expect empty diagnostics and `Transit` at (2, 38). Type `undo`.
3. At v3, expect E0041 again and `Transit` back at (2, 37). `Zenith` stays
   at (3, 6) throughout. The client requests the outline, explanation and
   a new preview for v3. Type `quit` to leave it unapplied.

The server retires superseded snapshots even when the document version
increases. On `undo` the client closes that session and opens the exact
pre-repair buffer at the next version in a fresh `mizar lsp` process.
Only the approved insertion is undone. An earlier `note` stays in the
buffer. Each new preview needs a separate `apply`. The client
refuses a mismatched version or edit and stops if the source changes on
disk. These file checks cannot make concurrent writes atomic.

For another input, pass a UTF-8 `workspace/src/Name.miz` in a trusted,
single-source native workspace with `mizar.pkg` and `mizar.lock`. This
client expects the candidate's ordered stdio replies, full text sync and
one missing export terminator before a declaration. It accepts only a
single versioned semicolon insertion for the open URI. The outline and
diagnostics describe the frontend buffer. Proof and package acceptance
remain unverified.

### Check mixed line endings

The client counts CRLF as one break and lone CR and LF as one each.
This case puts two declarations at UTF-16 column 23 in a temporary copy.

```sh
work=$(mktemp -d)
cp -R examples/stdio-editor/compass "$work/"
file="$work/compass/src/Bearings.miz"
printf ':: Map\r:: Route\r\n:: Bearings\nexport core ::= 🧭 =:: theorem North: for n being object holds n = n;\r\n%23stheorem South: for s being object holds s = s;\n' '' > "$file"
node examples/stdio-editor/client.mjs "$CARGO_TARGET_DIR/debug/mizar" "$file"
```

The preview must insert `;` before `theorem North` on line 3. Counting
only LF would select `theorem South`. After `apply`, expect empty diagnostics,
`North` at (3, 32) and `South` unchanged at (4, 31).
