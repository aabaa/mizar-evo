# Phase 1 — final design decision index (PR #24)

**Date:** 2026-12-10 (JST). **Status:** all owner design directions A–E agreed; final independent delta review pending. Not normative syntax/semantics, a verified soundness theorem, implementation status, or merge/restart authorization.

## 1. Authority

Begin here for Phase 2. Response A–E supersede conflicting earlier directions only in their stated scope. [Batch E](spec_semantics_phase1_batch_e_final_precision.md) is the final refinement of A–D; use it for the topics in the additional decision rows below. Retain nonconflicting B1–B5 and [P1–P7](spec_consistency_resolution_plan.md) decisions. Historical proposals, pending statuses, examples and handoffs remain rationale, not parallel current rules. Current EN/JA/EBNF is a migration baseline, not authority to implement superseded rules. Preserve the implementation hold. The prohibited legacy directions below must not be implemented or reinstated during migration. Section references in the links identify the authoritative sections of the target documents. Source-like examples are schematic unless separately tested. Any subsequent changed direction requires owner approval and updated pointers.

B1–B5 = original Phase 1 batches; A–E = response decision batches. C-1/M-1–M-7/m-1–m-11 are historical cross-reference IDs for the first response round, not earlier audit IDs. B4-D1/D2/D3 are aliases of B4 §16 owner decisions formerly called R1/R2/R3 (the actual reflection rules R1/R2/R3 retain their names).

## 2. Original 31 decisions

