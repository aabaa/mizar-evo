# Mathematical Library Strategy

> Research direction; English canonical. Does not define new language syntax
> or change the authority of the mathematical foundation.

## Objective

Build a library that makes ordinary mathematical reasoning concise and
effective, not merely a large inventory of theorems. A useful definition
should have an understandable interface, essential lemmas and appropriate
automatic reasoning support. The library is also the primary extension
surface for domain-specific verification.

## Library organization

Batch 19A Q6-3 approves four repositories: `aabaa/mizar-evo` (processor), [aabaa/mizar-evo-base](https://github.com/aabaa/mizar-evo-base) (Foundation and executable Stdlib), `aabaa/mizar-evo-mml` (advanced mathematics), and `aabaa/mizar-evo-formal` (independent assurance). Base remains small, independently obtainable and versioned; Foundation and Stdlib are separate Cargo packages, Stdlib depends on Foundation, never the reverse. MML and Formal consume necessary Base packages with pinned identities. No Base dependency on MML or second mathematical domain for executable types. Base contains shared elementary definitions/results and initial executable scope (§§3.0/23.0), not advanced algebra/analysis/topology. Finer package names and splits remain library design work.

The following logical layers guide placement; finer splits are not fixed.

| Layer | Contents | Initial priority |
|---|---|---|
| L0 Foundations and computation | Sets, logic, relations, functions, natural numbers, integers, rationals, reals, induction and basic arithmetic | Small usable foundation; stage real analysis later |
| L1 Mathematical abstractions | Orders, algebraic structures, finite sets/sequences, maps, products, matrices and vector spaces | Reusable interfaces and examples |
| L2 Domain packages | Program semantics, machine integers, arrays, memory, geometry, cryptography, probability and other applications | Driven by concrete research needs |

Dependencies flow from domain packages to abstractions and foundations;
avoid cycles and unnecessary imports. Shared mathematical definitions should
have one owner, with domain-specific interpretations layered above them.
Oirase owns C/Rust semantics and adapters; reusable word/array mathematics
may be promoted to shared libraries after demonstrated reuse.

## Knowledge representation

Use ordinary definitions and theorems as the baseline. Add automation when
it improves common tasks:

- Templates express parameterized types, predicates, functors, theorems and
  algorithms under the existing parameter and constraint rules.
- Registrations propagate proved type/attribute facts under applicable guards.
  Do not assume arbitrary term-argument attributes are permitted in cluster
  rules or that state-dependent facts survive mutation.
- Reductions express proved, oriented, strictly decreasing term rewrites;
  equal-size or expanding transformations require other justified mechanisms.
- Algorithms provide executable mathematics where supported, distinguishing
  partial correctness, normal return, unique results and computation policy.
- Theory mappings connect eligible mathematical definitions to SMT built-ins
  only through the reviewed mechanism in the [reasoning strategy](reasoning_strategy.md).

These mechanisms are specified in
[Ch.17](../spec/en/17.clusters_and_registrations.md),
[Ch.18](../spec/en/18.templates.md) and
[Ch.20](../spec/en/20.algorithm_and_verification.md). Their general
implementation is not assumed complete.

## Initial library work

Start with the approved shared subset-transitivity and Boolean executable slices; then integer arithmetic and ordering, finite sequences, elementary functions/relations and a few necessary interfaces. Provide mathematical examples readable independently of the
verifier internals and small algorithm examples for Oirase. Prioritize
definitions and lemmas repeatedly needed in these examples. Expand to
additional mathematics through actual use rather than speculative coverage.

For each library unit, document the mathematical definitions, hypotheses,
notation, dependencies and main usable results. Test representative
successful and failing proof obligations, automation applicability and
import costs. Distinguish verified facts from assumptions and experimental
external results. Measure proof length, required manual lemmas, validation
time and reuse; theorem count alone is not a success metric.

## Existing Mizar Mathematical Library (MML)

Treat MML as a valuable source of definitions, theorems and mathematical
organization, not as a mandatory full migration before release.
[mizar-evo-mml](https://github.com/aabaa/mizar-evo-mml) adopts native
re-formalization using MML as a specification/coverage reference, with
subject-oriented organization and a separate license policy for derivative
material. Start with a coherent foundational subset, record source provenance,
map mathematical definitions and assumptions, and verify native proofs under
the actual processor. Preserve relevant hypotheses; AI-generated candidates
do not establish correspondence or proof acceptance.

The [formal release criteria](release_criteria.md) define the minimum
100-original-article-equivalent coverage, optimized native abstractions and
verification requirements. Grow from the pilot in dependency order as actual
capabilities permit. Avoid duplicate versions of the same mathematical
definition without an explicit correspondence.

## Repository setup and release coordination

Base has been created as a private repository and bootstrapped with MIT license, README and documentation-only Foundation/Stdlib boundaries (bootstrap revision [`65c5d3e`](https://github.com/aabaa/mizar-evo-base/commit/65c5d3ee4e222708cb98bb49598f79ff61a2abf6)). The package names, Cargo manifests, module layout, APIs and compatible release pins are not frozen. Base setup initially records documentation and ownership only; no Phase 4 implementation, admitted axioms, fabricated claims or completion credit. Preserve native-writing and source-provenance/license separation consistent with MML policy. Keep the first-100 inventory in MML and map Base contributions once; verify prerequisite closure with compatible pinned processor/Base/MML/Formal revisions. See [Batch 19A decisions](spec_phase4_19a_decisions.md#q6--delivery-and-quality) and [release criteria](release_criteria.md).

## Open questions

Which foundation and abstraction interfaces are already available and
usable? What is the best package split? Which MML subset and license policy
are suitable for a pilot? Which automation rules reduce effort without
increasing global search cost? Resolve with representative examples and
actual supported language features before freezing library APIs.
