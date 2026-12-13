# Task TG-PIN: TG authority and primitive identity prerequisite
Canonical language: English. [Japanese pointer](../ja/TG-PIN.md).
Status: preparation complete; [exact Owner approval](https://github.com/aabaa/mizar-evo/issues/32#issuecomment-7681362312)
supersedes the pending decision below. This contract retains its documentation-only scope. Tier: full.
Owner: [mizar-resolve](../../mizar-resolve/en/00.crate_plan.md#task-index),
coordinating Foundation and Kernel review. Consumer: S-LOCAL; X-BASE retains
the separate Foundation source handoff. Depends on local R0 and the
[S-PKG interface](S-PKG.md), which supplies package identity, not TG authority.

## Authority and boundary

Apply [§3.4](../../../spec/en/03.type_system.md#34-built-in-types),
[§12.3](../../../spec/en/12.modules_and_namespaces.md#123-import-statements),
[§14.5.3](../../../spec/en/14.formulas.md#1453-set-membership) and the
[TG basis obligations](../../spec_32_tg_membership.md#evidence-and-limits).
The [S-LOCAL row](../../todo.md#ready-order) currently requires an implicit
core identity without an exact reviewed authority record (design gap).
The Owner released S-LOCAL freeze and local implementation; final acceptance
requires the approved exact authority and applicable X-BASE correspondence.

Prepare one Owner decision in the existing TG design document: identify the
exact reviewed specification/interface revision and source locations; bind
the designated primitive root, static object/set identities and object × set
signature to that authority. Identify the trusted TG basis, distinguish
trusted principles from derived results and list the checked hypotheses and
evidence required for the constructions actually used. Record missing items
as blockers, never as trusted defaults. Owner approval must identify the exact
record reviewed; a source URL, spelling, package key or design review alone
does not confer authority.

Keep the implicit language interface distinct from Base's Cargo package and
ordinary declarations. X-BASE still supplies its exact source, dependency,
declaration and compatibility pins under the
[existing handoff](../../todo.md#first-source-pairs-to-freeze). Do not make
TG-PIN depend on S-LOCAL or claim that either supplies Foundation proofs.

## Review matrix and exit

Documentation-only case cap: three inspection cases, with no new fixtures.
1. A complete proposed record identifies every authority input and its
   approval status; only an explicit Owner decision permits final S-LOCAL acceptance.
2. Missing, changed or incompatible authority blocks final S-LOCAL acceptance, even with
   identical spellings or a valid Cargo key. Re-review a changed pin.
3. Primitive qualification and fresh prelude aliases retain the same root;
   ordinary membership, signed/permuted aliases and refinements gain no TG
   authority from their spelling or shared root alone (§§9.9.2, 14.5.3).

Existing [core-context](../../../../tests/miz/pass/types/pass_type_elaboration_core_context_baseline_001.miz)
and [builtin-membership-gap](../../../../tests/miz/fail/types/fail_type_elaboration_builtin_membership_formula_gap_001.miz)
fixtures retain their stages and expectations; they establish no TG admission. No specification,
Rust, fixture, expectation, trace or coverage-status edits. No new axiom,
semantic API, proof acceptance, solver, import or publication authority.
S-LOCAL/S-IMPORT retain visibility; M-DEF/M-ROOT retain coherence and selection.
The coverage audit gains no implementation or proof credit.

Require independent contract review, dedicated TG/trust review and combined
final diff review. Run both policy lints, planning DAG/negative checks and
local links. This preparation exits with an Owner-reviewable proposal and an
explicit final-acceptance hold; TG-PIN remains pending until the exact pin is approved.
