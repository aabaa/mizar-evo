# Specification semantic precision — Phase 1, Batch 5: trust, Kernel and executable evidence

**Phase 1 final authority (2026-12-10):** Start from [the final decision index](spec_semantics_phase1_decision_index.md) and [Batch E](spec_semantics_phase1_batch_e_final_precision.md). Response A–E owner design directions are agreed; historical alternatives, statuses and handoffs below do not override the index or E's refinements. No normative or implementation restart authorization. [Batch C §§2,4–5](spec_semantics_phase1_batch_c_algorithm_trust.md) supersede legacy check/checkable/mode/default/three switches and profile examples, including earlier controls. [Batch D §7](spec_semantics_phase1_batch_d_final_review.md) replaces the old Batch 6 handoff.

Status: final owner design agreement, 2026-12-09. All B5-Q1–Q6 directions are accepted. §12 is authoritative and supersedes earlier proposals, particularly the old postcondition forms and three trust settings in §§1/4/7/10. This is not normative grammar, implementation support, a machine-checked proof, or dispatch authorization.

**Later owner agreement (2026-12-09, response Batch B):** The owner-approved independent-review [response Batch B](spec_semantics_phase1_batch_b_structures_templates.md) §3 revises the storage/domain assumptions of §§2/5/12: the Algorithm contract, call/return judgments and evidence refer to declared storage-normalized inputs and results. In particular, representation preservation is of the post-conversion mathematical value; any changing structural conversion must be explicitly accounted for in the abstract transition and native correspondence, rather than treated as value-preserving backend layout adjustment. Maintain full guards, exact evidence identities, trust policy and proof/erasure boundaries. Review E2/E4/E5, impl, native bindings and stored dependent fields with this revised semantics in response Batch C/re-review. No new runtime evidence policy or implementation authorization.

## 1. Authority and scope

Basis: merged PR #23 at 50ade750ee5b63ac8447dec6c67a6f09ac66bee5 (resolution plan P4/P6/P7, M2/M5/m8, §8; audit B5D-01–17); PR #24 at 328472010514b1f2d0e5e17eea64614f0d2b815d (Batch 2 final decisions, Batch 3 §§2/7/8/12, Batch 4 §§4/8/16). Inspected the English specification Ch.3 §3.0, Ch.20 §§20.1.1/20.9/20.13.6–7, Ch.21 §21.7.5, Ch.23 §§23.0/1/2/4 and the above records. The older normative text is evidence of discrepancies, not authority over later owner decisions. No new audit of current Kernel source, pinned MML, native libraries, or Formal repository in this batch. Formal coverage limitations in M5 apply. Scope X50–X59, related X33–35/X47/X61/X64/X67; m8 and evidence cost.

Preserve relational Algorithms, Rust execution, explicit Algorithm applications in proof-time computation, admitted resolved primitives, four ensures forms, ghost witness vs actual return, static impl binding, T1–T8, read/move, external effects in Host, independent policy settings and established TCB. No revival of general MVM, replay option, certifies syntax, implicit Algorithm selection, or general logical evaluation.

## 2. Judgments and evidence boundary

Use Batch 3's admitted instance A, complete mathematical input x (including ordered Template actuals, captured dependencies, guards, required context and reconstruction C where relevant), result r, guards G, precondition P, result type T and whole clauses Q_i. Let R_A(x,r) mean there exists a permitted finite abstract normal-return derivation. Let Total_A(x) mean every permitted maximal abstract execution from the admitted input normally returns. The latter includes semantic checks, not optional validation or physical resources. These are meta-level judgments, not new public FOL symbols.

E2: G(x) & P(x) & R_A(x,r) entails T(x,r) and each established Q_i(x,r), relative to that guarantee's actual dependencies. E4: G(x) & P(x) entails Total_A(x), for the appropriate proven input domain. E5: evidence for R_A(x,r) with exact resolved body/semantics, complete input and particular r. E4+E2 yields existence of a typed result satisfying all applicable clauses together, not E5 for a proposed particular result. E5 does not imply E4. A reported physical execution is distinct from a valid abstract witness.

Use the meta-judgment Delta |- c [e] for acceptance of an exact claim c, with evidence e and authenticated logical dependencies Delta. Separate evidence of formation/input/type/representation correspondence from the mathematical claim. Delta is a set of dependency identities and required guarantees, not a set of untrusted supplied formulas. Scope-close logical values and use Batch 4's exact Val/context correspondence. This notation is not a new surface proof rule.

Three routes (may be composed):
1. Contract application: establish admitted G,P and E5 for exactly x,r (or a trusted report under applicable policy), then apply the relevant E2 clause and T1–T8. Propagate only justified premises. Never assume Q to establish this return or its precondition.
2. Direct proposition: independently prove the concrete instantiated clause or other requested mathematical proposition, with all formation, typing, guards and conversion prerequisites. No claim of R_A or use of E2 required. An Algorithm supplies a candidate, not an axiom. An independent proof can establish a proposition even if the proposed producer cannot return that candidate. For example, a valid prime factor certificate proves a mathematical fact without proving the search path. An import route must not silently change its claim from return to proposition.
3. Checker: on admitted actual inputs y, establish requires and typed result true of checker C, with trusted report only when policy allows or independent evidence for R_C(y,true) otherwise. From established E2_C derive its acceptance implication and then the complete target clause. Alternatively directly prove the target without invoking acceptance. Soundness C=true => Q is not proof that C accepted. No general requirement to trust or trace a data-only generator; do not admit its E2/E5 as a premise. A proof route cannot obtain any unproved equality of results of different occurrences.

