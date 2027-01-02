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

## Trace each open citation back to a goal

```sh
cargo run --frozen -p mizar-resolve --example proof_labels -- examples/proof-labels/src/routes.miz --open-routes 6:3
```

Select a local step or a resolved citation to it. For each open site,
the query shows its direct owner and every other step in the goal's
local graph that can reach that owner. Follow one shortest chain from
the goal along resolved local citations to the owner, then read the
open citation itself. Repeated citations have separate sites.

`Left` directly cites the external theorem `Seed` at 4:24. `Join` reaches
that site through its citation of `Left` at 6:18. Neither `Right` nor
`Base` reaches it. `Join` also cites unresolved `Missing` directly at
6:31, with no local hops. An open site does not imply proof failure.

## Find the largest subset closed under local citations

```sh
cargo run --frozen -p mizar-resolve --example proof_labels -- examples/proof-labels/src/routes.miz --closed-subset 6:3
```

Select one or more local goals in the same theorem by declaration or
resolved citation. The query follows all their local prerequisites before
excluding any step. From `Join`, keep `Base` and `Right`, which cites
`Base` at 5:19. Exclude `Left` because it cites external `Seed` at 4:24.
That blocks `Join` via 6:18. `Join` also cites unresolved `Missing` at 6:31.

Each open site excludes its owner and every step that depends on it.
No closed local subset can include any of those steps. All remaining
steps have every collected prerequisite inside the subset, so it is the
largest possible within the goals' closure. A cycle with no path to an
open site stays together. This determines neither order nor provability.

## Compare the effect of one available citation

```sh
cargo run --frozen -p mizar-resolve --example proof_labels -- examples/proof-labels/src/routes.miz --site-recovery 6:3
```

Select the same local goals as for `--closed-subset`. After the actual
subset, each case assumes one external or unresolved citation is available.
All other open sites still count, even repeated citations of the same name.
The query recomputes the largest subset and marks newly readable steps
with `recover`. It leaves resolution unchanged.

For `Join`, start with `Base` and `Right`. Allowing only `Seed` at 4:24
adds `Left`, but `Missing` at 6:31 still blocks `Join`. Allowing only
`Missing` adds nothing. `Seed` still blocks `Left`, which in turn blocks
`Join` through the citation at 6:18.

## Find the minimum set of open citations for several goals

```sh
cargo run --frozen -p mizar-resolve --example proof_labels -- examples/proof-labels/src/routes.miz --minimum-sites 4:3 6:3 5:3
```

Select local goals as for `--closed-subset`. Both `Left` and `Join` need
the same external citation of `Seed` at 4:24 because `Join` cites `Left`
at 6:18. Only `Join` needs unresolved `Missing` at 6:31. `Right` needs
neither site.

Keep the local citation graph fixed and allow each external or unresolved
occurrence independently. Two citations with the same spelling still count
separately. Withhold any listed site and its owner and all callers remain
blocked, including the goals shown beside it. Allow them all and every
reachable citation is local or allowed. This gives the unique minimum for
closure. The query refuses other open sites, including ambiguous references.
It leaves resolution unchanged and determines neither order nor provability.

## Maximize readable goals with a limited number of open citations

```sh
cargo run --frozen -p mizar-resolve --example proof_labels -- examples/proof-labels/src/routes.miz --site-budget 4:3 5:3 6:3
```

For each limit of zero, one or two sites, the query lists every allowance
set within the limit that makes the most distinct selected goals readable.
It uses the same hypothetical allowances and refusals as `--minimum-sites`.
Resolution stays unchanged. Each blocked goal lists its missing sites.
The overall shortfall counts shared sites once.

| Limit | Allow | Readable goals | Extra sites for all goals |
| --- | --- | --- | --- |
| 0 | None | Right | 2 |
| 1 | Seed at 4:24 | Left, Right | 1 |
| 2 | Seed at 4:24 and Missing at 6:31 | Left, Right, Join | 0 |

