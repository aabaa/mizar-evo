# Task X-BASE: Initial Foundation source and correspondence pin
Canonical language: English. [Japanese pointer](../ja/X-BASE.md).
Full tier. Owner [mizar-build](../../mizar-build/en/00.crate_plan.md);
consumers M-SEQ and A-BOOL. Requires S-PKG and local R0.
The Processor builtin prerequisite is owned by the
[resolver's builtin declarations](../../mizar-resolve/en/resolved_ast.md#builtin-tg-declarations).
X-BASE retains the separate source and compatibility handoff below;
historical declaration correspondence does not upgrade its source edition.

The [2026 candidate](../../../../tests/fixtures/x-base2026/pin.json) retains the initial source ancestor in [Issue #3's preserved history](https://github.com/aabaa/mizar-evo-base/issues/3#issuecomment-7689776804).
Keep the 2025 transport and extension pins unchanged; bind the active candidate to the [replacement TG-PIN approval](https://github.com/aabaa/mizar-evo/pull/59#issuecomment-7694594562).
The Base packet owns the sethood/equipotence reconciliation; no axiom or theorem, literal, native or release admission follows.

Apply [types §3.4](../../../spec/en/03.type_system.md#34-built-in-types), [predicates §§9.9.2–3](../../../spec/en/09.predicates.md#99-logic-encoding-details),
[prelude §12.3](../../../spec/en/12.modules_and_namespaces.md#123-import-statements), [certification §20.5.3](../../../spec/en/20.algorithm_and_verification.md#library-certification)
and [package identity §23.2](../../../spec/en/23.package_management_and_build_system.md#232-versioning-and-dependency-resolution).
The [Base design](https://github.com/aabaa/mizar-evo-base/blob/f62f0752f5c122e4681de96643cf472c2211dced/foundation/design.md)
and [handoff](../../todo.md#first-source-pairs-to-freeze) define this unit.

The Base revision has source/test gaps. Deliver a local Base-owned Cargo workspace with one dependency-free
`base` package, empty Rust library and separate subset/boolean sources; retain the renamed source bytes and declaration labels.
Retain the documented subset definition and noncircular truth attribute,
existence registration and Boolean Mode order. Original source belongs to
Base; an exact pinned test snapshot is transport, not another definition owner.
Record Git revision, Cargo lock and official metadata, Mizar and Rust tools,
exact UTF-8 bytes, module/declaration coordinates and dependency assumptions.
Use the [S-PKG reader](../../mizar-build/en/planner.md#cargo-package-identity)
and Session; do not invent portable replacements for Cargo path identities.

Pin ordinary TG and the certification edition's actual definitions, proofs
and dependencies, separating primitives from derived emptiness/ordinals/Boolean.
Reconcile MML and Formal primitive/subset references at their own pinned editions.
Check both historical subset-body atoms against positive miz_core.in in written order;
The [Owner namespace decision](https://github.com/aabaa/mizar-evo/issues/62) requires core.in and base.subset/base.boolean identities.
Only core is implicit; retain distinct static object/set identities, full guards and literal order.
Review the witness before activating the registration; neither literal
nor the registration itself may justify existence. Evidence here is a
reviewed source/correspondence packet, not Processor theorem acceptance.
M-SEQ/A-BOOL own their ordinary Checker/Core/VC and proof admission;
native mapping/execution and strict publication remain later owners.
No new axiom, semantic rule, diagnostic, solver/coverage credit, trace change,
general overload, arithmetic, Stdlib or MML dependency, or remote publication. Align §§12/23 with explicit base/std/mml imports; std re-exports preserve base identity and existing impl checks. Defer Stdlib machinery, Rust naming and std.prelude.

Test cap six, using the Base snapshot and existing test infrastructure:
1. Locked offline Cargo acquisition and Session byte/provenance loading,
   repeated deterministically; primitive and declaration inventory agrees.
2. Parse both sources and the local clients; retained source spans/digests
   distinguish original from appended client. No proof-success assertion.
3. Missing/changed source or duplicate/stale declaration/sign/context refuses.
4. Foreign path/version, changed alias target or extra dependency refuses reuse;
   another alias to the identical package preserves declaration identity.
5. Missing/stale lock and incompatible Mizar toolchain refuse without lock edits.
6. Independently check TG/ordinal/Boolean and MML/Formal correspondence;
   swapped values, missing dependencies or circular justification refuse.

Require independent intent, dedicated soundness, sufficiency, implementation,
volume/consistency and final reviews. Run fmt, workspace Clippy, both policy
lints, affected Build/Session/parser checks and source-pin mutation checks.
Apply protocol regression cadence and actual changed-obligation triggers.
Exit with the exact local Base pin, compatible declarations and all checks; missing mathematical evidence blocks exit.
