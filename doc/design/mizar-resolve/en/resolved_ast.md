# mizar-resolve: ResolvedAst

> Canonical language: English. Japanese companion:
> [../ja/resolved_ast.md](../ja/resolved_ast.md).

## Language-prelude identity

`ModuleId::language_core` and `BuiltinId::language_core` derive the virtual module
and `object`/`set`/`in` selector keys from the checked
[builtin TG identity](#builtin-tg-declarations), using shared canonical JSON.
The module's package component represents virtual lookup, never Cargo authority.
Source-only intrinsic
membership requires original-source replay under this pin before consumption;
persisted-output/cache migration and Foundation correspondence remain separate.

## Purpose

`ResolvedAst` is the resolver-owned, source-shaped semantic snapshot for one
module. It preserves the `SurfaceAst` shape that later diagnostics and editor
features need, while attaching stable module, name, label, import, and origin
information that downstream phases can consume without redoing name resolution.

This document refines:

- [architecture 01](../../architecture/en/01.ir_layers.md) `ResolvedAst`;
- [architecture 03](../../architecture/en/03.module_and_symbol_resolution.md)
  interface definitions and recoverability policy.

## Boundary

`ResolvedAst` owns:

- canonical module identity for the resolved source unit;
- semantic import/export resolution results;
- namespace and symbol reference results;
- label reference results;
- explicit unresolved and ambiguous reference representation;
- recovered semantic shells for recoverable syntax;
- normalized semantic origins and provenance.

`ResolvedAst` does not own:

- parsing, parser recovery, or syntax vocabulary changes;
- type inference, selector type checking, or overload winner selection;
- cluster firing, coercion insertion, or registration activation;
- proof obligation generation or proof validity;
- artifact schema emission.

Known gap: resolver-specific public diagnostic code ranges are not yet reserved
in the external diagnostic specification. `ResolvedAst` may store structured
diagnostic anchors or crate-local diagnostic handles, but this spec does not
invent public user-facing resolver codes.

## Top-Level Shape

The top-level shape is:

```rust
struct ResolvedAst {
    source_id: SourceId,
    module_id: ModuleId,
    nodes: ResolvedArena,
    name_refs: NameRefTable,
    label_refs: LabelRefTable,
    imports: ResolvedImports,
}
```

`source_id` is the session-owned source identity for source-map lookup.
`module_id` is the canonical module identity from the resolver's module-index
input. `nodes` is an arena of source-shaped resolved nodes. The reference tables
record semantic decisions separately from the structural node arena so later
phases can inspect either source shape or reference outcomes directly.

## Stable Identity

### Builtin TG declarations

`builtin_tg_interface` validates the processor-embedded canonical record against
the exact [Issue 56 replacement candidate](../../spec_32_tg_membership.md#canonical-candidate-and-basis)
(Owner approval required before merge)
before returning its bytes and digest. `TgDeclarationIdentity::from_builtin`
checks expected edition/digest/module/selector against that builtin; its
arguments constrain identity and cannot supply authority. Private fields and
the selectors `object`, `set`, `in` keep these keys separate from Cargo
`ModuleId`/`SymbolId`. `module_key` and `selector` expose the approved tuple.
Repeated calls are deterministic. A key alone supplies no resolved reference,
alias routing, coherence, source compatibility or Kernel inference.
The theorem type route projects checked `BuiltinId::language_core` keys for
`set` and `object`; these keys alone grant no source, proof or Kernel admission.
The historical Foundation source pin remains edition 2025 and
cannot supply compatible source binding for the edition-2026 builtin.

### Edition-bound frontend intake

`SurfaceResolvedArena::lower_edition_bound_frontend(&FrontendOutput<SurfaceAst>, Option<&SourceUnit>, Option<&CommentMetadata>) -> Result<Self, String>` binds a disk snapshot. Require independent expected source context and the existing real-parser witness's complete output match. Reject missing context/witness, incompatible edition, unequal SourceUnit, changed raw disk bytes, diagnostics, absent/recovered AST, invalid canonical storage, inconsistent source IDs or preprocessing. Derive the module solely from checked source; retain structural lowering validation and check edition against `TgDeclarationIdentity::from_builtin` using the processor's digest.

Retain the verified immutable `SourceUnit` privately; `source_context()` exposes it read-only. Checker requires compatible context before primitive Membership construction in `check_source_predicate_statements` and its theorem replay. Raw `lower` supplies no context and remains available for ordinary structural profiles. Snapshot admission grants no proof, Kernel or persistent-cache credit. Checker does not reread disk; fresh intake checks current bytes and rejects stale source/witness pairings. Foundation correspondence remains a separate integration obligation.

### `ModuleId`

`ModuleId` is canonical and alias-independent. It consists of package identity
plus a normalized module path. Local import aliases, relative import spelling,
and source file spelling are not part of `ModuleId`.

`ModuleId` must not contain `SourceId`, absolute host paths, session-local
allocation counters, or display-only aliases.

### `SymbolId`

`SymbolId` is stable and fully qualified. It consists of:

- the declaring `ModuleId`;
- a resolver-owned local symbol identity derived from declaration kind and
  deterministic declaration position within the module;
- a fully qualified name projection used for artifacts, deterministic debug
  rendering, and candidate ordering.

When multiple declarations share a surface spelling, the local symbol identity
must include a deterministic overload slot, relation ordinal, or declaration
ordinal as specified by `symbols.md`. It must not depend on hash iteration
order, memory addresses, `SourceId`, or local import aliases.

`SymbolId` is assigned only to declarations that the resolver can represent as
semantic declarations. An unresolved or ambiguous reference must not receive a
fabricated `SymbolId`.

## Node Arena

`ResolvedArena` stores `ResolvedNode`s with stable `ResolvedNodeId`s.

Required node data:

- source-shaped node kind corresponding to the originating `SurfaceAst` shape;
- source range or generated/recovered anchor;
- zero or more child `ResolvedNodeId`s in source order;
- a `RecoveryState` flag;
- a `NodeResolutionState` that distinguishes resolved, unresolved, ambiguous,
  deferred, and not-applicable nodes when the node itself carries a resolver
  outcome;
- stable keys into `NameRefTable`, `LabelRefTable`, or `ResolvedImports` for
  node-local reference/import outcomes;
- a normalized `SemanticOrigin`;
- optional node-local payload for resolver-owned facts.

Arena invariants:

- every child id refers to a node allocated in the same arena;
- the root node belongs to `module_id`;
- parent/child edges are acyclic;
- child order is deterministic and source-shaped;
- repeated resolution of equivalent inputs produces the same ids and ordering;
- unknown or unsupported recovered syntax is represented as a recovered shell
  instead of being silently dropped when the parser produced a recoverable
  surface node.

`NodeResolutionState` is required for traversal semantics: a later phase walking
the arena must be able to see that a node is degraded even before it consults a
reference table. The detailed candidates and failure classes remain in the
tables so they have one canonical storage location.

The arena must not store inferred expression types, checker facts, final
overload results, or proof obligations.

## Name Reference Table

`NameRefTable` maps resolver-attempted name-use sites to `NameResolution`
results. A name-use site may be a whole node, a token inside a node, or a
resolver-created reference anchor, but its key must be stable inside the
`ResolvedAst`.

Required result variants:

- `Resolved(SymbolRef)` for a resolved declaration;
- `ResolvedBuiltin(BuiltinRef)` for built-ins whose identity is not a normal
  source declaration;
- `DeferredSelector(DeferredSelectorRef)` when dotted syntax has a term base and
  the remaining selector decision requires type information;
- `Ambiguous(AmbiguousNameRef)` with a deterministic candidate list;
- `Unresolved(UnresolvedNameRef)` with the attempted spelling and failing
  lookup class.

`SymbolRef` records the target `SymbolId`, the use-site range, and optional
import/provenance information. It may include the local spelling used at the
site for diagnostics, but the identity is the `SymbolId`.

Ambiguous candidate lists are sorted by canonical fully qualified name, then
module id, then source range. An unresolved or ambiguous root must be explicit
so later phases can skip or degrade dependent nodes without cascading fabricated
semantic identities.

## Label Reference Table

`LabelRefTable` is separate from `NameRefTable` because labels are scoped
separately from ordinary symbols.

Required result variants:

- `Resolved(LabelRef)` for a resolved theorem, definition, proof-step, or
  registration label;
- `Ambiguous(AmbiguousLabelRef)` with deterministic candidates;
- `Unresolved(UnresolvedLabelRef)` with the attempted label spelling and
  expected scope family. The expected family may be a concrete label kind or a
  mixed citation family such as proof-step-or-theorem for `by` references.

`LabelRef` records the canonically serialized label-origin path and use-site
range. Canonical serialization does not normalize identifier spelling; the
contained spelling remains exact parser token bytes.
The label-origin path must be stable enough for downstream `ObligationAnchor`
construction, but it must not imply that the resolver generates obligations.

The detailed label scope rules are specified in `labels.md`; this document
defines only the storage shape and invariants.

## Resolved Imports

`ResolvedImports` stores resolver outcomes for module import and export
directives.

Required contents:

- all import directives in source order;
- all export directives in source order;
- the owning `ResolvedNodeId` for each import/export directive outcome;
- canonical module targets for resolved imports/exports;
- local alias spelling when one was present;
- unresolved import/export entries with source spelling, range, and failure
  class;
- provenance links from name and label references back to the import edge that
  made a candidate visible, when applicable.

The canonical dependency projection may be exposed in deterministic
`ModuleId` order, but source-order records must remain available for diagnostics.
An unresolved import is represented explicitly and does not abort resolution of
the rest of the module.
Node-local import/export keys must point at an entry whose owner is the same
arena node.

The detailed alias, relative-prefix, and cycle rules are specified in
`imports.md`; this document defines only the storage shape and recoverability
requirements.

## Recovered Shells

When the parser marks a recoverable subtree, the resolver should preserve a
semantic shell if the subtree still has enough source shape to identify an item,
reference, label, import, or export position.

Recovered-shell rules:

- mark the corresponding node or table entry as recovered;
- keep source ranges and parser recovery anchors;
- record unresolved or ambiguous references explicitly;
- do not allocate `SymbolId`s for declarations whose identity cannot be
  represented deterministically;
- do not drop a recoverable shell merely because a later child is malformed;
- do not hide parser diagnostics or convert syntax recovery into semantic
  validity.

Later phases must treat recovered shells as degraded input and may skip facts
that depend on them.

## Semantic Origin And Provenance

Every resolved node, reference result, import/export result, and declaration
shell must carry normalized provenance sufficient for diagnostics, navigation,
incremental invalidation, and downstream anchor construction.

Required origin fields:

- `source_id` for source-map lookup;
- `module_id` for canonical module ownership;
- source range or generated/recovered anchor;
- source-shaped structural path or deterministic ordinal within the module;
- optional import edge id for facts introduced through imports;
- recovery marker when the origin came from recovered syntax.

Origins must be independent of absolute paths, memory addresses, hash-map
iteration order, and local import aliases. Source ranges are for diagnostics and
navigation; canonical identity must come from `ModuleId`, `SymbolId`, label
origin paths, or deterministic structural ordinals as appropriate.

Downstream `ObligationAnchor` construction may consume these origin fields, but
`ResolvedAst` does not create obligations.

## Determinism

All ids, table iteration, ambiguous candidate ordering, unresolved entry
ordering, and debug rendering inputs must be deterministic across runs and
platforms for equivalent source, module-index input, and dependency summaries.

Implementations must not expose raw `HashMap` or `HashSet` iteration order in
public renderings, snapshots, diagnostics, or serialized projections.

The human-readable debug rendering used for resolver snapshot baselines is a
versioned debug format, not a published artifact schema. It uses LF line
endings, locale-independent decimal formatting, deterministic string escaping,
and hand-written variant names rather than unstable implementation `Debug`
output.

## Public Enum Forward-Compatibility

Task R-026 applies the frontend task-25 public-enum decision procedure to this
module. All public resolver-owned enums in `resolved_ast` are forward-compatible
API surfaces and must remain `#[non_exhaustive]`:

- `RecoveryState`
- `NodeResolutionState`
- `NodeReferenceKey`
- `ResolvedArenaError`
- `SurfaceResolvedArenaError`
- `NameLookupClass`
- `NameResolution`
- `LabelKind`
- `LabelExpectation`
- `LabelResolution`
- `ImportResolution`
- `ImportFailureClass`
- `ExportFailureClass`
- `ExportTarget`
- `ResolvedAstError`

No exhaustive public enum exceptions are owned by this module. Downstream
consumers must keep wildcard or fallback arms; resolver-internal matches may
remain exhaustive over the currently represented variants when implementing the
specified behavior.

## Planned Data-Shape Tests

Task R-004 must add focused unit tests for:

- deterministic `ModuleId`, `SymbolId`, and `ResolvedNodeId` allocation;
- arena child-id validation and cycle rejection;
- `NameRefTable` round-trips for resolved, unresolved, ambiguous, builtin, and
  deferred-selector results;
- `LabelRefTable` round-trips for resolved, unresolved, and ambiguous results;
- `ResolvedImports` source-order records and canonical target projections;
- `NodeResolutionState` preservation for unresolved, ambiguous, deferred, and
  recovered nodes during arena traversal;
- stable node-to-table and node-to-import keys that survive repeated resolution
  of equivalent inputs;
- recovered-shell flags and origin preservation;
- deterministic ordering for candidate lists and table iteration.

## R-032A Frozen Surface Structural-Arena Contract

R-032A is the first implementation prerequisite for Checker Task 258B5C. It
repairs the missing validated production mapping between parser-owned
`SurfaceAst` nodes and resolver-owned structural nodes. Canonical resolver
responsibility, the architecture/resolved-AST contracts in this document, and
the existing `SurfaceAst`/`ResolvedArena` APIs are sufficient authority.
Private structural clones observed in earlier checker work are inventory
evidence only and are not authority.

The exact API is:

```rust
SurfaceResolvedArena::lower(
    ast: &SurfaceAst,
    module: &ModuleId,
) -> Result<SurfaceResolvedArena, SurfaceResolvedArenaError>

source_id(&self) -> SourceId
module(&self) -> &ModuleId
arena(&self) -> &ResolvedArena
resolved_node_for(&self, source: SurfaceNodeId) -> Option<ResolvedNodeId>
validate_against(
    &self,
    ast: &SurfaceAst,
    module: &ModuleId,
) -> Result<(), SurfaceResolvedArenaError>
```

`SurfaceResolvedArena` owns a complete one-to-one, child-first,
same-index structural arena. For every surface node it preserves the exact
kind, ordered children, range, recovery state, root, source, and canonical
module. Its structural node has `SemanticOrigin` anchored to the exact surface
range, `structural_path = [surface_node_id.index()]`, no semantic key,
`NodeResolutionState::NotApplicable`, and `reference_key = None`. This arena
is structural provenance; it does not claim semantic resolution.

`SurfaceResolvedArena` derives `Debug`, `Clone`, `PartialEq`, and `Eq`; it is
not required to be `Copy`. `SurfaceResolvedArenaError` derives `Debug`,
implements `Display` and `std::error::Error`, and is not required to be
`Clone`, `Eq`, or `Copy`.

The exact public declaration is:

```rust
#[derive(Debug)]
#[non_exhaustive]
pub enum SurfaceResolvedArenaError {
    MissingRoot,
    StructuralPathComponentOverflow { node: SurfaceNodeId },
    InvalidChildOrder {
        node: SurfaceNodeId,
        child: SurfaceNodeId,
    },
    InvalidArena(ResolvedArenaError),
    SourceMismatch,
    ModuleMismatch,
    NodeCountMismatch,
    RootMismatch,
    NodeKindMismatch { node: SurfaceNodeId },
    ChildListMismatch { node: SurfaceNodeId },
    RangeMismatch { node: SurfaceNodeId },
    RecoveryMismatch { node: SurfaceNodeId },
    ResolutionStateMismatch { node: SurfaceNodeId },
    ReferenceKeyMismatch { node: SurfaceNodeId },
    OriginMismatch { node: SurfaceNodeId },
    StructuralPathMismatch { node: SurfaceNodeId },
}
```

Downstream matches retain a wildcard arm. A structural node whose state is not
exactly `NodeResolutionState::NotApplicable` maps to
`ResolutionStateMismatch`; any non-`None` reference key maps to
`ReferenceKeyMismatch`. Conversion from the surface `usize` index to the
public path's `u32` component is checked: no unwrap, saturation, truncation, or
panic is allowed. Tests reject every declared mismatch independently,
including wrong source/module/arena, missing/stale nodes, changed shape or
recovery, state/key injection, root mismatch, and overflow. Equivalent input
preserves complete mapping and deterministic ids.

R-032A implementation ownership is exactly
`crates/mizar-resolve/src/resolved_ast.rs`,
`crates/mizar-resolve/src/resolved_ast/tests.rs`,
`crates/mizar-resolve/tests/lint_policy.rs` for only the R-026
`SurfaceResolvedArenaError` owning-spec decision entry, and synchronized
resolver design records. It is one commit before R-032B. It changes no label collection,
runner, fixture, sidecar, trace status/count, parser/frontend production,
checker/type/proof semantics, or Cargo/workspace metadata.

The arena node's minimal structural origin path `[surface_node_id.index()]` is
intentionally different from the richer projection/reference table origins
specified by R-032B in `labels.md`. R-032A validates the former and R-032B
validates the latter; neither is substituted for the other.

### S-026 lower-stage dependency and validation order

Fresh post-documentation preflight found that the then-existing syntax
consumer API could not enumerate a valid disconnected `SurfaceAst` node with its
`SurfaceNodeId`. This is a High `boundary_violation` if worked around inside
the resolver and a `design_drift` in the earlier claim that existing APIs were
already sufficient. R-032A therefore remained source-unimplemented until the
separate mizar-syntax S-026 documentation and implementation tasks appended
the exact dense `SurfaceAst::node_views()` accessor. That dependency is now
implemented and verified; after its dedicated commit and fresh inventory,
R-032A is unblocked. R-032A ownership remains exactly the three Rust files
above; it consumes S-026 and does not modify syntax.

`SurfaceResolvedArena` stores exactly `source_id: SourceId`,
`module: ModuleId`, and `arena: ResolvedArena`; the complete same-index mapping
is intrinsic and has no parallel mutable map. `lower` consumes
`ast.node_views()` in dense forward order. `resolved_node_for` returns the
same-index resolved id only when the source index exists in the arena.

Validation is fail-closed in this exact precedence:

1. wrapper source;
2. wrapper module;
3. contained-arena child/root validity;
4. node count;
5. root;
6. each dense node in order: kind, ordered children, range/anchor, recovery,
   resolution state, reference key, origin core, then structural path.

`RangeMismatch` means the origin anchor is not exactly
`SourceAnchor::Range(surface.range)`. `RecoveryMismatch` covers disagreement
between surface recovery, node `RecoveryState`, or origin recovered flag.
`OriginMismatch` covers origin source, module, or nonempty import edge after
range and recovery checks. `StructuralPathMismatch` is reserved for the final
exact one-component checked path. Public builder inputs are child-first and a
real `u32` overflow is impractical, so `InvalidChildOrder` and
`StructuralPathComponentOverflow` are exercised through private checked-core
helpers without weakening public behavior or using unsafe construction.

R-032A tests must prove this precedence with simultaneous faults, not only
independent mutations: wrapper source beats wrapper module/arena/count/root;
wrapper module beats arena/count/root; invalid contained arena beats
count/root; count beats root; and root beats node-field mismatches. Adjacent
per-node fields are paired so each earlier field beats the next, and an
earlier dense node beats every fault on a later node. Private checked-helper
tests freeze the exact payloads
`InvalidChildOrder { node, child }` and
`StructuralPathComponentOverflow { node }`.

### R-032A lint-policy ownership correction

Implementation preflight found that the frozen public
`SurfaceResolvedArenaError` is necessarily scanned by the existing R-026
public-enum decision guard. Excluding
`crates/mizar-resolve/tests/lint_policy.rs` would make implementation either
fail that mandatory guard or cross its frozen ownership boundary. This is
High `design_drift`, not a `spec_gap`, `test_gap`, or semantic decision: this
document already requires the enum to follow R-026, and
`source_spec_correspondence.md` already assigns that guard to
`tests/lint_policy.rs`.

The prerequisite correction therefore adds only the exact owning-spec
decision entry for `SurfaceResolvedArenaError` to the later R-032A
implementation scope. It does not authorize another lint-policy change,
runtime behavior, label collection, fixture, sidecar, expectation, trace,
specification, parser/frontend/checker source, diagnostic code, or Cargo
change. This synchronized documentation correction is a separate commit;
fresh inventory must precede the three-Rust-file R-032A implementation commit.

### R-032A implementation result

The implementation now provides the frozen `SurfaceResolvedArena` API and
public non-exhaustive error table with exactly the three stored fields. It
lowers every dense `SurfaceAst::node_views()` entry child-first at the same
index, validates the frozen top-level and per-node precedence, and preserves
only structural provenance with no semantic state or key. Focused evidence
covers disconnected/recovered/root-not-last nodes, all named mismatches,
invalid contained arenas, simultaneous precedence faults, exact helper
payloads, independent equivalent-input determinism, out-of-range foreign ids,
and downstream wildcard compatibility. At that R-032A snapshot, R-032B
remained a separate pending task.

### R-032B lint-policy ownership dependency (completed prerequisite record)

Fresh R-032B inventory applies the same mandatory R-026 rule to the public
`ProofLabelSourceCollectionError` frozen in `labels.md`. The former
two-Rust-file R-032B wording omitted its decision-table owner and is High
`design_drift`, not a semantic `spec_gap`, `test_gap`, or test-intent change.
Later R-032B implementation is therefore exactly
`crates/mizar-resolve/src/labels.rs`,
`crates/mizar-resolve/src/labels/tests.rs`, and
`crates/mizar-resolve/tests/lint_policy.rs`; the policy file may receive only
the sole `ProofLabelSourceCollectionError` owning-spec decision with
`spec_name: "labels.md"`. This cross-family note does not reopen or alter the
implemented R-032A arena.

The docs-only correction spanned exactly 31 design files: 16 resolver,
eight checker, six `mizar-test`, and one global ledger. It changes no source,
specification, fixture, sidecar, expectation, trace status/count, Cargo
metadata, semantic contract, or test intent. `spec_coverage_audit.md` is a
deliberate no-op. The independent specification, test/scope, and
source/documentation consistency reviews report **NO FINDINGS**, and the
docs-only verification/count/hash gates PASS. Independent final read-only
quality also reports **NO FINDINGS**; all nine hard gates PASS with no cap at
valid `100/100` (`20/20/15/15/10/10/5/5`). Its staging, correction commit,
post-commit invariant, and fresh-inventory gates subsequently completed.
R-032B implementation is committed at
`b3a7e79a6b60db2974e911c69bb56ff5f4609064`.

### Checker Task 258B5C historical consumer overlay

Historical B5C privately consumes the unchanged R-032A
`SurfaceResolvedArena` and committed R-032B
`ProofLabelSourceCollector` / `LabelResolver` APIs in `mizar-test`. It adds
exactly two fail fixtures, two sidecars, two covered trace rows, and updates
four frozen active-count/CLI assertions in
`crates/mizar-test/tests/metadata.rs` from declaration stage `5` to `7`. This
module and all resolver production/API
surfaces remain unchanged. Counts are plan `421/389`, pass/fail `228/193`,
active parse/declaration/type/proof `101/7/198/1`, and warnings/errors `23/0`.

Public codes stay empty and the route uses private key
`declaration_symbol.label.proof_scope_confinement`. B5C closes only the two
confinement negatives; R-G007 stays open for import, name, dot-chain, and
other label-reference coverage. Test, implementation, source/documentation
reviews and all verification gates are complete; the independent
final quality reports **NO FINDINGS**; all nine hard gates PASS with no score
cap at valid `100/100`. Task-only cached-diff review, dedicated B5C commit
`33ac57e96f048dc40559565f54369cac854409a7`, and post-commit fresh inventory
are complete.

### Checker Task 263R arena preservation

The later Task-263R implementation reads the already-collected declaration
shell parent relation inside `symbols` and does not change
`SurfaceResolvedArena`, its ids, validation, lowering, diagnostics, or public
API. Both new tests use existing extractor output; no dummy AST or arena id is
fabricated, and the R-032A/R-032B/B5C contracts remain closed.

## Source Theorem Semantic AST
`source_theorem_resolved_ast(&SurfaceAst, &SurfaceResolvedArena, &SymbolEnv) -> Result<Option<ResolvedAst>, String>` composes a source-shaped semantic snapshot for the closed profile below, before full ModuleResolver/signature/publication production. It uses existing representations only.
First obtain source_theorem_builtin_type_reference_candidates, propagating its whole-input errors/None unchanged. Obtain the actual inherited source_theorem_label_reference_candidates result; never substitute empty tables for absent producers. Reuse their validation and do not modify the original structural receipt.
Before variable lookup, require a census of every stored node and its direct children under this default-deny shape policy. Root/CompilationUnit/ItemList, private VisibleItem/VisibilityMarker, and simple JustificationClause/ReferenceList/Reference reuse the inherited exact owner/citation shapes; every item remains a theorem/lemma and there are no import/export directives. Root flat tokens are the same original token IDs, not new semantic occurrences. Tokens must be leaves.
Theorem/lemma children are role keyword, the inherited authenticated label Identifier, colon, one FormulaExpression, one ProofBlock and final semicolon. The inherited open/assumed theorem alternative has status keyword first and no ProofBlock. No other owner child is admitted. A private wrapper remains the inherited exact private marker plus theorem. This is source profile admission, not theorem validity.
ProofBlock has proof/end boundary tokens and only direct LetStatement/ConclusionStatement children. LetStatement is let, one QualifiedVariableSegment, semicolon; ConclusionStatement is thus, one Proposition, optional inherited simple JustificationClause, semicolon. Proposition contains only one FormulaExpression. Compact/labeled/nested-proof/condition/other statement forms are outside this profile.
FormulaExpression has exactly one Universal QuantifiedFormula or BuiltinPredicateApplication. Universal children are for, one QuantifierVariableSegment, holds, direct BuiltinPredicateApplication. Either variable segment has one Identifier, be/being, one TypeExpression. TypeExpression/TypeHead retain the inherited bare set/object profile. BuiltinPredicateApplication is exactly TermExpression, reserved-symbol =, TermExpression; each term wrapper contains one bare TermReference or NumeralTerm. TermReference has one Identifier, NumeralTerm one Numeral token; TermExpression, its sole child and that terminal token must share the same nonempty original range. No other formula/term/qualified/application/template/type/name-bearing shape is admitted; no mathematical interpretation is added.
After shape admission, call existing SourceVariableScopeResolver::resolve_occurrences with the original AST/module/unaugmented env. Map its enum error by bare Debug into this new API's internal String; do not add Display/public codes or change old callers. Require exact one-to-one source node/range/spelling joins between segment binder tokens and actual Quantifier/Let binding rows, and between bare TermReference nodes/tokens and actual Term reference rows/targets. The scope remains the existing separate local-binding family, never invented SymbolIds or ordinary NameRef rows.
Account for every stored Identifier token exactly by its authenticated theorem-label slot, actual joined binder, bare occurrence child or actual simple citation site. Require the entire actual scope binding/reference and name/label table batches to be covered; range equality alone is not node identity. Extra/unaccounted roles refuse the whole snapshot, never partial filtering. Existing structural checks retain reachability/nonroot-sharing/source/range/recovery guarantees.
Clone the original dense ResolvedArena nodes in order, preserving root, kinds, child IDs/order, recovery and every original structural origin. Attach each actual name/label table id at exactly its real mapped site, once, with NodeResolutionState matching its existing outcome (resolved, unresolved, ambiguous or deferred as applicable). All other nodes keep their original NotApplicable/no-key metadata, including locals whose outcomes remain in the separate scope. Preserve table entries/IDs/sites/origins exactly, including genuine hierarchical label origins; do not rewrite them to equal flat node origins.
Return existing ResolvedAst::try_new with those complete profile tables and the proven directive-free ResolvedImports. Propagate existing arena/AST constructor Display errors internally. Never mutate/relabel SurfaceResolvedArena as semantic, guess IDs, replace provenance, omit an actual table row or silently accept an unsupported node/edge/identifier role. Genuine no-name/no-label sources use actual empty batches only after full admission.
Append exactly two source_theorem_resolved_ast_* test families in existing labels/tests.rs using its unchanged genuine Frontend fixture helper. Cover original private/public theorem, lemma, open/assumed, real object/mixed and numeral-only sources; independently assert literal use sites, mapped IDs/keys/states, full tables, every retained node field/origin/root, actual unresolved citation state, replay and inputs unchanged. Supplement with actual lower batch equality, not a self-oracle alone; reuse lower resolver/scope matrices.
Rebuilt negatives replay genuine AST/env/arena collectors and first prove inherited type-batch Some before new closed-shape/edge/identifier-role refusal. Include supported uses beside unsupported formula/term/qualified/template/extra-child shapes, hidden or misclassified identifiers and incorrect bare wrapper/range joins; distinguish whole-structure errors. Include genuine undeclared local failure, inherited refusal/error precedence, and show successful scope alone cannot admit an unsupported name-bearing shape. Do not fabricate a positive scope, owner, table, accepted status or current-runtime authentication.
This is unpublished resolver metadata only. It does not make private VisibleItem topology acceptable to the existing Checker skeleton, perform type/proof validity, supply full ordinary names beyond this closed profile, complete env/index/signature/body-free summary/diagnostic producers, codecs, runtime/source authentication, service activation, phase15, witness/footprint/reuse/cache/Doc or Steps6–8 gates. Those remain separate owner work.
