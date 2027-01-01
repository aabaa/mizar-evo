# Follow a spec reference to its cases

From the repository root, try this isolated [manifest](coverage/spec_trace.toml).
The IDs and status claims belong only to this example.

```sh
manifest=examples/spec-trace/Cargo.toml
cargo run --manifest-path "$manifest" -- examples/spec-trace --spec demo.identifier
```

Open [§2.6](../../doc/spec/en/02.lexical_structure.md#26-identifiers),
the [source](lexical/pass_identifier_001.src) and its
[expectation](lexical/pass_identifier_001.expect.toml). The manifest claims
`covered` for `pass_and_fail`. The plan finds one pass expectation in the
stress profile, so it reports `computed=partial missing=["fail"]`.
The status drift warning is intentional. Optional test directories are absent.

Copy the printed expectation path to follow the links back.

```sh
cargo run --manifest-path "$manifest" -- examples/spec-trace --expect examples/spec-trace/lexical/pass_identifier_001.expect.toml
cargo test --manifest-path "$manifest" --test navigation
```

Both references appear. Only `demo.identifier` lists this exact sidecar
(`reciprocal`). The sidecar also mentions `demo.encoding` (`unlisted`),
which still lacks pass evidence. Counts apply to each whole requirement.

For your own data, run from the workspace root and supply the tests directory
containing `coverage/spec_trace.toml`. Use an exact requirement ID or a
workspace-relative expectation path. The [example](src/main.rs) calls
`mizar_test::build_test_plan` on that directory with all profiles and metadata
validation. It reads the returned `TraceManifest`, cases and coverage report.
Diagnostics go to stderr. Plan errors or unknown selections stop the lookup.
No cases run. Evidence counts (including `manual_review`) describe metadata
only and establish neither execution nor human approval.
