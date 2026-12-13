# Task X-DATA: Combined Foundation finite-value source pin
Canonical language: English. [Japanese pointer](../ja/X-DATA.md).
Full tier. Primary owner: Base; local transport/checks: [mizar-test](../../mizar-test/en/00.crate_plan.md#task-index).
Consumer A-DATA; dependencies [X-REL](X-REL.md) and [X-NUM](X-NUM.md). New finite type families and consumer exceed the predecessor pattern.

Authority: [ready-order row and extension rule](../../todo.md#first-source-pairs-to-freeze),
[types and representations §3.0](../../../spec/en/03.type_system.md#30-mathematical-types-and-executable-values),
[value semantics §20.9.5](../../../spec/en/20.algorithm_and_verification.md#2095-memory-and-value-model),
[library §23.0](../../../spec/en/23.package_management_and_build_system.md#230-rust-ecosystem-integration), and [Base design](https://github.com/aabaa/mizar-evo-base/blob/92133a5f69dbb8c5c1ccfcdd359ab6754eb3d04c/foundation/design.md#shared-mathematics-after-x-base).
Reuse [Cargo identity](../../mizar-build/en/planner.md#cargo-package-identity), [lexical environment](../../mizar-frontend/en/lexical_env.md#tests) and
[foundation_pin](../../../../crates/mizar-test/tests/foundation_pin.rs); transport to `tests/fixtures/x-data/` with `foundation/src/finite.miz` and `foundation/finite-interface.json`.

Supply one Base revision and locked dependency-free Foundation workspace combining both predecessor source packets byte-for-byte.
Preserve package/version, static object/set, membership/subset, Boolean, ordinal zero/one, numeric and relation declaration coordinates and bodies.
Reconcile the two Kuratowski pair spellings by explicit equality/correspondence under their guards; preserve both predecessors.
The source/test gap is the finite-value handoff. Base owns original mathematical source and its representation/correspondence inventory;
Processor transports exact bytes. Packet identity grants no admission.

Define zero-origin finite sequences as single-valued relation graphs with domain the finite ordinal n and range within A, including n=0.
Arrays refine the same graph by exact length, including zero; valid indices are i in n and slices require 0 ≤ lo ≤ hi ≤ n, domain hi-lo,
and translated entries. Finite sets admit a finite ordinal enumeration; finite maps are finite single-valued graphs with exact key domain.
Use existing pairs and explicitly ordered tuples through arity 12. Option/Result constructors have disjoint tags and injective payloads;
None has no payload, and empty element domains do not imply the existence of Some/Ok/Err payloads.
Byte is Nat below 256; Character denotes Unicode scalar values, excluding surrogates; String denotes finite scalar sequences with canonical UTF-8
encoding. Its length is encoded byte length. Keep byte/scalar access distinct and require UTF-8 boundaries for half-open byte slices;
no unqualified integer string indexing or unspecified character numerical operations.

Inventory §3.0 Rust representation declarations with validity, interpretation and operation correspondence: Option/Result, tuples 2–12,
arrays, Vec, ordered/hash sets/maps, u8, char and String. Eq agrees with mathematical equality; Hash respects equality; Ord is a total order
consistent with equality; Clone preserves values and independence. No ambient hash entropy. Read borrows remain stable; updates preserve old
and nested values without mandatory deep copies. These are provider obligations and source declarations, not implemented host execution.
Record TG set bounds, noncircular dependency order, existence/uniqueness, inhabitation (or required nonempty guards), constructor disjointness,
sequence contiguity and exact map keys. Set/map equality hides traversal order.

No Processor production change, axiom, native binding, Algorithm execution, proof/Kernel/coverage credit, spec/expectation/trace change,
new library dependency, Stdlib or MML admission. A missing parser/import seam requiring a separate owner task stops this unit.
Audit status is unchanged; A-DATA owns executable mappings and host verification, M-DEF declaration admission and TG-PIN authority.

Case cap six; preserve all 18 existing foundation-pin cases and establish case 1 before implementing the remaining cases.
1. Shared combined fixture resolves locked offline Cargo, loads exact Session bytes/provenance and parses every module with its
   prelude/imports; repeat deterministically, preserving the lock and both predecessor packets.
2. Check declaration coordinates, unique ownership, dependency closure, inherited identities and pair correspondence under one lock.
3. Check empty/nonempty domains, zero and nonzero lengths, holes, out-of-range indices, half-open slices, tuples 2–12, tagged cases and exact keys;
   reject incomplete guards, conflicting duplicate-key graphs (distinct values) and inconsistent numeric/relation bindings.
4. Inspect representation validity/interpretation/correspondence, Unicode boundaries and UTF-8 byte lengths, including multibyte strings.
5. Inspect Eq/Hash/Ord/Clone obligations, deterministic hashing and stable borrowing/old nested values; reject weakened or incompatible records.
6. Missing/changed/self-rehashed source, inventory, predecessor, coordinates, lock or package/version and duplicate owners refuse packet reuse;
   aliases retain official Cargo identity. Packet gates do not substitute for consumer admission or independent certification.

Require independent preimplementation intent/sufficiency and specialist soundness review, actual-source specialist review and one combined final
assessment. Run fmt, affected/workspace Clippy, both policy suites, complete foundation-pin and affected Build/Session/Frontend groups, local links
and planning checks. Exact-candidate unfiltered genuine-solver full regression is required for the new pin and requested main integration.
Exit with compatible restorable Base and Processor pins, all cases and hard gates passed; publication follows separate Muse controls.
