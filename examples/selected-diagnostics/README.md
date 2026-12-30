# Which member failed?

Both packages in [coast](coast/Cargo.toml) have a file called `src/route.miz`.
In [chart](coast/east/src/route.miz), the route calls an undefined `detour`.
In [charts](coast/west/src/route.miz), it returns its input directly.
What can the first workspace error tell you about `charts`?

## Capture four independent results

From the repository root on Linux, use Python 3 and a trusted Cargo
installation with cached dependencies. Build the subcommand locally if
needed. Keep the workspace unchanged during capture.

```sh
work=$(mktemp -d)
export CARGO_TARGET_DIR="$work/target" CARGO_NET_OFFLINE=true
CARGO_BUILD_JOBS=4 cargo build --offline --locked -p mizar-driver --bin cargo-mizar
export PATH="$CARGO_TARGET_DIR/debug:$PATH"
cd examples/selected-diagnostics
python3 compare.py save "$work/results"
```

[The example](compare.py) saves locked, offline Cargo metadata and runs
`cargo mizar diagnostics --locked --offline --message-format json` once
per selector. The expected comparison is

```text
--workspace  selected=chart,charts  exit=1  chart src/route.miz: route: name.unresolved: detour
--package chart  selected=chart  exit=1  chart src/route.miz: route: name.unresolved: detour
--package charts  selected=charts  exit=0  success
--package char  selected=(none)  exit=1  expected a matching Mizar workspace member
```

The workspace selected both members and stopped at the first failure.
Only the separate `--package charts` run establishes its success.
`char` is a prefix of both names and matches neither. Its refusal says
nothing about either source file.

## Read the saved results offline

```sh
python3 compare.py show "$work/results"
```

This reads only the saved directory. Compare `0.json` and `1.json`.
The CLI reports are identical. Their `.run` files preserve the different
arguments and actual process exits. Each numbered `.stderr` is saved
separately. Keep the original files together in a fresh directory per
capture. The reports alone cannot authenticate their scope or freshness.

The example expects these two uniquely named Mizar members and all four
runs. Missing or ambiguous inputs and inconsistent exits stop the comparison.
A zero Python exit means the comparison was readable. Use each row's exit
for the corresponding diagnostics outcome.