For named top-level proof applications, ordinary by computation exposes only the admitted complete contract clauses and eligible public facts under T1–T8; the final goal must follow by the ordinary logical rules. The data-only nested applications do not expose their contracts implicitly. A goal may also be proved directly with independent mathematical evidence. That is an ordinary proof of that goal, not an import of arbitrary producer implementation facts. Different whole clauses can be supported independently; preserve candidate/result association and never drop an unproved conjunct, guard, implicit argument, or escaped private context. A conjunction claimed as evidence requires each component. A directly proved subformula may be used as an ordinary proposition but is not evidence for the entire original clause. B5-Q1 fixes the boundary for multiple clauses.

## 3. Exact normal-return acceptance and m8

The source-to-resolved-IR/VC/operational-rule association is trusted until independently validated; a Rust producer does not get to define this association. Authenticate each resolved instruction/edge and rule with the declared instance, activation, semantics version and required premises. A state includes program location, binding instances with initialization and values, stable declared types and captured dependencies, call frames, iteration/frozen-domain metadata and required reflected input correspondence. Compare logical values/structural syntax by admitted equality, not pointer identity. The evidence can omit ghost execution, provided Batch 3 erasure/lifting and required logical side conditions are established.

A trace derivation is a finite tree (or checked sharing of identical judgments) of exact transition/return judgments. At entry check complete input/context and admitted initial state. For each transition:
- authenticate the next instruction/edge, prior state, exact occurrence and rule; evaluate operands in source order and once, establish required typed values/definedness and exact primitive equations or child returns; short-circuited expressions supply no executed-call fact;
- verify assigned values by the operational equation, not an invariant alone; establish exact frame/unchanged components and dependent-type preservation; check actual guard/branch choice, loop index/progression/frozen domain, match decomposition/captures and successor; no unrecorded semantic effects;
- for calls include direct/lowered impl/Template targets, correct arguments, applicable requires and precise returned child value; check subderivation or exact independently established child-return judgment, not only E2;
- normal exit must have the typed candidate, actual return-boundary order, all required mandatory check acceptances and preserved result; optional validation is a separate profile observation, not a premise of abstract E4. An explicit fail or failed mandatory check is not a normal-return endpoint.

Induction on accepted derivation structure proves R_A(x,r) relative to the authenticated semantics and actual premises: base rules establish permitted entry/primitive edges; composition requires matching endpoints and every required subjudgment; checked call/exit constructs a permitted normal-return derivation. Evidence acyclicity or an independently sound finite induction rule is mandatory. A static Hoare triple preserving an invariant does not prove its exact state transition: nonnegative 1 -> 100 is not x := x+1. Do not re-run ATP search for every step; reuse verified static derivations with authenticated typed capture-avoiding substitutions and premise instances, and check primitive operations at admitted interfaces.

m8: logical completeness of a witness, not physical step-log length. Allow exact independently checked macro-step summaries or compact independent abstract re-evaluation of a supported fragment using authenticated choices, only under a rule proving the same transition/return judgment. Include all semantically required steps and observations in the proof, not necessarily a separate stored record per step. Optimization/fusion/elision of allocations or physical instructions is irrelevant; abstract frame and exit still required. No generic interpreter or fallback, no bare rerun of the same Rust executable as independence. Kernel admission contract precedes producer, compression and caching. Large proof objects may be shared only on identical judgment plus context/dependencies; no hash alone as proof. B5-Q3.

A child certificate proving Q alone cannot substitute for R_A(x,r). Counterexample: A always returns 0 and has ensures result is Nat; r=1 satisfies its contract but is not a normal return. A general sufficient derived rule (subject to exact admission) is independent proof of existence of an admitted normal return and that every normal return equals r; together these entail R_A(x,r). Proof of E4 and a uniquely determining E2 can supply these premises (using exact x and all guards). Uniqueness of the public ensures alone without existence is insufficient. This rule need not be implemented in the initial checker; unsupported evidence is rejected. Native opaque leaves have the same rule, not a separate privilege. For a native interface whose abstract execution relation is explicitly assumed, that assumption remains in Delta; independent checking does not prove the native implementation realizes it.

## 4. Checked postconditions and policy scope (initial proposal; see §12)

Retain:
- ensures Q: static proof, no runtime test required.
- unsafe ensures Q: explicit assumed Q, no new verified fact.
- ensures Q by computation(...): required check on each candidate before normal return in every profile unless independently proved redundant with normal successful completion and preserved observations.
- ensures Q checkable by computation(...): Q statically proved; optional ordinary validation and independent evidence optimization. No completeness requirement; rejection does not refute Q or abstract E4.

Batch 3 Q5: evaluate typed candidate once, preserve it, discharge static conditions, mandatory checks in source recipe/clause order; optional checks only for enabled runtime profile. Independently establish checker input typing and requires, then acceptance and entire Q. Earlier independently established facts may support later requirements, no own/future target, no circular reasoning, no optional success required for abstract E4. Ordinary runtime check may use an admitted compiled Boolean checker with verified acceptance implication; independent proof-time evidence additionally establishes the concrete acceptance or directly proves Q. No general runtime ATP/Kernel invoked merely for ordinary postconditions.

