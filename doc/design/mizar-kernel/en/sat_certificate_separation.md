# SAT search and certificate checking separation

Canonical language: English; [Japanese pointer](../ja/sat_certificate_separation.md).
Owner: [Kernel plan](00.crate_plan.md). Authority: [specification §21.7.2–§21.7.5](../../../spec/en/21.source_code_annotation_and_atp.md#217-atp-integration) and [roadmap sequencing](../../performance_optimization_roadmap.md#priority-and-sequencing-exceptions).

## Decision

Retain trusted SAT re-search. Prefer hinted LRAT as the next certificate experiment, without selecting a production format or authorizing a replacement. Design readiness is independent of generalized Step 7; adoption requires a separate authorized specification/acceptance decision and validated implementation. No current evidence, canonical encoding, dependency, limit or acceptance rule changes here.

The current [service](../../../../crates/mizar-kernel/src/checker.rs) authenticates target, polarity, formula context and imports, independently constructs instances/CNF, then accepts only the [trusted wrapper](sat_checker.md)'s UNSAT result. Its trusted base includes pinned `batsat` and `bit-vec`, in addition to formula authentication, substitution/equality validation, encoding and policy. A solver's success report is insufficient.

Available inputs are PERF-A01/A06 measurement conventions and genuine routes, PERF-D03's bounded candidate search, and PERF-D04's formula/SAT processing at branch `perf/perf-d04`, revision `a234272ed4cccc43c1358ff0815a2d7435bd5848`. Its branch is an evaluation input, not an integration prerequisite. Cross-context encoding reuse remains excluded.

## Alternatives

| Route | Search and trusted checking | Cost and failure considerations |
|---|---|---|
| Current re-search | Kernel trusts the pinned solver over its own CNF | No proof transfer/parser/database; repeats search and retains solver state; exact conflict/propagation budgets remain unsupported. |
| Explicit resolution | Untrusted producer lists parents/pivots; Kernel checks each resolvent | Simple local rule, but potentially large logs and substantial producer instrumentation; solver preprocessing may need richer proof rules. Legacy resolution evidence remains unsupported. |
| DRUP / DRAT | Untrusted clause additions/deletions; checker establishes RUP, or RAT for DRAT | Easy producer interface; unhinted propagation and RAT checks can perform substantial search/scanning. A RUP-only checker is sound but incomplete for general DRAT. |
| LRAT | Untrusted solver/elaborator supplies clause IDs and propagation/RAT hints; Kernel validates them | Preferred experiment: explicit checking work and a potentially smaller trusted algorithm. Proof size, clause database, hint validation and RAT completeness still cost time/memory. |
| FRAT to LRAT | Untrusted solver logs richer events; untrusted elaborator supplies LRAT | Candidate producer pipeline when supported; elaboration is additional work outside Kernel, not trusted evidence by itself. |

The [LRAT paper](https://www.cs.cmu.edu/~mheule/publications/lrat.pdf) motivates hints and certified checking, and explains the limitations of resolution-only logging. [DRAT-trim's format description](https://github.com/marijnheule/drat-trim) defines RUP/RAT and deletions. The [FRAT paper](https://lmcs.episciences.org/9357) describes solver/elaborator communication. These support format comparison, not a performance claim for this repository or verification of a future Rust implementation.

## Proposed independent boundary

This is an inactive design for a later experiment. ATP retains candidate selection and search. A producer may encode the candidate using the existing encoder and run an untrusted proof-producing solver, optionally followed by an untrusted elaborator. Kernel must still authenticate the formula/substitution package and independently reconstruct exactly the original CNF before checking any proof. No producer-supplied clause, target hash, simplification or cached success becomes authoritative.

Bind the proof profile to the expected target, formula/dependency context, effective Kernel/policy profile, encoding/schema versions and exact reconstructed canonical SAT input. An untrusted digest is only a comparison claim; it cannot authenticate formulas or replace reconstruction. Initial clause IDs must map to the Kernel's ordered original clauses, including duplicates and units. Preprocessing, renumbering or elimination must be justified by checked steps or a separately validated mapping; never silently accept a different DIMACS problem.

The trusted base would retain authentication, substitution/equality rules, CNF encoding, binding, policy and deterministic resource accounting, and add proof parsing and a small checking algorithm. Solver heuristics, proof generation and elaboration would be untrusted. Trust reduction is conditional on auditing that checker and its dependencies; fewer source lines or a proof assistant result for another implementation is insufficient.

For LRAT, hints identify work but do not assert its correctness. Check that referenced clauses exist and remain active, propagation really becomes unit/conflicting, and every required RAT resolvent is covered. The checker must independently establish completeness over active clauses containing the complementary pivot; trusting a supplied subset is unsound. Require a justified empty clause. A RUP-only pilot must reject unsupported RAT steps, not interpret them as RUP or omit them.

## Rejection and resource obligations

These are future Kernel obligations, not newly exercised production behavior:

| Input/failure | Required outcome |
|---|---|
| Wrong target, context, version, CNF or original-clause mapping | Reject before granting proof authority, even if the proof establishes some other UNSAT problem. |
| Invalid integer/terminator, truncation, unknown command, trailing material or missing empty conclusion | Reject the whole object; no partial success or backend-success fallback. |
| Reused/forward/missing/deleted IDs, bad hints, invalid resolvent or omitted RAT obligation | Reject; supplied hints and deletion lists confer no facts. |
| Invalid/out-of-profile literal or fresh variable | Reject unless a separately specified proof profile validates and bounds such extensions. |
| Solver/elaborator crash, SAT/unknown, malformed output or exhausted limits | No accepted certificate. Current ordinary evidence may still use the unchanged current path. |

Bound raw proof bytes, steps, clause width, active clauses/literals, variable/ID magnitudes, hints and total inspected literals/propagation work. Use checked arithmetic and bounded storage, never allocation indexed directly by an attacker-controlled sparse ID. Count work deterministically, including repeated hints and RAT occurrence scans; no wall-clock acceptance limits. A streamed parser still needs an active clause database, so streaming does not imply low memory. Parser/checker errors and resource exhaustion must fail closed with reviewed diagnostic mapping.

## Measurement decision and limits

Use the existing D04 repeated-formula UNSAT and repeated-formula/equality SAT fixtures before expanding workloads. Its repeated UNSAT shape exposes a root-propagation contradiction, suitable for setup and cost accounting but unable to characterize long learned-clause proofs. Existing `batsat` callbacks expose learned clauses; they do not provide a complete adopted certificate interface. The external reference RUP subset provides no Kernel acceptance or general DRAT/LRAT assurance.

| Interval | Required distinction |
|---|---|
| Candidate search | D03 already includes ordinary Kernel SAT queries. A final certificate does not remove all candidate-screening calls. |
| Input preparation | Measure authentication/encoding separately from decoding the benchmark envelope and DIMACS serialization. D04 preserves input identity. |
| Search / generation | Compare identical CNFs, options and clause loading with/without recording; report loading, solve/capture and proof serialization separately. |
| Transfer / checking | Separate local write/copy/read, proof parsing and independent replay. Local file/cache timing is not IPC, network or artifact-publication cost. |
| Memory / determinism | Record fresh-process peak RSS, proof/CNF bytes, active database dimensions and repeated output identities; process RSS is not allocator accounting or concurrent pipeline peak. |

Compare total current cost (candidate search, evidence transfer, Kernel authentication/encoding and trusted SAT) with all additional certificate generation/elaboration/transfer/parsing/checking work. Reuse of an existing search result may reduce incremental generation cost only when demonstrated. Encoding and binding do not disappear. Report unsupported phases as unmeasured; never extrapolate LRAT or RAT checking from empty/RUP proofs, or end-to-end speedup from component timing. Use A01/A06 provenance, separate compilation/runtime and raw logs outside documentation; host load, cache state and sample limits constrain conclusions.

## Compatibility and next experiment

The normal formula/substitution evidence family and legacy-proof rejection remain authoritative. Preserve current `used_axioms`, provenance, witness/publication and cache-promotion rules; proof hints cannot minimize dependencies or transfer acceptance between different instantiations. Any stored proof needs a separately specified version/profile and binding; nondeterministic solver logs must not silently alter canonical artifacts. Kernel 32 remains triggered only by a pinned solver version change.

Next, evaluate a pinned complete solver-to-LRAT pipeline over genuine available CNFs with learned-clause and, where supported, RAT obligations. Include SAT controls, mutated binding/hints/deletions, long proofs and deterministic exhaustion. Missing genuine inputs or tooling remain explicit gaps rather than generalized Step 7 work in this unit. Require independent checking in Kernel, dependency/soundness review, compatibility decisions and existing regression gates before any adoption; a benchmark-only external checker cannot authorize it.
