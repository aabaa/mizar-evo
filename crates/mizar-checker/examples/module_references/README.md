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

## Find the shortest passage that uses two declarations

Use `span FILE BYTE FILE BYTE` with two original declaration positions.
Each position must select exactly one source symbol referenced in the
checked entry. The two `SymbolId` values must differ. File paths are
relative to the workspace and bytes must be UTF-8 boundaries before EOF.

With the same CRLF `folio` files, choose the west predicate and east lemma.

```bash
cargo run --quiet --locked --offline -p mizar-checker --example module_references -- \
  "$root" folio pages span src/west.miz 40 src/east.miz 40
```

The call `W.agrees(x,x)` and `E.Stamp` span [83..185) in `pages.miz`
(102 bytes). The citation `W.AgreeDef` and `E.Stamp` span **[166..185)**
(19 bytes). The report returns the shorter passage and links its complete
references [166..176) and [178..185) back to `west.miz` [34..73) and
`east.miz` [9..50), respectively.

Every distinct passage tied for shortest appears in byte order, with
all complete uses of the selected symbols in it. Builtins cannot supply
either declaration. Missing or ambiguous selections, inexact mappings
and changed inputs prevent output. The query leaves the files unchanged.

## Find the shortest passage from a fixed reference

Use `fixed START END FILE BYTE` to keep one particular entry occurrence
in every candidate. The original half-open range `[START..END)` must
match exactly one complete checked source reference. Select a different
`SymbolId` with an original declaration position as for `span`.

With the same CRLF `folio` files, keep the call and then the citation
while looking for a use of the east lemma.

```bash
cargo run --quiet --locked --offline -p mizar-checker --example module_references -- \
  "$root" folio pages fixed 83 96 src/east.miz 40
cargo run --quiet --locked --offline -p mizar-checker --example module_references -- \
  "$root" folio pages fixed 166 176 src/east.miz 40
```

Fixing `W.agrees(x,x)` (#0) gives **[83..185)** (102 bytes). The report
also links `W.AgreeDef` (#4) inside that passage, but it cannot replace
the call. Fixing #4 gives **[166..185)** (19 bytes), the passage that
`span` chooses when either occurrence is eligible. Both end at `E.Stamp`.
The same rules for ties, containment, builtins and current inputs apply.

## Which occurrence needs the longest passage to its nearest partner?

Use `directed FILE BYTE FILE BYTE` with the same declaration positions as
`span`. The first declaration is A and the second is B. For each checked
use of A, the query measures the shortest original byte interval containing
that entire use and a complete use of B. It lists each minimum, then shows
every starting use with the largest minimum and all its nearest partners.
The query repeats the calculation from B to A in the same snapshot.
Occurrence numbers stay distinct even when intervals coincide. An empty
side has no minimum. As with `span`, both positions must select referenced
source declarations with different `SymbolId` values.

```bash
cargo run --quiet --locked --offline -p mizar-checker --example module_references -- \
  "$root" folio pages directed src/west.miz 40 src/east.miz 40
```

In the CRLF `folio` example, reaching `E.Stamp` (#5) requires **102 bytes**
from `W.agrees(x,x)` (#0) and 19 from `W.AgreeDef` (#4). The maximum is
[83..185). Starting at #5 gives **19 bytes** because #4 is its nearest
partner at [166..176), so the reverse passage [166..185) misses the call.

## How wide must the search be for every origin to find a partner?

Use `width FILE BYTE FILE BYTE BUDGET` to select the two sets of checked
uses as in `directed`. Each origin can use its own passage and several
origins can share a partner. The budget includes passages of exactly
that many original bytes. An origin loses all partners only when its
shortest passage exceeds the budget.

```bash
cargo run --quiet --locked --offline -p mizar-checker --example module_references -- \
  "$root" folio pages width src/west.miz 40 src/east.miz 40 19
```

```text
budget 19 bytes | partner reuse allowed
A -> B | minimum 102 bytes
  limiting #0 -> #5 [83..185) | 102 bytes
  no partner within budget #0
  nearest #4 -> #5 [166..185) | 19 bytes
B -> A | minimum 19 bytes
  limiting #5 -> #4 [166..185) | 19 bytes
both directions | minimum 102 bytes | limited by A -> B
```

In `folio`, #4 and #5 can reach each other at 19 bytes. Covering both
directions requires the larger minimum because #0 also needs to reach #5.
Each direction marks every origin that sets its minimum as `limiting`
and lists all tied nearest partners by row.

## Which references are nearest to each other?

Use `mutual FILE BYTE FILE BYTE` with the same declaration positions and
complete byte intervals as `directed`. Each occurrence chooses every use
of the other declaration tied for its shortest passage. The report shows
each mutual pair once, points one-way arrows from the choosing occurrence
to its partner, and lists every occurrence with no mutual partner. Pairs
chosen by neither side are omitted. Equal passages keep distinct row IDs.

```bash
cargo run --quiet --locked --offline -p mizar-checker --example module_references -- \
  "$root" folio pages mutual src/west.miz 40 src/east.miz 40
```

In `folio`, both west uses choose the only east use, `E.Stamp` (#5).
From #5 the citation `W.AgreeDef` (#4) is closer than the call (#0).

```text
one-way #0 -> #5 [83..185) | 102 bytes
mutual #4 <-> #5 [166..185) | 19 bytes
no mutual partner #0
```

## Which nearest partners change if one occurrence is unavailable?

Use `exclude START END FILE BYTE` with the same selectors as `fixed`.
The complete entry range identifies the partner to exclude (B). The
declaration position selects the starting uses (A). All checked rows
stay in the table. Only that one B occurrence becomes ineligible as
a partner, even if it lies inside a replacement passage.

```bash
cargo run --quiet --locked --offline -p mizar-checker --example module_references -- \
  "$root" folio pages exclude 166 176 src/east.miz 40
```

In `folio`, start at `E.Stamp` (#5) and exclude `W.AgreeDef` (#4).
Reaching the other use of the west predicate, `W.agrees(x,x)` (#0),
adds **83 original bytes**.

```text
before #5 -> #4 [166..185) | 19 bytes
  substitute #5 -> #0 [83..185) | 102 bytes (+83)
```

The comparison lists only sources that lose a nearest partner. It shows
every remaining minimum, including distinct rows with the same passage.
A `surviving tie` adds zero bytes. With `no candidate`, there is no new
passage or growth to measure.
