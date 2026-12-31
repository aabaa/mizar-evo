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

## Read another workspace's saved diagnostics

Use [read_saved.py](read_saved.py) when you already have **one unchanged
capture** and an independently retained original record for it. The coast
example does not produce this record. Supply it from a trusted source outside
the results directory. Recomputing hashes from the files under examination
would defeat the check. The reader cannot establish origin, freshness or
whether the workspace stayed unchanged.

```sh
python3 -B read_saved.py /path/to/results /trusted/original.json
```

The directory must contain exactly `metadata.json` and one numbered
`.run`, `.json` and `.stderr` triple per recorded invocation, all regular
files without links. Use the same Cargo metadata format 1 with `--no-deps`
as above. Package IDs must correspond one-to-one to `workspace_members`,
with distinct names and explicit `package.metadata.mizar.edition = "2026"`
for every member. The reader never visits paths in the metadata.

Each digest below stands for 64 lowercase SHA-256 hex digits over the
original file bytes, including final newlines and even empty stderr.
The key `"7"` identifies the files only. Use the complete opaque Cargo ID
in place of the placeholder.

```json
{
  "metadata_sha256": "<metadata.json digest>",
  "runs": {
    "7": {
      "selector": ["--package", "bays"],
      "selected_ids": ["<exact Cargo package ID>"],
      "run_sha256": "<7.run digest>",
      "json_sha256": "<7.json digest>",
      "stderr_sha256": "<7.stderr digest>"
    }
  }
}
```

The saved `argv` must be the diagnostics command above followed by the
exact selector. For `--package`, the supplied ID must identify the member
with that exact argument. An unmatched argument requires an empty ID list
and the matching-member refusal above. For `["--workspace"]`, supply every
member ID once. Never pair runs by package name, file path or error text.

The reader checks each recorded exit against the five-field version 1
`command_finished` report. It prints one JSON array in run-number order
only after every check passes. Each row reports the selection, exit, error
and stderr byte count for that invocation. A workspace selection says
nothing about which members finished. Run the synthetic checks from this
directory with `python3 -B -m unittest test_read_saved`.