Allowing only `Missing` leaves `Join` blocked through `Left`. Allowing
`Seed` once covers that citation for both goals. The prerequisite `Base`
doesn't count toward the score because it wasn't selected.

## Keep selected goals mandatory

```sh
cargo run --frozen -p mizar-resolve --example proof_labels -- examples/proof-labels/src/routes.miz --site-budget 4:3 5:3 6:3 --require 6:3 --require 4:3 --require 5:3 --require 4:3 6:3
```

Each `--require` starts a separate comparison. Give one or more positions
for goals already selected. Every goal in that group must be readable.
Among qualifying sets, the query maximizes the total number of readable
selected goals, including the mandatory ones, and lists all ties.

| Mandatory goals | Required sites | Limit 0 | Limit 1 | Limit 2 |
| --- | --- | --- | --- | --- |
| Join | Seed at 4:24 and Missing at 6:31 | Short 2 | Short 1 | 3 readable |
| Left | Seed at 4:24 | Short 1 | 2 readable | 3 readable |
| Right | None | 1 readable | 2 readable | 3 readable |
| Left and Join | Seed at 4:24 and Missing at 6:31 | Short 2 | Short 1 | 3 readable |

An infeasible limit shows how many more sites the group needs. The union
counts the shared occurrence of `Seed` once. Allowances are hypothetical.
`Seed` still resolves to the theorem and `Missing` stays unresolved.

## Plan around unavailable citations

```sh
cargo run --frozen -p mizar-resolve --example proof_labels -- examples/proof-labels/src/routes.miz --site-budget 4:3 5:3 6:3 --forbid 4:24 --forbid 6:31 --forbid 4:24 6:31
```

Used alone, each `--forbid` starts a separate comparison. Give one or more positions
in reachable external or unresolved citations. The exclusion applies only
to those occurrences.

| Forbidden sites | Permanently blocked under this exclusion | Readable at 0 | Readable at 1 | Readable at 2 |
| --- | --- | --- | --- | --- |
| Seed at 4:24 | Left, Join | Right | Right | Right |
| Missing at 6:31 | Join | Right | Left, Right | Left, Right |
| Seed at 4:24 and Missing at 6:31 | Left, Join | Right | Right | Right |

No budget can recover a goal that depends on a forbidden site while the
exclusion holds. The query scores the remaining goals and lists every
optimal allowance set. With `Seed` forbidden, allowing `Missing` ties with
allowing nothing because `Join` still needs `Left`. With `Missing` forbidden,
only the budget blocks `Left` at zero. One allowance for `Seed` recovers it.
The actual resolutions stay unchanged.

## Require goals while forbidding citations

```sh
cargo run --frozen -p mizar-resolve --example proof_labels -- examples/proof-labels/src/routes.miz --site-budget 4:3 5:3 6:3 --require 6:3 --forbid 4:24 --require 4:3 --forbid 6:31 --require 5:3 6:3 --forbid 4:24 6:31 --require 5:3 --forbid 4:24
```

Put `--forbid` immediately after a `--require` group to apply both constraints
in one comparison. Repeat the pair to compare other plans.

| Required | Forbidden | Result |
| --- | --- | --- |
| Join | Seed at 4:24 | Impossible at any budget |
| Left | Missing at 6:31 | Short one at zero. Seed alone makes Left and Right readable at limits one and two. |
| Right and Join | Seed at 4:24 and Missing at 6:31 | Join and the ban on Seed already conflict. |
| Right | Seed at 4:24 | Right needs nothing. Allowing Missing ties with allowing nothing at limits one and two. |

One mandatory goal and one forbidden occurrence suffice to show a conflict.
The query reports the first such pair in source order. `Join` cites `Left`
at 6:18, so it needs the citation of `Seed` in `Left` at 4:24. Dropping either
constraint from that pair removes the conflict. The citation still resolves
to the theorem at 1:9 and `Missing` stays unresolved.