Ch.20.1.1 currently explicitly requires terminating Boolean top-level checkers only for optional recipes; mandatory wording merely requires explicit Algorithm applications and derivation of Q. Propose uniform attached-recipe discipline: every explicitly listed top-level call in either attached form is an admitted terminating Boolean checker with result true; at least one; all listed must accept in a fixed order. Nested data-only calls may be partial/non-Boolean and must meet their actual executable/input obligations. A terminating outer Algorithm must justify total normal completion of the entire mandatory recipe including reached nested data generators; a terminating checker alone is insufficient. Ordinary proof by computation remains general and can name non-Boolean Algorithms. A partial checker is not needed as an attached root under this proposal; wrap an admitted total validator instead. This is a proposed public restriction (B5-Q2), not a claim about the old grammar. Acceptance implication must be independently established relative to disclosed permitted premises; an assumed native result/guarantee alone cannot certify away that assumption. Runtime boundary trust remains. Proof of the target using deliberate assumptions remains conditional, not forbidden in development.

A computation option inside an attached recipe uses existing syntax. Propose check:true as a minimum on proof-time evidence that relies on that recipe, including imported evidence, not a request to enable optional runtime checks or embed a Kernel in generated ordinary applications. If proof-time proof does not use the recipe (independent proof of target), do not require its execution merely for evidence. If the recipe is mandatory, an E5 claim still needs its abstract successful execution (or a proof of the same normal-return judgment). Source check cannot disable mandatory validation, and false does not override an inherited true requirement. Ordinary timeout/nest relate to actual computation runner; ordinary runtime resource-profile applicability/diagnostics require a later implementation contract. No new option. B5-Q2/Q5.

## 5. Native and representation boundary

For each resolved mapping T -> Rust R define V subset R of valid representations and alpha:V -> mathematical T (including applicable view and guards). No injectivity requirement (many representations can mean one value); no arbitrary runtime representation for every mathematical value. Admit executable instances only when required representations/operations are available and semantic correspondence established or explicitly trusted. Each operation specifies input validity, domain, mathematical result/normal-return correspondence, failure/totality guarantees separately and the safety/effect/lifetime contract. Rust types, trait checking and tests are not mathematical proofs. For native operation f, normal output r' on valid admitted input r must be valid and alpha(r') related by the declared abstract operation to alpha(r). An opaque assumed E2 does not by itself prove an exact operational leaf. Representation decoding of data supplied to independent checkers is itself a required trusted or independently verified interface; a typed byte sequence alone is not evidence of the claimed mathematical value.

Structure adapter laws (under all relevant guards; logical fields and selected inherited views are resolved, not raw Rust indices):
- new(f_1,...,f_n): alpha(out) is the specified mathematical construction with precisely the given fields in declared order.
- get_i(r): alpha_i(out) = projection_i(alpha(r)); a borrow must remain alive and mathematically stable for its entire use.
- set_i(r,v): alpha(out) equals the admitted local field update (including all unchanged components, views, and dependent guards). If an isolated update violates a dependent guard, establish the required full updated value or reject the operation; do not silently modify another field to fix it.
- Clone/materialization: equality of decoded values and observational independence under every later admitted update; read preserves all prior values, move transfers representation only. Internal COW, reuse, immutable sharing and safe owned updates are allowed. Logical graph values are not owning-pointer cycles. External read handles cannot mutate referents. Equality/hash/ordering traits, implicit conversions, Clone and Drop invoked transitively are part of the same native boundary. No mandatory deep copy, tracing GC or universal ABI.

Safe Rust exports must not cause UB on safe Rust inputs merely because a mathematical requires, refinement, trait law, representation invariant or unsafe guarantee is false. The caller remains responsible for mathematical requires; no general automatic runtime verification of these propositions. Require representation invariants and memory-safety-critical conditions to be ensured by the safe type/adapter, safe implementation or explicit safe validation; if not, do not admit that safe exported interface. Failure of a checked invalid input is not a mathematical result. No general Mizar FFI or source memory operation, and no new public unsafe Rust export mechanism proposed. Native provider is responsible for conformance, including arbitrary Rust unsafe code; ordinary type checking is not a proof of this. A certificate on an output does not cure corruption of the checker by an untrusted provider. Independent evidence requires integrity of checker, inputs, proof authority and state isolation. B5-Q4.

Native Algorithm Template actuals remain statically resolved. All executable calls, including inside adapters/trait operations to a supplied static callback, obey exact actual guards/representation, normal-return requirements and transitive call/evidence edges. Rust impl Fn here is an implementation convention, not an arbitrary external callback or mathematical proof. Native binding is Algorithm-only; general func uses accepted impl rules from Batch 2, including definition-time activation and unique selection; no automatic native primitive admission.

## 6. Primitive/library boundary, SAT and TCB

