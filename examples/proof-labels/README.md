# Follow citations in a local proof

Run the [Rust example](../../crates/mizar-resolve/examples/proof_labels.rs)
from the repository root with cached dependencies. The first command lists
the sites in [routes.miz](src/routes.miz). The second selects the citation of
`Join`, its declaration and the `let` condition reached along both paths.

```sh
file=examples/proof-labels/src/routes.miz
cargo run --frozen -p mizar-resolve --example proof_labels -- "$file"
cargo run --frozen -p mizar-resolve --example proof_labels -- "$file" 7:17 6:3 3:26
```

Each position is a one-based line and Unicode character column inside a label.
All positions in a command share one parsed source. Use an import-free
`src/<module>.miz` in the standalone local package (edition 2025).

| Select | What to check |
| --- | --- |
| `7:17` and `6:3` | Both show the same declaration and its sole resolved use. Direct citations lead to `Left`, `Right` and an unresolved `Missing`. |
| `3:26` and `1:9` | Both branches cite `Base`. Only the left branch cites the theorem `Seed`, where local tracing stops. |
| `4:3` and `11:3` | The two declarations of `Left` have separate uses on line 6 and lines 12 and 20 respectively. |
| `16:20` | Follow `Finish` through `Inner`, `Later` and the second `Left`. Its forward citation at `11:19` remains unresolved. |
| `20:24` and `20:31` | The block label resolves. Its inner label is out of scope at the second position. |
| `20:38`, `18:3` and `19:3` | The duplicate declarations are candidates. Neither receives the ambiguous citation as a resolved use. |

Depth counts explicit citation edges from the selected declaration. Each
step expands once, with repeated paths marked. A nested proof has its own
statements. Unsupported forms may stop collection. The view cannot establish
proof acceptance, complete dependencies, premise necessity or safe deletion.

## Compare two-hop citations

Use `--shared` with one position to find local steps cited by at least two
distinct direct targets of the selected step.

```sh
cargo run --frozen -p mizar-resolve --example proof_labels -- examples/proof-labels/src/routes.miz --shared 6:3
```

From `Join`, follow `Left` at 6:18 and `Right` at 6:24. Their citations at
4:18 and 5:19 both resolve to `Base` at 3:26. `Missing` at 6:31 stays
unresolved. The comparison uses resolved local identities in one theorem
and requires a single label per owner. Repeating a citation preserves its
sites without creating another branch. Sharing a step says nothing about
whether either citation is redundant.

## Read prerequisites before the steps that cite them

```sh
cargo run --frozen -p mizar-resolve --example proof_labels -- examples/proof-labels/src/routes.miz --reading-order 6:3
```

Select one local label or a resolved citation to it. From `Join`, read
`Base` (3:26) once, then `Left` (4:3), `Right` (5:3) and `Join` (6:3).
Under `Base`, follow the citations back to 4:18 and 5:19. The next two
steps link back to 6:18 and 6:24 in `Join`. The citation of theorem
`Seed` at 4:24 and unresolved `Missing` at 6:31 remain open.

The query follows explicit citations as far as they resolve to uniquely
owned steps in the same theorem. Among ready steps the earliest declaration
comes first. Every citing site within this graph is retained. External,
unresolved, ambiguous and unknown-owner references stay open. A cycle
withholds the order. This view cannot establish proof completeness.

## Continue from one step to another

```sh
cargo run --frozen -p mizar-resolve --example proof_labels -- examples/proof-labels/src/routes.miz --reading-delta 4:3 6:3
```

Select the step already read, then the next step in the same theorem.
For `Left` → `Join`, skip the shared steps `Base` and `Left`. Read `Right`
before `Join`. To revisit `Base` (3:26), follow its citation at 5:19 in
`Right`. To revisit `Left` (4:3), follow its citation at 6:18 in `Join`.

Both selections follow resolved explicit local citations transitively.
The external theorem `Seed` at 4:24 stays open on both sides. Unresolved
`Missing` at 6:31 stays open on the next side only. These references never
count as read. A cycle on either side withholds the order.

## Find all steps ready to read

```sh
cargo run --frozen -p mizar-resolve --example proof_labels -- examples/proof-labels/src/routes.miz --reading-ready 6:3 3:26 --then 4:3
```

