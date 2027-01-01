# Follow a module reference in both directions

Run this example from the repository root against a local, locked Mizar
workspace. Give it the workspace directory, Cargo member name and dotted
entry module path below `src/`. Keep the inputs unchanged during the run.

```bash
set -eu
root=$(mktemp -d)
mkdir "$root/src"
touch "$root/src/lib.rs"
cat > "$root/Cargo.toml" <<'TOML'
[workspace]
[package]
name = "atlas"
version = "0.1.0"
edition = "2024"
[package.metadata.mizar]
edition = "2026"
TOML
(cd "$root" && cargo generate-lockfile --offline)
cat > "$root/src/relations.miz" <<'MIZ'
definition
  let x, y be set;
  pred EqualDef: same_set(x,y) means x = y;
end;
definition mode ParcelDef: Parcel is set; end;
lemma Reflexive: for x being set holds x = x;
MIZ
cat > "$root/src/shelf.miz" <<'MIZ'
import .relations;
export relations;
MIZ
cat > "$root/src/reader.miz" <<'MIZ'
import .shelf as R;
theorem Copy: for x being set holds R.same_set(x,x) by R.EqualDef, R.Reflexive, R.ParcelDef;
MIZ
browse_module() {
  cargo run --quiet --locked --offline -p mizar-checker --example module_references -- "$root" atlas "$@"
}
browse_module reader
browse_module reader use 75
browse_module reader refs src/relations.miz 32
```

Start at byte 75 in `reader.miz`. The citation `R.EqualDef` leads through
`shelf` to the predicate at `src/relations.miz:3:3`, bytes `[32..73)`.
Looking back from byte 32 finds both the call (#0) and the citation (#1).
The other two uses lead to a lemma and a mode. Paths are relative to the
workspace where possible. Line and character numbers start at one. Byte
offsets start at zero in the original file and exclude the end.

## What the result covers

[The example](main.rs) groups the entry's `check_module_references` rows by
`SymbolId`. Each number is a table index for this run. A use can span an
entire application. A position selects every matching range. Reverse lookup
covers only checked uses in this entry. A mode label can have a row even
when a type annotation has none. Builtins have no disk declaration. A
successful lookup establishes no proof or executable binding.

Try these two edits in separate modules in the same shell. Both commands
should fail without printing a partial table.

```bash
sed 's/R.EqualDef/R.Missing/' "$root/src/reader.miz" > "$root/src/missing.miz"
sed 's/R.same_set(x,x)/Missing(x)/' "$root/src/reader.miz" > "$root/src/unsupported.miz"
if browse_module missing; then exit 1; fi
if browse_module unsupported; then exit 1; fi
```

The missing citation yields `name.unresolved: R.Missing`. The second call
has an unsupported form and yields `name.unsupported-application`. A
successful check with no matching row says only that the table has no
occurrence at that position.
