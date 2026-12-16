# Task S-DEPS: Cargo dependency and compatibility commands

Canonical language: English. [Japanese pointer](../ja/S-DEPS.md).
Full after #117 for a new Checker output and semantic class.
Owner [mizar-driver](../../mizar-driver/en/00.crate_plan.md#task-index). Ready after [S-CLI](S-CLI.md) and [S-IMPORT](S-IMPORT.md). Consumers are Cargo users.
Apply EN §§6–7, 9–11, [S-DEPS](../../todo.md#ready-order), [Q5-7](../../spec_phase4_19a_decisions.md),
[§12.2–6](../../../spec/en/12.modules_and_namespaces.md),
[§18.12](../../../spec/en/18.templates.md#1812-transparent-type-alias-interfaces),
[§22.6.6](../../../spec/en/22.error_handling_and_diagnostics.md#2266-api-compatibility-semver-check)
and [§§23.1–2, 23.10–11](../../../spec/en/23.package_management_and_build_system.md#23111-resolved-graph-and-policy).

## Boundary

Close service and process test gaps in [Cargo staging](../../mizar-driver/en/cli.md#cargo-staging-prototype).
Use [Build](../../mizar-build/en/planner.md#cargo-package-identity) for locked package identity
and dependency rules and [Resolve](../../mizar-resolve/en/imports.md#published-import-view)
for actual source edges, declarations and interfaces. Apply enabled rules before native build success.
Keep analysis read-only, deterministic and separate from proof. Reject collisions and incomplete inputs.
Pair by owner, module, public kind and name, never ordinal or signature. Preserve dependency versions
and sources through forwarding. Compare expanded alias slots, closed builtin theorem statements with
ordered binder domains and checked local mathematical definitions. Header tokens alone cannot establish compatibility.
No source diff, alias matching, second resolver, proof acceptance, new axioms, execution authority,
trace changes or editing. Defer registry acquisition, unsupported surfaces including computational exports
without evidence, complete proof footprints, publication and --rdeps. Keep [chapter 23](../../spec_coverage_audit.md#coverage-matrix) partial.

Extend groups 4–6, CLI comparison, [Checker](../../mizar-checker/en/source_sequent.md#local-definitions)
projection, Resolve inventory and owner text. Close the subset-only comparison gap for local
definition blocks with predicates, functors, attributes and modes. Check ordered domains,
labels, patterns, guards, assumptions, branches, properties and earlier applications including
private dependencies. Separate proof obligations from the interface. Defer mixed definition
contexts, imports within producers, overloads, refinements, registration and structure semantics. Retain local version tags without treating them as publication.

## Matrix and exit

Extend [Driver CLI tests](../../../../crates/mizar-driver/tests/cli.rs) using
[module imports](../../../../crates/mizar-test/tests/module_imports.rs),
[aliases](../../../../tests/fixtures/m-alias/types.miz), [subset](../../../../tests/fixtures/x-base2026/foundation/src/subset.miz)
and [local definitions](../../../../crates/mizar-test/tests/foundation_pin/m_seq.rs). Cap at six groups. Preserve unavailable-owner controls without a lock and invalid argument handling.

1. Select all or one owned file. Aliases, branches, forwarding, diamonds and external edges preserve
   canonical closure, reverse counts, distinct visible declarations, bytes and origins. Report unavailable metrics. Repeat JSON.
2. Compose deny, allow union and limits. Test component boundaries, equality, disabled and absent policies,
   shortest ordered witnesses and build refusal.
3. Reject malformed or disabled-invalid policies, foreign selections, missing imports, illegal exports and cycles.
4. Compare Git baseline and working package. Include each definition kind and forwarding. Ignore proof, comment, layout, local alias churn and unused
   private aliases. Equivalent private, qualified, forwarded and parameterized domains compare equal.
   Rename binders and insert an unrelated earlier definition. Report compatible additions and smallest version. Repeat JSON.
5. Distinguish statement change from removal and addition. Reject accidental pairing across origins.
   Detect changes behind unchanged aliases, including unused binder domains. Loss of public visibility
   removes the identity. Test maximum bump, advisory and --check. Edition increase alone requires MAJOR
   and W0305. Gate a short bump. Change the checked subset formula, domains, defining label,
   guards, body and a used helper. Require paired MAJOR changes and distinguish visibility loss.
6. Refuse unavailable baselines, incomplete interfaces, unsupported contexts, invalid or ill-typed erased
   actuals, hidden qualifiers and ambiguous bindings on either side. For bare versions require one commit
   across plain and v-prefixed tags and the matching locked version. Exercise annotated tags, conflicts,
   mismatches and explicit Git refs. Reject ill-typed, circular and unsupported definitions.    Preserve source, lock and checkout. Do not build clients.

Require independent intent, specialist and integrated review. Run format, affected and workspace Clippy,
both lint policies, Build, Resolve, Checker, Driver, import and alias tests, CLI smoke and full regression
under [local rules](../../ci_receipt_model.md#local-development).