Select the target first. Mark read steps by declaration position, in any
order, or omit them to start with none read. Each `--then` adds to the
read set. Every marked step must be reachable from the target and all its
resolved local prerequisites must also be marked.

With `Base` read, both `Left` and `Right` are ready. `Join` waits on their
citations at 6:18 and 6:24. After reading `Left`, only `Right` is ready
and only 6:24 still blocks `Join`. External `Seed` at 4:24 and unresolved
`Missing` at 6:31 stay open across stages. Cycles and steps that depend
on them remain blocked. Reading every local step cannot establish a proof.

## Undo a read step

```sh
cargo run --frozen -p mizar-resolve --example proof_labels -- examples/proof-labels/src/routes.miz --reading-ready 6:3 3:26 4:3 5:3 6:3 --undo 4:3
```

With all four local steps read, undo `Left` (4:3). Follow the citation
at 6:18 from `Join` back to `Left` to see why `Join` also leaves the read
set. `Base` and `Right` stay read. Only `Left` is ready, and `Join` waits
on 6:18. External `Seed` and unresolved `Missing` stay open.

End the command with one `--undo` and a marked declaration position.
The query checks the read set first, then removes that step and only
its already-read dependents. Each dependent shows one shortest chain of
explicit local citation sites back to the selection. This keeps the largest
subset whose local prerequisites are still read. The file stays unchanged.

## Check a proposed reading sequence

```sh
cargo run --frozen -p mizar-resolve --example proof_labels -- examples/proof-labels/src/routes.miz --reading-check 6:3 3:26 4:3 6:3
```

Select the goal first, then give one or more declaration positions in the
order you plan to read them. The goal here is `Join`. In `Base` → `Left` →
`Join`, the first break is step 3. The citation at 6:24 points to unread
`Right` (5:3). Insert only `Right` before `Join`. Its prerequisite `Base`
is already read. External `Seed` and unresolved `Missing` stay open.

Partial plans are allowed. Each step must be the goal or one of its local
prerequisites and may appear only once in the plan. A cycle prevents the
check. At the first break, the query shows every direct citation to an
unread step and suggests all missing local prerequisites once each, in
dependency order. The query leaves the source and read state unchanged.

## Repair a reading plan

```sh
cargo run --frozen -p mizar-resolve --example proof_labels -- examples/proof-labels/src/routes.miz --reading-repair 6:3 3:26 6:3 4:3 5:3
```

Select the goal, then request reachable declarations in your preferred
order. Here `Base` → `Join` → `Left` → `Right` becomes `Base` → `Left` →
`Right` → `Join`. Request 2 (`Join`) cites `Left` at 6:18 and `Right` at
6:24, so requests 3 and 4 move ahead of it in citation order. Both cite
`Base`, already read at request 1.

The query processes requests from left to right. Before each one, it
recursively moves later prerequisites forward and inserts omitted ones.
Each declaration appears once with all its original request numbers in
brackets. Each move or insertion shows the first request that needed it
and the direct citation. External `Seed` and unresolved `Missing` stay
open. A local citation cycle withholds the plan.

## Find steps you can read together

```sh
cargo run --frozen -p mizar-resolve --example proof_labels -- examples/proof-labels/src/routes.miz --reading-layers 6:3 3:26 6:3 4:3 5:3
```

The query repairs the same requests as above, then groups the steps by
their earliest local reading layer. Steps with no local prerequisites
start in layer 1. Each other step follows its latest prerequisite by one
layer. Within a layer, the display keeps the repaired order.

1. Read `Base`.
2. Read `Left` and `Right` together. Both cite `Base` and neither cites the other.
3. Read `Join` once both branches are available.

One longest chain is `Base` → `Left` → `Join`. The first citation breaks
the tie with `Right`. A partial plan that omits the target has no chain
to it. External `Seed` and unresolved `Missing` stay open and separate
from the layers. The layers predict neither elapsed time nor proof success.

## Which steps occur on every longest chain?

```sh
cargo run --frozen -p mizar-resolve --example proof_labels -- examples/proof-labels/src/routes.miz --reading-critical-path 6:3 3:26 6:3 4:3 5:3
```