An admitted primitive is identified by resolved mathematical declaration/instance plus operation semantics version, typed input/domain and interpretation, exact output or specified relation, failure and any required normal-return guarantee. The Kernel derives the expected primitive judgment from its own rules; a producer cannot designate a new primitive. Trust admitted GMP exact integer arithmetic, MPFR and IEEE 754 operation interfaces with specified semantics; include exact rational normalization/arithmetic only through its admitted contract, not by assuming arbitrary rug/std functions. Exact fast-path overflow must promote or otherwise preserve exact arithmetic, never wrap/round. Fixed-width checked/wrap/saturate distinct; ordinary range and failure contract pending X55. Float FOL equality is reflexive and congruent; IEEE comparisons are separate operations. Exact treatment of NaNs, signed zeros, precision, rounding, conversions, hash/order coherence, string bytes/scalar/slicing and numeric exceptions remains library specification X04/X30/X46/X55; do not freeze a new equality/domain choice without its own review. No implicit Real approximation.

SAT: Ch.21.7.5 states the current trusted in-process SAT re-search after Kernel derives instantiated formulas/CNF; audit B5D-01 identifies BatSat in the existing documented TCB and target independent checking. Do not claim current implementation independently verifies UNSAT. Target acceptance: authenticate premise/substitution/source authority and derive exact CNF and polarity in Kernel (or verify transformation under reviewed rules); independently check an UNSAT witness for that CNF. Search engine and witness generator need not be trusted. Satisfiability of some other CNF or an external UNSAT report proves nothing about this goal. No production format chosen (LRAT etc remain experiments). Unknown/incomplete SAT or invalid certificate is no proof; do not infer negation. Existing logical assumptions, translation, Kernel/checker, admitted primitives, representation/input boundary and execution platform remain trust basis as applicable. Trusted computation additionally trusts producer compilation/execution/report; independent checked propositions need not trust producer mathematical correctness if it cannot corrupt the boundary. No blanket trust in Rust crates. M5 paper-level review, not implementation soundness.

## 7. Provenance and effective policy (X57; setting names and profile scope superseded by §12)

Distinguish local evidence method (kernel_verified relative to authenticated premises, computed, externally_attested etc.) from the actual transitive trust closure, from foundational TCB and from runtime provenance. Do not invent a new artifact status enum. Let D(c) be the guarantee-specific dependency set of an accepted claim, union of the actual proof premises, implicit typing/registration/meaning premises, admitted contract/termination assumptions and evidence authority, recursively. Keep dependency identities/paths including imported and lowered occurrences; if exact usage unknown take conservative superset. Admit cyclic recursion only through closed, justified induction rules, not mutually asserted proof artifacts. Track unresolved draft/open obligations, deliberate assumed statements, unsafe ensures/terminating, trusted computation, external attestation, unverified representation/native correspondence separately; an actual unresolved dependency, not simply a source modifier, matters. Record execution provenance independently; mere data-only generation does not create a mathematical premise. A proof using unsafe ensures may be locally checked but remains conditional. An independently accepted proof of the exact same claim with weaker dependencies may replace its evidence; merely rechecking a conclusion against the same unverified premise does not discharge it.

Existing settings: computation_check default false; certificate_check default false (ordinary optional validation); require_kernel_certificates default true (release evidence). Proposed effective computation policy: OR source check, owning package/applicable workspace and consuming verification context requirements along the evidence actually relied on (including attached recipes and imported/cached facts). A package merely imported but not relied upon need not contribute mathematical dependencies; its own local policy still governs its verification. Runtime data closure is recorded separately and admitted safely; do not require tracing a data-only producer because it belongs to a strict package. Enforce the effective minimum before publication/use, not only when the result was first cached. A true source/consumer requirement cannot be cancelled by false in a callee. Where independent evidence of an exact relied-upon proposition can be obtained, replace that dependency and revalidate its closure; otherwise reject, with the missing dependency path. No silent fallback. Distinct from release policy: release may reject trusted computation/external attestation and unfinished obligations despite trusted dev default; deliberate assumptions follow explicit applicable release policy and remain disclosed. No new TOML assumption allowlist syntax frozen. Stronger evidence policy is not itself a prohibition of all axioms. B5-Q5.

## 8. Failure, cache and compatibility (X58/X59/X67)

Distinguish abstract normal Return, explicit fail/mandatory rejection/stuck (per admitted semantics), optional validation rejection (outside E4), ill-formed/inadmissible input or evidence, incomplete due to time/depth/memory/cancellation/compile/transport failure. No fact from a failed or incomplete claimed computation. A separate proof of a mathematical proposition remains possible; never reinterpret a timeout as a false result or proof of nontermination. No source loop-count limit or catch. Runner resource controls span actual invoked helpers/generators/checkers and stages; exact accounting, panic/abort containment, isolation and diagnostics are implementation contracts. Independent certificate rejection blocks that route, not proof by a genuinely different independent route (no downgrade).

Separate execution reuse (exact executable closure/body, mapping, target/features/runtime/semantics, complete input/context and policy, candidate and occurrence correspondence) from logical evidence reuse (exact proposition or return judgment, witness and authenticated semantic dependency closure, current policy and checker compatibility). Changing generator code invalidates relevant execution reuse but not an independently checked proposition whose logical dependencies/evidence remain valid. E5 witness reuse proves an abstract permitted return under the same semantics and complete input, not a new physical observation or cross-occurrence equality. Relational results can differ; never turn a witness into a mathematical function cache. A cached trusted report cannot fill a strict claim. Recheck imported/cached evidence when its binding or policy requires it; no SemVer-only cache admission.

