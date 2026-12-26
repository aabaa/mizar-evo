# Module: checker

> Canonical language: English. Japanese companion:
> [../ja/checker.md](../ja/checker.md).

## Purpose

The `checker` module owns phase-14 orchestration for kernel evidence. The
corrected normal path composes formula/substitution evidence parsing,
provenance validation, substitution checking, deterministic SAT encoding, and
trusted in-process SAT checking into one policy-independent kernel result.
Legacy normalized-certificate and resolution-replay orchestration is retained
only as task-22 migration/audit inventory. Task 29 gates that surface behind an
explicit audit policy so normal proof policy cannot accept it.

The module refines
[architecture 15](../../architecture/en/15.kernel_certificate_format.md)
"Imported Facts" and "Kernel Rejection Semantics",
[architecture 17](../../architecture/en/17.cluster_trace_format.md), and
[internal 04](../../internal/en/04.atp_portfolio_and_kernel_check_integration.md)
"Kernel Check Service".

## Post-Closeout Correction

The task-13 through task-22 checker is a legacy normalized-certificate
orchestrator centered on resolution replay. Architecture 15 now supersedes
that acceptance contract with formula/substitution evidence checked by a
trusted in-process Rust SAT checker. Tasks 23-29 in [todo.md](./todo.md)
replace the normal acceptance path and gate the legacy implemented surface as
migration/audit-only.

The corrected checker accepts only caller-supplied evidence: formula refs or
formulas, explicit substitutions, provenance bindings, and target/goal
binding. It derives instantiated formulas and the SAT problem internally, then
runs the trusted SAT checker over that deterministic problem. It must not
search for formulas, invent substitutions, try alternate encodings, minimize
premises, call ATP/SAT child processes, or fall back to inference outside the
evidence.

Legacy `ParsedCertificate` and `resolution_trace` inputs are therefore
migration/audit compatibility inputs only. Under normal proof policy they must
return an unsupported-evidence rejection rather than `Accepted`; audit mode may
replay them for inspection, but it must still return `Rejected` with an
`unsupported_certificate_format` audit record. The audit result may retain
checked import/substitution/resolution/cluster records for debugging, but it
must not populate trusted `final_goal`, trusted `used_axioms`, proof witnesses,
cache promotion, or artifact `kernel_verified` status. A legacy tautology
marker reported by resolution replay is audit data only; if such a marker is
named as the final goal, the checker rejects that input as
`kernel_rejection/invalid_sat_proof` at the final-goal location before it can
produce the successful-audit `unsupported_certificate_format` wrapper record.
In source, audit mode is explicit: `KernelCheckPolicy.allow_legacy_certificate_audit`
must be `true` for `check_kernel_certificate` / `check_kernel_batch` to run
the legacy checker. The default policy leaves this flag `false` and returns a
deterministic `unsupported_certificate_format` rejection at
`policy.allow_legacy_certificate_audit`.

## Bounded ordinary TG ordinals

`check_tg_finite_ordinals` checks the requested interface digest against the
immutable canonical TG provider and the fixed approved digest, then reconstructs
a fixed derived rule independently of Boolean. The sole Resolver API used is
`builtin_tg_interface`; its deterministic memoization supplies no caller proof
or source-admission authority. VC authenticates the source membership identity. Its sealed
`TgFiniteOrdinals` result supports only numeral spellings 0 and 1, their equality
and their ground membership queries. No caller formula, witness name, schema,
registration or additional premise is accepted; other numerals/indices refuse.

The private formula grammar and capture-checked substitution reconstruct the
partial replacement instance with relation not(x=x). Reflexivity and logical
normalization verify functionality and the empty image existential. Nonempty U
supplies its arbitrary domain; the image description has no free domain variable.
The exact existential description is required before extensionality proves
uniqueness and permits a fresh conservative name. Pairing at (0,0) supplies the
second existential and the same unique-description check admits 1. Distinct
names remain uninterpreted until a bounded propositional check derives 0 != 1
from empty(0), member(0,1) and equality predicate congruence. Ground queries then
instantiate the checked descriptions; 1 not in 1 uses that proved distinctness.
Quantifier normalization uses the approved nonempty domain. This private recipe
is not a general FOL evidence format and does not alter SAT/legacy acceptance.
It supplies no Boolean guard, source admission, automatic set typing, executable
representation or Proof policy status. Those dependencies remain with consumers.

## Bounded Boolean normal return

`check_boolean_algorithm` conditionally checks one terminating Boolean identity
against its actual rebuilt CFG and the admitted mode interpretation. It requires
the exact rendered mode predicate and both complete guards (nominal mode and x=0 or x=1),
a distinct mandatory result, sole postcondition result=input and no other
contracts. Only a single value Return or one equality If with two value Returns
is admitted; unsupported graphs, Pick, void, fallthrough and failure refuse.
The two cases exhaust the input guard. Each condition has one justified successor;
every path progresses from the real entry to a maximal Return, independently of
E2. That same returned ordinal has the result guard and satisfies the
postcondition. No general E1, function symbol, uniqueness premise or E5 follows.
VC derives that predicate from the actual sealed Mode identity and owns
conservative source-definition admission and original source/Core/CFG/obligation association. The unchanged P6 object rules require an immutable
parameter and sole value Return; they do not justify Boolean or branch behavior.
Structural CFG void transport remains outside this admission rule.

The state extension is owned by [finite computation](computation.md): it admits
initialized complete-guard Boolean locals, writes, nested branches, repeated
requires/plain ensures and semantic failure. Before scalar transitions it checks
a fixed TG Pair/extensionality derivation using the existing finite-record rule
and checked 0/1 witnesses: all four Kuratowski encodings have distinct unique
decompositions; two-key records project their declared components; each Boolean
replacement preserves its sibling and complete guards. VC authenticates the
source constructor/owning-field order and exact scalarization, including frozen
tuple captures. No host tuple interpretation or new axiom supplies a premise.
`boolean_profile` and `check_boolean_algorithm` retain these identity restrictions.
[Computation](computation.md) owns exact checked-clause returns.

## Bounded Var/sole-Return Local Validation

`check_sole_return_var(core, algorithm, environment)` is a separate conditional
operational validator, outside `check_kernel_evidence`. It consumes existing
Core and a slice of `(CoreVarId, CoreFormulaId, T)` tuples. The caller premises
that each opaque value has the named binder's type in this Core environment
and is initialized; matching guard IDs checks association, not semantic typing.
There is no runtime-value grammar, type inference or evidence manufacture.

