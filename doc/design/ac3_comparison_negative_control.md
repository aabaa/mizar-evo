# AC3 · Execution and plain postconditions in Rust comparisons

**No priority finding.** In [#233](https://github.com/aabaa/mizar-evo/issues/233), both normal runs returned the empty set. The false postcondition remained open. Neither run produced a proof, a reusable result of verification or an accepted product export.

## Controls

The [regression](../../crates/mizar-test/tests/module_imports.rs) uses one module, `echo(x) -> set`, input `x = ∅` and body `return x;`. Only the postcondition changes between the first two rows. The test checks the actual result and parameter binders in the equality and the outer negation for `<>`. [EN §§20.1.1 and 20.4.1](../spec/en/20.algorithm_and_verification.md#2041-preconditions-and-postconditions) require static proof for plain `ensures`.

| requires | ensures | Comparison return | Raw ensures VC | Authenticated return VC | Evidence generation | Kernel check | Proof adoption |
|---|---|---|---|---|---|---|---|
| `x = x` | `result = x` | `Ok(Set({}))` | Open | Entry refused | UNREACHED | UNREACHED | UNREACHED |
| `x = x` | `result <> x` | `Ok(Set({}))` | Open | Entry refused | UNREACHED | UNREACHED | UNREACHED |
| `x <> x` | `result = x` | `Err("precondition")` | Open | Entry refused | UNREACHED | UNREACHED | UNREACHED |

The static probes run independently even when the runtime guard rejects entry. The last row has no normal return on which to evaluate the postcondition. The first row controls for execution success only.

## Reproduction and observed output

From the workspace root on the AC3 branch based on `13a4d84d3bfcbd1faf5b3bce97b137a4a5d911a9`, with Rust 1.99.1 and no external solver, run

```sh
CARGO_BUILD_JOBS=4 cargo test -p mizar-test --test module_imports linked_set_comparison_leaves_postconditions_open -- --exact --nocapture
```

```text
requires x = x, ensures result = x => Ok(Set({}))
raw ensures=Open, return profile=algorithms.postcondition.unsupported_core, transfer=unsupported linked verification
requires x = x, ensures result <> x => Ok(Set({}))
raw ensures=Open, return profile=algorithms.postcondition.unsupported_core, transfer=unsupported linked verification
requires x <> x, ensures result = x => Err("precondition")
raw ensures=Open, return profile=algorithms.postcondition.unsupported_core, transfer=unsupported linked verification
test linked_set_comparison_leaves_postconditions_open ... ok
```

## Where the paths separate

- **Comparison.** As in [#226](https://github.com/aabaa/mizar-evo/issues/226#issuecomment-7879547252), [check_linked_set_algorithm](../../crates/mizar-checker/src/source_sequent.rs) selects a body with `complete = false`. [lower_linked_set_algorithm](../../crates/mizar-core/src/elaborator.rs) calls `lower_set_block`, retaining both clauses. [emit_linked_set_comparison](../../crates/mizar-codegen/src/lib.rs) checks CFG diagnostics in `set_entry`, emits runtime guards and returns Rust plus unresolved operation sites (none here). Only `module_imports.rs` consumes this output in-tree, directly or via `emit_set_comparison`. The test writes temporary Rust, invokes `rustc` and checks `evaluate` in a child process. Neither the generated code nor its result enters a verifier or store.
- **VC inspection.** On the same Core, [generate_source_theorem_vcs](../../crates/mizar-vc/src/generator.rs) builds the [generic graph](mizar-vc/en/generator.md#source-theorem-vc-generation) from CFG and seed handoff. Exactly one `AlgorithmPostcondition` points to the retained formula and has status `Open`. Separately, `generate_source_algorithm_postconditions` excludes nonempty `requires` at entry. No authenticated VC is returned. The raw graph is never submitted as evidence.
- **Product transfer.** [cargo-mizar.rs](../../crates/mizar-driver/src/bin/cargo-mizar.rs) uses `stage` → `lower_set_module` on complete modules, with separate proof replay for mathematical prefixes or assertions. The test calls this lowerer and `emit_set_transfers` directly. All three fail at the emitter's nonempty `requires` guard, before its returned-parameter equality check. Only staged Rust reaches `dispatch` for Cargo build via `MIZAR_GENERATED_RS`. There is no comparison fallback.
- **Proof and persistence.** [check_source_algorithm_e2_result](../../crates/mizar-proof/src/status.rs) authenticates the source and binds evidence and Kernel acceptance to the return obligation and dependency slice. `consume_source_algorithm_e2_result` checks policy. Driver [native_algorithm_core_storage_bytes](../../crates/mizar-driver/src/frontend_adapter/core.rs) requires syntax replay and Core equality. [native_algorithm_vc_storage_bytes](../../crates/mizar-driver/src/frontend_adapter/vc.rs) also regenerates and compares the VC set. These are source-level observations. No storage or downstream proof call was made.

## Future integration

If the authenticated profile admits these contracts, require the actual precondition and normal-return substitution in the obligation for each source. Track evidence, Kernel result, policy decision and reuse against that exact obligation. The false clause must remain unaccepted even after the positive control succeeds. Keep runtime rejection separate and never infer a postcondition from a failed entry.
