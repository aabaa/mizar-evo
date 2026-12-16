# Source Structure Semantics

> Canonical language: English. Japanese companion:
> [../ja/source_structure_semantics.md](../ja/source_structure_semantics.md).

This module owns Step 5C.2 and [fixed inheritance views](./00.crate_plan.md#task-index).
`check_source` extracts original syntax; `check` consumes syntax-free candidates with resolver-backed structure/member identities
and structurally authenticated source-local variable identities, checks
structure definitions, inheritance, constructors, selectors, field updates,
variables, and equality claims, and publishes immutable output. It stops at the
first source-order semantic diagnostic and rejects malformed or unauthenticated
payloads without publication.

Input records use private fields with constructor/getter accessors.  Source
member spellings are retained separately from resolver canonical spellings so
the checker can authenticate an exact resolver identity and origin even when a
structure-field projection's primary spelling comes from its result-type
token.

Variables in this exact slice are not `SymbolEnv` declarations. The producer
uses the private `step5c2/variable` local/FQN namespace, while the checker
requires the canonical module/spelling encoding, unique identity and spelling,
valid source range/order, declared type, and an exact declaration/reference
pair before it uses a variable type.

The only semantic diagnostic keys in this slice are
`structures.definition.duplicate_member` (resolve),
`structures.constructor.missing_field_argument`,
`structures.inherit.diamond_inconsistency`,
`structures.inherit.uncovered_base_member`,
`structures.inherit.unknown_source_member`, and
`structures.selector.unknown_field` (type check).  Exact identity is used for
all legacy types. The source producer retains complete applications in the existing
normalized type table, fixes identity/aggregate per complete edge before obligations,
and preserves source-order equals-selector implementations and explicit paths.
Properties do not select views. Abstract signatures provide no value equation;
concrete correspondence, guards and storage fixed points remain open Core obligations.
Incomplete construction/forgetting, implicit changing views and extends-set refuse.
General Property admission, defaults, proof search and overload resolution remain outside.
Local/quantified bindings retain their syntax scope; only atomic equality restrictions become premises. Receiver and preceding constructor fields instantiate dependent member guards in declaration order. Parameterized concrete Property implementations, including inherited implementations, refuse pending instance-bound general Property admission. The private source intake shares this module owner.

For [local definitions](source_sequent.md#local-definitions), `check_local_declaration` retains the selected declaration after its transitive field dependencies from the validated module. Only the selected block supplies local bindings. It uses the local identifier rules and compares every exposed parameter to its scoped binding in order. Later uses and implementations supply no evidence.

Abstract signature correspondence checks an arbitrary possible result under its declared child guard; it does not evaluate an abstract selector. Source-written universal equality restrictions become claim premises, and cannot establish uniqueness over a broad structure guard.

## Public Enum Policy

| Public enum | Compatibility policy |
|---|---|
| `SourceStructureType` | `#[non_exhaustive]`; callers tolerate later type forms. |
| `SourceStructureMemberKind` | `#[non_exhaustive]`; callers tolerate later member roles. |
| `SourceStructureInheritanceParent` | `#[non_exhaustive]`; callers tolerate later parent roots. |
| `SourceStructureTerm` | `#[non_exhaustive]`; callers tolerate later term forms. |
| `SourceStructureViewOperation` | `#[non_exhaustive]`; qua, outer forgetting, storage and implicit widening remain distinct. |
| `SourceStructureDiagnosticPhase` | `#[non_exhaustive]`; callers tolerate later phases. |
| `SourceStructurePayloadError` | `#[non_exhaustive]`; callers tolerate later payload failures. |

No exhaustive public enum exceptions are owned by this module.
