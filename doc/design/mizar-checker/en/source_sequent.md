# Source sequent checking

Canonical language: English. [Japanese companion](../ja/source_sequent.md).

`SourceSequentCheck` is the opaque checked local or importing sequent.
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

No proof is accepted. General root selection and Kernel
candidate authentication remain with their owning phases. Test families cover
the actual Base client, omitted inclusion, premise authorization and budget,
competition, typing, provenance, alpha renaming and determinism.

`check_predicate_contract` checks the complete standalone public definition.
`check_imported_source_sequent` shares this definition check and the local
theorem check. It requires one import, one theorem and one explicit citation.
The resolved predicate occurrences and citation must all select the same
original declaration. Preserve its source and the local citation range.
Only the defining equivalence enters the proof context.

`check_module_references` separately consumes the entry module's original use
sites from `ModuleResolver`. Imported targets retain their declaring package
and module. Symbol anchors select the original declaration. Match nullary and named
prefix Functors against their patterns. Collect the object/set result of each
occurrence from its original header before checking nested operands, including
the initializing Functor of an inferred local. Its guard remains a definition
obligation. Prefix and binary infix predicates require their declared pattern.
Check ordered operands including repeats against the enclosing definition
bindings in pattern or Algorithm parameter order. In the whole-module
reference check, predicates, Functors and Algorithms returning set or a plain
Structure can take plain public Structures. Resolve each nested field's type
at its declaration, including through inferred local copies. Both set and Structure
widen to object. A Structure cannot supply a set. Check every enumeration
element as an object and the enumeration as a set. In an unconditional
Functor `means`, check `it` at the declared primitive result type.
Reject duplicate formals, templates, complex types and unbound operands.
An Algorithm call supplies no mathematical operand. Boolean execution requires
an Algorithm declaration even when a Functor has matching types.
Arity and binding/type failures report `checker.arity` and
`checker.operand-type`. Unsupported application shapes report
`checker.unsupported-application`. Primitive membership uses its resolved core
identity. Citation checking authenticates the target declaration without
inspecting proof bodies. This reference check returns the same occurrence table
and supplies no proof, contract, body-validation or executable admission credit.

`check_set_module` checks every Algorithm block after a mathematical prefix.
Bind grouped parameters by declaration token and type, even when their type
node is shared. Require an earlier original Algorithm for each executable call.
Keep each plain invariant between the while condition and body in source order.
Allow a nonempty list of assignments. Refuse loop decreases and justifications.

`check_staged_definitions` replays declarations and emits a non-citable
`Assertion` goal per top-level set checkpoint in each staged body. Close
the goal over its inputs, requirements and earlier assertions in order.
A straight-line copy refers to its current input slot. Later writes leave
existing facts unchanged. Reject other steps before a checkpoint, including loops.
An assertion may use mathematical Functors and explicit `by` citations.
For assertion replay include public theorem slots from visible originals.
Check their proofs in their own environments, including hidden dependencies.
Neither a label nor an Algorithm symbol contributes a premise.

`check_module_set_algorithm` checks a public nullary or unary set entry after imports.
`check_linked_set_algorithm` additionally accepts calls to supplied original imported
Algorithm symbols within executable bodies. Never accept them in clauses or infer
availability from visibility. The standalone path has no such callees. Preserve
result types for nested operands and initializers, including calls via aliases.
Complete modules cannot have trailing items.
A separate unary profile accepts a plain local Structure of set fields and
one field return, or a single linked call forwarding the whole record.
Require exact owner, declaration order and no clauses or other statements.
Check every term against set storage, every call against its original header
and every write against a prior mutable local. Allow initialized var/const,
assignments, conditional returns and a final return. Preserve equality,
membership, prefix predicates, conjunction and equivalence in plain contracts.
The typed arena records binding edges and ordered operands with their original
symbols. Later theorem items stay separate. Neither definitions nor clauses
gain proof or executable status.

This specification also covers `src/source_sequent/prefix.rs`.
`source_sequent::prefix::inspect` reads the selected Algorithm up to but
excluding the continuation statement in the current snapshot. The returned
`Prefix` records parameter order, local bindings and resolved occurrences
(`Use`). Each `Block` preserves statement order and its `Exit` describes
the source control flow. This view grants no execution or proof authority.

