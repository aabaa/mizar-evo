# Module: names

Source-variable boundary paths are unique within each lexical parent even across non-boundary wrappers. Use an unused child index, or checked maximum-used-plus-one on collision; preserve lexical prefix containment and reject component overflow with InvalidShape.

`resolve_registration_parameter` resolves a parameter use to its actual preceding declaration
in the same definition or registration block. It admits builtin-set parameters and checks lexical
ownership, order and recovery; it creates no new binding or symbol representation.

`resolve_proof_bindings` is the opt-in native binding metadata profile. It adds
named-Witness introductions, defining-RHS exclusion and cross-form uniqueness;
legacy entry points retain their existing output. Native proof-scope validation
also authenticates exact results of this profile, without inferring proof results.
Named Reconsider excludes its own binding within its RHS; bare Reconsider retains
the original Identifier as a Term reference to an existing binding, without introduction.
Inline captures in this opt-in profile retain exactly targets whose lexical scope
contains the definition-name scope; formals and body-local binders are excluded.
Existing resolver profiles keep their prior capture outputs.

`resolve_proof_occurrences(SourceVariableScopeInput)` returns the existing sealed
`ResolvedVariableScope`, additionally collecting Given/Consider bindings and their
condition/descendant uses within the enclosing block. Legacy entry points are unchanged;
it adds binding kinds, not formula or statement payloads.

`SourceVariableScopeResolver::resolve_occurrences` retains existing binding/reference identities
and declared generator types, admitting mapper-before-generator uses only within their comprehension.
It makes no statement/thesis projection; legacy `resolve` keeps its existing profile.
Both occurrence profiles admit normal reserved binary `[x,y]` applications with bare
variable operands only in the nearest comprehension's mapper subtree. Operands retain
ordinary Term roles; malformed/nonmapper applications and `resolve_proof_bindings` stay
excluded. This acquires references only, without tuple typing or comprehension formation.

Mathematical Binder heads in the occurrence-only theorem/lemma surface use the appended `SourceVariableBindingKind::FunctionBinder` and a body-local lexical boundary. Head tokens retain the incoming source scope; their declarations and the body use the new body scope. Preserve ordered real head tokens and fresh declaration identities; resolve all unambiguous admitted prior outer let/reserve types before simultaneous introduction, including transitive fresh-head inheritance in nesting. Body references select the nearest head while free outer references keep their actual winners.
`ResolvedVariableScope::function_binders()` retains source-ordered `SourceFunctionBinderCandidate` roots, ordered head tokens, incoming scopes and final bodies. `SourceVariableBinding::function_binder_source()` returns each fresh head's selected outer binding and ultimate physical TypeExpression; untyped Let defaults and nested fresh heads preserve the original Let/Reserve type node. These authenticated correspondences provide no carrier or function-formation evidence.
`SourceFunctionBinderPosition` records Mathematical, Pattern or Unsupported before declaration lookup. Pattern provenance retains the actual case, root pattern, branch and bare-name occurrences, including repeated names and nested Binder groups. Only Binder-root patterns with bare-name bodies and parenthesization enter this source-only intake; names are pending branch labels, never captured Var UIDs. Fresh occurrence resolution still requires Mathematical position.
Preserve DefinitionBlock exclusion and existing Inline capture profiles. Unsupported algorithm capture/reconstruction and reflection positions receive no fresh-mode fallback. Occurrence receipts retain empty thesis/statements; legacy `resolve` refuses owned Binder terms instead of flattening their bodies. Certified carriers, expected-type-only inference, function formation and checker semantic credit remain separate.

> Canonical language: English. Japanese companion: [../ja/names.md](../ja/names.md).

Status: task R-012 specifies the resolver-owned name-resolution contract for
tasks R-013 through R-016. Task R-013 implements the namespace lookup slice:
resolved and unresolved import-alias records, reserved namespace roots,
package-name bindings, current-package fallback, and internal namespace
unresolved/ambiguous records. Task R-014 implements ordinary symbol-name lookup
over a preliminary `NameSymbolProjection` seam: qualified and unqualified
visibility, declaration-point filtering, current-module shadowing,
overload-group placeholders, enabled builtins, and deterministic `NameRefTable`
outcomes. Task R-015 implements root-aware internal name diagnostic records:
`NameDiagnosticRootId`, primary/cascade roles, unresolved import-alias roots,
namespace/name dependent records, stable candidate payloads, and deterministic
record ordering. Task R-016 implements source-shaped dot-chain finalization with
`LocalTermScope`, `LocalTermBinding`, `DotChainCandidate`, and
`DotChainFinalizer`: visible local term bindings shadow namespace heads and
produce `DeferredSelector`, while non-shadowed chains resolve their leading path
as a namespace and their final segment as a qualified symbol. The diagnostic code
range for public resolver diagnostics is still a known `spec_gap`; this
document therefore specifies diagnostic classes, payloads, and ordering, but no
public numeric diagnostic codes.

