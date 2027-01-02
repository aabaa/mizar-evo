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

## Insert an additional reading goal

```sh
cargo run --frozen -p mizar-resolve --example proof_labels -- examples/proof-labels/src/routes.miz --reading-insert 6:3 3:26 4:3
```

Select the new goal first, then list the existing declarations in order.
Here `Base` → `Left` already satisfies local prerequisites. To add `Join`,
insert only `Right` (cited at 6:24) and then `Join`. Both the earliest and
latest positions for `Join` are 4. External `Seed` and unresolved `Missing`
stay open.

Positions count from 1 in the extended plan. The example shows the earliest
placement, adding missing prerequisites in repair order just after the last
existing prerequisite, or at the start if there is none. The goal can wait
until the end. A goal already present keeps its position.

All steps must belong to the same theorem. The query checks local citation
order and uniqueness before and after insertion. It preserves the order of
existing steps and refuses a broken plan. Use `--reading-repair` to reorder
requests. A local citation cycle withholds the plan.

## Check a reading deadline

```sh
cargo run --frozen -p mizar-resolve --example proof_labels -- examples/proof-labels/src/routes.miz --reading-deadline 3,4 6:3 3:26 4:3
```

Give one or more comma-separated deadlines before the goal and existing
steps. Each deadline is the last acceptable position of the goal, counting
from 1 in the extended plan. The query keeps the existing relative order
and checks all deadlines against the same insertion.

Here the earliest single insertion of `Right` → `Join` starts at step 3,
after `Base` → `Left`. Step 3 is one step too early for `Join`. It cites
`Left` at 6:18 and `Right` at 6:24, and both cite `Base`. Even placing
`Right` before `Left` leaves `Join` fourth. Step 4 is feasible without
moving either existing step.

If the required local steps fit but the existing order puts other steps
ahead of the goal, the report flags when meeting the deadline would require
reordering. It leaves the plan in order and makes no estimate of reading time.

## Preread the fewest steps to meet a deadline

```sh
cargo run --frozen -p mizar-resolve --example proof_labels -- examples/proof-labels/src/routes.miz --reading-preread 3,4 6:3 3:26 4:3
```

With `Base` → `Left` done, deadline 3 leaves one slot for `Join`. Read
`Right` (5:3) separately after `Left`, outside that slot. Its prerequisite
`Base` is already in the fixed prefix. For deadline 4, read `Right` and
`Join` in slots 3 and 4 with no separate reading.

The query shows the ordinary insertion first. For each deadline it keeps
the steps before the insertion fixed and takes just enough of the newly
inserted prerequisites from the front to cover the excess. Each saves one
slot, and every local dependency is in the fixed prefix or earlier in the
separate reading. The goal always counts. If it still cannot fit, the
query reports the earliest possible step. A goal already present keeps
its position. Deadlines count steps and give no elapsed-time guarantee.

## Check a deadline with preread restrictions

```sh
cargo run --frozen -p mizar-resolve --example proof_labels -- examples/proof-labels/src/routes.miz --reading-preread 3,4 6:3 3:26 4:3 --prohibit 5:3
```

With `Base` → `Left` done, prohibiting `Right` (5:3) leaves no prerequisites
to preread. `Right` still occupies step 3, so `Join` first fits at step 4.
Deadline 3 fails and deadline 4 succeeds.

With `--prohibit`, every step between the goal and the flag stays fixed.
After the flag, list one or more declaration positions in the same theorem.
The query prereads the largest possible set of missing local prerequisites
outside the counted slots. Each needs all its prerequisites in the fixed
prefix or among earlier prereads. The goal always counts.

For example, starting with an empty prefix, prohibiting `Base` also blocks
prereading `Left` and `Right`. Prohibiting `Left` alone still allows both
`Base` and `Right` to be preread.
