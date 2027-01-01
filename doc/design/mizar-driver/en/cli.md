# mizar-driver CLI Surface

> Canonical language: English. Japanese companion: [../ja/cli.md](../ja/cli.md).

Status: specified by task D-012. Source implementation completed by task D-013.

## Purpose

The `cli` module is the batch command-line entry point over `mizar-driver`.
It turns command-line options and package/workspace files into protocol-agnostic
driver requests, subscribes to the driver event stream for progress, renders
diagnostics through `mizar-diagnostics`, and maps terminal driver outcomes to
stable process exit codes.

The CLI is a user interface. It does not own manifest syntax, dependency
resolution, phase semantics, type checking, proof acceptance, cache
compatibility, artifact serialization, artifact publication tokens, or LSP
protocol conversion.

## Public Enum Compatibility

All public enums in this module are downstream-facing CLI boundary types and are
marked `#[non_exhaustive]`. D-017 records no exhaustive exceptions for:

- `CliCommand`;
- `CliBuildProfile`;
- `CliMessageFormat`;
- `CliExitCode`.

Downstream crates must use wildcard arms when matching these enums. Future
commands, profiles, message formats, or exit codes may be added without moving
manifest semantics, diagnostics identity, artifact output authority, or LSP
protocol conversion into the CLI.

When implementing citation edits, preserve computed steps with validated executable/dependency, input/result and trust/replay provenance. Never replace them with algorithm-name citations or fabricate kernel witnesses/used_axioms (§23.5.2).

## Source documentation

