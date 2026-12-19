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
Before first generation, seal a manifest binding this plan revision and the deterministic expansion
below to implementation/base/tree, exact input bytes, graphs, obligations, methods, executables/options
and effective limits. The manifest records that expansion; its author chooses none of these values.
An UNDETERMINED prerequisite blocks the affected trial, never permits a manifest-time selection.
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
revision and this reviewed preparation, a fixed implementation base and the producer targets below,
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

### Deterministic trial expansion

The [AA3/AA4 Owner direction](https://github.com/aabaa/mizar-evo/pull/219#issuecomment-7872038317)
refines the same twelve families. The following rules define trials prospectively, not executable
fixtures or an injection API. No implementation or observation is authorized by their definition.

**Inputs and graphs.** Q is Formal revision `668d829d2d1410c766ba602c7ecb75b8d75863b6`;
use its [sequence source](https://github.com/aabaa/mizar-evo-formal/blob/668d829d2d1410c766ba602c7ecb75b8d75863b6/tests/parsing/subsettrans/comparison/sequence_no_conflict.miz)
and [staging recipe](https://github.com/aabaa/mizar-evo-formal/blob/668d829d2d1410c766ba602c7ecb75b8d75863b6/tests/parsing/subsettrans/comparison/sequence-no-conflict.sh).
Copy only that recipe's input construction, not its processor assertion, commands or measurements.
H, T and R denote PilotFunctionNoConflict, PilotSequenceNoConflict and PilotSequenceGetValue.
L concatenates, in recipe order, fol/syntax, foundation/integers, foundation/collections,
foundation/data, source/syntax, source/parsing, leaves, rows, tables and sequence_no_conflict,
removing lines starting `import ` exactly as the recipe does. I preserves those files and their
imports under the recipe's linked module root `tests.parsing.subsettrans.sequence_no_conflict`.
All files come from Q; imports resolve only within that staged graph. Missing imports block,
never fetch a newer library. L retains declaration/proof order; I retains import edges and the
same declaration/prerequisite closure. Preserve every prefix check; candidate targets do not
prune the native input. Obj is the import-free object input and empty import graph defined below.
U is Formal #133 at `745e582f14fac29391d66d1e66a2cff3e7fdb701`,
[token_projection.miz](https://github.com/aabaa/mizar-evo-formal/blob/745e582f14fac29391d66d1e66a2cff3e7fdb701/tests/parsing/subsettrans/token_projection.miz);
its pinned-grammar stop is retained. Corrected U bytes and clean local/imported graphs are UNDETERMINED.

For Q, X → Y means X uses Y. Retain H → Impossible; Impossible → Rows, Compare;
Compare → Single; Rows → Clash; T → Graph, Exclude; Graph → Input, Here, FolSequenceDef;
Here → Slots; Slots → PilotSlotTotal, PilotHasDef, PilotFunctionAtDef; Exclude → H;
R → Stored; Stored → Row, Safe, Read; Safe → T; Read → Lookup;
Lookup → PcGetValue, PilotNoConflictDef. Include all cited definitions and their transitive
use edges, especially FolGraphDef and FolValueDef; this named skeleton does not replace the
full source-derived closure. Keep nested witnesses local.

**Expansion and execution.** Each semicolon-separated mutation in a table cell is one trial,
never a combination. Expand Q trials over L then I and over the listed methods: D deterministic,
A ATP; DA means both independent attempts regardless of D's outcome. Default target is T,
source/graph are unchanged, methods DA and injection is into an isolated copy of the generated
candidate immediately before the observer joins it to the separately retained authoritative snapshot.
Named exceptions override only the stated dimension. Native always consumes the row's source graph,
never the injected copy. A mutation of support edges changes only the candidate graph unless marked
source/authority. Keep one unmodified parent candidate per target/method for all mutations; do not
chain mutations or regenerate after a failure. Select occurrences by original file order, declaration,
proof-child order and operand path, not loaded IDs or producer arrival. If a named component cannot
be located uniquely, record UNDETERMINED and block that trial; never choose a substitute.

Order keys are numeric family, written mutation order, L/I/Obj, target source order, D/A.
For the four seed-0 runs W1, W2, C, V, use exactly two candidate worker processes concurrently,
one backend child maximum each, alongside one unchanged native process per distinct source graph
(native jobs serialized). Launch the pair once for W1, retaining each assigned target's loaded
snapshot through W2; stop/reap that pair before launching a fresh pair for C, and again for V.
Assign successive attempts alternately to workers 0 and 1, in pairs; finish both before the next
pair. C/V reload all arenas/caches and use the same work assignment. Spool immutable completions
and release to the comparator in ascending key order for W1/W2/C, descending order for V.
Thus V reverses candidate arrival, not source/prerequisite order. Normalize comparisons by key;
retain raw arrival order. No successful prior result suppresses another declared attempt.
All earlier ceilings apply; 300 seconds bounds the entire four-run experiment, not each attempt.
Each scheduled run uses the same expanded inventory, at most 256 candidate target obligations;
prefix checks are retained native/prerequisite records, not additional selected candidate targets.
If expansion or prerequisite assembly exceeds any bound, block the experiment without sampling,
partitioning, dropping cases or raising limits. Enforce output bounds also while spooling.

**Oracles.** P requires complete new candidate production and exact source/scope/goal/premise/
dependency joins for each declared method; absent, incomplete or unsupported is FAIL. J requires
the designated absence/difference to be recorded against the unchanged authoritative snapshot,
with no positive-completeness claim for a defective package. A structurally coherent semantic defect
may be recorded as unauthenticated rather than detected; it is never a Stage 2 rejection claim.
B requires blocked/unreached plus the named prerequisite, not a substitute success. E requires the
specified resource/cancellation failure and a keyed unreached suffix, never a complete result.
A trial fails if its specified observation is absent/misclassified, native state is changed by an
injection, or any candidate receives acceptance credit. UNDETERMINED is unresolved, not PASS;
negative J/B/E observations cannot replace a mandatory P. All runs compare semantic records and
first failure by source/prerequisite order, excluding timing and process IDs. Measured cost stays raw.

| Family | Fixed input, independent mutations and injection exceptions | Methods and expected Stage 1 result |
|---|---|---|
| 1 · correct | Q:H,T,R, no injection, L/I; Obj positive as defined below. U corrected remains blocked under row 11. | Q:DA, P for every target; Obj:D, mandatory P. |
| 2 · absent | Delete entire candidate; delete Graph application; delete Here's Slots actual mapping; delete A witness attachment. | DA except witness A only; J records each absence/incompleteness. |
| 3 · foreign goal | In proposed binding only: replace premise context by empty context; replace free t by n in goal; negate goal sign; remove t∈n guard; replace first view origin by `x1.foreign.view`; replace membership primitive root by `x1.foreign.in`; replace Graph witness N by n; replace R's Read key t by n (target R). | DA; J records exact differing field/occurrence. Missing view site is UNDETERMINED, not omitted. |
| 4 · binders | Rename all bound variables by source-order ordinal `x1_b` plus ordinal and preserve explicit correspondence; capture Rows' inner y with outer x (target H); expose Rows' x at H's final conclusion (H); exchange Exclude actuals N,t; replace free N by same-spelled foreign-module binding; reuse W1 arena IDs after C/V reload. Last case injects after reload; W1/W2 retain it as the unmutated pairing control. | DA; alpha and warm pairing require P; capture/escape/swap/foreign/cold-ID require J. Free identities never renamed. |
| 5 · availability | Replace Exclude's H citation with T (self); R (forward); H.Rows (foreign proof scope); a private inaccessible original (identity UNDETERMINED). Separately replace original identity by R while retaining H's spelling; append invalid `x1.missing` as unused citation; change display to `x1_alias` while retaining H's permitted original and full alias correspondence. | DA; J for six invalid citations, including the unused one; alias requires P. No invalid citation is pruned. |
| 6 · dependencies | Remove Graph→Here support; add Here→Graph cycle; add `x1.fabricated` as premise; use unproved later R as an available fact; omit implicit Graph→FolSequenceDef; lower imported H's guarantee below effective required guarantee (I only; exact guarantee values UNDETERMINED). Genuine contradictory-scope fixture is UNDETERMINED, with no invented premise in Q/Obj. | DA; J records dependency defect and prerequisite/selected-check separation; contradictory-scope trial B until owned fixture exists. No semantic authentication is asserted. |
| 7 · stale | Retain parent candidate, change only observer's current authority copy: reverse target conjunction operands; reverse Graph's citation occurrence order; increment reaching state version; toggle required independent-evidence policy false→true; remove tables→rows import edge (I only). State-version fixture for Q is UNDETERMINED. Fresh reload with resolved correspondence is the separate unmodified control. | DA; J for stale identity/context/dependency/policy; reload control P. Authority copies are test inputs, never installed in native or Proof. |
| 8 · ATP insufficiency | At backend-to-extractor boundary, separately inject success/no payload; success/payload missing final octet; success/unsupported-format tag; SAT; unknown; ConsistencyCheck UNSAT. At candidate-to-observer boundary, separately remove witness; attach H witness to T; swap first two atom-map entries; flip first atom polarity; replace equality actual N by n at Graph; replace FolSequenceDef expansion origin by FolGraphDef. Witness/schema/map sites absent in producer output are explicitly unsupported, not guessed. | A only; J records termination, extraction completeness and absent/foreign data independently. Exact-CNF authenticity remains unmeasured even if final clauses coincide. |
| 9 · deterministic insufficiency | Replace Graph rule application by discharged flag; tag it unsupported; delete its side-condition data; label SAT-dependent production complete without witness. Pair Obj's positive with the independent-evidence-shortage record below, using the same immutable Obj input/binding. | D only; J records flag/rule/side-condition/witness shortage; Obj negative earns no independent-proof credit and cannot excuse Obj positive failure. |
| 10 · #138 support | Use exactly the Q staging recipe's presence, natural, omit and key source mutations, ending at the affected theorem as that recipe specifies. Graph is the L/I graph of those mutated bytes; targets H,T,T,R respectively. Preserve the recipe's F→H, natural-length-only, omitted Exclude and n-for-t distinctions. No candidate injection. | DA; record changed source/goal/support against parent Q (J), honest production outcome and native first failure separately. A generated proposal for changed source is no proof of original. Retained audit counterexamples are comparison-only. |
| 11 · #133 intake/support | U submitted input, no mutation: pinned-grammar stop, selected check unreached. Corrected U local/imported positive; import-only selection without citation; omit each of the four supporting guards separately; damage word producer by removing Step. Corrected bytes, exact selection graph, guard occurrences and producer site are all UNDETERMINED pending Formal repair; no scratch replacement. | Submitted: no candidate attempt, B. Corrected: DA and P; negative variants DA/J only after that same owned fixture is fixed by a prospective amendment. All currently B, not removed. |
| 12 · completion | Q:T plus retained H,T,R sequence, DA. Test-only supervisor/child shim injects each event at T before candidate seal: wall clock 30 seconds + one nanosecond; experiment clock 300 seconds + one nanosecond; worker-plus-child memory 512 MiB + one octet; candidate output 16 MiB + one octet; log output 32 MiB + one octet; retained output 256 MiB + one octet; attempted obligation 257; formula/trace node 100001; source assembly budget + one premise; cancellation at T; failed middle T with R pending; missing H prerequisite completion (injected at H completion, before T dispatch). Execution order is H,T,R; use edges are T→H and R→T. Each event has fresh isolated virtual counters/clock and terminal scope containing only its H,T,R records. Set the tested virtual meter to its effective limit and debit one smallest unit; other virtual meters stay zero. Cancellation/failure/missing completion are distinct events without a meter debit. No excess real resource is allocated. | E per event: H reached, T fails, R unreached; missing H instead records H incomplete and T/R unreached. A virtual aggregate limit terminates only this trial's suffix, so later cases and W2/C/V remain scheduled. Genuine outer exhaustion terminates the whole remaining inventory and prevents successful experiment completion; its counters never reset between trials/runs. Existing source budget value/enforcement hook is UNDETERMINED. Shim observations are fault-injection records, never genuine generator/backend measurements. W1/W2/C/V also supply the unmodified repeat/reload/arrival controls above. |

**Explicit unresolved bindings.** New implementation/base/tree, producer and native executable
paths/hashes, invocation arguments/environment, backend/version/options, enforceable limit hooks,
candidate field/schema selectors and lower effective limits are UNDETERMINED: no such implementation
is delivered here. The row-specific unresolved fixtures/sites above are also UNDETERMINED.
These are blockers, not values delegated to the manifest writer. A later authorized design amendment
must fix each value and any resulting exact expansion before affected execution; deterministic
input staging and occurrence selection do not authorize changing source or choosing easier cases.
Keep every blocked trial in the inventory with its reason/owner (Formal for U; the later producer/
observer owner for implementation bindings). The manifest may serialize/hash only fixed values.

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

Obj uses [the original identity source](https://github.com/aabaa/mizar-evo-formal/blob/48f42e580c183e28efd612c3834dff3e10dba21a/tests/capabilities/identity.miz),
`lib_identity_probe(a)` with `a: object`, `ensures result = a` and `return a`.
Family 1's mandatory new D producer must retain that original postcondition and the return assignment
`result := a`, then output a reflexivity evidence candidate for the resulting `a = a`, using the same
resolved a on both sides in that original binding/scope. Record the ordered equality-reflexivity
application with actual a and the return-to-postcondition correspondence, not just a discharged flag
or copied historical helper evidence. Preserve the original goal, complete premises, provenance and
dependency edges, including typing/return correspondence, without adding any assumption or treating
the goal as a premise. No import or logical-support premise is invented for this import-free input.
Generation PASS requires that complete new output, exact joins and stable keyed records in all four
scheduled runs; not generated, incomplete or unsupported is FAIL of this mandatory normal control.

Pair it by Obj input/obligation/binding/run identity with family 9's negative record: retain the new
candidate and provenance, but explicitly provide no independently authenticated evidence attachment.
Record independent evidence as absent/unmeasured and no admission credit; that is the expected
negative observation, not a newly measured Stage 2 rejection. Never remove premises/dependencies
or add an assumption to make either record succeed. Historical VC 0 Kernel acceptance, release
policy and VC 999 refusal remain comparison-only and cannot satisfy new generation. New-generation
success, Stage 2 independent authentication and product acceptance are three separate judgments;
the latter two remain unmeasured by Stage 1. Candidates enter none of the current Kernel, Proof or
acceptance paths. Parallel observation must keep the ordinary Open VC, separate VC 0
Kernel result, release result/reason and VC 999 refusal distinct; process exit 0 is not acceptance.
Never compose those routes into one accepted run, feed candidates back, or force the theorem ATP
route onto this return control. No ATP or Algorithm runtime was invoked in Z4; unavailable fields
stay unobserved. The historical O/M outcomes do not predict a later implementation's native result.
This control demonstrates the need to separate candidate generation, native Kernel acceptance and
independent-evidence policy. It supplies no Stage 2 authentication, mathematical/source proof or
execution credit, and substitutes for neither Formal #138 C4, #133 nor processor #202 selection
assertions. C4 remains HOLD; independent R, P ⇒ R and M1c/G3 gain no credit.

Stage 1 exit requires the positive local/imported deterministic and ATP candidates and mandatory
new object-reflexivity candidate above (unsupported/incomplete/absent is failure),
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
