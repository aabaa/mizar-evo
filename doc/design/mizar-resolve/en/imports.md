# Module: imports

> Canonical language: English. Japanese companion: [../ja/imports.md](../ja/imports.md).

Status: task R-009 implements canonical import graph construction and cycle
rejection over already-resolved canonical candidates. Task R-010 implements the
resolver-owned source-shaped path candidate seam for alias binding,
relative-prefix interpretation, namespace/package binding, and explicit
unresolved-import recovery feeding that graph layer. Parsed import collection
now belongs to the bounded producer below. Full recovered-directive collection
remains later resolver work; bounded module forwarding is covered below.

## Purpose

This module specifies resolver-owned semantic import and export resolution. It
turns parsed import/export directive shapes and the phase-0 module index into a
deterministic import graph, `ResolvedImport` entries, `ResolvedExport` entries,
and recoverable unresolved-import records.

Ordinary resolution does not pre-scan, tokenize, parse, discover packages,
load source files, or construct the build-side module index. Frontend
preprocessing may shallowly pre-scan candidate import stubs so tokenization can
load provisional lexical summaries, but those stubs are not authoritative.
Semantic import resolution revalidates every import from `SurfaceAst` before it
publishes resolver output. Only the separate [original module comparison](#original-module-comparison)
invokes the lexer and frontend parser directly on caller-supplied text.

## Provisional Frontend Candidates

`ImportPathCandidate::from_frontend_imports(&LexicalEnvironmentRequest)` returns
`Option<Vec<Self>>` for trusted, unchanged frontend pre-scan stubs. It preserves
request order as ordinals, components, relative prefixes, aliases and their
ranges, and each stub's range. One source segment denotes a direct path; two
retain branch base/member provenance. Other segment counts, mismatched request
source ids or reversed ranges reject the entire batch; empty input succeeds.
The method does not authenticate source text or decide import legality.
The request carries no pre-scan diagnostics or AST recovery markers: partial
stubs remain provisional and do not assert recovery-free syntax. Existing
candidate recovery defaults are unchanged. Formal resolver publication must
recollect and validate imports from `SurfaceAst`; this method neither builds a
semantic graph nor provides lexical summaries or artifact access.

## Parsed Import Candidates

`ImportPathResolver::resolve_frontend(&FrontendOutput<SurfaceAst>, &SourceUnit)` returns `Option<ImportPathResolution>` for trusted, unchanged frontend output and its expected source. Require source equality, matching source identities, an AST/key, no recovery anywhere, and a complete ordered parsed/prescanned import correspondence including alias/branch provenance and source-valid token framing. Resolve the resulting candidates under the source package/module identity using the existing path resolver. Unresolved paths remain typed results; malformed correspondence returns None, and an empty prelude gives an empty resolution. AST-key presence is not sealed provenance: the driver/IR retain currentness, parent authentication and diagnostic admission, including the E0022-only continuation. No complete graph, summary readiness, canonical storage or phase-completion credit follows.

`ImportPathCandidate::from_surface_ast(&SurfaceAst)` returns `Option<Vec<Self>>`
from a trusted, unchanged parser output. Walk the represented `Root` →
`CompilationUnit` → `ItemList` chain and collect its top-level import prelude
in source order; do not promote nested directives into module imports. A valid
unit without imports returns an empty vector. A missing or unsupported root
chain, an import after a non-import item, a recovered top-level item, or a
malformed/recovered import subtree rejects the whole batch. This includes
top-level ErrorRecovery nodes: a skipped late import cannot be distinguished
from other skipped syntax using this AST alone. Recovery nested inside other
represented non-import items is outside this projection.
For traversed import nodes and their provenance, require the AST SourceId,
ordered ranges contained by their parent ranges, and existing child references.
This checks structural provenance, not source text, UTF-8 positions or arbitrary
AST authenticity. Source loading, parser recovery and sealed-output binding
remain with their owners.

Decode represented direct/relative paths, alias declarations and branch members
using the existing parser shapes. Validate represented token framing as well as
recovery flags: require the import keyword and final semicolon, complete comma
separation, completed `as` aliases, and branch punctuation/closing brace. Parser
diagnostics can omit recovery nodes; missing syntax never becomes a clean
candidate merely because its remaining structural children look valid.
Preserve candidate range, raw path components,
relative prefix, alias and its range, and expanded branch base/member ranges;
assign consecutive ordinals across the complete prelude. Fail rather than
invent candidates for unsupported import shapes. Reuse the existing semantic
path resolver after collection; this method decides no module existence,
namespace binding, alias legality, export visibility or cycles.
The active declaration-symbol runner consumes this producer instead of owning
its AST walker. This clean-import subset does not implement the full Pass A
recovered-directive representation, public diagnostics or resolver publication.
Existing branch/alias/recovery source fixtures retain their intent; focused
producer tests cover empty/mixed preludes, relative forms, top-level boundaries,
malformed structure and source/range mismatch without new language assertions.

## Original module comparison

`compare_original_predicate_owner` checks `ComparisonModule` metadata against
caller-pinned originals (§§12.3–6). The caller establishes the Git tree and
byte SHA-256 inventory. Check the tree, full repository path, session text
hash and distinct source IDs. Compare every ordered relative import and
explicit alias with its parsed UTF-8 range. Derive the target from the
importer's directory and reject missing paths, conflicting qualifiers and
cycles before inspecting declarations.

In dependency order collect labeled prefix predicates and mathematical
functors, plain Structures with distinct stored `set` fields, and ordinary
theorem declarations (§§5.2, 9.1, 10.1, 16.2). Retain original name,
declaration and pattern or statement ranges. Resolve bare parameter and
result types to `set` or a unique earlier local or directly imported
Structure identity. Keep private shapes local and refuse private Structure
types in public signatures. Pass only matched public lexical shapes to
direct users in memory. Reject unsupported declarations and nested fields
at their original byte ranges.

Select only a unique public prefix predicate, local or directly imported,
with exact unqualified sites in theorem statements or predicate definientia.
Exclude proof tails and forwarding. The checker owns
[operand comparison](../../mizar-checker/en/source_sequent.md).
This source comparison creates no package, locked resolver, published
summary, proof or citation and checks neither argument domains nor guards.

For #298, `compare_original_predicate_arguments` separately compares source
identities on that same inventory (§§5.1–2, 5.7, 9.1, 12.5, 16.2). Include
`open theorem` statements as locations only. Resolve every stored field at
its declaration to `set` or a unique earlier local or directly imported
Structure. This order excludes cycles. Reject private types in public fields,
forward references and unsupported or ambiguous domains at the source.
For each selected call, match written loci to declaration binders and find
each actual's nearest explicit parameter or quantifier binding. Record every
selector in order with its use, original owner, member, declaration and result
domain. Require exact final identity, including for bare variables. Reject
unknown fields, selection from set and Structure-to-set conversion. This
comparison grants no proof, fact, citation, artifact, cache or execution
authority and leaves locked graph checking unchanged.

For #299, `compare_original_formulas` selects public open statements and
predicate bodies by original path, label and declaration range (§§9.9,
14.3–5, 14.7, 16.7.1). Preserve the whole selected expression, including
grouping, universal conditions, existential scopes, typed binding sites,
primitive membership, projections and each call's written-to-formal map.
For the original ledger, retain prefix `not` and the written `=` between
a bound set and a set-valued functor call, including both operator sites.
Keep the failed-key and row quantifiers separate. Other equality shapes
remain unsupported. Neither clause discharges the ledger obligation.
Resolve calls against earlier local and direct public declarations. Reject
private roots, missing types, unsupported subexpressions and non-set
membership targets. Other bodies and proof tails supply no evidence.

DG’s opt-in `compare_original_obligation` consumes three such roots in one
inventory (§§4.5, 9.9, 14.4, 14.7). For a guarded universal with a second
guarded universal goal, match the outer call to its predicate definition.
Require an existential body whose first conjunct calls the selected support
predicate with every witness. Apply the [typed substitution](../../mizar-checker/en/source_sequent.md#comparison-only-typed-instantiation-proposal)
once per call, including under restrictions. Source binding sites distinguish
shadowed names. Keep the original roots alongside the two whole instances so
both replaced occurrences and actual operand ranges remain available.

The callback receives the outer, witness and goal bindings, both local
conditions, the hypothetical instances and the unresolved goal. Reject
missing guards, extra calls and all functors, including named codes.
The `dg_` synthetic tests cover crossed slots, nested projections and these
refusals. No witness, definition equivalence or implication is verified.

At Formal `fd43b57`, the guard of `TrDefinitionDeclarationBoundary` maps
to `TrDefinitionIntroductionDef` slots 0,2,3,1,4 through 14 (`goals` to
`M`). Inside its existential, `TrSupportDef` takes `O,static_keys,stat`
for `O,D,K`. The first goal needs the right-to-left implication of its
final equivalence to put each static key in `stat`, then the introduction
condition on `stat` to reach `L.declaration_event`. The second matches
the final condition on the introduction's own `K` and `L.extension_event`.
These are unresolved obligations. The checker's locked definition replay
requires an ordinary theorem header and excludes Structure parameters on
functors such as `tr_declaration_stamp`. Its body also passes Structures
to set-only `fol_pair` (staged_origins.miz 85–86). Keep the comparison
outside replay, admission, citations, artifacts, caches and qualification.

## Inputs

- `SurfaceAst` import and export directive nodes, including source ranges,
  source order, and recovered syntax markers.
- The current module's canonical `ModuleId`.
- `ModuleIndexInput` from task R-007, backed by the build-side
  `ModuleIndexProvider` contract.
- Source-backed summaries for current-workspace modules and dependency summary
  projections. Artifact-backed dependency projections are supplied by R-024
  through canonical `mizar-artifact` `ModuleSummary` consumption; imports does
  not define an artifact schema.

Malformed or recovered syntax remains visible to this phase when the parser can
produce a `SurfaceAst` node for it. If the parser cannot produce a directive
node, the resolver does not invent a semantic directive.

Task R-009's graph builder starts after path resolution and therefore accepts
only canonical source/target module identities. Its node universe is the
explicit set of source modules passed to the builder plus their canonical import
targets. A zero-import module that should participate in graph ordering is
passed as an explicit empty candidate set. Unknown source or target modules are
invalid builder inputs; final semantic unresolved-import recovery is owned by
task R-010.

## Outputs

The import phase produces:

- one import-graph node for each module participating in semantic import
  resolution;
- import edges from the current module to successfully resolved dependency
  modules;
- a deterministic topological order for resolved acyclic graph nodes;
- `ResolvedImport` records for syntactic import candidates, including source
  range, source-order ordinal, canonical target module when available, optional
  local alias, and resolution status;
- `ResolvedExport` records for syntactic export candidates, including source
  range, source-order ordinal, canonical target when available, and resolution
  status;
- unresolved-import records that preserve the failed path spelling, source
  range, failure class, and any partial namespace/package candidate useful to
  later diagnostics.

Unresolved imports do not abort the module. The resolver records the failure,
omits the unavailable graph edge and imported export surface, and continues
with independent imports, exports, and local declarations.

The current `ResolvedAst` data shape contains a minimal unresolved-import record
with spelling, range, and failure class. The richer unresolved fields described
below are the design target for tasks R-009 and R-010; implementation may land
them incrementally without changing the semantic contract.

## Two-Pass Contract

### Pass A: Candidate Collection

Candidate collection walks parsed module-level import and export directive
nodes in source order. It records only syntax that the parser has represented in
`SurfaceAst`.

For each import declaration, Pass A records:

- source range and source-order ordinal;
- raw module path components;
- relative prefix (`.`, `..`, or none);
- optional alias spelling and alias range;
- recovery state if the directive is malformed but represented.

Branch imports expand into one candidate per branch member. Each expanded
candidate retains both the branch member span and the shared base path
provenance so diagnostics can point at the precise member without losing the
source context.

Pass A does not decide module existence, package identity, alias legality,
visibility, export validity, or cycles.

### Pass B: Semantic Validation

Semantic validation resolves collected candidates against `ModuleIndexInput`.
It:

- maps absolute imports through namespace roots and namespace bindings from the
  build-side module index;
- maps relative imports from the current module identity;
- binds aliases as local namespace spellings;
- validates export targets and private-item restrictions as far as currently
  available symbol/export summaries permit;
- builds import graph edges for resolved module imports;
- rejects import cycles;
- emits resolved and unresolved records in deterministic order.

Frontend import stubs and provisional lexical summaries may explain why a token
was classified during parsing, but they do not validate semantic import
legality. If frontend and resolver disagree, resolver output is authoritative
for later semantic phases.

When semantic validation rejects an import that contributed provisional
lexicon entries during frontend processing, resolver output must preserve enough
provenance for downstream consumers to mark dependent token classifications as
tainted. Batch verification suppresses semantic commitments that depend on
tainted lexicon provenance; LSP recovery may still use the tokenization for
navigation and follow-on diagnostics.

## Module Path Resolution

Import path resolution follows this order:

1. A path with `.` or `..` is relative to the current module and package.
2. A path whose first component matches a namespace root or package-name
   binding in the build-side module index is cross-package and resolves through
   that binding.
3. An unprefixed path that does not match a namespace binding is package-local
   and resolves against the current package.

Cross-package imports ask `ModuleIndexInput` for the matching package, then
resolve the remaining path components to a canonical module identity. Local
import aliases and source spelling are never part of the canonical `ModuleId`.

Package-local and relative imports use only the current module's package and
path:

- `.` resolves from the current module's containing module directory.
- `..` resolves from the parent of the current module's containing module
  directory.
- an unprefixed package-local path resolves from the current package root;
- Escaping the package root is invalid.

Resolver path candidates encode module-path components with `.` separators in
the current `ModulePath` string representation. This component encoding is a
resolver-side seam for task R-010; parser syntax ownership remains with
`mizar-parser`/`mizar-syntax`.

Branch import members inherit the base path's absolute or relative context.
The grammar currently provides only `.` and `..`; resolver behavior for deeper
relative prefixes is out of scope until parser syntax changes.

If an unprefixed first component could be interpreted both as a package-local
module component and as a namespace/package binding, the namespace binding wins
for cross-package import. A package-local module with the same first component
remains reachable through an explicit relative import.

Package-local fallback applies only when no reserved namespace root and no
package-name binding match. If a reserved namespace root matches but has no
binding, the import is unresolved as an unknown namespace/package. If a
package-name or namespace binding matches but the remaining module path is
unknown, the import is unresolved as an unknown module; resolver does not fall
back to a package-local path.

## Alias Binding

An alias is a local namespace spelling for the imported module. It never changes
canonical module identity, exported module identity, graph order, or artifact
identity.

Alias binding rules:

- an import without `as` is visible through its canonical final module path
  component;
- an import with `as Alias` is visible through `Alias` inside the importing
  module;
- duplicate import declarations that resolve to the same canonical module are
  preserved as source records, while downstream import closure uses one
  canonical graph edge;
- duplicate aliases that point to different canonical modules are rejected
  deterministically; task R-010 marks every member of the conflicting alias
  group unresolved and emits no graph edge for that alias group;
- aliases that collide with reserved namespace roots are rejected
  deterministically by task R-010;
- aliases that collide with already-bound imported namespace spellings are
  rejected deterministically once later import/name integration provides those
  namespace bindings to this phase.

The resolver may keep crate-local failure classes for alias conflicts, but it
must not invent public diagnostic codes until the resolver diagnostic-code gap
is closed.

Task R-010 source-shaped candidates preserve the explicit alias range, branch
base/member provenance, and parser-recovery flag when the caller provides them.
This preserves diagnostic provenance without making the resolver own parser
syntax traversal.

## Export Resolution

`ResolvedExport` represents export directives after semantic validation.

The resolver validates that:

- an exported module path resolves to a known module;
- an exported import alias names an import that was successfully bound;
- re-exported modules and symbols are public according to available summaries;
- private items are not copied into an export surface.

Detailed symbol and label export validation grows with the later name, label,
and symbol tasks. Until those tables exist, this phase records unresolved or
pending export targets rather than manufacturing checker-owned facts.
Export failure records include unresolved export targets and illegal private
re-exports as crate-local failure classes until public resolver diagnostic
codes are specified.

## Cycle Policy

Import graph cycles are forbidden. After resolving module import edges, the
resolver detects strongly connected components. Any component with more than
one module, or a self-edge, is rejected as cyclic.

Cycle records are deterministic:

- modules in a cycle are ordered by canonical `ModuleId`;
- edges are ordered by source-range offsets, source module as the stable
  source-file proxy, and then canonical target module;
- cycle records are ordered by the first retained cycle edge's source-range
  offsets, source module as the stable source-file proxy, target module, and
  source-order ordinal. For R-009 all cycle records have the same crate-local
  cycle failure class, so equal source positions use that edge candidate key
  directly.

Cyclic imports make the affected graph edges unavailable to later import and
name resolution. Acyclic modules outside the rejected cycle remain available.

The topological order contains resolved acyclic modules only. R-009 also keeps
the accepted `ImportGraph` node and edge lists to that acyclic portion; cyclic
modules live in `ImportCycle` records until the caller decides how to degrade
later phases. Unresolved module imports and rejected cyclic components are
omitted from that order and retained as unresolved/cycle records with source
provenance. When several modules are ready at the same time, the order is by
canonical `ModuleId`.

Task R-010 filters unresolved path candidates before calling the task R-009
canonical graph builder. Unknown canonical modules remain invalid direct graph
builder inputs.

## Unresolved Imports

Unresolved imports are first-class resolver output, not missing entries. Each
record preserves:

- the original source range and path spelling;
- normalized path components and relative prefix, when parseable;
- source-order ordinal;
- failure class;
- any partial package, namespace, or module candidate that was found before the
  failure;
- recovery state inherited from the parser when applicable.

Spec §22.3.5 assigns E0220–E0225 to six import meanings; records remain
crate-local outside the driver-owned E0022-only diagnostic continuation, which projects E0220–E0224. E0225 registry adoption remains deferred. Required classes include unknown namespace/package, unknown module,
relative import escaping the package root, malformed recovered directive,
duplicate alias, alias/root conflict, unavailable dependency summary, illegal
import candidate state, and import cycle.

Task R-010's interim `ImportPathResolution` stores the path-candidate subset of
this recovery information as resolver-owned source-shaped records and can
project only successfully resolved records into `ModuleImportCandidates`.
Dependency-summary and cycle failures remain separate later/graph-layer records.
The existing `ResolvedAst` import table still contains the minimal unresolved
import shape from task R-004; full `ResolvedImports` integration is paired with
the later source-walk and import/name tasks rather than invented here.

## Public Diagnostic Projection Prerequisites

[Spec §22.3.5](../../../spec/en/22.error_handling_and_diagnostics.md#2235-module-import-resolution) owns draft cardinality, source ranges, identity and atomic conversion policy. The producer must use actual current parser output bound to its loaded source, snapshot and module identity; `from_surface_ast` checks structure but not text authenticity. Cycle projection also needs every participating source and its retained graph edge, while the builder's existing offset-first cycle ordering remains unchanged.

Lower-stage tests can parse real source with `MizarParserSeam`, collect AST imports, resolve them through a typed module index, and build a graph without claiming driver publication:

| Meaning | Source seed and required index setup |
|---|---|
| E0220 | `import mml.no_such;`; no `mml` root binding |
| E0221 | `import dep.missing;`; bind `dep` to a package but omit its `missing` module |
| E0222 | `import ..common;` from root module `app.main` |
| E0223 | `import dep.logic as shared, .util as shared;`; bind `dep`, index `dep.logic` and local `app.util` |
| E0224 | `import dep.logic as mml;`; bind `dep`, index `dep.logic` |
| E0225 | `app.main` imports `.util` and `app.util` imports `.main`; separately, `app.main` imports `.main`; index both local modules |

Also exercise two absent `dep` branch members sharing one directive range, alias-peer multiplicity, cross-source cycle binding, self-cycle, and input permutation. Assert exact source slices after comments and multibyte text; reject foreign SourceIds, reversed/out-of-bounds/non-UTF-8 ranges, missing sources, mixed snapshots, unknown/unallocated classes and failed draft construction with no partial batch. The `mml` seeds reflect spec §12.2.1. Existing source corpus covers E0221/E0223 meanings only and no public codes. A28 Frontend seals clean output only, and lexical pre-resolution can emit E0022 before a failed-import AST is sealed. The driver E0022-only route projects E0220–E0224 from authentic live source without sealing failed output. Broader resolver and E0225 tests still require a complete semantic input/graph route, workspace lexical-summary production and remaining registry/bridge adoption.

## Determinism

Resolution is deterministic for equivalent source, module-index input, and
available summaries.

- Source-order candidates are used for conflict checks and user-facing
  provenance.
- Canonical graph edges are deduplicated after source-order conflict checks and
  sorted by source `ModuleId`, target `ModuleId`, and retained source
  provenance. Cycle-record edges are sorted by source-range offsets, source
  module, and then canonical target module; cycle records are sorted by their
  first retained cycle edge.
- `ResolvedImport` and `ResolvedExport` records preserve source-order ordinals
  and expose deterministic iteration.
- Unresolved records are sorted by source-order ordinal, then source range,
  failure class, and stable candidate key. Cycle records are sorted by source
  range, failure class, and stable candidate key.

## Public Enum Forward-Compatibility

Task R-026 applies the frontend task-25 public-enum decision procedure to this
module. All public resolver-owned enums in `imports` are forward-compatible API
surfaces and must remain `#[non_exhaustive]`:

- `ImportPathPrefix`
- `ImportPathFailureClass`
- `ImportGraphBuildError`

No exhaustive public enum exceptions are owned by this module. Downstream
consumers must keep wildcard or fallback arms; resolver-internal matches may
remain exhaustive over the currently represented variants when implementing the
specified behavior.

## Boundary Notes

- Parser and syntax crates own directive syntax and recovery shape.
- Frontend and lexer crates own shallow pre-scan, tokenization, and provisional
  lexical summaries.
- `mizar-build` owns package planning, module discovery, namespace bindings,
  and the build-side module-index provider.
- The resolver owns semantic import/export validation, graph edges, alias
  bindings, cycle rejection, and unresolved-import representation.
- Checker, type, proof, and artifact crates own later type facts, proof facts,
  and persistent artifact schemas.

## Published import view

`ImportPathResolver::publish_frontend(output, source, summary_reader)` validates complete same-source import/export inventories and publishes immutable `PublishedImportView` projections. The reader receives canonical module and optional required interface hash; its caller owns captured dependency acquisition. Strict reuse validates index/content/module/schema/interface binding and public typed lexical envelopes. Local aliases never change canonical identities; duplicate source occurrences and conflict/unresolved outcomes are retained. Such outcomes make `visible_surfaces()` unavailable, distinct from a complete-empty view.

Resolved imports expose source binding plus canonical public summaries through an acyclic module-forwarding closure. Missing/private/item-level/cyclic forwarding or dependency mismatch withholds the covered product. Every consumed summary interface is retained; foreign rows are never rehomed in a facade. Authenticated source exports retain their ranges and canonical targets. `visible_symbols()` and `visible_labels()` return unchanged canonical rows with resolver-computed qualified components: the importing alias plus row-relative namespace/name, including forwarded surfaces without an extra facade namespace. Unrepresentable names, namespace mismatches or missing label owners withhold the whole view.

`compose_summary(source_base)` requires matching source module/hash, an available complete visible product and no prepopulated forwarding/dependencies. It preserves source-owned rows, adds explicit forwarding and consumed interfaces, then validates and refreshes the interface hash. The caller owns source-base authenticity. These products grant no checker/native acceptance or publication currentness.

## Locked source interfaces

`ModuleResolver` reads each importing package's
own root and dependency names from locked Cargo metadata. It builds the reachable
Session disk graph before parsing uses. `load_with_frontends` lets a caller
observe each authenticated Frontend output and disk witness during that load.
Discard observations on failure. In dependency order, the frontend sees
public notation through direct imports and explicit forwarding. Equal spellings
retain their original keys for use-site selection. The virtual core contributes
only edition-bound primitive identity. An explicitly imported or forwarded core
summary must exactly match the regenerated prelude. Inline predicate applications
outside this profile fail at resolution with `name.unsupported-application`.

For one CLI dispatch, Resolver’s `LockedWorkspace` exposes Build’s locked offline selection read-only. Driver can load single-source, dependency-free local members against that selection with the captured manifest and lock hashes and expected source. Imported entries still use fresh intake. The selection cannot replace any [freshness check](../../performance_optimization_roadmap.md#cargo-workspace-freshness). Extend the workspace process test to count queries and reject temporary sibling drift at each recheck without reporting sequents.

The resolver composes public headers and labels with the published view. A supplied
canonical summary must reproduce the source module, source hash and entire composed
interface, including dependency hashes. The resolver retains the original declaration
and binding nodes for Checker. `ModuleResolver::import_views` exposes each module’s
own published view in dependency order. The last view is the entry’s `imports()`.
`references_and_selectors` selects the original module within this locked graph.
Its reference table uses that module's lexical parents, active local declarations,
visible aliases, and signature-specific shadowing for calls and predicate notation.
A prefix segment contributes its head as one occurrence. Predicate, Functor,
Mode and Attribute labels share the citation namespace with theorem and lemma labels.
Keep the lemma role and optional status in the public signature, without a
proof body or proof status. `references_in(Some(id))` limits occurrences to
one entry Algorithm while retaining the module's prelude and lexical scopes.
Prefer a completed current-module label for a bare citation. Count each
visible imported origin once, even through several aliases or re-exports.
Bare and qualified terms distinguish nullary Functors from named prefix
applications. Match the original pattern and compare local and imported
Functor argument signatures independently of result type. Keep Algorithm
targets distinct. `ModuleResolver::binding` returns the lexical type or the
inferred local's binding node. An ensures clause binds `result` to its
own Algorithm's return type. A missing public spelling can still denote an
inaccessible private declaration. A hidden qualifier cannot fall back to an
import. Resolution grants no proof credit.
[Functor property clauses](symbols.md#source-lexical-contribution-producer) stay
with the original definition. They supply no exported symbol or admitted law.

For a simple reference in a supported loop body, `ModuleResolver::source_collection_binder`
returns the nearest visible collection variable's declaration token in `Ok(Some(id))`.
It returns `Ok(None)` if no such binding applies, including when a local or range
variable shadows it. Unsupported scopes yield `name.unsupported-scope`.
This source query establishes no type, proof acceptance or execution eligibility.

The query `ModuleResolver::public_inventory` returns public rows for the
alias, theorem, predicate, functor, attribute and mode profile. Include alias
template parameters and respect explicit visibility. Definition assumptions
and suffixes contribute no separate rows. Withhold the inventory on unsupported
items or failed alias expansion. Consumers still need Checker for formulas
and definitions.

`ModuleResolver::alias_binding_type` first checks the ordinary value binding in
the site's module. It follows validated parents to enclosing definitions only.
A preceding open template formal hides the name unless a nearer value binds it.
Checker uses this lookup for alias names, qualifiers and value arguments.

Mode, attribute, functor and structure heads use their exported lexical spelling.
A public structure without parameters, defaults or properties contributes one
signature with every stored field in declaration order. Selectors remain with
their owner. Loading the signature grants no construction or selection rights.
`ModuleResolver::plain_structure` looks up a bare type at its declaration site.
Use earlier local declarations, then that module's visible public surfaces.
Deduplicate by original symbol. Include ordered Structure identities in
signature comparisons for shadowing. The token-only `signature` query
rejects such domains. A bound Structure receiver hides a module qualifier.
Bind `it` only within its own unconditional Functor `means` formula.

Include the original owner of a plain Structure Algorithm result in the signature.
In a proof block, a labelled proposition becomes visible after its statement ends.
Bare citations in the block and its children use that scope. Reject competing labels.
Local evidence never enters the module symbol table. Bindings from `let`, `consider` and
`given` apply to their conditions and subsequent uses within the block.
`references_and_selectors` reports fields on inferred locals hiding qualifiers
so Checker can require the original field even on a bare return.
`is_reexport_only` requires just imports and exports, including an export.

Registration headers include preceding parameters and carry no proof status. A terminating label has its own exported label row pointing to the Algorithm origin. Citation resolution selects the label and executable lookup selects the ordinary name. The current interface check covers the loaded sources, including forwarding modules.

Attached checker roots and nested data calls use the same locked original Algorithm references as body calls. Recipe arguments resolve in header scope with the generated result available; body locals remain unavailable. Following ordinary local theorem applications and earlier theorem citations keep their existing identities.
