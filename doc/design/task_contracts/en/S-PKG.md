# Task S-PKG: Locked Cargo package identity
Canonical language: English. [Japanese pointer](../ja/S-PKG.md).
Full tier, ready after local R0. Owner [mizar-build](../../mizar-build/en/00.crate_plan.md).
Consumers: S-LOCAL, S-POL, X-BASE and later S-IMPORT.

Apply [§§12.1–3](../../../spec/en/12.modules_and_namespaces.md),
[§§23.0–4, 23.10](../../../spec/en/23.package_management_and_build_system.md),
[Q5-1](../../spec_phase4_19a_decisions.md) and the [S-PKG row](../../todo.md#ready-order).
The [legacy reader](../../mizar-build/en/planner.md#native-workspace-input-acquisition)
and name-only plan lack Cargo graph identity (source gap). Preserve their
existing callers. Build adds a separate locked input in planner.rs, sharing
the [native layout](../../mizar-build/en/module_index.md#native-filesystem-layout).

For an explicit workspace root and supplied Mizar release version,
`read_cargo_workspace` runs official Cargo metadata v1 locked and offline.
Return a sorted map of Mizar packages with manifest directory, Session
package ID, Mizar edition, sorted source coordinates and direct normal
dependency roots. Use the [planner key](../../mizar-build/en/planner.md#cargo-package-identity)
for [Base](https://github.com/aabaa/mizar-evo-base/blob/f62f0752f5c122e4681de96643cf472c2211dced/foundation/design.md)
and both processor lanes. Session reads bytes. X-BASE separately pins the
revision, lock, toolchain, bytes, declarations and dependency context.
No second resolution, lock edits, compilation, CLI, import visibility,
API pairing, evidence, trust, policy or cache admission. Chapters 12 and
23 remain partial. No language corpus or trace change.

Close the test gap in Build planner tests with real temporary Cargo inputs
(cap eight cases). Preserve Driver native_workspace and native_toolchain.

1. Base-shaped workspace, empty lib.rs and nested pure math source load
   through Session with no build script execution. Repeat deterministically.
2. Two versions of one package, same module, importer-local renames and
   different library spelling resolve to distinct keys even when API names match.
3. Change alias or native features without changing identity. Rust-only
   packages and build dependencies supply no mathematical roots.
4. Change path source at fixed name/version and recover a different key.
5. Reject missing and stale locks without writing one, and a foreign root.
6. Accept matching constraints, reject incompatible or malformed metadata
   even on a dependency. Cargo edition cannot supply the Mizar edition.
7. Reject ambiguous, invalid, own or miz_core collisions among source roots.
8. Fail closed on invalid source coordinates and filesystem links.

Require independent contract and combined diff review, fmt, Clippy,
`cargo test -p mizar-build`, the two Driver groups and policy lints.
Exit on complete keyed layout or input error with all controls passing.