The repaired plan has two longest local chains of three steps each,
`Base` → `Left` → `Join` and `Base` → `Right` → `Join`.
`Base` and `Join` occur on **all** longest chains. `Left` and `Right` each
occur on **some**. The **none** group is empty. Both branches still have
to be read for `Join`. External `Seed` and unresolved `Missing` stay open.

The query counts distinct step sequences across the repaired plan, even
for a partial request. Repeated citations of the same step give one edge.
Each pass records the longest length and its count ending or starting at
each step. If the two lengths minus the shared step reach the overall
maximum, multiplying the counts gives the number of longest chains through
that step. Otherwise the step lies on none. Counts use checked `u128`
arithmetic. The query neither lists the chains nor estimates elapsed time.

## Which longest chains avoid a set of steps?

```sh
cargo run --frozen -p mizar-resolve --example proof_labels -- examples/proof-labels/src/routes.miz --reading-avoidance 6:3 3:26 6:3 4:3 5:3 --avoid 4:3 --avoid 5:3 --avoid 4:3 5:3 --avoid 3:26 --avoid 6:3
```

Each `--avoid` starts an independent set of one or more declaration
positions in the repaired plan. Repeated positions count once.
Avoiding `Left` leaves one chain, `Base` → `Right` → `Join`. Avoiding
`Right` leaves one, `Base` → `Left` → `Join`. Avoiding both leaves zero.
Avoiding either `Base` or `Join` also leaves zero. These two steps are
mandatory on every longest chain, as shown under **on all**.

The query keeps the original length of three steps even when only shorter
chains remain. It sums surviving prefixes along consecutive depths of the
original longest chains, keeping one predecessor per step. A representative
starts from the first surviving endpoint in repaired order and traces back
through the first surviving citation at each tie. Avoidance leaves the
reading plan and its open references unchanged.

## Can two steps occur on the same longest chain?

```sh
cargo run --frozen -p mizar-resolve --example proof_labels -- examples/proof-labels/src/routes.miz --reading-partition 6:3 3:26 6:3 4:3 5:3 --pair 4:3 5:3 --pair 3:26 4:3
```

Each `--pair` selects two distinct declaration positions in the repaired
plan. The order sets the meaning of **first** and **second**. Each row
accounts for the same two original longest chains of three steps.

| First | Second | Both | First only | Second only | Neither |
| --- | --- | ---: | ---: | ---: | ---: |
| Left | Right | 0 | 1 | 1 | 0 |
| Base | Left | 1 | 1 | 0 | 0 |

Every longest chain visits one step at each original depth. Requiring a
step rules out all alternatives at its depth. So `Left` and `Right` cannot
coexist, while `Base` and `Left` occur together on `Base` → `Left` → `Join`.
Each nonempty group shows one representative using the avoidance tie rules.
The query never promotes a shorter chain or enumerates all chains. An
intermediate count can exceed `u128` even if the final counts would fit.
In that case the query stops with an error and gives no estimates.

## How many longest chains use a direct dependency?

```sh
cargo run --frozen -p mizar-resolve --example proof_labels -- examples/proof-labels/src/routes.miz --reading-edge 6:3 3:26 6:3 4:3 5:3 --pair 3:26 4:3 --pair 4:3 6:3 --pair 3:26 6:3
```

Each `--pair` selects two distinct declarations in the repaired plan,
prerequisite first. A direct edge exists when the second step cites the
first. Repeated citation sites are listed separately and give one edge.

| Step pair | Citation sites | Using edge | Avoiding edge | One avoiding chain |
| --- | --- | ---: | ---: | --- |
| Base → Left | 4:18 | 1 | 1 | Base → Right → Join |
| Left → Join | 6:18 | 1 | 1 | Base → Right → Join |
| Base → Join | none | 0 | 2 | Base → Left → Join |

Both longest chains contain `Base` and `Join`, but `Join` never cites `Base`
directly. For each pair the query skips just that edge and counts chains
of the original length (three steps). Subtracting this count from the
original total gives the number using the edge. If none avoid it, there
is no representative. The same intermediate `u128` overflow limit applies
even when the final counts would fit.
