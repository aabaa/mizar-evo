# Kernel Soundness Argument And Pre-Implementation Audit

> Canonical language: English. Japanese companion:
> [../ja/soundness_argument.md](../ja/soundness_argument.md).

## Purpose

This document is the soundness argument for the trusted `mizar-kernel`
acceptance boundary (pipeline phase 14) and the record of a pre-implementation
audit of the certificate format and checking semantics. It consolidates, in one
place:

- the complete enumeration of invariants the kernel checks before acceptance;
- the exact meaning of "replay": what the kernel recomputes and what it never
  trusts;
- the rejection taxonomy and the attack each category prevents;
- edge cases that substitution, alpha-conversion, and clause well-formedness
  checking could plausibly miss, with their current disposition;
- audit findings, with severity, including candidate paths by which search-side
  unsoundness could leak into acceptance.

It audits the corrected formula/substitution evidence path (architecture 15
"Post-Closeout Correction", tasks 23-29) as the normal acceptance contract, and
treats the legacy resolution-trace certificate as migration/audit inventory
only. It refines and cross-checks
[15.kernel_certificate_format.md](../../architecture/en/15.kernel_certificate_format.md),
[16.substitution_and_binding.md](../../architecture/en/16.substitution_and_binding.md),
[08.reasoning_boundary.md](../../architecture/en/08.reasoning_boundary.md),
[19.failure_semantics.md](../../architecture/en/19.failure_semantics.md), and
[20.test_strategy.md](../../architecture/en/20.test_strategy.md), together with
the module specs of this crate. It is an audit artifact: it introduces no new
acceptance behavior, and where it found gaps it either patched the architecture
documents (recorded below) or filed findings for follow-up tasks.

## Trust Model

The trusted computing base for proof acceptance is:

- `mizar-kernel` source, including its parser, checkers, SAT encoding, and the
  `sat_checker` wrapper;
- the audited `batsat = "=0.6.0"` dependency (with `bit-vec 0.5.1`), pinned and
  wrapped per [sat_dependency_audit.md](./sat_dependency_audit.md);
- `mizar-core` term/binder contracts and, for separate native APIs, Core
  inspection and CFG helpers; ordinary formula checking performs no source replay;
- `mizar-session` infrastructure types.

ATP backends/logs, translation, VC generation/discharge evidence, resolver/checker
state, caches, artifacts and producer bytes are candidate material, not independent
proof authority. Context-bound acceptance re-derives evidence or matches it against
immutable caller inputs; source assurance additionally depends on admission of
those inputs. The builtin source class is an unchecked-admission exception to the
blanket context guarantee; see the conditional logical boundary below.

One input is trusted by construction and must be produced by the phase-14
orchestrator, not by the evidence producer: the immutable check context
(`FormulaEvidenceContext`, expected target VC fingerprint, policy, limits).
Source assurance depends on authentic admitted site-specific assumptions,
accepted dependency artifacts and canonical VC identity, independently of the
channel delivering candidate evidence. Context identity alone proves neither
source translation nor premise admissibility. See finding F2 and the boundary below.

## Conditional Logical Boundary

For a supported `ProofObligation`, let P be the exact supplied premise formulas, I the kernel-replayed substitution instances, E the kernel-constructed named equality laws and G the exact final goal. Acceptance establishes UNSAT of the kernel encoding of `P ∧ I ∧ E ∧ ¬G`. Conditional on correct parsing, normalized atom/term interpretation, capture-avoiding instantiation, equality laws, CNF encoding and trusted SAT checking, every model satisfying P and I satisfies G. To conclude `Γ ⊨ G` for an admitted source context Γ additionally requires that Γ justifies every P and I, with their instantiation licenses at the actual site. This is a conditional soundness argument, not a mechanized proof of this Rust implementation. The supported formula tree is `Atom/Not/And/Or`; quantified source semantics are not a general quantified calculus in this API.

Identity, logical validity and source authority are distinct claims. Exact fingerprints/provenance match the requested sequent; UNSAT checks its logical consequence; neither licenses its premises. An unjustified false premise makes an implication valid without establishing its source conclusion. Genuine contradictory local assumptions remain valid within their exact scope. An accepted `ConsistencyCheck` instead establishes UNSAT with G asserted true; it is diagnostic evidence and does not prove G.

### Existing execution and admission boundaries

| Path | Checked execution and remaining trust |
|---|---|
| Ordinary formula evidence | `check_kernel_evidence`, its schema wrapper and batch entry use target/polarity, context/import checking, `encode_formula_evidence` and `check_sat_problem`. Their input contains no Core object; they execute no source resolution, type inference or CFG construction. |
| Evidence reconstruction | Parsing/limits, normalized clauses/terms, substitution replay, named equality construction and formula-to-CNF encoding remain trusted. Equality uses only supported manifest-bound schema instances, not a general equality engine. |
| Admission | Imported projections/status and local/cited/generated formula identities are matched to immutable caller context. This authenticates correspondence, not lexical scope, premise truth, declaration stage or prerequisite discharge. |
| Builtin designation | `FormulaSource::PolicyBoundedBuiltin` is parsed structurally but omitted from import and context-identity matching. Its name is not a checked logical law or general theory hook; source assurance requires an independently justified admission rule for its formula. |
| Native Algorithm rules | Separate `check_sole_return_var`, return/typing/single-valuedness/existential, unary caller/child and object-inhabitation APIs inspect Core; several rebuild CFG. Their trusted semantic checks and environment/request/currentness premises remain as specified in the native-rule argument below. Ordinary logical acceptance does not execute them. |
| Legacy certificates | `check_kernel_certificate` and `check_kernel_batch` reject ordinary acceptance. Optional audit replay still rejects, with no trusted final goal or status promotion. |
| Policy and composition | Imported external policy taint, diagnostic results and assumed outcomes cannot become unqualified logical verification. Proof adoption, whole-definition checks, Driver publication, Artifact identity and Cache currentness add separate conditions; no local success supplies their source authority. |

