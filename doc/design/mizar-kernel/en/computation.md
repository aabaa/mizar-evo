# Boolean computation evidence

[Japanese](../ja/computation.md) · [Algorithm semantics](../../../spec/en/20.algorithm_and_verification.md#2097-trust-model-and-kernel-checking)

For the [bounded Boolean language](checker.md#bounded-boolean-normal-return)
the only live store is one immutable guarded ordinal. VC authenticates the
source, Core, flow, Base interpretation and snapshot. Against that program
check each candidate's semantics version, context, application site, actual
input, ordered entry-to-return blocks and normalized output. Reconstruct
successors from equality and the exact operands. Reject missing, extra or
changed transitions. No Rust, cached result table or contract uniqueness
supplies a transition.

Instantiate both complete mode guards and the sole equality by simultaneous
replacement of distinct parameter and result variables with admitted ordinals.
The ordinary theorem may project only the actual conclusion of this premise.

## Trust Statement

This is trusted kernel code. It performs no proof search, no SAT solving,
no ATP search or backend invocation, no premise selection, no overload
resolution, no cluster search, no implicit coercion insertion, no fallback
inference, no acceptance from backend-reported success alone, no source
loading, no cache lookup, no artifact lookup, no wall-clock or random-state
reads, no unordered iteration dependence and no hidden reads of mutable
compiler-global state.
