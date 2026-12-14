# Source sequent checking

Canonical language: English. [Japanese companion](../ja/source_sequent.md).

`SourceSequentCheck` is an opaque immutable result of `check_source_sequent`.
Its borrowed source must retain the real-parser witness and current disk context
from edition-bound Frontend intake; structural lowering cannot supply it. The checker
revalidates the complete source symbol environment and consumes the whole
bounded definition/theorem structure. Only the processor's object, set and
membership identities are primitive. Competing roots and unsupported syntax
fail before constructing a result. No raw spelling can grant primitive meaning.

The result exposes source/module identity, resolved predicate/theorem symbols,
source ranges, scoped binding types and formula/term occurrence tables. Tables
use existing `FormulaKind`; all ids are local to this result. Quantification
includes explicit guards. Predicate expansion is a guarded iff. Citation
controls whether that expansion is an authorized premise. Consumers lower
only this immutable result and replay candidate data against it.

No proof is accepted. General root selection, imported definitions and Kernel
candidate authentication remain with their owning phases. Test families cover
the actual Base client, omitted inclusion, premise authorization and budget,
competition, typing, provenance, alpha renaming and determinism.

`check_module_references` separately consumes the entry module's original use
sites from `ModuleResolver`. Imported targets retain their declaring package
and module. Symbol anchors select the original predicate, theorem or Algorithm
header. Binary predicate formals follow
pattern order. Algorithm formals follow parameter order and obtain object/set
types from enclosing definition bindings. Duplicate formals, templates, complex
types and complex actual terms are outside this bounded profile. Bare actuals
must have an enclosing binding. Only set-to-object widening is allowed.
Arity and binding/type failures report `checker.arity` and
`checker.operand-type`. Unsupported application shapes report
`checker.unsupported-application`. Primitive membership uses its resolved core
identity. Citation checking authenticates the target declaration without
inspecting proof bodies. This reference check returns the same occurrence table
and supplies no proof, contract, body-validation or executable admission credit.