The existing API boundary suffices for calling logical checking independently; no crate split or extraction is required for that property. Kernel's Core compile dependency, and Core's Checker/Resolver dependencies, do not mean that ordinary checking runs source semantics. The ordinary reachable trusted components above, Session identity/hash support, BatSat and its dependencies, and the Rust toolchain/runtime differ from whole-crate LOC. Native paths add Core inspection/CFG helpers. No closed reachable-code LOC census or small-core size claim follows from module totals. SAT search remains trusted; the [certificate separation design](./sat_certificate_separation.md) and separate PERF-D07 migration do not yet replace production re-search. There is no general theory-plugin acceptance route in the inspected ordinary checker.

### Source assurance and regression limits

The generic builtin admission gap is demonstrated by `sat_backed_kernel_evidence_exempts_policy_bounded_builtin_from_context_identity`: an arbitrary atom used as both builtin premise and goal is accepted without caller context. This proves only `{P} ⊨ P`, not builtin validity or `⊨ P`. No supported source producer of this class was identified: the VC local encoder rejects it and ATP rejects builtin source claims, with existing refusal regressions. Do not infer a production source bypass from the generic API finding.

An owner-local successor must freeze the builtin admission contract before extending that route: specify justified formula authority and caller/target binding, then derive positive and negative tests including arbitrary-goal and false-premise injection. This audit selects no registry, reconstruction, context-binding or rejection policy; the existing class contract does not determine that choice. Preserve current behavior and existing producer refusal while recording the generic gap, rather than presenting the class name as proof.