| ID | Final direction | Authority / supersession | Chapters; validation |
|---|---|---|---|
| B1-Q1 | Bounded T is structure-object type, not implicit Element/carrier/hidden value | [B1 §12](spec_semantics_phase1_batch1.md), [B §5](spec_semantics_phase1_batch_b_structures_templates.md); supersede B1 §9/11 Q1 | 3,18; bounds/guards/views |
| B1-Q2-1 | Uniform full type-guard comprehension; Element of empty set fallback not membership | [B1 §11](spec_semantics_phase1_batch1.md); withdraw §9 exception | 13,14; pinned MML, sethood |
| B1-Q2-2 | Same choice admission in proof/ghost; actual membership requires evidence; no executable choice | [B1 §11](spec_semantics_phase1_batch1.md), [D §2](spec_semantics_phase1_batch_d_final_review.md) | 13,17,20; witness |
| B1-Q3 | Inhabitation distinct from guarded quantification/sethood; actual certified expr witness | [B1 §11](spec_semantics_phase1_batch1.md), [A §16](spec_semantics_phase1_batch_a_reflection_tg.md), [D §2](spec_semantics_phase1_batch_d_final_review.md); exact sites now specified at direction level | 4,7,14,15,17,18,20; formation/guard |
| B1-Q4 | Fixed mathematical views; explicit forgetting distinct from same-value view; no set inheritance | [B §§2–4](spec_semantics_phase1_batch_b_structures_templates.md); overrides B1 §3/9/11 | 3,5,13,19,20; TG maps |
| B1-Q5 | Finite guarded Cluster matching and closure, no term generation or arbitrary ATP | [B1 §6](spec_semantics_phase1_batch1.md), [D §3](spec_semantics_phase1_batch_d_final_review.md); settles B2 §7 | 17,23; finite-key/matching proof |
| B2-Q1 | Explicit dependency-closed theorem schema formals; guarded closure of other values; no Algorithm schema actuals | [B2 §11](spec_semantics_phase1_batch2.md), [B §5](spec_semantics_phase1_batch_b_structures_templates.md) | 16,18; scope/citation |
| B2-Q2 | Bounded structure-object type, deterministic type/value reconstruction incl Algorithm | [B §5](spec_semantics_phase1_batch_b_structures_templates.md), [C §5](spec_semantics_phase1_batch_c_algorithm_trust.md); supersede B2 §10 narrow scope | 18–20; exact grammar/identity |
| B2-Q3 | Candidate-local static deduction failure; greatest viable root; no proof fallback | [B2 §10](spec_semantics_phase1_batch2.md), [B §6](spec_semantics_phase1_batch_b_structures_templates.md); replace whole-call error/older ranking | 18,19; comparison/ties |
| B2-Q4 | Same-view supported signed facts, exposed baseline under contradiction | [B2 §11](spec_semantics_phase1_batch2.md), [B §6](spec_semantics_phase1_batch_b_structures_templates.md), [D §5](spec_semantics_phase1_batch_d_final_review.md) | 17,19; diagnostics |
| B2-Q5 | Same-value logical variance/full-domain admission, explicit verified wrappers, no new implication search; exact Algorithm contracts | [B2 §10](spec_semantics_phase1_batch2.md), [B §7](spec_semantics_phase1_batch_b_structures_templates.md); replaces automatic reduct adapter | 18–20; guards |
| B2-Q6 | Static impl, synonym-like placement, bijective loci and source order, requires use obligation, no competing primitive/late rebinding | [B2 §11](spec_semantics_phase1_batch2.md), [B §3.4](spec_semantics_phase1_batch_b_structures_templates.md), [C §5](spec_semantics_phase1_batch_c_algorithm_trust.md) | 10–12,18–21; grammar/correspondence/SCC |
| B3-Q1 | Frozen declaration-time capture, actual normalized storage, field/tuple update | [B3 §12](spec_semantics_phase1_batch3.md), [B §3](spec_semantics_phase1_batch_b_structures_templates.md); overrides incompatible storage wording | 20,23; dependent guards/frame |
| B3-Q2 | Prefix invariant; conjunct-wise boundary/entry classification and actual exits | [B3 §12](spec_semantics_phase1_batch3.md), [C §3](spec_semantics_phase1_batch_c_algorithm_trust.md); replaces whole conjunction | 20,A; VCs |
| B3-Q3 | Admitted partial execution, no reachable fallthrough, mixed recursion restricted-domain proof | [B3 §§7,12](spec_semantics_phase1_batch3.md) | 20,21; induction |
| B3-Q4 | Ghost dependent refinements under erasure/independence; same storage semantics | [B3 §§8,12](spec_semantics_phase1_batch3.md), [B §3](spec_semantics_phase1_batch_b_structures_templates.md) | 20; erasure |
| B3-Q5 | One normalized candidate, static clauses, mandatory before optional, no circular/future evidence | [B3 §§7,12](spec_semantics_phase1_batch3.md), [C §§4–5](spec_semantics_phase1_batch_c_algorithm_trust.md); checkable obsolete | 20,21; E4/E5 |
| B3-Q6 | Value actuals incl captured runtime values, explicit evaluation order, type/value inference | [B3 §12](spec_semantics_phase1_batch3.md), [C §5](spec_semantics_phase1_batch_c_algorithm_trust.md) | 18,20; capture/calls |
| B4-Q2 | Structural identity separate from indexed meaning/context/valuation | [B4 §§16–17](spec_semantics_phase1_batch4.md), [A §16 (earlier sections: definitions/lemmas)](spec_semantics_phase1_batch_a_reflection_tg.md) | 13,20; indexed guard |
| B4-Q3 | Syntax data may escape without implicit rebinding/context transfer | [B4 §§16–17](spec_semantics_phase1_batch4.md), [A §16](spec_semantics_phase1_batch_a_reflection_tg.md) | 13,20; scope/UID |
| B4-Q5 | Raw vs semantic admission; actual typed witness and fixed/bound complete inputs | [A §16](spec_semantics_phase1_batch_a_reflection_tg.md), [D §2](spec_semantics_phase1_batch_d_final_review.md); revises old guard/witness | 3,17,20; non-vacuity |
| B4-Q6 | Restricted T1–T8, TG Eval and exact ordinary proof import, no unrestricted evaluator | [B4 §17](spec_semantics_phase1_batch4.md), [A §16 (earlier sections: definitions/lemmas)](spec_semantics_phase1_batch_a_reflection_tg.md), [C §4](spec_semantics_phase1_batch_c_algorithm_trust.md) | 13,20,21; conservativity |
| B4-D1 (old R1, revised Q1) | Inferred as expr semantic construction and expected raw/typed slots; no raw keyword | [B4 §§16–17](spec_semantics_phase1_batch4.md), [A §16.1](spec_semantics_phase1_batch_a_reflection_tg.md) | 13,20,A; roles |
| B4-D2 (old R2, revised Q1) | One-layer embedding only in semantic construction, ordinary syntax data, proof-only val | [A §16](spec_semantics_phase1_batch_a_reflection_tg.md), [D §4](spec_semantics_phase1_batch_d_final_review.md); mandatory val splice withdrawn | 13,20; mixed roles |
| B4-D3 (old R3, revised Q4) | Existing expr full value pattern, fresh/repeated capture, fixed root/instance head test | [B4 §§16–17](spec_semantics_phase1_batch4.md), [D §4](spec_semantics_phase1_batch_d_final_review.md) | 20; head/capture/Binder |
| B5-Q1 | Claim-specific whole-clause evidence; direct proof distinct from E5 | [B5 §12.1](spec_semantics_phase1_batch5.md), [C §§2,4](spec_semantics_phase1_batch_c_algorithm_trust.md) | 16,20,21; evidence |
| B5-Q2 | Unified by computation; explicit run, evidence minimum; no checkable/replay/certifies | [C §4](spec_semantics_phase1_batch_c_algorithm_trust.md); supersedes B5 §12.2 mode/default | 2,16,20,A; grammar/checker |
| B5-Q3 | Exact E5 and transitions; independently justified compact summaries | [B5 §12.1](spec_semantics_phase1_batch5.md), [C §5](spec_semantics_phase1_batch_c_algorithm_trust.md) | 20,21; correspondence |
| B5-Q4 | Adapter author owns representation/safety; caller satisfies math requires; no blanket runtime checks | [B5 §12.3](spec_semantics_phase1_batch5.md), [B §3](spec_semantics_phase1_batch_b_structures_templates.md), [C §2](spec_semantics_phase1_batch_c_algorithm_trust.md) | 20,23; native conformance |
| B5-Q5 | Two Booleans, strict verification profiles with assumption allowance, runtime independent | [C §2](spec_semantics_phase1_batch_c_algorithm_trust.md); supersedes B5 §12.4 and legacy switches | 21,23; policy/manifest/SAT |
| B5-Q6 | Separate execution/evidence reuse, contract-based SemVer; no result uniqueness | [B5 §12.1](spec_semantics_phase1_batch5.md), [C §2](spec_semantics_phase1_batch_c_algorithm_trust.md) | 23; cache/compatibility |

