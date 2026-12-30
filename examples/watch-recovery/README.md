# Follow a failure through one watch run

Use Python 3.10+ and a development build of `cargo-mizar` on your PATH.
From the repository root, work in a disposable copy. Print its path for
a second terminal.

```sh
demo=$(mktemp -d)
cp -R examples/watch-recovery "$demo/project"
cd "$demo/project"
pwd
python3 watch.py record ../selected 4 --package survey
```

In the second terminal, change to the printed directory. After each JSON
line appears in the first terminal, run **one** of the following steps in
order. Wait for the next line before continuing. Watch can coalesce edits.

```sh
file=basis/src/scale.miz
cp "$file" original
sed 's/equals x/equals missing/' original > next && mv next "$file"  # after 1
sed 's/equals x/equals unit(x)/' original > next && mv next "$file"  # after 2
mv original "$file"                                                # after 3
```

Once watch exits, read the saved run from the first terminal. Reading
needs only Python, the script and the capture directory.

```sh
python3 watch.py read ../selected
```

| Stable report | Event | Result for `--package survey` |
| --- | --- | --- |
| 1 | first | passed |
| 2 | new failure | `survey src/atlas.miz: scale: checker.definition.unknown` |
| 3 | continued failure | `survey src/atlas.miz: scale: name.unresolved: unit` |
| 4 | recovery | passed |

Each row shows the previous stable result, including its error on recovery.
Failure can continue with a different reason. A run starting in failure
still begins with **first**. Two passes give **continued pass**.

To see the difference in ownership, repeat with `record ../whole 4 --workspace`
and read `../whole` separately. Both failures now begin with `basis src/scale.miz`.
The [driver](../../doc/design/mizar-driver/en/cli.md) reports the first
staging error for the selection. The path names the reported owner. Only
the steps above tell us which file was edited.

## Capture limits

`record` starts one `cargo mizar watch --locked --offline --message-format json --count N`
with the given selection. Use a new directory each time. It copies stdout to
`watch.jsonl`, leaves stderr on the terminal and writes `run.json` with the
arguments, exit and a checksum after the process ends. Raw lines alone lack
scope and run boundaries. The checksum detects accidental swaps or edits.
It cannot authenticate a rewritten capture or distinguish identical bytes.

`read` checks the entire capture before printing. A missing file, incomplete
line, wrong count, invalid report or inconsistent exit gives exit 2.
Valid runs return the watch exit, 0 for a final pass and 1 for a final failure.
