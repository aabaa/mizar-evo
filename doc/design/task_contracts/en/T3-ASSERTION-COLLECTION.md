# Task T3-ASSERTION-COLLECTION: preceding assertion collection boundary

Canonical language: English. [Japanese pointer](../ja/T3-ASSERTION-COLLECTION.md).
Owner: [mizar-checker plan](../../mizar-checker/en/00.crate_plan.md).
Consumer: mizar-proof assertion replay; tests: mizar-test module_imports.
Status: design and isolated characterization only; full tier, new boundary proposal.
Authority: [Owner T3](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7862933756),
[Formal counterpart](https://github.com/aabaa/mizar-evo-formal/issues/60#issuecomment-7862937773),
EN [20.4–6](../../../spec/en/20.algorithm_and_verification.md),
[16.5](../../../spec/en/16.theorems_and_proofs.md), and existing assertion tests.
Evidence: [S2 source analysis](https://github.com/aabaa/mizar-evo-formal/blob/8682a285aefabd64aff9c2d4c9080108366a5e30/docs/pilot-115-s2.md).
Owner invariants: [source sequent](../../mizar-checker/en/source_sequent.md).
## Localization

At original position 15728, a named goal walks a normal sibling suffix.
That lexical range includes position 12599, a quantified multi-citation assertion.
Its Structure argument is rejected by the assertion-specific head scan, although
that earlier assertion cannot become a replayed single-citation claim.
Direct selection at 12599 encounters the same argument in its own goal.
This is over-collection, separate from T2's typed-argument admission.
Sharing an input variable does not establish a proof dependency.

The collector also uses the range for mathematical module discovery.
Narrowing only the type scan leaves that second source of excess unresolved.
Whole-module name resolution and formation remain distinct from proof collection.
## Proposed boundary, requiring separate adoption

Retain the existing supported lexical suffix and replay order. Select original
expression roots for the goal, every selected citation occurrence, initializers,
writes and guards, and eligible earlier single-citation claims with their citations.
Use those roots consistently for assertion-specific operand checks and dependency
discovery; retain complete transitive checked declaration dependencies.
Do not infer relevance solely from variable spelling or selected citation modules.
References, visibility and lexical scope remain checked over the original source.
Keep owner-wide possible-write checks, loop barriers, frozen captures, old/new
logical versions, field owners and deterministic original-symbol slot mapping.
A replayed claim must be proved before use; skipped claims contribute no premise.
Unsupported or uncertain required roots fail closed. No source text deletion is
proposed as an implementation. No production change is authorized here.
## Isolated test intent and exit

Add current-behavior characterization to the existing module_imports harness
(cap eighteen variants). Establish the clean shared fixture before expanding.
Compare an unrelated Structure-bearing multi-citation predecessor with a set-only
replacement; separately select the Structure use directly and a quantified target.
Check skipped false predecessors independently and ensure they cannot prove a false
target. Corrupt a necessary write, an old-state claim and the cited producer;
keep collection, producer proof and selected proof outcomes separate.
Retain unresolved/private-name controls and rerun existing field, scope, claim,
write and quantified-citation tests. Characterization preserves today's excess;
it does not demonstrate the proposed narrower collector.

Independent soundness/test-intent review precedes test implementation; combined
read-only review covers the final diff and evidence. Run fmt, affected Clippy,
focused module_imports and lint-policy checks; apply normal verification cadence.
No coverage, trace, acceptance, Kernel, pin, TCB or execution-policy change.
Tracked four remain historical 1/4 with 31790 successful; auxiliary theorem and
original program-position proof success stay separate. Original-series hashes,
stage tallies, first stops and unmeasured scope belong in the external run record.
Stack on the updated #194 candidate; rebase after #194 merges.