## 3. Response decisions

| ID | Accepted direction | Authority | Chapters; validation |
|---|---|---|---|
| A-D1 | TG-definable raw syntax, structural equality, no new reflection axioms | [A §16.5](spec_semantics_phase1_batch_a_reflection_tg.md) | 3,13,20; encoding |
| A-D2 | Fixed indexed Eval, compatible set-valued interpretations | [A §16 (earlier sections: definitions/lemmas)](spec_semantics_phase1_batch_a_reflection_tg.md) | 13,20; restriction/Eval |
| A-D3 | Indexed semantic guard, complete context/activation and non-vacuity | [A §16 (earlier sections: definitions/lemmas)](spec_semantics_phase1_batch_a_reflection_tg.md) | 13,20; M-2 proof |
| A-D4 | Bare expr raw, expr of T semantic, inferred as expr, unique raw heads, user helpers | [A §§16.1,16.3](spec_semantics_phase1_batch_a_reflection_tg.md), [D §4](spec_semantics_phase1_batch_d_final_review.md) | 13,20; grammar/role |
| A-D5 | Hidden complete semantic inputs, no explicit expr[T,I,G] syntax, library model operations | [A §16.2](spec_semantics_phase1_batch_a_reflection_tg.md) | 13,18,20; binding |
| A-D6 | Opaque fixed-formula restriction or checked concrete lowering, indexed proof-only val | [A §16 (earlier sections: definitions/lemmas)](spec_semantics_phase1_batch_a_reflection_tg.md) | 13,20,21; bridge |
| A-D7 | No mandatory runtime semantic graph/evaluation, checked erasure and reuse | [A §§15–16](spec_semantics_phase1_batch_a_reflection_tg.md), [D §6](spec_semantics_phase1_batch_d_final_review.md) | 20,23; cost/erasure |
| A-D8 | C-1 target TG correspondence, no ambient truth or circular assumptions | [A §§14,16.5](spec_semantics_phase1_batch_a_reflection_tg.md) | 13,20,21; C-1/M-2/M-3 re-review |
| B-D1 | Fixed edge views and proved identity | [B §2](spec_semantics_phase1_batch_b_structures_templates.md) | 3,5; TG map |
| B-D2 | Same-value ordinary implicit compatibility, explicit changing view | [B §2](spec_semantics_phase1_batch_b_structures_templates.md) | 3,5,13,19; paths |
| B-D3 | Storage-directed slicing, the T of x / x.T forgetting, be/being, no strict | [B §§2–3](spec_semantics_phase1_batch_b_structures_templates.md) | 4,5,13,20; value/grammar |
| B-D4 | Native representation preserves post-conversion value | [B §3.4](spec_semantics_phase1_batch_b_structures_templates.md), [C §5](spec_semantics_phase1_batch_c_algorithm_trust.md) | 20,23; trace/adapter |
| B-D5 | Remove set inheritance/from it | [B §4](spec_semantics_phase1_batch_b_structures_templates.md) | 5,7,13; library |
| B-D6 | Deterministic reconstructible type/value actuals incl Algorithm per C | [B §5](spec_semantics_phase1_batch_b_structures_templates.md), [C §5](spec_semantics_phase1_batch_c_algorithm_trust.md) | 18–20; reconstruction |
| B-D7 | Explicit theorem actuals and bound paths | [B §5](spec_semantics_phase1_batch_b_structures_templates.md) | 16,18; interface |
| B-D8 | Greatest viable root, individually justified comparisons and restricted ties | [B §6.1](spec_semantics_phase1_batch_b_structures_templates.md) | 19; comparison |
| B-D9 | Static/logical context separation and frozen occurrence resolution | [B §6.2](spec_semantics_phase1_batch_b_structures_templates.md) | 8,17,19; stability |
| B-D10 | assume application obligation; conservative logical actual/wrapper | [B §7](spec_semantics_phase1_batch_b_structures_templates.md) | 10,18,19; guards |
| B-Q1 | Same storage semantics for ghost | [B §3](spec_semantics_phase1_batch_b_structures_templates.md) | 20; erasure |
| B-Q2 | Recursive struct/Seq/Array/Tuple; explicit Set/Map conversions | [B §3.3](spec_semantics_phase1_batch_b_structures_templates.md) | 5,18,20; aggregate laws |
| C-Q1 | Extra assumptions explicitly allowed/disclosed | [C §2.2](spec_semantics_phase1_batch_c_algorithm_trust.md) | 21,23; identity/policy |
| C-Q2a | dev/publish/release verification separate from optimization and runtime | [C §2.1](spec_semantics_phase1_batch_c_algorithm_trust.md) | 23; profile scope |
| C-Q2b | Strict independent evidence incl SAT; no trusted BatSat exception | [C §2.3](spec_semantics_phase1_batch_c_algorithm_trust.md) | 21,23; checker |
| C-Q2c | CaDiCaL 3.0/LRAT first evaluation candidate, not frozen | [C §2.3](spec_semantics_phase1_batch_c_algorithm_trust.md) | 21; benchmark/format |
| C-Q3 | Conjunct-wise finite invariant | [C §3](spec_semantics_phase1_batch_c_algorithm_trust.md) | 20; VC |
| C-Q4 | Rename mode to run | [C §4](spec_semantics_phase1_batch_c_algorithm_trust.md) | 2,16,20,A; grammar |
| C-Q5 | Attached run explicit, no default | [C §4](spec_semantics_phase1_batch_c_algorithm_trust.md) | 20; diagnostics |
| C-Q6a | Algorithm type/value inference | [C §5](spec_semantics_phase1_batch_c_algorithm_trust.md) | 18,20; reconstruction |
| C-Q6b | Algorithm declaration actuals explicit; evaluate burden | [C §5](spec_semantics_phase1_batch_c_algorithm_trust.md) | 18,20; migration |
| D-Q1 | Authority index and supersession links | [D §1](spec_semantics_phase1_batch_d_final_review.md), [plan §9](spec_consistency_resolution_plan.md) | all; authority |
| D-Q2 | Inhabitation by position, retain let gate and actual expr witness | [D §2](spec_semantics_phase1_batch_d_final_review.md) | 4,7,14,15,17,18,20; formation |
| D-Q3a | Finite key universe reference, not materialization | [D §§3.2,3.4](spec_semantics_phase1_batch_d_final_review.md) | 17,23; finite-key lemma |
| D-Q3b | Naumowicz-inspired matching, consistent locus substitution | [D §§3.1,3.3](spec_semantics_phase1_batch_d_final_review.md) | 17,23; matching |
| D-Q3c | No generated subjects/actuals, only admitted matched sources | [D §§3.2–3.3](spec_semantics_phase1_batch_d_final_review.md) | 17,23; guards |
| D-Q3d | Reuse worklist/index; later source bridge reconciliation | [D §3.6](spec_semantics_phase1_batch_d_final_review.md) | 17,23; Tasks 274/275 |
| D-Q3e | Benign cycles duplicate facts; not proof/reduction cycles | [D §3.4](spec_semantics_phase1_batch_d_final_review.md) | 17,23; trace/fixed point |
| D-Q3f | Static/proof matching authority separate | [D §3.5](spec_semantics_phase1_batch_d_final_review.md) | 8,17,19,21; context |
| D-Q3g | Proof-time equality classes future evaluation, not restart gate | [D §§3.5,6](spec_semantics_phase1_batch_d_final_review.md) | 21,23; evidence/cost |
| D-Q4 | One-layer operand roles, nested/mixed static ambiguity | [D §4](spec_semantics_phase1_batch_d_final_review.md) | 13,20,A; role |
| D-Q5 | Static unique head, ignore same-root refinement only in fixed-head test | [D §4](spec_semantics_phase1_batch_d_final_review.md) | 20; structure/context |
| D-Q6 | Exposed baseline and separate local signed facts | [D §5](spec_semantics_phase1_batch_d_final_review.md) | 17,19; diagnostics |
| D-Q7 | Review, migration and benchmark plan | [D §§6–7](spec_semantics_phase1_batch_d_final_review.md), [plan §§5,8–9](spec_consistency_resolution_plan.md) | all; combined re-review |
| E-D1a | Complete semantic Template-family dependencies; deterministic sufficient I and declaration/capture G, no arbitrary local hypotheses | [E §1.1](spec_semantics_phase1_batch_e_final_precision.md); refine A-D2/D3/D5 | 3,13,18,20; formation/coverage |
| E-D1b | Signature-bound groups, declared extensions/common views distinct from exact Template inference; explicit generic mathematical parameters | [E §1.2](spec_semantics_phase1_batch_e_final_precision.md); refine A-D5/B-D6 | 13,18,20; interfaces |
| E-D1c | Ordinary TG definitions/proofs, no new Kernel rule; local Binder vs nonempty public witness; set-sized finite raw encoding | [E §1.3](spec_semantics_phase1_batch_e_final_precision.md); refine A-D1/D3/D6/D8 | 3,13,20,21; correspondence |
| E-D1d | Static construction roles, fixed signature/head resolution, staged Reflection validation | [E §1.4](spec_semantics_phase1_batch_e_final_precision.md); refine A-D4/D-Q4/D-Q5 | 13,20,A; grammar/controls |
| E-D2a | Normalized dependent bindings/results; proved selector normalization and fixed-point predicate; preserve implicit slicing, no reduct lvalue | [E §2.1](spec_semantics_phase1_batch_e_final_precision.md); refine B-D2/D3/D4 | 3–5,18–20,23; guards |
| E-D2b | Transparent type alias with local/Template forms; no value-name return-type shorthand | [E §2.2](spec_semantics_phase1_batch_e_final_precision.md); extends original design | 3,4,7,11,18–20,A; grammar/identity |
| E-D3 | Local exact-claim evidence versus strict dependency closure; no interim profile; exact assumption identity | [E §3](spec_semantics_phase1_batch_e_final_precision.md); refine C-Q1/Q2 | 16,20,21,23; policy |
| E-D4 | Occurrence-local finite episodes; dependency stratification, no reverse flow; authenticated substitution and safe greatest-root optimization | [E §4](spec_semantics_phase1_batch_e_final_precision.md); refine B-D8/D9/D-Q3 | 17,19,21; finite closure/trace |

