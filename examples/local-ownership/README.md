# Which package owns this file?

Open [guide.miz](src/guide.miz). Its two imports reach the same
[pulse.miz](src/relay/src/pulse.miz). If an editor gives you just the path
to that file, can you choose a module?

From the repository root, use a local Rust toolchain with the locked
dependencies already cached. Keep the checkout unchanged during the run.

```sh
CARGO_NET_OFFLINE=true cargo run --locked --offline -p mizar-resolve --example local_ownership
```

The [example](../../crates/mizar-resolve/examples/local_ownership.rs) calls
`read_cargo_workspace` and prints the returned dependency edge and package
keys. The source field for each local package is its opaque Cargo ID.
Expect the paths in those IDs to depend on your checkout.

## Start with a disk path

The [atlas manifest](Cargo.toml) puts the [signal member](src/relay/Cargo.toml)
inside its own `src` directory. Join each package root to each file's
package-relative path and keep every match.

| Workspace path | Result | Why |
| --- | --- | --- |
| [src/guide.miz](src/guide.miz) | Unique | Only `atlas` lists it. Use its ID and module `guide` to load the entry. |
| [src/relay/src/pulse.miz](src/relay/src/pulse.miz) | Ambiguous | Both source trees include it. The file path alone leaves two candidates. |

## Follow an import back to source

`ModuleResolver::load` builds its `ModuleIndex` from locked Cargo inputs.
It looks up a package ID and module path together. The example reports
path ambiguity by counting the inventory matches. Both qualified lookups
succeed.

| Import in `guide` | Target package and module | Path inside that package |
| --- | --- | --- |
| `.relay.src.pulse as Nearby` | `atlas` · `relay.src.pulse` | [src/relay/src/pulse.miz](src/relay/src/pulse.miz) |
| `radio.pulse as Broadcast` | `signal` · `pulse` | [src/pulse.miz](src/relay/src/pulse.miz) |

The leading dot stays in `atlas`. The dependency name `radio` selects
`signal`. For each returned target, the example calls `source` and checks
the module identity, package-relative path, original file path and text
against the Session capture. Compare the two printed paths back to the
workspace before reading the shared `Pulse` declaration.

Now open [missing.miz](src/missing.miz). Its `import radio.guide;` returns
`path.UnknownModule`. The same dependency edge resolves to `signal`, whose
inventory has no `guide`. The resolver cannot borrow it from `atlas`.

This run shows source navigation for a fixed workspace. Cargo and the
resolver read inputs separately. The result gives no freshness guarantee
across edits and says nothing about proof validity.