Accepted X67 supersedes old Ch.23.2 machine-checked whole relation equivalence requirement for ordinary compatible implementation updates. Old requires implies new requires; on old admitted inputs new guarantees entail old, preserve promised totality/failure/public behavior, executable availability/trust and Rust API. Result relations can differ within the promised contract. Do not require equivalence for every compile; exact E5 reuse remains stronger than API compatibility. Reproducibility of canonical artifact requires same semantic inputs, policy and admitted evidence/candidate choices (including concrete computation witnesses); different permitted witnesses or resource outcomes can produce different bytes. Canonical serialization of a fixed accepted record, not uniqueness of computation. B5-Q6.

## 9. Reject/accept controls (paper-level; not executed)

| Case | Expected semantic disposition |
|---|---|
| x := x+1, trace 1->100 preserving x>=0 | Reject exact edge |
| True ensures and E4, candidate not actually allowed | No E5 without exact claim evidence |
| Independently proved unique normal value and existence | May derive exact abstract return under admitted rule; no physical attestation |
| Valid prime certificate from unverified generator | Prove primality without generator E2/E5; check data and boundary |
| Checker contract sound, compiled result true only | Insufficient in independent mode |
| Clause P & Q, certificate P only | No whole-clause import; ordinary direct proof of P remains possible |
| Separate ensures P; ensures Q; evidence only for P | Proposed claim-specific independent P import; no Q/conjunction |
| Later checker requires earlier established P | Allowed if actual applicable fact established and no cycle |
| Optional checker false despite true Q | Optional profile rejects; does not negate Q/E4 |
| Native child ensures r is Nat, candidate forged | No E5 from that contract |
| Native data generator with unsafe mathematical contract unused | No mathematical premise from contract merely executing; boundary trust remains |
| Native set_x mutates retained p.y or borrowed old x | Reject mapping conformance |
| Safe host input violates requires | No license for UB; enforce safety independently |
| IEEE NaN comparison used as FOL equality | Reject as nonreflexive; precise domain in library contract |
| Imported computed premise, consumer check true | Independently establish exact claim or reject |
| Locally Kernel-checked proof of assumed theorem consequence | Conditional; dependency retained |
| SAT evidence for different derived CNF | Reject |
| Same source, different valid relational result | Not equality or unconditional bitwise reproducibility |
| New generator, independently proved unchanged mathematical proposition | May reuse proof after actual dependency/policy check |
| Timeout in verified terminating Algorithm | Incomplete resource outcome; no counterexample to E4 |

## 10. Initial owner-visible proposals (historical; final agreement in §12)

B5-Q1 — Claim-specific import: independently admit each complete instantiated ensures clause actually used; require all for a conjunction. No conjunct extraction to pretend whole-clause evidence, no implicit contract import from nested data-only generators, no E5 claim from direct math proof. Preserve ordinary proof of subformula by separate route. No new proof syntax.

B5-Q2 — Attached checker recipe and check scope: both mandatory and optional attached recipes use one or more explicitly listed terminating Boolean root checkers, all true in declaration order; nested data-only calls may return other types and may be partial subject to reached execution/outer totality obligations. Ordinary standalone by computation permits non-Boolean named calls. The check option in attached recipes specifies independent proof-time evidence minimum, not ordinary runtime activation or embedded general Kernel. Mandatory checks remain mandatory regardless of settings. No implicit fallback. This resolves actual inconsistency in §20.1.1 and is a proposed public restriction/clarification.

B5-Q3 — Exact E5 without mandatory physical log: allow reviewed compact exact summaries and independently justified return lemmas, including native leaves, but never substitute E2 alone or a trusted Rust rerun. Target Kernel checking is a small rule-based evidence mechanism; no revived MVM. Start with exact steps and admitted primitives; defer advanced proof compression and return lemma support until justified and benchmarked. Preserve independently established exact result equality/existence route, not physical attestation.

B5-Q4 — Safe host/native API: mathematical preconditions remain caller responsibility, but no safe exported interface may depend on an unchecked mathematical assumption for memory safety. Use a safe implementation/type, safety-critical validation or reject unsafe interface admission. Keep representation laws and all transitively invoked operations in provider responsibility. No automatic proof of arbitrary Rust code, no universal runtime precondition checker, no new source unsafe propagation.

B5-Q5 — Trust policy composition: effective independent-check minimum along the actually relied-upon evidence closure (source, package/workspace, consumer OR), including imported/cached claims and checker helpers; distinguish actual execution provenance. Reprove or reject, no fallback. Keep release evidence and optional runtime checks separate. Deliberate assumptions remain conditional and disclosed, with exact release assumption-policy configuration deferred rather than blanket prohibition. No new trust setting.

B5-Q6 — Evidence reuse and reproducibility: distinguish exact abstract witness reuse, execution result reuse and independent proposition proof reuse. Reproducibility conditional on same admitted witnesses/evidence (as well as semantic inputs); canonical serialization does not force unique results. Retain already accepted contract-based SemVer, not old whole-program equivalence, and do not use SemVer as evidence identity. Preserve incomplete/failure distinctions and defer resource/accounting mechanisms.

## 11. Disposition, implementation notes and open questions

