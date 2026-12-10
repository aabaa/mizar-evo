# Specification semantic precision — independent-review response Batch C: Algorithm and Trust Model

**Phase 1 final authority (2026-12-10):** Start from [the final decision index](spec_semantics_phase1_decision_index.md) and [response Batch D](spec_semantics_phase1_batch_d_final_review.md). All response A–D owner directions are agreed; earlier alternatives, pending statuses and handoffs below are historical where superseded. Combined independent re-review is next before merge or Phase 2. No normative or implementation restart authorization. [Batch D §§3–7](spec_semantics_phase1_batch_d_final_review.md) records finite Cluster matching, remaining grammar/semantic controls, benchmarks and final independent review gate. C decisions remain authoritative in their scope.

**Date:** 2026-12-10 (JST)  
**Status:** owner-approved design directions; not normative grammar, an implementation contract, a verified soundness result, or restart authorization. The owner explicitly accepted the revised C-Q1–C-Q6 directions, including separation of pre-release verification from deployed execution, after the follow-up discussion.  
**Basis:** independent Fable review of PR #24 at `011c05fddc1f162d229dab4de1d158eff84a4e3e` (M-5, m-1, m-2, m-8 and M-7 item 7); [Batch 3](spec_semantics_phase1_batch3.md), [Batch 5](spec_semantics_phase1_batch5.md), [response Batch A](spec_semantics_phase1_batch_a_reflection_tg.md) and [response Batch B](spec_semantics_phase1_batch_b_structures_templates.md) as revised through `710b5035c765de3dab77615f26f66fd8b88f533a`. The review's m-10 performance concerns are carried forward, not claimed resolved.

## 1. Decision scope and authority

| Decision | Accepted direction | Supersession |
|---|---|---|
| C-Q1 | Explicit allowance and disclosure of extra mathematical assumptions for strict verification | B5 §12.4 pending assumption policy |
| C-Q2a | Standard dev, publish and release *verification* profiles; distinguish mathematics publication from software pre-release assurance; independent of compilation and ordinary/deployed execution settings | B5 §12.4 single publication profile and prior proposal to include optional_checks in release verification |
| C-Q2b | Strict independent evidence, including SAT; no exception for today's trusted BatSat search | B5 §§6–7, 12.4, completing policy rather than claiming implementation |
| C-Q2c | CaDiCaL 3.0 with LRAT as first candidate/target for evaluation; retain BatSat and benchmark alternatives before choosing production solver or format | B5 §6 unresolved candidate selection; not a frozen backend or wire format |
| C-Q3 | Classify top-level invariant conjuncts separately | B3 §6.4 and B3-Q2 only in the classification granularity |
| C-Q4 | Rename attached computation option mode to run | B5 §12.2 |
| C-Q5 | Require explicit run for attached ensures computations; no default | B5 §12.2 mandatory default; m-2 and M-7 item 7 |
| C-Q6a | Extend deterministic type/value Template reconstruction to Algorithm calls under the same static criteria as func/pred | B2 §10–11, response Batch B §5, Ch.18.2.7's func/pred-only scope |
| C-Q6b | Algorithm declaration actuals remain explicit and statically bound; measure burden before reconsidering | Retains B2-Q6, B3-Q6 and response Batch B |

The split suffixes above distinguish subdecisions of C-Q2 and C-Q6. All directions are agreed, but formal derivation, detailed grammar, configuration/tool contracts, benchmarks and independent re-review remain open. Earlier illustrative alternatives (including implicit mandatory run and mixing verification/runtime profile settings) do not override this record.

## 2. Verification policies and mathematical dependencies (M-5; C-Q1/C-Q2a/b)

### 2.1 Independent axes

Distinguish (a) the foundational theory (TG and admitted logical axioms/rules), (b) the declared foundational software/platform TCB including the Kernel and admitted GMP/MPFR/IEEE 754 primitive interfaces with their specified semantics, (c) the evidence method and its acceptance authority, (d) actual extra mathematical assumptions and unresolved proof obligations on which a claim depends, and (e) runtime/native provenance and safety/representation obligations. A locally checked derivation relative to an extra assumption does not prove the assumption. A proof_evidence toggle does not make a conditional theorem unconditional. No source modifier propagation: retain guarantee-specific transitive resolved dependencies and their paths.

