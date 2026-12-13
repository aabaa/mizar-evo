# Task X-NUM: Compatible Foundation exact-integer source pin
Canonical language: English. [Japanese pointer](../ja/X-NUM.md).
Full tier. Owner [mizar-build](../../mizar-build/en/00.crate_plan.md#task-index);
consumer A-NUM. Requires the [X-BASE](X-BASE.md) source handoff and local R0.

Apply [types §3.0](../../../spec/en/03.type_system.md#30-mathematical-types-and-executable-values),
[library §23.0](../../../spec/en/23.package_management_and_build_system.md#230-rust-ecosystem-integration),
[functors §10.3](../../../spec/en/10.functors.md#103-definition-styles-equals-vs-means),
the [X-NUM row and extension rule](../../todo.md#first-source-pairs-to-freeze), and the
[Base design](https://github.com/aabaa/mizar-evo-base/blob/f62f0752f5c122e4681de96643cf472c2211dced/foundation/design.md#shared-mathematics-after-x-base).
Numeric signatures are library design; absent numeric sources/correspondence are source/test gaps.
Extend the Base-owned local candidate, retaining package/version and inherited source/interface bytes.
Transport its Git revision, locked workspace and source snapshot. Preserve distinct static object/set,
miz_core.in, subset, Boolean and ordinary ordinal zero/one; no second definition owner.

One common Kuratowski pair has value {{a},{a,b}}. Nat consists of finite von Neumann ordinals: transitive sets of transitive sets,
linearly ordered by membership, with a greatest member in each nonempty subset. Zero is the inherited empty ordinal. Successor
adjoins the ordinal itself. Addition and multiplication use finite, single-valued graphs on the successor of the second operand,
initialized respectively by the first operand and zero; their steps are successor and addition. Bounded subtraction inverts
addition only when the subtrahend does not exceed the minuend. Record the finite induction/recursion, result-guard and unique-
existence arguments separately from unadmitted source declarations; no circular functor definitions.

Integer contains Nat unchanged and the pairs [0,n] for positive Nat n. Compare Formal; prove pair injectivity and disjointness from ordinals;
exclude negative zero. Define order, negation, addition, subtraction and multiplication by exhaustive sign/magnitude cases using
Nat operations. The Nat embedding is identity; the inverse requires the complete nonnegative guard. Standard representations are
rug::Integer backed by GMP, with all integer values valid for Integer and only nonnegative values valid for Nat. Specify their
interpretations and exact mathematical operation/conversion correspondence, including values beyond machine bounds. A
representation identity is not native availability.

This is a reviewed source/correspondence handoff, as in X-BASE, without Processor theorem acceptance or an authenticated TG
installation. Retain the inherited dependency/assumption inventory and distinguish reference editions. A-NUM owns native mappings,
bindings, executable Algorithms and host tests; defer machine conversions, division, rationals and Real. No new axiom, numeric
primitive, second domain, spec/diagnostic/expectation/trace change, proof credit, solver change, Stdlib/MML dependency or
publication.

## Acceptance and verification

Case cap six; first establish case 1 before implementing the other cases.
1. Load the exact Base extension through locked offline Cargo and Session,
   repeat its package/module/byte identities, and parse every original module
   with its actual prelude/imports. Keep inherited bytes identical.
2. Inventory numeric declarations at their actual source locations; compare
   inherited identities/definitions, unique ownership, imports and dependency
   closure. Repeated acquisition is deterministic.
3. Missing/changed source, declaration, representation or predecessor pin
   refuses reuse, including a self-rehashed manifest and stale coordinates.
4. A second numeric definition owner, incompatible package/version/source,
   changed zero/pair/membership or additional dependency refuses reuse.
5. Independently inspect Nat recursion and signed Integer correspondence;
   distinguish zero, positive/negative values, inverse-domain failure,
   arithmetic sign cases and exact 2^130+1 round trips from execution claims.
6. Reject incompatible interpretation/validity/operation correspondence,
   negative zero, lossy/wrapping arithmetic and unsupported native availability.

Use the existing foundation-pin harness; hashes gate source reuse only. Require independent preimplementation intent/soundness and
actual-diff specialist review, then combined sufficiency/implementation/volume/consistency and final hard gates. Run source-pin
tests, affected Build/Session/Frontend checks, fmt, affected/workspace Clippy, both policy lints, documentation and link checks.
Apply regression cadence; no existing heavy obligation changes. Exit with a reviewed compatible Base revision and all six cases,
without upgrading the specification coverage audit or claiming downstream acceptance.
