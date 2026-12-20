# S7 — Verifying one Algorithm assertion

**Basic design draft** · [Processor #30](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7859081218) · [Formal #60](https://github.com/aabaa/mizar-evo-formal/issues/60#issuecomment-7859085790)

For one selected `assert`, can the verifier establish the **entire proposition at that program point**?
Share the description of the obligation across the existing proof routes. Keep their distinct
requirements for state, citations and proof. Start by comparing what each route produces.
This draft changes no implementation, supported input, diagnostic, pin, trust boundary, axiom,
inference rule or acceptance policy. Any change to those requires a separate decision.

[§20.4.2](../spec/en/20.algorithm_and_verification.md#2042-inline-assertions)
requires a justified fact in the current logical state. The result of the
[individual Proof entry](mizar-proof/en/status.md#individual-algorithm-assertions) is local to that selection.
It exports no fact and establishes neither reachability nor another checkpoint, loop, return,
execution, contract or package. It gives no E2, E4, E5 or strict evidence credit.

## Boundaries for one selection

Fix the locked graph, entry source, snapshot, policy and Algorithm owner. Identify the statement
by its node in that arena. For replay across loads join on package, module, input digest,
owner, half-open UTF-8 byte range and statement digest, then locate a unique node afresh.
Reject an absent, ambiguous, foreign or stale selection. Record processor revision separately
so the same input can be compared across revisions.

The following are responsibilities and information flows. They require no new public interface.

| Responsibility | Inputs and output | Stop or invariant |
|---|---|---|
| 1. Resolve names and check types | Resolve the formula, justification sites and candidate predecessors in their original scopes. Return binding and original symbol identities, chosen overloads, ordered actual, expected and result types, views, Structure owner, indices, field position and required guards. | Stop on ambiguity, wrong arity, invalid projection or type failure. Distinguish a profile restriction from a demonstrated mismatch. Record the failing subexpression and its owner. Never erase a guard to obtain a set. |
| 2. Translate the whole formula | From the parsed grouping and 1, produce a scoped formula with source origins, bound variables and free reads keyed by binding. Keep formation and definedness obligations. | Preserve polarity, operands, every chain link, quantifier order and guard scope. Retain parentheses in the source map even when removing a wrapper. Reject unsupported nodes, capture or residual syntax. No partial goal. |
| 3. Resolve and qualify citations | For each occurrence in source order, join 1 to the original declaration under the caller's imports. Retain spelling, qualification, range, identity and permitted role. Bind each to its replay slot once 4 fixes the prefix. | Check even redundant or unused occurrences before search. Reject hidden, unresolved, self, forward, wrong-role or mismatched targets. Visibility alone gives no premise. A broken producer must fail replay even if a different citation suffices. |
| 4. Determine state and prior dependencies | Use lexical scopes, typed reads and writes, control flow and required origins from 1–3. Return reaching versions, guarded transitions, scoped earlier claims and an ordered closure of original prerequisites with reasons for inclusion. | Separate mandatory replay, possible support and material inspected only for validation. Block missing or cyclic support and unsupported transitions. An unproved optional claim supplies no fact. Never infer an execution result from a declaration. |
| 5. Generate the verification condition (VC) | Instantiate 2 at the versions from 4. Assemble the original declaration sequence, application obligations, ordered local steps, all slots from 3 and the exact selected goal as input to the [X1 candidate producers][x1-producers]. | Account for each required path, guard, predecessor and occurrence. Refuse gaps, swapped owners or slots, and weakened conclusions. A VC or producer candidate gives no proof credit. |
| 6. Independently check the proof | Kernel authenticates the supplied evidence for that obligation under the [X1 consumer contract][x1-consumers]. Proof checks its actual dependency closure, effective policy, registrations and freshness before deciding the local result. | A failed prerequisite blocks the selected check. Missing, substituted, stale or unsupported evidence refuses under X1, without rescue by native search. Release success requires a complete successful Proof call under `VerifierPolicy::release()`. |

**Normative handoff.** Stages 5–6 MUST follow the [common evidence contract adopted in PR #213][x1],
fixed at its Owner-adopted revision pending integration. X1 owns the evidence payload,
scoped substitutions and binder/dependency binding, deterministic and ATP producers/consumers,
authentication, independent-witness requirements and refusal rules; S7 defines no parallel contract.
For this selection, 1–3 supply original symbols, the whole goal and polarity and every ordered
citation occurrence; 4 supplies reaching state versions, path guards and prerequisite identities.
Stage 5 binds these and the selected source node to X1's authoritative source/VC context.
Mandatory prefix replay, actual logical support and inspected-only material remain distinct
through candidate production, Kernel authentication and Proof's decision. A replay obligation
is never itself an available premise. Revalidate the pinned reference when X1 is integrated.

[x1]: https://github.com/aabaa/mizar-evo/blob/7ea9808230f16b2f3a211e832a8a77f2473d7b30/doc/design/architecture/en/08.reasoning_boundary.md#staged-evidence-handoff-x1-design-proposal
[x1-producers]: https://github.com/aabaa/mizar-evo/blob/7ea9808230f16b2f3a211e832a8a77f2473d7b30/doc/design/architecture/en/08.reasoning_boundary.md#obligation-authority-and-candidate-producer
[x1-consumers]: https://github.com/aabaa/mizar-evo/blob/7ea9808230f16b2f3a211e832a8a77f2473d7b30/doc/design/architecture/en/08.reasoning_boundary.md#evidence-consumers-and-refusal
[x1-migration]: https://github.com/aabaa/mizar-evo/blob/7ea9808230f16b2f3a211e832a8a77f2473d7b30/doc/design/architecture/en/08.reasoning_boundary.md#current-routes-and-migration-boundaries
[x1-controls]: https://github.com/aabaa/mizar-evo/blob/7ea9808230f16b2f3a211e832a8a77f2473d7b30/doc/design/architecture/en/08.reasoning_boundary.md#concrete-acceptance-questions

**Order.** First bound the syntactic region, including enclosing loops. After resolving the
region, formula translation and citation lookup can proceed separately.
State analysis traces reads back to their definitions and adds required origins. Process any
newly required predecessor with the same scope and typing rules before closing the dependency
set. Keep an edge from each use to its origin, distinguishing a type dependency, a value
read, a possible write, a justification and a mandatory staged obligation. Assign slots
in replay order, validate all uses, then generate and check the VC.
These dependencies permit early shape checks. They do not prescribe a new diagnostic order.
Preserve the first **propagated** stop, with selected site, offending site, stage, cause and
dependency path. Mark blocked stages unreached. Keep ignored attempts and speculative findings
separate. A failed selection cannot terminate a survey of independent sites.

**Logical context.** Follow [types](../spec/en/03.type_system.md), [formula encoding](../spec/en/14.formulas.md#147-logic-encoding-details),
[justification](../spec/en/16.theorems_and_proofs.md#165-proof-justification-by) and
[state transitions](../spec/en/20.algorithm_and_verification.md#20133-verification-condition-schema).
Keep a universal guard inside its binder as an antecedent and an existential guard with its witness.
Binder renaming preserves free identities, including receiver and index dependencies.
Neither arm of a disjunction is available on its own. An omitted justification supplies no
user citations. Record any support from a previous statement at its actual origin.
Unsupported justifications stay unsupported. Never drop a requested check or retry with fewer citations.

Read a write's RHS once in the old state. Give the destination a fresh normalized value under
its frozen type and guard. Retain captures, invalidate affected current facts including dependent
reads, and keep earlier facts tied to their original versions. For a conditional copy to `x`
with no else, the join is `(g ∧ x₁ = value) ∨ (¬g ∧ x₁ = x₀)` on normal continuations.
Cover both exits. Never carry a branch-local fact through the join unconditionally.
Only normal flow continues. At a loop account for later writes that can reach the next visit.
If an abstraction cannot cover all visits without assuming an invariant, decline the case.

**Trust.** Kernel is the last logical check. Source selection, translation and the correspondence
of state hypotheses to the program remain in the applicable trust basis
([§21.7.1](../spec/en/21.source_code_annotation_and_atp.md#2171-minimum-kernel-architecture-and-de-bruijn-criterion)).
Kernel checks the supplied sequent. It does not reconstruct the source program.
Keep the evidence method separate from transitive dependencies. A search result, matching hash,
pending VC or development-only attestation cannot replace replay. An incomplete check, timeout,
cancellation, stale snapshot or policy refusal yields no admission.

## Where the two revisions do this today

Static comparison of [main a061ec62](https://github.com/aabaa/mizar-evo/commit/a061ec62442d4eabe783db3c5fba76be05819ca8)
and [#194 cc91e16f](https://github.com/aabaa/mizar-evo/commit/cc91e16f3d1763c7cc6a31c94e0a48940d32efcd).
Checker's `source_sequent.rs` and Proof's `status.rs` are each byte-identical
between these revisions. Parser and Resolve also have differences across the trees, so this
comparison alone predicts no end-to-end verdict.

| Boundary | main `a061ec62` | #194 `cc91e16f` |
|---|---|---|
| 1 | [Selected reference checks](../../crates/mizar-checker/src/source_sequent.rs#L4380-L4399) call `check_references` with a range and extra operands. The [plain-set restriction](../../crates/mizar-checker/src/source_sequent.rs#L800-L818) on non-builtin heads in range precedes actual operand comparison. | Same restriction. A whole-module `check_module_references` result cannot stand in for it. |
| 2 | [Root dispatch](../../crates/mizar-checker/src/source_sequent.rs#L4151-L4162) peels parentheses for classification but asks for a built-in atom on the original formula outside named and quantified roots. [Reader::checkpoint](../../crates/mizar-checker/src/source_sequent.rs#L2499-L2592) already reads some nested connectives. | Same early stop. Nested support gives no general outer-formula route. |
| 3 | [List reader](../../crates/mizar-checker/src/source_sequent.rs#L4323-L4333) accepts multiple references for quantified goals (D5). [Role and slot lookup](../../crates/mizar-checker/src/source_sequent.rs#L4400-L4481) retains occurrences, including duplicates and aliases. | Same D5. Both use imported public predicates or explicit theorems for quantified goals. Named goals require an explicit theorem. Membership and const capture require a Functor slot. |
| 4 | [Local suffix and write selection](../../crates/mizar-checker/src/source_sequent.rs#L4237-L4322) vary by goal. [Quantified checks](../../crates/mizar-checker/src/source_sequent.rs#L4338-L4379) validate possible writes through enclosing loops but abstract current values without importing caller transitions. | Same. Quantified collection stages dependency Algorithms. [Staged assertion rows](../../crates/mizar-checker/src/source_sequent.rs#L4883-L4936) must correspond in order and content. These obligations never become premises for the selected goal. |
| 5 | [Contextual goals](../../crates/mizar-checker/src/source_sequent.rs#L4483-L4589) use implications and ordered Assume/Claim steps. [Isolated goals](../../crates/mizar-checker/src/source_sequent.rs#L4593-L4671) use equality comparison, transfer or direct membership. | Same `DefinitionSequence`. [assertion()](../../crates/mizar-checker/src/source_sequent.rs#L2006-L2018) exposes only the first slot and goal. Preserve the full `assertion_citations()` list. |
| 6 | [check_definitions](../../crates/mizar-kernel/src/checker.rs#L5332-L5357) checks each earlier item under its prior signature. [assertion](../../crates/mizar-kernel/src/checker.rs#L5705-L5796) checks local steps and all quantified list roles before list search. A single contextual use ends at `checkpoint`. | After a single-use miss, [assertion](https://github.com/aabaa/mizar-evo/blob/cc91e16f3d1763c7cc6a31c94e0a48940d32efcd/crates/mizar-kernel/src/checker.rs#L5777-L5798) can match a whole universal conjunct by α-equivalence, guards intact. It requires a matching symbol and slot and one unconditional body of a parameterless theorem. [theorem](https://github.com/aabaa/mizar-evo/blob/cc91e16f3d1763c7cc6a31c94e0a48940d32efcd/crates/mizar-kernel/src/checker.rs#L5902-L5964) also compares normalized universal premises before opening the goal. |

On both routes [Proof](../../crates/mizar-proof/src/status.rs#L91-L176) checks currentness before
collection, before admission and after policy and registration replay. Kernel checks a local
Claim before adding it. An unsuccessful optional Claim adds no local fact. Its
[producer](../../crates/mizar-test/tests/module_imports.rs#L1788-L1814) can still require prefix replay.
A mandatory staged assertion failure can stop the entire prefix with `kernel.assertion.unproved`.
Keep the [Core/CFG VC path](mizar-vc/en/generator.md#source-origins-and-supported-paths) distinct.
Its pending assertion dependencies and the whole-entry executable check confer no individual proof.

## Regression evidence and planned controls

Use the [Formal #125 source](https://github.com/aabaa/mizar-evo-formal/blob/e9c91ba79614befdf6c6377a54612ccd5848b903/tests/parsing/subsettrans/terms.miz)
on the edition 2026 integrated graph with 388 parsing items. Preserve the [#127 inventory](https://github.com/aabaa/mizar-evo-formal/blob/b5c689324a4c77cf86941ef455764ee7b3d2c538/tests/parsing/subsettrans/comparison/pilot-115.tsv).
The [cross-check](https://github.com/aabaa/mizar-evo-formal/issues/60#issuecomment-7857933628)
reported the following results, with no prerequisite stops in these 115 selections.
These are prior observations. S7 ran no verifier. Main remains unmeasured here.

| Processor | Selected | Collected | Prefix passed | Selected proved | Released | Selected refused | Unreached |
|---|---:|---:|---:|---:|---:|---:|---:|
| #183 `53d49bb5` | 115 | 21 | 21 | 11 | 11 | 10 | 94 |
| #194 `cc91e16f` | 115 | 22 | 22 | 11 | 11 | 11 | 93 |

For each run count **collection** only on a complete candidate, **prerequisite success** only
on verified prefix replay, and **selected proof success** only on Kernel success for that goal.
Record the [release policy](../../crates/mizar-proof/src/policy.rs#L43-L73) outcome separately,
including post-Kernel refusal. Report counts over all selections
and over those reaching each stage. Keep unknown attribution separate from unreached and refused.
The first `kernel.theorem.unproved` can belong to an imported theorem. Require direct stage
evidence or compare a passing identity control with identical ordered prefix items **and proof steps**
with the same original dependencies and policy. Without that isolation leave
the failing proof unassigned. Preserve exit status, both streams, candidate identity and first stop.

For example, at [34488](https://github.com/aabaa/mizar-evo-formal/blob/e9c91ba79614befdf6c6377a54612ccd5848b903/tests/parsing/subsettrans/terms.miz#L564-L565)
#183 stopped at the list. On #194 all five citations were collected, the 270-item prefix passed
its control and the selected goal remained unproved. Both processes exited 1.
Keep the 176 frozen cases, 417-item graph and [edited controls](https://github.com/aabaa/mizar-evo-formal/blob/38eacaa5c5b0d0e5cd90549d68f90f17acc6055d/docs/pilot-115-controls.tsv)
in separate series. Never overwrite the baseline with a reduced input or add overlapping counts.

S2, S3 and S4 are parallel investigations. Use the [site ledger](https://github.com/aabaa/mizar-evo-formal/blob/38eacaa5c5b0d0e5cd90549d68f90f17acc6055d/docs/pilot-115-stops.tsv)
for #183 locations and the [owner's separate #194 classification](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7859081218)
for the groups below. Numbers identify statement starts. Each site has one first stop.

| Work | Control pairs and what to compare |
|---|---|
| S2 · 26 type stops | Compare 12599 with 15728. Trace the earlier `pilot_nodes` inside 12599 separately from the selected `pilot_unambiguous` at 15728. Record actuals, header, result, receiver guard and field owner. Vary the earlier statement alone, then change a field owner or remove a guard. Distinguish excess inspection from real support before considering any narrowing. |
| S3 · 23 non-quantified list stops | Start with 19 named predicates (14138), then three equalities or inequalities (28721), then membership (31953). Compare single, duplicate, both orders, missing, visible but uncited, ineligible extra and broken producer. Check every source before using any subset. |
| S4 · 32 outer-formula stops | Start with nine single citations (24222), then 19 lists (11963), then four omissions (32346, parenthesized equivalence). The 19 stop before S3. Vary one conjunct, implication guard, disjunct, negation scope or free ID. Compare binder renaming with capture. Reuse [#192](https://github.com/aabaa/mizar-evo/pull/192) and [#196](https://github.com/aabaa/mizar-evo/pull/196) whole-goal controls at their own proof sites. |
| S5 and S6 | Keep 11838, 18210 and 32207 as reached refusals. For the remaining 12 unreached sites distinguish five role stops, two uncited quantifiers, two non-write predecessors, one left binding, mathematical import (12174) and staged signature (30101). Trace the two routes to `pilot_head` separately. |

**One write, two selections.** In [the row update](https://github.com/aabaa/mizar-evo-formal/blob/e9c91ba79614befdf6c6377a54612ccd5848b903/tests/parsing/subsettrans/terms.miz#L519-L526)
31476 establishes the nonzero instance of `pilot_open_row(g,a,t,p)` used by the transfer.
The [isolated rule](mizar-checker/en/source_sequent.md#local-definitions) at 31790 must prove
that instance and the same inequality after substituting the RHS for `row`. Skip intervening
assertions. At 31953 the subject and final argument of `pilot_chosen` both read the written
version. Its two citations currently stop collection. Change only the destination and require
the transfer to fail even if a trial collector can read the list.

Run [linked entry controls](../../crates/mizar-test/tests/module_imports.rs#L961-L1073) cold and reloaded.
Change only a dependency assertion, alias, snapshot or policy. Check the exact refusal stage.
Keep [#194 Joint](https://github.com/aabaa/mizar-evo/blob/cc91e16f3d1763c7cc6a31c94e0a48940d32efcd/crates/mizar-test/tests/module_imports.rs#L1144-L1182)
single, duplicate, ExtraLaw in both orders, missing guard and disjunctive producer distinct.
Use the [capture and write](../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_var_const_assert_001.miz)
and [contradiction](../../tests/miz/fail/algorithms/fail_proof_verification_algorithm_assert_unprovable_001.miz)
fixtures for VC context and failure phase only. Neither supplies an individual release verdict.

## Migration and cost

The [X1 migration stages 0–3][x1-migration] normatively govern evidence production, independent
checking and client migration. The S7 comparisons below prepare the assertion-specific mapping;
they are not a separate evidence migration plan. The current `prove_from` / `universal_instance` /
`infer` route searches and constructs substitutions inside Kernel. It remains a bounded native
comparison route outside X1's evidence-only target, not an independent evidence consumer.
Run comparisons on the same inputs and policy with separate records per revision. A difference
blocks substitution for that route; retain the comparison path and isolate the first discrepancy.
Never fall back to whichever proof succeeds. Any adoption or broader support needs separate review.

1. **Observe.** Freeze the input manifest and per-site evidence above. Check selection, diagnostic
   order, stage attribution and deterministic replay before comparing internal representations.
2. **Compare collection.** Start with supported quantified goals using existing D5, then single
   named goals. Compare resolved owners, scoped formula trees, guards and all ordered occurrences.
   Keep S2–S4 unsupported cases as refusal controls. Record experimental candidates separately.
3. **Compare state and VCs.** Add captures, transfer and membership one route at a time. Require
   identical versions up to a binding-preserving renaming, both conditional exits, prefix order,
   proof steps, slots and whole goals. Compare conservative inspection with traced dependencies
   without deleting any replay obligation. Mutate an earlier claim, a loop write and a shadowed name.
4. **Compare native checking; migrate under X1.** Feed collection/VC candidates through their
   unchanged native Kernel and Proof paths to compare diagnostics, provenance, reached stages
   and release, including negative and stale inputs. Keep #194-specific behavior separate.
   Agreement earns no independent evidence credit. X1 stages 1–3 separately require candidate
   production, independent evidence checking and reviewed client migration before cutover;
   absent or inadequate evidence refuses without native-search or weaker-policy fallback.
   Use [X1's existing controls][x1-controls], including Formal #138 C4 and #133, for the exact
   selected obligation and prerequisite closure. They include wrong goal/polarity/guard and
   solver success with inadequate evidence (B1's N6/N8 boundary), without redefining that matrix.
   C4 remains on hold pending measured evidence-path results and independent confirmation;
   keep #133's original and modified inputs distinct. Report mathematics, native acceptance
   and independent evidence separately as X1 requires. No local result grants execution credit.

**Performance plan.** No new timings or predicted proof gains. Repeated scans of the same body
and prefix are a cost hypothesis. Use the [definition scaling bench](../../crates/mizar-driver/benches/definition_scaling.rs#L206-L230)
with 1,000, 2,500, 5,000 and 10,000 declarations crossed with one and 100 selections.
Separately vary body length, loop nesting, shadowing, predecessor count, citation count and
formula depth and width, including a late mismatch. Pair old and trial runs on an idle host
with fixed toolchain, build profile, solver settings, budgets and input hashes. Alternate order
and retain failed runs. The [bench modes](../../crates/mizar-driver/benches/definition_scaling.rs#L170-L192)
reuse the in-memory graph for `unchanged` and reload after local or dependency edits.
Measure cold loads and reloads of unchanged input separately.

Measure elapsed and CPU time, peak RSS, stack limits, visited nodes, replayed items and timeouts.
Separate lookup and typing, formula and citation work, state analysis, VC generation, prefix and
selected Kernel time where observable. Mark unavailable splits unmeasured. The bench's full
Proof call recollects and rechecks, so never add its time to Checker and Kernel times.
Report sample counts, paired medians, tail latency and spread per workload and outcome.
Compare only after correctness parity. Investigate reproducible increases beyond repeated
baseline variation, worse scaling or new cutoffs before advancing. Report extrapolations separately.
