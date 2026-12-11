# Appendix D. Recommended Coding Rules

> Canonical language: English. Japanese companion: [../ja/appendix_d.recommended_coding_rules.md](../ja/appendix_d.recommended_coding_rules.md).

This appendix gives non-normative coding recommendations for Mizar Evolution source files. These rules are intended to improve readability, proof stability, diagnostics, documentation quality, and long-term maintainability. They do not add syntax or verification requirements beyond the main specification.

* [D. Recommended Coding Rules](#appendix-d-recommended-coding-rules)
  * [D.1 General Principles](#d1-general-principles)
  * [D.2 Names, Labels, and Modules](#d2-names-labels-and-modules)
  * [D.3 Types, Definitions, and Notation](#d3-types-definitions-and-notation)
  * [D.4 Proofs and Citations](#d4-proofs-and-citations)
  * [D.5 Algorithms and Verification](#d5-algorithms-and-verification)
  * [D.6 Annotations and Documentation](#d6-annotations-and-documentation)
  * [D.7 Refactoring Checklist](#d7-refactoring-checklist)

## D.1 General Principles

Prefer code whose mathematical intent is visible before the verifier explains it. A proof or definition should read as a stable mathematical argument, not as a sequence of accidental choices that only works under the current import set.

| Rule | Recommendation |
|---|---|
| Make intent local | Put the type, qualification, citation, or annotation close to the expression it clarifies. |
| Make public statements self-contained | Bind every variable of a public theorem, lemma, or scheme with an explicit type instead of relying on `reserve`. Keep `reserve` for proofs and private items (W0004). The elaborated statement (§23.5.1) shows the explicit form. |
| Keep proof dependencies explicit | Cite the facts actually needed by a proof step; avoid broad citations once the proof has stabilized. |
| Prefer stable source over clever source | Avoid depending on fragile overload choices, import order, or implicit cluster chains when a short explicit form is clearer. |
| Separate specification from execution | State mathematical contracts in `requires`, `ensures`, invariants, and theorems; state reusable inference facts in registrations; keep implementation policy in algorithms or tooling configuration. |
| Use parentheses for readers | Parentheses are recommended whenever precedence or quantifier scope is not obvious, even when the parser would accept the unparenthesized form. |

## D.2 Names, Labels, and Modules

Names should make exported APIs easy to cite, document, and diagnose.

| Area | Recommended Rule |
|---|---|
| Structure, Mode and named type Templates | UpperCamelCase (PascalCase), e.g. `Group`, `Boolean`, `Seq`, `HashMap`. |
| Type parameters | UpperCamelCase or conventional single letters, e.g. `Key`, `T`. |
| Attributes, Algorithms, fields, properties and descriptive local variables | lowercase `snake_case`, e.g. `commutative`, `binary_search`, `zero_element`. Short mathematical variable names remain natural. |
| Named program constants | `SCREAMING_SNAKE_CASE`, e.g. `MAX_SIZE`; conventional mathematical constants may retain their notation. |
| Exported theorem, lemma and definition labels | Descriptive stable UpperCamelCase names, e.g. `AdditionCommutativity`. Renaming an exported label affects citations and links. |
| Functors and predicates | Prefer conventional mathematical names and operator notation. |
| Package and module paths | lowercase `snake_case` for Mizar namespace components, with paths organized by mathematical subject. Cargo package/import-name mapping is specified separately. |
| Local proof labels | Short labels such as `A1` are acceptable locally; avoid using them as exported references. |
| Namespace aliases and qualified names | Shorten imports when useful without hiding origin; qualify when necessary to resolve ambiguity. |

Avoid reusing names that differ only by case, punctuation, or small abbreviation. Such names are legal but hard to search and easy to confuse in diagnostics.

## D.3 Types, Definitions, and Notation

Type information is part of the proof author's communication with both the verifier and later readers.

| Rule | Recommendation |
|---|---|
| Encode preconditions in types | When possible, prefer a refined type such as `non zero Real` over an `assume y <> 0` side condition. This reduces repeated proof obligations. |
| Choose attributes for reusable unary properties | Use attributes for properties that should refine types or participate in cluster inference; use predicates for general relations. |
| Prefer `equals` for direct definitions | Use `equals` when a functor has an explicit value. Use `means` when the value is characterized by a property and existence/uniqueness proofs are appropriate. |
| Register common consequences | If a property should be inferred repeatedly, add a cluster registration rather than reproving the same attribute implication at every use site. |
| Make ambiguous views explicit | Use `qua` when multiple inheritance paths, overload candidates, or attribute-compatible views could plausibly apply. |
| Keep operator declarations unsurprising | Use precedence values consistent with nearby mathematical notation. Declare precedence explicitly for exported symbolic functors. |
| Use phrase notation sparingly | Phrase predicates can improve readability, but symbolic notation is often easier to scan in dense algebraic expressions. |

For overloaded definitions, prefer adding a definition for the most specific common subtype when many callers would otherwise need the same `qua` disambiguation. Use `redefine` only when the new declaration is a true coherent refinement of an existing root; do not rely on redefinition to reconcile distinct ordinary overloads.

## D.4 Proofs and Citations

Proofs should be robust under library growth. A proof that relies on broad search today may become slower or less predictable as imports expand.

| Rule | Recommendation |
|---|---|
| Start broad, finish narrow | During exploration, grouped or bulk citations can be useful. Before committing library code, refine successful proofs to the specific labels used. |
| Keep `by` clauses focused | Cite the definitions and lemmas that explain the step. Long citation lists make later maintenance harder. |
| Use intermediate lemmas | Split large goals when the ATP needs too many facts or when the proof argument has a natural mathematical subclaim. |
| Prefer local assumptions over hidden context | When a proof depends on a condition, make the assumption or preceding labelled step visible near the use. |
| Parenthesize complex formulas | In long formulas, add parentheses around the intended scope of `not`, `&`, `or`, `implies`, `iff`, `for`, and `ex`. |
| Mark `draft`, `open`, and `assumed` origins | Use modifiers only at origins; inspect computed dependencies and apply the appropriate release policy. |
| Keep automation hints advisory | Use `@proof_hint` to control resources or solver choice, not to encode mathematical content. |
| Validate new statements before proving them | Especially for translated or generated statements, request a counterexample search on the open statement (§22.4.3). Heed W0104, which reports statements that hold only because their hypotheses are contradictory. |

When a proof step succeeds only with a large axiom budget, prefer adding a named lemma or a narrower citation before increasing the budget permanently.

## D.5 Algorithms and Verification

Algorithm code should make its logical contract and execution assumptions explicit.

| Rule | Recommendation |
|---|---|
| State contracts first | Use `requires` and `ensures` to describe the externally visible behavior before relying on body details. |
| Keep invariants semantic | Write loop invariants in terms of mathematical state, not incidental iteration order, unless the algorithm is explicitly order-dependent. |
| Use unordered set loops when any permitted order satisfies the contract | Ordered finite sequences also support `for ... in`; when a particular order is required, use the sequence order or `for ... to`. |
| Introduce proof-only state for clarity | Use initialized `ghost var` or `ghost const` for proof-only values; capture previous state explicitly and preserve erasure independence. |
| Give termination measures meaningful names | A `decreasing` expression should be easy to relate to the recursive call or loop progress. |
| Prefer explicit search for existential computation | For executable witnesses, implement a search algorithm with clear failure behavior rather than relying on non-executable arbitrary choice. |
| Use `by computation` for concrete facts | Reserve computation proof steps for ground or effectively computable goals, and use ordinary proof for symbolic properties. |

Mathematical definitions need not be executable. Code intended for Rust generation must have admitted representations and executable operations.

Prefer procedure names and `try_` where false denotes unsuccessful search, not refutation. Fix complete indices in semantic contracts and keep val out of execution control. See §20.12 for the derivative design control.

Before proposing a new Binder, first try to express the operation through the common function abstraction and ordinary mathematical operators. When a view of a whole Binder is ambiguous, make it explicit with parentheses and `qua`. Preserve the chosen domain, the capture context, and the all-input obligations. When migrating the old `n |-> a` notation to `(Seg n) --> a` (§13.10), preserve the finite-sequence domain.

Use the `expr_` prefix for Algorithms whose result depends on syntax structure (for example `expr_size`, `expr_substitute`, `expr_occurs`, `expr_differentiate`). This is a naming recommendation, not a lexical rule or a prohibition on syntax-related theorems. For function transformations use function-valued expr inputs/results, `val` for mathematical meaning and `.` for function-value application. Use `fail("message");` for an explicit failure in a partial Algorithm.

Prefer raw expr for structural transformations and use semantic views only when needed. Keep complete interpretation/environment dependencies and captured Binder identities; do not equate contexts by raw equality. Use explicit same-value guard proof for raw admission. At storage boundaries use the actual normalized values and immutable parameter bindings; update locals, not parameters. Distinguish mandatory normal-return checks, optional validation and certificate-only recipes. Use evidence:true for local independent evidence, and the appropriate verification profile for the target/dependency closure. Data-only generators do not need proofs of their search path; verify the exact relied-on checker or result. Do not use unsafe assumptions to justify memory unsafety. For possibly empty guards use an object-level proof binding followed by assumption and justified reconsider, rather than manufacturing a typed witness (§15.2.1).

## D.6 Annotations and Documentation

Annotations should clarify source code while remaining erasable metadata.

| Rule | Recommendation |
|---|---|
| Document exported items | Add `:::` documentation comments for public definitions, theorems, registrations, and algorithms. |
| Keep documentation close | Place documentation comments immediately before the item they document, with no blank line separating them. |
| Use structured tags consistently | Use `@param`, `@returns`, `@requires`, `@ensures`, `@see`, `@since`, and `@deprecated` when they add searchable structure. |
| Prefer `@latex` for exported notation | Add `@latex` to exported symbols whose source notation is not the best rendered mathematical notation. |
| Use development annotations temporarily | `@show_type`, `@show_resolution`, and `@show_thesis` expose verifier state, while `@eval` runs verification-time expression evaluation. Keep these annotations in committed code only when their output is intentionally part of the workflow. |
| Avoid semantic annotations | Do not use annotations to change the meaning of a construct. Disambiguate source with qualified names, `qua`, explicit template arguments, or clearer definitions. |
| Suppress warnings narrowly | Use `@suppress` only at the smallest reasonable scope and prefer fixing the underlying issue when possible. |

Documentation should describe the mathematical contract and intended use, not restate the syntax that is already visible in the source.

## D.7 Refactoring Checklist

Before moving or publishing a module, check the following:

| Check | Question |
|---|---|
| Imports | Are all imports still needed, and are ambiguous symbols qualified? |
| Labels | Have public labels remained stable, or has the change been treated as an API change? |
| Overloads | Do new overloads introduce ambiguity for existing callers? |
| Redefinitions | Do new same-root redefinitions have compatible joined result facts? |
| Clusters | Are repeated attribute proofs better expressed as registrations? |
| Citations | Can broad or bulk citations be refined to the facts actually used? |
| Annotations | Are development-only display annotations removed or intentionally retained? |
| Documentation | Do exported items have documentation comments and stable cross-references? |
| Algorithms | Are contracts, invariants, and termination measures still aligned with the implementation? |
