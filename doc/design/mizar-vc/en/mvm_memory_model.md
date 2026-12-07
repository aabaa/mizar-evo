# MVM memory and value representation

> Canonical English; [Japanese companion](../ja/mvm_memory_model.md).
> Internal architecture for [spec §20.9.5](../../../spec/en/20.algorithm_and_verification.md#2095-memory-and-value-model), [R4](mvm_executor.md) and [R5](mvm_extended_execution.md). Not an executable implementation contract; existing ALG-MVM-EVALUATION owns execution. Preserve the R2–R8 acceptance boundaries.

The [Host interface design](mvm_host_interface.md) applies the same value and
lifetime rules at external call boundaries and isolates all source-visible
external effects (§20.9.6).

## 1. Invariants and initial implementation

Semantically pass by value; physically borrow or move whenever safe. Shallow copying and structural sharing are representation-only, never a source-level mutable alias. Every assignment, argument, field and return preserves the mathematical value (§20.9.5). Recursive field-type formation and inhabitation are separate checker obligations (§§5.6, 17.3.4); finite/well-founded refinements and algorithm termination remain user proof obligations as applicable. No special static finite-depth or termination analysis belongs to the runtime. Avoid tracing GC, mandatory deep copies, and source ownership annotations. Use finite acyclic owning-reference graphs, with scalar inline values and heap-backed shared immutable values. Local variable slots may be reassigned; a shared object's mathematical value may not change. A mathematical cyclic graph is represented as data, not an owning-reference cycle. Reflected syntax retains its exact resolved identities, context and structural equality. Do not infer equality from equal addresses or hashes alone.

One invocation owns its execution state and frames. Begin with a simple safe Rust representation: inline scalars and owning/borrowed handles, non-atomic reference counting for invocation-local shared heap nodes (e.g. Rc where suitable). Thread-shared immutable inputs/artifacts require a separately safe shared lifetime or atomic owner; do not send Rc across workers. No global mutable mathematical state, global strong intern table or unbounded cache. Weak links/cache entries are not owning edges; bound or evict caches. Do not create a second logical term/AST representation just to implement handles: reuse validated immutable syntax and canonical logical conversion boundaries. No new crate or public API is implied.

Allocation selection is automatic: small fixed-layout values and frame slots inline/stack (registers in compiled execution); dynamically sized or escaping values use owning heap storage. Only place data in a frame/region if its size and non-escape are established and bounded; otherwise use heap. Use arenas only for proven short-lived scratch data, reset at a safe lifetime boundary, never for all allocations across an unbounded loop. Returned, captured or stored values cannot retain references into reclaimed frames/regions. Promote/copy only the needed escaping payload when no owning transfer is possible. Do not require a whole-program escape analysis or a JIT for R4.

### Initial representation and reference-count boundary

Use a small tagged inline scalar or an owning handle as the ordinary value
slot. Machine-sized exact integers and booleans may be inline; large exact
numbers, structures, pairs, collections, byte/text values and reflected ASTs
use owning handles when their respective semantics are supported. Structure
records contain inline scalars or immediate owning handles to components,
not an embedded recursively copied payload. The initial conservative
composite representation is boxed; specialize small fixed-layout records,
scalar arrays and pairs later when measured useful. The decision is not a
source type distinction; no extra native type, floating-point profile or
new executable operation is authorized by this table.

Count direct owning edges per independently allocated node (root handles
and immediate stored edges), not the number of paths from roots. Copying
an owning handle retains only that node. Shallow-copying a record retains
only the directly referenced nodes. Extracting a component obtains an owner
if it escapes, or uses a lifetime-protected read-only borrow. An inline
component is copied as a value or borrowed with its enclosing storage
protected. Never recursively retain/release the descendants of a live
shared node; on a transition to zero owners, release its immediate edges
and reclaim the resulting zero-owner worklist. Distinguish that reclamation
cost from call/assignment overhead.

Logical graph/arena IDs are ordinary mathematical keys, not weak pointers
into runtime storage. A graph may have cycles; an arena may contain
unneeded but logically live entries until the program removes them.
Physical weak links are confined to non-semantic internal mechanisms such
as bounded caches. Do not expose allocation liveness, object identity,
explicit free, user destructors, or a source Handle/arena syntax. No
tracing GC or cycle collector is planned for the initial ownership DAG.

## 2. Private call and ownership convention

| Value path | Initial convention |
|---|---|
| Small scalar | Copy fixed-size representation |
| Immutable heap argument | Borrow read-only for synchronous call; caller keeps the owner alive |
| Argument that escapes into a result/collection | Acquire an owning handle before return/storage; preserve reachable subobjects and their context |
| Fresh or already-owned return | Move the owning handle to caller before releasing frame |
| Shared value assigned to another variable | Share by owning handle; no recursive clone |
| Last-use owned argument | Optional consuming fast path, only with established ownership/liveness |
| Imported executable call | Same private convention via validated executable/ABI and exact dependency identities |

Borrowing must not increment/decrement the reference count at every call if the lifetime is already guaranteed. A borrowed return is converted to an owner before its lender can die. A move transfers ownership without copying the payload or performing a redundant retain/release. Default read-only calling convention is sufficient for separate compilation; do not inspect every callee body at each call site. If a consuming variant or compact use summary is later introduced, bind it to the validated executable and VM/ABI version. Never trust an unvalidated promise about consumption or lifetime. The caller's last use alone is not proof of uniqueness (other arguments, subobjects, captures, iteration views or input owners may alias). Fall back to sharing; do not deep-copy solely because a parameter or result has a large value. O(1) handle transfer is the target for already materialized heap values; computation, allocation, canonical conversion, serialization and proof replay have separate costs.

Release owners on last use when known, otherwise on scope/frame exit, assignment overwrite, and every break/continue/return/fail/cancellation path. Ensure exactly-once destruction including partial initialization and foreign numeric payloads. Reclaim zero-owner DAG nodes without unbounded recursive host-stack destruction; work proportional to released nodes is allowed. Detect invalid handles/ownership before exposing a value; no memory reuse before its last reader. No reference count wraparound. No unsafe raw pointers/unchecked alias manipulation for a performance guess.

## 3. Updates and representation

For `S := insert(S, x);`, the source still passes immutable values. Prioritize
return-slot construction and ownership transfer; reuse the old destination's
storage only after the complete inputs and their liveness/alias conditions
permit it. A consumed handle is an internal implementation choice, never a
source mutation. A same-variable RHS, last use, or destination slot alone is
not proof of exclusive ownership. Use sharing/path-copy or fresh allocation
when necessary. In a tuple destructuring assignment (§20.1.4), evaluate the
single RHS once, capture all components before any target update, and preserve
the verified ordered-pair correspondence even if intermediate pair allocation
is eliminated (registers, result slots, or scalar replacement). Failed or
incomplete execution publishes no post-state/evidence. Measure self-update
chains, multi-component returns, shared/nested aliases and actual bytes copied
under the existing R5 and PERF measurement work, not a separate optimization
queue or a requirement to change the ABI for R4.

Evaluate RHS and lvalue base in the pre-state. Prove that an in-place operation preserves all live observations, not just that the top-level handle has one owner. Account for borrowed views, snapshots, iteration state, self-containing RHS (e.g. replacing S by a singleton containing the old S), nested shared components and exact resolved lvalue paths. If a pre-state component must survive, preserve it before overwriting. An update must not introduce an owning cycle. Use unique-owner mutation and path-copy/copy-on-write when sharing requires it, with immutable children; if no efficient safe operation is available, construct a fresh result. Never mutate a verified input/artifact, AST identity, hash key or an existing cache entry. No implicit conversion of value equality into pointer equality. Preserve set extensionality, sequence order and duplicates, and the existing nondeterministic set/Pick admission rules. Reuse structural sharing only when equality and correspondence remain exact.

A sufficient conservative update discipline avoids global cycle checks.
Construct unpublished fresh nodes only from finalized values. Before
reusing an existing root, retain or protect all RHS values and any
observations needed by the result. Obtain exclusive access along the
entire root-to-write path, top down: if an ancestor is shared, first
shallow-copy it and account for its immediate owning edges before
checking the next child. Exclusivity must include outstanding borrows
and pending ownership edges; a count of one at a descendant alone is
insufficient. Do not detach and reattach an edited child through an
ancestor it may now own. In the simple safe fast path, a retained RHS
cannot reach a writable node via a second owning path; otherwise fall
back to fresh construction from finalized old values. Maintain this
invariant for all stores, including foreign numeric operations and
construction failure; validate the invariant against an abstract DAG
model and genuine tests. No per-node depth relabeling or full-heap
reachability scan is required for this conservative path. Do not rely
on users to prevent a hidden physical ownership cycle.

Prefer compact native representations (tuples/records, finite sets, sequences, finite maps) only after their source type/operation semantics and logical conversion are established. Do not materialize ordinal integers as recursively nested sets, or construct an entire set-theoretic encoding at every arithmetic operation/call. Conversely do not treat a hash table, vector or machine word as an axiom for the corresponding mathematical object. When the source observes a set-theoretic representation, implement the exact corresponding operation or reject unsupported execution. Avoid eager tree expansion of a shared DAG during equality, hashing, conversion and output; exact external structural-value requirements still apply. Preserve existing artifact format and trust status; do not silently replace it with a runtime handle.

## 4. Numeric backend

Use checked machine-sized fast paths for small exact integers, with promotion to arbitrary precision on representation overflow; canonicalize/demote when useful, without changing the value. The preferred large-integer backend is GMP (`mpz_t`), and GMP `mpq_t` is the preferred exact rational backend if/when a real rational producer is supported. Wrap initialized native resources with owning Rust RAII, use documented APIs, borrow inputs and reuse a destination only when its operation permits overlap and ownership allows mutation. No raw struct memcpy, double clear, stale limb pointer, unchecked narrowing, silent truncation or modular wrap of mathematical arithmetic. Match signed division/remainder, zero denominator and normalization to the resolved mathematical operation, not whichever GMP function is convenient. Do not assume every library functor is executable. Tag layouts, word thresholds and exact FFI wrapper/library choice are implementation details, to freeze with the corresponding real numeric slice, not a new kernel primitive.

For later approximate floating-point execution prefer MPFR (built on GMP), not GMP mpf as an implicit real-number model. Correct rounding at explicit precision does not prove equality to the exact real. Specify operation identity, bit precision, exponent range, rounding, subnormal/overflow behavior, signed zero, NaN/infinity and conversions before supporting a floating-point profile; fixed IEEE formats and arbitrary precision may require different contracts. Never admit an approximation as exact real arithmetic. This design does not authorize float implementation, a new builtin type, or a floating-point proof rule. Keep native arithmetic confined to supported runtime operations and existing replay/strict policy. Neither GMP nor MPFR alone is proof authority.

Review licenses, selected Rust bindings and linkage/distribution obligations before adding dependencies (GMP library LGPL-3.0-or-later or GPL-2.0-or-later; MPFR LGPL-3.0-or-later). Preserve the core project's license; do not assume a statically bundled distribution is automatically compliant. Prefer platform-provided shared libraries where practical; record build/reproducibility and executable semantics/version compatibility. See [GMP memory management](https://gmplib.org/manual/Memory-Management), [GMP copying](https://gmplib.org/manual/Copying), [MPFR](https://www.mpfr.org/) and [MPFR FAQ](https://mpfr.org/faq.html). No Cargo dependency or mandatory linkage is introduced in this document.

## 5. Resource safety and proof boundary

A computation may exhaust physical resources even when abstract termination is verified. Preserve E0331 versus E0333 versus invalid import and cancellation; memory allocation exhaustion supplies no E5 or mathematical failure. Do not promise recoverable OOM or hard memory/deadline bounds merely because the Rust caller tracks allocations: native GMP/MPFR and allocator paths may abort, allocate scratch storage, or be noninterruptible. Bound sizes where a sound supported resource policy permits, account for reachable payloads, reserved capacity, native scratch/limbs and frames, and document measurement coverage. If hard isolation/recovery is required, consider supervised execution with an actual OS limit; never fabricate an E0333 cause or a return from a crashed worker. Do not change existing steps/timeout/nest semantics or set an arbitrary mathematical size bound. Interrupted or failed evaluation cannot publish accepted evidence; normal returns still require R6/R7 validation and conversion. No relaxation of replay or dependency binding.

## 6. Implementation stages and evaluation

- R4: establish the private handle/frame convention, borrowed input and owned return, acyclic ownership and cleanup; start with the existing genuine minimal identity-return slice, not a full numeric/collection VM. Add no mandatory GMP dependency to that slice.
- R5: extend actual control-flow/recursion/collection producers with the same rules; use checked numeric fast paths and GMP at the corresponding supported arithmetic slice; copy-on-write/unique mutation as collections arrive. Keep the real producer and proof-gate prerequisites.
- After measured baseline: add local liveness/last-use retain/release elimination and bounded region/escape optimization where useful. Interprocedural summaries/consuming ABI, tagged layouts, allocator tuning and specialized persistent structures are optional measured optimizations, not initial completion gates.

Tests at each supported source/runtime slice: large identity/borrowed argument and returned subobject survive caller/callee release; duplicate arguments and shared nested values remain independent under update; self-containing RHS uses old value without cycles; live iterator and immutable captured value unchanged; recursive return, early exit/failure and cancellation clean up owners; inline-to-big promotion, sign/division edge cases, exact cross-representation equality; malformed ownership/invalid artifact/unsupported operation yields no proof. Use genuine accepted source/executable routes, distinguish internal unit tests from source-to-artifact success. Do not add fake R4/R5 coverage.

Measure allocations/frees, payload bytes copied, retain/release counts, live/peak bytes and wall time (separately from compilation, serialization, replay). Compare geometric sizes for pass-through calls and return chains; expected call overhead independent of already materialized payload size. Test long loops with bounded live data, unique vs shared collection updates, recursion, small/large arithmetic and Tracer-like DAG work; include native allocation costs where observable. Record baseline and compare equivalent verified results; no numeric release gate or speed claim without measurement.

## Open questions

Freeze exact handle layout, ownership mechanism/ABI, arithmetic bindings and operation coverage with the applicable real producer. Resource isolation, memory-budget accounting/diagnostics, floating-point profile, deterministic enumeration policy within permitted semantics, and advanced static optimization remain separate measured or owner decisions. No need to settle these before the narrow R4 pass-through pilot beyond its actual value/lifetime contract.
