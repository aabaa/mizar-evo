# Read your first proof · Subset transitivity

[Open the six-line source](https://github.com/aabaa/mizar-evo-mml/blob/817e661c0478ba2f7213c3c38c155d8c092fe233/mathematics/set_theory/inclusion/subset_trans.miz) · [Verification report](https://github.com/aabaa/mizar-evo-mml/blob/817e661c0478ba2f7213c3c38c155d8c092fe233/reports/inclusion.md) · [日本語](../ja/README.md)

If every element of X belongs to Y, and every element of Y belongs to Z, why does every element of X belong to Z?

## Follow the source

1. `import base.subset` brings the subset definition into scope. The notation `X c= Y` means that X is a subset of Y. Equality is allowed.
2. `theorem SubsetTrans` gives the claim a name. The phrase `for X, Y, Z being set` introduces three arbitrary sets.
3. After `st`, the two premises are joined by `&`. After `holds`, the goal is `X c= Z`.
4. `by SubsetDef` cites the definition. To see why it suffices, choose any element of X. The first premise puts it in Y and the second puts it in Z.

## Try removing a premise

Drop `Y c= Z`. Can the first premise alone establish the goal?

<details>
<summary>Show a counterexample</summary>

Take X = Y = {∅} and Z = ∅. The empty set belongs to X and Y but does not belong to Z. Thus X is a subset of Y and is not a subset of Z.

</details>

## What was verified

The linked MML pilot reports strict imported verification of this theorem with independent LRAT evidence. With the second premise removed, Vampire reported `CounterSatisfiable`. The report identifies the processor and dependencies used. This reading exercise needs no local installation.

[Theorems and proofs](../../spec/en/16.theorems_and_proofs.md) · [Documentation](../../README.md)
