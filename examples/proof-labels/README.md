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
