# Backend-Free Instance Finder

Canonical language: English; [Japanese companion](../ja/instance_finder.md).
Authority: specification §21.7.1–§21.7.5 and [architecture 10](../../architecture/en/10.atp_backend_integration.md#evidence-extraction-by-instance-finding).

## API and boundary

`instance_finder::find_instance_evidence(&AtpProblem, &EncodedBackendProblem, &VcKernelEvidenceHandoff, Option<[u64; 4]>, Option<&[String]>) -> Result<Option<CandidateKernelEvidence>, String>` searches without a backend. `CandidateKernelEvidence` reexports the existing `BackendCandidateEvidence` transport; it grants no accepted proof status.
The structured problem must reproduce the entire encoded input and agree with the original local handoff's target, source formulas and provenance. Supported inputs use local formula evidence, prefix universally quantified premises and an unquantified goal, including free variables matched to original Kernel variable IDs; type guards must duplicate an authenticated premise exactly; encoded properties, existing substitution payloads and unsupported formula/term shapes fail closed. No premise outside the encoded problem may enter the evidence.
Advisory used-premise labels only restrict search to actual premise labels; unknown labels and conjecture labels are invalid. Backend traces, logs and reports supply no formulas or trusted facts.

## Scoped theorem correspondence

The [bounded theorem producer](./translator.md#source-theorem-scoped-sequent) also admits zero external axioms and one original local guard with a universally quantified guarded reflexive conjecture. Match its antecedent and consequent to the original local guard and goal through one binder/manifest-variable association. Require the exact primitive handoff-bound metadata suffix and consistent canonical source/module/binder prefixes, role/source rows and generated-binder association; those opaque Core identities remain agreement metadata rather than independently authenticated origin claims.
Keep the original local guard, goal, context and provenance in the evidence wire, with no premise substitution. The shared local variable is a rigid equality-search term, charged against the term limit but never inserted into the ground substitution domain. The exact sufficient limits are `[1,0,1,2]`; absent limits or insufficient term, equality-name or query limits return no evidence. General quantified conjectures and non-reflexive scoped goals remain unsupported. The existing guarded backend route may consume this actual finder result; Driver registration remains separate.

## Search and limits

The caller passes [verifier-policy limits](../../mizar-proof/en/policy.md#instance-search-limits) unchanged. None returns no evidence; Some preserves literal counts including zero. Coordinates bound distinct observed/generated ground terms, premise-instantiation candidates (including empty substitutions of ground premises), named equality-instance candidates and kernel/SAT checks. Exhaustion yields no evidence.
Goal variables are rigid equality-search terms charged against the term limit and excluded from premise substitutions. Distinct ATP goal variables must match distinct Kernel variable IDs.
Substitution domains contain the existing observed closed subterms; named equality search also uses the finitely generated instance subterms without extending that domain. Complete structural matches of premise atoms to observed ground atoms take priority, with consistent repeated-variable bindings and domain checks; unmatched and partial patterns retain lazy deterministic Cartesian fallback. Duplicate substitutions and redundant symmetry, transitivity and congruence names are omitted: identical arguments are tautological or covered by the preceding reflexivity instances. Reflexivity remains available, including rigid goal terms. Only named equality instances are supplied; the kernel constructs their formulas.
Kernel/SAT queries check cumulative additions in deterministic batches of eight, including a final partial batch before exhaustion; an unchanged wire is not queried again. The four limits still count actual distinct terms, premise candidates, equality names and Kernel queries. Batching and ordering can change which proof fits a fixed search budget. No incremental SAT state enters the trusted boundary.
Original source/provenance and goal bindings remain in the local wire. Every returned candidate has passed the ordinary kernel evidence checker against the original handoff context. Consumers must retain their own normal kernel acceptance and policy checks.
Backend extraction, portfolio execution, source-language extraction completeness, proof witnesses, publication and cache reuse remain separate. The rejecting task-29 joint corpus is unchanged.

## Tests

The translator tests build real structured/encoded problems and local wire: first-order instantiation; a congruence/transitivity equality chain; backend-free deterministic runs through both encoders; literal limits and exhaustion; independent kernel acceptance of every emitted candidate; stale inputs and forged reports. Matching, fallback, duplicate suppression and batch boundaries have focused regressions and an opt-in geometric profile recording time and Kernel-validated proof success. No backend success report substitutes for kernel acceptance.