| Item | Disposition |
|---|---|
| X50 | Current/target SAT wording correction; independent UNSAT rule before producer; no format adoption |
| X51/m8 | Exact return/transition judgment and finite evidence induction, compact evidence rule obligation; Q3, later independent review |
| X52/X33 | Whole claim, checker acceptance, mandatory/optional boundary; Q1/Q2 |
| X53/X54 | Mapping laws, safety/effects and exact native claims; Q3/Q4; concrete adapter/ABI/isolation later |
| X55/X04/X30/X46 | Primitive admission boundary fixed at principle level; precise math library laws remain |
| X56/M2 | Batch 2 static impl/Template identities and closure apply; no new native operation form |
| X57/X61/X64 | Guarantee-specific actual trust closure and evidence-policy rules; Q5; report/schema later |
| X58/X59/X67 | Failure/reuse/compatibility separation; Q6; runner and SemVer tooling later |

Load-bearing independent review: exact authenticated source transition and composition soundness, ghost erasure link, checker claim and T1–T8 input correspondence, admissible native/primitive interpretation and safety boundary, no cyclic proof authority or policy downgrade, SAT CNF correspondence. Formal project proof and compiler verification are separate research per M5. For Phase 4 Batch 18H benchmark trusted baseline versus explicit full-step evidence, compact exact evidence where supported and certificate-only claims; measure execution, evidence generation/size/peak memory/checking, end-to-end and failure; compare equivalent claimed guarantees with Rust baseline, not raw runtime against stronger checks. No performance numbers or format assumed; verifier scalability is separate 18G.

No normative EN/JA/EBNF edits, local parser/proof/build/runtime tests, independent soundness review, frozen artifact format, library numeric specification, Formal repository edits, implementation/task/ledger/DAG changes, merge or restart. The initial recommendation was to resolve Q1–Q6 before treating Phase 1 owner decisions complete. That condition is now met as recorded in §12. Next scheduled step Batch 6 pilot reader-oriented EN/JA rewrite Ch.3 and Ch.16, following accepted phase plan and independent review requirements; preserve implementation hold.

## 12. Final owner agreement — unified computation syntax and trust settings (2026-12-09)

The owner explicitly agreed to all remaining Batch 5 directions after discussion of Q2, Q4 and Q5. This section is the authoritative decision record; the earlier four-form taxonomy, checkable suffix, check:true/false option, three TOML settings and pending status above are superseded. Preserve the mathematical claim boundaries in §§2–3, native laws in §5, TCB and current/target distinction in §6, actual transitive dependency tracking in §7, and failure/cache/compatibility in §8. All examples here are schematic and untested. The changed source notation and metadata are decisions for Mizar-evo, not descriptions of legacy Mizar or claims of implemented parser support.

### 12.1 Q1, Q3 and Q6 — accepted without change of principle

- Q1: require evidence for each complete instantiated ensures clause actually used (or a separately established ordinary mathematical proposition); a conjunction of clauses requires evidence for all its components on the same complete input/result. Do not truncate a clause to represent an incomplete certificate as whole-clause evidence. Data-only nested calls confer no implicit E2/E5. Direct mathematical proof does not establish the producer's normal return.
- Q3: exact abstract E5 judgments and authenticated transitions remain required where claimed. Admit independently checked compact exact summaries, exact return lemmas and supported independent abstract re-evaluation under reviewed rules. Mere E2, invariants or another trusted Rust run are not sufficient. The existence plus uniqueness-of-normal-return derivation in §3 is a possible exact rule, not an assertion that all Algorithms are unique or all native contracts are proved. No physical attestation, mandatory physical trace log, or revived general MVM. Start with exact steps/admitted primitives; evaluate advanced summaries in later implementation/benchmark work.
- Q6: distinguish execution reuse, exact abstract-return evidence reuse and independent mathematical proof reuse. Reproducibility of canonical artifacts is conditional on the same admitted witnesses/evidence and relevant semantic inputs; no result uniqueness. Retain X67 contract-based SemVer and exact evidence identity, not blanket machine-checked implementation equivalence or cache reuse based on version alone.

### 12.2 Q2 — one computation application notation, contextual options

Remove the dedicated source keyword checkable and the separate checkable by computation suffix. Retain by computation, the existing explicit Algorithm application list, and timeout/nest. No special certify: call syntax, no separate certifies clause, no implicit selection of Algorithms, no public replay option. Every computation recipe lists ordinary Algorithm applications, including permitted nested applications, followed by options in the illustrated canonical style. The precise EBNF/Lark productions, option placement/duplicate diagnostics, and contextual treatment of names are for the coordinated normative rewrite. mode is already a language keyword for type definitions; its option use is context-specific and does not change those definitions.

Accepted options:

| Option | Values | Default | Scope |
|---|---|---|---|
| mode | mandatory, optional, certificate_only | mandatory | Attached ensures recipe only |
| evidence | true, false | false | Ordinary computation proof and attached recipe, as a minimum for proof-time evidence |
| timeout | Nat literal | 0 (unlimited) | Existing runner resource control |
| nest | Nat literal | 0 (unlimited) | Existing runner call-depth control |

The old proof-time check:true/false option is replaced by evidence:true/false; the latter is Boolean, not a trusted/independent enumeration. evidence:true requires obtaining/generating and independently checking adequate evidence for the claim, not necessarily generating a trace if adequate independent evidence already exists. evidence:false does not require fresh independent evidence and permits trusted computation under the applicable policy; it neither forbids using already admitted independent evidence nor cancels a stricter requirement. In an attached recipe it is a proof-time minimum when relying on that recipe, not an ordinary-runtime activation switch or a requirement to embed the Kernel in a Rust application. mode is invalid in a standalone by computation proof/reference; the default mandatory applies only to attachments, not arbitrary theorem computations. Bare/options-only proof computations retain the admitted primitive-only route.