Consume the finalized [B1 premise audit](https://github.com/aabaa/mizar-evo/blob/b43ef856f876e17470de5fcbbf9c9b9a64bdbf92/doc/design/mizar-vc/en/generator.md#premise-admission-boundary) and [B2 introduction audit](https://github.com/aabaa/mizar-evo/commit/5e913532f202df18fac03c4223a0fd6bbce617f0). The original source VC and stronger actually checked theorem sequent can differ; source publication must justify that relation. General lexical hypotheses/import closure, prerequisite-dependent accepted claim chains, attributed declaration consumers and declaration-to-cache staged invalidation remain unsupported or missing genuine coverage in those audits. Keep trusted admission separate from independent source translation validation; a complete FOL obligation export remains a design obligation, not an existing verifier.

Existing regression owners map to six audit classes: ordinary UNSAT/SAT and substitution acceptance in `checker/tests.rs`; malformed/target/context/polarity/import refusals there and in `formula_evidence/tests.rs`; equality and capture controls in `formula_evidence`, `sat_encoding` and `substitution_checker` tests; native Core/request/refusal controls in the existing Algorithm runner and Driver tests; B1/B2 premise/introduction matrices; legacy rejection and Proof policy/reuse status controls. These generic fixtures do not establish source-level premise truth. Missing genuine producers above, including general source-scoped contradiction admission, need owner-local contracts and regressions as those routes mature. Retain current implementation absent a demonstrated supported bypass; this classification grants no coverage credit or verified-production claim.

## Checked Invariants

The kernel accepts evidence only when every invariant below holds. Identifiers
are used by the reject-first corpus under `tests/certificates/` and by the
findings section.

### E. Envelope and structural invariants (`formula_evidence`, task 25)

- E1. Domain separator is `MIZAR_KERNEL_EVIDENCE\0`; schema and encoding
  versions are supported. Unknown values reject as
  `unsupported_certificate_format`.
- E2. Sections follow the schema-specific fixed order: v2 appends named
  equality instances after the v1 final goal. Each section is length-framed;
  byte ranges are consumed exactly; trailing bytes reject.
- E3. Ids within each section are unique and sorted; duplicate or unsorted ids
  reject. References resolve only to ids declared in the same evidence object
  (or, for imported facts, to caller context entries).
- E4. All list counts, byte lengths, term sizes, recursion depths, and node
  counts are checked against deterministic limits before allocation
  (`resource_exhaustion`).
- E5. The canonical hash input is the exact validated envelope bytes. There is
  no producer-supplied trusted hash field.

### B. Target, profile, and context binding invariants

- B1. The evidence `target_vc` equals the caller's expected target VC
  fingerprint (`context_mismatch` otherwise).
- B2. The evidence `kernel_profile` is supported by, and equal to, the profile
  the checker is configured for (`unsupported_certificate_format`).
- B3. The final goal's fingerprint is recomputed from the goal formula tree and
  must match; its provenance must bind the target VC and the goal fingerprint
  (`missing_provenance`).
- B4. The final goal polarity must match the check kind that the caller's
  immutable context requires for this VC. Proof acceptance of a proof
  obligation requires refutation polarity (goal asserted false); acceptance
  under any other polarity is a `context_mismatch` (architecture 15,
  "Goal Polarity Is Bound By The Target Obligation"; finding F1). Implemented
  by `mizar-kernel` task 30 in `check_kernel_evidence`; accepted consistency
  checks are carried as `ConsistencyCheck` and are non-selectable diagnostic
  evidence for downstream proof policy.
- B5. Missing caller context, or a context provenance fingerprint that does not
  match what the evidence claims to bind, rejects as `missing_provenance`.

### F. Formula invariants

- F1. Every formula parses in the supported grammar (`Atom`/`Not`/`And`/`Or`
  over normalized `clause::Atom` values); empty conjunctions/disjunctions,
  malformed terms, unknown symbols, and manifest-incompatible variables reject.
- F2. Atom identity is the canonical injective byte encoding; equal bytes if
  and only if equal normalized atoms. No display name, source path, or
  allocation order participates. After the task-35 reduct-view re-audit, this
  includes explicit view terms inside atom subjects: an attribute predicate is
  still atomic for its normalized subject, but `attr(view_add(R))` and
  `attr(view_mul(R))` are different atoms because their subject term bytes
  differ.
- F3. Each formula's tree fingerprint is recomputed by the kernel and must
  equal the recorded fingerprint (stable identity binding, not acceptance).
- F4. Symbol and variable manifests authorize structure validation only; they
  never trigger symbol lookup, overload resolution, view-path inference, or
  source loading.

### P. Provenance and source-binding invariants

- P1. Every formula entry binds exactly one source binding whose shape matches
  its `source_class`, and references exactly one provenance entry binding the
  target VC and the formula fingerprint.
- P2. Imported axiom/theorem entries carry the full identity 5-tuple (package
  id, module path, exported item id, statement fingerprint, required proof
  status) plus the imported-statement projection payload and must match a
  caller-context `FormulaImportedFactEvidence` entry exactly; absence, identity
  mismatch, fingerprint mismatch, or projection mismatch is
  `unresolved_symbol`.
- P3. Proof-status strength is ordered `kernel_verified > discharged_builtin >
  externally_attested_policy_permitted`; evidence accepted under a weaker
  status than required is `unresolved_symbol`; externally attested imports are
  additionally gated by the profile policy and taint the result.
- P4. Local-hypothesis, cited-premise, and generated-VC-fact bindings must be
  verifiable against the caller's immutable context identity, not merely
  well-shaped (architecture 15, "Context Identity Covers Non-Imported Source
  Bindings"; finding F2). The corrected checker requires the task-28
  context-identity payload before SAT encoding for these three source classes,
  matches their entries against immutable source/id, formula-id and formula-fingerprint
  rows, and rejects missing, stale or ambiguous identity as `missing_provenance`.
  The builtin exception is described in the conditional logical boundary above.
- P5. `used_axioms` is derived only from accepted formula evidence whose source
  class is accepted imported axiom/theorem. Backend-reported used-axiom lists
  are never trusted.
- P6. Imported-statement projection is explicit and canonical: algorithm id
  `18` statement fingerprints are distinct from algorithm id `2` formula-tree
  fingerprints, and the projection payload must be the task-33 v1 canonical
  binding over both fingerprints. Missing, stale, or noncanonical producer
  projection is `missing_provenance`; a caller-context projection mismatch is
  `unresolved_symbol`.

### S. Substitution, alpha-conversion, and freshness invariants

- S1. Substitution payloads are explicit context evidence; a referenced payload
  that is absent is `missing_provenance`, and the kernel never infers a payload
  by diffing source and target terms.
- S2. Binder contexts decode from the entry's own `binder_context_encoding`
  under the v1 grammar; unknown versions/roles, truncation, duplicate frames,
  noncanonical order, and frame/term incompatibility reject as
  `invalid_substitution`.
- S3. Replay is capture-avoiding: a free variable of an inserted actual term
  must not become bound; a collision without a justifying freshness witness is
  `invalid_substitution`, never a silent rename.
- S4. Alpha-equivalence is decided by normalized binder structure and stable
  ids; renaming must be injective per scope; no free variable becomes bound and
  no bound variable escapes.
- S5. Freshness witnesses are fully recomputed: the avoided set is rebuilt from
  the free variables of the source binder body (minus the bound variable) plus
  free variables of inserted actuals; the witness's generated id must be absent
  from that set; the deterministic counter must equal the id's position in the
  manifest-derived candidate stream. Any mismatch is `invalid_substitution`.
- S6. Free-variable side conditions are recomputed at the recorded path from
  the normalized target binder stack; a recorded capture set is not
  self-attesting and must equal the recomputed set exactly.
- S7. Simultaneous-map semantics: multiple replacements apply as one map keyed
  by formal variable id; replacement actual terms are not rewritten by other
  entries of the same payload (no sequential-composition ambiguity).
- S8. Formal variables must occur in the source formula; unsupported payload
  kinds, roles, and non-root rewrite paths (until specified) reject as
  `invalid_substitution`, fail-closed.

### I. Instantiation and SAT-encoding invariants (`sat_encoding`, task 26)

- I1. Instantiated formulas are kernel-derived from checked source formulas and
  checked substitutions. Caller-supplied instantiated formulas, SAT clauses,
  resolution traces, backend proof methods, and logs are ignored or rejected as
  trusted payload.
- I2. SAT variable assignment is deterministic: atom variables by sorted
  canonical atom bytes, Tseitin auxiliaries in deterministic traversal order.
  Equivalent caller order produces identical canonical SAT bytes.
- I3. The problem asserts exactly premises, substitution instances, the B4-polarized
  standalone goal, and kernel-constructed [named equality instances](./sat_encoding.md#equality-reflexivity).
  Every instance is a valid equality law over manifest-validated terms, never
  a supplied formula or unnamed rule. The goal and instances are not caller
  premises or `used_axioms` facts.
- I4. Canonical SAT bytes are a diagnostic/check-trace artifact, not trusted
  input; encoded-problem fields are read-only outside the module.

### C. Trusted SAT-check invariants (`sat_checker`, task 27)

- C1. Acceptance evidence is only `SatCheckResult::Unsat` over the
  kernel-derived problem. `Sat` is non-acceptance evidence; solver errors,
  unsupported clauses, and limit failures reject deterministically.
- C2. All `batsat` heuristic and randomization options are pinned to audited
  deterministic values and not exposed to callers; no proof production, model
  enumeration, DIMACS, callback, or process/network surface is reachable.
- C3. Size limits (variables, clauses, literals, clause width, canonical
  bytes) are enforced before solver construction. Exact conflict/propagation
  budgets are unsupported and requesting them rejects (finding F3).

### R. Result and orchestration invariants (`checker`, task 28)

- R1. `accepted` requires every prior invariant class to pass; any sub-check
  failure rejects the whole input, with no repair and no alternate pipeline.
- R2. Batch results are ordered by target VC fingerprint then caller input
  order; worker completion order never affects results or rejection ordering.
- R3. Policy taint from externally attested imports propagates to the result
  and can never be laundered into unqualified `kernel_verified`.
- R4. Deterministic step budgets stop replay as `timeout`; size/memory budgets
  as `resource_exhaustion`; both are non-acceptance and leave the obligation
  unverified.

### L. Legacy-path invariants

- L1. Legacy `Certificate` / `resolution_trace` bytes do not share the v1
  domain separator and reject as `unsupported_certificate_format` under the
  task-25 parser.
- L2. `KernelCheckPolicy.allow_legacy_certificate_audit` defaults to `false`;
  audit mode may replay for inspection but still returns `Rejected` with an
  `unsupported_certificate_format` audit record, and never populates trusted
  `final_goal`, `used_axioms`, witnesses, cache promotion, or
  `kernel_verified`.
- L3. Within audit replay, the legacy invariants still hold: canonical clause
  encoding (sorted, duplicate-free literals), pivot with opposite polarity in
  both parents, resolvent recomputed and compared, parent references only to
  imported clauses, generated clauses, or strictly earlier steps (forward and
  self references are malformed), and final goal resolving to the checked
  canonical empty clause.

### D. Determinism and resource invariants

- D1. Identical evidence bytes, context, limits, and policy produce
  byte-identical results and rejection orderings across platforms and worker
  counts.
- D2. No wall-clock, random state, environment, file system, cache, artifact,
  or global mutable state is read on any accept/reject path.
- D3. Every budget is checked before the corresponding allocation or recursion.

## Replay Semantics

"Replay" is the pure function

```text
(evidence_bytes, immutable_context, limits, policy)
  -> KernelCheckResult (accepted | rejected + stable rejection records)
```

What the kernel recomputes (and therefore does not trust as a field):

| Recorded field | Kernel action |
|---|---|
| formula fingerprints, goal fingerprint | recomputed from parsed trees and compared |
| imported-statement projection payloads | recomputed from statement/formula fingerprints and compared |
| entry hash inputs, canonical evidence hash | derived from validated bytes only |
| substitution target terms | re-derived by capture-avoiding replay and compared structurally |
| freshness witnesses (avoided set, counter) | fully recomputed from normalized evidence |
| free-variable capture sets | recomputed at the recorded path |
| instantiated formulas | derived from checked formulas + substitutions |
| SAT problem (variables, clauses) | derived deterministically; never read from input |
| UNSAT result | recomputed by the wrapped in-process checker |
| legacy resolvents, cluster/reduction commitments (audit mode) | recomputed and compared |

What the kernel checks against the caller's immutable context (trusted only as
orchestrator input, never producer input): target VC fingerprint, required
check kind / goal polarity, imported-fact identity and proof status, context
provenance fingerprints, policy gates, limits.

What the kernel never does on any path: proof search, premise selection or
minimization, substitution invention, overload resolution, cluster search,
registration activation, implicit coercion insertion, fallback inference,
view-path inference, alternate encodings, ATP/SAT child processes, acceptance
from backend-reported success, or heuristic repair of malformed evidence.

## Rejection Taxonomy And Attacks Prevented

| Stable detail | Category | Attack or failure it prevents |
|---|---|---|
| `unsupported_certificate_format` | certificate | schema/profile downgrade attacks; smuggling the legacy resolution-trace path, backend proof methods, SMT objects, or logs into normal acceptance |
| `malformed_certificate` / `malformed_witness_data` | certificate | parser confusion: duplicate ids, unsorted lists, trailing bytes, noncanonical encodings that could make two readers disagree about evidence content |
| `context_mismatch` | certificate | replaying a valid certificate against a different VC; goal-polarity confusion (B4); profile/context splicing |
| `missing_provenance` | kernel | premise injection: formulas or substitutions whose origin cannot be verified against the immutable context; absent payloads "repaired" by inference |
| `unresolved_symbol` | kernel | dependency-slice desynchronization: citing an imported theorem whose statement fingerprint, identity, or accepted proof status does not match the kernel-accepted artifact; proof-status laundering (externally attested presented as kernel-verified) |
| `invalid_substitution` | kernel | variable capture, binder collision, alpha-renaming forgery, stale/forged freshness witnesses, forged capture sets, unsupported payload shapes accepted silently |
| `invalid_sat_refutation` | kernel | claiming refutation when the derived problem is satisfiable; corrupting kernel-derived SAT material; accepting without an UNSAT wrapper result |
| `invalid_sat_proof` (legacy) | kernel | forged resolution steps, wrong pivots, forward/cyclic derivations, non-empty final clauses in audit replay |
| `invalid_cluster_trace` | kernel | hidden transitive cluster expansion, forged reduction commitments, guard-evidence mismatches |
| `timeout` / `resource_exhaustion` | either | turning nontermination or memory blowup into implicit acceptance; both leave the obligation unverified |

## Edge Cases Reviewed

Each case below was checked against the module specs; disposition is
`covered` (an invariant explicitly handles it), `fail-closed` (rejected by a
conservative rule pending richer specification), or `finding` (see next
section).

1. **Fresh id chosen via an attacker-shaped variable manifest.** The candidate
   stream for freshness comes from the producer-controlled manifest, but S5
   recomputes the avoided set from the binder body and inserted actuals, so a
   colliding id cannot be certified fresh. Collisions with variables outside
   the binder scope are harmless because occurrences inside the scope are, by
   definition, free in the body and hence avoided. `covered`.
2. **Shadowing confusion.** Shadowed binders must use distinct stable ids
   (architecture 16); a term reusing one `binder_id` for two binder nodes is
   rejected (S2). Capture decisions never consult display names. `covered`.
3. **Sequential vs simultaneous substitution.** A formal variable occurring
   inside another replacement's actual term is not rewritten again (S7), so no
   order-dependent result can be certified. `covered`.
4. **Substitution chaining / cyclic derivation.** Substitution records may name
   only formula-evidence entries as sources; there is no derived-formula
   reference, so no chain or cycle exists in the corrected path. Legacy audit
   replay rejects forward/self parent references (L3). `covered`.
5. **Goal smuggled as premise.** The final goal is standalone and never
   asserted as a premise (I3). However, a producer can copy the goal formula
   into a premise entry labeled as a local hypothesis or VC fact; task-31
   context identity verification for non-imported bindings (P4) rejects that
   row unless it is present in the caller's immutable context. `covered`.
6. **Goal polarity confusion.** Asserting the goal true and obtaining UNSAT
   proves the premises refute the goal — accepting that as proof of the goal
   would be unsound. B4 binds polarity to the obligation's check kind.
   `finding` F1, patched in architecture 15.
7. **Contradictory premise set.** If genuine, kernel-checkable premises are
   contradictory, any goal is derivable; this is logically sound relative to
   the imported library and not detectable locally. Mitigation is provenance
   (P2) plus upstream acceptance of the imported facts themselves. `covered`
   (by trust model, with residual global-consistency assumption).
8. **Alpha-variant atoms as distinct SAT variables.** Atoms that differ only by
   binder naming inside terms encode to different bytes only if normalization
   failed upstream; the manifest-validated normalized encoding makes
   alpha-equivalent atoms byte-identical. A producer that fails to normalize
   loses completeness, never soundness. `covered`.
9. **Tseitin polarity errors.** Encoding is fully specified (gate clauses per
   operator, deterministic traversal); it is kernel code, covered by
   determinism and mutation tests, not by evidence trust. `covered`.
10. **Duplicate/unsorted clause literals, tautologies (legacy).** Canonical
    clause encoding rejects duplicates; tautology handling is profile-explicit
    (marker or reject). Under task 34, a legacy marker-profile tautology may
    appear only as audit replay data, is not the `empty` contradiction form,
    and cannot satisfy final-goal checking. Mislabeling an ordinary replayed
    clause as `tautology` weakens premises only (incompleteness, not
    unsoundness); naming a tautology marker as final goal rejects as
    `invalid_sat_proof`. `covered` (legacy audit-only).
11. **Fingerprint collision.** Current algorithms are exact canonical bytes
    (identity), so collision-free. Any future digest algorithm must be
    collision-resistant or imported-fact identity could be spoofed; constraint
    now recorded in architecture 15. `finding` F5 (resolved by doc patch).
12. **Imported statement fingerprint vs formula-tree fingerprint.** Task 33
    replaces the temporary equality rule with an explicit architecture-18
    imported-statement projection payload. Parser-side stale/noncanonical
    projections and checker-side context projection mismatches reject before
    SAT encoding. `covered`.
13. **Zero-frame and unused binder frames.** Accepted only through the explicit
    v1 encoding; empty bytes, missing frames, and unused frames reject
    (`invalid_substitution`). `fail-closed`.
14. **Under-binder replacement without capture.** Rejected in task 11,
    semantically accepted only by task-12 rules with witnesses. `fail-closed`.
15. **Local abbreviation closures (`captured_free_variable`).** Payload kind
    and role reserved and rejected until definition-site closure and type-guard
    evidence are specified. `fail-closed`.
16. **Solver nontermination within size limits.** `batsat` exposes no exact
    step budget; a small-but-hard derived problem can consume unbounded time
    inside the trusted wrapper. Never unsound (no acceptance without UNSAT)
    but an availability gap in the trusted base. `finding` F3.
17. **Evidence/context same-channel construction.** If the phase-14 caller lets
    the evidence producer also supply `FormulaEvidenceContext`, P2/P3 collapse.
    The context must come from the orchestrator's kernel-accepted artifacts.
    `finding` F2 (documented in Trust Model; enforcement is integration work).
18. **Batch tie-breaking.** Equal target fingerprints preserve caller input
    order; shuffled construction covered by determinism tests. `covered`.
19. **Attribute atoms over reduct-view terms.** The template-encoding audit
    replaced flattened structure widening with explicit reduct/view terms for
    renamed or multi-path structure views. A certificate that mentions a
    view-dependent attribute must therefore carry the chosen view as part of
    the normalized term subject, for example `attr(view_add(R))` rather than a
    flattened `attr(R)`. The kernel does not decide which view is semantically
    available and does not collapse extensional view paths; it only validates
    the normalized atom bytes it is given. Thus F1-F4 remain unchanged:
    distinct view-term bytes produce distinct atom identities, formula
    fingerprints bind those identities, and any missing or flattened view is an
    upstream evidence/provenance problem rather than a kernel repair case.
    `covered` (task-35 re-audit).

## Audit Findings

Severity: **High** = a plausible unsound-acceptance path or trust-boundary
hole; **Medium** = soundness-adjacent ambiguity, drift, or availability gap in
the trusted base; **Low** = documentation/consistency debt.

- **F1 (High, patched). Goal polarity acceptance semantics were underspecified.**
  `sat_encoding.md` defines both `AssertFalseForRefutation` and
  `AssertTrueForConsistency`, and architecture 15 said only that `final_goal`
  records "the target formula to refute or prove". Nothing stated that *proof*
  acceptance of a proof obligation requires the refutation polarity. A producer
  could select consistency polarity for a VC whose premises entail `¬goal` and
  obtain UNSAT — i.e., certify a refuted goal as proved. Patched in this
  change: architecture 15 (en/ja) now binds goal polarity to the target
  obligation's check kind from the caller's immutable context and makes a
  mismatch `context_mismatch`. Corpus:
  `fail_certificate_sat_goal_polarity_mismatch_001`. The checker-side B4
  acceptance binding is implemented by `mizar-kernel` task 30, including
  fail-fast `final_goal.polarity` rejection and proof-policy refusal to trust
  accepted consistency checks as proof obligations. The producer-side
  `mizar-vc` handoff declaration/rejection gap was closed by `mizar-vc` task
  27.
- **F2 (High, patched). Non-imported source bindings were not
  verifiable from the specified context.** `FormulaEvidenceContext` carries
  imported axioms/theorems only. Local-hypothesis, cited-premise, and
  generated-VC-fact entries bind nonzero ids and an *opaque producer-owned*
  provenance payload — the kernel as specified can check shape and target
  binding but cannot check membership in the actual VC's local context or
  generated-fact set. An ATP-side producer (a different, untrusted channel from
  `mizar-vc`) could therefore label an arbitrary formula — including the goal
  itself — as a local hypothesis (edge case 5). Patched across the Step 1
  producer/consumer pair:
  architecture 15 (en/ja) now requires context identity to cover non-imported
  source bindings before such entries can be accepted, with fail-closed
  behavior until the verification data exists. The producer-side schema now
  separates the canonical formula-envelope hash from the task-28
  `context_identity_hash()`: the context payload binds each local/VC-fact row
  to the target VC and the opaque `mizar-vc` canonical formula-envelope
  handoff hash. The kernel must not recompute that canonical handoff hash from
  `ParsedKernelEvidence::canonical_hash_input()` because the parser hash input
  is the binary evidence envelope, not the `mizar-vc` handoff renderer; task 31
  instead verifies target/row membership and recomputes the task-28
  context-identity hash from the documented line grammar before acceptance.
  Regression coverage includes valid local/cited/generated rows, missing
  identity, stale target/hash/row payloads, duplicate rows, a goal labeled as a
  local hypothesis without a matching immutable row, and the task-28 golden
  context-identity line grammar.
  Corpus:
  `fail_certificate_symbols_unverifiable_local_hypothesis_001`.
- **F3 (Medium, deferred by design). No exact solver step budget in the trusted
  SAT wrapper.** `sat_checker.md` records that `batsat` 0.6.0 exposes no stable
  conflict/propagation budget, so only size limits guard solve time. This
  cannot produce unsound acceptance but is an availability gap inside the
  trusted base (checker `timeout` cannot fire during solving). Keep the
  deferral explicit and revisit when a dependency exposes a deterministic
  budget API. Corpus covers the enforceable side:
  `fail_certificate_resources_*`.
- **F4 (Medium, patched). Architecture 15 evidence field list drifted from the
  implemented v1 envelope.** The `KernelEvidence` sketch listed
  `imported_axioms` / `imported_theorems` as top-level sections and omitted
  `symbol_manifest`, `variable_manifest`, and `provenance`, while the task-25
  envelope has no imported-fact sections (imported facts are source bindings
  plus caller context). Aligned in this change (en/ja).
- **F5 (Medium, patched). Fingerprint collision-resistance requirement was
  unstated.** Current fingerprint algorithms are exact canonical bytes, but
  nothing prevented a later weak digest from being registered, which would
  make imported-fact identity spoofable. Constraint added to architecture 15
  (en/ja).
- **F6 (Medium, resolved by `mizar-kernel` task 33 paired with `mizar-vc`
  task 29). Imported-statement projection replaces the fingerprint-equality
  rule.** Corrected formula evidence now keeps architecture-18 imported
  statement fingerprints distinct from kernel formula-tree fingerprints and
  requires a canonical projection payload plus matching caller context before
  SAT encoding. Stale, noncanonical, or context-mismatched projections fail
  closed.
- **F7 (Medium, resolved by `mizar-test` task 21). Corrected-path rejection
  vocabulary.** The required-soundness-case registry now keeps legacy
  `soundness.certificate.invalid_sat_proof` for audit-mode resolution replay
  and adds `soundness.certificate.invalid_sat_refutation`,
  `soundness.certificate.context_mismatch`,
  `soundness.certificate.missing_provenance`, and
  `soundness.certificate.unsupported_legacy_certificate` for the corrected
  path. Existing corrected-path certificate sidecars use `domain =
  "certificate"` and the new stable keys without changing payloads or
  rejection behavior, so architecture 20's invalid SAT refutation and
  unsupported legacy-certificate coverage is pinned in the required-case
  registry.
- **F8 (Low, resolved by `mizar-test` task 22). Directory naming drift.**
  Architecture 20 now lists `tests/certificates/` as the canonical certificate
  and kernel-evidence corpus root, matching the implemented `mizar-test`
  layout and this corpus. The retired audit-draft name
  `tests/kernel_evidence/` is kept only as historical context where needed.
- **F9 (Low, resolved by `mizar-kernel` task 34). Legacy tautology-marker
  semantics are pinned to audit-only replay.** The marker remains reachable
  only under the explicit legacy migration/audit profile. It may be reported as
  a zero-literal checked step, but it is not an `empty` contradiction, cannot
  populate trusted `final_goal` or `used_axioms`, and a final goal that points
  at the marker rejects as `invalid_sat_proof`. Mislabeling still weakens
  premises only and cannot strengthen acceptance.

## Reduct-View Re-Audit (task 35)

The `mizar-core` template-encoding audit replaced flattened structure widening
with explicit reduct/view terms for Chapter 5/13 structure views, and task 27
implemented the explicit-payload core lowering. Rechecking the kernel
soundness argument against that encoding found no kernel invariant change and
no certificate corpus sidecar change.

The reason is local to the existing F-class formula invariants: the kernel's
atom identity is the canonical byte encoding of the normalized atom, including
the full subject term. Once upstream evidence writes the view choice into the
term (`view_{D->B}(x)` or the corresponding ordered view path), attribute
predicates and selector atoms over different views are already different
kernel atoms. The predicate remains atomic per subject; the subject is no
longer assumed to be the unviewed source expression. The view functor and path
choice are caller/producer-supplied normalized term symbols that must be
authorized by the evidence manifest like any other term symbol; they are not
derived by kernel-side `qua` resolution.

Task 35 therefore records the following boundary:

- the kernel accepts or rejects only the normalized atom/formula bytes and
  immutable-context provenance it receives;
- it must not insert, infer, erase, or equate reduct/view paths;
- source-derived view availability, selector extensionality facts, and exact
  instance guard formulas remain checker/core/VC producer obligations until
  real payload extraction exists;
- `tests/certificates/` sidecar invariant references remain valid because no
  invariant id or rejection category changed. The template view-leak seeds stay
  inactive source-semantic corpus rows until the Step 5 source-derived runner
  can produce real evidence.

## Algorithm Return And Inhabitation Rules

These local rules are outside `check_kernel_evidence`; their success is not a
certificate acceptance. Here **contract E1** means
[§20.13.1](../../../spec/en/20.algorithm_and_verification.md#20131-normal-return-relation-and-contracts),
not envelope invariant E1 above. The bounded source example is
[`idalgo`](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz).
The [checker API](./checker.md#bounded-varsole-return-local-validation) owns
the exact input profiles; the argument below separates their logical premises.

### Local derivations and premises

Parameters are immutable ([§20.1.2](../../../spec/en/20.algorithm_and_verification.md#2012-parameters-and-return-type));
`return e` exits with `e` ([§20.2.6](../../../spec/en/20.algorithm_and_verification.md#2026-jump-statements-return-break-continue-fail)).
For the symbolic return rules, Kernel checks one parameter `a`, a distinct result,
the sole owned `Return(Var(a))`, roles, resolvable guards and absence of errors,
diagnostics and ghost effects. The sole context must be the parameter guard
`object(a)`. It refuses term cycles before rebuilding the CFG and checks the
algorithm/flow association. Call this the symbolic profile; its result guard
need only resolve unless the typing rule adds the object check.

| Rule | Derivation and additional premises |
|---|---|
| `check_sole_return_var` | Conditional operational evaluation: the sole environment binding matches the parameter/guard IDs and its opaque value is returned unchanged. The caller must premise initialization and semantic guard satisfaction; Kernel checks neither. This rule checks the sole-return shape, but does not rebuild/authenticate CFG or require object guards. |
| `check_instantiated_algorithm_returns` | Under the symbolic profile, witness `Var(a)` and definition-free input/result both `a` derive only `returns(a,a)`. There is no opaque environment premise and no original existential conclusion. |
| `check_algorithm_returns_existential` | Original result is `(r,None)` with `r != a`. Replace only that result by input and check the instantiated child in the same call. Since context is exactly `object(a)`, `r` is absent from its free variables; witness substitution and existential introduction are capture-free. |
| `check_object_inhabitation_witness` | Independently of any algorithm/CFG, body is `object(r)`, witness is `Var(a)`, `r != a`, and child and sole context both resolve to `object(a)`. Assumption, atomic substitution and existential introduction derive `exists r. object(r)` under `object(a)`. This establishes inhabitation for every such typed input, without assuming normal return or `requires`. |
| `check_algorithm_return_typing` | Symbolic profile plus object guards on both Core input/result variables, fresh result binder and exact atomic conclusion. Every return is `a`, so `returns(a,r) -> object(r)` follows from `object(a)`, independently of E4 existence. |
| `check_algorithm_return_single_valuedness` | Two relations share algorithm/flow/statement/input; ordered definition-free results and equality match distinct binders, both different from `a`. Each return equals the same immutable input, hence `r=s`. This is independent of typing, `ensures` and E4 existence. |

Existential introduction uses [§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding).
The retained existential/inhabitation results bind checked Core inputs in the
producing call. Neither a retained result nor a schema number authenticates a
source request or grants policy eligibility.

### Caller obligations and generalization limits

VC must authenticate original generated goals, binders, ordered projections and
context before local checking. Proof's same-call original identity regeneration
and whole raw-slice comparison associate that checked request; source/Core/CFG
association is not supplied by a detached tuple or scalar. Callers still own
current source/module/snapshot/dependency and policy association. See the
[VC original descriptors](../../mizar-vc/en/generator.md#original-e1-typing-descriptor)
and [Proof associations](../../mizar-proof/en/status.md#original-e1-single-valuedness-request-identity-association).
The opaque-value validator additionally retains its explicit environment premises.

The three contract-E1 duties remain separate: returned-result typing,
single-valuedness for the same complete input, and inhabitation on **all** typed
inputs wherever return typing is asserted. Object inhabitation proves no
algorithm return; typing or uniqueness alone proves no existence. E4 proves
normal-return existence, not E2 body correctness; a value equality does not imply
`returns`. Local successes do not introduce symbols or accept a whole definition;
the [bounded accepted-definition boundary](../../mizar-core/en/mvm_correspondence.md#bounded-accepted-definition-boundary)
remains separate.

These arguments do not generalize to arbitrary/dependent return types, extra
parameters or premises, mutable/local/ghost values, calls, branches, loops,
Pick, recursion, reflection or recovered flow. Syntax-bearing inputs retain
Adm/InputOK and the same complete environment; no environment interpretation
is provided here. The [bounded cycle refusal](checker.md#symbolic-instantiated-algorithmreturns-child)
before CFG traversal does not provide general-cycle safety or total validation of arbitrary malformed Core.
Open/Deferred obligations and unknown/incomplete, reuse-ineligible slices remain;
R3-Q2/R5-Q2 and G/RESERVED/unassigned decisions stay with the owner.

### Rejection corpus

The direct-rule and authenticated-handoff corpus lives in
[`source_algorithm_return.rs`](../../../../crates/mizar-test/src/runner/proof_verification/term_proof_tests/source_algorithm_return.rs),
separately from the certificate sidecars above. It checks refusal rather than
conferring broader source acceptance:

Test names below have the prefix `source_algorithm_`.

| Rule family / regression suffix | Rejected mutations |
|---|---|
| Conditional sole return: `sole_return_var_refuses_environment_mismatch_without_output`, `sole_return_var_refuses_other_roles_and_executable_bodies`, `sole_return_var_refuses_corrupt_core_and_absent_algorithm` | Missing/duplicate/extra bindings, guard/variable mismatches, role drift, errors/ghost effects, non-variable/void return and additional statements. Invalid owner references are refused by Core construction. |
| Instantiated child: `e4_instantiated_kernel_refuses_wrong_child_and_resolved_guards` | Wrong witness/input/result/context, definition-bearing values, wrong flow/statement/owner, unsupported body and cyclic terms. |
| Original existential: `e4_existential_kernel_requires_original_binder_and_rechecked_child` | Wrong/capturing binder, original-result definition, mismatched witness/context/CFG; retained-result refusal follows the same check. |
| Object inhabitation: `object_inhabitation_checks_resolved_child_context_and_substitution` | Wrong body/binder/type, non-variable or capturing witness, missing/extra context and mismatched child/context guards; distinct IDs with equal resolved meaning succeed. |
| E1 typing: `typing_kernel_requires_exact_relation_conclusion_and_object_guards` | Wrong result binder/definition/conclusion, non-object or wrong-subject Core guards and inherited symbolic-profile failures. |
| E1 single-valuedness: `single_valuedness_kernel_requires_matching_relations_and_guarded_body` | Aliased/capturing binders, swapped equality, result definitions, mismatched relation projections and inherited profile failures; a resolving non-object output guard still permits uniqueness. |

Authenticated VC/Proof tests additionally mutate source, check, Core, CFG, guards,
role and identity inputs, and check schema/delegate parity and whole-slice
association. These tests support the bounded argument; they do not establish
generic evidence parsing, whole-definition adoption or general cycle safety.

## Impact On Crate TODOs (report only; revisions are follow-up tasks)

- `doc/design/mizar-kernel/en/todo.md`: candidate new tasks — (a) B4
  goal-polarity binding in the corrected check service is implemented by task
  30; (b) context-identity verification for non-imported source bindings (F2)
  is implemented by task 31, using an immutable context payload that carries
  the opaque `mizar-vc` canonical formula-envelope handoff hash plus task-28
  `context_identity_hash()`; (c) revisit the solver step-budget deferral (F3).
  The imported-statement projection that lifts the fingerprint-equality rule
  is implemented by task 33, paired with `mizar-vc` task 29.
- `doc/design/mizar-vc/en/todo.md`: producer-side goal-polarity declaration
  and consistency-polarity rejection is resolved by task 27; producer-side
  context-identity payload production for local/VC-fact verification is
  resolved by task 28.
- `doc/design/mizar-test/en/`: the required soundness-case registry and
  layout/expectation docs now include corrected-path rejection reasons (F7).
  The corpus root naming drift (F8) is resolved by task 22.
- `doc/design/mizar-core/en/template_encoding_audit.md`: the F1/F3 kernel
  follow-up is resolved by task 35 with the docs-only conclusion above; no
  kernel source change or corpus sidecar rewrite is required.

## Constraints And Assumptions

- This document records the audit baseline as of the architecture 15
  post-closeout correction; later schema tasks must update the invariant
  enumeration in the same change that alters checking semantics.
- The reject-first corpus under `tests/certificates/` references invariant ids
  from this document in its sidecar notes; renaming an invariant requires
  updating those notes in the same change.
- Nothing in this document weakens a module-spec prohibition; where this
  document and a module spec disagree, the stricter statement wins and the
  disagreement is a documentation bug to fix.
