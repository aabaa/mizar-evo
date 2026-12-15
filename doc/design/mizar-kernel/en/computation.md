# Boolean computation evidence

[Japanese](../ja/computation.md) · [Algorithm semantics](../../../spec/en/20.algorithm_and_verification.md#2097-trust-model-and-kernel-checking)

VC authenticates source, Core, flow, Base interpretation and snapshot for the
[bounded Boolean language](checker.md#bounded-boolean-normal-return).
`boolean_paths` validates every term, formula, statement, complete storage guard
and lexical read/write scope before rebuilding the entire CFG. Equality and
prefix negation are the executable clause grammar. Initialized const/var locals
capture Boolean values in ordinary or ghost storage and writes require initialized mutable locals.
Nested branches and missing else paths use the actual joins. Branch-local Lets
are unnamed const captures from authenticated tuple expansion. Unsupported or
malformed statements refuse even on unselected paths. Rebuilding compares all
contexts and conservative assignment effects, so omitted writes cannot be hidden.

The shared finite interpreter reads each RHS once from the current store and
retains immutable copies. It follows the actual entry and condition-selected
successors, updating only the named guarded local. Source-authenticated tuple
lowering captures both coordinates before its uninterrupted pair of writes;
field lowering uses the TG correspondence owned by checker. All requires restrict
the two-input domain conjunctively. Each actual normal result satisfies every
plain ensures under simultaneous immutable input/result binding. The exact
complete result guard may stand as Core's no-plain-ensures placeholder. Unsafe
clauses remain VC assumptions and do not enter this proof.

`boolean_paths` returns `Result<[BooleanPath; 2], &'static str>`:
`None` with an empty path means excluded input; `None` with a nonempty path means
semantic failure of a partial algorithm; `Some(bit)` means normal return. An
admitted failure in a declared terminating algorithm refuses with
`boolean.e4_failure`; a false normal clause refuses with
`boolean.e2_postcondition`. Stuck paths and cycles refuse, and CFG/frame changes
refuse with `boolean.frame`. Failure supplies no normal-return fact.

`boolean_program_paths` checks dependency bodies in order. Ordinary and ghost body terms can use unary Apply, with an earlier operand and a previously checked target. Each reached operand selects the corresponding complete child derivation. Excluded inputs fail the call obligation. A failing child stops the caller before any write or continuation. VC binds a public terminating citation only after E2 and E4, retaining the original universal input guard and requires, then one existential result guard with every ensures. Unsafe dependencies are ineligible.

For each admitted input with ghost writes, replay the same CFG with those
effects omitted. [Isolation](../../mizar-core/en/control_flow.md#ghost-effects)
keeps the arguments of each retained operation identical by induction on the
ordinary writes. Compare the exact block path and return or failure. Even a
partial caller must establish a normal result for each reached ghost operand.
A child failure there refuses with `boolean.ghost_return` before erasure.

E5 remains limited to the original immutable identity profile. Check each
candidate's semantics version, context, application site, actual input, ordered
entry-to-return blocks and normalized output against the same interpreter.
Reject missing, extra or changed transitions. Instantiate both complete mode
guards and the sole equality by simultaneous replacement of distinct parameter
and result variables with admitted ordinals. The ordinary theorem may project
only the actual conclusion of this premise. No Rust, cached result table or
contract uniqueness supplies a transition or widens proof import.

## Trust Statement

This is trusted kernel code. It performs no proof search, no SAT solving,
no ATP search or backend invocation, no premise selection, no overload
resolution, no cluster search, no implicit coercion insertion, no fallback
inference, no acceptance from backend-reported success alone, no source
loading, no cache lookup, no artifact lookup, no wall-clock or random-state
reads, no unordered iteration dependence and no hidden reads of mutable
compiler-global state.