Run `mizar doc [--workspace PATH] [--locked] [--offline]` at a Cargo root with a Mizar 2026 package. Every other Mizar package must be a local 2026 package under that root, reachable through the locked Cargo dependency graph. Capture their files in the same snapshot and check imported source hashes before rendering the root package. Both lock and offline constraints always apply. With both binaries installed together, `cargo mizar doc --locked --offline` selects the current root.
Driver captures a disk snapshot and dispatches the [source index](../../mizar-doc/en/render.md#source-declaration-index) through a request-local registry. After staging it rechecks Cargo membership, the exact original bytes of every source, [destination](../../mizar-build/en/planner.md#cargo-package-identity) and every resolved interface. A successful directory rename installs `index.html` and prints its path. Move existing output aside before regenerating. Invalid options exit 2 and generation errors exit 1. The build-only batch API has no Doc owner.

## Cargo staging prototype

Run `cargo mizar check` (`verify`), `diagnostics` or `build` at a Cargo
workspace root. Select all Mizar members in Build key order (also `--workspace`)
or one by exact `--package NAME`. Accept `--locked` and `--offline` once each.
Always use both. Only Cargo supplies package and lock authority. Require edition 2026 and
apply existing dev minima. A single source must be a top-level module.
Capture candidate files together. Select external modules by actual imports
and check each consumed source hash against the snapshot. Retain every
graph for freshness checks. Reject cycles. Require one closure for programs
and theorem clients. Independent definition roots are checked separately.
Diagnostics runs the same checks. Report the first failure with available
package, source and owner reason on stderr or as a command status on stdout
with `--message-format json`. This assigns no diagnostic code or span.
When a dependency and another module in the checked closure share a module path,
human reference and definition errors for that dependency identify both the
dependency and the selected member by name and version, except in Watch.
If both names and versions match and the dependency is inside the workspace,
include its workspace-relative package directory.
Usage or recursive entry exits 2, failures exit 1 and current success exits 0.
On a missing local lock, human errors identify the current member and enclosing
root only when the locked Cargo graph confirms membership. If `--package`
matches only non-members, list their names and versions in Build key order.
Neither hint changes selection or appears in Watch or JSON.

`cargo mizar --help` lists the commands. Each analysis or refinement tool
accepts `--help` alone and the options in [§§23.9–12](../../../spec/en/23.package_management_and_build_system.md#239-citation-refinement)
except deferred `--rdeps`. Reject repeated options, conflicting selectors
or edit modes, and invalid values. Timeout and trial counts must be positive
integers. Refinement commands still exit 3 before workspace access. The three analysis
commands retain that refusal without a lock. Otherwise run at a locked package
root. Reject incomplete required inputs with exit 1. Report on stdout, with
one schema-versioned record for `--json`. No client compilation or proof search.

In human mode, successful dependency reports identify the requested file or
explicit/default `--all` on stderr and distinguish display only, inactive policy
and a check with no violations. Completed version comparisons identify the
requested baseline, resolved commit and advisory or `--check` mode on stderr.

`deps` and `deps-check` use the selected sources and their resolved closure.
List canonical import and re-export edges, shortest witnesses in path order,
and distinct reaching modules within that closure. Bind the graph identifier
to the snapshot, sources and edges. Count visible rows and canonical summary
JSON bytes once per origin. Include the implicit `core` edge, its authenticated
TG record bytes and predicate once, preserving explicit aliases. Null means
unavailable, including proof-use data.
Only `deps-check` gates violations. After listing all violations and their
shortest witnesses, stderr lists other final edges to each locked target
within the violating source's closure. Incomplete analysis leaves the
policy result unavailable.
Native builds also check active rules for each selected member and retain
the inputs through staging.

`semver-check` reads ordinary locked Cargo, Rust and Mizar blobs at a local
Git ref or version tag. For a bare SemVer, peel the exact tag and its
v-prefixed form when present. Require one distinct commit and a matching
locked package version. Use a full ref to select a particular tag or branch.
Require an explicit baseline until publication history can establish a release
or permit a merge base. Pair owned public names across versions,
retaining the defining package, version and checkout-relative path or Cargo
source of forwarded dependencies. Compare expanded type slots, checked local
builtin theorem formulas and [local and imported definition interfaces](../../mizar-checker/en/source_sequent.md#local-definitions).
Normalize bound variables by position. In each definition fingerprint, replace
applications with the original module and package, checked fingerprint and
ordered arguments before sorting enumeration elements. Ordinary imports add no API rows. Retain private dependencies but pair only
public rows. Refuse unsupported declarations or missing evidence.
For an explicit re-export reaching the virtual `core`, pair the module and
its `in` predicate once per exporting module. Resolve supplies the TG digest
in the prelude summary's source hash. Authenticate the declaration against
that digest and fingerprint its edition, digest, module and selector.
Aliases only provide access paths. Real modules named `core` retain their locked origins.
Report structural changes, edition increases and short bumps under §22.6.6.
When distinct comparison keys share a label, the human report names the
declaring module. If an input lacks checked evidence, report compatibility
as unknown and identify the baseline or current input. Keep schema 1 unchanged.
Only `--check` gates an insufficient increment. Exercise both output modes,
edited versions, unresolved graphs and policy failures in CLI process tests.

`cargo mizar watch` runs check initially and on changes. Poll the locked
workspace inventory and the selected packages and their dependencies for
source and Cargo input changes. Recheck the selection serially, coalescing
edits between polls. Drop results if the inputs differ at completion.
Keep watching after errors, including missing locks. Emit one status per
stable change on stderr or one command record per line in JSON mode.
In human mode, precede the status with a reason only when the last reported
and current stable observations establish one. When both acquisitions succeed
and both selections are nonempty, compare full Cargo keys across the monitored
packages and dependencies. Report entries and exits by name and version.
If that label covers distinct keys, give counts in each direction and mark
the identity unknown. Compare sources by package-relative path only for
Cargo keys present in both selections. Report additions, deletions,
changed bytes, read failures or recoveries using only the package name, version
and relative path. If both reads fail, do not infer a content change.
Group manifest and lock changes together. Report workspace
acquisition recovery without inferring edits across the gap.
Interrupt to stop or use `--count N` (positive, watch only) to exit with
the last status after N reports. No incremental reuse or client build.

`fmt --check` checks selected UTF-8 Mizar files for Session normalization and
a final newline on nonempty text. It never rewrites sources. `clean --package
NAME` removes only validated [Cache Store](../../mizar-cache/en/cache_store.md)
blobs under Cargo's effective target directory, in `mizar/<hash>/` where the
hash is Session's lowercase text hash of the Cargo package ID. Check the
whole blob set before deletion. Reject symlinks, nonfiles and mismatched
content. Leave directories, records and native output alone. Neither command
runs verification, builds the client or grants cache reuse.

Without Mizar package dependencies, check a single local subset definition
and its citing theorem through M1a. For multiple files, check bounded
references including nested module paths. Require [public set transfers](#public-set-transfers)
for linked execution.
Bind the selected theorem to the workspace and package base and dev settings.
Require the development result with solver-trusted BatSat evidence. Refuse
independent evidence requirements and assumption allowances. Even during
build, math members require no native compilation or publication.

Only after current success, summarize each evaluated source sequent on stderr.
In JSON, add `sequents` to `command_finished` in member order with `package`,
`target`, `profile`, `disposition` and `method`. Report `solver_trusted_batsat`
for the development decision. Reserve `kernel_checked_lrat` for an independent
decision with the exact ordered RUP method. Cargo has no such import route.
Omit members without a sequent decision, including Boolean clients, and
omit the field when empty.

For Algorithms importing the direct Base Boolean foundation, require local computation theorems
for a single file. For multiple files, validate one public unary Boolean
Algorithm per top-level module against the same Base mode. Bind calls
to checked bodies by original symbol. Reject assumptions. Emit each
module under the effective policy, checking all computation theorems
through the isolated runtime. A body alone supplies no proof claim.
Discard private scratch for the sidecar and checked claims before ordinary
compilation. Check never builds client Rust. After all selected proofs
succeed, pass each member's combined exports to one frozen Cargo build
for the runtime host. Recheck selected inputs across
members through completion and suppress stale results.
The caller trusts its native project and Cargo configuration as for cargo
build. Its build.rs must track `cargo::rerun-if-env-changed=MIZAR_GENERATED_RS`
and write that variable's Rust text into OUT_DIR for inclusion by the library.
Refuse entry from build scripts or during the handoff. Host output is outside
proof authority. Process tests use a real Cargo subcommand, compile-time
checks on the included module and script markers to distinguish phases.

### Public set transfers

Check all references and replay each mathematical module through
[definition admission](../../mizar-proof/en/status.md#imported-registration-evidence),
including unused imports. Keep the original Boolean foundation checks.
Definition-only success emits no native export or sequent decision.
For mixed modules check the mathematical prefix and every separate public
Algorithm block in order. Pure re-exports retain freshness and visibility checks.
Require default development settings without assumptions for this route.
Even without a mathematical prefix, replay all [set assertions](../../mizar-checker/en/source_sequent.md)
before projecting the executable statements. Raw asserted bodies remain
ineligible for direct Rust emission.

Validate each [body](../../mizar-core/en/elaborator.md#static-source-algorithm-lowering)
and CFG before the frozen Cargo handoff. Unary set functions borrow `&Set`,
clone the Arc once, then move the result of each const and earlier unary call.
A plain record uses a tuple of set fields in declaration order. Clone the handle
for a projection or every handle for identity. Forwarders use the original type.
Multiple set parameters may return one operand or call an earlier checked
multi-argument transfer on parameter values. Track the returned parameter
through the operand order. Only accept postconditions equating result to that
parameter. For variable copies and sequential while loops, require each
[generated equality](../../mizar-vc/en/generator.md#staged-set-copies) before using the
returned argument index. Compare structural values, copy shared references
in source order and clone the returned handle. Unary loop calls use the
same owned transfer interface. Verification annotations produce no Rust code.
Reject other loops, requires, unproved clauses and implicit implementations.

The compiler owns this restricted Rust boundary for builtin set. Interpret each finite
`Set(Arc<BTreeSet<Set>>)` as the set of its members' interpretations. Structural order
agrees with extensional equality by induction from the empty set. No arbitrary set
encoding, widening, operation mapping, proof claim, assumption or artifact reuse.
Test direct, nested and local calls, repeatability and stale inputs. Refuse hidden,
missing, malformed, wrong-type or unbound callees, incomplete closures, unsupported
statements and reuse in unary const chains before build. Multiple arguments can
borrow the same parameter. Comparison emission never supplies a fallback.

## Command Surface

The binary name is `mizar`. Task D-013 implements only the batch build command:

```text
mizar build [OPTIONS]
```

Future commands such as `mizar explain`, `mizar refine`, `mizar minimize`, and
`mizar semver-check` are specified by spec 23, but they are not owned by D-013
unless a later task explicitly extends the CLI module.

`mizar build` accepts:

| Option | Meaning |
|---|---|
| `--workspace <path>` | Workspace root. Defaults to the current working directory. |
| `--manifest-path <path>` | Package manifest path for a single-package build. Mutually exclusive with `--workspace` when it would select a different root. |
| `--package <name>` | Limit the build to one package. May be repeated for workspace builds. |
| `--profile <check|release>` | Driver build profile. `release` requires owner-provided verifier policy and must not weaken trusted/kernel requirements locally. |
| `--target <package-or-module>` | Limit build targets. The CLI records the target identity and lets the driver/build owner resolve it. |
| `--jobs <n>` | Worker count hint passed to scheduler input. Values below 1 are usage errors. |
| `--locked` | Require the existing lock file; do not update dependency resolution outputs. |
| `--no-incremental` | Disable incremental/cache reuse for this invocation without changing semantic behavior. |
| `--message-format <human|json>` | Human text or JSON Lines command output. Defaults to `human`. |
| `--quiet` | Suppress progress events, but not diagnostics or the final outcome. |

The CLI may add narrow aliases only when they are documented here before source
implementation. Undocumented flags are usage errors.

### Stdio lifecycle host

The `mizar` executable is hosted in `mizar-lsp`, depending on Driver so the later LSP build bridge can consume Driver without a dependency cycle. Driver owns CLI parsing/exit policy; LSP owns protocol/framing.
Exactly one `lsp` argument runs `Server::serve` with owned buffered stdin and locked stdout, configuring the existing nonterminal LSP bridge. The [native host](../../mizar-lsp/en/server.md#native-executable-host) binds explicit initialize workspace inputs to the approved frontend-only profile; no CLI flags or effective settings are synthesized.
Actual lifecycle exit codes are 0/1; fatal framing, EOF or I/O errors exit 1 with stderr text. Stdout contains only framed protocol responses.
Other arguments use the existing Driver batch parser: invalid or non-Unicode arguments exit 2; valid build arguments exit unavailable-owner 3 because filesystem bootstrap is absent. Startup failures use stderr with empty stdout, before any build/message-format execution.
The executable root and reusable process suite introduce no public library API or second build pipeline.

## Request Mapping

`mizar build` constructs:

- a `BuildRequestDraft` with `BuildRequestOrigin::Batch`, lane `0` unless a
  later multi-invocation batch mode specifies otherwise, and generation `0` for
  one-shot builds;
- `DriverSubmitInput` values using owner APIs from `mizar-build` for plan
  requests, package manifests, lock files, source layouts, dependency artifact
  indexes, dependency overlays, VC descriptors, scheduler controls, resource
  budgets, and cancellation policy;
- source/dependency/verifier snapshot inputs through the request/session layer,
  never through ad hoc hashing in the CLI.

The CLI must call `CompilerDriver::submit` to create the session. It must not
construct `BuildSession` manually, bypass the phase registry, pre-run phase
services to make scheduler submission succeed, or convert scheduler synthetic
outputs into phase artifacts.

Manifest parsing and lockfile parsing are delegated to `mizar-build`. Diagnostic
record creation, ordering, rendering, and explanation are delegated to
`mizar-diagnostics`. Artifact writing is delegated to the artifact owner seam
when it exists.

## Progress And Diagnostics

Progress is rendered from `BuildEventStream`:

- `SessionAccepted`, `SnapshotCaptured`, `PlanningReady`, `TaskProgress`,
  `PhaseServiceGap`, `DispatchGap`, `OwnerReadinessGap`, `PublicationSuppressed`,
  and `SessionFinished` may be shown as progress/status lines;
- event order must follow the replayed event stream and must not be recomputed
  from worker completion order;
- event text is presentation only and must never become diagnostic identity.

Diagnostics are rendered only from `mizar-diagnostics` records, indexes, or
owner-provided batches. Until the bridge from driver/planning/scheduler records
to diagnostics owner records exists, the CLI must report a classified
`external_dependency_gap` or structured owner-readiness gap rather than inventing
diagnostic ids, codes, severities, or message identities.

Human output writes progress and diagnostics to stderr. Machine output uses JSON
Lines on stdout with a `schema_version`, a stable `kind`, and owner-provided
identities. JSON output must still keep CLI records distinct from LSP JSON-RPC
payloads.

## Exit Codes

The CLI maps terminal outcomes deterministically:

| Code | Name | Meaning |
|---|---|---|
| `0` | `Success` | Driver session finished `Succeeded` and no error-severity diagnostics remain. |
| `1` | `BuildFailed` | Language/build diagnostics reject the package, or the session finished `Failed`. |
| `2` | `Usage` | Invalid flags, conflicting workspace/manifest selection, invalid numeric values, or unreadable command inputs before a driver request is accepted. |
| `3` | `UnavailableOwner` | The request is blocked by an `external_dependency_gap`, `deferred`, or unavailable owner seam, including missing phase services or the scheduler-to-registry dispatch gap. |
| `4` | `Cancelled` | The session finished `Cancelled` or was superseded before publication. |
| `101` | `InternalError` | A driver invariant failed or an unexpected internal error escaped structured diagnostics. |

Exit-code mapping must inspect structured driver/session state and owner
diagnostic severity, not rendered message text.

## Gap Classification

| Gap | Classification | CLI disposition |
|---|---|---|
| Driver-to-diagnostics owner record bridge for planning/scheduler errors is not complete. | `external_dependency_gap` | Report an owner-readiness/gap status; do not allocate diagnostic ids or render fake diagnostics. |
| Filesystem-backed `--manifest-path` selection and workspace/member discovery are not complete in the D-013 library entry point. | `external_dependency_gap` | Exit `UnavailableOwner`; do not pretend a manifest path was selected without an owner-provided batch input. |
| Package/module target filtering beyond the current single-package input is not complete. | `external_dependency_gap` | Accept only package selections that exactly match the supplied package; otherwise exit `UnavailableOwner` until a real target resolver exists. |
| Source layout and request snapshot inputs disagree. | `external_dependency_gap` | Reject before driver submission so a session cannot publish current events for work outside the captured snapshot. |
| Real semantic/proof/artifact phase adapters are unavailable. | `external_dependency_gap` / `deferred` | Exit `UnavailableOwner`; do not report build success or fabricate artifacts. |
| Real artifact publication token/manifest commit seam is unavailable. | `external_dependency_gap` | Do not claim artifact output paths were committed. |
| LSP protocol conversion is outside the CLI. | out of scope | Do not emit JSON-RPC, document URIs, code actions, progress tokens, or LSP severities. |

## Testing Requirements

Task D-013 tests must cover:

- argument parsing into batch request/profile/target/scheduler controls;
- stable exit-code mapping for success, failed diagnostics, unavailable owner
  gaps, cancellation, usage errors, and internal errors;
- human and JSON progress rendering from replayed event order;
- diagnostics rendering only through `mizar-diagnostics` owner records or an
  explicit gap when that bridge is missing;
- no LSP protocol terms, artifact publication tokens, artifact serialization,
  manifest commit calls, committed output-path claims, artifact owner APIs,
  phase semantics, proof acceptance, cache compatibility decisions, or fake
  output refs in `src/cli.rs`.
