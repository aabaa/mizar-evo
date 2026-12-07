# Task STRUCT-RECURSIVE-FORMATION: Recursive structure admission

Canonical language: English; [Japanese companion](../ja/STRUCT-RECURSIVE-FORMATION.md).
Status: owner-approved policy; detailed admission contract to freeze at the genuine owner dispatch.
Owner: [mizar-checker](../../mizar-checker/en/00.crate_plan.md); Resolver, Core, Proof, Artifact, Test and Formal consumers as applicable.
Authority: §§5.2, 5.6, 17.3.4, 20.7.2 and 20.9.5.

## Scope

Permit justified recursive field-type dependencies without imposing a universal finite-value or termination condition. Retain the acyclic inheritance rule, value semantics and existing mandatory inhabitation/definition-introduction obligations. Users define and prove any required finite/well-founded refinements and termination of their constructing algorithms. No source references, physical liveness, new declaration grammar, automatic induction or global termination analysis.

## Owner dispatch and acceptance

- Audit existing recursive name/type resolution and constructor-witness admission, including dependencies through mode/attribute normalization, templates and inheritance. Preserve visibility/item order; no new forward-reference syntax is authorized. Identify supported cases and genuinely missing producers; do not reopen frozen Step 5C.2 results.
- Establish a justified mathematical interpretation and non-circular introduction/witness route before admitting each recursive family. Reuse [DEF-INTRODUCTION-ORDER](./DEF-INTRODUCTION-ORDER.md) and the existing constructor/inhabitation owners. A repeated unresolved obligation is not evidence. In particular, a generic Option-like constructor with a mathematical empty case does not by itself bypass the current template-actual inhabitation gate. Resolve the admission interaction explicitly before claiming support; do not use a pending type, its own axioms or an assumed witness to justify itself. No new unconditional existence, sethood or induction axiom.
- Check real source cases: ordinary nonrecursive control; justified terminating-base recursion through a suitable library type if supported; direct/mutual recursion with no independent witness fails at value introduction; circular, hidden, pending or later evidence cannot confer acceptance. Include indirect dependencies and applicable template cases. An unsupported declaration/use must not mint accepted facts or artifacts. Preserve authenticated proof prerequisites and the independent Formal model.
- For Algorithm execution reuse normal typing, initialization, partial correctness and termination rules. The runtime constructs from established values and refuses unsupported representations; no special whole-type finite-depth or termination analysis. Exercise actual recursive-value producers only when ready; retain §20.9.5 value-preserving updates and physical ownership DAG. Runtime representation/evidence checks remain with existing MVM tasks.

No new global gate, implementation order override, or separate runtime work family. Freeze the concrete supported cases and proof/admission route at dispatch; unresolved semantic design is not implementation or proof credit.