Source-like examples:

```mizar
theorem GcdExample: Gcd(48,18) = 6
  by computation(euclid_gcd(48,18), evidence: true);
```

```mizar
ensures Q
ensures Q by computation(check_q(result))
ensures Q by computation(check_q(result), mode: mandatory)
ensures Q by computation(check_q(result), mode: optional)
ensures Q by computation(check_q(result), mode: certificate_only)
unsafe ensures Q
unsafe ensures Q by computation(check_q(result), mode: optional)
unsafe ensures Q by computation(check_q(result), mode: certificate_only)
```

These lines illustrate alternative clauses, not one complete Algorithm. Q and check_q are schematic. The accepted forms are summarized by:

| Clause | General mathematical guarantee | Ordinary-runtime validation | Certificate route for a concrete mathematical claim |
|---|---|---|---|
| ensures Q | Static proof | None attached | Other admitted evidence |
| ensures Q by computation(...), mode mandatory or omitted | Sound successful required checker at every abstract normal return | Required | Available |
| ensures Q by computation(..., mode: optional) | Static proof | Controlled by optional_checks | Available |
| ensures Q by computation(..., mode: certificate_only) | Static proof | Never run merely as a return-boundary check | Available |
| unsafe ensures Q | Explicit assumption | None attached | Other admitted evidence |
| unsafe ensures Q by computation(..., mode: optional) | Explicit assumption | Controlled by optional_checks | Available |
| unsafe ensures Q by computation(..., mode: certificate_only) | Explicit assumption | Never run merely as a return-boundary check | Available |

Do not combine unsafe ensures with mandatory (including omitted mode), which would conflate a required checked guarantee with an assumed guarantee. A certificate_only attachment is not an alternative spell for optional: enabling every optional runtime check does not run certificate_only recipes merely to return a result. In proof-time independent evidence selection all three modes can supply a checker for the same precise mathematical claim; the mode controls the ordinary execution/contract obligation, not the evidence strength or an exemption from the Kernel. Allow one checker implementation to serve both purposes; no separate declaration/recipe mechanism required. No general requirement that every attached checker be invoked on each proof attempt if other independent evidence proves the exact claim.

All attached top-level checker calls must be explicitly named admitted terminating Boolean Algorithms, and all must accept (return true) in declaration/recipe order when the recipe is used. The recipe's acceptance implication for the whole clause is established independently of its target, including in unsafe ensures attachments; deliberate other assumptions remain visible. The same typed candidate is preserved. Checker preconditions and actual complete inputs must be independently justified, using only already established applicable facts, not the target or future acceptance. Nested data-only calls need not be Boolean or terminating, but must be admitted; the outer Algorithm's E4 requires successful completion of all reached mandatory calls/checks on its admitted domain. Mandatory checks remain part of abstract normal return. Optional/certificate_only checks do not add obligations to abstract E4. A false optional check rejects the enabled runtime profile's result, not a refutation of Q or E4. Certificate-only rejection provides no proof on that route. Do not require checker completeness, but mandatory normal-return proofs must justify actual success. Ordinary proof by computation remains general and may name non-Boolean Algorithms.

An independently accepted certificate may establish Q for one concrete input/result without verifying the producer's execution or relying on its unsafe ensures. Recompute or reuse existing adequate evidence as applicable; a failed route may be replaced by a genuinely independent proof, not a silent trusted downgrade. Checking a finite set of concrete results before publication is not a proof of the universal unsafe contract or termination. Keep unresolved unsafe dependencies for all other claims that rely on them. An exact E5 claim still needs a proof of the specific permitted abstract normal return including mandatory checks; neither optional nor certificate-only success, nor a direct proof of Q, is sufficient alone. This preserves Q1/Q3 and Batch 3/4 rules.

### 12.3 Q4 — Adapter responsibility and safe API boundary

The owner agrees to keep the responsibility division simple: state the mathematical precondition in Mizar-evo requires; the Rust Host/caller is responsible for satisfying it, and the Adapter author is responsible for the corresponding Rust implementation and any checks necessary for safe execution. Do not generate runtime checking of all mathematical preconditions or try to prove arbitrary native Rust implementations. Native code may use safe indexing/operations or ensure safety-critical conditions in its own types/adapters; an invalid mathematical input may cause failure/panic, but cannot license undefined behavior in a safe Rust API. Even assumed mathematical contracts may not justify unsound memory optimizations. Retain §5 mapping, read/move, Clone, borrowed stability, effect isolation, and lifetime rules, with provider responsibility for transitively invoked Rust operations. No new FFI or user-memory mechanism. Distinguish mathematical precondition/contract satisfaction from representation validity and memory safety. Keep native/representation trust dependencies where relied on; a certificate does not remove the safety boundary.

### 12.4 Q5 — two Boolean TOML settings and verification profiles

Replace the three legacy fields computation_check, certificate_check and require_kernel_certificates with two Boolean settings, and use a publication verification profile for the formerly separate strict release evidence requirement. The agreed TOML style is:

```toml
[package.metadata.mizar]
proof_evidence = false
optional_checks = false

[package.metadata.mizar.profile.publish]
proof_evidence = true
```