## Transparent header types

For object/set applications, replay the [alias bindings](../../mizar-resolve/en/symbols.md#transparent-type-aliases)
of the locked sources. Select the original visible declaration and resolve actuals
in caller scope. Nearer values and open template formals hide outer names.
Expand type arguments recursively.
Check even erased value arguments against their instantiated
domains. Compare the resulting edition-bound `BuiltinId` exactly as for direct
operands before applying the existing widening rule. Declaration and use errors
retain `checker.alias.*` reasons. Imported proof checking retains its own syntax
and admission requirements.

## Local definitions

`check_public_statement` selects the public theorem by original symbol in the
locked entry. Limit the visible context to imports, forwarding, transparent
aliases and theorems. Use [header expansion](#transparent-header-types) for
each quantifier. The expanded domain determines operand types and remains in
binder order alongside the closed builtin formula, even for unused variables.
Ignore proof tails. This creates no sequence, assumption, citation or accepted claim.

`compare_predicate_declaration` inspects one original prefix predicate in a
locked graph. Select its symbol and zero or more exact application ranges
with their enclosing predicate or theorem symbols. Follow only the selected
definiens or statement path. Require a unique visible root and a bijection
from written arguments to preceding `let` binders. For set and plain public
Structures with set fields, `DeclarationComparison` retains original symbols,
visibility, UTF-8 ranges and ordered domains. Each `ComparedCall` records
each `ComparedArgument` in declaration order with its lexical binding and
optional field owner, index and declaration. Refuse incompatible operands
at the use and unsupported nested fields at the original field type.
This checks correspondence only. It never stages proofs, checks bodies or
guards, or supplies citation slots, evidence or verification cache entries.

`check_definition_interfaces` replays the locked definition graph for comparison.
Check each original once before its users, with its own import and export prelude.
Only public roots in that module's visible surfaces enter imported lookup.
Aliases and forwarding supply qualifiers for the same original slot.
Check each predicate use against the declared prefix or infix pattern
before comparing its original slot and ordered arguments.
Pair each predicate, functor, attribute or mode candidate with its ordered
parameter and quantifier domains, pattern kind, head and defining label.
Include guards, assumptions, cases and properties. Keep private items in
sequence order for application lookup. Reject ambiguous or hidden references,
mixed contexts and overloads. This query neither discharges obligations nor supplies proof evidence.

`check_definition_interfaces_with_location` returns the same result and reports
only a final refusal. The callback identifies the original module, enclosing
symbol when known, replay stage and half-open UTF-8 byte range in the loaded
source. Keep the symbol's own anchor intact. Use the containing declaration or
whole module when no narrower site is certain. Lookup probes supply no location.

`check_source_definitions` uses the same edition and symbol replay. It returns a sealed
`DefinitionSequence` of ordered `DefinitionItem` candidates. Application indices
resolve to earlier symbols within that source. Formal slots follow the written
loci. Quantifier variables have disjoint identities. The last Attribute argument
is its subject. Modes abstract their subject over the complete RHS guard.
Set and Structure values widen to object. A Structure never widens to set.

A local definition block may declare one Structure with distinct stored
fields and no defaults. A field has type set or an earlier local Structure
indexed by set parameters and preceding set fields. It may begin with distinct builtin set `let`
bindings. The brackets must expose each binding once in declaration order.
`DefinitionSequence::structure` seals the [checked members](source_structure_semantics.md)
and scoped formals, including unused indices. Its slot preserves source
order without introducing a citation or Mode. At use sites, resolve all exposed
indices in brackets as set terms in the caller's scope. Preserve their
order and repetitions. Plain Structures take no indices.

Resolve each named argument in source order and require every field exactly
once. Check types in declaration order. `local_field_instance` substitutes
indices and preceding values into the resolved field type. Require the
same declaration and ordered actuals. `DefinitionExpr::Constructor`
retains the Structure slot, ordered indices and all values in declaration
order, including fields that a subsequent projection discards.

An `equals` Functor may return an unparameterized Structure with set fields.
Each branch must have that exact static owner. Keep its guard on the result
for Kernel checking, including all field obligations. Calls retain this owner
even when nullary. Set-only operands, indices and registration subjects reject
such calls. Indexed, dependent-field and `means` Structure results remain open.

Predicate parameters and both quantifiers may use a prior Structure.
Apply the slot to the indices followed by the bound variable. Predicate
parameter types may index by earlier set parameters. Substitute the call
operands before comparing the slot and indices of each Structure argument.
Each `DefinitionExpr::Select` records the slot, indices, member position
and receiver. Use preceding projections on that receiver for a dependent
result, or the supplied values on a constructor. Chained selections use
the resulting instance. Selector calls remain open.
Each existential binds its own guard as the first conjunct before the body.

An empty enumeration contributes `DefinitionExpr::EmptySet`. For a nonempty
enumeration, resolve every element in source order in the current scope.
`DefinitionExpr::Enumeration` stores structurally distinct terms in canonical
order. Object elements are allowed and the result has static type set.
A reference to the pending head fails with `checker.definition.circular`
even inside an enumeration.

The local profile handles binary infix predicates and fresh prefix declarations
such as `P(A)` and `P(A,B)`. Prefix calls with or without list parentheses
preserve the order and multiplicity of actuals.
Refinement remains binary. The profile also handles named functor calls, attributed
set types, Mode applications, explicit prior existence citations and closed theorems.
A refinement keeps the old root. Without a target label require unique strict radix
sharpening. A local binding named `core` hides that qualifier in applications
and refinement targets. Reject pending self-references before adding a declaration. Preserve
every branch with its own guard and use the complement of their union for fallback.
No import, alias, recursive definition or executable justification is admitted here.
See [Kernel](../../mizar-kernel/en/checker.md#local-definitions) for discharge.

Each quantifier and proof block opens a variable scope. Reject repeated names
within that scope, including across successive proof `let` statements. Look up
the nearest binding and restore the enclosing scope on exit. All parameters
of one declaration block share a scope.

For a theorem block containing an anonymous `take` directly or in a nested claim,
`DefinitionSequence::proof` retains scoped
`DefinitionStep`s by item position. Match plain set or object `let` names
to the original universal slots and labeled assumptions to exact antecedents.
Check each anonymous `take` against the next existential radix before erasing
static distinctions. A nested claim becomes visible after its block.
Keep local references separate from earlier item citations and close every
block with one `thus thesis` and optional `by`. Reject unsupported steps.

For a `means` Functor, `DefinitionItem::correctness` keeps separate existence
and uniqueness steps on the immediate owner. Resolve `by` and proof blocks
in its original context with the pending name and label removed. Each block
starts with fresh local labels. Candidate set slots follow the formals and
precede source quantifiers. Match the uniqueness assumption against the two
candidate conditions in order, including their dependent result guards.
Try structural equality first. Only the original uniqueness implication after
both introductions permits renaming plain set quantifiers with recorded trivial
guards. Pair binders within their bodies, keeping free slots and application
arguments fixed. Compare only variables, applications, equality, negation,
conjunction, disjunction, implication and like quantifiers on this path.
Nested claims retain exact matching. Kernel replays its own antecedent.

### Signed registration views

Conditional and functorial registrations keep their resolved subject and lower
to guarded theorem obligations. The local profile accepts explicit prior
citations and plain set parameters. The conditional subject has its own slot
after the parameters. Only existential registrations use the independent witness check.

Match parameters against the selected application tree, exact declared Mode
and signed Attribute prefixes. The latter two use ordered variable slots.
Require identical resolved terms for repeated slots and reject non-set
bindings. Keep every complete substitution. A missing slot prevents firing.
The complete `for` guard remains a premise, including already bound actuals.

After [local admission](../../mizar-proof/en/status.md#local-fixed-view-checking),
`DefinitionSequence::check_registration_views` checks each same-value set
`qua` against earlier active rules. Seed the variable's declared guard or
the selected functor's instantiated result guard. Keep the baseline separate
from signed facts keyed by occurrence, subject, Attribute and ordered actuals.
A logical hypothesis supplies no seed. Split conclusions, retain both signs
and require complete [closure and replay](cluster_trace.md#trace-model)
before using any fact. Discover further substitutions from replayed keys,
always closing from the original seeds. Bound each join by the generated fact
limit and total candidate comparisons by that limit times the depth limit.
Exhaustion fails the entire view. The mathematical term is unchanged.

[Locked registration headers](../../mizar-resolve/en/imports.md#locked-source-interfaces)
carry no proof status. Importing a header cannot activate a local rule.

### Imported registration views

`check_imported_definitions` follows visible originals from the client through
each producer’s [locked imports](../../mizar-resolve/en/imports.md#locked-source-interfaces).
Assign disjoint slots once in dependency order. Each module sees its own
aliases, imported public roots and labels, and earlier local declarations.
Include predicates and plain Structures. Reject ambiguous citations and
Structure owners, including a competing nullary Mode at a type use.
A qualified prefix call and a qualified definition citation each select through
the written alias. Check each imported definition slot against visible label origins,
including competing theorem labels without a slot. An imported public theorem
with explicit `by` or a supported proof block contributes a slot only by
replaying the original module under its own imports. Keep proof steps private.
Status markers, implicit justifications and lemma interfaces cannot supply
imported theorem slots. Earlier local labels take priority over imported theorems.

`check_imported_definitions_with_location` runs this same mathematical replay
once for comparison, with interface headers disabled. Only a final collection
error invokes the location callback described above. The sequence or error
is unchanged. Later Kernel and registration checks remain with the caller.

`check_comparative_predicates_with_location` permits a permutation of
fresh prefix or binary infix predicate loci. Resolve each locus to a distinct
`let` slot under the original module, source and declaration symbol. Keep the
two inverse maps on that root through import masking and alias lookup.
Read actuals in written order, including repetitions. Move each term with its
static domain once into declaration order for the internal application.
Guards, assumptions and bodies keep their original slots (§9.9.4–5).
The Kernel still owns capture-avoiding substitution and discharge.
Exclude redefinitions, user `in` roots and Structure formals. Report the
offending duplicate or foreign token at stage `locus` and a missing slot
at the declaration. Ordinary collection and interface comparison stay strict.

`check_comparative_structure_predicates_with_location` also permits plain
Structure formals in these predicates. Check each call against the original
Structure slot after reordering the typed operands. Field selections retain
the owner, member and receiver. Indexed Structures remain outside import replay.

`check_assertion_instance` selects one Algorithm assertion in the locked entry.
Resolve the complete formula and every citation against the locked source. Replay
the mathematical origins of selected terms, laws and preceding claims in one signature.
Quantified set goals can cite multiple imported public predicate definitions and
explicitly justified public theorems, including those in mixed modules.
`DefinitionSequence::assertion_citations` preserves each simple or qualified site
in order with its original symbol entry and replay slot. Aliases and re-exports
share the slot. `assertion` projects the first slot and the goal for inspection.
Use the least directly cited original module ID as the sequence source.
For other direct origins, authenticate public registrations through the
caller's locked imports. Each producer can use only its own visible rules.
Replay each staged dependency Algorithm at its declaration under the owner's
imports and bindings. Check types and writes through the final return.
Follow calls to earlier checked declarations, including imported bodies
without mathematical exports. A following theorem remains a separate item.
Independently traverse every body and compare its direct assertion sites in
order with the emitted goals. Require the same original declaration, statement
position, formula, justification, input binders and preceding facts.
Reject nested assertions and missing, duplicate or reordered obligations.
Check dependency assertions before the selected goal for both direct and
indirect citations. Whole-entry staging retains the executable check.
A quantified checkpoint checks references across the module and abstracts
current values by lexical binding. Check writes in its body up to the site
and through enclosing loops for mutable targets and set operands.
Refuse reads and writes that would substitute an outer declaration for an
unrepresented loop index, element or `processed` binder.
No caller transitions or dependency assertions become premises.
Individual success grants no execution authority.

For a named predicate, collect single-citation claims and transitions in the
same statement list, back to the nearest plain const or unsupported control.
Use lexical identities and fresh variables for writes. The RHS reads the old
state. A conditional assignment includes the unchanged exit. A const equality
can check its initializer against a nested Functor term. Keep field positions,
Structure guards and set binders distinct. An unavailable initializer leaves
the new value unconstrained. The proof slot after the declarations orders
local assumptions and claims for [Kernel replay](../../mizar-kernel/en/checker.md).

The isolated transfer rule pairs a cited equality or inequality immediately
before a write with the substituted post-state goal. Direct membership uses
the write alone, covering both exits of an initialized conditional copy.
Neither rule takes intervening assertions as premises.

Keep private dependencies in the Kernel sequence. A hidden Structure retains
its slot and fields. Only visible names participate in collision checks.
Private existential registrations remain local to the sequence source.
They are unsupported in other replayed modules.
`DefinitionSequence::imports_registration` records visibility by importer
and original symbol. It grants no admission.
After [admission](../../mizar-proof/en/status.md#imported-registration-evidence),
`check_module_views` assigns temporary trace IDs across the databases while
retaining the original symbols and resolver IDs. Labels and fingerprints
cannot establish correspondence.

Start each module with its visible admitted conditional and functorial rules.
Add completed local rules only at their source position. Existential evidence
can establish exact inhabitation only. For each use, replay the original
pattern against the frozen occurrence, subject, view and selected application.
Check the full ordered substitution, all guards, signed premises and their
acyclic supports against the admitted law before adding the exact conclusion.
Use the same [bounded closure](#signed-registration-views) across origins,
with deterministic first support independent of import order. Missing required
evidence, incomplete closure or a mismatched step yields no successful view.
Never copy producer facts into the client or use a later item to repair a use.

### Comparison-only typed instantiation proposal

For [the original calls](../../mizar-resolve/en/imports.md#original-module-comparison) at Formal `fd43b57`,
the proposed simultaneous substitution in declaration order is
`(S,N,V,D,F,L,U,O,failed,goals,ids,J,static_keys,K,a)`. Inside the existential
use `(O,static_keys,stat)` for support. Its local `L` and each bound `k` stay fresh.
Keep the whole body, including all other conjuncts, guards and quantifier scopes.
Neither goal follows from comparison. The open header and raw stamp remain blocked.

Recheck original declarations and calls in one locked graph (§§4.5, 9.9, 14.4, 14.7).
Key each immutable binding by original source, declaration and binder site.
Match every external slot and type after locus permutation. Extend the map only
inside each binder, including its restriction. Reject capture, escape or changed operands.
Compare every selector by receiver, nominal owner, member identity, position and result type.

Require a checked set-pair expression `P`. Propose `E_T(x) = P(tag_T,P(x₁,…P(xₙ,∅)…))`
with von Neumann tags 0–3 respectively for the four original declarations and schemas below.
Each component must be a set projection or an explicit nested code for an earlier owner.
Require exactly `P(E_S(S),P(E_V(V),P(E_D(D),E_L(L))))` with these set fields in order.

- S · FolSignature — functions, predicates, function_arities, predicate_arities
- V · TypVocabulary — object_symbol, set_symbol, attribute_symbols, attribute_bases, identities
- D · DefDeclaration — identity, kind, symbol, parameter_type, assumption, result_type, body, coherence_request
- L · TrDeclarationSite — declaration_event, extension_event, visible_inputs, declaration_positions, source_origin

The `typed_instance` tests compare one fixed predicate schema with two flat codes.
Locked replay returns `subset.source.unsupported_or_inconsistent` at `definition` for
Structure functor parameters and at `structure` for plain nested fields. Never promote a
comparison row to a fact, citation, cache entry or proof. Totality, round trips and equality
remain open. Field agreement gives neither exact image nor conversion to set (§5.8).

## Public Enum Policy

| Public enum | Compatibility policy |
| --- | --- |
| `DefinitionRole` | `#[non_exhaustive]` consumers reject unsupported roles. |
| `DefinitionExpr` | `#[non_exhaustive]` consumers reject unsupported expressions. |
| `Exit` | `#[non_exhaustive]` consumers reject unsupported control-flow exits. |

No exhaustive public enum exceptions are owned by this module.