Verification profiles specify pre-publication/pre-release proof admission criteria. They are independent of Cargo compilation/optimization profiles and ordinary execution policy. In particular, optional_checks is an ordinary-execution setting (default false), not a criterion or field of the standard verification profiles. Testing before release can enable optional checks, independently of proof verification; the deployed module's runtime configuration, selection mechanism, code generation and operational quality policy are outside this batch. Do not freeze a runtime profile schema or imply that proof checks execute inside an ordinary Rust application.

| Standard verification profile | dev | publish | release |
|---|---|---|---|
| Intended target | Development/research verification | Mathematical results selected for publication and their relevant dependencies | Algorithms, contracts and mathematical claims selected for software pre-release verification, and their relevant dependencies |
| proof_evidence minimum | false by default; may require true | true, cannot weaken | true, cannot weaken |
| Extra mathematical assumptions | Admitted with tracked dependencies | Only explicitly approved; disclose | Only explicitly approved; disclose |
| Actual unfinished obligations | Admitted with tracking in development | Reject if relied upon | Reject if relied upon |
| Ordinary execution settings | Independent | Independent | Independent |

The two strict profiles intentionally have the same initial proof/evidence and assumption admission policy. Their scope and purpose differ, permitting future separately reviewed software-specific verification requirements without conflating them with deployment or optimization. Release verification is not complete software quality assurance: native implementation correspondence and safety/effect/representation requirements, testing, integration, performance and other product obligations remain distinct. Passing a verification profile is not authorization to publish a paper, release a product, or claim unconditional correctness. Custom weaker profiles may be used but must not be reported as standard publish/release verification. Exact target selection, default profile selection, CLI syntax and manifest precedence are follow-up contracts.

### 2.2 Evidence versus additional assumptions

| Actual relied-upon source | dev default | standard publish/release |
|---|---|---|
| Established TG foundations and admitted foundational TCB | Admit under specified semantics | Admit under specified semantics |
| Trusted computation without independent acceptance evidence | Admit where otherwise permitted; track | Reject unless exact relied-on claim independently established |
| Unchecked external attestation | Admit where otherwise permitted; track | Reject unless exact relied-on claim independently established |
| Current BatSat search/re-search accepted on solver trust | Admit where otherwise permitted; track | Reject unless exact claim independently established |
| assumed theorem | Admit and track | Admit only with explicit allowance and disclosure |
| unsafe ensures | Admit and track per clause | Admit only with explicit allowance and disclosure |
| unsafe terminating | Admit and track per guarantee | Admit only with explicit allowance and disclosure |
| Additional assumed native mathematical correspondence/result relation | Admit and track when logically relied on | Admit only with explicit allowance and disclosure; safety/representation boundary still required |
| Actual unresolved draft/open obligation | Admit and track where otherwise allowed | Reject |
| Independent proof of exact claim with no unresolved extra dependencies | Admit | Admit |

An assumption allowance is not a waiver for missing evidence, draft/open obligations, or native safety. Do not reclassify a trusted computation, SAT answer or external attestation as an approved mathematical premise to circumvent strict evidence policy. Existing native safety, representation validity, effect/isolation, read/move and correspondence obligations remain in every profile; any admitted extra native mathematical guarantee remains explicitly conditional. Runtime-only provenance does not by itself introduce a mathematical assumption about a data generator. The conservative transitive closure of actual dependencies remains necessary, including typing, implicit registrations, contract/termination assumptions, checker helpers and inherited/imported evidence. If exact use cannot be isolated, keep a conservative superset. Do not indiscriminately require approval of unused imported declarations.

Assumptions may be allowed by the consuming verification authority through an explicit manifest allowlist. Default empty in strict profiles; an approval in a dependency's manifest does not automatically grant approval to the consumer. Resolve names to the exact admitted declaration/instance/contract guarantee or clause identity, not a broad library prefix or textual coincidence. The binding of an allowance to exact assumption semantics, dependency identity/version, change detection, workspace/consumer rules and diagnostics must be specified and tested before normative freeze. Keep conditional results and complete disclosed dependency paths visible in proof reports. The development default does not reject or warn solely for a deliberately admitted assumption.

Illustrative Cargo metadata arrangement (not a frozen TOML schema; names below are schematic):

