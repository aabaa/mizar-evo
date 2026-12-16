# Task M-REG: Source registration activation and signed facts

Canonical language: English. [Japanese pointer](../ja/M-REG.md).
Full tier after [M-DEF](M-DEF.md) and #97 for dependent matches.
The [Checker](../../mizar-checker/en/00.crate_plan.md#task-index) owns source
typing and [Proof](../../mizar-proof/en/00.crate_plan.md) owns admission.
Apply [M-REG](../../todo.md#ready-order), [Q1-5](../../spec_phase4_19a_decisions.md#q1--type-identity-and-semantics),
[§§17.1–5, 7–10](../../../spec/en/17.clusters_and_registrations.md),
[§§8.2–4](../../../spec/en/08.type_inference.md) and
[§§13.6.2, 4](../../../spec/en/13.term_expression.md).

## Boundary

Close the gap between [local source definitions](../../mizar-checker/en/source_sequent.md#local-definitions)
and [closure and replay](../../mizar-checker/en/cluster_trace.md#trace-model).
Use the existing [Kernel obligations](../../mizar-kernel/en/checker.md#local-definitions)
and [policy](../../mizar-proof/en/status.md#local-fixed-view-checking).
Apply [signed views](../../mizar-checker/en/source_sequent.md#signed-registration-views)
to same-value set `qua` after proof from prior citations. Preserve exact existential witnesses.
Extend #97 to all compatible joins over plain set loci, signed Attribute prefixes,
exact [dependent Mode](../../../spec/en/07.modes.md#77-dependent-modes) actuals and selected functor applications.
Require full guards, the original baseline and first support. No inference from equality, scope or demand.

Full tier after #115 for producers that consume imports.
Apply [S-IMPORT](S-IMPORT.md), Q1-2 and Q5-1 under §§11.2–5, 12.3–6, 17.8.4, 17.9.6 and 23.2–5.
[Locked headers](../../mizar-resolve/en/imports.md#locked-source-interfaces) lack admission evidence.
Require [fresh origin checks](../../mizar-proof/en/status.md#imported-registration-evidence) and [importer replay](../../mizar-checker/en/source_sequent.md#imported-registration-views).
Rebuild each relevant original once in dependency order. Resolve names and citations, replay rules and restrict exact inhabitation to each module’s own imports and earlier declarations.
Defer general guards, Mode conversion, changing views, scripts and persistence.
No new proof rule, axiom, trust, receipt input, witness, reduction, root selection or trace promotion.
Update the [audit](../../spec_coverage_audit.md) for source-only activation. Keep local entry points closed to imports.

## Matrix and exit

Retain the source controls in [m_seq](../../../../crates/mizar-test/tests/foundation_pin/m_seq.rs) and `module_imports`, including #97
for signed conflicts, cycles, existence, stale policy and proof independence,
the [cluster seeds](../../../../tests/miz/pass/clusters/) and
[guard refusal](../../../../tests/miz/fail/clusters/fail_cluster_functorial_for_guard_001.miz).
The inactive fatal-conflict expectation stays with S-TRACE.

1. Match signed shared loci in either premise order. Reject inconsistent, missing, reversed or wrong-sign facts and object-only substitutions.
2. Keep multiple instances, including chains through derived keys. Reject unbound loci, unseeded cycles and leakage across uses. Preserve determinism.
3. Bind dependent Mode actuals only at the same resolved head and arguments.
4. Match reordered, repeated and nested functor patterns only on the selected application with its full guard. No reverse propagation.
5. Reject false coherence, capture, unsupported constraints and incomplete search. Require bounded closure and authenticated replay.
6. Keep the direct header control without importer activation or proof credit and both #104 [module_imports](../../../../crates/mizar-test/tests/module_imports.rs) families.
   - Match direct and forwarded aliases to the proved original on cold load and reload. Separate versions with equal labels. Exclude private and unexported dependencies.
   - Edit forwarding and proof separately. Check stale interfaces and summaries, fresh visibility, false coherence and incompatible policy at their owners.

Additional `module_imports` tests, capped at five families. Pin refusal stage and reason.
1. Type the warm-to-lit `qua` with one rule across reordered direct and diamond imports. Resolve no rule after hiding the last route. Reject a premise from a different version at matching.
2. Recheck cold and reloaded inputs. Invalidate stale dependencies and concurrent edits. Require Kernel rejection of false coherence under equal headers and policy rejection of a schema mismatch.
3. Replay imported dependent Mode matches and guarded functorial rules on the selected application. Chain with earlier local rules and preserve the term. Reject a wrong head, swapped actuals, missing guard, wrong sign, later support or substituted trace step at Checker.
4. Admit #115’s warm-to-lit-to-bright chain cold and reloaded. Return only client-visible originals. Reject missing producer support, false intermediate or transitive coherence, stale inputs and incompatible policy.
5. Share attribute identities across modules. Hide a rule and an existential behind an ordinary import. Require Checker view and Kernel inhabitation failures respectively, then success through explicit visibility.

Require independent intent, specialist soundness and diff review, combined integrity and final gates.
Check planning, links, parity, limits and locked unfiltered genuine-solver regression here.
Implementation also requires fmt, affected and workspace Clippy, lint policies,
focused source, closure, proof, import, Driver and corpus checks. Exit on all nine gates.
