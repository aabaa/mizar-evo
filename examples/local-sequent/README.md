# Which `Inner` does the theorem use?

[Open boxes.miz](src/boxes.miz). The local definition and the theorem each
introduce an `Inner` and an `Outer`. To trace the names in the final line,
run this from the repository root with the locked Rust dependencies cached.

```sh
cargo run --offline --locked -p mizar-checker --example local_sequent -- examples/local-sequent
```

The [reader](../../crates/mizar-checker/examples/local_sequent.rs) prints the
original file and links back to it with one-based line and column numbers.
In the binding rows, follow `10:9` back to `Inner` at [8:7](src/boxes.miz#L8).
The other `Inner` at [2:7](src/boxes.miz#L2) owns the uses on lines 3 and 4.
Uses appear in checker order. The long symbol identities include the local
package path. The citation on [line 10](src/boxes.miz#L10) points to the same
predicate identity as the definition on [line 3](src/boxes.miz#L3).

## Find the binding at one byte

Byte 255 is inside the final `Inner` on [line 10](src/boxes.miz#L10).
From the repository root, select it with a zero-based UTF-8 byte offset
at the start of a character in the original file.

```sh
cargo run --offline --locked -p mizar-checker --example local_sequent -- examples/local-sequent --binding-at 255
```

The result links the selected use to the declaration on [line 8](src/boxes.miz#L8).

```text
examples/local-sequent/src/boxes.miz byte 255 (exact original bytes, no proof checked)
[253, 258) -> binding #3 Inner declared at [175, 180)
other written use [229, 234)
```

Each range includes its start and excludes its end. Binding numbers belong
to this check. The theorem's other use is on [line 9](src/boxes.miz#L9).
The definition's `Inner` at `[17, 22)` has a different identity.

Selecting a declaration shows its recorded written uses. Selecting a use
omits that use. Guard terms at the declaration range are excluded. Only
checked binding and term ranges count. Overlapping matches yield candidates
only, and a gap means the check recorded no such range there. The query
rejects invalid offsets and ranges it cannot map exactly to the same original.

## Which bindings cross a fragment boundary?

Select one nonempty range of original UTF-8 bytes. Both offsets must fall
on character boundaries. This selection starts at the definition's first
written `Inner` on [line 3](src/boxes.miz#L3) and ends partway through
the theorem's `Inner` on [line 9](src/boxes.miz#L9).

```sh
cargo run --offline --locked -p mizar-checker --example local_sequent -- examples/local-sequent --binding-boundaries 57 231
```

The definition's `Inner` supplies two uses inside `[57, 231)`. The theorem
declares a different `Inner` inside the selection and uses it again outside.
This excerpt shows how the binding IDs separate them.

```text
external binding #0 Inner declared at [17, 22)
  inside written uses [115, 120), [57, 62)
internal binding #3 Inner declared at [175, 180)
  outside written uses [253, 258)
partial written use [229, 234) of #3 Inner declared at [175, 180)
```

A crossing requires one site wholly inside and the other wholly outside.
The report lists partially selected declarations and uses separately, then
guard terms whose declaration ranges intersect the selection. It requires
exact ranges in the same original source. It covers only recorded written
uses and cannot establish a complete free-variable list or whether a
fragment can safely move. It makes no edits.

## Compare a proposed selection with each `Inner`

Byte 59 selects a written use in the definition. Byte 177 selects the
theorem's declaration. Compare both with one list of candidate positions
in the same check.

```sh
cargo run --offline --locked -p mizar-checker --example local_sequent -- examples/local-sequent --binding-selection 59,177 230 17..22 58 59 253..256 115..131 0
```

Use one byte or comma-separated bytes before the candidate list. For each
selection, read the `included` and `missing` rows together to get the
declaration and every recorded written use in original source order.
`mixed` marks a proposed site with a different binding ID.

```text
selection at 59 for binding #0
  included #0 Inner declaration [17, 22)
  included #0 Inner written use [57, 62)
  missing #0 Inner written use [115, 120)
  mixed #3 Inner written use [229, 234)
  excluded guard #0 [17, 22)
selection at 177 for binding #3
  mixed #0 Inner declaration [17, 22)
  mixed #0 Inner written use [57, 62)
  missing #3 Inner declaration [175, 180)
  included #3 Inner written use [229, 234)
  missing #3 Inner written use [253, 258)
  excluded guard #3 [175, 180)
```

Each byte must start a UTF-8 character. Bytes 58 and 59 count once because
they identify the same use. A candidate `START..END` must match one whole
site exactly. The report lists the partial `253..256`, the two matches for
`115..131` and the gap at byte 0 separately. None counts toward the proposal.
Ambiguous selections yield no binding choice. Guards never count as written
uses. The reader makes no edits and cannot determine whether a rename is safe.

## Which uses of `Inner` belong together in a selection?

Give the declaration spelling and one nonempty range of original UTF-8
bytes. The reader finds the written uses directly from the check.

```sh
cargo run --offline --locked -p mizar-checker --example local_sequent -- examples/local-sequent --binding-uses Inner 57 256
```

```text
examples/local-sequent/src/boxes.miz [57, 256) (exact original bytes, no proof checked)
selected binding #0 Inner declared at [17, 22)
  inside written uses [57, 62), [115, 120)
selected binding #3 Inner declared at [175, 180)
  inside written uses [229, 234)
excluded partial written use [253, 258) of #3 Inner declared at [175, 180)
excluded guard for #3 Inner declared at [175, 180)
```

Both uses of `#0` point back to [line 2](src/boxes.miz#L2), outside the
selection. The use on [line 9](src/boxes.miz#L9) belongs to the
declaration on [line 8](src/boxes.miz#L8). Each binding ID groups only whole
uses in source order, leaving the gaps untouched. The guard at the declaration
and the cut-off use on [line 10](src/boxes.miz#L10) are shown separately.
These locations establish neither edit impact nor rename safety.

## Where would the next `Inner` jump take me?

Select the definition's `Inner` at byte 19 on [line 2](src/boxes.miz#L2).
Independently, plan an edit from byte 115 up to byte 178. It covers the use
on [line 4](src/boxes.miz#L4) and cuts through the theorem's declaration.

```sh
cargo run --offline --locked -p mizar-checker --example local_sequent -- examples/local-sequent --binding-neighbors 19 115 178
```

```text
examples/local-sequent/src/boxes.miz edit [115, 178) (exact original bytes, no proof checked)
byte 19 selects #0 Inner declaration [17, 22) declared at [17, 22)
excluded partial #3 Inner declaration [175, 180)
excluded guard #0 Inner [17, 22)
excluded guard #3 Inner [175, 180)
before same ID -> #0 Inner written use [57, 62) declared at [17, 22)
before same spelling -> #0 Inner written use [57, 62) declared at [17, 22)
after same ID -> none
after same spelling -> #3 Inner written use [229, 234) declared at [175, 180)
after differs (spelling crosses to another binding)
```

Both searches jump back to [line 3](src/boxes.miz#L3). There is no later
site for `#0`. Following the spelling forward would jump to [line 9](src/boxes.miz#L9)
and switch to `#3`. Its declaration on [line 8](src/boxes.miz#L8) remains
the link target even though it cannot be an outside neighbor.

`BYTE` must identify one recorded declaration or written use. `START END`
defines a nonempty half-open range. All three offsets use original UTF-8
character boundaries. Each search takes only the nearest whole site on
each side. Guards never count. The reader refuses ambiguous selections,
overlapping sites of the chosen spelling and inexact projections. It makes
no edits.

## How far can I extend a selection before another `Inner`?

Select the definition's `Inner` at byte 19 and consider the original bytes
`[13, 256)`. The selection reaches into the theorem's last use of `Inner`.

```sh
cargo run --offline --locked -p mizar-checker --example local_sequent -- examples/local-sequent --binding-ranges 19 13 256
```

```text
examples/local-sequent/src/boxes.miz edit [13, 256) (exact original bytes, no proof checked)
byte 19 selects #0 Inner declaration [17, 22) declared at [17, 22)
excluded partial #3 Inner written use [253, 258)
excluded guard #0 Inner [17, 22)
excluded guard #3 Inner [175, 180)
excluded #3 Inner declaration [175, 180)
excluded #3 Inner written use [229, 234)
maximal [13, 175) -> #0 Inner written uses [57, 62), [115, 120)
```

The interval preserves the text around and between both uses of `#0`.
It ends just before the declaration on [line 8](src/boxes.miz#L8). The
gaps on either side of the use on [line 9](src/boxes.miz#L9) contain
no complete use of `#0`, so neither appears in the result.

`--binding-ranges BYTE START END` uses the same unique anchor and original
UTF-8 boundaries as `--binding-neighbors`. Every declaration or written use
of the same spelling with a different ID cuts the range wherever it intersects.
The reader returns each maximal remaining interval containing a complete
written use of the selected ID. Partial sites, guards and overlapping
candidates are reported separately and never count as that use. These
ranges do not establish rename safety.

## Where do consecutive uses of `Inner` change bindings?

Follow the complete written uses in original byte order. The first two
point to [line 2](src/boxes.miz#L2). The switch is between the second
use on [line 4](src/boxes.miz#L4) and the next on [line 9](src/boxes.miz#L9).
The declaration on [line 8](src/boxes.miz#L8) appears separately.

```sh
cargo run --offline --locked -p mizar-checker --example local_sequent -- examples/local-sequent --binding-switches Inner 57 256
```

```text
examples/local-sequent/src/boxes.miz [57, 256) (exact original bytes, no proof checked)
written use [57, 62) -> #0 Inner declared at [17, 22)
written use [115, 120) -> #0 Inner declared at [17, 22)
written use [229, 234) -> #3 Inner declared at [175, 180)
switch #0 [115, 120) -> #3 [229, 234)
  intervening declaration #3 Inner [175, 180)
excluded partial #3 Inner written use [253, 258)
excluded guard #3 Inner [175, 180)
```

`--binding-switches NAME START END` compares adjacent written uses of that
spelling in one nonempty original UTF-8 byte range. Guards never count.
A partial site breaks the sequence. Overlapping same-name sites or missing
declaration or projection data stop the query. The switch identifies a
change in the recorded binding ID without inferring where either scope ends.

## How far back must an excerpt start to include its declarations?

Select original bytes from the second `Inner` use in the definition through
part of the final `Inner` in the theorem. Each complete use points to its
own declaration, even when two declarations share a spelling.

```sh
cargo run --offline --locked -p mizar-checker --example local_sequent -- examples/local-sequent --binding-excerpt 115 256
```

```text
examples/local-sequent/src/boxes.miz [115, 256) (exact original bytes, no proof checked)
written use [115, 120) -> #0 Inner declaration [17, 22) outside
written use [127, 131) -> #2 item declaration [86, 90) outside
written use [135, 140) -> #1 Outer declaration [24, 29) outside
written use [211, 217) -> #4 Middle declaration [182, 188) inside
written use [221, 226) -> #5 Outer declaration [190, 195) inside
written use [229, 234) -> #3 Inner declaration [175, 180) inside
written use [238, 244) -> #4 Middle declaration [182, 188) inside
excluded partial #3 Inner written use [253, 258)
minimal extension [17, 256)
added declaration [17, 22) of required binding #0 Inner
added declaration [24, 29) of required binding #1 Outer
added written use [57, 62) of required binding #0 Inner
added written use [66, 71) of required binding #1 Outer
added declaration [86, 90) of required binding #2 item
added written use [107, 111) of required binding #2 item
```

Starting at byte 17 brings in `#0 Inner` and also covers `#1 Outer` and
`#2 item`. All three are required here. For just the use at `[115, 120)`,
the same start would bring in `#1` and `#2` as other bindings.

`--binding-excerpt START END` keeps the whole nonempty UTF-8 byte range
and extends it only as far as needed to cover each required declaration
in full. A cut declaration counts as outside. Added rows show newly
covered whole sites in source order. Only complete written uses in the
original excerpt determine which IDs are required. Guards and implicit
references are excluded. The reader rejects missing or overlapping site
data and makes no inference about scope.

## Which declarations do two excerpts need together?

Start the first excerpt at `Inner` on [line 3](src/boxes.miz#L3) and end it
just after the declaration of `item`. The second excerpt reaches the theorem.
It uses `item` on [line 4](src/boxes.miz#L4), so the first already supplies
the declaration it needs.

```sh
cargo run --offline --locked -p mizar-checker --example local_sequent -- examples/local-sequent --binding-excerpts 57 90 117 256
```

```text
examples/local-sequent/src/boxes.miz first [57, 90) second [117, 256) (exact original bytes, no proof checked)
first written use [57, 62) -> #0 Inner
first written use [66, 71) -> #1 Outer
excluded partial #0 Inner written use [115, 120)
second written use [127, 131) -> #2 item
second written use [135, 140) -> #1 Outer
second written use [211, 217) -> #4 Middle
second written use [221, 226) -> #5 Outer
second written use [229, 234) -> #3 Inner
second written use [238, 244) -> #4 Middle
excluded partial #3 Inner written use [253, 258)
first only #0 Inner declaration missing from both, add [17, 22)
shared #1 Outer declaration missing from both, add [24, 29)
second only #2 item declaration included in first [86, 90)
second only #3 Inner declaration included in second [175, 180)
second only #4 Middle declaration included in second [182, 188)
second only #5 Outer declaration included in second [190, 195)
6 required declarations, 4 included, 2 to add
```

Copy the two indicated ranges from [line 2](src/boxes.miz#L2) once each.
Both excerpts need `#1 Outer`. The theorem's `#3 Inner` cannot supply
`#0 Inner`, and the two uses of `Middle` need just one declaration.

`--binding-excerpts START1 END1 START2 END2` takes two disjoint, nonempty
original UTF-8 byte ranges in either order. First and second follow the
arguments. Only uses wholly inside one excerpt count. Each required binding
ID gets one row showing which excerpts use it and which already contains
its declaration. If neither contains the whole declaration, add its exact
range. Guards and partial uses contribute nothing. The query infers no
scope, implicit references or semantic dependencies.

## Share one declaration appendix

Use `--binding-appendix` with the same two ranges to copy the missing
declarations from [line 2](src/boxes.miz#L2). Each arrow links a whole
written use to its appendix entry by binding ID.

```sh
cargo run --offline --locked -p mizar-checker --example local_sequent -- examples/local-sequent --binding-appendix 57 90 117 256
```

```text
examples/local-sequent/src/boxes.miz first [57, 90) second [117, 256) (exact original bytes, no proof checked)
first written use [57, 62) -> appendix #0
first written use [66, 71) -> appendix #1
second written use [135, 140) -> appendix #1
appendix #0 [17, 22) Inner
appendix #1 [24, 29) Outer
6 required declarations, 4 included, 2 in appendix
```

Both excerpts point to the same `#1` entry. The appendix prints the original
bytes of each missing identifier once in source order. A declaration fully
contained in either excerpt stays out of the appendix, even when the other
excerpt uses it. This view infers no implicit dependencies or scope and
makes no claim that the excerpts compile.

## How many bytes does a common appendix save?

Start the second excerpt at the first use of `item` on [line 4](src/boxes.miz#L4).
It now includes a whole use of `#0 Inner` as well as `#1 Outer`.

```sh
cargo run --offline --locked -p mizar-checker --example local_sequent -- examples/local-sequent --binding-distribution 57 90 107 256
```

After the written uses, each row gives the original declaration span and
identifier in source order. The numbers after `|` count identifier bytes.
Each excerpt needs one copy per used binding ID it lacks. The common
appendix needs one copy only when neither excerpt contains the declaration.

```text
#0 [17, 22) Inner (shared, common appendix) | first 5, second 5, common 5, duplicate 5, saved 5
#1 [24, 29) Outer (shared, common appendix) | first 5, second 5, common 5, duplicate 5, saved 5
#2 [86, 90) item (second only, included in first) | first 0, second 4, common 0, duplicate 0, saved 4
#3 [175, 180) Inner (second only, included in second) | first 0, second 0, common 0, duplicate 0, saved 0
#4 [182, 188) Middle (second only, included in second) | first 0, second 0, common 0, duplicate 0, saved 0
#5 [190, 195) Outer (second only, included in second) | first 0, second 0, common 0, duplicate 0, saved 0
first missing 2 declarations (10 bytes), second missing 3 (14 bytes)
separate 5 copies (24 bytes), common appendix 2 (10 bytes), 10 duplicate bytes, 14 bytes saved
```

Separate additions repeat 10 bytes across the two excerpts, five each for
`#0` and `#1`. Sharing saves another four because the first excerpt already
contains `#2 item`. Both uses in the second excerpt need the same declaration.
The theorem's `#3 Inner` and `#5 Outer` supply only their own IDs. As above,
only whole written uses count. The comparison infers no implicit dependencies.

## What must I send with the next excerpt?

`--binding-sequential` previews both delivery orders. The reader keeps the
earlier excerpt and its appendix. Each appendix costs the original identifier
bytes for each missing binding ID once. Excerpt bodies are excluded from
the byte totals.

```sh
cargo run --offline --locked -p mizar-checker --example local_sequent -- examples/local-sequent --binding-sequential 60 90 107 256
```

Starting at byte 60 cuts through the first use of `#0 Inner`, so the
first excerpt needs only `#1 Outer` in its own appendix.
After the written uses, the query shows what to send and what to reuse.

```text
first then second
initial #1 [24, 29) Outer
additional #0 [17, 22) Inner
reuse prior appendix #1 [24, 29) Outer
reuse prior body #2 [86, 90) item
initial 5 bytes, additional 5 bytes, total 10 bytes
second then first
initial #0 [17, 22) Inner
initial #1 [24, 29) Outer
initial #2 [86, 90) item
reuse prior appendix #1 [24, 29) Outer
initial 14 bytes, additional 0 bytes, total 14 bytes
```

The second excerpt contains the theorem's `#3 Inner` at `[175, 180)`.
The use at `[115, 120)` belongs to the definition's `#0 Inner`, so the
reader still needs that declaration. Sending the second excerpt first costs
four bytes for `item` because its declaration arrives in the later body.

## Which order fits both delivery budgets?

Give `--binding-budgets` the same two ranges and one or more
`INITIAL/FOLLOWUP` pairs in bytes. Each limit applies to the appendix
for that delivery. Unused bytes do not carry over.

```sh
cargo run --offline --locked -p mizar-checker --example local_sequent -- examples/local-sequent --binding-budgets 60 90 107 256 5/5 14/0 5/0
```

The query prints the delivery details above, then compares both orders
for each pair. A deficit is the number of extra bytes that delivery needs.
Only orders with two zero deficits compete for the lowest total. Ties
show both orders.

```text
appendix budgets 5/5 bytes
first then second feasible, initial deficit 0, follow-up deficit 0
second then first infeasible, initial deficit 9, follow-up deficit 0
minimum total 10 bytes (first then second)
appendix budgets 14/0 bytes
first then second infeasible, initial deficit 0, follow-up deficit 5
second then first feasible, initial deficit 0, follow-up deficit 0
minimum total 14 bytes (second then first)
appendix budgets 5/0 bytes
first then second infeasible, initial deficit 0, follow-up deficit 5
second then first infeasible, initial deficit 9, follow-up deficit 0
no feasible order
```

With `14/0`, sending the first excerpt first would reuse the complete
`#2 item` declaration at `[86, 90)` from [line 4](src/boxes.miz#L4).
It still needs five follow-up bytes for `#0 Inner`. Only the reverse
order sends everything needed up front.

## Where the check stops

The reader takes one locked package with one local module and no dependencies.
[Resolve](../../crates/mizar-resolve/src/imports/interface.rs#L263) runs the
real Frontend and returns the edition-bound `SurfaceResolvedArena` and
`SymbolEnv` together through [ModuleResolver::source](../../crates/mizar-resolve/src/imports/interface.rs#L310).
[check_source_sequent](../../crates/mizar-checker/src/source_sequent.rs#L1633)
checks this bounded definition and theorem. A returned `SourceSequentCheck`
supplies the declaration, citation, binding and term locations. The reader
stops here. It never decides whether the conclusion follows.

On failure the command exits nonzero with the first error. A
`Frontend/Resolve` error stops before the checker call. A
`check_source_sequent` error comes from the checker and may have no source
position. The reader makes no second attempt.
