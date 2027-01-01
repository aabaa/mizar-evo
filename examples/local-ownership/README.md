# Which package owns this file?

Open [guide.miz](src/guide.miz). Its two imports reach the same
[pulse.miz](src/relay/src/pulse.miz). If an editor gives you just the path
to that file, can you choose a module?

From the repository root, use a local Rust toolchain with the locked
dependencies already cached. Keep the checkout unchanged during the run.

## Jump to another import of the same file

Pass one or more zero-based byte positions in the loaded entry text.
In `guide.miz`, byte 27 starts `Nearby` and byte 50 starts `Broadcast`.

```sh
CARGO_NET_OFFLINE=true cargo run --locked --offline -p mizar-resolve --example local_ownership -- \
  --same-file 27 50 --from src/guide.miz atlas
```

| Loaded byte | Selected import | Other direct import |
| --- | --- | --- |
| 27 | `Nearby` at `7..33` | `Broadcast` at `35..59` |
| 50 | `Broadcast` at `35..59` | `Nearby` at `7..33` |

Each byte must fall inside exactly one half-open import range. The comma
at byte 33 and the uses in the lemma are outside both ranges.
The resolver records `src/relay/src/pulse.miz` for both targets. The
query compares those disk paths exactly, without following symlinks or
matching file contents. Read each `Pulse` origin with its own Cargo ID
and module path. Source IDs are local to their respective loads.

## Find the imports of a shared file

Pass the original path after `--owners`. Choose the entry with its path
and owning package name after `--from`. Both paths are relative to this
example's workspace. The query only looks up paths already loaded from
disk and requires a unique entry for that path and package.

```sh
CARGO_NET_OFFLINE=true cargo run --locked --offline -p mizar-resolve --example local_ownership -- \
  --owners src/relay/src/pulse.miz --from src/guide.miz atlas
```

Read each owner with its own direct import sites in `guide`. Follow
`Nearby` to `atlas` · `relay.src.pulse` and `Broadcast` to `signal` ·
`pulse`. The half-open byte ranges index the loaded entry text. The
capture and resolver source IDs belong to separate loads and are local
to this run. Match owners by Cargo ID and module path.

To start from either owner of the shared file, use
`--from src/relay/src/pulse.miz atlas` or
`--from src/relay/src/pulse.miz signal`. With the same `--owners` path,
the selected module is the entry itself. The other owner remains listed
with no direct import. A shared file alone creates no import edge.

## Fixed walkthrough

With no arguments the example also shows the missing-module case.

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
