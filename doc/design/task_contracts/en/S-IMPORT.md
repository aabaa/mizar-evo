# Task S-IMPORT: Versioned module interfaces
Canonical language: English. [Japanese pointer](../ja/S-IMPORT.md).
Full tier, ready after [S-LOCAL](S-LOCAL.md) and [S-PKG](S-PKG.md).
Owner [mizar-resolve](../../mizar-resolve/en/00.crate_plan.md#task-index).
Consumer [Checker](../../mizar-checker/en/source_sequent.md). Downstream M1b.

## Boundary

Apply [S-IMPORT](../../todo.md#ready-order), [Q1-2 and Q5-1](../../spec_phase4_19a_decisions.md),
EN [11.2–4](../../../spec/en/11.symbol_management.md#112-scope-and-visibility),
[12.1–6](../../../spec/en/12.modules_and_namespaces.md) and
[23.2–5](../../../spec/en/23.package_management_and_build_system.md#232-versioning-and-dependency-resolution).
The [import view](../../mizar-resolve/en/imports.md#published-import-view) lacks a locked
per-importer source graph and checked use sites (source gap).
Join [Cargo keys](../../mizar-build/en/planner.md#cargo-package-identity), Session disk sources,
[real intake](../../mizar-resolve/en/resolved_ast.md#edition-bound-frontend-intake),
existing path, graph, declaration, lexical, name and canonical summary owners.
Keep public origins, full dependency interfaces and ordered argument references.
Require source correspondence even on summary load. No caller-supplied bindings.
Checker consumes the same resolved occurrences and original declaration signatures.
Only existing edition-bound core carries primitive identity.

Cover public predicate notation, definition labels, theorem references and ordinary
Algorithm calls over object/set headers. Refuse unsupported applications.
Keep resolution separate from body validation, proof, trust and executable admission.
For [Formal #60](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7755128030), extend [locked source interfaces](../../mizar-resolve/en/imports.md#locked-source-interfaces) to [plain structures](../../../spec/en/05.structures.md#52-syntax) with stored fields.
Keep selectors and ordered field declarations on one lexical owner. Refuse parameters, defaults and properties. Defer imported construction, selection and typing.
For [X-REL](X-REL.md), bind functor activation through its last consecutive property clause under [§10.6.1](../../../spec/en/10.functors.md#1061-functor-properties) and §12.
Close the notation gap by loading each original functor without separate property names or proof status. M-DEF retains proof obligations.
Defer general overload/instance and signed alias selection to M-ROOT, alias expansion
to M-ALIAS, execution to A-CALL and strict artifact use to M1b. No registration,
Kernel, wire schema, cache policy, public diagnostic or trace change.
Update paired owners and the [coverage audit](../../spec_coverage_audit.md#coverage-matrix).

## Matrix and exit

Use [locked 2026 tests](../../../../crates/mizar-test/tests/module_imports.rs).
Start with a producer like [symbolic predicate](../../../../tests/miz/pass/predicates/pass_proof_verification_pred_symbolic_infix_001.miz)
and an importing theorem. Cap at ten families. Pair each negative with a valid control reaching its owner. Assert exact internal
stage and reason. Parser failure cannot stand in for a semantic refusal.

1. Same path and API in two versions select different keys via Cargo renames.
2. Relative, branch, alias and transitive re-export paths preserve one origin and imported lexical activation. Ordinary dependencies stay hidden.
3. Resolve a citing client through public labels and theorem names without proof bodies or proof credit.
4. Graph rejects direct and indirect cycles. Path resolution rejects unknown roots and package escape. Export resolution rejects non-imports.
5. Name lookup rejects private and ambiguous uses in either order. Path resolution rejects conflicting aliases. Qualified uses succeed. Include bare and qualified nullary Functor terms under §§4.7.3, 10.10, 13.2 and 19.4.
6. Check current declaration priority and lexical qualifier shadowing. Name lookup rejects hidden and invisible paths without fallback.
7. Fresh core alias and original select one primitive. Path resolution rejects core collisions and invalid paths.
8. Check imported call target and ordered actuals. Checker rejects arity and operand type mismatches against original headers. For an Algorithm returning `fol_zero`, check the original zero-operand pattern and object/set result header. Keep calls and citations distinct.
9. Reload canonical summaries deterministically. Intake rejects mismatched source. Summary loading rejects foreign identity, stale source hash and altered direct or transitive interfaces.
10. Compare cold, warm, edited, renamed, layout and reordered inputs at Checker. For S-IMPORT-M-DEF-NULLARY require the exact default or explicit public origin on reload. [M-DEF](M-DEF.md) retains definition and result guard obligations.

Within 2, 5 and 9 test Leaf and FolSignature, private hiding, forwarded identity, complete signatures, deterministic reload and a changed later field. Check unsupported
forms at interface loading. Retry Formal's dependency and multi-source probes separately.
In the same families load Base relations, check forwarded functor origins, private hiding and reload. Reject detached or duplicate clauses.

Require independent intent and boundary review, combined diff and specialist recheck,
fmt, affected and workspace Clippy, policy and documentation checks, resolver and
Checker regressions, real integration and one serialized genuine-solver full run.
