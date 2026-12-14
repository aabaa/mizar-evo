# Task S-LOCAL: Approved language-prelude binding
Canonical language: English. [Japanese pointer](../ja/S-LOCAL.md).
Full tier. Owner: [mizar-resolve](../../mizar-resolve/en/00.crate_plan.md#task-index).
Consumer: Checker. Status: integration in progress; final acceptance open.

## Authority and boundary

Apply the [S-LOCAL row](../../todo.md#ready-order), EN
[3.4–5](../../../spec/en/03.type_system.md#34-built-in-types),
[9.9.2](../../../spec/en/09.predicates.md#992-built-in-predicates),
[12.3](../../../spec/en/12.modules_and_namespaces.md#123-import-statements),
[14.5.3](../../../spec/en/14.formulas.md#1453-set-membership) and
[23.2](../../../spec/en/23.package_management_and_build_system.md#232-versioning-and-dependency-resolution).
The previous [Owner approval](https://github.com/aabaa/mizar-evo/issues/32#issuecomment-7681362312)
binds the [immutable record](https://github.com/aabaa/mizar-evo/blob/12fa94e5d0fc5637d4c4c3f0ace5e6c80c8ef59f/doc/design/spec_32_tg_membership.md#tg-authority-pin-prerequisite), blob `d4ae156278005fdc2706ef880b9a304e5cdba560`.
The [embedding dispatch](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7681365716)
and [R1–R3 follow-up](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7682217195)
authorize this integration, bundling [Issue 45](https://github.com/aabaa/mizar-evo/issues/45).
[Issue 56](https://github.com/aabaa/mizar-evo/issues/56) requires Owner approval of exact replacement pin and PR before merge.
Routine PRs follow the [standing authorization](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7673813676); reserved trust/pin changes and Kernel axioms/inference require separate Owner review. TG-PIN remains documentation-only.

Consume landed [tg-embed2](tg-embed2.md) through `builtin_tg_interface` and `TgDeclarationIdentity`; derive existing resolver keys from its checked tuple. No supplied hash, Base or Cargo identity replaces authority; no new authentication system.
Before existing Checker Membership construction, validate primitive selection, ordered object × set operands and polarity. Preserve distinct object/set identities and only set-to-object widening. Qualification/fresh aliases retain the root; hidden, conflicting, unresolved or unsupported paths refuse without fallback. Ordinary predicates gain no TG law.
Checked output requires exact-pin original-source replay; absent/stale binding refuses. No persisted-output/cache migration or reuse activates.

R1 validates the immutable record once in memory, including cached failure; each input retains edition/digest/module/selector checks. No persistent cache.
R2 accepts explicit 2026 Cargo metadata alongside 2025 without changing the default. A newly constructed 2026 package exercises unchanged Base subset bytes through Cargo, Session, Frontend, Resolver and Checker; no historical pin/context is relabelled or adopted as current authority.
The compatibility test's real intake rejects missing/stale/incompatible context. Raw `SurfaceResolvedArena` carries no Session edition: general edition-bound production admission and final S-LOCAL acceptance remain open.
R3 corrects active TG-PIN/S-LOCAL status and verifies Issue 45's three instruction corrections in place, without changing dependencies or duplicating the record.

### Shared edition-bound intake prerequisite

The `edition-admit` dispatch adds the [resolver-owned intake](../../mizar-resolve/en/resolved_ast.md#edition-bound-frontend-intake) once for A-BOOL, M-SEQ and S-IMPORT; consumer features and dependencies remain in their existing rows.
The additive disk-source intake follows its owner's validation and provenance boundary. It creates no admission token or enforcement across existing Checker APIs. General enforcement and final S-LOCAL acceptance remain open.

Cap this prerequisite at three client shapes (Foundation membership, theorem and Algorithm) and four refusal families: missing context/AST; incompatible edition; changed source identity/content/maps/origin; diagnostics/recovery/inconsistent frontend components. Preserve the Foundation disk-change refusal and historical 2025 inputs. Verify fresh reload determinism and unchanged downstream results. Inherited exclusions remain.
Require independent contract/sufficiency and TG specialist review before implementation, then combined actual-diff/test-integrity/final review and specialist recheck. Use the verification commands below; the exact-candidate full run is required for publication.

## Matrix and exit

Establish genuine source setup first using the
[existing symbolic predicate](../../../../tests/miz/pass/predicates/pass_proof_verification_pred_symbolic_infix_001.miz)
and `check_source_predicate_statements`; cap the inherited matrix at eight families/sixteen source inputs:
1. Preserve tg-embed2 exact-record/corruption checks; derived keys agree with the checked tuple, and absent/incompatible identity refuses.
2. Real Frontend/Resolver/Checker membership selects the approved ordered object × set root.
3. Fresh-source reload preserves keys; changed selector, edition or interface differs.
4. Source `core.in` and fresh `import core as C;` / `C.in` reach Checker with the same root.
5. Hidden/conflicting/unresolved/unsupported paths refuse without retry; lexical shadowing is respected.
6. Ordinary source `in` stays ordinary or refuses unsupported Checker form; spelling/signature grants no TG authority.
7. Changed operands/mapping/polarity cannot reuse stale output; reverse widening/carrier conversion refuses.
8. Preserve Checker/Core/VC/proof obligations; foreign environment, changed neutral TypedArena or stale source refuses replay.

Two added integration cases: repeated/concurrent builtin references validate once and retain tuple/selector refusals; a real 2026 Foundation package reaches ordered positive Membership and rejects missing/stale/foreign/incompatible context at the same intake. Preserve historical pin bytes and 2025 regressions.
No authoritative X-BASE repin, Foundation proof, Kernel encoding/inference, coverage/trace credit, general imports or persistent Core/VC/Kernel identity migration is included. Final S-LOCAL acceptance requires verified binding and applicable X-BASE correspondence; coverage stays partial.
Require independent contract/sufficiency, dedicated TG/trust and combined actual-diff/test-integrity/final reviews; fmt, affected/workspace Clippy, both policy suites, owner/source regressions, real E2E, planning/links and unfiltered genuine-solver full. Preserve approved bytes and existing test intent. Submit exact base/head/tree PR under routine authorization; reserved changes remain with the Owner.