```toml
[package.metadata.mizar]
proof_evidence = false
optional_checks = false

[package.metadata.mizar.profile.publish]
proof_evidence = true

[package.metadata.mizar.profile.publish.assumptions]
allow = ["number_theory::RiemannHypothesis"]

[package.metadata.mizar.profile.release]
proof_evidence = true

[package.metadata.mizar.profile.release.assumptions]
allow = ["native_math::gcd::ensures"]
```

Keep the two Boolean settings; do not introduce a third Boolean trust switch or a global opt-out from unfinished obligations in a strict profile. The allowlist controls deliberate mathematical assumptions, not independent evidence. proof_evidence is a minimum OR along actual applicable proof evidence requirements (local evidence:true, active package/workspace/consumer requirements). A false value cannot cancel true. optional_checks controls optional ordinary checks separately and is never an override of proof_evidence, mandatory return checks or proof-time evidence policy. Do not make optional_checks a qualification for passing publish/release. Any runtime configuration example beyond the base setting is deferred. The illustrative table names and identity syntax do not establish parse/admission behavior.

For the review's schematic bad() returning 0 with unsafe ensures 0 = 1: a valid exact execution trace can prove that permitted abstract return, not the assumed postcondition. A derivation of 0 = 1 using the unsafe premise is conditional; reject under a strict profile absent explicit approval of that specific assumption, and disclose it if deliberately approved. Independent proof of the exact relied-on mathematical proposition may eliminate the dependency; rerunning or replaying the producer cannot by itself do so. An admitted assumption remains an assumption, even if explicitly allowed; no claim that its consistency has been proved.

### 2.3 SAT evidence and migration (C-Q2b/c)

Current documented Kernel SAT re-search uses BatSat on trust; do not present it as independent UNSAT proof checking. During migration, ordinary development can retain this path. Under effective proof_evidence=true (including standard publish/release), it is not an exception to independent evidence: re-establish the exact claim via an admitted independent route or reject/report the unresolved dependency. Some workloads will therefore be unable to pass strict verification until an independent evidence path exists. Distinguish this from the designated foundational arithmetic/checker TCB. No silent downgrade.

Design target: the Kernel derives or validates the precise instantiated premises, negated goal, formula-to-CNF correspondence, variable mapping and polarity; independently accepts a sound witness of UNSAT for that exact CNF. The search engine and witness producer are outside the logical acceptance TCB conditional on integrity/isolation of the Kernel, inputs and evidence. SAT, unknown, timeout, invalid evidence or a proof of a different CNF do not establish the goal. Retain Batch 5 claim-specific evidence rules and do not trust a producer-supplied CNF without correspondence.

The agreed first evaluation candidate is CaDiCaL 3.0 with LRAT proof evidence. Varisat is a Rust alternative; BatSat is the current baseline. This is a candidate, not a frozen version, proof-file format, FFI mechanism or performance claim. Evaluate actual available pinned version, direct/converted LRAT support, Rust integration, licenses, proof checking costs and isolation. Use a solver-independent interface. First establish independent checking on self-contained CNFs; investigate incremental assumptions, learned-clause sharing, query scoping and incremental certificates only if needed and with a separate soundness contract. No trust in an LRAT translator's mathematical correctness if its complete output is independently checked against the exact input. Do not treat a C/C++ solver in the same address space as isolated merely because its logical answers are checked.

Suggested future engineering sequence (not task dispatch): separate SAT provider interface while retaining BatSat; specify and implement a small independent LRAT checker; compare CaDiCaL, Varisat and BatSat on actual Mizar-evo CNFs; adopt an independently checked evidence path and exclude SAT search from acceptance TCB; evaluate incremental proof support if worthwhile. Measure many small repeated goals as well as larger cases, end-to-end solving/FFI or IPC/startup cost, evidence production/size/checking, caching and peak memory. A solver or witness-generator failure is no proof. Do not require a particular solver or performance threshold for ordinary usage now.

Future research: TG formalization of LRAT soundness and a verified Algorithm implementation of a checker, with Rust/source-to-execution correspondence and independent bootstrap trust explicitly accounted for. Self-verification alone is not an independent proof of the Kernel. No SAT solver source/API audit, benchmark, backend replacement, format freeze or checker implementation was performed in this batch.

## 3. Finite-loop invariant boundaries (m-1; C-Q3)

