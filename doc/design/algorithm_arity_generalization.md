# Algorithm postcondition VCs for any number of arguments

**[AB2 #227](https://github.com/aabaa/mizar-evo/issues/227) design proposal.** Use the
complete ordered input interface to generate each verification condition (VC). Keep the
result and exit obligations independent of the input count. A change of arity alone
enables no new type, expression, control flow, evidence route or acceptance policy.

The [AC4 conditions](https://github.com/aabaa/mizar-evo/issues/227#issuecomment-7880169873)
and [Owner decision](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7880179993)
authorize design only. [AB1][inventory] owns the route inventory at `13a4d84d`.
This proposal addresses [AB3][consistency] (b). Its conclusion (a) stands. No correction
or repeat audit of [X1 Stage 0][s0] or [Stage 1 preparation][prep] is required before
Stage 1. All twelve families, their inputs and the authentication path stay unchanged.

## Current paths and proposed changes

Locations refer to the AB1 baseline. The middle column describes limits of particular
entry points. A refusal there alone establishes no defect or loss in an admitted proof.

| Boundary | Current behavior | Common work and retained limits |
|---|---|---|
| Local source | [Checker](../../crates/mizar-checker/src/type_checker.rs) `check_source_algorithm_types_with_mode` (1644–1856) and [Resolver](../../crates/mizar-resolve/src/names.rs) `resolve_algorithm_occurrences` (5725) expect one binder and one header name. AB1 M0, M2a/b and MD stop at Checker with `algorithms.unsupported_source_types`. | Resolve every selected binding and reference. Keep the local object profile separate from the narrow set identity and Boolean modes. Preserve refusal of requires and multiple ensures here until separately supported. |
| [Elaborator](../../crates/mizar-core/src/elaborator.rs) | `lower_source_algorithms` finds the first header term for a parameter (17570) and derives the result type from the first slot (17689). `lower_algorithm_inputs` (21364) already preserves supplied parameter order. | Lower each header occurrence with its own type site. Lower the declared result independently, including for an empty list. |
| [Source generator][vc] | `generate_source_algorithm_postconditions` (1615–1741) checks one item, Algorithm and parameter. Other Core arities give `algorithms.postcondition.unsupported_core`. Lines 1803–1850 check distinct binders and guards. Lines 1924–1926 only initialize `available`, `assertions` and `visible`. Assignments require an available mutable local (1974–1980). Snapshot captures must match visible binders in order after shadowing (1982–1996). Reads require available variables (2077–2087) before a new binding joins `available` and `visible` (2090–2093). Lines 2095–2155 check equality operands and a single remaining header term. | Check all slots, their exact header uses and the separate result. Preserve source maps, ownership, scope, shadowing and complete term/formula accounting. Keep the [bounded body and equality checks][profile], including final value return. |
| [CFG][cfg] and VC | `finish` already iterates parameters. VC (2161–2224, 2384–2398, 2632, 2934–2960) finds one Parameter, checks singleton initialization, seeds one value and guard, truncates the loop context to one entry and uses one flat premise. | Check the full entry state and project all immutable inputs at cutpoints. Retain the current loop shape and separate choice restrictions. |
| Calls and evidence | `check_source_unary_child_call` checks a two-block pair and one selected edge. `generate_source_unary_child_call_caller_e2_request` (3078) rechecks and lowers it, then builds a guarded, single-input returns implication quantified over the result. The [local projection][projection] requires one guard and variable zero. `generate_source_algorithm_direct_return_requests` (`generator.rs` 4324–4585) rechecks types and requires the same Algorithm, declared termination and a lowering equal to `core`. It then calls `generate_source_algorithm_postconditions(core, snapshot, generation_schema, vc_schema)` with the caller's schemas (4350). It requires one parameter, a sole return of that parameter and one postcondition VC. It retains the original formulas and VC and adds three E1 requests and one E4 request. `NativeE2BodyCorrectness::from_source` (`status.rs` 8442–8468) calls the producer and separately calls `generate_source_algorithm_postconditions` (8454), both with the same `core`, `snapshot` and return schemas (`mizar-vc-generation-step5c14-return-v1`, `mizar-vc-vcset-step5c14-return-v1`). The retained VC at `vc_id` and the generated-formula prefix must exactly match the ordinary VC and formulas. `accept_source_algorithm_direct_return` (`status.rs` 8534–8562) calls the producer with `mizar-vc-generation-vc53-direct-return-v1` and `mizar-vc-vcset-vc53-direct-return-v1`. It separately calls `generate_source_algorithm_postconditions` (8543) with the same `core` and `snapshot` under the step5c14 return schemas and selects the ordinary set's unique `AlgorithmPostcondition` VC as the body obligation. | Preserve these checks, unary descriptors, direct-return requests and their consumers. General calls need their own complete correspondence. Ground call selection, staged set transfers and `cases_run()` execution establish no general E2 proof. |

The following local paths enter the source generator at different points.

- **Ghost copies.** After checking and lowering, the [runner](../../crates/mizar-test/src/runner/proof_verification.rs)
  builds the CFG early for `algorithms.ghost` (983–1060). It stops before generation
  unless it finds a flow and owner, one parameter and three statements. The first two
  must copy the parameter through a ghost var then a ghost const, with matching checked
  declarations, CFG placements and initializers. Any checked snapshot or a count other
  than two ghost assignment effects also stops the run. The generator builds its own CFG
  after Core validation (2156).
- **Failure observation.** The runner's `source_algorithm_vc_output` bypasses the
  postcondition generator for `algorithms.computation` or `algorithms.claim` with a
  frontend AST (`proof_verification.rs` 962–981). On the Algorithm path it generates
  once per successful call (1054–1059). For admitted Algorithm cases,
  `metamorphic_proof_observation` (1103–1127) calls the helper once and invokes
  `failed_source_algorithm_assertion` for
  `algorithms.assertions` or `algorithms.contracts`. For a returned ID it maps
  a postcondition to `algorithms.ensures.unprovable` and an assertion to
  `algorithms.assert.unprovable`. `run_proof_verification_case` (1334–1382)
  calls the helper twice, compares CFGs, Core, VC sets and debug text, then checks the text
  against the saved snapshot. Only expected failures invoke the observer here and
  require an ID of the expected kind.
  The [observer](../../crates/mizar-vc/src/discharge.rs) (23–167) returns `Ok(None)`
  without replay for an empty set. Otherwise it regenerates and rejects a different
  set. Only two-statement bodies can yield an ID. A typed, non-ghost Pick with two
  Open VCs and three seeds can yield the postcondition equating the chosen set and
  parameter under their guards. Asserting `not a = a` then returning parameter `a`
  with no ensures can yield the sole Open assertion under its parameter guard.
  Both branches require matching formulas and premises and no proof hints.
- **Return replay.** In [Proof](../../crates/mizar-proof/src/status.rs),
  `source_algorithm_return_canonical_inputs` (8044–8093) lowers the supplied check,
  generates VCs and obtains guard payloads before calling
  [`source_algorithm_return_canonical_components`](../../crates/mizar-vc/src/vc_ir.rs)
  (689–741). `check_source_algorithm_e2_result` (8283–8345) rechecks the source and
  uses `source_algorithm_formula_payloads` to compare fresh lowering with supplied Core
  (Elaborator 15257–15269) before generation, dependency slicing and the return handoff.
  `check_source_algorithm_return_reflexivity` (8615–8677) checks, lowers, generates and
  calls that handoff before parsing evidence and consulting policy. Both canonical
  components and [`build_source_algorithm_return_kernel_handoff`](../../crates/mizar-vc/src/kernel_evidence_handoff.rs)
  (1832–1922) regenerate and require an equal VC set before looking up the target ID.
  Return canonicalization requires one parameter and exactly one statement, a
  value return (`vc_ir.rs` 717–731).
- **State transitivity.** Proof's `check_source_algorithm_state_transitivity` and
  `try_check_source_algorithm_state_transitivity` (8144–8275) each recheck, lower,
  generate and call `build_source_algorithm_state_kernel_handoff` (1540–1682). It
  regenerates and compares the set before target lookup. It requires a nonempty prefix
  of writes (non-ghost var/const initializations or assignments to mutable locals), a final
  variable return, one ensures and just one Open postcondition VC. An extra assertion
  VC rules out this handoff. After parsing, the first path uses the supplied middle
  variable. The search variant returns `Ok(None)` before Kernel checking if it selects
  no transitivity names (8257–8262).
- **State obligation identity.** `source_algorithm_state_obligation_identity`
  (`status.rs` 942–991) rechecks the typed source, rejects a changed Algorithm,
  lowers, generates VCs (972), collects parameter guards and checks their payloads.
  It calls `source_algorithm_state_canonical_components` (`vc_ir.rs` 874–898), which
  enters the state handoff (883–888). The handoff regenerates at
  `kernel_evidence_handoff.rs` 1551 and requires equal VC sets before ID lookup
  (1540–1561). Back in `vc_ir.rs`, lines 890–898 check the ID, sole parameter
  and guard formula map. Proof checks the dependency slice, syntax and unique
  public Algorithm symbol (`status.rs` 992–1011) and returns
  `Ok((identity, slice))` (1070–1079). Fresh generation and state replay make two
  generator calls without invoking either transitivity check.
  The state handoff requires exactly one VC (`kernel_evidence_handoff.rs` 1562).
  Separately, it requires one parameter and at least two statements (1567–1584).
  That minimum makes state identity incompatible with the one-statement return path.
- **State witness drafts.** `source_algorithm_state_transitivity_witness_draft`
  (`status.rs` 529, 573–592) and `try_source_algorithm_state_transitivity_witness_draft`
  (310, 353–372) each compare the freshly checked Algorithm with the supplied one,
  lower, generate and require a single VC (`let [vc] = vcs.vcs()`) before requesting
  its identity. Each then calls the state handoff directly for a second replay.
  A successful draft thus makes four generator calls (one initial, two for identity,
  one for direct replay), compared with two for a standalone transitivity check
  (generation and replay). The explicit draft uses the supplied middle variable
  (606–609). The search draft selects names or returns `Ok(None)` (386–394).
  Both return the projection, slice and draft on success (740, 525). The file
  candidate forwards the search result with the file and reference or propagates
  `Ok(None)` (184–221, 306). The status wrappers run the identity route before
  the search check (744, 766–778) or the explicit check (811, 834–845), for
  four generator calls on each successful path.

## AC4.1 Complete input sequence

Under [§§20.1.1–2][ch20], take ordinary slots in the declared Algorithm parameter order.
For each position retain the selected enclosing declaration and its binding group, header
occurrence, module, Algorithm, lexical scope, arena-relative binder ID, complete resolved
type and view, earlier dependencies, guard and source origins. Keep Template actuals,
captures and reconstruction dependencies separately. Count each selected formal even if
no body, type or clause reads it. Require the following correspondence at every handoff.

| Stage | Check against the original interface |
|---|---|
| Checker | Enumerate the header from source before examining uses. Resolve grouped and separate declarations in scope. Compare count, order and each scoped ID with the typed bindings. Seed visibility and availability with all parameters. Keep result and local IDs distinct and expose only legal reads. |
| Core IR | Match each position to one `CoreAlgorithm.params` binder, role, guard subject, declaration and header source. Verify the separate result binder, type, clauses and every resolved read. Reject missing, duplicated, reordered or extra rows even when guards have equal types. |
| CFG | Match every binder to one immutable non-ghost `LocalKind::Parameter` of that Algorithm. Check ordered correspondence separately from set equality of `definitely_initialized` at entry. The Result local is outside that set. Match entry requires to their clause sites. |
| VC | Give each input its immutable entry value and ordered guard entry with provenance. Reference each through its local premise in both flat and versioned contexts. Keep a slot-to-guard correspondence even when formulas coincide. Validate the full sequence before goal simplification. |
| Driver | Re-resolve the captured declaration on save and reload. Compare every slot, guard, occurrence, result and obligation to current authoritative source and fresh generation before reuse. A shortened list cannot validate itself by round trip. |

An explicit `[]` contributes no parameter values or premises. Missing data cannot stand
for `[]`. A value result, its guard and all applicable obligations remain. A bare return,
missing result type or reachable normal fallthrough is invalid. The legacy void-claim
route supplies no nullary model. An empty ensures group contributes no clause goals.
Only complete accounting of **all** sites could justify zero concrete VCs.

At a loop, check invariant entry before the first guard. Preserve all immutable slots,
frozen captures and unaffected justified facts by identity. Freshen possibly written
values and forget affected facts, including hidden dependent reads. Use the invariant
at the arbitrary boundary with its proof obligations, check preservation on back edges
and use the actual false guard on ordinary exit. Never carry an initial mutable equality
across that boundary by position (§§20.5, 20.13.3).

## AC4.2 Repeated actuals and binding errors

At a selected call match the callee's complete formal sequence to the caller's ordered
operand occurrences. Check equal lengths before pairing. Each edge identifies the caller,
call path, selected callee instance, operand path, resolved caller reads and reaching
versions, transferred value, formal position and scoped target ID. Reconstruct these
edges from the original application and compare them position by position.

`pick(u,u)` has two paths to two formal slots, even when both reads use one value.
`pick(u,v)` and `pick(v,u)` can each be valid source. Exchanging their mappings under
fixed source, reusing one occurrence twice or redirecting a read to a sibling binding
fails the comparison. Equal values cannot excuse a mismatch. Each normal call occurrence
gets its own fresh result, even for identical inputs (§20.13.1).

## AC4.3 Frozen dependent types

1. Resolve roles, roots, views and actuals statically. Apply [§§18.2.6–7][ch18] to
   declaration scope and finite, consistent recovery from normalized declared types
   before storage. Preserve erased dependencies. Never infer them from runtime values.
2. Evaluate runtime-needed explicit mathematical bracket actuals once in written order,
   then ordinary operands once left to right on the reached path. Record each result
   and its obligations. A non-normal evaluation supplies no successful continuation.
3. Transfer those values in dependency order. For slot i instantiate its declared type
   T with already frozen normalized predecessors, construct `bᵢ = S_T(vᵢ)` and establish
   definedness, full guard, storage correspondence and normalization under §20.1.2.
   A later type or the result type uses those same bindings. Reject a raw substitute
   without justification, a later mutable version or a same-spelled foreign binding.
4. Instantiate each original expression by capture-avoiding simultaneous substitution
   on scoped IDs. Freshen bound variables as needed, preserve free identities and never
   substitute inside inserted values. Use the complete map for requires and the result
   type. Extend it with the one normalized result for ensures. A missing dependency,
   unsupported conversion or failed obligation cannot trigger reselection.

## AC4.4 Source correspondence through the VC

Start from the locked source snapshot, module graph and resolved declaration. For a
declaration VC the inputs are symbolic and there is **no caller**. At a call also retain
the application and edges above, including an explicit `[] ↦ []` for a nullary call.
Keep the caller's own inputs distinct from the callee's arguments.

| Site | Obligations and context under §§20.4.1–3 and 20.13.1–3 |
|---|---|
| Entry and call | At declaration entry assume the complete normalized domain D and conjunction P of requires. At each reached call establish all argument, representation and domain guards, then every instantiated precondition from the caller's prior justified context. Only on normal continuation may admitted callee E2 supply its result guard and clauses for that fresh result. |
| Return | Match source statement and expression path to Core reads, CFG block, exit, path guards and reaching versions. Evaluate the candidate once and normalize to the instantiated declared result type. Establish the complete result guard R on that value independently of the clause count. Retain conversion and typing dependencies even for an identity. |
| Clause | Match each reachable return × ensures occurrence from `attach_return_ensures` to the original clause, mode, seed and VC accounting. For a plain clause Q generate the Open goal `Γ ⊢ Q(b,r)` with the same normalized r, D, P and justified path facts. Keep guard obligations explicit or linked to their checked discharge. No goal supplies its own premise. |

Check the inventory in both directions, including identical clauses at different sites.
Bind each original VC to its owner, flow, exit, clause ordinal, seed, signed formula,
ordered premises and dependency edges before and after substitution. Preserve assertions,
loop and termination accounting separately. Failure contributes no normal result. Retain
§20.1.1 clause modes and mandatory processing before publication. Refuse the affected
profile if any required site, mode or correspondence cannot be represented or checked.

## AC4.5 Generation and authentication

| Guarantee | Independent input and responsible check | Refusal |
|---|---|---|
| (a) Source to obligation | Checker/VC compares an enumeration from the original resolved source and binding environment with typed, Core, CFG and generated records. Reconstruct expected reads, transitions, reachable exits, clauses and substitutions independently of the reduced VC and producer. Compare the full sequent and site inventory before handoff. | Any loss, ambiguity or mismatch blocks the affected input as unsupported. Retain the first failure and report dependent stages as unreached. |
| (b) Evidence for that obligation | Under [S0][s0] the future Kernel entry compares an untrusted candidate with the separately retained authoritative sequent and original formulas. Check identity, scope, ordered actuals, polarity, guards, availability, substitutions, rule applications and side conditions through the exact goal. Proof checks freshness and effective policy over the dependency closure before admission. | Missing, stale, foreign or incomplete evidence earns no credit. SAT-dependent independent claims require a checked witness for the exact derived CNF, atom map and polarity. No fallback to a weaker route. |

If upstream and candidate both omit unused y, `u = u` alone cannot reveal the loss.
Only (a) can compare against the original two positions. Without that independent
information the case stays unsupported, even with a valid reflexivity proof. This check
remains within the existing source translation trust boundary (§20.9.7). An Open VC or
Stage 1 candidate carries no certification. E2 covers normal returns. All-execution
normal return (E4) and a particular execution result (E5) require separate evidence.

## Design controls

These are prospective comparisons outside the fixed Stage 1 trials. Assume admitted
same-value storage for the displayed equalities. Each positive declaration has one
return and one plain clause, no requires, its listed domain premises and a separate
result guard to establish. The displayed equality is one Open postcondition goal.
Call instances illustrate substitution into that goal, without claiming execution.

| Declaration or call | Required context and expected outcome |
|---|---|
| `constant()`, return closed object c, result = c | No parameter premise. Resolve c and its availability, establish its object result guard and generate `c = c`. A closed expression needs its own supported lowering. |
| [Formal #143](https://github.com/aabaa/mizar-evo-formal/pull/143) [identity][obj] and local [idalgo][id] | One object guard for a. Return a under result = a gives `a = a`. No invented caller or support. Keep idalgo's termination accounting separate. |
| `pick(x,y)`, return x, result = x | Both object guards, including unused y. Generate `x = x`. With actuals u,v the instance is `u = u`. |
| Same header, return y, result = y | Both guards, including unused x. Generate `y = y`, instantiated as `v = v`. |
| Keep the first projection's `ensures result = x`, change only to `return y` | Both guards. Generate `y = x`, instantiated as `v = u`. Unequal values refute the general claim. Generation succeeds, proof by reflexivity fails. At `pick(u,u)` both returns give `u = u` but keep different read edges. This instance proves no universal contract. |
| `select(M,e)`, return e, result = e | Assume admitted nonempty set M and e of type `Element of M`, also the result type. Retain both normalized guards and prove the dependent result guard separately from `e = e`. For A,b establish nonempty A′, then both element guards at frozen A′ and `b′ = b′`. |

For each mutation keep the indicated original inputs and obligations fixed.

| Mutation | Expected first refusal |
|---|---|
| Supply one or three operands to the two-slot target | Checker rejects arity before instantiation. No truncated domain or child facts. |
| Swap u,v in the transfer, reuse the first path for both u reads, or redirect return y to x | (a) rejects the first conflicting occurrence even if both guards and the final equality survive. |
| Substitute a sibling's ID, alias a result to a parameter or capture a caller variable | Reject at binding or substitution comparison in (a). A consistent renaming of bound variables with checked correspondence remains valid. |
| Delete unused y or just its guard, even in both generated sequent and candidate | (a) rejects against the header and two expected guard premises. A shortened stored copy fails Driver replay. |
| Omit the element or result guard, use updated A or another scope's A | (a) rejects incomplete dependency or guard correspondence. An intact but unproved guard remains an obligation and blocks admission. |
| Keep only one of two reachable returns or merge two identical clauses | (a) rejects missing exit/clause pairs. Two exits and two plain clauses require four site obligations. |
| Offer evidence from another call with identical operands and goal, or swap actuals only in the candidate | (b) rejects the foreign occurrence or mapping against the unchanged original VC. The correct obligation gets no proof credit. |

## Migration and regression conditions

1. **Preserve the baseline.** Keep the single-object path, [idalgo][id] snapshot,
   [loopalgo][loop] postcondition and invariant entry/preservation, unary child controls
   and existing refusal diagnostics. Compare complete premises, identities, statuses
   and deferred termination. Keep Formal identity separate from helper and policy results.
2. **Bind declarations.** Implement ordered Checker and Core correspondence, then CFG
   entry and exit comparisons. Exercise empty, single, grouped, separate and unused
   slots before enabling flat object projections. Add a separately reviewed closed
   value for the nullary control if needed. Refuse unsupported bodies as a whole.
3. **Version generation and replay together.** Today [Driver VC storage][driver]
   compares regenerated VCs on save. Its v1 envelope contains generation and VC schemas
   plus [Core storage][storage] of module and syntax. `native_algorithm_vc_from_storage_bytes`
   rebuilds Core and regenerates VCs for the supplied snapshot. Keep v1 on its original
   profile. Give generalized records distinct storage, generation and VC versions and
   cache namespaces. Key by complete source and site correspondence, graph, context,
   dependency revisions, foundation, policy and encoding/checker versions. Rebind IDs
   on cold load. Require deterministic agreement with fresh generation. Reject unknown
   schemas, stale edits and cross-profile reuse. Never promote a cache hit to proof.
4. **Extend one feature at a time.** Check versioned writes and loop cutpoints with
   unused inputs, then multiple exits and clauses. Add call-site guards and requires
   before consuming admitted callee facts. Test unequal and repeated operands and
   blocked preconditions. Enable dependent types only with certified conversions
   and the frozen-guard controls above. Keep recursion and other profiles separate.
5. **Review evidence separately.** Before broader admission, review projection,
   producer, independent checker and Proof together against unchanged authority and
   the mutations above. Implementation and activation require separate Owner decisions.
   No language, Formal pin, TCB, axiom, inference rule or acceptance criterion changes here.

[inventory]: https://github.com/aabaa/mizar-evo/blob/cd0a542079cf395d374cdcfed9d169e6b43a0a9d/doc/design/algorithm_verification_inventory.md
[consistency]: https://github.com/aabaa/mizar-evo/blob/08ac7de998e51a51e76935d4e1e5a0a1cb4217d4/doc/design/x1_argument_consistency.md
[s0]: architecture/en/08.reasoning_boundary.md#staged-evidence-handoff-x1-design-proposal
[prep]: https://github.com/aabaa/mizar-evo/blob/27a9b122b6bd29f72b161a57f138cc6f5b2400c3/doc/design/x1_stage1_preparation.md
[ch20]: ../spec/en/20.algorithm_and_verification.md
[ch18]: ../spec/en/18.templates.md#1826-scoping-rules
[vc]: ../../crates/mizar-vc/src/generator.rs
[profile]: mizar-vc/en/generator.md#bounded-source-return-postconditions
[projection]: mizar-vc/en/kernel_evidence_handoff.md#source-algorithm-return-local-handoff
[cfg]: ../../crates/mizar-core/src/control_flow.rs
[obj]: https://github.com/aabaa/mizar-evo-formal/blob/48f42e580c183e28efd612c3834dff3e10dba21a/tests/capabilities/identity.miz#L2-L9
[id]: ../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz
[loop]: ../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_while_invariant_001.miz
[driver]: ../../crates/mizar-driver/src/frontend_adapter/vc.rs
[storage]: ../../crates/mizar-driver/src/frontend_adapter/core.rs
