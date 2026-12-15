# Task M-ALIAS: Transparent type aliases across locked imports

Canonical language: English. [Japanese pointer](../ja/M-ALIAS.md). Full tier.
Owner [mizar-checker](../../mizar-checker/en/todo.md#m-alias) with
[mizar-resolve](../../mizar-resolve/en/00.crate_plan.md#task-index).
Ready after [M-ACT](M-ACT.md) and [S-IMPORT](S-IMPORT.md).

[PERF-B03](../../performance_optimization_roadmap.md#work-packages) scope reuse after the [requested measurement](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7730317137).
Replace Checker's per-lookup arena scan with [Resolver](../../mizar-resolve/en/imports.md#locked-source-interfaces) parent traversal for alias names, qualifiers and value actuals. No cache.
Keep ordinary lookup and refusal precedence. Extend case 3 with sibling scope and shadowed qualifier controls. Repeat the release alias versus builtin workload.

## Scope

[Row](../../todo.md#ready-order), [Q1-1](../../spec_phase4_19a_decisions.md),
EN [3.3](../../../spec/en/03.type_system.md#33-type-expressions),
[18.2](../../../spec/en/18.templates.md#182-template-declarations),
[18.12](../../../spec/en/18.templates.md#1812-transparent-type-alias-interfaces),
[11.2–4](../../../spec/en/11.symbol_management.md#112-scope-and-visibility)
and [Appendix A](../../../spec/en/appendix_a.grammar_summary.md).
Syntax and [Parser](../../mizar-parser/en/grammar.md) lack an alias declaration.
[Resolver](../../mizar-resolve/en/symbols.md#constructor-actual-roles) lacks alias
bindings and persisted interfaces. [Checker](../../mizar-checker/en/source_sequent.md)
checks imported operands against object/set headers without alias expansion.

Support named module aliases (public default or private), lexical definition aliases
and explicitly public definition aliases. Use enclosing type and dependent value
formals, explicit ordered bracket actuals and lexical alias chains over the existing
object/set import profile. Check every actual including erased values. Bind each RHS
at declaration, retain transitive dependencies and substitute by binder identity.
Use the locked module summary with versioned public declaration, ordered domains and
expansion, checked against original source on reload. Keep private helpers private.
Compare canonical expanded types on actual importing Checker occurrences. Preserve
ordinary directed widening separately. No alias identity in normalized types.

No new type IR, wire schema, equivalence search, Mode, mapping, registration,
proof, Kernel or trust change. Defer general Template inference, overloads, additional
constructor and semantic type admission, mutable, proof and Algorithm scopes. No
diagnostic policy, trace or corpus credit change. Keep the coverage audit's broader
chapter obligations open.

## Matrix and exit

Use real locked packages in [module_imports.rs](../../../../crates/mizar-test/tests/module_imports.rs)
and test-first producer and client under tests/fixtures. Establish the shared fixture
before extending it. Cap at nine families. Require clean earlier phases and specific
stage and reason for each semantic refusal, with matched valid controls.

1. Instantiate a dependent alias on import and check the direct expansion in the same consumer.
2. Change the expanded radix and observe operand rejection. Check distinct formal slots.
3. Preserve declaration binding under caller shadowing, lexical capture and nested substitution.
4. Reject self and indirect cycles, forward and unresolved names, duplicate declarations.
5. Reject missing and surplus actuals, wrong roles and incompatible erased value domains.
6. Reject direct, transitive and domain-dependent escaping captures.
7. Hide private and lexical aliases. Check qualification and ambiguity across versions.
8. Reproduce canonical interfaces after reload. Reject stale source and forged interfaces.
9. Compare clean, warm, edited, renamed, relaid out and independently reordered inputs.

Require independent intent and soundness reviews, combined and specialist diff reviews,
fmt, affected and workspace Clippy, policy, planning, links, affected owner and corpus
tests and one serialized exact-tree full regression with genuine solvers.
