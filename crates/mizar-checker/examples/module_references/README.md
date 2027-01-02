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

## Open declaration files for a selection

Use `files START END [FILE BYTE]` to list the original files and positions
of declarations referenced wholly within the entry selection. Each file
lists its declarations in byte order with their checked occurrence numbers.
Each `SymbolId` keeps its own row even when two declarations share a path
or a position.

Supply a workspace-relative file and an original UTF-8 byte position before
EOF to return to every site in the selection for each matching declaration.
The index stays visible on a miss. Unlike `refs`, this lookup excludes
uses outside the selection. The same nonempty half-open range, exact mapping
and snapshot checks as `trace` apply. Partial overlaps and builtins appear
separately and supply no opening positions.

With the unchanged CRLF `folio` files above, select both the call and
citation and open the predicate in `west.miz`.

```bash
cargo run --quiet --locked --offline -p mizar-checker --example module_references -- \
  "$root" folio pages files 83 185 src/west.miz 40
```

Byte 40 in `west.miz` selects [34..73) and returns to `W.agrees(x,x)`
[83..96) and `W.AgreeDef` [166..176) in `pages.miz`. The same byte in
`east.miz` lies inside its `Stamp` [9..50). That lemma and the other
`Stamp` in `west.miz` [81..122) have separate rows and occurrence numbers.

## Review references from one declaration file

Use `origin FILE` with a workspace-relative path to select every recorded
site in the entry whose original declaration is in that file. Each line
group gives the individual half-open disk ranges to select in the entry.
Sites are grouped by their starting line. Rows marked `other file` give
context on the same line and stay outside the selection. Builtins have
no declaration file and are omitted.

With the unchanged CRLF `folio` files above, run

```bash
cargo run --quiet --locked --offline -p mizar-checker --example module_references -- \
  "$root" folio pages origin src/west.miz
```

| Line in `pages.miz` | Select | Other file |
| --- | --- | --- |
| 3 | `W.agrees(x,x)` [83..96), `W.Stamp` [100..107), `W.Margin` [109..117) | |
| 4 | `W.AgreeDef` [166..176) | `E.Stamp` [178..185) |

Each `S` number identifies one resolved `SymbolId` in this run. The call
and citation share one ID. The two recorded declarations named `Stamp`
have distinct IDs. The report uses the current checked table only. It
does not remove a file, resolve names again or assess possible replacements.

## Read several declarations' uses together

Use `lines FILE BYTE FILE BYTE ...` to select at least two distinct
declarations by original file and byte, as in `files`. Every position must
match a checked declaration. Each matching `SymbolId` counts once.

The query lists every original entry line with at least one complete site
for each selected symbol. Only when no single line qualifies does it list
all qualifying pairs of lines, including nonadjacent ones. Each result
links every complete use of the selected symbols on those lines to its
declaration. Builtins and sites crossing a line break cannot contribute,
even if a pair includes both sides of the break.

With the unchanged CRLF `folio` files above, try the predicate and the
eastern lemma, then the two lemmas named `Stamp`.

```bash
cargo run --quiet --locked --offline -p mizar-checker --example module_references -- \
  "$root" folio pages lines src/west.miz 40 src/east.miz 40
cargo run --quiet --locked --offline -p mizar-checker --example module_references -- \
  "$root" folio pages lines src/west.miz 90 src/east.miz 40
```

The first result is line 4 alone. `W.AgreeDef` [166..176) refers to the
same predicate as the call on line 3, and `E.Stamp` [178..185) shares
line 4 with it. The second result pairs line 3 (`W.Stamp` [100..107))
with line 4 (`E.Stamp`). The search stops at two lines and makes no
claim about larger sets or the shortest contiguous byte range.

## Choose one line to share

Use `best FILE BYTE FILE BYTE ...` with the same declaration positions
as `lines`. It returns every entry line tied for the most distinct
selected `SymbolId`s and lists the declarations missing from each line.
Each complete use links to its declaration, but repeated uses of one
symbol on a line count once. Builtins and uses spanning a line break
contribute nothing. If no selected use fits on one line, the report
lists all selected declarations as missing.

With the unchanged CRLF `folio` files above, select the predicate and
both lemmas named `Stamp`.

```bash
cargo run --quiet --locked --offline -p mizar-checker --example module_references -- \
  "$root" folio pages best src/west.miz 40 src/west.miz 90 src/east.miz 40
```

Both lines cover two of the three symbols. The call on line 3 and the
citation on line 4 lead to the same predicate in `west.miz` [34..73).

| Line in `pages.miz` | Complete selected uses | Missing declaration |
| --- | --- | --- |
| 3 | `W.agrees(x,x)` [83..96), `W.Stamp` [100..107) | `Stamp` in `east.miz` [9..50) |
| 4 | `W.AgreeDef` [166..176), `E.Stamp` [178..185) | `Stamp` in `west.miz` [81..122) |
