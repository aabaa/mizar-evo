# Source sequent lowering

Canonical language: English. [Japanese companion](../ja/source_sequent.md).

`lower_source_sequent` consumes the immutable checker result and translates
its scoped variables, source occurrences and checked formula edges into real
Core tables. It preserves primitive identity, typed guards, the definitional
iff, the closed quantified theorem, its exact citation and source map.
Root provenance binds the complete captured source context, including raw-input
maps, so unchanged printed formulas do not erase source identity changes.
Imported occurrences use the local citation as their Core anchor. Their
provenance retains the declaring symbol and original source range, and the
definition root binds the producer context separately from the theorem.
The theorem has a pending automatic proof and a theorem obligation, never
an accepted status. Only a cited definition enters the obligation context.
Existing VC generation consumes this ordinary Core graph. ATP must replay
this lowering and VC generation before assembling a solver problem; matching
printed formulas alone do not authenticate source or context.

The module also re-exports the immutable [local definition sequence](../../mizar-checker/en/source_sequent.md#local-definitions) and its item, expression and proof step types for direct native Kernel checking. This handoff generates no ATP premises.
