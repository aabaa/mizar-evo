# Task S-DEPS: Cargo dependency and compatibility commands

Canonical language: English. [Japanese pointer](../ja/S-DEPS.md).
Full tier. Owner [mizar-driver](../../mizar-driver/en/00.crate_plan.md#task-index).
Ready after [S-CLI](S-CLI.md) and [S-IMPORT](S-IMPORT.md). Consumers are Cargo users.
Apply [S-DEPS](../../todo.md#ready-order), [Q5-7](../../spec_phase4_19a_decisions.md),
[§12.2–6](../../../spec/en/12.modules_and_namespaces.md),
[§22.6.6](../../../spec/en/22.error_handling_and_diagnostics.md#2266-api-compatibility-semver-check)
and [§§23.1–2, 23.10–11](../../../spec/en/23.package_management_and_build_system.md#23111-resolved-graph-and-policy).

## Boundary

Close the service and process test gaps behind registered commands in
[Cargo staging](../../mizar-driver/en/cli.md#cargo-staging-prototype).
Use [Build](../../mizar-build/en/planner.md#cargo-package-identity) for locked package
identity and dependency rules and [Resolve](../../mizar-resolve/en/imports.md#published-import-view)
for actual source edges, declarations and interfaces. Apply enabled rules before
native build success. Keep analysis read-only, deterministic and separate from proof.
Pair by owner, module, public kind and name, never ordinal or signature.
Preserve dependency versions and sources through forwarding. Reject collisions.
Compare expanded alias slots, [Checker](../../mizar-checker/en/source_sequent.md)
closed local theorem formulas with binder domains and the checked subset contract.
Require complete inventories. Header tokens alone cannot establish compatibility.
Refuse incomplete comparisons. No source diff, alias matching, second resolver,
proof acceptance, new axioms, execution authority, trace changes or editing.
Defer registry acquisition, unsupported public surfaces including computational
exports without evidence, complete proof footprints, publication and --rdeps.
Keep [chapter 23](../../spec_coverage_audit.md#coverage-matrix) partial.

## Matrix and exit

Extend Driver CLI process tests using the locked shapes in
[module imports](../../../../crates/mizar-test/tests/module_imports.rs) and
[tool registration](../../../../crates/mizar-driver/tests/cli.rs). Cap at six groups.
Preserve unavailable-owner controls without a lock and invalid argument handling.

1. Select all or one owned file. Aliases, branches, forwarding, diamonds and
   external edges preserve canonical closure, reverse counts, distinct visible
   declarations, bytes and origins. Report unavailable metrics. Repeat JSON.
2. Compose deny, allow union and limits. Test component boundaries, equality,
   disabled and absent policies, shortest ordered witnesses and build refusal.
3. Reject malformed or disabled-invalid policies, foreign selections, missing
   imports, illegal exports and cycles. No successful incomplete graph.
4. Compare Git baseline and working package. Ignore proof, comment, layout
   and local alias churn. Insert an earlier declaration. Report compatible
   additions and smallest version. Detect changes behind an unchanged alias.
5. Distinguish statement change from removal and addition. Reject accidental
   pairing across different origins. Test maximum bump, advisory and --check.
   An edition increase alone requires MAJOR and W0305. Gate a short bump.
6. Fail closed on unavailable baselines and incomplete API inputs. Keep source,
   lock and checkout unchanged. Do not build clients for analysis.

Require independent intent, specialist and integrated review. Run format,
affected and workspace Clippy, both lint policies, Build, Driver, import,
CLI smoke and full regression under [local rules](../../ci_receipt_model.md#local-development).
