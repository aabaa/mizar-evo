# Keep the lemma, narrow the import

The introductory exercise may use facts about objects, but the course
reserves the sets module for the workshop. Both lessons import the same
collection. Can you keep the citation `Facts.ObjectIdentity` in
[src/intro.miz](src/intro.miz) and pass the policy without changing what
the [workshop](src/workshop.miz) can import?

## Work in a disposable copy

Use Bash on Linux with Cargo and this checkout’s trusted `cargo-mizar` and
`mizar` binaries together on PATH. If needed, build the pair from the
repository root with cached dependencies and an absolute, isolated
`CARGO_TARGET_DIR`.

```sh
CARGO_BUILD_JOBS=4 cargo build --locked --offline -p mizar-driver --bin cargo-mizar -p mizar-lsp --bin mizar
export PATH="$CARGO_TARGET_DIR/debug:$PATH"
```

From the repository root, copy the whole example, including its own lock.
All remaining commands run in that copy.

```sh
work=$(mktemp -d)
cp -R examples/narrow-import "$work/"
cd "$work/narrow-import"
export CARGO_NET_OFFLINE=true
cargo mizar doc --locked --offline
```

## Find the smallest import

Open the printed `docs/index.html` locally. Expand **Imports in intro** and
follow **Facts.ObjectIdentity**. The row says “re-export via collection”.
Follow the imported name to [reader/src/objects.miz](reader/src/objects.miz)
and check the public lemma on line 2. Back on the page, **Declaration index**
shows both lessons’ paths to that one declaration.

```sh
cargo mizar deps-check --file src/intro.miz
```

Expect exit 1 and the deny rule from [Cargo.toml](Cargo.toml). Read the
witness, abbreviated here by dropping versions and local package IDs.

```text
course.intro -> reader.collection -> reader.sets
```

[The collection](reader/src/collection.miz) re-exports both modules.
Policy follows every reachable module, even though the exercise cites
only the object lemma. Renaming `Facts` would leave those edges intact.
Removing the sets export would take `Facts.SetIdentity` away from the workshop.

## Repair just the introductory lesson

Import the declaring module under the same alias. Save the old Doc directory
because the generator requires a fresh destination.

```sh
sed -i 's/^import reader\.collection as Facts;$/import reader.objects as Facts;/' src/intro.miz
cargo mizar deps-check --file src/intro.miz
cargo mizar deps-check --all
mv docs docs-before
cargo mizar doc --locked --offline
```

Both checks should exit 0. For `intro`, the reachable count drops from four
to two, `core` and `reader.objects`. Compare **Imports in intro** on both
pages. The same citation still reaches the same file and line, now directly.
Only **Imports in workshop** still lists `Facts.SetIdentity` through the
collection. Doc shows available names and the check enforces module policy.
Neither command verifies proofs.
