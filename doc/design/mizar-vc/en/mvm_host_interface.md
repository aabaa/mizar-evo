# MVM host interface and external-effect isolation

> Canonical English; [Japanese companion](../ja/mvm_host_interface.md).
> Internal design for [spec §20.9.6](../../../spec/en/20.algorithm_and_verification.md#2096-external-effects-and-host-boundary) and §20.10. The [memory model](mvm_memory_model.md) and existing R2–R7 verification boundaries apply. No new runtime endpoint or public ABI is implemented by this document.

## Responsibility boundary

| Host (outside Algorithm execution) | Algorithm / runtime |
|---|---|
| Acquire explicit inputs, read/write files, invoke processes, network, clocks, randomness, application orchestration | Compute on mathematical input values with local state only |
| Encode/decode or transport values, enforce resource limits, report actual process observations | Implement resolved operations, preserve value semantics, return a value or report failure/incompleteness |
| Act on returned descriptions of requested effects | Never execute external actions through such descriptions |

The host may be effectful. In an independently verified tool such as mizar-evo-formal, keep semantic transformation and validation in the designated Algorithm, not in transport or application-specific glue. This is a project-level responsibility restriction, not a claim that the language can prove arbitrary host code pure.

Use only resolved, supported runtime operations and validated executable dependencies. No arbitrary source FFI, host callback, process/clock/environment/RNG service, or dynamic symbol lookup that supplies mathematical inputs. A host-provided seed or byte sequence is an ordinary explicit value. The same rules hold through templates, private helpers, imported calls, JIT and AOT. Native imports for GMP/MPFR, allocation and runtime services must implement a known operation or internal runtime mechanism; do not expose ambient host capabilities. Bind the exact runtime operation identities and implementation compatibility to the validated executable. Backend loading and dispatch must not substitute an unverified implementation. This is a semantic boundary; it is not a claim of sandbox security against malicious native code.

## Values and lifetime

- An invocation identifies the exported callable, executable/dependency identities and compatible runtime/value-interface version; check the declared input types, context and representability before execution. Treat host-supplied values and evidence as inputs, not accepted mathematical facts.
- Same-process interface: prefer opaque typed owning/borrowed handles and immutable input views; no raw mutable access to shared mathematical payloads. The caller must keep borrowed storage alive and unchanged throughout its use. Acquire ownership before a value escapes its borrow; release through the matching runtime. Reject invalid or incompatible handles; define the lifetime and synchronization contract before exposing a foreign entry point. No mandatory deep copy merely for crossing a call boundary.
- Process boundary: use an exact, versioned, lossless codec for the supported finite values and their required context. Check record/tag/type identity, bounds, framing and complete consumption; reject ambiguous, malformed, truncated or unsupported payloads, not approximate or silently repair them. Preserve arbitrary precision, set extensionality, sequence order/duplicates, and resolved syntax identities. Demonstrate decode(encode(v)) = v for supported values. A codec's correctness does not imply truth of the transported claims.
- Do not require JSON, a specific process protocol, a C ABI, an external runtime crate, or a universal serialization of abstract/infinite sets. Exact layout, ownership API, codec and packaging are frozen only for an actual consumer and supported fragment. The pure in-process R4 pilot does not depend on them.

## Outcomes and trust

Distinguish normal return with a complete matching value, unsupported/invalid input or executable, execution failure, resource exhaustion/cancellation, transport/protocol failure and host process crash. Report only observed causes; a successful process exit is not itself a normal return. Preserve the original request/executable/input identities. A normal returned application-level error is not an execution failure. No incomplete or failed result publishes a success or a mathematical non-return claim.

For verification-time use, require the original authenticated call, input/context, accepted definition, executable correspondence and applicable R6/R7 admission, conversion and replay. External return bytes, a host success flag, a hash, or a native compiler verifier do not independently establish E5 or Kernel acceptance. Public application interfaces must not mint proof evidence. Resource monitoring and diagnostics may observe execution but cannot inject mathematical values or relax proof policy.

## Implementation notes and open questions

Extend existing R4/R5 and backend contracts only for their actual supported operations: test that the runtime cannot expose host effects, that unsupported calls are refused, that explicit input bytes survive value conversion and borrowing, and that failures do not become return facts. Test transitive template/import boundaries when those routes exist. An external consumer's later interface contract must cover version mismatch, stale/malformed values, borrowed/owned lifetimes, exact round-trip, failed/incomplete execution and request/result mismatch. No host codec, general-purpose embedding API, process sandbox, new effect system or parallel execution feature is an R4 readiness gate. Keep external integration deferred until needed; do not change the existing runtime execution plan.
