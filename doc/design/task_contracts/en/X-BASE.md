# Task X-BASE: Initial Foundation source and correspondence pin
Canonical language: English. [Japanese pointer](../ja/X-BASE.md).
Full tier. Owners [mizar-build](../../mizar-build/en/00.crate_plan.md) and
[mizar-resolve](../../mizar-resolve/en/00.crate_plan.md);
consumers M-SEQ and A-BOOL. Requires S-PKG and local R0.

Apply [types §3.4](../../../spec/en/03.type_system.md#34-built-in-types), [predicates §§9.9.2–3](../../../spec/en/09.predicates.md#99-logic-encoding-details),
[prelude §12.3](../../../spec/en/12.modules_and_namespaces.md#123-import-statements), [certification §20.5.3](../../../spec/en/20.algorithm_and_verification.md#library-certification)
and [package identity §23.2](../../../spec/en/23.package_management_and_build_system.md#232-versioning-and-dependency-resolution).
The [Base design](https://github.com/aabaa/mizar-evo-base/blob/f62f0752f5c122e4681de96643cf472c2211dced/foundation/design.md)
and [handoff](../../todo.md#first-source-pairs-to-freeze) define this unit.

The Base revision has source/test gaps. Deliver a local Base-owned Cargo workspace with one dependency-free
Foundation package, empty Rust library and separate subset/truth sources.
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
Check both subset-body atoms against positive miz_core.in in written order,
distinct static object/set identities, full guards and literal order.
Review the witness before activating the registration; neither literal
nor the registration itself may justify existence. Evidence here is a
reviewed source/correspondence packet, not Processor theorem acceptance.
M-SEQ/A-BOOL own their ordinary Checker/Core/VC and proof admission;
native mapping/execution and strict publication remain later owners.
No new axiom, semantic rule, diagnostic, solver/coverage credit, trace change,
general overload, arithmetic, Stdlib or MML dependency, or remote publication.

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

## Processor builtin correspondence prerequisite

The x-base4 dispatch is a bounded record/key prerequisite, separate from the complete handoff exit above. The [exact Owner decision](https://github.com/aabaa/mizar-evo/issues/32#issuecomment-7681362312) and [embedding GO](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7681365716) authorize the immutable record in the [builtin identity owner](../../mizar-resolve/en/resolved_ast.md#stable-identity). Full tier: the public authority-key seam exceeds the source-pin pattern. TG-PIN preparation remains documentation-only. Embed the canonical semantic bytes; reuse canonical JSON and domain hashing. Derive only the three designated keys; caller bytes, hashes, Cargo packages and Base cannot install authority.

Extend the existing sixth Foundation case: map static types, primitive signature and ordered positive subset atoms to the builtin record, preserving exact Base bytes and the edition-2025/2026 incompatibility. Matching shapes cannot satisfy compatibility. Resolver case cap three: reproduce canonical bytes/digest/keys independently; reject changed content and unknown selectors; preserve legacy source-derived type keys without upgrading their authority. Retain all Foundation mutation controls. Run resolver/Foundation/Build/Session/Frontend tests, policy lints, links, fmt, Clippy and genuine-solver full regression.

Exit this prerequisite with reviewed builtin bytes/keys, preserved legacy routes and explicit incompatible-Foundation refusal. Edition-aware source integration, package support, membership resolution/checking, aliases, shadowing, operand/polarity/coherence, semantic dependencies and final S-LOCAL acceptance remain under the embedding GO. No inference, proof, export, cache, certification or coverage credit. Submit TG for Owner review before merge; Foundation updates remain Base-owned. No separate TG transport.
