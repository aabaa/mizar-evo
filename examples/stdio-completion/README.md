# Choose a type completion in a terminal

Open [Rings.miz](Rings.miz) in a private buffer with the [Node 22 client](client.mjs).
From the repository root on Linux, use a trusted local build and an absolute
`CARGO_TARGET_DIR`. With dependencies cached, run

```sh
CARGO_BUILD_JOBS=4 cargo build --locked --offline -p mizar-lsp --bin mizar
node examples/stdio-completion/client.mjs "$CARGO_TARGET_DIR/debug/mizar" examples/stdio-completion/Rings.miz 1 38
```

The cursor sits between the two spaces in `being  holds`. Enter `set` or
`object` from the server's list. Choosing `set` shows this preview.

```diff
- "::= 🪐 =:: theorem Rings: for r being  holds r = r;"
+ "::= 🪐 =:: theorem Rings: for r being set holds r = r;"
```

Type `apply v1 set` to approve that preview. The client checks the source
bytes and requests the same completion list again before sending the full
v2 buffer. It then follows the updated outline to the declaration containing
the insertion. Expect `Rings` at `1:19` and the exact theorem text. The
client closes the document and discards the buffer without saving.

Try `cancel` or EOF at either prompt to leave v1 untouched. After choosing
`set`, try `apply v0 set` or `apply v1 object` to see a refusal. Coordinates
start at zero and count UTF-16 units. Replacing `1 38` with `1 5` splits 🪐
and is rejected.

For another trusted UTF-8 `.miz` file, give the line and column of an empty
type slot inside a top-level declaration. Leave spaces or tabs on both sides
between `being` and `holds`. The client accepts only plain syntax keywords
with the exact server item shape. It refuses replacements, snippets, commands
and additional edits. It launches only the specified `mizar` with `lsp` and
no workspace root. It cannot authenticate the binary or lock out concurrent
file changes. An outline can be partial and gives no proof status.
