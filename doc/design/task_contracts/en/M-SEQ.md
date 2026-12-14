# Task M-SEQ: Lower the local subset sequent

Canonical language: English. [Japanese pointer](../ja/M-SEQ.md).
Full tier; primary owner [mizar-vc](../../mizar-vc/en/00.crate_plan.md).
Checker and Core produce semantics; ATP consumes the authorized sequent.
Authority: [M-SEQ row](../../todo.md#ready-order), approved X-BASE 2026,
[EN9 §§9.1, 9.8–9.9](../../../spec/en/09.predicates.md), [EN14](../../../spec/en/14.formulas.md),
[EN16 §16.5](../../../spec/en/16.theorems_and_proofs.md#165-proof-justification-by),
[EN21 §21.7.2](../../../spec/en/21.source_code_annotation_and_atp.md#2172-problem-translation-pipeline-translator).

## Boundary

Consume the actual pinned `tests/fixtures/x-base2026/foundation/src/subset.miz`
with the local quantified `SubsetTrans` client in its Base package/module.
Reuse edition-bound Frontend intake and processor-owned core identities;
never infer primitive meaning from a user spelling or a package label.
This bounded profile requires unique primitive membership and one completed
binary predicate definition. Refuse competing roots, unsupported imports,
redefinitions, aliases and nonprimitive types before ATP until M-ROOT.
The predicate is a guarded equivalence, with distinct static set/object
bindings and ordered positive membership atoms. The closed quantified theorem
retains its condition and exact cited definition. No ambient facts enter.

Checker checks complete source structure, scopes, static types, declaration
identity, source occurrences and citation. Core receives immutable checked
semantics rather than syntax; it emits a real definition, quantified theorem
and pending proof obligation. Existing VC generation emits the full sequent.
ATP replays Core and VC against the checked source, maps every authorized
formula and occurrence and applies the complete premise budget before search.
A raw Vampire candidate is untrusted search evidence. M1a Kernel authentication,
M1b imports, broader root selection and proof acceptance remain deferred.

New processor APIs are justified only by the authenticated cross-crate handoff;
no new mathematical name or symbol, dependency, proof policy or pin is added.
Keep M-VIEW files disjoint. Owner modules document durable API invariants;
this contract owns only scope, orchestration and acceptance.

## Test matrix (eight families maximum)

1. Actual pinned source plus local quantified transitivity reaches genuine
   Checker/Core/VC/ATP; assert guarded iff, scopes, ordered operands,
   occurrence sources, signed formula roles and exact authorized premise set.
2. Delete only the second inclusion, retaining all binders and citation: same well-formed path reaches actual solver non-proof.
3. Missing/wrong citation cannot add the definition or any ambient theorem.
4. Effective premise cap below complete authorized set gives existing E0321 with zero launches; at-cap retains all. Forged extra premise fails replay.
5. Competing membership/predicate declarations and unsupported imports refuse
   before ATP, without fallback to the primitive or a convenient root.
6. Reversed membership/static object-set operand corruption refuses Checker.
7. Source, occurrence, root, operand, sign, binder and dependency mutations
   fail correspondence, including mutations retaining the printed formula.
8. Renamed bound variables and harmless layout preserve valid semantics;
   repeated lowering/translation is deterministic, foreign substitution refused.

Establish the shared real-source Frontend fixture before other cases.
Required reviews: independent intent and dedicated soundness before freeze;
combined actual-diff/sufficiency/consistency/volume/final-evidence review and
specialist actual trust-boundary recheck. Verify fmt, affected and workspace
Clippy, both lint policies, focused source/solver controls, and unfiltered
full regression in a dedicated target under `/tmp/mizar-full-test.lock`.
Preserve baseline identities, ignored cases and genuine solver controls. Record evidence outside doc; publish branch and PR after checks and review.