Preserve the annotation prefix, finite range and collection progression, actual-index/element binding, processed ghost metadata, continue, break, return and fail rules from B3. Change only the dependency-classification granularity. Collect all invariant clauses and flatten their resolved top-level conjunctions (including a single clause containing a conjunction). Classify each conjunct from its resolved syntax and full type/context/implicit dependency closure. Do not distribute disjunctions, normalize arbitrary equivalent formulas to CNF, expand arbitrary predicates or invoke theorem search to eliminate an apparent dependency. A processed binding is boundary metadata, not the current element. A conjunct whose formation depends on the current iteration binding through a dependent guard/actual is not state-only merely because its printed formula omits the name.

* A state-only conjunct must hold at the initial finite-loop boundary, including an empty domain, and after each normal/continue advancement, including exhaustion. Its boundary-specific formation/application obligations must be justified without an invented current index or element.
* A current-iteration-dependent conjunct is required at every actual iteration entry. Establish it at the first actual entry and on each advancement to a next actual entry (for unordered finite sets, every permitted next element). Combine established state-only facts and actual-entry facts at that entry, under the ordinary formation and proof rules.
* At normal exhaustion, use the state-only boundary facts and justified projected last-body continuation, with the real progress metadata (processed = frozen set on complete set exhaustion). Do not use an entry invariant as a post-body fact or instantiate it on a fictitious sentinel. Empty domains have no current iteration binding.
* Break does not require restoration of the boundary conjunction or completed-domain equality; project justified facts for that actual path. Return/fail propagate as specified. No loop variable or processed binding escapes its scope.

Schematic example (assume n:Nat and admitted exact arithmetic):

```mizar
var cnt := 0;
for i = 1 to n do
  invariant cnt <= n;
  invariant i >= 1;
  invariant cnt = i - 1;
  cnt := cnt + 1;
end;
```

Writing the same three top-level conjuncts in one invariant clause has the same meaning. The first remains a boundary invariant when the other two are added; the latter hold at actual entry only. No new syntax, placement rule, iteration index or proof checkpoint. This replaces B3 §6.4's classification of the entire conjunction, including the earlier statement that mixed state-only components need not be exhaustion invariants. Recheck the VC and induction proof for the split, including dependent formation and empty domains. This is a design-level correction, not measured proof cost or executed acceptance tests.

## 4. Attached computation options (m-2; M-7 item 7; C-Q4/C-Q5)

Rename B5 §12.2 mode to run. Require an explicit run value whenever by computation is attached to a postcondition, including unsafe ensures. No default or implicit mandatory, no reintroduction of checkable, and no mode alias authorized. Standalone proof computations do not admit run. Preserve evidence:true/false as the proof-time independent-evidence minimum and the existing timeout/nest resource controls.

| Option | Values | Default / admission |
|---|---|---|
| run | mandatory, optional, certificate_only | No default; required only in attached postcondition recipes |
| evidence | true, false | false; ordinary and attached computation; stronger applicable requirements prevail |
| timeout | natural-number literal | 0 (unlimited under existing runner semantics) |
| nest | natural-number literal | 0 (unlimited under existing runner semantics) |

Schematic alternative clauses (not a single Algorithm):

```mizar
ensures Q;
ensures Q by computation(check_q(result), run: mandatory);
ensures Q by computation(check_q(result), run: optional);
ensures Q by computation(check_q(result), run: certificate_only);
unsafe ensures Q;
unsafe ensures Q by computation(check_q(result), run: optional);
unsafe ensures Q by computation(check_q(result), run: certificate_only);
```

| Form | General mathematical guarantee | Ordinary execution |
|---|---|---|
| ensures Q | Static proof | No attached check |
| ensures Q + run: mandatory | Sound required checker acceptance on every abstract normal return | Required |
| ensures Q + run: optional | Static proof | Controlled by optional_checks |
| ensures Q + run: certificate_only | Static proof | No return-boundary check |
| unsafe ensures Q | Explicit assumption | No attached check |
| unsafe ensures Q + run: optional | Explicit assumption | Controlled by optional_checks |
| unsafe ensures Q + run: certificate_only | Explicit assumption | No return-boundary check |

Reject unsafe ensures with run:mandatory, missing run on any attached computation, and any run in an ordinary computation justification. Options may be ordered freely within the existing option segment; reject duplicate or unknown keys, invalid values and invalid contexts statically. Use option-position contextual names rather than introducing new globally reserved keywords for run/values solely for this feature. Exact lexer/parser productions, option list separation from applications, keyword inventory and diagnostics remain coordinated rewrite obligations. These examples are source-like, not parser-tested.