## 4. Cross-cutting original plan decisions

| Subject | Retained invariant and controlling amendments |
|---|---|
| P1 | [B §§2–4,6–7](spec_semantics_phase1_batch_b_structures_templates.md), [D §§2–3,5](spec_semantics_phase1_batch_d_final_review.md): fixed views, no set inheritance, finite guarded static matching. |
| P2 | [B2 §§10–11](spec_semantics_phase1_batch2.md), [B §§5–7](spec_semantics_phase1_batch_b_structures_templates.md), [C §5](spec_semantics_phase1_batch_c_algorithm_trust.md): candidate-local deduction, explicit theorem/Algorithm declaration actuals. |
| P3 | [P3](spec_consistency_resolution_plan.md): no void/executable choice, left-to-right, initialized bindings, stable capture, Boolean/formula and finite progress; [B §3](spec_semantics_phase1_batch_b_structures_templates.md) storage and be/being, [C §§3,5](spec_semantics_phase1_batch_c_algorithm_trust.md). |
| P4 | [P4](spec_consistency_resolution_plan.md): ghost, decreasing, mixed recursion, remove source Snapshot/Claim; [B3 §§7–8,12](spec_semantics_phase1_batch3.md), [C §§3–4](spec_semantics_phase1_batch_c_algorithm_trust.md) normalize invariant/check semantics. |
| P5 | [A §16 (earlier sections: definitions/lemmas)](spec_semantics_phase1_batch_a_reflection_tg.md), [D §§2,4](spec_semantics_phase1_batch_d_final_review.md): raw/semantic, indexed Eval/proof import, no ambient truth or val_at. |
| P6 | [B5 §12](spec_semantics_phase1_batch5.md), [C §§2,4–5](spec_semantics_phase1_batch_c_algorithm_trust.md): exact E2/E4/E5, evidence vs assumptions and foundational TCB; no legacy options/switches. |
| P7 | [P7](spec_consistency_resolution_plan.md): Cargo roots, restricted impl (B2/B/C), diagnostic-only tools, contract SemVer, no general FFI. Retain unaffected decisions. |

