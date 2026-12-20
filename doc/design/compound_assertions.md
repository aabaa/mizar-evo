# S4 — Whole compound goals at an Algorithm checkpoint

[Owner scope](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7859081218) · [Formal handoff](https://github.com/aabaa/mizar-evo-formal/issues/60#issuecomment-7859085790) · [First stops by site](../../tests/subsettrans/compound.tsv)

**Five of 32 goals reached selected proof in isolation. All five were unproved.**
The [#194 collector](../../crates/mizar-checker/src/source_sequent.rs#L4155-L4162) looks through parentheses to classify a goal,
then asks for a built-in atom on the original formula unless the root is quantified or named.
All 32 returned `subset.source.unsupported_or_inconsistent` before citation inspection.
The `shape` attribution follows from that dispatch and the observed roots. No product change is proposed for landing here.

## Conversion and citation resolution

1. Under [§20.4.2](../spec/en/20.algorithm_and_verification.md#2042-inline-assertions), select one complete assertion in its owner by half-open byte range.
   Keep the original FormulaExpression, including grouping, separate from the root used for dispatch.
   Check paired delimiters, recurse on both ordered operands of binary nodes and the entire operand of `not`,
   and preserve quantifier kind, binder identity and scope per [§14](../spec/en/14.formulas.md#146-precedence-and-associativity).
   For example, at [line 532](https://github.com/aabaa/mizar-evo-formal/blob/38eacaa5c5b0d0e5cd90549d68f90f17acc6055d/tests/parsing/subsettrans/terms.miz#L532)
   the parenthesized goal is an Iff with an Or on the right. Neither alternative becomes a premise.
2. The [scratch changes](../../tests/subsettrans/compound.patch) first exercise the complete reader with occurrence offsets as opaque leaves.
   Discard this syntax trace. Only the checked read can supply a candidate.
   Share #194's isolated current-value path. Check possible writes through the enclosing loop, reject ambiguous bindings,
   retain the set-operand restriction and validate Structure field ownership. Reuse one value per binding and wrap
   the whole result in the required domain guards. Assume no sibling claim, path condition or assignment equation.
   This deliberately loses context that could matter to a proof.
3. Parse the entire [`by` list](../spec/en/16.theorems_and_proofs.md#165-proof-justification-by) with the existing separator checks.
   After reference and type checks, require each occurrence to resolve uniquely to a public imported explicit theorem.
   This conservative experiment keeps #194's predicate exception confined to quantified goals.
   Stop on the first ineligible occurrence, even after useful ones. Retain source order, duplicates, qualifiers,
   original declarations and slots. Stage dependencies as in #194. Read the original formula with those resolved slots.
   Without `by`, stop at `s4.no-producer` after reference checks. The [sequence](../../crates/mizar-checker/src/source_sequent.rs#L2006-L2018)
   requires a first slot. Never invent a citation or treat the goal as an assumption.
4. [Release checking](../../crates/mizar-proof/src/status.rs#L91-L140) recollects the candidate.
   Mark entry to [selected proof](../../crates/mizar-kernel/src/checker.rs#L5334-L5356) only after every declaration passes.
   A damaged producer can return the same error earlier. Preserve the [Kernel restriction](../../crates/mizar-kernel/src/checker.rs#L5742-L5748)
   to quantified goals for multiple citations. Neither a new matcher nor a change in search budget is tested.

## Limit per complete problem

The isolated collector on #194 (`cc91e16f`) admits at most **32 outer compound formulas per assertion**.
This experimental limit is independent of the number of corpus sites. In step 3, count each eligible
theorem occurrence in citation order using its resolved declaration, then the positive assertion conclusion.
Look through grouping only. An outer `&`, `or`, `implies`, `iff` or `not` costs one, including duplicates
and aliases. Atomic and quantified roots cost zero even with compound bodies. Predicate or functor
references, uncited declarations, nested nodes, generated guards and proof instantiations cost nothing.

Count on source formulas before staging or lowering, without normalization or deduplication.
Refuse the entire collection with `s4.compound-limit` on the first debit from zero (root 33).
Never wrap, truncate a list or return a partial candidate. Release recollection repeats the same check.
For example, 32 compound citations interleaved with universal theorems fit with a universal goal.
With a compound goal only 31 such citations fit. The later multiple-citation restriction still applies.

## Paired observations

The [Formal classification](https://github.com/aabaa/mizar-evo-formal/blob/38eacaa5c5b0d0e5cd90549d68f90f17acc6055d/docs/pilot-115-stops.tsv) supplies positions only.
Use the edition 2026 integrated #125 package with 388 parsing items. The baseline collected zero.
The isolated syntax trace covered 21 And, six Implies, two Or, one Iff and two Not roots.

| Trial in run order | Type stop | Citation stop | No producer | Collected | Prerequisites passed | Selected refused | Proved |
|---|---:|---:|---:|---:|---:|---:|---:|
| Single (9) | 3 | 1 | 0 | 5 | 5 | 5 | 0 |
| Multiple (19) | 7 | 12 | 0 | 0 | 0 | 0 | 0 |
| Uncited (4) | 0 | 0 | 4 | 0 | 0 | 0 | 0 |

All 27 collection stops leave both proof stages unreached. The ten operand stops concern `pilot_provider_match` (4),
`pilot_client_match` (3) and `pilot_term_table` (3). The 13 first ineligible references are seven functors and six predicates.
At line 365 two theorem references precede the rejected predicate. No original list reached the Kernel's multiple-citation check.
The five refusals at lines 368, 424, 510, 541 and 562 establish no estimate for a richer context or an integrated verifier.

## Reproduction

Run `python3 tests/subsettrans/compound.py ../mizar-evo-formal ../s4-focused --focused` for the
isolated boundary and checked connective tests alone. They use fresh Algorithm assertions and imported
theorems, check collection separately from proof, and leave the historical comparison below untouched.

From this repository with both commits available, Python 3.12, GNU patch, tar and offline Cargo dependencies, run
`python3 tests/subsettrans/compound.py ../mizar-evo-formal ../s4-new`.
The [runner](../../tests/subsettrans/compound.py) archives both fixed revisions into a new directory, verifies the package and 115 statement identities,
then checks each site separately on one graph per build. Compare `base.log`, `trial.log` and `observed.tsv`.
Each trial digest covers its complete stdout block from the site header through the final newline, including both reads on release.
A dash means unreached. Slot indices are zero-based.

Reuse [R4](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7858468760)'s
`local_proposition_reuse_checks_citations_before_the_terminal_goal` for [#192](https://github.com/aabaa/mizar-evo/pull/192)
and [#196](https://github.com/aabaa/mizar-evo/pull/196). Both local and imported theorem routes passed on a separate #194 copy.
The nine additional Algorithm controls isolate grouping, producer damage, occurrence order, duplicates, role and absence.
An exact Or instance passes. Regrouping it fails after prerequisites. Damaging the theorem fails before selected proof.
Three eligible pairs stop at the multiple-citation restriction. The two ineligible pairs and the uncited case stop in collection.
No matcher cost, strict execution, independent R, P ⇒ R or acceptance credit follows.
