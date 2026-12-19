# X1 Stage 1 preparation: evidence candidates and parallel observation

Canonical language: English. Status: preparation proposal, not implementation authorization.
The [Owner-adopted Stage 0 contract](https://github.com/aabaa/mizar-evo/blob/7ea9808230f16b2f3a211e832a8a77f2473d7b30/doc/design/architecture/en/08.reasoning_boundary.md#staged-evidence-handoff-x1-design-proposal)
and [adoption decision](https://github.com/aabaa/mizar-evo/pull/213#issuecomment-7870263012)
govern this refinement. That separate Draft PR is not assumed merged into this base.
Language authority remains [§21.7](../spec/en/21.source_code_annotation_and_atp.md#2171-minimum-kernel-architecture-and-de-bruijn-criterion).
This document owns Stage 1 observation requirements; Stage 0 owns the common handoff and migration matrix.

## Candidate boundary and ownership

An evidence candidate is an untrusted, immutable proposal for one authoritative obligation,
with its production outcome and enough explicit provenance to attempt future authentication.
It is neither an accepted proof nor a new proof status. A solver-success flag, discharge flag,
printed formula, hash or backend log alone is not a candidate package.
Generation, serialization, structural completeness, agreement and archival never end candidacy.
Only a separately implemented Stage 2 Kernel authentication can produce checked evidence;
subsequent Proof policy/closure/freshness checks are still required for admission under Stage 3.
Rejected, stale, incomplete and unsupported proposals never acquire that authority.
Stage 1 ends at sealed candidate output and observation records; it invokes no candidate-authentication entry.

Consume a read-only snapshot of all fields and owner-supplied authorities in the
[Stage 0 input contract](https://github.com/aabaa/mizar-evo/blob/7ea9808230f16b2f3a211e832a8a77f2473d7b30/doc/design/architecture/en/08.reasoning_boundary.md#obligation-authority-and-candidate-producer).
The observer retains that snapshot separately from each producer's proposed binding.
A missing upstream field blocks input; never invent it or weaken the assembly budget/policy.

| Owner | Stage 1 responsibility and output |
|---|---|
| Checker/VC | Export an immutable observation snapshot and stable obligation/source join. Reuse the [handoff owner](mizar-vc/en/kernel_evidence_handoff.md#boundary-rules); do not add search, backend logs or SAT clauses to canonical VC data. |
| Deterministic producer outside acceptance Kernel | Record prescribed primitive, definition and registration applications, ordered operands, simultaneous scoped substitutions, side conditions and explicit support edges. Unsupported rules/shapes stay unsupported. |
| ATP translator and extraction adapter | Use the [translator boundary](mizar-atp/en/translator.md#boundary-rules) and [backend runner](mizar-atp/en/backend.md#purpose). Convert supported search output into references to original formulas, explicit actuals/mappings, equality schema actuals, occurrence/expansion sites and provenance. Do not trust backend-reported used axioms. |
| Observation runner | Pair immutable inputs/results, measure bounded execution, record differences and retain artifacts. It has no admission, cache-promotion or export authority. |
| Kernel / Proof | Continue the existing path unchanged. No new Kernel evidence entry, independent witness consumer or policy decision is delivered here. |

## Generation procedure

1. Inventory selected obligations in source order before launching work. Seal the authoritative
   input and observation configuration, and assign each obligation and attempt a stable key.
   Preserve mandatory prefix obligations, actual support and inspected-only material separately.
   Predeclare deterministic and ATP targets and attempts separately against that same snapshot
   before the first generation. Required dual-method positives observe ATP regardless of
   deterministic success or failure; the return control below uses only its applicable route.
2. Run deterministic production on that snapshot. Record each application from its original
   formula, scoped actuals, guards and support, including nested blocks and implicit uses.
   It must not derive substitutions by copying the existing Kernel's search verdict.
3. Run the predeclared ATP attempts. This observation request never forces native VC state
   to NeedsAtp. Within the proposed sequential producer route, failure to close a supported
   obligation emits NeedsAtp without
   proof credit before ATP. Unsupported encodings stay unsupported without silent repair.
   Neither route authenticates evidence or retries an authentication failure.
4. Capture backend identity/options, exact encoded problem, symbol map and raw termination.
   A supported successful extraction emits a candidate with explicit formula/substitution and
   transformation provenance; success without extractable data emits extraction-incomplete.
   SAT, unknown, timeout, cancellation and malformed output retain their distinct outcomes.
5. Seal the candidate bytes, provenance and dependency join separately from raw logs. State
   whether support is exact, a conservative superset, or unknown; unknown cannot be labelled complete.
   Preserve every potentially used dependency. Record missing side conditions and mappings;
   never infer them merely because the final formula or clauses match.

Deterministic and ATP candidates share the Stage 0 binding requirements. For any SAT-dependent
route record whether an exact-CNF witness and atom-map/polarity provenance are present, absent
or unsupported, retaining available material as untrusted attachments. Stage 1 neither constructs
authoritative Kernel CNF nor validates an independent witness. Missing witness capability remains
an explicit Stage 2 blocker; it cannot be hidden by BatSat re-search or a proof-log format name.
No new general trace language, public wire format or witness converter is frozen by this preparation.

## Parallel observation

Parallel means a separate opt-in experiment runs candidate production alongside the existing
acceptance path on the same frozen input. Separate processes and output directories prevent
candidate writes to native proof state, caches, artifacts, diagnostics or verdicts. Pin executables
and read-only inputs; measure interference and record contention. Process separation is an
operational boundary here, not evidence of whole-system or future checker isolation.
Without explicit experiment opt-in, candidate generation and observation perform no work.
Do not expose a new production default, environment-triggered activation or user-facing proof status.

Join by source snapshot/module, original declaration and scoped obligation identity, full signed
goal, context/dependency identity and effective configuration, never location, text or arena number alone.
Compare snapshots structurally and preserve raw identities; cold loads require re-resolved scoped
correspondence. Permitted alpha-renaming does not erase free identities, polarity, operand order or guards.
Missing or ambiguous joins are observations, not guessed matches.

Record native reached phase, verdict/first failure and available support observations separately
from producer outcome, claimed final goal, completeness, mappings/dependencies and resource use.
If native internals do not expose a field, mark it unobserved; do not add Kernel instrumentation
or call its solver-trusted evidence entry as a substitute within this unit's future Stage 1 scope.
Native/candidate success means only native acceptance plus a generated proposal, never two proof verdicts.
Different valid support sets are descriptive differences; equality of support is not required.

Each disagreement record contains run/obligation/attempt keys, both immutable artifact references,
expected comparison, observed values, reached phases, first failure and blocked consumers, classification
(input-join, production/completeness, native-result combination, support, or resource/scheduling),
and disposition with owner. Retain native-accept/candidate-absent and native-refuse/candidate-present
as first-class outcomes. Never select a winner, retry with fewer citations/weaker policy, suppress a
failure or feed a candidate back into acceptance. Candidate failures affect experiment completeness
only; native results still follow the existing path. Missing comparator data stays unobserved.

Observation can establish production feasibility, provenance joins, reproducibility and measured cost
on named inputs. It cannot establish mathematical truth, correct source-to-VC translation, soundness,
independent UNSAT checking, accepted evidence, transitive policy compliance or client migration.
Use the [Stage 0 reporting distinctions and retained audit limits](https://github.com/aabaa/mizar-evo/blob/7ea9808230f16b2f3a211e832a8a77f2473d7b30/doc/design/architecture/en/08.reasoning_boundary.md#concrete-acceptance-questions).
The independent evidence/checker/decision column is not exercised in Stage 1.

## Entry, bounds and exit

### Observation plan fixation

This revision fixes the observation plan before any Stage 1 observation: the twelve-family
selection and route applicability below, comparison targets and rules in Parallel observation,
resource ceilings below, schedule and recording format here. No observation is run by this preparation.
The comparison targets are the unchanged native path versus candidate production on the same input,
and stable keyed records across the scheduled controls; Z4's O/M records remain historical baselines.
Use seed 0 for two warm runs, one cold-load run and one reversed-candidate-arrival run on the
same inventory, excluding timing and process IDs from semantic equality. Each declared method
gets one attempt per obligation per scheduled run; outcomes never select further attempts.
Before first generation, seal a manifest binding this plan revision, implementation/base/tree,
exact local/imported input bytes and dependency graphs, expanded obligations/mutations, applicable
method per target, executables/options and effective limits. Missing prerequisites block that target;
manifest binding cannot replace cases, change methods or tune parameters after seeing results.
Any change after fixation requires a recorded amendment retaining the prior plan, old/new values,
reason, author, UTC time and already available evidence, sealed before affected work under a new
plan identity. Retain prior outcomes; an amendment grants neither execution authority nor a retest.

Record a UTF-8 JSON manifest and JSON Lines records, one per run/obligation/attempt and one per
comparison/disagreement, with immutable artifact references. Use the fields in Parallel observation
and Audit package below, plus plan identity, method/route, baseline-versus-new origin, seed/order,
start/end UTC, exit status and completeness. Unobserved, unsupported and unreached fields carry
an explicit status/reason, never a success default. This is the internal observation record format,
not a candidate wire format or evidence authenticator.

Entry to a later implementation dispatch requires separate Owner authorization, the adopted Stage 0
revision and this reviewed preparation, a fixed implementation base and selected producer subset,
named owner paths, pinned local/imported input graphs and the existing native baseline records.
Resolve missing snapshot fields within upstream ownership; if that needs changes beyond candidate
production/observation, stop and report the prerequisite rather than expanding the unit.
First establish one complete candidate and its source/scope/dependency joins on the shared fixture
before writing dependent mutations or delegating further test work.

For the first observation slice use these experiment ceilings, separate from unchanged native limits:
at most two candidate workers, one backend child per worker, 30 seconds wall time per obligation,
300 seconds for the experiment, 512 MiB memory per worker including its child, 16 MiB candidate
output and 32 MiB captured logs per obligation, 256 MiB retained output and 256 obligations per run.
Predeclare the complete obligation inventory and candidate byte/node bounds before allocation;
cap trace/formula nodes at 100,000 per obligation. Effective limits are the smaller of these and
existing applicable limits; the source axiom budget is unchanged. The supervisor enforces aggregate
process memory/output and kills/reaps children on timeout/cancellation. Lack of enforceable limits
blocks the experiment. Exhaustion yields resource-limited/incomplete with all remaining obligations
explicitly unreached; truncation never yields a complete candidate. No automatic budget escalation.

The Stage 0 twelve input families remain the case cap. For Stage 1 their oracle is production,
structural comparison and recording, not the later authentication decisions. Exercise named mutations
individually on local/imported clients where applicable; pin the concrete expanded inventory before work.

| Stage 0 families | Required Stage 1 observation |
|---|---|
| 1, 10: correct and #138 support | Produce deterministic and ATP candidates for the exact #138 theorem/helper on local and imported clients. Account for Slots/Here/Graph/Exclude and nested scopes. F-to-H, omitted Exclude and wrong-key variants retain their differences; no proof claim follows. Include the bounded object-return control below in family 1. |
| 2–5: absence, target, binders, availability | Remove components or mutate each binding/polarity/guard/root/citation as specified by Stage 0, keeping source fixed for package mutations. Report missing or differing joins. Alpha-renamed reloads require explicit correspondence. Structural matches never certify validity. |
| 6–7: dependencies and stale inputs | Record missing/cyclic/implicit support and source/dependency/state/policy changes against retained candidates; do not promote stale packages. A semantically bad but structurally coherent dependency is explicitly unauthenticated. |
| 8–9: ATP and deterministic insufficiency | Record unsupported extraction/rule/side condition, missing or foreign witness/map and backend SAT/unknown/success independently. Include the object control's independent-evidence shortage below in family 9. Semantically undetectable defects remain for Stage 2, not falsely marked rejected by Stage 1. |
| 11: #133 intake/support | Preserve the submitted pinned-grammar stop and selected check as unreached. Only Formal-owned corrected inputs with diagnostics/recovery zero across the graph enter positive production. Otherwise record blocked; a scratch citation replacement cannot supply this evidence. |
| 12: completion | Observe cancellation, each resource ceiling, middle-obligation failure and unreached suffix. Compare fixed-seed repeated/cold-load runs and reversed candidate arrival order for stable keyed output/first failure, excluding timing and process IDs. |

### Bounded object-return control

Under the [Owner review](https://github.com/aabaa/mizar-evo/pull/219#issuecomment-7870813003),
reuse [Z4's object identity and retained records](https://github.com/aabaa/mizar-evo-formal/blob/48f42e580c183e28efd612c3834dff3e10dba21a/docs/z4-algtype-compare.md#bounded-object-proof-and-policy)
at Formal report revision `48f42e580c183e28efd612c3834dff3e10dba21a`.
O is the Formal processor pin `22d63fd0673b9b00e589ef4c363f67ca350277ec`;
M is measured processor main `d2d73c48823bb6488324bc766ad1077112ff2cd3`, not subsequent main.
Use the same import-free `identity` input bytes from the linked archive; do not remeasure O/M.

| Separate recorded route | O | M |
|---|---|---|
| Ordinary postcondition generation | Open AlgorithmPostcondition VC | Open AlgorithmPostcondition VC |
| Return-reflexivity helper, VC 0, Kernel | Accepted | Accepted |
| Same helper/VC 0, release policy | DischargedBuiltin | RejectedByPolicy / IndependentEvidenceRequired |
| Same helper, VC 999 | algorithm.return.handoff.invalid_projection | algorithm.return.handoff.invalid_projection |

For later authorized candidate production, bind the original goal, premises, source/scope/dependencies
and candidate explicitly on the applicable return-reflexivity route. Record complete, incomplete or
unsupported production honestly. Parallel observation must keep the ordinary Open VC, separate VC 0
Kernel result, release result/reason and VC 999 refusal distinct; process exit 0 is not acceptance.
Never compose those routes into one accepted run, feed candidates back, or force the theorem ATP
route onto this return control. No ATP or Algorithm runtime was invoked in Z4; unavailable fields
stay unobserved. The historical O/M outcomes do not predict a later implementation's native result.
This control demonstrates the need to separate candidate generation, native Kernel acceptance and
independent-evidence policy. It supplies no Stage 2 authentication, mathematical/source proof or
execution credit, and substitutes for neither Formal #138 C4, #133 nor processor #202 selection
assertions. C4 remains HOLD; independent R, P ⇒ R and M1c/G3 gain no credit.

Stage 1 exit requires the supported positive local/imported deterministic and ATP candidates above,
complete joins and bounded outcomes for the declared inventory, unchanged native acceptance behavior,
stable semantic observation records across scheduled order/reload controls, and independent review
of the exact implementation tree and retained evidence. Unsupported cases are enumerated with owner
and next-stage blocker; they cannot replace a required positive. #133 may remain explicitly blocked
pending Formal repair. Stage 2 mutation authentication remains unmeasured. Exit authorizes no activation.

## Audit package and non-goals

Retain outside `doc/` an immutable manifest with repository/base/tree identities, input and dependency
revisions/bytes, original-versus-scratch labels, policy/foundation/encoding versions, executables and
solver pins/probes, exact commands/options/seeds/environment, worker/resource settings and artifact
hashes. Hashes bind records, not proofs. Keep the full selected inventory, per-obligation candidates,
source/scope/dependency joins, raw native/backend outcomes and logs, comparisons, disagreements,
resource measurements, reached/unreached ledger, review dispositions and unresolved limitations.
Report startup, exit status and artifact completeness even for stopped experiments; never reconstruct
missing measurements as successes. Separate baseline evidence from new observations and record its limits.

Apply the Owner's NO-RETEST instruction: preserve existing evidence on a non-essential stop or record
defect, record the exception and affected audit claim, and fix the cause separately without rerunning
the full set. Missing evidence stays missing. Planned determinism controls are declared experiments,
not retries to erase failures; a defect creates no automatic full-suite rerun obligation.

This preparation changes no implementation or existing behavior. Later Stage 1 work changes no Kernel
proof acceptance, inference rule, axiom, semantics, TCB, effective policy or acceptance criterion.
Independent authentication/witness checking, proof admission, cache/publication promotion, replacing
native search, fixing Formal sources, generalizing to computation or all VC shapes, and default
enablement are non-goals. Implementation and enablement remain separate Owner decisions; no merge
is requested by completion of preparation or observation.
