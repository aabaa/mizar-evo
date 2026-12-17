# Task S-IMPORT: Versioned module interfaces
Canonical language: English. [Japanese pointer](../ja/S-IMPORT.md).
Full after [S-LOCAL](S-LOCAL.md)/[S-PKG](S-PKG.md). Owner [mizar-resolve](../../mizar-resolve/en/00.crate_plan.md#task-index). Consumers [Checker](../../mizar-checker/en/source_sequent.md), M1b.

## Boundary

[S-IMPORT](../../todo.md#ready-order), [Q1-2/Q5-1](../../spec_phase4_19a_decisions.md),
EN [11.2–4](../../../spec/en/11.symbol_management.md#112-scope-and-visibility), [12.1–6](../../../spec/en/12.modules_and_namespaces.md), [23.2–5](../../../spec/en/23.package_management_and_build_system.md#232-versioning-and-dependency-resolution).
[Cargo](../../mizar-build/en/planner.md#cargo-package-identity), Session files, [intake](../../mizar-resolve/en/resolved_ast.md#edition-bound-frontend-intake) and [imports](../../mizar-resolve/en/imports.md#published-import-view).
Reload signatures/interfaces/references with edition-bound primitives. Exclude caller bindings.
Resolve notation/labels/calls without proof/trust/execution.
[Formal #60](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7755128030) [plain structures](../../../spec/en/05.structures.md#52-syntax) retain [lexical ownership](../../mizar-resolve/en/imports.md#locked-source-interfaces), ordered fields/selectors. Refuse parameters/defaults/properties.

[X-REL](X-REL.md) activates Functors after consecutive [properties](../../../spec/en/10.functors.md#1061-functor-properties), without separate names or proof.
**next48** (full after #129–138, Structure results). [Checker](../../mizar-checker/en/source_sequent.md#imported-registration-views) replays origins once in dependency/declaration order, including hidden producers. Preserve visibility.
Apply [M-DEF](M-DEF.md), EN [3.5/7](../../../spec/en/03.type_system.md), [5.5/7/8](../../../spec/en/05.structures.md), [10.3–6/12](../../../spec/en/10.functors.md) and [16.5–6](../../../spec/en/16.theorems_and_proofs.md).
Keep constructor/call owners, set-field Structure equals guards and [registration scopes](M-REG.md). Exclude indexed/dependent results, implicit descriptions, new selectors.
Defer overloads/instances/signed aliases (M-ROOT), expansion (M-ALIAS), execution (A-CALL), artifacts (M1b). Preserve registrations/Kernel/schemas/cache/diagnostics/trace.
Update paired owners and [coverage audit](../../spec_coverage_audit.md#coverage-matrix).

## Matrix and exit

[Tests](../../../../crates/mizar-test/tests/module_imports.rs), [predicate](../../../../tests/miz/pass/predicates/pass_proof_verification_pred_symbolic_infix_001.miz)/client. Verify refusal stages/reasons.

1. Rename-stable versioned keys.
2. Relative/branch imports/aliases/reexports preserve origins/activation. Hide ordinary dependencies.
3. Resolve competing public definition/theorem labels without bodies/credit (next53). [next50](https://github.com/aabaa/mizar-evo-formal/pull/84) preserves masked structure slots across visibility modifiers. Check collisions, predicate identity, citations and refusals.
4. Reject cycles/escapes, unknown roots, non-import exports.
5. Reject private/ambiguous uses bidirectionally, alias conflicts (bare/qualified nullaries) (§§4.7.3,10.10,13.2,19.4).
6. Local priority/shadowing forbid fallback.
7. Aliases preserve primitives. Reject collisions/invalid paths.
8. Operand order/arity/types/nullaries. Separate citations.
9. Reject intake mismatches, foreign/stale sources, altered direct/transitive interfaces.
10. Deterministic reloads/edits/renames/layout/order, default/explicit public origins.

**[next54](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7773283997)** full after #142. Resolve [prefix Functors](../../../../tests/miz/pass/overload/pass_advanced_semantics_ordinary_root_001.miz) (§§3.5,10.8/10,13.2,19.6.3,20.1.3/4.1).
2/5/6/8/10 (three groups) cover nested operands, repetition, widening, notation, Boolean separation, initializer/result scope.
2/5/9 cover Leaf/FolSignature privacy, forwarding, full signatures, reload, later edits and unsupported interfaces. Retry dependencies/full/prefix/CLI separately. Include Base relation origins and detached/duplicate refusals.
2/5/10 (next48, three groups) diamond citations, slots/order/reload, stale edits, scope, wrong citations, unproved producer/client goals and [local/linked constructors](../../../../crates/mizar-test/tests/foundation_pin/m_seq.rs) including order, owners, set confusion, branches and guards. Retry Formal #82 theorem/fixture prefixes independently without edits/artifacts.

**S-IMPORT/M-DEF next49** (full, new prefix lookup and qualified citations). EN [9.1/3/5/9](../../../spec/en/09.predicates.md), [14.2.1](../../../spec/en/14.formulas.md) and §16.5.
2/3/5/8/10 verify [Formal #83](https://github.com/aabaa/mizar-evo-formal/pull/83) FolSubsetDef/Test cold and reloaded under release policy. Preserve symbols and slots through aliases and diamonds.
Reject asymmetric operand errors, pattern mismatches, private/unforwarded heads and labels, hidden qualifiers, package collisions, competing theorems and unresolved citations.
Kernel rejects unrelated/missing citations and false goals.
Require intent/combined/specialist reviews, fmt, Clippy, policies/docs, Resolver/Checker, integration and full solver regression.

**[next55](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7773283997)** full after #148, new lemma roles and set consumer. EN §§3.0/5,4.6,11.1–4,12,16.1–2/5,19.6,20.0–2/9–10,23.0–5.
2/3/5/8/9 (≤4 groups) preserve lemma roles/status/origins through alias, forwarding and reload. Reject hidden, competing and stale citations. No premises or proof credit.
[Check](../../mizar-checker/en/type_checker.md#static-source-algorithm-checking) and [lower](../../mizar-core/en/elaborator.md) unary set identity and locked set Algorithms independently of following theorem items. Preserve ordered Functor identities, inferred state, guards, membership, if/return and plain contracts. Reject scope, mutation, signature, result and off-path errors.
Compare compiled sets with explicit dependencies. Reject unimplemented calls. No implicit mappings, admission, evidence, proof or CLI changes. A-MAP/X-STD own correspondence.
Retry [#88](https://github.com/aabaa/mizar-evo-formal/pull/88) full/prefix/CLI. Separate comparison (0/1, refuse 2), execution and M1c.
[next60](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7789342349) §§3.5,5.7,10.3.2,13.4,14.2 (2/5/6/8–10). Bind plain Structure predicate/Functor/set-result Algorithm domains and fields at origin. Check enumeration elements and primitive `it` in unconditional Functor `means` only. Deduplicate paths. Reject stale/forward names, competing/wrong owners, fields, arity and Structure-to-set. References only.
[next61](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7796781628) §§4.6,5.0/7,15.10,16.4–5,20.1 (3/6/8, four groups). Resolve completed proof labels lexically, nested fields and Structure Algorithm results by origin (including Leaf identity). Reject duplicates/escapes, wrong owners and unlinked execution.
[next65](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7805309445) full §§5.8,9.9,16.5 (2/3/5/8/9). Replay explicitly justified imported public theorems before cited use. Kernel checks guarded Structure predicate equivalences and complete instances. Reject wrong fields/guards, missing hypotheses/citations, hidden/open/unproved producers and capture. §20.4.2/13.3 check isolated Algorithm assertions by exact universal instantiation only. No state/contract credit.
[next66](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7810321417) full after #160 §§14.5.2–3,20.1.3–4/2.1/4.2/13.3. [One plain set write per statement list](../../mizar-checker/en/source_sequent.md). Replay adjacent instance, matching equality/inequality after pre-state substitution. Ignore intervening assertions.
Prove cited membership including both branches (initialized default). ≤3 groups reject resets/stale facts, false/missing support, wrong targets/definitions and swaps.
Compare [#104](https://github.com/aabaa/mizar-evo-formal/pull/104) before/after mutations separating direct/membership/helpers/CLI. Preserve pins/policy/trace/execution. Repeat next49 checks.
[#106](https://github.com/aabaa/mizar-evo-formal/pull/106) full (#162) §§5.7,14.2–5,16.5,20.1–4/13. Collection/[proof](../../mizar-kernel/en/checker.md), ≤4 groups.
S1 predicates, S2 premises, S3 const/nesting/fields, A1 quantifiers. Reject missing/unproved/stale premises, swaps/capture. Flat/original. Repeat next49.
Defer general joins/loops/contracts.
