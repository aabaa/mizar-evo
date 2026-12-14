# Task M-VIEW: Fixed inheritance views

Canonical language: English. [Japanese pointer](../ja/M-VIEW.md). Full tier; frozen. Owner: [Checker](../../mizar-checker/en/00.crate_plan.md#task-index).
Co-owners: [Kernel](../../mizar-kernel/en/00.crate_plan.md), [Proof](../../mizar-proof/en/00.crate_plan.md). Consumers: [Core](../../mizar-core/en/00.crate_plan.md), typed storage/runner. Dependency: M-ACT.
Implement only the [M-VIEW row](../../todo.md#ready-order).

## Authority and boundary

[Issue 60](https://github.com/aabaa/mizar-evo/issues/60) and the read-only
[fixed specification](https://github.com/aabaa/mizar-evo/tree/a16173b85ab10724dd9c50bc72b1ad8a489c5122/doc/spec/en)
govern: EN05 §§5.0, 5.3–5.8, EN13 §13.6, EN07 §7.8.2, EN03/08/19/20/21.
Do not incorporate the separate specification PR61 or edit any specification.
No syntax, registry, conversion framework, TG/foundation pin change, X-BASE change,
miz_core rename, general Property admission, imports, or recursive Structure admission. Gaps are implementation, producer and test gaps.

Resolve complete member/dependent-actual mappings before fixing each edge: direct
same-named stored fields select identity; any stored-field rename selects aggregate.
Properties neither select views nor enter aggregate equality. Prove parent guards,
field correspondence and concrete-property agreement; abstract properties require
signature/type correspondence only. Preserve explicit diamond paths; implicit widening
requires a unique path and established identity. Compose child-to-ancestor, without
proof-driven fallback, fact transfer, nominal inequality or hidden forgetting.

Extend [existing semantic ownership](../../mizar-checker/en/source_structure_semantics.md)
and [Core elaboration](../../mizar-core/en/elaborator.md), rather than a parallel route.
Use finite functional records with distinct declared field-name keys: projection is
the finite graph of mapped selector values. TG pairing/finite union establish formation;
ordered-pair injectivity and extensionality establish its projections and uniqueness.
Check guards in dependency order with resolved actuals and preceding projected values.
Checker/Core derivations are proof candidates, not Kernel acceptance: a bounded native
Kernel rule checks the constructive TG derivation on exact Core expressions and guards.
Expand records into finite sets of Kuratowski pairs and injectively encoded finite keys;
guard selector use or define off-domain behavior. Proof binds source/obligation/dependencies
and consumes only checked results under unchanged current BuiltinKernelEvidence policy.
Normalization receipts confer no reusable proof status or constructor-image evidence.
Incomplete-parent projection is independent of the unavailable constructor.
Construction/forgetting require completion; missing properties remain inaccessible. Outer forgetting preserves nested values; declared storage recursively normalizes them.
## Source matrix and exit

Establish one shared genuine Frontend/Resolver/Checker/Core fixture before other cases. Cap: 48 source inputs across seven families, plus bounded malformed-payload mutations:
1. Same-name fields, extra field and justified specialization: qua=x and implicit widening;
   wrong specialization refuses. Include dependent actual substitution and field order.
2. Renamed field: selector correspondence and explicit view pass; identity and implicit
   same-value widening refuse; equal fields under broad guards do not prove identity.
3. Addition/multiplication diamond: equal and unequal operations retain explicit paths;
   implicit ambiguous path, incoherent correspondence and cross-view fact transfer refuse.
4. Property add/rename/implementation leaves views unchanged; abstract siblings may differ;
   concrete disagreement refuses, inherited implementation passes. Bounded equals-selector
   admission requires unique denotation, result guard, target/member/actual ownership and
   noncircular coherence; missing denotation/wrong result guards refuse. General M-PROP stays open.
5. Incomplete-parent justified projection passes; construction, forgetting, missing-property
   access, image credit and field-equations-only uniqueness refuse.
6. Typed storage/Core constructors/selectors pass; nested normalization differs from outer
   forgetting; illegal writes, hidden forgetting, extends set and inheritance from it refuse.
7. Mixed identity/aggregate chain verifies path order; stale identities, incomplete actuals,
   malformed correspondence, wrong-phase evidence and nondeterministic replay refuse.
Retain refusals; correct obsolete extends-set positive under EN05 §5.3.1, preserving input/obligations; no trace promotion.
Require independent contract/test-intent and TG reviews, then exact-candidate combined all-nine and specialist reviews.
Run fmt, affected/workspace Clippy, both policies, focused owners and one exact-final-tree genuine-solver full test.
Keep evidence outside doc; [audit owner](../../spec_coverage_audit.md). Commit/push/separate PR after gates; Owner review required, never merge.