## References

This design derives the resolver-owned name contract from:

- architecture 03 Step 4 and "Namespaces Resolve Before Symbols";
- spec chapter 4 scope and shadowing for local variables and binders;
- spec chapter 11 scope, visibility, imports, and conflict rules;
- spec chapter 12 module namespaces, import/export placement, and visibility;
- spec chapter 13 selector-access syntax and selector-name restrictions;
- spec chapter 19 overload candidate construction and checker-owned winner
  selection;
- spec chapter 22 diagnostic payload requirements and the current resolver-code
  `spec_gap`;
- appendix A dot-role handoff between parser/syntax and resolver;
- resolver-local `resolved_ast.md`, `env.md`, `imports.md`, and
  `declarations.md`.

## Purpose

The names phase resolves source name-use sites after imports and declaration
shells exist, but before type checking, proof checking, overload winner
selection, or selector type checking. It consumes source-shaped syntax and
resolver-owned indexes, then records explicit name outcomes in `ResolvedAst`.

Inputs:

- `SurfaceAst` for the current module;
- resolved import graph, resolved alias bindings, and unresolved import-alias
  dependency records from `imports.md`;
- declaration shells from `declarations.md`;
- preliminary shell-derived symbol identities for current-module declarations;
- dependency symbol/namespace projections from source-backed fixtures or
  summaries when available, refined by `symbols.md` later;
- label scopes only for namespace prefixes used by qualified citations. Label
  resolution itself is specified by `labels.md`.

Outputs:

- namespace lookup results used by qualified name resolution;
- `NameRefTable` entries for resolver-attempted ordinary name-use sites;
- explicit unresolved and ambiguous symbol-name records;
- internal namespace unresolved/ambiguous records used before final symbol
  lookup;
- `DeferredSelector` records for dotted syntax whose selector decision belongs
  to checker/type information;
- internal resolver diagnostic records with deterministic ordering.

## Boundary

The names phase may:

- resolve module namespaces, import aliases, namespace prefixes, constructor
  names, user-symbol spellings, and builtin prelude names;
- build deterministic candidate sets for later overload and checker phases;
- decide name-level visibility, shadowing, unresolved references, and
  name-level ambiguity.

It must not:

- select a type-directed overload winner;
- rank candidates by inferred argument types;
- fire clusters, insert coercions, or decide `qua` validity;
- type-check selectors or structure fields;
- validate proof labels beyond namespace prefixes;
- invent public user-facing diagnostic codes.

## Symbol Identity Handoff

R-011 declaration shells intentionally do not assign final `SymbolId`s. Name
tasks nevertheless must not populate `NameRefTable` with raw strings. Before
R-014 records resolved ordinary references, the resolver must derive a
preliminary symbol-identity projection from declaration shells and imported
summary entries:

- the declaring `ModuleId`;
- declaration kind family;
- deterministic declaration ordinal or structural path from the shell;
- source spelling or notation slot when available without type checking;
- an overload/relation placeholder slot when multiple same-spelling
  declarations can coexist but `symbols.md` has not yet assigned final slots.

This projection must produce the same `SymbolId` shape required by
`resolved_ast.md`, but it remains a resolver identity for name references, not a
complete `SymbolEnv` entry. R-014 exposes this seam as `NameSymbolProjection`.
R-019 through R-021 refine the same identities with kind-specific signatures,
overload families, relation links, and exported summary data. If a declaration
cannot be represented as a semantic declaration, the resolver records an
unresolved or ambiguous result instead of fabricating a `SymbolId`.

## Name-Use Sites

The resolver attempts name lookup for represented syntax nodes whose spelling
can denote a namespace, declaration, builtin, or selector boundary:

| Surface node or role | Name-phase behavior |
|---|---|
| `NamespacePath` | Resolve every segment to a module namespace, import alias, or namespace child. |
| `QualifiedSymbol` | Resolve leading segments as namespace path, then resolve the final symbol/constructor spelling inside the target namespace. |
| declaration references inside signatures or statements | Resolve only the referenced spelling and namespace; defer type meaning. |
| selector-looking dotted chains | Decide only the namespace-vs-local-term boundary; defer selector type checking. |
| builtin prelude spelling | Resolve as `ResolvedBuiltin` when enabled by the edition and not shadowed by an earlier semantic scope. |

Parser recovery nodes and malformed path segments are retained as unresolved
records instead of being dropped.

## Scope Model

Semantic lookup considers these tiers in order:

