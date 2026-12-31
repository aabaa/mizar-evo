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
