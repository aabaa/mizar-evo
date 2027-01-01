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

## Compare two ranges in one entry

Use `compare LEFT_START LEFT_END RIGHT_START RIGHT_END` with two distinct,
nonempty half-open byte ranges in the **original entry file**. All four
offsets must be UTF-8 boundaries. The ranges may overlap. A site counts
on each side that contains it in full. Cutting through a site gives a
separate partial overlap on that side. Touching an endpoint does not.

For example, start with a fresh locked package named `folio` using the
manifest settings above. From the repository root, with `root` pointing
to that package, preserve the CRLF endings and UTF-8 comment below.

```bash
printf '%s\r\n' 'definition' '  let a, b be set;' \
  '  pred AgreeDef: agrees(a,b) means a = b;' 'end;' \
  'lemma Stamp: for x being set holds x = x;' \
  'lemma Margin: for t being set holds t = t;' > "$root/src/west.miz"
printf '%s\r\n' ':: East' 'lemma Stamp: for z being set holds z = z;' > "$root/src/east.miz"
printf '%s\r\n' 'import .west as W, .east as E;' ':: α and β' \
  'theorem Alpha: for x being set holds W.agrees(x,x) by W.Stamp, W.Margin;' \
  'theorem Beta: for y being set holds y in y by W.AgreeDef, E.Stamp;' > "$root/src/pages.miz"
cargo run --quiet --locked --offline -p mizar-checker --example module_references -- \
  "$root" folio pages compare 83 115 111 185
```

| Owner | Original occurrences in `pages.miz` | Original declaration |
| --- | --- | --- |
| Shared | `W.agrees(x,x)` [83..96) and `W.AgreeDef` [166..176) | `west.miz` [34..73) |
| Left only | `W.Stamp` [100..107) | `west.miz` [81..122) |
| Right only | `E.Stamp` [178..185) | `east.miz` [9..50) |

The same checked table supplies both sides. The call and citation share
a `SymbolId`, while the two lemmas named `Stamp` have distinct identities.
Both ranges cut through `W.Margin` [109..117). The builtin `y in y`
[156..162) appears separately on the right. Neither adds a source owner.

Invalid ranges, unsupported references, inexact source mappings and failed
currentness checks produce no partial report. The comparison describes
checked sites in this entry only. It cannot identify proof blocks, establish
theorem dependencies or proof success, or show that a declaration is unused
across the workspace or safe to delete.

## Find other spellings of a checked reference

Use `spellings BYTE [BYTE ...]` to start from a UTF-8 boundary inside a
checked entry occurrence. Each distinct position selects all containing
sites independently. Follow `from` to the original declaration or use the
start byte of an `other` site to navigate back. Only sites with the same
resolved `SymbolId` qualify. Within that group, identical original text is
skipped. The comparison uses the entire written site, including arguments
and spacing. The displayed syntax kind comes from the entry node.

With the CRLF `folio` files above, follow both directions in one query.

```bash
cargo run --quiet --locked --offline -p mizar-checker --example module_references -- \
  "$root" folio pages spellings 85 168 101 179 158 96
```

Byte 85 in `W.agrees(x,x)` [83..96) finds `W.AgreeDef` [166..176).
Byte 168 finds the call in return. Both lead to `src/west.miz` [34..73).
Bytes 101 and 179 select distinct `Stamp` declarations with no other
spelling. The builtin at 158 and the excluded end at 96 have no source
reference. Invalid positions, missing witnesses, inexact mappings or
changed inputs prevent the whole report.

## Trace one range to its declarations and other uses

Use `trace START END [BYTE]` to find every checked source reference wholly
inside one nonempty original byte range `[START..END)`. Each `SymbolId`
links those sites to its original declaration and every disjoint written
use in the same checked entry. A site touching an endpoint from outside
counts as disjoint. Partial overlaps and builtins appear separately.

Supply an optional byte in an inside or outside use to select every
matching symbol that occurs on both sides. The report marks each selected
group with the matching occurrence numbers and keeps the other groups
visible. A position with no qualifying use gets an explicit miss. Use
UTF-8 boundaries in the original entry, with `BYTE` before EOF.

With the unchanged CRLF `folio` files above, find where the predicate
cited in Beta is called elsewhere in the entry.

```bash
cargo run --quiet --locked --offline -p mizar-checker --example module_references -- \
  "$root" folio pages trace 103 185 85
```

Byte 85 selects the outside call `W.agrees(x,x)` [83..96). Follow its
group to the declaration in `west.miz` [34..73) and back to the citation
`W.AgreeDef` [166..176). `W.Margin` and `E.Stamp` have no outside checked
use here. The cut through `W.Stamp` and the builtin `y in y` select neither.

The query follows checked module references only. It does not track
local binders. Missing source witnesses, inexact locations or changed
inputs prevent the report from being printed.
