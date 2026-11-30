# Task DEF-INTRODUCTION-ORDER: Declaration-site inhabitation and introduction ordering audit

Canonical language: English; [Japanese companion](../ja/DEF-INTRODUCTION-ORDER.md).
Status: frozen audit/design; full tier; generalized declaration admission remains deferred.
Owner: [mizar-checker](../../mizar-checker/en/00.crate_plan.md); consumers: Resolver, Core, VC, Proof, Driver, Artifact, Cache.
Authority: [formal B2](https://github.com/aabaa/mizar-evo-formal/pull/42#issuecomment-7256558894), [§7.8](../../../spec/en/07.modes.md#78-correctness-conditions), [§17.3.4](../../../spec/en/17.clusters_and_registrations.md#1734-inhabitation-evidence-and-existential-registrations).

## Declaration and introduction boundary
Require the exact earlier visible environment, normalized full type/argument tuple, attribute keys, parameter guards and static evidence at every value-introducing/assuming declaration, including mode RHS and attributed functor parameter/return. Builtin/base evidence never licenses attributes. A later final-module snapshot or registration cannot repair missing declaration evidence.
Own correctness events bind the actual declaration, old signature, context and goal IDs; equal formulas are not interchangeable. All required conditions precede the licensed model-extension edge; only justified introduction permits later accepted use. Self-justifying axioms and hidden, pending, failed or unsupported inputs confer no acceptance.

## Current paths and unsupported boundaries
| Path | Existing owner/source and boundary |
|---|---|
| Mode transport | [Request boundary](../../mizar-checker/en/source_mode_definition.md#inhabitation-request-and-initial-obligation-boundary); `source_mode_definition.rs::validate_input_rows` binds owner/expansion/site/context, without acceptance. |
| Mode semantics | [Step 5C.4](../../mizar-checker/en/source_mode_definition.md#step-5c4-mode-semantics); `type_checker::check_source_dependent_mode_types` checks bare-set formal/plain-set RHS. Local set/object mode chains also exist; attributed/dependent RHS admission remains unsupported. |
| Functor semantics | [Semantic successor](../../mizar-checker/en/source_functor_definition.md); `TermFormulaChecker::check_source_dependent_functor_types` substitutes declaration-local modes and checks bodies/results; normalized result remains plain builtin set. General attributed parameter/return admission is unsupported. |
| Explicit gates | [Registration Resolution](../../mizar-checker/en/registration_resolution.md); `evaluate_existential_candidate` matches activated pattern/evidence/fingerprint/full keys and visible guards; base evidence rejects attributes. Caller-fed payloads do not authenticate a declaration snapshot. |
| Source acceptance | [Proof status](../../mizar-proof/en/status.md#source-existential-registration-proof); Checker seal → Core lowering → VC generation → `prove_source_existential_registration` fresh Kernel/policy checks → locally verified activation. Independent bare-set choice gates precede target acceptance; they cannot use that target. |
| Later uses | `check_source_theorem_registration_closure` requires empty registration/fact inputs; this theorem route does not consume the accepted source-registration database. |
| Conditional references | Core theorem citations require earlier same-source dependencies; VC pending algorithm assertions require exact earlier goals/same owner. These relations preserve conditional obligations, not accepted declaration facts. |
| Reuse | [RegistrationSummary](../../mizar-artifact/en/registration_summary.md) projects accepted exports; [cluster-db](../../mizar-cache/en/cluster_db.md) retains declaration order, accepted provenance and import-scoped views. Proof's `source_registration_dependency_slice` is conservative/incomplete and grants no publication/reuse authority. |

## Regression matrix and bounded successor plan
Six grouped cases; reuse existing tests only. Generalized mode RHS/functor parameter/return routes must establish the missing declaration cases before claiming coverage.
| Input / required outcome | Existing coverage / missing route |
|---|---|
| Earlier active exact registration succeeds | Explicit accepted-binding/visible-guard tests; source proof activation exists; generalized declaration consumer missing. |
| Registration after declaration, before use fails at declaration | Generalized source regression missing for mode RHS and functor parameter/return. |
| Hidden/pending/failed evidence cannot satisfy | Explicit missing/inactive/pending gate tests; declaration-site source matrix missing. |
| Weaker/wrong full key or argument tuple fails | Explicit mismatched-evidence/base-pattern tests; generalized source matrix missing. |
| Stale declaration snapshot fails despite identical later type spelling | Declaration-to-Proof/Artifact/cache integration missing. |
| Builtin control succeeds; conditional chain retains every earlier prerequisite | Existing mode-chain corpus and `pending_algorithm_assertions_require_earlier_same_owner_exact_goals`; complete definition-reference chain remains missing. |

Future producers must retain declaration-environment dependencies through model extension, Proof adoption, export and cache invalidation; same later spelling cannot authorize reuse. Coordinate premise origins/support with [VC-PREMISE-ADMISSIBILITY](./VC-PREMISE-ADMISSIBILITY.md) and [complete export](./FOL-OBLIGATION-EXPORT.md). The [corrected formal draft](https://github.com/aabaa/mizar-evo-formal/blob/3ca21a02cafba77616fcb725c9043cca6d485197/formal/source/conditional_obligations.miz) separates declaration, owned goals, extension and use; conditional generation is not production acceptance or a completed proof.
Retain implementation absent a demonstrated defect; missing genuine producers require owner-local contracts, not speculative APIs. Preserve Checker40/43/47 successors, VC53-E1, P6/P13, PERF-A01, existing formal pin and owner gates. No new syntax, crate, language change, global gate or coverage-audit credit.
Reviews: specification intent, sufficiency, precision, removable volume, source/document consistency. Verification: both complete `lint_policy` suites including links/fragments; executable corrections additionally require per-task gates. Exit: current paths, unsupported coverage and bounded successor requirements recorded here.
