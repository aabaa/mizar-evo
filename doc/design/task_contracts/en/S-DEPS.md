# Task S-DEPS: Cargo dependency and compatibility commands

Canonical language: English. [Japanese pointer](../ja/S-DEPS.md).
Full after #124 for cross-module Checker input and visibility refusals.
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
ordered binder domains and checked local and imported mathematical definitions. Header tokens alone cannot establish compatibility.
No source diff, alias matching, second resolver, proof acceptance, new axioms, execution authority,
trace changes or editing. Defer registry acquisition, unsupported surfaces including computational exports
without evidence, complete proof footprints, publication and --rdeps. Keep [chapter 23](../../spec_coverage_audit.md#coverage-matrix) partial.

For groups 4–6 [Checker](../../mizar-checker/en/source_sequent.md#local-definitions) replays predicates, functors,
attributes and modes in each producer's locked scope. Retain private dependencies and original module and
package identity through forwarding. Ordinary imports add no public rows. Defer mixed contexts, overloads,
refinements, registrations and structures. Local version tags do not establish publication.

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
4. Compare Git and working versions for each kind, including [Base relations](../../../../tests/fixtures/x-rel/foundation/src/relations.miz) definitions.
   For next53, require the declared prefix or infix pattern before comparing origins and ordered arguments.
   Keep public notation changes visible and reject both mismatches in group 6.
   Ignore proofs, comments, layout, binder renames, unrelated earlier definitions, unused imports and private aliases.
   Equivalent private, qualified, forwarded and parameterized domains, alias changes and duplicate routes to one
   origin compare equal. Report compatible additions and smallest version. Repeat JSON.
5. Changing statements, the subset formula, domains (even unused or aliased), defining labels, guards, bodies
   or used helpers requires paired MAJOR changes. Propagate imports through dependent definitions and exports.
   Distinguish equal bodies at different origins. Visibility loss removes an identity. Test maximum bump,
   advisory and --check, short bumps and an edition increase alone (MAJOR, W0305).
6. Refuse unavailable baselines, incomplete interfaces, invalid or ill-typed erased actuals, hidden qualifiers,
   private or unforwarded names, ambiguity, wrong domains, circular definitions and unsupported or mixed contexts
   on either side. Require one commit across plain and v-prefixed tags and a matching locked version for bare
   versions. Cover annotated tags, conflicts, mismatches and explicit refs. Preserve source, lock and checkout. Do not build clients.

Require independent intent, specialist and integrated review. Run format, affected and workspace Clippy,
both lint policies, Build, Resolve, Checker, Driver, import and alias tests, CLI smoke and full regression
under [local rules](../../ci_receipt_model.md#local-development).
