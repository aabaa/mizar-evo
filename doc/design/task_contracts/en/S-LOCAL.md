# Task S-LOCAL: Source-local resolver preparation
Canonical language: English. [Japanese pointer](../ja/S-LOCAL.md).
Full tier. Owner [mizar-resolve](../../mizar-resolve/en/00.crate_plan.md); consumer Checker through Driver. Implementation resumed; final acceptance open.

Authority: [the S-LOCAL row](../../todo.md#ready-order),
[EN11 scopes](../../../spec/en/11.symbol_management.md#112-scope-and-visibility),
[EN12 resolution](../../../spec/en/12.modules_and_namespaces.md#1232-resolution-rules),
[EN23 identity](../../../spec/en/23.package_management_and_build_system.md#232-versioning-and-dependency-resolution),
Owner [TG interface approval](https://github.com/aabaa/mizar-evo/issues/32#issuecomment-7671530063) and [resume amendment](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7671533248).
Freeze prerequisites S-PKG and TG-PIN mean reviewed interfaces; implementation requires local R0; final verification requires final TG-PIN and applicable
X-BASE correspondence. Language edition is 2026, independent of Rust edition.

The present bounded implementation consolidates the existing original-source theorem preparation in `symbols.rs` into one free function returning the existing arena, unaugmented symbol environment and proof-occurrence scope.
Preserve original collectors, closed theorem candidate admission, scope
resolution, their order and None/error distinctions. Three already-gated Driver checking/candidate
paths consume that tuple without changing their downstream validation.
This closes a composition gap, not general name resolution or TG admission.
Affected production: [symbols.rs](../../../../crates/mizar-resolve/src/symbols.rs), [checking.rs](../../../../crates/mizar-driver/src/frontend_adapter/checking.rs) (`native_theorem_typed_ast_with_signature_parent`, `native_theorem_registration_closure_with_type_parent`) and [candidate.rs](../../../../crates/mizar-driver/src/frontend_adapter/candidate.rs) (`native_theorem_candidate_check_with_core_vc_discharge_atp_parents`).
Use the [existing source profile](../../mizar-resolve/en/resolved_ast.md#source-theorem-semantic-ast) and [resolver scope owner](../../mizar-resolve/en/names.md); no parallel IR.

Existing controls: `source_theorem_resolved_ast_preserves_complete_semantic_snapshot`
in [labels/tests.rs](../../../../crates/mizar-resolve/src/labels/tests.rs), and
`native_theorem_metadata_storage_replay_preserves_genuine_outputs` /
`native_theorem_metadata_type_registration_caller_preserves_refusals` in
[native_theorem_metadata.rs](../../../../crates/mizar-driver/tests/source_load/native_theorem_metadata.rs),
which also owns new `s_local` genuine Frontend/Checker handoff tests.
Exercise one genuine Frontend input through Checker before extending the matrix. Cap: eight
test families, sixteen source inputs, reusing owner fixtures where possible:

1. A quantified object equality with a proof-local Let reaches the new
   preparation and existing Checker metadata path with original provenance.
2. Repeat with a fresh Session source ID; module SymbolIds and lexical
   binding IDs/paths remain equal; different package/module identities differ.
3. Forward, escaped and undeclared local references refuse at resolver/Checker
   formation before proof; preserve existing failure classification.
4. Duplicate declaration and malformed/recovered source refuse whole preparation.
5. Foreign or stale source/env/scope pair fails existing Checker replay.
6. Missing final TG authority: primitive membership and qualified `miz_core.in`
   cannot enter the closed production candidate/Checker path.
7. User `in`, a prelude alias or conflicting qualification cannot bypass that
   refusal. No fabricated builtin, digest or authority input is exposed.
8. Existing Driver theorem checks, summary/storage and real E2E regressions
   retain their exact admission and cache behavior.

General qualification/aliases, imported candidates, ordinary overloads, complete
local language coverage and the authenticated implicit prelude remain pending
S-LOCAL/S-IMPORT work. Do not claim final S-LOCAL acceptance, semantic/coverage
credit for provisional bindings, new proof rules, export, cache reuse, Foundation
proofs, or a final TG digest. Keep the remaining decision in the
[existing TG record](../../spec_32_tg_membership.md#tg-authority-pin-prerequisite).
No specification, corpus expectation or trace-status change; coverage audit
remains partial. No new infrastructure or registry.

Require independent contract/combined review and dedicated trust-boundary
review, fmt, affected-crate/workspace Clippy, both policy lints, resolver and
Driver regressions, Checker handoff controls and a short real E2E. Use the
inherited full checkpoint and cadence; review identity/acceptance risk before
deciding full regression. Local preparation completion does not discharge the
missing final authority gate.