1. local proof, block, or statement bindings;
2. current definition/theorem/template parameters;
3. current-module declarations visible at the use site;
4. explicitly imported public symbols and namespaces;
5. re-exported public symbols made visible through imported facade modules;
6. builtin prelude symbols enabled by the active edition.

Ordinary completed-item visibility remains the current source boundary. The bounded [algorithm body-call candidate producer](symbols.md#planned-algorithm-call-dependencies) adds definition-block self/mutual scope (§20.8) only within its admitted body profile, without changing ordinary lookup or granting typed/proof acceptance.

Ordinary current-module declarations become visible only after the declaration item is
complete. Outside the specified algorithm recursion scope, forward references to later declarations are not permitted by the
language specification. Imported summaries seed the base lexical environment,
but semantic lookup still validates imports and visibility before a reference is
committed.

Local bindings shadow namespace components. If a leading segment is in scope as
a local variable or parameter, a following dot is treated as selector syntax,
not as a namespace separator. The resolver records `DeferredSelector` when it
can identify the term base but the selector field/property decision requires
type information.

Overloadable declaration spellings are collected as deterministic candidate
sets. The names phase may filter by namespace, declaration point, visibility,
symbol family, and syntactic arity when those facts are available without type
checking. It does not choose the overload winner and does not report
checker-owned overload ambiguity. A valid same-spelling overload set is ordered
and passed downstream as candidates or as one resolver-visible overload group.
Only namespace/import/visibility conflicts or candidate sets that cannot be
represented as one overload-capable group remain resolver-owned `Ambiguous`
results.

## Namespace-Before-Symbol Resolution

Qualified references are resolved in two layers:

1. Resolve the leading segments as a namespace path.
2. Resolve the final spelling inside the target namespace's exported symbol
   table or, for the current module, the current-module visible table.

The namespace layer never falls back to symbol lookup after a segment has
failed. A failed segment produces one unresolved namespace result anchored at
that segment range, and dependent symbol lookup records the failed namespace
root instead of fabricating a target.

Alias spelling is local provenance only. Resolved identities use canonical
`ModuleId` and `SymbolId` values, not import aliases.

## Namespace Lookup Precedence

Task R-013 starts after a leading namespace candidate has been collected. Local
term binding shadowing is still the R-016 dot-chain layer; when a future
dot-chain pass proves that the first segment is a local term, namespace lookup
is not attempted for that segment.

Namespace candidates are resolved in this order:

1. Resolved import aliases are considered first. Import resolution rejects
   aliases that collide with reserved roots, so a resolver-visible resolved
   alias is already alias-shaped provenance.
2. Unresolved import aliases are considered before reserved roots and package
   bindings. A namespace candidate that depends on such an alias records an
   internal `UnresolvedImportAlias` dependency, or `AmbiguousImportAlias` when
   duplicate import records retain multiple canonical targets; it does not fall
   through to root/package/current-package lookup.
3. Reserved namespace roots (`mml`, `pub`, `pkg`, `dev`, `ext`) are matched
   through the longest root binding. If no binding exists, the first segment
   after the root, or the root itself for an empty suffix, is the failing
   segment.
4. Package-name namespace bindings use longest-prefix matching and take
   precedence over current-package fallback.
5. Current-package fallback is attempted only when no import alias, unresolved
   import alias, reserved root, or package-name binding matched the first
   segment.
6. After a package has been selected, the remaining segments must name an
   indexed module. Missing module lookup reports the earliest segment whose
   prefix has no module in the selected package. Stale namespace/package
   provider state is a crate-local `ProviderError`, not a user-facing module
   miss.

## Visibility And Shadowing

Visibility is interpreted at the use site:

- current-module code may see both public and private current-module
  declarations after their declaration points;
- importers may see only public declarations and legal public re-exports;
- private dependency symbols are inaccessible even if their spellings were
  present in a provisional lexical environment;
- a private symbol can participate in current-module lookup but must not be
  serialized into dependency-facing exported symbol tables.

Shadowing is source- and tier-sensitive:

- local variables and parameters shadow namespace prefixes and ordinary symbols
  at the same spelling;
- current-module declarations with the same visible spelling are considered
  before imported declarations, but overload candidate construction may still
  retain imported candidates when later overload rules allow them to
  participate;
- two incompatible imported candidates with no qualification or overload-family
  relationship become a deterministic ambiguity rather than an arbitrary pick;
- qualification by module path or alias restricts lookup to the qualified
  namespace and suppresses unrelated unqualified candidates.

## Unresolved And Ambiguous References

Every failed or ambiguous ordinary symbol lookup is explicit in `NameRefTable`.
Namespace failures that occur before a final symbol spelling is reached are
explicit internal namespace records linked from the dependent name reference or
diagnostic. Task R-015 keeps `NameRefTable` as the source of truth for name
outcomes and adds a crate-local diagnostic report that assigns deterministic
`NameDiagnosticRootId` values for unresolved/ambiguous name references,
unresolved namespace paths, unresolved import-alias dependencies, and ambiguous
namespace/import-alias roots. This matches the current `NameRefTable` shape,
whose ambiguous candidate payload is a deterministic list of `SymbolId`
candidates.

Required unresolved symbol-name classes:

- missing symbol in a resolved namespace;
- inaccessible private symbol;
- recovered or malformed final spelling;
- builtin disabled by edition after higher semantic lookup tiers fail.

A builtin shadowed by an earlier semantic scope resolves to that earlier
binding; it is not an unresolved builtin.

Required internal namespace unresolved classes:

- unknown namespace segment;
- unresolved import or alias dependency;
- stale module-index provider state;
- recovered or malformed namespace segment.

Required ambiguous classes:

- multiple visible symbols that cannot be represented as one overload-capable
  group;
- incompatible imported candidates that require qualification;
- recovered syntax whose surviving candidates cannot be ranked without
  inventing semantics.

Required internal namespace ambiguity classes:

- multiple namespace bindings for the same alias or segment;
- import alias collisions that prevent a unique namespace target;
- recovered namespace syntax whose surviving namespace candidates cannot be
  ranked without inventing semantics.

Checker-owned overload ambiguity is not a names-phase ambiguity. If all
candidates are valid members of one overload-capable set, the resolver records a
deterministic candidate set or preliminary group identity and leaves viability,
specificity, and best-root selection to later type/overload phases.

`NameRefTable` ambiguous symbol candidate lists follow `resolved_ast.md`:
canonical fully qualified name, then module id, then source range, then local
symbol id. Internal namespace candidate lists use canonical module id, namespace
path, source range, and stable variant name. The ordering must not depend on
hash-map iteration or filesystem order.

One unresolved root should produce one primary resolver diagnostic. Dependent
nodes link to the root unresolved key and should not emit cascaded primary
diagnostics unless they add a distinct cause. When a namespace failure is caused
by an unresolved import alias, the import dependency root is the primary record;
dependent namespace records and failed-namespace `NameRefTable` entries link to
that root as cascade records. Recovered namespace records and recovered
reference origins are retained in resolver tables but omitted from internal
name diagnostic roots and cascades.

## Dot-Chain Finalization

The parser and syntax crates keep dot roles source-shaped. Task R-016 finalizes
the resolver-owned semantic boundary for chains that can be either namespace
qualification or selector access.

Implementation contract:

- local term bindings carry a stable lexical `LocalTermScope`, declaration
  range, and visible-after ordinal. A binding is in scope when the use-site
  scope is equal to or nested under the binding scope and the binding is visible
  before the chain ordinal. When several bindings with the same spelling are in
  scope, the innermost scope wins, then latest visible-after ordinal, then
  declaration range;
- if the first segment resolves to an in-scope local term binding, the chain is
  selector syntax and namespace lookup is not attempted for that segment. The
  resolver records `DeferredSelector` with the use-site base term node from
  `DotChainCandidate`, not the binding declaration node;
- if the first segment resolves to an import alias, namespace root, package
  binding, or current-module namespace and no local binding shadows it, the
  resolver treats the leading chain as namespace-qualified until the final
  symbol segment;
- when the resolver can identify the term base but needs type information to
  validate the selector, it records `DeferredSelector`;
- when both namespace and selector interpretations are impossible, the failure
  is unresolved at the earliest decisive segment;
- malformed, recovered, or single-segment dotted-chain candidates are retained
  as unresolved internal records without inventing parser or checker semantics.

This finalizer records the handoff. It does not perform selector field lookup,
selector-call type checking, type-directed overload winner selection, or parser
recovery decisions.

## Diagnostics

Until the external diagnostic specification allocates resolver code ranges,
name diagnostics remain crate-local/internal records. They must include:

- primary source range at the failing use site or segment;
- secondary ranges for relevant imports, declarations, or candidates;
- failure class or ambiguity class;
- attempted spelling and normalized namespace prefix;
- deterministic candidate keys for ambiguous lookups;
- root unresolved key for cascade suppression;
- primary/cascade role for each internal record.

Diagnostic ordering uses root primary range, primary-before-cascade role,
failure/ambiguity class name, attempted spelling, stable candidate key, and
record-local range/name-reference tie-breakers. Public numeric codes must be
added only after `doc/spec/en/22.error_handling_and_diagnostics.md` assigns or
delegates resolver code ownership.

## Public Enum Forward-Compatibility

Task R-026 applies the frontend task-25 public-enum decision procedure to this
module. All public resolver-owned enums in `names` are forward-compatible API
surfaces and must remain `#[non_exhaustive]`:

- `NamespaceResolutionOrigin`
- `NamespaceFailureClass`
- `NamespacePartialOrigin`
- `NameProjectionSource`
- `NameReferenceScope`
- `NameDiagnosticRole`
- `NameDiagnosticKind`

No exhaustive public enum exceptions are owned by this module. Downstream
consumers must keep wildcard or fallback arms; resolver-internal matches may
remain exhaustive over the currently represented variants when implementing the
specified behavior.

## Tests Planned For Implementation Tasks

R-012 adds no tests because it changes documentation only. Follow-on tasks must
cover:

- namespace segment lookup and missing-segment ranges (R-013);
- qualified and unqualified visibility, shadowing, and private access (R-014);
- unresolved/ambiguous candidate ordering and cascade suppression (R-015);
- selector-vs-namespace dot-chain finalization (R-016).

## Resolver Task 277R1 Template Type-Parameter Identity

The canonical [Task 277R1 contract](../../task_contracts/en/RESOLVE-TEMPLATE-TYPEPARAM-277R1.md)
implements one narrowly scoped parser-origin identity transport in this existing `names`
owner. `TemplateTypeParameterBindingId`, binding/link rows and tables,
`TemplateTypeParameterSourceCollection`, and
`TemplateTypeParameterSourceCollector` are the only added public names.
`TemplateTypeParameterBinding` exposes `definition_block`, `parameter`,
`binder`, `spelling`, `source_range`, and `source_ordinal`; the link exposes
`definition_block`, `type_head`, `identifier`, `binding`, `source_range`, and
`source_ordinal`. Binding-table iteration yields `(id, row)` and link-table
iteration yields rows; no link ID is authorized.

The collector accepts `SurfaceAst`, `ModuleId`, and `SurfaceResolvedArena` and
revalidates the existing arena in both `new` and `collect`, returning only the
existing `SurfaceResolvedArenaError`. It default-denies all but each direct,
unrecovered, unbounded, single-binder `TemplateParameter` and a same-owner
Fraenkel generator `TypeHead`. Exact identifier token/text equality is a
non-inferential structural admission check; duplicate same-owner spellings
retain bindings but produce no ambiguous link. This is not generic template
lookup, alias/shadow resolution, or a `SymbolId`/`NameRef` producer, and it
adds no diagnostic, type, sethood, or checker meaning.

All generator links are globally sorted by source range and node identity and
receive recomputed dense ordinals after every owner is collected. Recovery
anywhere in a candidate `SetComprehension` subtree rejects that link while
leaving independently valid bindings intact. The exact module and test metrics
and verification record are owned by the central contract.

### Template parameter navigation

`TemplateTypeParameterSourceCollector::navigation_at` requires a source-bound
arena. A cursor inside the binder or a linked generator identifier selects one
binding ID and returns its binder and ordered uses in original byte ranges.
Missing or inexact mappings and ambiguous owners yield no result. Other roles,
including template loci, stay outside this lookup.

## Resolver Task 277R2 Fraenkel Generator-Variable Identity

The canonical [Task 277R2 contract](../../task_contracts/en/RESOLVE-FRAENKEL-GENERATOR-VAR-277R2.md)
records one implemented independent structural collection in this existing `names` owner.
Its exact public names are `FraenkelGeneratorVariableBindingId`,
`FraenkelGeneratorVariableBinding`, non-exhaustive
`FraenkelGeneratorVariableUseRole::{Mapper, Condition}`,
`FraenkelGeneratorVariableUseLink`, the corresponding binding/use-link tables,
`FraenkelGeneratorVariableSourceCollection`, and
`FraenkelGeneratorVariableSourceCollector`.

The public-enum policy registration is:

- `FraenkelGeneratorVariableUseRole`

It is `#[non_exhaustive]`; no exception is registered.

The binding row returns resolved `definition_block`, `functor_definition`,
`comprehension`, `segment`, and `binder` identities, exact `spelling`, segment
and binder `SourceRange`s, and its dense source ordinal. The use row returns
resolved `definition_block`, `functor_definition`, `comprehension`,
`role_owner`, `term_reference`, and `identifier` identities, the binding ID,
the copied `Mapper` or `Condition` role, dense global and role-local ordinals,
and the identifier range. Binding-table iteration yields `(id, row)`; use-link
iteration yields rows and has no separate ID. Both tables expose `get`, `iter`,
`len`, and `is_empty`; the collection exposes source, module, bindings, uses,
and the exact diagnostics-free `debug_text` grammar owned by the contract.

`new` and `collect` both validate the complete `SurfaceResolvedArena` and
return only `SurfaceResolvedArenaError`; every identity comes from
`resolved_node_for`. The collector admits only an exact normal single-generator,
single-binder Fraenkel shape. The sole bounded exact-spelling match gives the
binder scope over the mapper occurrence before the binder and the ordered
condition occurrences after it. Binding/use tables and global/role ordinals
are dense and deterministic.

Recovery, non-exact edges or wrappers, multiple generators or binders, nested
comprehensions or binders, shadowing, ambiguity, and unsupported shapes reject
the whole candidate with zero rows. This API carries no template/R1/277B-L
identity and creates no `SymbolId`, `NameRef`, type, sethood, evidence,
diagnostic, or verdict.

## Resolver Task 257C4C2 Exact Nested Fraenkel Identity

The canonical [C4C2 contract](../../task_contracts/en/RESOLVE-FRAENKEL-NESTED-CAPTURE-257C4C2.md)
extends the existing R2 collection without adding a public item or enum
variant. It supersedes R2's nested-comprehension exclusion only for the exact
normal C4C0 source topology. The collection publishes inner `y` then outer `x`
as binding IDs `0/1`, and publishes the inner mapper `x@94..95` as one existing
`Mapper` use whose owning comprehension is inner and whose binding is outer ID
`1`.

The exact extension remains source-structural and resolver-owned. It preserves
complete arena revalidation, resolved-node-only public identities, global
source ordering, dense ordinals, the existing debug grammar, F5 behavior, and
default-deny rejection of malformed, recovered, ambiguous, shadowed, extra, or
otherwise unsupported nesting. Both generator type subtrees must be the exact
normal `Element of NAT` shape; an alternate normal type is not admitted by this
slice. It creates no checker capture, Task-252
occurrence, type/sethood value, request, verdict, diagnostic, installation, or
production route.

## Resolver Task 257C4C8R Exact Nested Multi-Capture Identity

The canonical [C4C8R contract](../../task_contracts/en/RESOLVE-FRAENKEL-NESTED-MULTI-CAPTURE-257C4C8R.md)
extends the same existing R2/C4C2 collection without a public API change. For
the exact C4C7 source it publishes inner `z`, outer `x`, and outer `y` as
binding IDs `0/1/2` in existing global source order, then publishes the inner
bracket mapper's `x` and `y` references as existing `Mapper` links to IDs `1`
and `2` with global/role ordinals `0/0` and `1/1`.

The private candidate remains exact and default-deny: two condition-free
nested comprehensions, three exact `Element of NAT` generator segments, and
the exact `[x, y]` inner mapper only. Complete arena revalidation,
resolved-node-only identities, dense ordering, the debug grammar, F5, and the
one-capture C4C2 branch remain unchanged. This extension creates no capture
table, checker graph, Task-252 occurrence, type/sethood result, diagnostic,
active route, Core identity, or generated parameter/origin.

## Resolver Task 33R Exact Surface Fingerprint

The canonical [Task 33R contract](../../task_contracts/en/RESOLVE-FRAENKEL-CONTAINING-OWNER-33R.md)
adds one private exact surface fingerprint to
`FraenkelGeneratorVariableSourceCollection`. The fingerprint is the complete
deterministic `SurfaceAst::snapshot_text()` consumed by the validated
collector, not the existing count-only debug summary and not a lossy hash. The
immutable `surface_fingerprint()` getter exposes that exact value; collection
equality includes it while the existing `debug_text()` grammar, binding/use
rows, ids, and ordering stay unchanged.

This freshness coordinate lets a later owner receipt reject a structurally
different AST that reuses the same `SourceId`, module, and count profile. It
adds no lookup, display-name association, symbol/definition identity, checker
capture, diagnostic, active route, semantic result, or coverage credit.

## Step 5C.1 variable scope resolution

Only positive argument-free attribute references with one QualifiedSymbol child enter name-only source types; other attribute payloads fail with InvalidShape. Symbol/arity validation and full attribute-instance semantics remain deferred.

`names.rs` owns authenticated `SurfaceAst` variable scope. It derives binding,
reference, capture, and source-order identity and rejects duplicate/forward/
unreserved input; checker `BindingEnv` alone maps this receipt internally.
Type and thesis decisions remain outside the resolver.
The parser root's flat token overlay is metadata rather than a lexical parent;
all true non-root sharing still fails closed. `DefinitionBlockItem` variable
content is outside this proof-scope receipt, including declarations, references,
and statements. Because this receipt exposes one optional thesis, it admits at
most one `TheoremItem`; multiple theorem transactions fail with `InvalidShape`
rather than merging statements under the wrong thesis.

The R-026 public-enum registrations are:

- `SourceVariableBindingKind`
- `SourceVariableReferenceKind`
- `SourceVariableTypeRadix`
- `SourceVariableTerm`
- `SourceVariableFormula`
- `SourceVariableStatement`
- `SourceVariableScopeError`
- `SourceFunctionBinderPosition`

All remain `#[non_exhaustive]`; no exception is registered.

## Unbounded template formal resolution

`resolve_template_formal(&SurfaceResolvedArena, ResolvedNodeId) -> Result<ResolvedNodeId, String>` resolves a supported formal use to its real declaration token. It authenticates source/module/ranges and lexical parents, then resolves preceding type/predicate/value parameters and theorem-quantifier/proof-let bindings within their actual scopes. Same-spelling declarations never merge across owners; duplicate, forward, recovered and foreign references fail closed. Predicate formals are visible only to theorem/algorithm items. This lookup performs no type substitution or proof checking; historical template-generator collection and registration-parameter resolution retain their contracts.
Binary prefix functor patterns admit each distinct written locus after authenticating the head and reserved punctuation; the head itself is not a formal use.
Tests distinguish shadowed theorem/proof bindings, same-name foreign formals and malformed scope/provenance while preserving consistent renaming.
Ordinary callable uses also admit direct `DefinitionParameter` qualified segments, two unique comma-separated binders in ordinary definitions/theorem quantifiers/proof lets, unary non-template functor-pattern arguments, and the outer loci of plain binary functor/predicate/notation patterns under the same declaration-identity, scope and ordering checks. Radix interpretation and field-selector typing remain checker-owned; no prior template or registration profile changes.
A type formal may carry the exact `type extends <TypeExpression>` declaration tail; lookup still returns its real binder token for type positions and selector bases. Bound resolution and object-versus-element interpretation remain checker-owned.

## Source Theorem Builtin Type Reference Candidates
`source_theorem_builtin_type_reference_candidates(&SurfaceAst, &SurfaceResolvedArena, &SymbolEnv) -> Result<Option<NameReferenceResolution>, String>` acquires only the complete stored intrinsic-type-reference batch for the inherited theorem source profile; this is an unpublished prerequisite, not a complete ordinary NameRefTable or ResolvedAst producer.
First call source_theorem_label_reference_candidates and propagate its whole-input errors and whole-call None unchanged. Then reuse the existing private validate_variable_surface_with_mode(ast, true) for complete original source/range/parent/recovery/reachability checks, including the flat root token overlay; Map its existing enum error through Debug into the new API's internal String, without adding Display or public diagnostics. Do not duplicate either admission or perform variable lookup, thesis/statement projection or proof checking merely to acquire type sites.
Each stored TypeExpression must have exactly one direct TypeHead; that head must have exactly one ReservedWord token with exact spelling set or object. Type-expression, head and token ranges must be the same nonempty original range. Attributes, named/qualified heads, arguments, extra/missing/malformed children or any stored TypeHead outside those admitted expressions refuse the whole batch. Reuse the validated original structure and require complete head coverage; never filter unsupported heads into a partial table.
This operation is the production assignment owner of the two intrinsic resolver BuiltinId values: set maps to builtin:type:set, object to builtin:type:object. These fixed identities denote the two radix-types of spec3.3/3.4; they are not source SymbolIds, ATP predicate names or an assertion that a prior catalogue existed. Their reserved type syntax is separate from edition-enabled implicit-prelude spelling fallback. Existing arbitrary BuiltinId construction and generic name lookup remain unchanged.
Create each NameReferenceCandidate from the actual TypeHead's arena-mapped node, original range/spelling and unchanged structural arena origin. Use original range start for deterministic site ordering, without inventing a semantic declaration ordinal. Resolve the whole actual batch through existing SymbolNameResolver with the two fixed BuiltinNameProjection values and no ordinary declaration projections: this slice handles intrinsic reserved type keywords only. Preserve its actual table ids/sites/origins/BuiltinRef outcomes, without a new table/codec or guessed node id. Missing correspondence yields None; no-type sources yield the real resolver-produced empty batch.
Tests append exactly two source_theorem_builtin_type_reference_candidates_* families in existing labels/tests.rs, reusing its unchanged genuine Frontend helper. Use original private/public theorem, lemma and open/assumed sources plus genuine object/mixed-type and type-free source variants. Independently fix literal type positions/spellings, canonical builtin ids, actual TypeHead membership/mapped sites and original arena origins; check complete result, replay/input preservation, private-owner inclusion and absence of local-variable/citation/declaration rows. Reuse lower lookup and scope matrices rather than duplicating them.
Source-derived negatives rebuild actual AST/arena/environment/collectors and prove inherited label-reference admission remains Some before testing new type shape/token/range/coverage refusal or existing structural errors. Include a supported head beside an unsupported head so partial filtering fails, plus representative inherited unsupported profile and correspondence-error-before-admission. Admitted type-free source proves a real empty table; no handcrafted positive owners, fake builtin catalogue, semantic state or acceptance.
This supplies only intrinsic type-use metadata. Other ordinary names/attributes/constructors/operators/imports, separate local-variable binding receipts, full semantic attachment/ResolvedAst/SymbolEnv/summary production, parser/capture/current-runtime authentication, public diagnostics, services/phase15/publication, proof acceptance/witness/footprint/reuse/cache/Doc and Steps6–8 remain separate owner work. No type compatibility, prelude activation or mathematical behavior changes.

## Algorithm ordinary variable occurrences

The bounded range/collection profile resolves written bounds/domain/step outside the loop and the implicit binder, equality invariants and assertion body in a distinct loop scope. It retains real binder identity without a declared element/Nat type; the binder cannot escape. One top-level loop then return is supported; processed, nested loops and body declarations remain refused. Typing and collection classification are separate authorities.
`SourceVariableScopeResolver::resolve_algorithm_occurrences(&SurfaceResolvedArena, &SymbolEnv) -> Result<ResolvedVariableScope, SourceVariableScopeError>` authenticates the complete original source and unaugmented environment through the existing symbol-source validator, then structural/recovery/parent validation. Root flat tokens are metadata; other sharing fails. This explicit profile leaves all existing proof occurrence methods and definition exclusions unchanged.
For unary object/set signatures, resolve ordinary declarations and uses. Checker owns typing, contracts, control flow and snapshot capture. Admit optional terminating/ensures, current flat initialized var/const/ghost declarations, assignments/assertions/returns/breaks, flat snapshots, bounded while and nested if references, literal fail and runtime bare-set choice, without imposing later CFG/ghost/termination decisions or admitting wider syntax. Object if branches contain only return/literal-fail/if; branch-local declarations and snapshots remain refused.
Use existing sealed scope/binding/reference types. Add binding kinds `DefinitionParameter`/`AlgorithmLocal` and reference kinds `AlgorithmParameter` (header lookup)/`AlgorithmAssignmentTarget` (write lookup); ordinary reads remain `Term`, all three have no arity. Bindings retain actual binder tokens/ranges, dense declaration-order ids/ordinals, no captures/arity, the written object/set parameter radix and untyped locals; thesis is None and statements empty.
Definition scope is the actual definition-node index path; body scope appends its actual body-node index. A formal becomes visible after its DefinitionParameter ends; each local after its VariableBinding ends. Same-body duplicates fail, inner shadowing succeeds, and `var a := a` resolves its initializer to the outer formal. Dense ordinals are neither source offsets nor Checker ids.
Cover every header identifier, initializer/assignment RHS/equality/while/invariant/return TermReference and assignment Lvalue with actual source identity/range/spelling/scope/target, ordered by source position. Ensures ordinary references see only definition scope. Exclude ONLY actual ensures-special-result sites, source algorithm/snapshot names, builtin type heads and bare-set choice; an ordinary body or no-ensures parameter named result is still resolved normally. No synthetic result binder or snapshot capture receipt is created.
Malformed/module/source/recovery/environment/unsupported/unresolved input refuses the whole result through existing scope errors; duplicate/unsupported shapes use InvalidShape and unknown/forward references UnresolvedReference, without new public diagnostics. Checker maps these failures into its existing unsupported-source policy. Tests use genuine original Frontend/AST/arena/collector inputs and independently fixed declaration/use tables, negative structural/environment/visibility controls and unchanged consumer outputs.

The bounded Algorithm-occurrence profile also accepts the exact explicit base.boolean import and Boolean type heads, retaining ordinary object profiles. Reserved true/false NumeralTerm nodes are values, not variable references. Spelling supplies no mode or foundation authority; Checker/VC must authenticate the selected source declaration. In the terminating Boolean header the optional label contributes no variable occurrence.

Following theorem items stay outside the Algorithm variable scope. Their original declarations and ranges remain available to Checker.

Boolean occurrence transport supports repeated requires/ensures, unsafe markers, negated equality, literal failure and branch assignments. Requires uses remain in definition scope. Ensures and their attached checker operands share the parameter and candidate result scope. Body locals are unavailable there. One optional preceding structure declaration supplies no algorithm binding. Constructor scalar arguments, every Kuratowski component reference, field-selector roots and both tuple Lvalues retain their original source sites and actual local binding identities. Checker authenticates constructor/field ownership, fixed Boolean types, decomposition and mutable destinations; Resolver grants no proof or storage authority.

Keep imports outside variable scope regardless of the position of the explicit Base import. Descend into each executable application operand. The locked module resolver owns the callee and qualifier.