Require exactly one parameter with role `parameter`, a distinct guarded result
with role `result`, and one owned `Return(Some(term))` whose term is exactly
`Var(parameter.var)`. Both guards must resolve; the sole environment entry must
match the parameter and its guard. Reject absent algorithms, missing guards,
aliasing, error nodes/diagnostics, ghost effects, other roles, non-Var returns,
void returns, missing/duplicate/extra bindings and any additional executable
statement. Parameters are immutable and initialized by language definition
([§20.1.2](../../../spec/en/20.algorithm_and_verification.md#2012-parameters-and-return-type));
local mutable, ghost or uninitialized variables cannot replace them.

Success returns only `(statement_id, term_id, &T)`: Var retrieves this arbitrary
input unchanged and the sole Return exits with it
([§20.2.6](../../../spec/en/20.algorithm_and_verification.md#2026-jump-statements-return-break-continue-fail)).
This local derivation is conditional on the environment premises. It neither
checks result typing/contracts nor authenticates source, CFG, VC identity or
currentness. The VC [handoff boundary](../../mizar-vc/en/kernel_evidence_handoff.md#formula-projection)
remains unchanged. No Formula variant, evidence bytes, Kernel acceptance,
original E4 proof, existential introduction, Proof adoption, status promotion,
symbol introduction, publication or acceptance/coverage credit follows.

## Symbolic Instantiated AlgorithmReturns Child

`check_instantiated_algorithm_returns(core, target, witness, context)` checks only
`returns(a,a)` under the sole original `object(a)` Core assumption. The tuple
projects algorithm, flow, statement and input/result `(var, definition)` pairs.
Require both values to be the immutable parameter without a local definition,
the actual witness `Var(a)`, its sole owned Return, valid roles/guards and no
errors, diagnostics or ghost effects. The context must equal the parameter guard
and resolve to `object(a)`. Before rebuilding shared Core CFG, iteratively refuse
term and formula-reference cycles across all Core, including quantifier bodies
and binder type guards. Also refuse statement-containment cycles through If
then/else bodies, While bodies and Match arms; preserve acyclic sharing. For*
metadata and legitimate CFG backedges are excluded. General malformed-Core
and cycle safety remain deferred. Match the algorithm-to-flow map and flow owner. Return a boolean; no opaque runtime value supplies a premise.
VC owns [original relation/context authentication](../../mizar-vc/en/generator.md#e4-checked-instantiated-child).
This child check supplies no original E4 existential introduction, semantic
environment association, Proof identity/policy binding/adoption or broader credit.

## Bounded Original E1 Typing

`check_algorithm_return_typing(core, target, binder, conclusion, context)` checks
`forall r. returns(a,r) implies object(r)` under the original `object(a)` guard.
Require result `(binder,None)`, distinct from input, and matching atomic object
conclusion. Both Core guards must be object predicates on their own variables.
Reuse the symbolic child's exact immutable-parameter/sole-Return profile and CFG
validation; typing follows from returning that parameter (§20.1.2, §20.2.6),
independently of E4 existence. VC authenticates the [original descriptor](../../mizar-vc/en/generator.md#original-e1-typing-descriptor).
The boolean API remains unchanged. `check_algorithm_return_typing_schema` takes identical inputs and invokes that check; return `Some(1_u16)` only on success, otherwise `None`. This is the Kernel-owned typing rule schema. No opaque value/environment interpretation, native evidence,
Proof identity/policy/adoption, single-valuedness or broader credit follows from this API; Proof owns the separate [typing request association](../../mizar-proof/en/status.md#original-e1-typing-request-identity-association).

## Bounded Unary Caller E1 Typing

`check_unary_caller_return_typing(core, request, callee_flow, target, binder, conclusion, context)` returns a boolean for `forall r. returns_caller(actual,r) implies object(r)` under only the original caller object guard. It reuses unchanged unary-child validation for both exact sole bodies, guards, request/slot joins, fresh binder and global cycle checks, then matches the rebuilt caller CFG/Return and exact binder/object conclusion.
Every child return is its immutable formal instantiated by the actual parameter; the caller returns exactly that child's result (§20.1.2, §20.2.6). This fixes the type of every returned result independently of E4 existence. No returns/requires/ensures/equality premise is installed. The callee flow is checked locally; source authentication remains VC-owned. No evidence holder, Proof authority, single-valuedness or later acceptance credit follows. The direct-return rule is unchanged.
`check_unary_caller_return_typing_schema` takes the identical inputs and calls that unchanged boolean rule once; only success returns Kernel-owned `Some(1_u16)`, otherwise `None`. The scalar reports the checked rule schema without Proof schema association, policy eligibility or native adoption.

## Bounded Unary Caller E2 Postcondition

`check_unary_caller_return_postcondition(core, request, callee_flow, target, binder, conclusion, context)` checks `forall r. returns_caller(actual,r) implies r=actual` under only the original caller object guard. Require the ordered equality `[target.result, target.input]` and reuse unchanged caller typing validation for exact bodies, request/slot/Apply joins, definition-free values, fresh binder, guards, cycle safety and caller CFG/Return matching.
Every child return is its immutable formal instantiated by the actual, and the caller returns exactly that result (§20.1.2, §20.2.6, §20.13.1 E2). Structural validation establishes equality for every returned result without assuming typing evidence, E4 existence, ensures or a function equation. Retained contract clauses are not interpreted or used as premises. The boolean supplies no source authentication, VC facade, schema reporting/storage, Proof authority or later acceptance credit.

`check_unary_caller_return_postcondition_schema` takes the identical inputs and calls that unchanged boolean once; only success returns Kernel-owned `Some(1_u16)`, otherwise `None`. This scalar grants no storage or later authority.

## Bounded Unary Caller E1 Single-Valuedness

`check_unary_caller_return_single_valuedness(core, request, callee_flow, targets, binders, conclusion, context)` checks two exact caller relations with common caller/CFG/Return/actual input, distinct globally fresh result binders, definition-free results and ordered equality under only the original caller object guard. Each binder passes unchanged unary-child body/guard/slot/Apply and cycle validation before caller CFG matching.
Both executions return the same immutable actual through the child (§20.1.2, §20.2.6); typing and E4 existence are not premises. Source authentication remains VC-owned. No Proof authority or later acceptance follows.
`check_unary_caller_return_single_valuedness_schema` invokes the unchanged boolean rule once on identical inputs and returns Kernel-owned `Some(1_u16)` only on success, otherwise `None`. The scalar reports only this checked schema and grants no Proof association, policy eligibility or native adoption.

## Bounded Original E1 Single-Valuedness

`check_algorithm_return_single_valuedness(core, targets, binders, conclusion, context)`
checks `forall r,s. (returns(a,r) & returns(a,s)) implies r=s` under `object(a)`.
Require distinct result binders, each different from input, definition-free results,
matching ordered equality and common algorithm/CFG/statement/input. The sole input
guard makes those binders capture-free. Reuse the exact immutable-parameter/sole-Return
profile and rebuilt CFG validation: both executions return the same parameter
(§20.1.2, §20.2.6), independently of typing, ensures or E4 existence.
VC authenticates the [original descriptor](../../mizar-vc/en/generator.md#original-e1-single-valuedness-descriptor).
The boolean API remains unchanged. `check_algorithm_return_single_valuedness_schema` takes identical inputs and invokes that check; return the Kernel-owned rule schema `Some(1_u16)` only on success, otherwise `None`. No native typing prerequisite, evidence, Proof association/policy/adoption, symbols or credit follows from this API; Proof owns the separate [single-valuedness request association](../../mizar-proof/en/status.md#original-e1-single-valuedness-request-identity-association).

## Original AlgorithmReturns Existential

`check_algorithm_returns_existential(core, target, binder, witness, context)`
checks the original `exists r. returns(a,r)` using the same borrowed relation tuple.
Require result `(binder,None)` and a binder distinct from input; replace only
result with input and invoke the child rule in the same call. That rule checks
the actual `Var(a)` witness, sole `object(a)` context and complete CFG association,
so distinctness also excludes the binder from context free variables. This is
bounded capture-free existential introduction under
[§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding).
VC [authenticates the original body/binder/context](../../mizar-vc/en/generator.md#e4-checked-original-existential).
The boolean API remains unchanged. `check_algorithm_returns_existential_result`
invokes that exact rule in its producing call; only success constructs the opaque
`AlgorithmReturnsExistentialCheck`. Private fields retain the immutable Core,
original relation tuple (including the binder in its result), witness and sole
context; `core()`, `target()`, `witness()` and `context()` expose only those inputs.
`checker_schema_version()` reports Kernel-owned schema `1` of this positive original-existential rule; it supplies no policy eligibility or adoption.
Proof owns bounded [current-policy consumption](../../mizar-proof/en/status.md#original-e4-current-policy-consumption) and [native original-E4 adoption](../../mizar-proof/en/status.md#native-original-e4-adoption).
Semantic environment association, separate E1 duties and broader bodies remain deferred.
No evidence, acceptance, status, symbol, publication or broader credit follows.

## Unary Child Existential Instantiation

`check_unary_child_returns_existential_result(core, request, target, binder, witness, context)` checks the bounded caller-input instance `exists r. returns_child(actual,r)`. It invokes the unchanged formal existential rule in the same call, retaining sole-Return semantics and rebuilt CFG/cycle validation, then checks the exact request/caller Apply/Return, formal/actual/result slots, atomic object guard transport and actual witness. The definition-free target uses the original callee/flow/Return, actual input and fresh result binder; its only context is the original caller object guard. Atomic guards and a fresh binder make the substitution capture-free.

Only success constructs the existing `AlgorithmReturnsExistentialCheck`, borrowing Core and retaining that instantiated target, actual witness and caller guard. VC owns [fresh source and whole-request authentication](../../mizar-vc/en/generator.md#bounded-unary-child-existential). This rule changes neither the old formal rule nor Proof identity/policy/adoption; caller E4 acceptance, broader substitution and general malformed-Core safety remain deferred.

## Bounded Unary Caller Operational Composition

`check_unary_caller_returns_existential_result(core, request, target, child, context)` requires pointer-identical Core child evidence and rechecks its target/witness/context with the unchanged unary child rule before rebuilding CFG. Require the original caller flow/sole Return, the child's definition-free actual input/fresh result binder and identical sole caller guard. The child rule fixes the original Return→Apply→callee/actual and formal/result-slot joins; operationally the caller returns the child's checked actual witness.
Only success constructs the existing `AlgorithmReturnsExistentialCheck` with the caller target, actual witness and guard. VC owns [whole-source/request authentication](../../mizar-vc/en/generator.md#bounded-unary-caller-e4-descriptor). Existing existential schema applies; Proof caller identity/policy/adoption, E1/E2 and whole acceptance remain separate. No generic evidence/status/publication, complete footprint or broader-profile authority follows.

## Bounded E1-inhabitation Witness Introduction

`check_object_inhabitation_witness(core, target, witness, child, context)` checks
only `exists r. object(r)` under one original typed-input assumption. The borrowed
`target` tuple supplies the existential binder, atomic body variable and type name;
VC authenticates its projection from the original generated existential. Require
body variable = binder, type `object`, a variable witness distinct from
the binder, and exactly one context formula. Resolve both the child and context
as `object` predicates on the witness variable: this checks the child by the
assumption rule, its target type guard and atomic capture-free substitution,
then existential introduction ([§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding)).
Missing, unsupported or mismatched inputs return false; success is only a local
checked rule, outside `check_kernel_evidence`, with no evidence or acceptance.
VC owns original-request/context association; generic/broader Proof binding and
adoption remain deferred; [bounded native E1 inhabitation adoption](../../mizar-proof/en/status.md#native-e1-inhabitation-adoption) is separate. No generic Formula/wire extension, E4 interpretation, operational
premise, status change, symbol or publication is supplied.

`check_object_inhabitation_result` checks the same rule in its producing call and
returns an opaque `ObjectInhabitationCheck` only on success. Private fields retain
an immutable Core borrow, the original existential binder and sole context formula;
`core()`, `binder()` and `context()` expose that checked target/context. The type
encodes the fixed conclusion `exists r.object(r)` and Kernel rule origin. It has no
caller target hash, generic Accepted state, axioms, SAT report or proof-policy
meaning. VC retains original-request/witness association. The bool API remains available.

`ObjectInhabitationCheck::checker_schema_version()` reports the Kernel-owned schema of this positive rule. Proof owns the implemented [bounded native E1 result consumption](../../mizar-proof/en/status.md#bounded-native-e1-result-consumption), comparing that schema with the actual current policy rather than stamping a requested version.

## Trust Statement

This module is trusted kernel code. It may accept a proof only after all
required evidence has been replayed or checked from explicit immutable inputs.

The module must not perform proof search, ATP search, premise selection,
overload resolution, cluster search, registration activation, implicit
coercion insertion, fallback inference, source loading, cache lookup, artifact
lookup, wall-clock or random-state reads, unordered iteration, or hidden reads
of mutable compiler-global state. SAT activity is limited to deterministic
checking of the kernel-built problem through the trusted in-process SAT
checker selected by the dependency audit. Backend-reported success,
backend-reported used axioms, resolver output, cache hits, artifact metadata,
or policy permission never replace kernel checking.

Task 20 audited the legacy trust boundary as including no SAT solving. Tasks
23-29 replace that with the stricter distinction between prohibited proof
search and permitted trusted SAT checking over supplied evidence. The boundary
continues to include no proof search, no ATP search or backend invocation, no
premise selection, no overload resolution, no cluster search, no implicit
coercion insertion, no fallback inference, no acceptance from backend-reported
success alone, no source loading, no cache lookup, no artifact lookup, no
wall-clock or random-state reads, no unordered iteration dependence, and no
hidden reads of mutable compiler-global state.

## Owned Behavior

The module owns:

- checking corrected formula/substitution evidence through `formula_evidence`,
  `sat_encoding`, and `sat_checker`;
- extracting trusted `used_axioms` only from accepted formula evidence whose
  provenance binds to accepted imported axiom/theorem formulas;
- retaining the task-22 `ParsedCertificate` / `resolution_trace` orchestration
  only as legacy migration/audit surface behind
  `allow_legacy_certificate_audit`;
- validating legacy certificate target, profile, imported facts, substitutions,
  cluster/reduction traces, derived facts, and final goal only when the checker
  explicitly runs in that migration/audit surface;
- returning deterministic rejected results for unsupported legacy evidence
  under normal proof policy.

The module does not own:

- certificate byte parsing;
- clause normalization internals;
- MiniSAT resolution replay internals;
- substitution, alpha, freshness, or free-variable replay internals;
- cluster or reduction search;
- source-derived certificate production;
- proof-policy projection, witness publication, cache reuse, or artifact
  emission;
- choosing among multiple backend candidates.
- ATP translation, backend proof-method parsing, or backend log trust.

## Registration SAT preparation

`prepare_registration_sat` shares the normal target, polarity, context, import and encoding checks up to the SAT boundary. It requires a v2 proof obligation with generated premises only, complete generated context rows and no imports. The [source owner](../../mizar-proof/en/status.md#registration-refutations) authenticates their content. The immutable encoding carries no acceptance by itself. Only the normal service invokes BatSat.

## Corrected Input And Context

The post-closeout normal input is:

```text
KernelEvidenceCheckInput
  target_vc_fingerprint
  evidence: ParsedKernelEvidence
  formula_context: FormulaEvidenceContext?
  check_kind: KernelEvidenceCheckKind
  policy: KernelCheckPolicy
  limits: KernelEvidenceCheckLimits

KernelEvidenceCheckKind
  ProofObligation -> requires AssertFalseForRefutation
  ConsistencyCheck -> requires AssertTrueForConsistency

FormulaEvidenceContext
  provenance_fingerprint
  imported_axioms: sorted FormulaImportedFactEvidence
  imported_theorems: sorted FormulaImportedFactEvidence
  context_identity?: KernelContextIdentityPayload

KernelContextIdentityPayload
  schema_version = 1
  target_vc
  canonical_handoff_hash
  context_identity_hash
  entries: sorted KernelContextIdentityEntry

KernelContextIdentityEntry
  source: local_hypothesis | cited_premise | generated_vc_fact
  formula_id
  formula_fingerprint
  producer_formula_ref

FormulaImportedFactEvidence
  imported_fact_id
  package_id
  module_path
  exported_item_id
  statement_fingerprint
  accepted_proof_status

KernelEvidenceCheckLimits
  formula_context
  sat_encoding
  sat_checker
  max_pipeline_steps
  max_report_records

KernelCheckPolicy
  imported_fact_policy
  allow_legacy_certificate_audit = false for normal proof policy
```

`check_kernel_evidence_with_schema` takes the same input and calls
`check_kernel_evidence` once, returning its unchanged result with `Some(1_u16)`
only for `Accepted`, otherwise `None`. This Kernel-owned normal-check rule
schema is independent of evidence wire/profile and requested-policy versions.
It grants no whole-body/Core association, Proof policy eligibility, E2 adoption
or aggregate acceptance; the existing result type and APIs remain unchanged.

`kernel_evidence` is the schema from `formula_evidence.md`. The parser
validates the evidence profile before service handoff; the checker validates
target/context binding, final-goal polarity against `check_kind`, non-imported
source context identity, formula provenance, imported formula identity and
proof status, explicit substitutions, deterministic SAT encoding, and trusted
SAT checker UNSAT.
Polarity mismatches reject as `certificate_rejection/context_mismatch` at
`final_goal.polarity` before imported formula context lookup or SAT encoding.
`FormulaEvidenceContext` is immutable caller-supplied context; missing,
ambiguous, identity-mismatched, or too-weak imported formula status rejects
fail-closed before acceptance. Task 31 also requires a context identity payload
before any local-hypothesis, cited-premise, or generated-VC-fact formula entry
can reach SAT encoding. The canonical handoff hash in that payload is the
opaque `mizar-vc` formula-envelope handoff hash. The checker recomputes the
task-28 `context_identity_hash()` from the architecture-15 line grammar and
matches formula entries to rows by source class/id, formula id, and formula
fingerprint. Producer formula refs remain part of the recomputed hash payload.
The checker rejects target, hash, row, and duplicate-row mismatches as
`kernel_rejection/missing_provenance`. Caller-supplied instantiated formulas,
SAT clauses, backend proof methods, resolution traces, SMT proof objects,
backend logs, and backend-reported used axioms are ignored or rejected as
untrusted acceptance material.

The legacy `KernelCheckInput` below remains a task-22 source inventory item.
Task 29 gates it behind `KernelCheckPolicy.allow_legacy_certificate_audit`, so
default policy rejects it before any legacy replay or imported-fact checking;
task 29 re-audits that migration-only surface before crate closeout.

## Input And Context

Task 13 specifies the check-service contract; tasks 14-16 implement it in
slices.

```text
KernelCheckInput
  target_vc_fingerprint
  parsed_certificate
  imported_fact_context
  substitution_context
  cluster_trace_context
  requested_cluster_trace_steps
  checker_policy
    imported_fact_policy
    allow_legacy_certificate_audit
  checker_limits

ImportedFactContext
  imported_axioms: sorted map imported_fact_id -> ImportedFactEvidence
  imported_theorems: sorted map imported_fact_id -> ImportedFactEvidence
  provenance_fingerprint

ImportedFactEvidence
  imported_fact_id
  package_id
  module_path
  exported_item_id
  statement_fingerprint
  accepted_proof_status
  normalized_clause_fingerprint
  clause

ClusterTraceContext
  cluster_steps: sorted map cluster_trace_step_id -> ClusterStepEvidence
  reduction_steps: sorted map reduction_step_id -> ReductionStepEvidence
  provenance_fingerprint

CheckedFactContext
  imported_axioms: sorted imported_fact_id set
  imported_theorems: sorted imported_fact_id set
  generated_clauses: sorted generated_clause_id set

CheckedFactRef
  imported_axiom(imported_fact_id)
  imported_theorem(imported_fact_id)
  generated_clause(generated_clause_id)
  trace_step(cluster_or_reduction_step_id)

CheckerPolicy
  imported_fact_policy: ImportedFactPolicy

ImportedFactPolicy
  allow_externally_attested_imports
```

Concrete Rust types may use sorted vectors instead of maps, as long as
constructors reject over-budget context entry counts before sorting,
canonicalize input order within that bound, or reject duplicate ids
deterministically before replay. Context entries are validated at first use in
certificate order; unused context entries are ignored after the bounded
constructor succeeds.

`ImportedFactEvidence` is caller-supplied immutable evidence. It is not
queried from a resolver, checker, ATP backend, cache, artifact, package index,
or global compiler table. Missing imported-fact context or provenance is
`missing_provenance`. A parsed imported fact whose evidence is absent,
identity-mismatched, fingerprint-mismatched, or accepted only under a weaker
status than `RequiredProofStatus` requires is `unresolved_symbol`.

`ImportedFactEvidence.clause` is the normalized clause made available to
resolution replay. It must validate against the parsed certificate's kernel
profile, symbol manifest, variable manifest, and checker limits before it is
passed into `resolution_trace`. The checker must recompute the canonical
fingerprint of the normalized clause under the parsed certificate's clause
profile. Task 14 supports only clause fingerprint algorithm id `1`, defined as
the exact `Clause::canonical_hash_input()` bytes with no cryptographic digest
step. Other normalized-clause fingerprint algorithm ids fail closed as
`unresolved_symbol` for the imported fact until a documented digest registry is
added. The recomputed fingerprint must equal `normalized_clause_fingerprint`,
and both it and the evidence `statement_fingerprint` must equal the parsed
`ImportedFactRef.statement_fingerprint`. Clause shape or profile mismatch in
the provided immutable evidence is `missing_provenance`; unsupported
fingerprint algorithm, imported identity, clause-content fingerprint, or
proof-status mismatch is `unresolved_symbol`.

There is no caller-supplied `imported_clause_context` in `KernelCheckInput`.
The only imported-clause context passed to `resolution_trace` is the
checker-owned context constructed from imported facts that passed identity,
fingerprint, proof-status, and clause-validation checks. This prevents
unchecked clauses from bypassing imported-fact validation.

`cluster_trace_context` remains an explicit evidence input. Task 15 implements
bounded replay of requested cluster/reduction trace ids by checking explicit
dependencies and normalized commitments. Producer-side generation of richer
active-rule payloads remains `external_dependency_gap`/`deferred`; missing or
unsupported payload evidence is rejected rather than accepted by a placeholder.

Cluster and reduction evidence records must carry the replay fields from
architecture 17:

```text
ClusterStepEvidence
  cluster_trace_step_id
  source_type
  applied_cluster
  generated_attribute
  generated_type
  dependency
  generated_fact_fingerprint

ReductionStepEvidence
  reduction_step_id
  applied_reduction
  rule_fqn
  enclosing_term_before
  redex_path
  source_redex
  target_term
  substitution
  required_guard_ids
  discharged_guards
  rule_view
  selection_key
  strategy_audit_key
  result_fingerprint

GuardEvidence
  guard_id
  source_fact_ref
  checked_dependency_ref
```

Strategy-audit fields such as `enclosing_term_before`, `redex_path`,
`rule_view`, and `selection_key` are checked as bounded recorded evidence and
bound to normalized commitments. Task 15 does not search for an alternate redex
or rule, and it does not infer missing active-rule data from registrations.

Task 15 treats `generated_fact_fingerprint`, `strategy_audit_key`, and
`result_fingerprint` as normalized replay commitments. They are not backend
assertions: the kernel recomputes deterministic canonical bytes from the
recorded step fields and rejects mismatches as `invalid_cluster_trace`.
`strategy_audit_key` is recomputed from `enclosing_term_before`, `redex_path`,
`rule_view`, and `selection_key`. Unsupported upstream trace payload production
remains an `external_dependency_gap`; runtime behavior must stay fail-closed.

Cluster and reduction step ids share one global ordered trace namespace.
`cluster_steps` and `reduction_steps` may be stored in separate sorted vectors
for type safety, but their ids must not overlap. A trace step may depend only
on imported/generated base facts or on a trace step with a strictly smaller id
that has already been replayed. Current-step and future-step dependencies are
`invalid_cluster_trace`.

Cluster trace context is required only when the certificate or checker service
requests replay of one or more cluster/reduction trace step ids. If no trace
step is requested, absent context is accepted and no cluster evidence is
checked. When trace ids are requested, context and provenance are mandatory;
the kernel replays the requested ids plus their explicit transitive trace-step
dependencies in global id order. Bounded but unrequested context entries are
ignored after constructor checks and are not counted against replay-time
cluster/reduction step limits.

Reduction rule authority is explicit evidence, not a lookup. Task 15 requires
the authority fields (`applied_reduction`, `rule_fqn`, `rule_view`,
`redex_path`, `source_redex`, `target_term`, `substitution`,
`required_guard_ids`, and `discharged_guards`) to be present, bounded, and
bound into normalized commitments. It does not yet semantically validate that
`redex_path` selects `source_redex` inside `enclosing_term_before` or that the
recorded local `LHS -> RHS` instance follows from a richer active-rule payload;
that producer-side payload format remains `external_dependency_gap` until it
is documented.

## Result Shape

The success and failure surface is policy-independent:

```text
KernelCheckResult
  target_vc_fingerprint
  status
  checked_imports
  checked_substitutions
  checked_resolution_steps
  checked_cluster_steps
  checked_reduction_steps
  checked_derived_facts
  sat_check_report
  final_goal
  used_axioms
  policy_taint
  rejections

KernelCheckStatus
  accepted
  rejected

CheckedImportedFact
  namespace
  imported_fact_id
  statement_fingerprint
  accepted_proof_status
  policy_taint

CheckedDerivedFact
  derived_fact_id
  source_clause_ref
  payload_fingerprint

CheckedFinalGoal
  namespace
  id
```

In the task-22 legacy inventory, `accepted` meant that this crate checked the
normalized certificate's final goal. After the task-23 correction, that legacy
status is not sufficient for normal proof-policy acceptance: legacy
certificates and `resolution_trace` inputs are migration/audit-only unless
tasks 25-29 translate or replace the path with formula/substitution evidence
and SAT-backed checking. Artifact-facing proof status remains outside this
crate, and no policy layer may project a legacy ATP result as `kernel_verified`
under the corrected normal policy.

For the corrected path, `used_axioms` is derived only from checked imported
axiom/theorem formula evidence asserted by the accepted formula/substitution
evidence. Backend-reported used-axiom lists are ignored unless the evidence
and imported-fact context make the same facts checkable.
Imported axiom and imported theorem ids remain separate namespaces when
deriving `used_axioms` and constructing
`CheckedFactContext`; `imported_axiom(1)` and `imported_theorem(1)` are
distinct checked facts.

If any checked import has `accepted_proof_status =
externally_attested_policy_permitted`, the accepted kernel result carries a
policy taint on that import and on the aggregate result. A policy layer must
not project such a result as unqualified `kernel_verified`; it may only emit a
policy-controlled externally attested or mixed-status result. If the active
release policy forbids that taint, the immutable imported-fact context must not
present the external status as satisfying the requirement.

Task 28 provides `check_kernel_evidence` and `check_kernel_evidence_batch` for
the corrected normal path. Task 30 extends that path with explicit
`KernelEvidenceCheckKind` binding: proof-obligation evidence results carry
`ProofObligation`, consistency-check evidence results carry
`ConsistencyCheck`, and consistency checks are not proof-obligation acceptance
material for downstream proof policy. Rejected evidence results preserve the
same explicit check kind so downstream policy can distinguish proof-obligation
polarity failures from consistency-check diagnostics without inspecting only
the rejection detail. Task 31 extends the path with non-imported context
identity verification before SAT encoding. Batch checking sorts results by
target VC fingerprint, then by caller input order for equal targets. It does
not spawn workers or read cancellation tokens; external scheduler integration
remains outside this crate. Task 16's legacy certificate batch helper remains
migration/audit inventory behind the explicit audit gate; task 29 re-reviews
that surface.

Corrected batch checking is a deterministic wrapper around single evidence
checks:

```text
check_kernel_evidence_batch(inputs: &[KernelEvidenceCheckInput])
  -> Vec<KernelCheckResult>
```

Batch results are sorted by target VC fingerprint, then by original caller
input index for equal targets. Evidence ids, worker completion order,
cancellation arrival order, or parallel scheduling must not affect result
order inside this crate.

## Legacy Task-22 Check Pipeline

The task-22 checker inventory ran these steps in deterministic order for legacy
normalized certificates. After the task-23 correction, this is not the normal
proof-policy acceptance path. Normal proof policy must reject legacy
`ParsedCertificate` / `resolution_trace` submissions as unsupported unless
tasks 25-29 replace or gate this path behind an explicit migration/audit mode.

1. Confirm the parsed certificate target and kernel profile match the caller's
   expected target and checker configuration.
2. Build manifest-derived clause and term validation contexts from parsed
   certificate data and `checker_limits`.
3. Validate imported axiom and theorem references at first use against
   `ImportedFactContext`.
4. Construct the imported-clause context for `resolution_trace` from checked
   imported fact evidence only.
5. Replay substitutions through `substitution_checker` and keep only its
   checked report.
6. Replay the MiniSAT-compatible resolution trace through `resolution_trace`
   and keep only its checked report.
7. Replay requested explicit cluster/reduction trace step ids, plus their
   explicit trace-step dependencies, when the certificate or checker service
   requests nonempty cluster evidence.
8. Reject `derived_facts` unless a documented payload schema is implemented.
   Task 16 does not invent a derived-fact payload language.
9. Validate `final_goal` by resolving the referenced generated clause,
   resolution step, or supported derived fact and checking that it is the
   empty obligation or canonical final fact required by the target VC. A
   legacy tautology marker is not an empty obligation and remains
   non-accepting.
10. In legacy migration/audit mode, replay successful legacy checks into
    deterministic checked-record audit data, then still emit a `Rejected`
    `KernelCheckResult` with one `unsupported_certificate_format` audit record.
    Failed checks emit the earliest stable rejection record for that failed
    check. The legacy audit result must not populate trusted `final_goal`,
    trusted `used_axioms`, proof witnesses, cache promotion, artifact
    acceptance, or `kernel_verified`.

The checker must never repair failed sub-checker reports or try alternate
pipelines. If any sub-checker rejects evidence, the checker rejects the legacy
audit input.

## Imported Fact Checking

Task 14 implements imported-fact validation before resolution replay.

For each parsed `ImportedFactRef`, the checker must compare:

- `imported_fact_id`;
- `package_id`;
- `module_path`;
- `exported_item_id`;
- `statement_fingerprint`;
- `required_proof_status`.

Proof-status strength is ordered:

```text
kernel_verified > discharged_builtin > externally_attested_policy_permitted
```

An evidence status satisfies the requirement only when it is at least as
strong as the parsed requirement and is allowed by the active kernel profile.
Externally attested facts are not kernel-verified; they are accepted only when
the parsed certificate explicitly permits that requirement and the immutable
context records the policy-permitted status. Task 14 receives an explicit
profile-policy gate for externally attested imports; if that gate disallows
external attestation, evidence with
`externally_attested_policy_permitted` is rejected as `unresolved_symbol` even
when the parsed requirement would otherwise allow it. Release policies that
forbid external attestations remain outside this module, but their decision is
represented by that immutable input gate rather than by a global lookup.

Imported proof-status, identity, or fingerprint failure is `unresolved_symbol`
with `imported_fact_id`. Missing context or missing context provenance is
`missing_provenance`.

For the corrected formula-evidence path, task 33 extends the caller-owned
`FormulaImportedFactEvidence` rows with the imported-statement projection
validated by `formula_evidence.md`. The checker first resolves the imported
source binding by package, module, exported item, and architecture-18 statement
fingerprint, then requires the context row's projection to equal the parsed
formula source projection exactly. A stale or mismatched context projection is
`unresolved_symbol` at `formula.imported_statement_projection` before SAT
encoding. Parser-side projection failures (unsupported algorithm id, empty or
noncanonical payload, stale source projection, formula-projection mismatch)
remain `missing_provenance` and do not reach checker import lookup. This
projection check does not change the legacy imported-clause
`normalized_clause_fingerprint` path.

## Cluster And Reduction Trace Boundary

Task 15 implements explicit cluster/reduction trace replay. The checker spec
requires:

- no cluster search or registration activation;
- no hidden transitive expansion;
- every generated type fact, reduction result, and guard discharge to be backed
  by explicit trace evidence;
- every dependency fact referenced by a trace to have already been checked as
  an imported fact, generated fact, or earlier trace step;
- imported dependencies to preserve their axiom/theorem namespace; a trace
  cannot refer to an ambiguous imported fact id;
- replay to be driven by requested trace step ids; unused evidence is ignored
  after bounded construction;
- cluster and reduction steps to share a single numeric trace order;
- reduction rule authority fields (`applied_reduction`, `rule_fqn`, selected
  redex, local rewrite instance, and required guards) to be represented in
  explicit normalized evidence;
- cluster generated-fact and reduction result commitments to be recomputed
  deterministically from recorded fields before acceptance;
- reduction required guards to be matched exactly by discharged guard evidence;
- invalid cluster/reduction evidence to map to `invalid_cluster_trace`;
- missing trace context or missing trace provenance to map to
  `missing_provenance`.

If the upstream `mizar-checker` cluster trace payload is not ready when task 15
starts, that task must record the gap as `external_dependency_gap`/`deferred`
and keep runtime behavior fail-closed.

## Derived Facts And Final Goal

`ParsedCertificate.derived_facts` are certificate-owned assembly records. Task
16 does not define a new derived-fact payload schema. Any nonempty
`derived_facts` vector, or a `final_goal` that points to `DerivedFact`, is
rejected fail-closed as `invalid_sat_proof` until a later paired spec and
implementation define the payload grammar. External attempts to supplement
derived-fact payloads through context maps are not accepted.

There is no caller-supplied derived-fact payload map in `ClusterTraceContext`.
The only payload authority is the parsed normalized certificate. Any checked
derived fact must bind to the parsed `derived_fact_id`, `source`, and payload
bytes, then validate that payload against already checked imported facts,
generated clauses, resolution steps, or cluster/reduction steps. External trace
evidence may justify dependencies, but it must not replace or supplement the
certificate-owned derived-fact payload.

`final_goal` acceptance is deterministic:

- `generated_clause` and `resolution_step` goals must resolve to checked
  clauses and must be the canonical empty clause unless a later spec adds a
  different final-fact schema;
- legacy `tautology` markers are not canonical empty clauses; a final goal that
  points at a tautology marker rejects as `invalid_sat_proof`;
- `derived_fact` goals are rejected by task 16 because no derived-fact payload
  schema is implemented yet;
- a `generated_clause` final goal is accepted only when that generated clause
  is consumed by a successful checked replay path; in task 16 that path is the
  checked resolution final-goal helper. Mere presence in
  `ParsedCertificate.generated_clauses` is not proof acceptance;
- missing, unchecked, forward, or mismatched final-goal references are
  `invalid_sat_proof` or `invalid_cluster_trace` according to the failed
  evidence family;
- target mismatch is `context_mismatch`.

Task 16 accepts final goals only through the resolution report binding helper:
`GeneratedClause` and `ResolutionStep` final goals must be checked resolution
outputs and must be the canonical empty clause. It does not trust
caller-supplied sub-checker reports or unchecked generated clauses.

## Limits

`CheckerLimits` collects deterministic budgets and forwards the relevant
subsets to sub-checkers:

```text
CheckerLimits
  parser limits
  resolution replay limits
  substitution replay limits
  imported fact count
  imported fact context entry count
  imported clause validation limits
  cluster trace step count
  reduction trace step count
  cluster trace field byte count
  reduction guard evidence count
  reduction substitution binding count
  normalized commitment byte count
  checker pipeline step budget
  derived fact count
  final report record count
```

Exceeding a checker-owned budget is `resource_exhaustion`. Budget checks must
run before allocating large temporary vectors, sorting unbounded context
entries, cloning imported clauses, or materializing reports.

## Rejection Mapping

| Failure | Detail | Location |
|---|---|---|
| Missing imported fact context, requested cluster trace context/provenance, substitution context, derived imported-clause context, or provenance | `missing_provenance` | field path plus imported fact, substitution, cluster, reduction, or final-goal id when known |
| Malformed external service witness envelope before parsing or before normalized evidence can be selected | `malformed_witness_data` | service evidence field path; external integration only, not produced by task 16 |
| Imported fact identity, statement fingerprint, unavailable theorem/axiom, or proof-status strength mismatch | `unresolved_symbol` | `imported_fact_id` |
| Substitution replay failure | forwarded `invalid_substitution`, `missing_provenance`, or `resource_exhaustion` | forwarded substitution location |
| Resolution replay failure | forwarded `invalid_sat_proof`, `missing_provenance`, or `resource_exhaustion` | forwarded clause or resolution-step location |
| Cluster/reduction trace replay failure | `invalid_cluster_trace` | cluster or reduction step id |
| Nonempty derived facts, derived-fact final goals, or derived payload validation before a documented schema exists | `invalid_sat_proof` | `derived_fact_id`; richer payload/dependency validation is deferred to a later schema task |
| Final goal mismatch or unchecked final reference | `invalid_sat_proof` | `final_goal` plus referenced id when known |
| Target VC or context binding mismatch | `context_mismatch` | target/context field path |
| Unsupported checker or evidence profile | `unsupported_certificate_format` | profile field path |
| Checker-owned deterministic resource budget exhausted | `resource_exhaustion` | checker budget field path |
| In-crate deterministic checker step budget exhausted | `timeout` | checker step field path |
| External cancellation budget exhausted after parsing | `timeout` | cancellation field path; external integration only, not produced by task 16 |

When multiple checks fail, deterministic ordering follows `rejection.md`.
Human diagnostic text may add context, but stable detail keys and locations
must not depend on display names, file paths, backend logs, cache keys, worker
completion order, allocation addresses, wall-clock time, or random state.

## Determinism And Cost

The checker processes parsed certificate vectors in their parser-validated
order. Context constructors canonicalize caller-supplied evidence before the
check starts. Reports sort only by stable ids and parser order.

Cost is linear in checked certificate records plus explicitly referenced
context evidence within configured limits. The checker must not scan unrelated
dependency artifacts or search for alternate facts, traces, substitutions, or
proofs.

Task 16 exposes a deterministic checker step budget. A stopped check returns
`timeout`, never partial acceptance. Parser-owned malformed bytes remain
`malformed_certificate`. Service-envelope witness normalization and external
cancellation-token plumbing are integration work outside this crate; until a
documented envelope is provided, they remain `external_dependency_gap` and are
not mocked by the kernel service.

## Gap Classification

- `spec_gap`: before task 13, no local `checker` module contract defined how
  sub-checker reports, imported facts, explicit cluster traces, derived facts,
  and final-goal acceptance compose. This spec closes that local contract for
  tasks 14-16.
- `test_gap`: task 14 needs imported-fact validation tests; task 15 needs
  explicit cluster/reduction trace replay tests or a recorded
  `external_dependency_gap`; task 16 needs end-to-end check-service and final
  goal tests.
- `external_dependency_gap`: source-derived formula/substitution evidence,
  legacy ATP proof translation for migration audits, cluster trace payload
  production by `mizar-checker`, derived fact payload schemas, service-envelope
  witness normalization, cancellation token plumbing, and proof/cache/artifact
  consumers are not active inputs to this crate. Missing producer or consumer
  integration is not mocked here.
- `deferred`: proof-policy projection, witness storage, cache reuse, artifact
  emission, backend-candidate selection, and external worker scheduling remain
  outside `mizar-kernel`.

## Planned Tests

Task 14 must add Rust tests for:

- imported axiom and theorem evidence accepted only when identity,
  fingerprint, and proof status satisfy the parsed requirement;
- missing imported-fact context/provenance rejected as `missing_provenance`;
- unavailable or mismatched imported facts rejected as `unresolved_symbol`;
- imported clause evidence validated against the certificate profile, symbol
  manifest, variable manifest, and resource limits before resolution replay;
- mismatched `normalized_clause_fingerprint` and mismatched recomputed
  clause-content fingerprints rejected before imported clauses enter
  resolution replay;
- unused malformed imported context entries ignored.

Task 33 must add Rust tests for:

- a projected imported statement whose architecture-18 statement fingerprint is
  distinct from the kernel formula-tree fingerprint but whose canonical
  projection payload matches;
- stale projection statement fingerprints, formula-projection mismatches, and
  noncanonical projection payloads rejected by the parser;
- context-side projection mismatches rejected as `unresolved_symbol` before SAT
  encoding.

Task 15 must add Rust tests for:

- explicit cluster and reduction traces accepted only from recorded evidence;
- hidden transitive expansion, malformed or over-budget reduction substitution
  evidence, missing guard evidence, dependency mismatch, and strategy-audit or
  result-commitment mismatch rejected as `invalid_cluster_trace` or
  `resource_exhaustion` according to the failed check;
- missing cluster trace context/provenance rejected as `missing_provenance`
  when nonempty trace ids are requested;
- fail-closed `external_dependency_gap` behavior if upstream trace payloads are
  not ready.

Task 16 added legacy Rust tests for the task-22 pipeline inventory. Post-task-23
work must keep those tests as migration/audit coverage only; normal acceptance
tests move to tasks 25-28 for formula/substitution evidence, deterministic SAT
encoding, and SAT-backed checking. The legacy task-16 coverage includes:

- legacy full-pipeline audit replay from checked imports, substitutions,
  resolution trace, optional cluster trace, and final-goal validation, reported
  as rejected audit data rather than accepted proof output;
- final-goal mismatch and unchecked final references rejected deterministically;
- duplicate context ids, duplicate evidence ids, simultaneous imported/cluster
  context failures resolved by the fail-fast pipeline, and single rejection
  records with stable locations;
- report/input binding preventing accidental reuse of sub-checker reports;
- deterministic result ordering under shuffled context construction and
  shuffled caller input order, including equal-target tie preservation;
- policy taint propagation for externally attested imported facts;
- nonempty or final-goal-referenced derived facts rejected fail-closed until a
  documented payload schema exists;
- deterministic checker step budgets rejected as `timeout`, checker-owned
  deterministic resource limits rejected as `resource_exhaustion`, and
  service-envelope witness normalization/cancellation token plumbing recorded
  as `external_dependency_gap` rather than mocked;
- the trusted-boundary lint/test set mirrors the trust statement: no proof
  search, ATP search, external SAT/ATP process invocation, premise selection,
  overload resolution, cluster search, registration activation, implicit
  coercion insertion, fallback inference, source loading, hidden
  dependency-artifact reads, ATP/proof/cache/artifact coupling, unordered
  iteration, wall-clock/random read, or global mutable-state read; trusted
  in-process SAT checking over the kernel-built evidence problem is covered by
  post-closeout tasks 23-29.

## Constructive finite records

`check_finite_structure` checks the [fixed-view](../../mizar-core/en/elaborator.md) Core obligations against the authenticated TG basis from the sole canonical `mizar_resolve::resolved_ast::builtin_tg_interface` provider; Resolver candidates remain outside the rule. Pairing/finite union form literal finite sets; extensionality canonicalizes them, and Kuratowski injectivity recovers unique values from functional ground-key graphs. Guard assumptions must have the exact unique-edge definition. Opaque keys, ambiguous/absent projections, malformed definitions and unproved guards refuse. Abstract properties provide no value equation; field equality gives no broad-guard extensionality. The borrowed result names exact Core/goals and supplies no source association or reusable status. Equality assumptions retain exact normalized operand pairs; they permit the assumed equality, not extensional equality of their subjects.

## Local definitions

For each local Structure, rebuild its [Core obligations](../../mizar-core/en/elaborator.md)
and require the [finite record check](#constructive-finite-records) under the
same schema and TG basis. Check each definition parameter independently.
The checked aggregate witnesses inhabitation at the given guarded indices
only. Check every index and field against the earlier layout before
reducing any projection. For a selected argument or receiver, specialize
the proved selector guard at the checked base and compare the complete
instance. Check additional call premises separately.
Substitution traverses indices and fields. Specialize the checked guard
and projection laws only when the declaration and ordered indices match.
Reduce projections
on both sides of a call condition check. A bound receiver still requires
its own guard in scope. No field equation enters the theorem context.

For an existential, check the body under the leading Structure guard on
the exact bound variable. This context ends with the body. The checked
aggregate at the given indices discharges existence only when the normalized
body is that guard alone and the indices are independent of the witness.
An application argument in a known membership can witness an existential.
The membership must establish a conjunct up to transport. Prove all other
conjuncts and guards with the same capture-avoiding substitution.

For `EmptySet`, replay the [TG empty-image derivation](#bounded-ordinary-tg-ordinals).
Membership in it reduces to false, including through a cited unconditional
functor equation with trivial parameter guards and that literal as its value.
For nonempty `Enumeration`, check every element under the current guards.
TG pairing gives a singleton and finite union adjoins each further element.
Extensionality permits structural deduplication, including after substitution.
A listed term discharges a membership goal. Keep such premises available for witnesses.
For equality, compare at most one cited unconditional `equals` expansion per side.
A cited two-argument description with the exact unordered pair membership law
reduces to an enumeration by extensionality, including inside another pair.
A mismatch leaves equality undecided. The full result guard still applies.
Transport membership only when both operands match by value or by a positive
equality in this branch. Keep resolved identities and static types fixed.
Use ordered pair injectivity across different functors only after proving
the other application equals the cited constructor at its own arguments.

`check_definitions` checks each [sealed item](../../mizar-checker/en/source_sequent.md#local-definitions) against its admitted prefix under the processor TG basis. Check nested domains, result guards and independent inhabitation separately. Conditional descriptions require pairwise agreement under simultaneous guards. Specialized guarded equations and predicate equivalences are available only after admission. Propositional entailment uses the finite ordinal checker with opaque atoms and equality reflexivity and symmetry.

For an implicit Functor, rebuild the result guard and every guarded branch
at each fresh candidate. Prove existence and pairwise equality independently
under all input guards and the explicit assumption. A direct citation can
match the closed obligation. In a block the domain is available separately
from numbered local facts. Replay every supplied proof even for constructive
descriptions. Only a successful construction can cover an omitted proof.
Overlap, property, formation and inhabitation checks remain independent.

Replay explicit blocks before simplifying the goal. Check each witness term
under the local context even for a vacuous binder, then substitute it into
the entire existential body including its guard. Check every child before
admitting its claim. Only cited local facts enter the terminal proof.
For `iff` and reuse of quantified facts, compare the complete normalized
formulas up to bound variable renaming. Open corresponding quantifiers of
the same kind at a variable fresh for both bodies, including their guards.
Keep outer references, free terms and resolved symbols distinct. No witness
escapes the comparison. Check conjuncts independently. Before trying either
disjunct, compare the complete normalized disjunction in order with each
available assumption up to bound variable renaming. A known disjunct still
suffices. Case analysis on a premise requires both cases in separate contexts.

At a cited predicate occurrence with Structure parameters, use the admitted
unconditional equivalence under every instantiated parameter guard.
Collect instances from the current premises and goal outside unopened binders.
Keep the receiver, indices and member position through simultaneous substitution.

A cited earlier closed theorem can discharge the same goal modulo binder renaming.
This includes imported proofs checked in this sequence.
Check each staged `Assertion` in order by the same guarded theorem procedure.
It may cite a rechecked public original. Failure reports `kernel.assertion.unproved`.
Neither assertions nor registration coherence rows serve as theorem citations.
For universal premises and these theorems, infer all leading variables
from corresponding term positions outside unopened binders. Apply one
capture-free simultaneous substitution and require the whole formula,
including every guard. No instance enters the global context.
For an individual Algorithm assertion, check all producers and applications
before replaying the local steps. Consume a state hypothesis only from the
next implication in the generated obligation. Add an earlier claim only
after its own formation and proof succeed. Infer parameters absent from a
theorem conclusion from proved conjuncts, then check the entire simultaneous
instance and every guard. For one theorem and a shorter nonempty universal goal prefix,
open its binders at distinct variables fresh for the theorem, goal and
local facts. Check the whole opened goal as a simultaneous instance.
Only the fresh variables are generalized. Free local terms stay fixed.
If specialization fails at the selected assertion, a single cited theorem
may supply a whole universal conjunct. Match only outer conjunction leaves
up to binder renaming, with every guard intact and no unfolding.
For multiple citations check every original and role against its slot before
passing all cited slots to ordinary theorem checking. A valid citation may
be unused. As the goal's universal prefix opens, match the entire remaining
formula, including its guards, against a simultaneous theorem instance.
For joint use, supply the closed theorems once in declaration order if needed.
A single predicate uses ordinary theorem checking.
A captured equality must occur in the local facts.
For an isolated transfer require the same universal instance before and
after substitution. For direct membership expand only the cited description
and prove both implications of a conditional write without premises.

At a leaf, specialize universal membership implications at known variable
members, including derived inclusions. Bound added facts by the remaining
proof budget and retire used rules before opening existential consequences.
Before decomposing a goal, try membership subjects outside unopened
binders. Substitute into a universal premise without capture and compare
the complete normalized instance, including guards, up to binder renaming.
TG extensionality accepts an explicit equivalence of the two memberships
in either order for one fresh arbitrary object. For equality, try
both operand orders under two universal binders. Require every guard
conjunct and the exact normalized conclusion. For a nonvariable key,
match one outer membership guard against an established fact and try
its guarded equality conjuncts without adding new facts. This equality can also
justify a single differing argument when transporting membership between
applications of the same function. All other arguments must match in order.

A membership description needs a bound before separation. Equality supplies a singleton, conjunction can restrict a bound and disjunction uses binary union. Kuratowski product images use two functional replacements followed by union. A graph projection lies in the double union of the graph. Extensionality gives uniqueness. Application uses the matching domain and functional edge on-domain, and an independent fixed value off-domain.

For parameters, results and Mode bodies, an exact existential must precede the
item and be local or [visible to its module](../../mizar-checker/en/source_sequent.md#imported-registration-views).
Check registration witnesses while the registration and dependent Mode are absent. For the conditional total graph use the empty graph when the codomain is empty and the product with a singleton member otherwise. Only cited prior laws unfold in these witnesses and theorems. A Mode requires full RHS inhabitation. Sethood requires a separate bound and exact carrier equality needs both implications. No executable or export evidence follows.