| Setting | false | true |
|---|---|---|
| proof_evidence | Admit trusted evidence where permitted; independent evidence remains usable | Require independently accepted proof evidence |
| optional_checks | Skip optional-mode return checks | Enable optional-mode return checks in ordinary execution |

Preserve trusted-by-default development and optional-checks-off defaults; publication uses the strict evidence profile, preserving the prior strict-by-default release intent. The publication profile is a Mizar-evo verification profile, not the Cargo optimization profile. No third release-specific trust field and no separate ATP/computation evidence switches in this revision: proof_evidence applies to proof evidence generally, including trusted computation and external attestation, not just computation. The local evidence option applies to computation evidence. Ordinary logical proof checking is never disabled by false. The existing documented trusted BatSat route and the target independent SAT certificate route must still be distinguished honestly (X50); this setting is not a claim that the latter is implemented. Exact profile selection/override, metadata validation and CLI syntax belong to the normative/implementation contracts; the example specifies the accepted profile arrangement, not an implementation claim.

Apply the effective independent-evidence minimum by OR over applicable source evidence:true, resolved active package/workspace verification requirements and consumer requirements along actual transitive proof evidence dependencies, including imports/caches and checker helpers. First determine the active profile's effective settings; false at a callee or source reference does not cancel an applicable true. No fallback to trusted results when required evidence cannot be obtained. Re-establish the exact relied-on proposition independently or reject, reporting the unresolved dependency path. Unused imported declarations and merely data-only generator computations are not automatically logical dependencies. Track runtime provenance separately, and keep boundary conformance obligations. The ordinary-runtime optional_checks switch only enables optional recipes; mandatory checks remain required, certificate_only recipes remain inactive for ordinary return, and no setting changes mathematical contracts. Publication evidence strictness does not automatically execute all optional checks; they may be enabled separately for testing. Deliberate assumptions and unfinished obligations remain distinguished; preserve explicit assumption/development/publication policy, including rejection of unfinished obligations in strict publication, rather than treating a proof evidence toggle as an axiom-free policy. No new allowlist setting frozen.

### 12.5 Added acceptance controls (paper-level, not executed)

| Case | Required result |
|---|---|
| Ordinary by computation(a(...), evidence:true), a non-Boolean | Admitted if ordinary computation rules/evidence hold |
| Standalone by computation(..., mode:optional) | Reject contextual option |
| Attached recipe mode omitted | mandatory; same semantics as explicit mandatory |
| unsafe ensures with omitted or mandatory mode | Reject combination |
| unsafe ensures with optional or certificate_only | Admit as assumed general contract, independently justify checker implication |
| optional_checks=false / true | Mandatory always required; optional toggled; certificate_only not run as ordinary check |
| evidence:false with proof_evidence=true | Independent evidence still required |
| Existing independent proof satisfies evidence:true | Reuse if claim/dependencies/policy match, no compulsory trace regeneration |
| Publication depends on trusted computation or externally attested premise | Obtain adequate independent evidence or reject in strict profile |
| Concrete unsafe result independently certified | Exact mathematical claim can lose that assumption dependency; universal unsafe guarantee unchanged |
| certificate_only succeeds but E5 for producer is asserted | Require additional exact normal-return evidence |
| Runtime optional check accepts without independent evidence | No automatic promotion to independently proved fact |
| Native host violates mathematical requires | No blanket generated precondition tests; Adapter/provider must preserve safe API memory safety |

### 12.6 Handoff and authority

All B5-Q1–Q6 and Phase 1 Batches 1–5 are complete at the owner design-decision level. The next scheduled work is Batch 6, pilot EN/JA rewrite of Chapters 3 and 16, consistent with the agreed Phase 1–4 plan and independent review of load-bearing rules. The normative revision must update Ch.20, Ch.23, Ch.16/21, Appendix A, keyword inventory, index/glossary, examples and related references, reconcile older P4/P6 and Batch 3/4 terminology with this final decision, and remove obsolete checkable and check:true/false / legacy TOML fields from normative examples. Retain the distinction between accepted design and existing behavior; no migration aliases or deprecated compatibility spellings are authorized here. Exact grammar, metadata schema/profile selection and diagnostics, primitive library laws, source-to-evidence soundness, and implementation validation remain follow-up obligations. No normative EN/JA/EBNF edits, local parser/proof/build/runtime tests, independent review, Formal repository changes, implementation/task/ledger/DAG changes, merge or restart authorization.

**Response Batch C supersession (2026-12-10):** [Batch C §§2, 4–5](spec_semantics_phase1_batch_c_algorithm_trust.md) are authoritative for strict assumption allowance/disclosure, dev/publish/release verification profiles separate from ordinary runtime optional_checks, strict rejection of solver-trusted BatSat evidence unless the exact claim is independently established, and CaDiCaL 3.0/LRAT as a candidate for evaluation (not a frozen backend/format). Replace mode and its mandatory default with explicit run for attached computations, preserving evidence/timeout/nest and claim-specific acceptance. Retain native/TCB obligations and proof/runtime provenance distinction. Algorithm type/value reconstruction is extended as in Batch C §5; Algorithm declaration actuals remain explicit. No normative or implementation change. Combined re-review after Batch D supersedes the earlier Batch 6 handoff.