Preserve B5's accepted top-level terminating Boolean checker and whole-clause acceptance rules, one candidate/result identity, admitted nested data calls, preconditions, no circular/future evidence, declaration-order mandatory then enabled optional checking, and no runtime check from certificate_only. Optional check failure does not refute Q or abstract E4; certificate rejection supplies no proof. Evidence can be shared if adequate for the exact claim and dependencies. In proof-time use any admitted route; run does not alter evidence strength. For terminating outer Algorithms, prove normal completion including every reached mandatory helper and successful checker acceptance for every permitted reached candidate under the admitted input/relational semantics. Checker termination or Q alone does not establish this. Give a targeted diagnostic explaining the difference and the changed static obligations when choosing optional/certificate_only. No new completeness assumption for checkers. Retain exact E5 and the prohibition on importing a partial certificate as whole-clause evidence.

## 5. Template inference and execution correspondence (m-8; C-Q6a/b)

Distinguish a **type/value Template actual of an Algorithm call** from an **Algorithm declaration used as a Template actual**. The latter is a static declaration identity with exact signature and required contract/termination compatibility, not a value whose declaration can be reconstructed from its signature. Multiple same-signature candidates can implement different operations. Keep explicit Algorithm declaration actuals, definition-time impl binding, no instantiation-time search/rebinding of impl, no inference via contract search and no proof-failure fallback. No new inference of logical func/pred declaration identities or theorem schema actuals.

Extend response Batch B §5's deterministic type/value reconstruction to Algorithm declarations and applications. A type or mathematical value formal may be hidden from the exposed interface when uniquely reconstructible by the same admitted declared-type/dependency paths of explicitly supplied arguments. When all required Template actuals are reconstructible type/value actuals, permit omitted entire bracket list by the corresponding func/pred criterion. Any Algorithm declaration actual remains explicit in the declared list; no arbitrary holes or silently shortened explicitly exposed list. Hidden actuals must be permitted at declaration, with a finite acyclic reconstruction plan. Infer from normalized declared types and retained resolved dependent-actual spines, not runtime values, widening/cluster search, logical facts, arbitrary unification, expected result type or contract proof success. Conflicting or unavailable deductions exclude the candidate under the existing static selection rule. Keep complete instance identity, explicit theorem schema interfaces and all admission obligations.

Illustrative design controls (exact Algorithm declaration grammar to reconcile; bodies/contracts omitted):

```mizar
let T be type;
algorithm reverse[T](s : Seq[T]) -> Seq[T]
:: reverse[Nat](s) and reverse(s) if s has declared type Seq[Nat].

let T be type;
let less be terminating algorithm(T,T) -> Boolean;
algorithm sort[less](s : Seq[T]) -> Seq[T]
:: sort[nat_less](s) if declaration admits hidden T via s's declared type.
```

A declaration exposing sort[T,less] still requires both explicit actuals when a list is supplied; do not interpret sort[nat_less] as a partial actual list for that declaration. A comparison contract is omitted in the schematic example; a signature alone proves no ordering laws, correctness or existence of a sorting result. Do not infer nat_less rather than nat_greater or any other operation. Actual declarations, including forwarded formals, retain exact signature, contract and termination proof obligations.

For runtime-needed recovered value dependencies, preserve frozen captured values and scope; do not repeat operand evaluation or evaluate a relational call to reconstruct a dependency. Preserve B3-Q6's evaluation order for explicit executable actuals and source operands, and Batch B's declared-type-directed storage conversion. Type reconstruction uses the supplied declared interface before storage conversion; the chosen declaration's parameters and result/storage slots receive actual normalized mathematical values, with complete dependent guards checked. Public requires/ensures, ghost assertions, exact transition and E5 evidence, attached checkers and native representation mappings refer to those actual bound values, not a pre-conversion subtype value. For impl, separately prove correspondence on its full registered mathematical domain, including original operands versus normalized Algorithm inputs/result. Complete actual vector and conversion transitions must be reflected in call graphs, recursion/SCC/termination, trust dependency closure, evidence/cache identity and Rust lowering; no late binding or hidden dynamic dispatch. This is a cross-batch correspondence obligation, not a new storage law.

Measure generic power, matrix/polynomial operations, sorting, graph operations and AST manipulations during standard-library development/MML migration: explicit operation actuals, call-site verbosity, wrappers, instance counts and instantiation/verification costs. Review whether additional operation-selection convenience is justified only after usage evidence. No new automatic trait/type-class search or runtime callable-object representation; the evaluation is not a restart gate.

