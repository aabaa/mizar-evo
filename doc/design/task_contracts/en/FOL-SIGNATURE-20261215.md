# Task FOL-SIGNATURE-20261215: Local set-field structures

Canonical language: English. [Japanese pointer](../ja/FOL-SIGNATURE-20261215.md).
Ready after [FolSubsetDef](FOL-SUBSET-DEF-20261215.md), [M-DEF](M-DEF.md)
and [M-VIEW](M-VIEW.md). Full tier for a new declaration class.
Primary owner [Checker](../../mizar-checker/en/00.crate_plan.md#task-index).
Co-owners [Core](../../mizar-core/en/00.crate_plan.md#task-index) and
[Kernel](../../mizar-kernel/en/00.crate_plan.md#task-index).
[Proof](../../mizar-proof/en/status.md#local-fixed-view-checking) consumes
the same local result. Apply EN [3.4–5, 3.7](../../../spec/en/03.type_system.md),
[5.2, 5.5.1, 5.7–8](../../../spec/en/05.structures.md),
[13.3, 13.8.4–5](../../../spec/en/13.term_expression.md) and [Q1-4](../../spec_phase4_19a_decisions.md).

The [local sequence](../../mizar-checker/en/source_sequent.md#local-definitions)
cannot represent a structure. Admit one plain declaration per definition
block with a fresh name and nonempty distinct stored fields of builtin set
type. Replay structure and selector identities, spellings, order and ranges
from edition-bound source through [structure checking](../../mizar-checker/en/source_structure_semantics.md).
Keep the checked declaration sealed with its own sequence entry. Reject
unsupported contexts and mixed block contents. Supply no citation or
expression root, static conversion, constructor image or reusable theorem.

A bare declaration currently produces no proof goals. Use the existing
[finite record lowering](../../mizar-core/en/elaborator.md) to require the
aggregate guard and every selector equation on independent fresh variables
without assuming unequal values. [Kernel](../../mizar-kernel/en/checker.md#constructive-finite-records)
must discharge them before local admission. Keep ordinary definition checks,
finite derivation rules and Proof policy intact. No new axioms, trust, pins,
syntax, imports, executable behavior or trace changes. Defer use in types
and expressions, parameters, defaults, inheritance, recursion and properties.
Limit the [audit](../../spec_coverage_audit.md#coverage-matrix) to declarations.

Extend [foundation_pin](../../../../crates/mizar-test/tests/foundation_pin/m_seq.rs)
with at most four families. Retain the [plain](../../../../tests/miz/pass/structures/pass_type_elaboration_struct_definition_basic_001.miz),
[projection](../../../../tests/miz/pass/structures/pass_proof_verification_struct_constructor_access_001.miz)
and [duplicate](../../../../tests/miz/fail/structures/fail_type_elaboration_struct_duplicate_member_001.miz)
cases.

1. Replay [FolSignature](https://github.com/aabaa/mizar-evo-formal/blob/cfb23d04134d42af10eafdcb9be5d31a91477a16/formal/fol/syntax.miz#L252-L259).
   Check all identities, fields, goals and local result. Refuse a swapped
   projection at Kernel and wrong policy at Proof.
2. Check renamed and reordered declarations with surrounding definitions,
   citation indices and a theorem. Reject an invalid neighbor or citation.
3. Check duplicate-member resolution and conflicting declarations. Checker
   must refuse mixed blocks, enclosing parameters or assumptions, inheritance,
   non-set, parameterized, defaulted, recursive and Property declarations.
4. Refuse structure use as a Mode or direct set. Reject mismatched source.

Require independent intent and TG review, planning and links before freeze.
Run fmt, Clippy, both policies, foundation, structure, verifier and affected
corpora. Replay both Formal drafts to first refusal. Require locked full
regression with solver and inventory evidence, specialist diff review and
combined independent integrity and final review.
