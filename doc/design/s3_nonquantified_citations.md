# S3 · Multiple citations at a nonquantified checkpoint

Design and isolated measurements for [#30](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7859081218)
and [Formal #60](https://github.com/aabaa/mizar-evo-formal/issues/60#issuecomment-7859085790).
Adoption requires a separate Owner decision. No change to production, pins, TCB,
axioms, rules, acceptance or coverage. The unit is one selected assertion.
It gives no execution, loop, return or whole-Algorithm result.

## Proposed procedure

Scope follows [justification](../spec/en/16.theorems_and_proofs.md#165-proof-justification-by)
and [inline assertions](../spec/en/20.algorithm_and_verification.md#2042-inline-assertions).
Start with the [isolated checker](mizar-checker/en/source_sequent.md#local-definitions).

1. Select the unique complete statement by module and UTF-8 byte range in one
   locked graph. Keep the formula, grouping, binders and guards. Limit this
   experiment to a direct list on a named predicate (A), equality or disequality
   (B), or membership after a direct write (C). Keep singleton and absent
   justifications on their original routes. Leave quantified D5, compound goals,
   implicit transfer and executable staging alone.
2. Read the entire comma-separated list. Check references and operand types in
   the selected range. For **each occurrence**, including duplicates and unused
   extras, require one resolved reference, source spelling including qualifier,
   source range, original symbol and public visibility outside the caller.
   Permit a predicate or functor definition as a definition only, or an explicit
   theorem with no parameters, one unconditional body and no assumption.
   Fail closed on missing, ambiguous, hidden, implicit or wrong-role references.
3. Collect the original modules needed by the expressions, claims and citations
   under their own imports, choosing the least cited module as sequence source.
   Match every symbol and role to its declaration slot. Preserve order and
   multiplicity in the evidence. Only identical originals may share a slot.
   Visibility and presence in the replay prefix confer no premise.
4. Reuse the normal local suffix and lexical value versions. Include structure
   domains and complete transitions. Read RHS operands before replacing the
   destination. Keep both arms of a conditional assignment in **one disjunction**.
   Earlier single-citation claims must pass their own checks to contribute.
   Preserve the entire selected goal and its local steps, even an empty step
   list. In C also require the nearest write past intervening assertions to
   target the membership subject's binding, builtin `in`, and the set's
   original functor among the citations in either order.
5. Require Kernel replay of every prior declaration, including the proofs of
   unused cited theorems and the admission obligations of cited definitions.
   On a failure stop before checking the assertion. For any future adoption
   the Kernel must independently validate **all** occurrences against checked
   slots and roles before any search. Use only the listed laws and definitions
   with their guards and established local facts. Never add disjuncts separately.
   Require a proof of the complete goal and the ordinary release checks on
   the current snapshot before granting credit. The experiment ends at the
   existing Kernel boundary.

## Measured on #194

The unchanged collector and Proof's release entry point both stopped all 23
at `subset.source.unsupported_or_inconsistent`. The single-child
[reference read](../../crates/mizar-checker/src/source_sequent.rs#L4323-L4333)
precedes reference checks. The first S3 stop in file and test order is
at [14138](../../tests/s3/results.tsv#L2). No baseline assertion reached Kernel.

The [test collector](../../tests/s3/collector.rs.in) reuses #194 source ranges
in a separate function in a disposable archive. It admits the list for collection,
uses the contextual representation for all three groups, and retains the write
and head checks in C. The [probe](../../tests/s3/probe.rs) calls the original
[Kernel](../../crates/mizar-kernel/src/checker.rs#L5334-L5357) on the full
candidate and on the identical sequence stripped only of its final assertion
and local steps. Only a successful prefix permits attribution to the assertion.

| Original sites, in test order | Collected | Prefix passed | Assertion rejected | Proved | Assertion unreached |
|---|---:|---:|---:|---:|---:|
| A · 19 predicates | 9 | 9 | 9 | 0 | 10 |
| B · 2 equalities and 1 disequality | 1 | 1 | 1 | 0 | 2 |
| C · 1 membership | 1 | 1 | 1 | 0 | 0 |
| **23** | **11** | **11** | **11** | **0** | **12** |

The independent module reference check returned 1,245 references. All 87
citation occurrences resolved (44 predicates, 17 functors, 26 theorems).
Only 34 occurrences in 11 complete candidates reached checked prefixes.
No proof status is inferred for the other occurrences.

| First observed stop | UTF-8 byte starts in terms.miz |
|---|---|
| A operand check · `checker.operand-type` | 14138, 18341, 21507, 26066, 29300, 29591, 30247, 32834, 35194 |
| A declaration collection · `subset.source.unsupported_or_inconsistent` | 16939 |
| A selected assertion · `kernel.theorem.unproved` | 17865, 18263, 19074, 19189, 24313, 27214, 27810, 32736, 34831 |
| B operand check | 28721 |
| B selected assertion | 32665 |
| B eligibility · `checker.definition.citation` | 33180 (PilotTracksDef and PilotTargetDef are caller-local) |
| C selected assertion | 31953 |

**Interpretation.** The [multi-citation branch](../../crates/mizar-kernel/src/checker.rs#L5707-L5763)
requires a quantified goal after local replay. Every collected list has a
local step entry, even when empty, so none can fall through to the single-slot
path. This explains why success is unavailable. The exact internal return
line for each refusal was not instrumented. Operand checks include preceding
expressions, and the generic declaration error does not identify its root cause.
There is no estimate of proofs after a future change.

## Controls outside the 23

- At 18263, 32665 and 31953 reverse the pair or append the first occurrence.
  Reversal preserves the goal and steps. Duplicates retain different sites
  and the same original slot. All six prefixes pass and all six goals fail.
- In a small import, Exact alone proves the predicate. Adding Extra in either
  order or duplicating Exact reaches the assertion refusal. Omitting `by`
  stops collection. Extra alone and twice both fail with Exact still visible.
  An unresolved extra and an implicitly justified extra (both orders for the
  latter) stop collection. Change Extra's reflexivity to a false disequality.
  Both orders still collect but now **the prefix fails** before the checkpoint.
- At [31953](https://github.com/aabaa/mizar-evo-formal/blob/38eacaa5c5b0d0e5cd90549d68f90f17acc6055d/tests/parsing/subsettrans/terms.miz#L512-L526),
  PilotChosenDef alone reaches refusal. Two PilotSerialDef occurrences lack
  the set head. Changing only the subject or only the assignment destination
  from row to p stops collection.
- The state test derives the write IDs independently from the AST. Initially
  p holds s. The guarded join binds the new p to o or retains the initial p.
  That same p enters the RHS and the seventh argument of pilot_chosen.
  The row write supplies both the subject and last argument.
  The original RHS never reads row. A self-read variant uses the old read
  token on the RHS and the fresh assignment ID in both post-state positions.
  A subsequent reset creates a third value and moves both uses to it, retaining
  the first write. Both variants reach assertion refusal.

## Reproduction and evidence

- [Processor #194](https://github.com/aabaa/mizar-evo/commit/cc91e16f3d1763c7cc6a31c94e0a48940d32efcd)
  tree `1930ccd4c6728783d5913162a040ebbd4e8ee4c1`.
- [Formal #128 table](https://github.com/aabaa/mizar-evo-formal/blob/38eacaa5c5b0d0e5cd90549d68f90f17acc6055d/docs/pilot-115-stops.tsv)
  tree `878486b7010a9621962c23407bd82a89c144c450`. Select list rows with roots
  named, `=`, `<>` and `in`, matching the
  [#194 cross-check](https://github.com/aabaa/mizar-evo-formal/issues/60#issuecomment-7857933628).
  The [S2 table](https://github.com/aabaa/mizar-evo-formal/blob/8682a285aefabd64aff9c2d4c9080108366a5e30/docs/pilot-115-s2.tsv)
  (tree `751378087b5d12d5feffd727fd76a1d570873846`) arrived during the run.
  All 23 ranges, hashes, list spans, shapes and counts match its #194 selection.
  Exclude the 27 changed quantified sites. No #183 verdicts are used.
- Integrated #108 package, entry `tests.parsing.subsettrans.terms`.
  The runner checks the [fixed graph hash and source inventory](https://github.com/aabaa/mizar-evo-formal/blob/38eacaa5c5b0d0e5cd90549d68f90f17acc6055d/tests/parsing/subsettrans/comparison/pilot-115.py#L13-L56).
  Linux x86_64, Rust/Cargo 1.99.1, Python 3.12, edition 2026, offline dependencies.

From the processor checkout, with the Formal clone alongside it, run

```sh
git -C ../mizar-evo-formal fetch --no-tags origin 8682a285aefabd64aff9c2d4c9080108366a5e30
python3 tests/s3/run.py ../mizar-evo-formal /path/to/new-directory
```

The [runner](../../tests/s3/run.py) reads both Git objects and checks the
package, 115 source spans and [47 results](../../tests/s3/results.tsv).
Each trace hash covers the sorted-key JSON line without LF in scratch
`raw.jsonl`, including goal and local steps when collected. Ranges are half-open.
A numeric prefix is the count replayed successfully. A dash means unreached
or unavailable. Occurrences give byte starts, module and role, with zero-based
slots after collection. Stage prefixes and `membership/head` are probe labels.
The baseline release column always uses the original collector. All evidence
is local and unsigned.
