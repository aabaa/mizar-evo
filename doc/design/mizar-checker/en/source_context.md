# mizar-checker: Source and Binding Context Projection

> Canonical language: English. Japanese companion:
> [../ja/source_context.md](../ja/source_context.md).

## Purpose And Authority

`source_context` implements the Task 248 source/binding-context producer frozen
in [`00.crate_plan.md`](./00.crate_plan.md). Profile A's authority is limited
to Chapters 04 §4.3 and §4.6, 11 §11.2, 12 §12.3 and §12.7, and 15 §15.10.
Profile B additionally uses Chapters 04 §§4.2/4.6, 09
§§9.1/9.3--9.5/9.9.3--9.9.5, and 18 §§18.2.1/18.2.6/18.6 plus Appendix A.
Profile C uses Chapters 04 §§4.2/4.6 and 07 §§7.4.1/7.8.2/7.10; Chapter 16
§§16.6/16.7 supplies the negative boundary for deferred correctness,
obligation, and proof semantics.
The module preserves source-item order, resolver shell provenance, distinct
reserve and definition-parameter identities, local shadowing, and checker
context links.

## Predicate layout extraction

The existing runner two-parameter extractor uses actual root/block/parameter/token
ranges, checks owned child envelopes and required word separators, and preserves
shell/site authentication, callback errors and scope. These word boundaries include
the definition header and first let. It owns only the two leading parameters:
excluded guard/pattern/body/proof descendants
remain unconsumed. Full fixed-family/raw authentication belongs to the
[Predicate source owner](./source_predicate_definition.md#layout-and-source-responsibility).
The original offset profiles below retain their historical fixture meaning.

## Boundary

The generic `build` input is a syntax-free projection; the separate original-source theorem transaction below consumes a neutral resolved arena. Opaque `DeclarationShellId` values
must come from the resolver's real `DeclarationShellSet`; checker production
neither constructs shell identities nor imports `mizar-syntax`. Checker-only
tests may use the existing `mizar-syntax` dev-dependency and resolver collector
to obtain opaque real shell ids. `mizar-test` owns the
bounded `SurfaceAst` walk and supplies source ranges, typed sites, lexical
scope, source order, and resolver-shaped `LocalTermBinding` provenance.

The generic Task-248 input admits only the two named real-consumer profiles and the implemented
Task-248P Profile C frozen in this document. Profile A is the implemented
module-level `reserve x for set;`
followed by one `definition` block with one local `set` parameter named `x`.
Profile B is the separately frozen one-normal-definition-block/two-parameter
extension below. Profile C is one property-implementation shell with one
normal parameter or the zero-binding recovered-incomplete branch; it has no
runner consumer before Task 264. The Vec-based input and table shapes preserve order, but no
other cardinality or role combination is accepted. Additional reserve items,
including canonical distinct-name multiple-reserve input, are valid language
shapes but are rejected as `UnsupportedTaskShape` because they are outside
these exact profiles. Only the replacement or duplicate rule for re-reserving
the same identifier is undefined by the cited canonical specification; that
nonblocking `spec_gap` requires later human-reviewed authority before it can
gain meaning.

The module does not normalize types, resolve use sites, evaluate RHS terms,
build facts or obligations, verify formulas/proofs, or implement Tasks 249+
or 269+. Steps 6/7 remain deferred.

## Projection Model

- `SourceBindingContextInput` carries source/module identity, the module typed
  site, ordered item shells, and ordered binding sites.
- Complete construction produces checker-owned source-item and declaration
  tables, one `BindingEnv`, exact binding-to-local-context links, and one
  immutable `SourceBindingContextHandoff` that owns its local-context table.
- `TypedAst` installs the handoff only when source/module identity, the entire
  local-context table, item/declaration sites, context links, and the module
  root owner agree. `ResolvedTypedAst` can only clone that installed handoff.
- Reserve and local parameter bindings retain distinct checker ids; the local
  row records the module reserve as its structural shadow predecessor.

## Validation, Recovery, And Atomicity

Private item, declaration and link tables share snapshot storage with copy-on-write
construction. Their size accessors are runtime functions; row shapes and all
installation checks below remain unchanged.

Validation rejects missing/duplicate/reordered rows, stale ordinals, source,
module or range mismatches, invalid parent/context/site links, unsupported
visibility, stale local provenance, wrong roles, duplicate local binders, and
partial payloads before publishing a complete handoff. Implemented Profile A
also requires both items to be top level and the definition parameter to have
the reserve spelling, so the structural shadow link cannot disappear. Frozen
Profile B requires one top-level definition item, two distinct same-scope
parameter spellings, and no shadow link.

A recovered definition shell is supported only when it claims no binding. The
producer then returns `SourceBindingContextIncomplete` with an empty recovered
context and one deterministic internal diagnostic. A recovered shell with a
binding is rejected. Incomplete or inconsistent data never installs any
source-context table in `TypedAst` or `ResolvedTypedAst`.

This recovery rule belongs to Profile A and the separately frozen Profile C.
Profile B is normal-only: one
recovered definition item, either recovered parameter, or any partial
two-parameter payload is rejected and never publishes an incomplete
Profile-B handoff. Profile C accepts only one recovered property shell with
zero bindings and never fabricates its parameter.

## Determinism And Coverage

Dense ids follow validated source order. Identical input yields equal tables
and byte-identical nonempty debug text; reordered input is rejected rather than
sorted. The legacy `TypedAst` path with no source-context handoff retains an
exact full-string debug oracle.

The implemented Profile-A fixture
`pass_type_elaboration_source_binding_context_shadowing_001.miz` traverses the
frontend, resolver shells, producer, `TypedAst`, and `ResolvedTypedAst`. Its
runner test reconstructs corruption inputs only from those real opaque shell
ids, covers the frozen corruption/recovery/atomicity matrix, and keeps every
later type, fact, obligation, formula, statement, and proof payload empty.

## Public Enum Policy

| Public enum | Compatibility policy |
|---|---|
| `SourceItemRole` | `#[non_exhaustive]`; callers must tolerate later source-item roles. |
| `SourceItemVisibility` | `#[non_exhaustive]`; Task 248 accepts only `Unspecified`. |
| `SourceItemRecovery` | `#[non_exhaustive]`; callers must handle later recovery states. |
| `SourceBindingContextOwner` | `#[non_exhaustive]`; callers must tolerate later owner forms. |
| `SourceBindingSiteRole` | `#[non_exhaustive]`; callers must tolerate later binding roles. |
| `SourceBindingContextBuild` | `#[non_exhaustive]`; callers must distinguish complete and incomplete results. |
| `SourceContextError` | `#[non_exhaustive]`; callers must not exhaustively match validation failures. |

No exhaustive public enum exceptions are owned by this module.

## Task 248 Classification

| Class | Result |
|---|---|
| `test_gap` | Closed for Profile A; the frozen Profile-B focused Rust matrix remains open until the separate implementation. Broader canonical shapes remain with MC-G011/MC-G016. |
| `source_drift` | Repaired for Profile A; the closed profile gate and missing private Profile-B extractor remain bounded until the separate implementation. |
| `design_drift` | The Profile-B contract is synchronized here and in paired audits, plans, todos, and harness records. |
| `boundary_violation` | No current violation; shell fabrication and syntax imports are forbidden. |
| `spec_gap` | Only same-identifier re-reservation replacement/duplicate semantics remain undefined; this nonblocking gap does not authorize implementation. |
| `repo_metadata_conflict` | None observed. |

## Task 258A Downstream Exclusion

Task 258A reuses the Task-248 binding/context model as authority, but the
current exact `SourceBindingContextHandoff` profiles do not admit a
reserve-plus-theorem source transaction. The statement producer therefore
receives the Task-48-derived `BindingEnv` directly and must not fabricate,
extend, or install a Task-248 handoff. Task 258A owns its one theorem
visibility row in `source_statement`; this module retains its existing
tables, profiles, API, tests, counts, and hashes unchanged.

The later typed owner is exclusive. Production can only construct Task 248
first, after which Task 258A fails with
`TypedAstError::InvalidSourceStatement`; there is no Task-248
post-construction installer and this task adds none. The reverse logical
attempt is checker-test-only through
`with_source_context_for_test`, which executes the same validation and fails
with `TypedAstError::InvalidSourceContext`. Final assembly rejects
coexistence prepared only through `inject_source_statement_for_test` with
`ResolvedTypedAstError::InvalidSourceStatement`. Tests cover the production
direction, named reverse test seam, final rejection, byte-identical rollback,
and valid single-owner replay.

## Task 248 Two-Parameter Profile-Extension Frozen Contract

### Authority And Dependency Purpose

This section is the documentation prerequisite for the lower-stage extension
required by Checker Task 259. Canonical authority is:

- Chapter 4 Sections 4.2 and 4.6: a declaration creates a binding identity;
  same-scope redeclaration is rejected while only an inner binding may shadow
  an outer binding;
- Chapter 9 Sections 9.1 and 9.3--9.5: predicates have ordered typed
  parameters, definition-local assumptions, definiens, and correctness
  properties;
- Chapter 9 Sections 9.9.3--9.9.5: parameter types and guards constrain later
  logical meaning without granting this lower producer proof semantics;
- Chapter 18 Sections 18.2.1, 18.2.6, and 18.6: leading `let` declarations are
  ordered definition-block parameters whose scope is shared by the block; and
- Appendix A plus the existing parser/resolver fixtures: the concrete
  `DefinitionParameter` and `DefinitionBlock` shapes and the opaque real
  declaration-shell identity.

This authority is sufficient to preserve two ordered, separately written
definition-parameter identities in one scope. It does not authorize predicate
meaning, guard composition, property proof, type normalization, use-site
resolution, or any same-scope duplicate behavior beyond rejection. No human
semantic decision is required for this bounded transport.

Fresh inventory classifies the missing contract as `design_drift`, the
closed current profile gate and missing private extractor as bounded
`source_drift`, and the absent focused Rust matrix as `test_gap`. There is no
blocking `spec_gap`, `source_undocumented_behavior`,
`test_expectation_drift`, current `boundary_violation`, or
`repo_metadata_conflict`. A Task-259-private `BindingEnv` or private
`BindingId` reconstruction would be a `boundary_violation`; therefore this
extension is a separate Task-248 documentation task and a later separate
Task-248 implementation task.

### Exact Task-259 Consumer

The original Profile-B consumer is the 165-byte, final-LF Task-259 source frozen
in [`source_predicate_definition.md`](./source_predicate_definition.md), with
SHA-256
`91bdb5f51c0ea5f07bdd831700cb9803f2aa57e005921c7e4e1798ecbbf2bd9f`.
Task 259 owns exact-source selection and the full 71-row/root-70 normal AST.
Task 248 consumes only its direct lower slice:

| Surface row | Range | Task-248 meaning |
| ---: | --- | --- |
| `DefinitionBlockItem` 67 | `0..164` | sole top-level source item and real resolver shell 0 |
| `DefinitionParameter` 41 | `13..26` | parameter 0, `let x be set;` |
| identifier `x` | `17..18` | declaration range for binding 0 |
| type expression `set` | `22..25` | written type range for binding 0 |
| `DefinitionParameter` 45 | `29..42` | parameter 1, `let y be set;` |
| identifier `y` | `33..34` | declaration range for binding 1 |
| type expression `set` | `38..41` | written type range for binding 1 |

The real `DeclarationShellSet` supplies shell 0, ordinal 0,
`DeclarationShellKind::DefinitionBlock`, node 67, module/source/range,
normal recovery, no parent, and unspecified visibility. The resolver has no
parameter shells and its predicate projection has empty parameter/binder
collections and no syntactic arity. The private runner therefore derives
`LocalTermBinding` values only from the exact direct parameter syntax,
shell-derived scope `[0]`, source ordinals `0/1`, and declaration ranges. It
does not claim that the resolver predicate projection supplied either
parameter.

Task 260 is the second exact Profile-B consumer. Its 262-byte/final-LF source,
108-row/root-107 Surface profile, and definition-block shell 0 at node/range
`104/0..261` are frozen in
[`source_functor_definition.md`](./source_functor_definition.md). It reuses the
same public Task-248 producer contract and exact parameter slices
`65/13..26` and `69/29..42`, but the private Task-259 runner helper is not a
general Profile-B factory: it authenticates the 165-byte Task-259 source and
`0..164` owner. The new Task-260 route therefore constructs and validates its
own exact `SourceBindingContextInput` from the authenticated Task-260 Surface
rows and resolver shell. Task 260 does not modify or generalize the existing
Task-259 helper, and this addendum changes no Task-248 public ABI, debug bytes,
checker tests, or source-context test count.

### Profile Preservation And Closed Admission

Profile A remains byte-for-byte behaviorally unchanged:

- exactly two top-level items, reserve then definition block;
- one reserve binding and, for a normal definition, one same-spelling local
  definition parameter with the existing structural shadow link;
- the existing recovered-definition-with-zero-bindings
  `SourceBindingContextIncomplete` result and diagnostic; and
- the current real fixture, active route, Task-249 co-installation, public
  errors, debug header, tables, counts, and semantics.

Profile B admits exactly:

- one normal top-level `DefinitionBlock` item, shell ordinal 0, no parent,
  unspecified visibility, lexical scope `[0]`, and no reserve item;
- two normal ordered `DefinitionParameter` rows owned by that shell, with
  source ordinals and resolver-local visible-after ordinals `0` and `1`;
- two nonempty distinct spellings in the syntax-free checker input, distinct
  declaration/type ranges and typed sites, the same module/source/shell/scope,
  and no same-scope duplicate; and
- no recovered item or binding, no third parameter, no additional source
  item, no reserve/definition hybrid, and no partial payload.

The public checker validates identities and structural consistency without
knowing literal source text or builtin type names. The private real-source
extractor additionally requires literal `x`, then `y`, and two bare
unattributed builtin `set` type expressions at the exact ranges above.
Unsupported cardinality/role combinations continue to fail as
`UnsupportedTaskShape`; existing more-specific validation errors still win
when generic corruption is detected first. `MissingRequiredShadow` applies
only to normal Profile A. Profile B never fabricates a shadow.

### Existing Syntax-Free ABI And Exact Tables

The implementation adds no public type, enum variant, error variant, method,
field, trait implementation, or crate dependency. It only broadens
`SourceBindingContextProducer::build`'s closed profile discriminator while
retaining the existing syntax-free:

```rust
SourceBindingContextInput
SourceItemInput
SourceBindingSiteInput
SourceBindingContextBuild
SourceBindingContextProjection
SourceBindingContextHandoff
```

For Profile B, source order produces exactly:

- one `SourceItemId(0)` for definition shell 0, with binding/local context 1,
  predecessor `None`, and the caller-supplied definition site;
- two `SourceDeclarationId`s and two `BindingId`s in `x`, `y` order;
- declaration predecessor links `None`, then declaration 0, but
  `shadowed_binding = None` for both rows;
- two active `BindingKind::DefinitionParameter` rows with
  `BinderIdentity::ResolverLocal { scope: [0], ordinal: 0/1,
  declaration_range: 17..18/33..34 }`,
  `BindingTypeSite::Source(22..25/38..41)`, empty captures, and owner context
  1;
- binding context 0 owned by the module with no bindings, and context 1 owned
  by definition shell 0 with parent 0, bindings and visible bindings `[0,1]`,
  lexical scope `[0]`, and normal recovery;
- local context 0 owned by the caller-supplied module site and empty, and local
  context 1 owned by the caller-supplied definition site, parent 0, with the
  two caller-supplied parameter sites and no facts or assumptions; and
- two context links: module context 0 to local context 0/item `None`, then
  definition context 1 to local context 1/item 0.

Thus the item/declaration/binding/binding-context/local-context/context-link/
diagnostic cardinalities are exactly `1/2/2/2/2/2/0`. The existing
`source-binding-context-debug-v1` header and row grammar remain unchanged.
Equal inputs produce equal handoffs and byte-identical debug output.

### Private Runner Extractor

The matching implementation adds this runner-private, dormant lower helper:

```rust
pub(in crate::runner) struct SourceTwoParameterDefinitionContextSites {
    pub module: TypedSiteRef,
    pub definition: TypedSiteRef,
    pub parameters: [TypedSiteRef; 2],
}

pub(in crate::runner) fn source_two_parameter_definition_context_projection(
    ast: &SurfaceAst,
    module: ModuleId,
    shells: &DeclarationShellSet,
    symbols: &SymbolEnv,
    definition_node: SurfaceNodeId,
    nodes: &TypedArena,
    sites: SourceTwoParameterDefinitionContextSites,
) -> Result<SourceBindingContextProjection, String>;
```

The Task-259 caller remains responsible for exact source selection, full
AST/resolver authentication, typed-arena allocation, and supplying four
distinct sites from that single shared arena. The helper authenticates the
one real top-level definition shell, the two leading direct normal parameter
subtrees, exact token/range/type payloads, their shell-derived local scope,
and the Task-248 projection. Before publication it also resolves all four
sites against `nodes`, requires the module site to be the arena root, and
authenticates each normal node's exact range and local-context link
(`0` for the module and `1` for the definition and parameters). It returns
only the existing projection and does not create a `TypedAst`,
`ResolvedTypedAst`, Task-249 handoff, active runner result, diagnostic detail
key, or corpus selector.

After the two leading parameters, every guard, predicate definition,
property, justification, term, formula, proof, token wrapper, and descendant
subtree is excluded: the helper neither descends into it nor publishes a row
for it. It may scan direct child kinds only to reject an additional or
non-leading `DefinitionParameter`. Task 259 and later owners retain those
subtrees. The existing active `source_binding_context_output` remains
unchanged and cannot select the future source.

### Frozen Tests And Write Scope

The later implementation adds exactly four runner-library tests:

1. `task248_two_parameter_definition_profile_publishes_dense_context`;
2. `task248_two_parameter_definition_profile_rejects_corruption`;
3. `task248_two_parameter_definition_extractor_is_default_deny`; and
4. `task248_two_parameter_definition_installation_is_transactional_and_deterministic`.

The profile test freezes checker validation precedence, not merely rejection.
Every mutation asserts the exact `SourceContextError` variant and `index`
where present:

| Mutation | Exact checker result |
| --- | --- |
| no item | `MissingItems` |
| one normal definition item, zero bindings | `PartialItem { index: 0 }` |
| one normal definition item, one otherwise valid binding | `UnsupportedTaskShape` |
| one normal definition item, three otherwise valid bindings | `UnsupportedTaskShape` |
| recovered definition, zero bindings | `UnsupportedTaskShape` |
| recovered definition claiming binding 0 | `RecoveredItemClaimsBinding { index: 0 }` |
| recovered binding row `i` | `RecoveredBinding { index: i }` |
| duplicate same-scope spelling on row 1 | `DuplicateSameScopeBinding { index: 1 }` |
| stale source/local ordinal on row `i` | `StaleBindingOrdinal { index: i }` or `StaleLocalIdentity { index: i }`, according to the corrupted field |
| reordered declaration range on row 1 | `ReorderedBindings { index: 1 }` |
| wrong shell or context owner on row `i` | `UnknownBindingShell { index: i }` or `RoleMismatch { index: i }` |
| empty spelling on row `i` | `EmptyBindingSpelling { index: i }` |
| item module/source mismatch | `ModuleMismatch { index: 0 }` / `ItemSourceMismatch { index: 0 }` |
| binding source/out-of-item range on row `i` | `BindingSourceMismatch { index: i }` / `BindingRangeMismatch { index: i }` |
| stale shell ordinal or invalid parent/context/visibility | `StaleShellOrdinal { index: 0 }`, `InvalidParent { index: 0 }`, `InvalidItemContext { index: 0 }`, or `UnsupportedVisibility { index: 0 }` |
| duplicate shell or any duplicate typed site | `DuplicateShell { index: 1 }` or `DuplicateTypedSite` |
| coherent reserve/definition hybrid, extra item, or unsupported role/cardinality | `UnsupportedTaskShape` |

Valid Profile B and a syntax-free distinct-name substitution both complete:
literal `x`/`y` is runner authentication, not checker syntax knowledge.
Duplicate spelling fails with `DuplicateSameScopeBinding`, and no Profile-B
input, valid or corrupt, may return `MissingRequiredShadow`; that error is
asserted only by the preserved Profile-A matrix. Generic field errors must
continue to precede the closed profile discriminator exactly as they do now.

The extractor/default-deny test independently mutates every private
authentication predicate:

- cross-wired AST/shell/module inputs; missing, duplicate, wrong-kind,
  recovered, wrong-node, wrong-range, wrong-parent, wrong-ordinal, or wrong-
  visibility definition shell;
- non-direct, nested, non-leading, reordered, missing, duplicated, or third
  `DefinitionParameter` children;
- every `let`/`;`/identifier/`be` token, literal `x`/`y` order, one-segment
  topology, type-node kind, bare form, builtin `set` head/spelling,
  attributes, declaration/type range, scope, local identity, and ordinal;
- missing arena nodes, a role/non-root/wrong module site, cross-wired sites,
  wrong anchor or context for each module/definition/parameter node,
  recovered or degraded nodes, and every duplicate-site pairing; and
- an acceptance-invariance pair that changes only normal excluded
  guard/predicate/property/justification descendant tokens at equal ranges
  and proves the Task-248 projection/debug bytes are unchanged.

Each negative fails at the private helper before publication. The test uses
real parser/resolver output and `TypedArenaBuilder`; a synthetic shell id or
unchecked opaque site is not sufficient evidence.

Dormancy is asserted explicitly. For the exact future source, unchanged
`source_binding_context_output` and `source_binding_context_detail_keys`
both return `None`; no expectation field or metadata selects Profile B.
Installing the returned projection through the existing typed/final path
leaves source type, attribute, evidence, term, application, structure,
set-term, atomic/composite/composition, statement, and Task-259 handoffs
absent. Types, facts, coercions, obligations, diagnostics, checked formulas,
statement semantics, proofs, terminal goals, and all resolved semantic
tables remain empty.

The positive test freezes this exact handoff debug string, using test module
path `task248.two_parameter_profile`:

```text
source-binding-context-debug-v1
module: task248.two_parameter_profile
item#0 shell=0 ordinal=0 role=definition-block range=0..164 parent=none context=1 local_context=1 predecessor=none
declaration#0 item=0 binding=0 ordinal=0 role=definition-parameter range=17..18 type_range=22..25 context=1 local_context=1 shadowed=none predecessor=none
declaration#1 item=0 binding=1 ordinal=1 role=definition-parameter range=33..34 type_range=38..41 context=1 local_context=1 shadowed=none predecessor=0
context-link#0 binding_context=0 local_context=0 item=module
context-link#1 binding_context=1 local_context=1 item=0
```

Typed debug must contain that literal block exactly once immediately after
its `typed-ast-debug-v1` module/root/resolved-root prelude; final debug must
contain the identical block exactly once at the unchanged source-context
position. Full typed/final strings are compared across replay, and
Profile-A's existing full-string/conditional debug oracles remain unchanged.

Together the four tests cover the exact real AST/shell/ranges/types, all
table and identity fields, every profile discriminator, complete corruption
and exclusion matrices, transactional typed installation, final clone, and
deterministic serialization. No `.miz` fixture, sidecar, expectation, or
trace row is added because this lower helper is dormant until the Task-259
real consumer is implemented.

The exact later Rust write scope is:

- `crates/mizar-checker/src/source_context.rs`;
- `crates/mizar-test/src/runner/type_elaboration/source_context.rs`;
- `crates/mizar-test/src/runner/type_elaboration.rs`;
- `crates/mizar-test/src/runner/tests/support.rs`; and
- `crates/mizar-test/src/runner/tests/type_elaboration/source_context.rs`.

Production path counts remain checker 23 and runner 30. The checker library
test list remains 430; the four named tests project the runner library from
504 to 508. Resolver 144 and syntax 59 remain unchanged. Implementation must
fresh-measure all line counts and hashes rather than treating these projected
deltas as evidence.

### Documentation Baseline, Audit Impact, And Exit

This documentation prerequisite changes only synchronized derived design
records. Production/test source, specifications, existing `.miz` fixtures,
sidecars, expectations, `tests/coverage/spec_trace.toml`, trace status,
mapping, backlink, owner, active outcome, coverage credit, counts, and CLI
hashes remain unchanged. The frozen current metadata remains
cases/requirements `421/389`, pass/fail `228/193`, active
parse/declaration/type/proof `101/7/198/1`, declaration requirements
`12 = 7 covered + 5 partial`, type requirements
`253 = 241 covered + 12 deferred`, and warnings/errors `23/0`.

`doc/design/spec_coverage_audit.md` receives narrative dependency ownership
only; the trace file is a deliberate byte-level no-op. Exit requires
synchronized EN/JA design, findings-free specification review, docs-only
scope and verification, all nine protocol hard gates, a valid independent
quality score of at least 90/100, exact task-only staging, one dedicated
documentation commit, clean post-commit inventory, and unchanged protected
stash. Fresh inventory then selects the separate five-Rust-file Task-248
implementation, not Task 259.

## Task 261 Profile-B Attribute Consumer

Task 261 is a second exact consumer of the already implemented Profile-B
context contract; it does not change Task 248's public API, table invariants,
debug format, helper ownership, or tests. The private runner constructs the
handoff from the selected source's two direct `DefinitionParameter` rows 27
and 31 and the enclosing real `DefinitionBlock` shell 41. The checker consumes
the resulting two binding-linked parameter records for the ordinary attribute
definition and rejects every missing, duplicated, reordered, cross-context,
or fingerprint-mismatched association.

No context row is inferred from the attribute name, subject, definiens, or
source text. The runner remains responsible for raw AST/shell authentication;
the checker sees only the syntax-free Profile-B handoff and exact sites,
ranges, contexts, spellings, and fingerprints. Task 261 adds no new source-
context trace credit and cannot alter the Task-248 counts or hashes.

## Task 262 Profile-B Mode Consumer

Task 262 reuses the unchanged Profile-B context for the exact definition block
at node 50. Its two direct `DefinitionParameter` rows 37/41 map to bindings
0/1 in context 1; the mode application row links those same parameter rows in
order `[0,1]`, with pattern ranges `86..87` and `89..90`. Missing, duplicate,
reordered, cross-context, stale-site, or fingerprint-mismatched links fail
closed.

Pattern occurrences do not allocate bindings or term rows. Context is not
inferred from opaque resolver spelling, the mode label, RHS, request, property,
or source text. Task 262 changes no Task-248 API, helper, table, debug output,
test, trace credit, count, or hash.

## Task 248P Property-Implementation Context Profile

Task 248P is the checker-owned binding/context prerequisite for Task 264. Its
canonical authority is Chapter 4 §§4.2 and 4.6 together with Chapter 7
§§7.4.1, 7.8.2, and 7.10. Chapter 16 §§16.6 and 16.7 fixes the correctness,
coherence, obligation, and proof semantics that remain excluded. Parser Task
48 supplies the read-only pass/recovery
oracles, and resolver Task 264R supplies the implemented context-only
`DeclarationShellKind::PropertyImplementation` shell. The disagreement is a
bounded `source_drift` plus `design_drift` and a canonical-derived `test_gap`;
there is no blocking `spec_gap`.

The public ABI changes only by appending
`SourceItemRole::PropertyImplementation` to the existing non-exhaustive enum.
No binding role is added: the single source `DefinitionParameter` is already
represented by `SourceBindingSiteRole::DefinitionParameter { local }` and
retains `BindingKind::DefinitionParameter`, resolver-shaped
`LocalTermBinding`, and declaration-shell ownership. Profile A and Profile B
inputs, validation precedence, table bytes, error text, and debug text remain
unchanged.

### Closed Profile C

Profile C admits exactly one selected top-level property-implementation shell
per transaction. It is deliberately not a four-item projection of the Parser
Task 48 pass fixture; Task 264 will select and authenticate a concrete real
consumer. The item must have:

- role `PropertyImplementation`, no parent, `Unspecified` visibility, one
  nonempty local scope, one unique typed site, and source/module/range identity
  matching the transaction;
- the real resolver shell ordinal, authenticated as
  `shell.index() == shell_ordinal`. Unlike the legacy profiles this ordinal may
  be nonzero because earlier resolver shells remain outside the selected
  transaction; Reserve/DefinitionBlock roles retain the existing
  `shell_ordinal == input index` rule exactly;
- normal recovery with exactly one normal `DefinitionParameter` binding, or
  recovered state with exactly zero binding rows.

The normal binding is owned by the same shell, has transaction ordinal zero,
nonempty spelling, distinct item/binding typed sites, contained declaration
and written-type ranges, and a `LocalTermBinding` whose spelling, declaration
range, visible-after ordinal, and lexical scope are byte-equal to the input.
The written-type range/site provenance is retained, but Profile C neither
transports nor interprets the semantic defining-mode payload.
No reserve binding, shadow predecessor, second parameter, sibling item,
nested parent, explicit visibility, recovered binding, or alternative binding
role is admitted. Normal omission is `PartialItem`; every other cardinality or
role combination is `UnsupportedTaskShape` or the existing earlier
category-specific error.

Normal Profile C produces exact item/declaration/binding/binding-context/
local-context/context-link/diagnostic cardinalities `1/1/1/2/2/2/0`. Context
zero remains the empty module context. Context one is owned by the property
shell, is a normal declaration layer whose parent is context zero, carries the
exact local scope and one active definition-parameter binding, and links to
local context one. The local context has the item typed site as owner, no
assumptions, no visible facts, and one binding type-site reference. The
declaration has no shadow or predecessor; the item has no predecessor.

A recovered Profile C shell with zero bindings reuses the existing atomic
incomplete boundary: it creates module plus recovered declaration binding
contexts, zero bindings, and one
`checker.binding.source_context.recovered` diagnostic, then returns
`SourceBindingContextBuild::Incomplete`. It publishes no item/declaration/
local-context/context-link handoff and cannot be installed into `TypedAst`.
A recovered shell claiming a binding fails as `RecoveredItemClaimsBinding`.
No parameter is fabricated from spelling, range, AST position, or property
body material.

### Ownership, Tests, And Deferrals

The complete handoff follows the existing one-shot `TypedAst` installation
and clone-only `ResolvedTypedAst` preservation rules. Stable debug uses the
existing `source-binding-context-debug-v1` grammar with the sole new literal
item role `property-implementation`; all other line ordering and escaping are
unchanged. Exactly two new checker-local tests are frozen:

1. `property_implementation_profile_builds_exact_context` builds a canonical
   synthetic `SurfaceAst`: a `DefinitionBlockItem` shell at `0..20` contains
   a `ModeDefinition` shell at `2..10`, followed by a top-level normal
   `PropertyImplementation` shell at `20..80`. The resolver collector must
   yield definition/mode/property shell ordinals `0/1/2`; Profile C uses module
   `task248p.property_context`, local scope `[2]`, item site node 1, parameter
   spelling `M`, declaration range/site node 2 at `24..25`, written-type range
   `29..35`, and binding ordinal zero. It asserts all
   `1/1/1/2/2/2/0` rows, typed installation/replay, and this exact debug block:

   ```text
   source-binding-context-debug-v1
   module: task248p.property_context
   item#0 shell=2 ordinal=2 role=property-implementation range=20..80 parent=none context=1 local_context=1 predecessor=none
   declaration#0 item=0 binding=0 ordinal=0 role=definition-parameter range=24..25 type_range=29..35 context=1 local_context=1 shadowed=none predecessor=none
   context-link#0 binding_context=0 local_context=0 item=module
   context-link#1 binding_context=1 local_context=1 item=0
   ```

   Existing generic source-context final-clone tests remain the unchanged
   evidence for `ResolvedTypedAst`; this task adds no final assembler branch.
2. `property_implementation_profile_recovery_and_corruption_fail_closed`
   derives all inputs from the same opaque shell. It freezes these outcomes:
   property ordinal `1` -> `StaleShellOrdinal { index: 0 }`; reusing shell/id
   ordinal `2` as legacy `DefinitionBlock` -> the same legacy stale-ordinal
   error; normal zero bindings -> `PartialItem { index: 0 }`; two otherwise
   valid normal bindings -> `UnsupportedTaskShape`; recovered shell plus one
   binding -> `RecoveredItemClaimsBinding { index: 0 }`; module-owned
   definition parameter or shell-owned reserve binding ->
   `RoleMismatch { index: 0 }`; stale local scope ->
   `StaleLocalIdentity { index: 0 }`; matching empty item/local scopes ->
   `InvalidItemContext { index: 0 }`; parented property item ->
   `InvalidParent { index: 0 }`. The recovered zero-binding input returns
   `Incomplete` with binding contexts/bindings/diagnostics `2/0/1`, recovered
   shell/context `2/1`, and `into_complete()` returns `IncompleteRecovery`.

The existing
`production_boundary_stays_syntax_free_and_does_not_claim_later_payloads`
test remains one test and is adapted to scan only the production prefix before
`#[cfg(test)]`. This permits the test-only syntax builder/collector while
retaining the production-layer `mizar_syntax` prohibition and the projected
`467 -> 469` count.

The exact implementation write scope is one Rust file:
`crates/mizar-checker/src/source_context.rs`. There is no runner helper or
consumer, no parser/resolver edit, and no fixture, sidecar, expectation, trace,
metadata, Cargo, or public diagnostic change. Checker tests project
`467 -> 469`; runner/resolver/syntax remain `528/148/59`. Checker production
remains 28 paths and its final line/content hash is remeasured after
implementation; runner production remains byte-identical at `35/67939`.

Task 248P does not inspect or transport the property name, defining-mode type,
`means`/`equals` form, definiens, referenced property's return type, `it`,
coherence material, or correctness blocks. It creates no initial obligation,
goal, guard, proof/discharge/acceptance status, fact, Core, CFG, or VC payload.
Task 264 exclusively owns those authority-bounded decisions, the exact
Surface/resolver/lower fingerprints, Task-259 separation, and the private
runner consumer.

The documentation prerequisite changes only synchronized design records.
Current executable baselines stay `467/528/148/59`, checker production
`28/157908`, runner production `35/67939`, metadata `426/394`, active stages
`101/7/203/1`, and trace hash
`cf0ef6d28a132bcbafc8aa1214ded935a715fdffdb3421c37d66c35954f2a06c`.
Exit requires findings-free specification review, docs-only hard gates and
quality at least 90/100, exact task-only staging/commit, clean fresh inventory,
and unchanged protected stash. Fresh inventory then selects the separate
Task-248P implementation, followed by Task 264 rather than a broader context
profile.

## Task 248P Active Profile C

Profile C is implemented exactly as frozen. Property inputs authenticate the
real nonzero resolver shell ordinal without changing the legacy Profile A/B
ordinal rule. Normal input produces `1/1/1/2/2/2/0`; recovered zero-binding
input remains incomplete, and every frozen corruption fails with its specified
existing error. The exact two tests pass, checker count is `469`, and production
is `28/158478` with path/content hashes
`6e4bc96ef04cb5f011d53c651bb93549992e3c7fd0e7595b851d7181c8a65dcd` /
`19a0dd0472f0e3b40c486ab9451322be03aab4322c53d30cff03ef5e6f8c8490`.
There is still no runner consumer or Task-264 payload, obligation, proof, fact,
acceptance, IR, or VC output.

## Original-source theorem context handoff
Universal and existential expression boundaries retain their actual source kind, matching typed owner tag, opening token, range and original context; no new kind carrier is retained.
`SourceBindingContextProducer::build_source_theorem_equalities(source, symbols, scope)` takes the same borrowed neutral arena, original environment and occurrence scope as [scoped inference](type_checker.md#original-source-theorem-scoped-inference), returning its existing owned `(BindingEnv, TermFormulaInferenceOutput, TypedAst, Vec<ExpressionMetadataInput>)` or String. Call that unchanged producer first, propagate its exact error, and preserve its whole outputs except installing the genuine source-context handoff. Accept no caller-created AST, inference, context, item or declaration tables. The original generic build/Profile A/B/C behavior, errors and outputs remain unchanged and reject the new roles as UnsupportedTaskShape.
Obtain the complete real [declaration shells](../../mizar-resolve/en/symbols.md#original-source-declaration-shells) after upstream admission. Join every shell's actual source node to its unique existing typed resolved link; retain source order, opaque shell id/ordinal, parent, range and visibility. Admitted top-level normal Reserve/Theorem/Lemma shells use the existing matching roles; map authentic Unspecified/Public/Private visibility to SourceItemVisibility and reject recovered/unknown visibility or any extra shell/export/unmapped node. Each item's binding/local contexts come from that actual typed node and the authenticated context link; it introduces no extra context, has local_scope None, and records the preceding source item.
Build exactly one SourceContextLink per original binding context, retaining every original local context, including unused quantified/proof boundaries. Derive root correspondence from the real typed root; join nonroot SourceFormula/Expression and SourceStatement/Proof owners by actual boundary range, kind and typed owner/site/context, preserving mapped parent ancestry. Use actual returned IDs through an explicit mapping, never cast/equate namespaces or recreate scope assignment. Root link has item None; each nonroot link identifies its unique containing actual theorem/lemma item. Keep the entire original BindingEnv and LocalTypeContextTable unchanged; missing, duplicate, unmatched or cross-item associations fail closed.
Join every original binding to exactly one real resolver declaration by original scope/range/ordinal and its existing typed site, binding owner and context link. Explicit written_type_range comes from the actual containing segment's TypeExpression; an omitted quantifier or proof-Let type uses its authenticated Reserve expression. Preserve BindingId/spelling/source ordinal/ranges with ReserveDefault/QuantifierBinder/ProofLet roles matching the genuine resolver and binding kinds; all identity/capture/type/status/recovery fields remain owned unchanged by BindingEnv. SourceDeclarationId and predecessor follow original declaration order. shadowed_binding is the nearest same-spelling declaration in a strict ancestor context visible before this declaration's ordinal; exclude siblings, later declarations and current-context bindings. Keep item/source/module ownership exact and cover all original bindings, without new facts, assumptions, diagnostics, types or semantic credit.
ReserveDefault declarations belong to their real Reserve item and the shared module context, whose context link remains item-free. Omitted-type quantifier and proof-Let declarations retain their own declaration/item contexts and reference the unique preceding Reserve type range independently of the lexical shadow predecessor; no context or default-origin field is added.
Construct the existing private handoff tables atomically and rebuild through existing TypedAst constructors and real primary/atomic installers. Preserve nodes, roots, local contexts, inference tables, expression metadata and all existing source handoffs exactly. Impossible internal association failures return an internal String after upstream admission, publish nothing and add no public error variant, helper, field, holder, adapter, syntax dependency or parallel representation. The aggregate installation rule is owned by [TypedAst](typed_ast.md#original-source-theorem-context-installation). Earlier producers/consumers and proof/acceptance policy remain unchanged; complete phases, general source profiles, composition, theorem/Core/VC intake, Artifact/publication/currentness/reuse and acceptance remain deferred.
### Theorem handoff tests
Append only source_theorem_context_handoff_retains_real_tables and source_theorem_context_handoff_preserves_upstream_errors inside the existing mizar-test term_proof_tests family. Before each new success obtain the unchanged scoped-inference baseline independently from genuine native Disk/OpenBuffer frontend captures and original collectors/occurrences. Include unchanged lemma/rename, grouped/nested/unused/shadowed binders, distinct-variable equality and empty proof boundaries. Check literal roles and independent actual source/shell/item/declaration/context/parent/type-range/shadow/predecessor relationships, full coverage and unchanged upstream tables/primary/atomic/metadata, source identity, repeated whole results, capture-independent graph shape and input purity. Rebuild from actual returned data to exercise genuine installation and negative owner-node/range/context corruption; never invent positive AST/env/shell/handoff/phase/VC/accepted evidence.
Establish genuine success controls before foreign source/module/environment/scope, unsupported/recovered source and combined faults; obtain the unchanged scoped-inference error first on identical negative inputs and compare exact new errors, replay and input purity. Preserve existing generic A/B/C tests and add a real captured-shell new-role refusal control without duplicating lower matrices. Private impossible associations receive static review; no existing fixture/expectation/test-intent change or downstream proof credit follows.