## 5. Consolidated notation and definition references

These are mathematical metanotations, not new source syntax. Qualify overloaded letters by subject in normative text.

| Notation | Meaning; controlling definition |
|---|---|
| k, t, FV, UID | Raw structural code/tree, free variable identities and resolved unique IDs; [A §16](spec_semantics_phase1_batch_a_reflection_tg.md), [B4 §4](spec_semantics_phase1_batch4.md) |
| I, J, rho, G, Gamma | Set-coded interpretation and extension, valuation, compatible environment set, fixed context schema; [E §1](spec_semantics_phase1_batch_e_final_precision.md), [A §16](spec_semantics_phase1_batch_a_reflection_tg.md) |
| Eval, Typed, WF_supported | Evaluation relation, indexed guard, supported formation/scope conditions; A §16.2, E §1; exact definitions/lemmas remain validation obligations |
| tau, Adm, Req, InputOK | Fixed result-guard formula, context admission, dependency requirements and meaning-input applicability; A §§12–16 and B4 §4, read under E's complete indices |
| v_e, F_{p,B}, S_T, alpha_T | Edge view, path-specific forgetting, storage normalization, representation interpretation; [B §§2–3](spec_semantics_phase1_batch_b_structures_templates.md), E §2 |
| Normalized_T | Defined S_T and full T guard with S_T(x)=x; E §2.1 |
| E_episode, S_subjects, W_actuals, A_attrs, K_keys, F_0 | Cluster episode, finite admitted subjects/views, available actuals, active attributes, signed fact keys, initial facts; [D §3](spec_semantics_phase1_batch_d_final_review.md), E §4. These qualified names distinguish D's S/A/K from storage, batches and Template actuals. |
| K (Template example), T | Ordinary value actual (e.g. field) and static type formal, respectively; B §5; no implicit first-order quantification over type predicates |
| E2/E4/E5 | Algorithm partial correctness, universal normal return and exact particular-return evidence, respectively; B3/B5 and [C §§4–5](spec_semantics_phase1_batch_c_algorithm_trust.md), E §3 |

## 6. Superseded legacy directions — do not implement

- No opaque ambient-truth rule (old M3), unrestricted val/val_at or type guards leaking ambient truth; no unchecked Reflection admission or new Kernel reflection rule.
- No set inheritance/from it, public strict, dynamic descendant-preserving storage or detached reduct writes; ordinary declaration as T is superseded by be/being (retain mathematical reconsider and semantic as expr).
- No checkable/certifies or legacy attached mode/default/check/replay and three obsolete trust switches; use C/E's explicit run and two Boolean settings. No strict trusted-SAT exception.
- No earlier implicit carrier interpretation for bounded T, arbitrary proof-driven overload fallback, or value identifier as return-type shorthand. Keep static/proof separation and complete Template identities.

## 7. Validation and handoff

Retain the original X01–X72 inventory and F/L/I/C tracks in the audit and plan. A–E are owner design decisions, not verified closure. Exact TG/guard/definition correspondence, syntax and role rules, storage/selector/representation laws, finite Cluster admission and trace, VC/evidence/TCB boundaries, migration and performance remain staged validation obligations. The final independent delta review and owner approval precede merge or Phase 2; follow E §5 and the existing phase plan. No normative edits, tests or restart authorized.
