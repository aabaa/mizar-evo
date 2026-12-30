# Preview a Mizar export repair in a terminal

This development example uses Node 22 built-ins and a trusted local Linux
`mizar lsp` from the #391 candidate (`e569fea6c`). It opens a real file in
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
`apply` accepts that preview. Type `quit` or send EOF to discard the buffer
at either prompt. The client closes the document and shuts down the server.

For another input, pass a UTF-8 `workspace/src/Name.miz` in a trusted,
single-source native workspace with `mizar.pkg` and `mizar.lock`. This
client expects the candidate's ordered stdio replies, full text sync and
one missing export terminator before a declaration. It accepts only a
single versioned semicolon insertion for the open URI. The outline and
diagnostics describe the frontend buffer. Proof and package acceptance
remain unverified.
