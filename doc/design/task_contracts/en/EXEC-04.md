# Task EXEC-04: Native compilation strategy

Canonical language: English; [Japanese companion](../ja/EXEC-04.md).
Status: complete, design/measurement planning only. Gate tier: full (native refinement and trust-boundary design).
Owner: [mizar-doc](../../mizar-doc/en/00.crate_plan.md) (sole design coordinator); existing implementation owners retain authority.
Sole design coordinator: [mizar-doc](../../mizar-doc/en/00.crate_plan.md); existing implementation owners retain authority.
Readiness: P1 design; relevant EXEC-01/02 inputs, existing Doc tasks 16–22. EXEC-03 findings inform optimization, not a hard prerequisite.
Authority: [Chapter 20 §§20.9–20.10](../../../spec/en/20.algorithm_and_verification.md), [MVM R3](MVM-R3-ARTIFACT-LOADER-DESIGN.md), [MVM R4](MVM-R4-EXECUTOR-DESIGN.md), [performance roadmap](../../performance_optimization_roadmap.md).

## Scope

- Compare Rust/C emission (including exact big-integer and collection bindings), LLVM and Cranelift or other justified native approaches. Evaluate compile latency, runtime throughput, memory, portability, toolchain dependencies, ABI/FFI, deterministic artifacts and maintenance. No first target, JIT or backend is selected here; Doc task 21 owns that decision.
- Specify the common semantics-to-native lowering/refinement and extraction selection of verified terminating algorithms, including erasure, exact numeric/collection behavior, external calls, failure and representation correspondence. Distinguish extraction for external programs from use of native results in theorem proving.
- Native results do not become by-computation evidence by default. Any future proof-time native route requires separately reviewed compiler/runtime trust or independently checked evidence, and R6/R7 policy with exact provenance/identity. No new Kernel rule or unchecked native fallback.
- Deliver comparative design and phased recommendation (start one backend only), including compile amortization for repeated calls, matched benchmarks and correctness controls. Native completion must not gate MVM. Reuse Doc 18/21 and EXEC-02; no extraction implementation or spec change here.

## Exit and restrictions

Reviewed compact EN/JA design, exact existing-owner handoff, unresolved questions and bounded later implementation/measurement contracts as needed. No code, new grammar, proof status, trusted primitive, backend selection by fiat or fabricated tests. Keep VC53-E1, P6/P13, P10, PERF-A01 and existing MVM execution/admission gates; no global dispatch gate or new independent queue. Review specification, trust/ownership, test sufficiency, scope and EN/JA consistency; run documentation/link checks before design closeout.

## Delivery and validation

Affected artifacts: this contract pair and paired [Doc21 backend design inputs](../../mizar-doc/en/extract_backend.md), linked from the existing Doc task list. Reuse [Doc16 selection](../../mizar-doc/en/extract_select.md), Doc18/21 and EXEC-02 ownership; do not resolve their open policy/format/target decisions. EXEC-01 branch inputs remain provisional until integrated. Gap addressed: native comparison/refinement and measurement planning; no implementation or specification coverage credit changes.

Design-review matrix (six cases, no executable tests claimed): verified terminating roots with accepted obligations and matching dependencies → candidate only under Doc16 policy; partial/unverified/missing bodies → refusal; ghost escape or unsupported operation/binding → refusal; exact arithmetic and collection representation changes → correspondence obligation; explicit failure or resource exhaustion → no normal result/evidence; changed provenance or native result submitted as proof → no admission bypass. Future owner contracts instantiate positive/negative controls, not new semantics here.

Review roles: specification/trust/ownership, test-plan sufficiency, design precision, removable-only volume, EN/JA and final consistency. Documentation checks: `cargo test -p mizar-checker --test lint_policy` and `cargo test -p mizar-test --test lint_policy` (including local links/fragments and volume). No executable change: fmt, Clippy, runtime tests and full regression await their applicable cadence triggers.
