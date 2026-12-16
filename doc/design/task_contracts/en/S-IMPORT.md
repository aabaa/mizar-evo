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
Join [Cargo keys](../../mizar-build/en/planner.md#cargo-package-identity), Session disk sources,
[real intake](../../mizar-resolve/en/resolved_ast.md#edition-bound-frontend-intake) and the [import view](../../mizar-resolve/en/imports.md#published-import-view).
Reload original public signatures, dependency interfaces and ordered references.
Require source correspondence without caller bindings. Primitives require edition-bound core.
Resolve public predicate notation, labels, theorems and object/set Algorithm calls. Reject unsupported applications. No proof, trust or execution.
For [Formal #60](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7755128030), publish [plain structures](../../../spec/en/05.structures.md#52-syntax)
as one [lexical owner](../../mizar-resolve/en/imports.md#locked-source-interfaces) with ordered fields and selectors. Refuse parameters, defaults and properties.

For [X-REL](X-REL.md), bind activation through each functor's last consecutive property clause under [§10.6.1](../../../spec/en/10.functors.md#1061-functor-properties) and §12. Publish no separate property names or proof status. M-DEF retains proof obligations.
**S-IMPORT/M-DEF next48** (full after #129–138, new definition classes and result semantics).
[Checker](../../mizar-checker/en/source_sequent.md#imported-registration-views) replays each origin once in dependency order, including predicates, Structures and hidden dependencies. Respect module imports, declaration order and label visibility.
Apply [M-DEF](M-DEF.md), EN [3.5/7](../../../spec/en/03.type_system.md), [5.5/7/8](../../../spec/en/05.structures.md), [10.3–6/12](../../../spec/en/10.functors.md) and [16.5–6](../../../spec/en/16.theorems_and_proofs.md).
For equals returning plain structures with set fields retain the exact owner at constructors and calls and complete result guards for Kernel discharge.
Preserve [producer registration scopes](M-REG.md). Exclude indexed or dependent-field results, implicit structure descriptions, new selectors and imported theorem reuse.
Defer general overload/instance and signed alias selection to M-ROOT, expansion to M-ALIAS, execution to A-CALL and strict artifacts to M1b.
No registration, Kernel, schema, cache policy, public diagnostic or trace changes.
Update paired owners and [coverage audit](../../spec_coverage_audit.md#coverage-matrix).

## Matrix and exit

Use [locked 2026 tests](../../../../crates/mizar-test/tests/module_imports.rs) with a [predicate](../../../../tests/miz/pass/predicates/pass_proof_verification_pred_symbolic_infix_001.miz) and importing theorem.
Ten families maximum. Pair successes with exact failure stages and reasons.

1. Renamed identical APIs retain distinct versioned Cargo keys.
2. Relative, branch, alias and re-export chains preserve origin and lexical activation. Hide ordinary dependencies.
3. Resolve competing public definition/theorem labels without bodies or proof credit (next53). [next50](https://github.com/aabaa/mizar-evo-formal/pull/84) preserves masked structure slots across visibility modifiers. Check collisions, predicate identity, citations and refusals.
4. Reject direct/indirect cycles, unknown roots, package escape and non-import exports.
5. Reject private/ambiguous uses in either order and conflicting aliases. Include qualification and bare/qualified nullary Functors (§§4.7.3,10.10,13.2,19.4).
6. Check local priority and qualifier shadowing. Reject invisible/hidden paths without fallback.
7. Core alias and original select one primitive. Reject collisions and invalid paths.
8. Validate imported targets and ordered operands against original headers, including fol_zero's nullary object/set return. Reject arity/type mismatches. Separate citations.
9. Reload deterministically. Reject mismatched intake, foreign identity, stale source and altered direct/transitive interfaces.
10. Compare cold/warm, edited, renamed, layout and reordered Checker inputs. Require exact default/explicit public nullary origins. M-DEF owns guards.

**[next54](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7773283997)** full after #142. Resolve missing [prefix Functors](../../../../tests/miz/pass/overload/pass_advanced_semantics_ordinary_root_001.miz) (§§3.5,10.8/10,13.2,19.6.3,20.1.3/4.1).
Within 2/5/6/8/10 add up to three groups. Check nested operands, repetition, widening, notation, scope and Boolean call separation. Expose Resolver bindings for lexical initializers and postcondition results.
Within 2/5/9 test Leaf/FolSignature privacy, forwarding, complete signatures, reload, later-field edits and unsupported interfaces. Retry dependencies, full file, prefix and multi-source CLI separately.
Likewise load Base relations, check forwarded Functor origins, privacy and reload. Reject detached/duplicate clauses.
Within 2/5/10 allow three next48 groups covering diamond predicate citations, origin, slot, order, reload and stale edits.
Reject private, hidden, ambiguous or wrong citations, scope leaks and unproved producer/client goals.
Check local/linked structure results, field order, wrong owners, set confusion, branch mismatches and unproved field guards alongside [constructor controls](../../../../crates/mizar-test/tests/foundation_pin/m_seq.rs).
Retry Formal #82 theorem and fixture prefixes separately without modifying Formal or issuing artifacts.

**S-IMPORT/M-DEF next49** (full, new prefix lookup and qualified citations). EN [9.1/3/5/9](../../../spec/en/09.predicates.md), [14.2.1](../../../spec/en/14.formulas.md) and §16.5.
Within 2/3/5/8/10 verify [Formal #83](https://github.com/aabaa/mizar-evo-formal/pull/83) FolSubsetDef/Test cold and reloaded under release policy. Preserve symbols and slots through aliases and diamonds.
Check asymmetric operands, pattern mismatches, private/unforwarded heads and labels, package collisions, competing theorems and hidden qualifiers. Reject unresolved citations.
Keep proof labels scoped. Kernel rejects unrelated or missing citations here and false goals.
Require independent intent, combined and specialist reviews, fmt, affected/workspace Clippy, policy/docs checks, Resolver/Checker regressions, real integration and serialized genuine-solver full regression.