## 6. Design acceptance controls (not executed)

| Scenario | Required disposition |
|---|---|
| Strict claim uses trusted computation/unchecked external response/BatSat only | Reject or independently establish exact claim; no downgrade |
| Strict locally checked theorem uses unlisted assumed theorem/unsafe clause | Reject with identity/path; independent evidence alone does not waive assumption policy |
| Exact allowed assumption used in strict publish or release | Conditional acceptance with disclosure if all other obligations hold |
| Dependency's manifest allows A; strict consumer does not | No automatic consumer allowance |
| Strict claim depends on actual draft/open proof hole | Reject even if named in allowlist |
| Unused assumed declaration in an imported package | No blanket assumption allowance required |
| proof_evidence:true or standard publish/release plus weaker source/package setting | Effective minimum remains true |
| Strict verification with optional_checks disabled | No rejection merely for that setting; mandatory semantics unchanged |
| Valid data-only producer plus independently verified mathematical certificate | No automatic dependency on producer's mathematical contract; preserve safety and exact checker evidence |
| Independently accepted Q but no evidence of producer's exact normal return | Do not infer E5 |
| Valid SAT witness for different CNF or wrong query/assumptions | Reject; exact authenticated correspondence required |
| Add i-dependent conjunct to state-only loop invariant | State-only boundary obligations unchanged; added actual-entry obligation |
| Single top-level conjunction versus repeated identical invariant clauses | Same conjunct classification/obligations |
| Empty finite loop / break / continue | No invented current binding; actual initial/advance/path-specific obligations |
| Attached recipe missing run or unsafe ensures with mandatory | Static reject |
| Standalone by computation with run or duplicate option | Static reject |
| terminating outer Algorithm with mandatory checker that can reject a reachable candidate | E4 obligation not discharged merely by checker termination |
| Optional checker enabled but rejects true Q | Runtime profile rejects result, not logical refutation |
| reverse(s) with uniquely recoverable T vs conflicting declared types | Admit static reconstruction or exclude candidate; no arbitrary widening |
| sort[less](s) under declared hidden T vs an explicit two-slot interface | Admit first when uniquely recoverable; reject wrong arity of second |
| Omitted Algorithm declaration actual, or type-matched but incompatible explicit actual | Reject; no impl search/proof-failure fallback |
| Sliced subtype input / captured value / exact trace | Verify actual normalized bindings, full dependent guards and storage/evidence correspondence |

## 7. Implementation Notes and Open Questions

Revision targets: Ch.1/2 terminology/keywords, Ch.16 proofs, Ch.18 Template interfaces, Ch.19 resolution, Ch.20 loop VCs and contract recipes, Ch.21 Kernel and SAT acceptance, Ch.22 diagnostics, Ch.23 profiles/native/evidence, Appendix A/B, examples, metadata and cross-links. Preserve Batch A's indexed meaning/raw syntax and Batch B's static/storage decisions. Reconcile old option names/defaults, B3 whole-conjunction rule and func/pred-only inference wording. Do not imply runtime profile syntax or arbitrary caller-side partial actual-list syntax.

Outstanding load-bearing work includes precise assumption authority/identity and reporting, strict consumer/cache acceptance (allow reuse keyed by relevant semantic dependencies and effective policy), independent SAT certificate contract/implementation and measurements, split invariant VC soundness and dependent formation, Algorithm Template elaboration/captured dependency and erasure/call/evidence correspondence, exact computation-option grammar and diagnostics. Preserve m-10 benchmark for syntax-valued claims and evidence cost. No external solver performance numbers, binding API support, benchmark results, parser acceptance, source-to-TG/Kernel soundness theorem or native conformance proof is established by this record.

M-5, m-1, m-2 and m-8 are addressed at the owner design-direction level; M-7 item 7 has option directions but requires exact normative grammar. The complete decision/authority index, resolution-plan supersessions (M-6), remaining M-7 items and cross-batch obligations are for response Batch D / relevant chapter rewrite as agreed. Combined independent Fable re-review of Batches A–D is required before merge or Phase 2. No normative EN/JA/EBNF, implementation, Formal repository, task/ledger/DAG, local tests/benchmarks, merge or restart changes are authorized here.
