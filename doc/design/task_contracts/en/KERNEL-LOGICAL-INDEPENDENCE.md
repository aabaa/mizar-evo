# Task KERNEL-LOGICAL-INDEPENDENCE: Separate logical checking from source assurance

Canonical language: English; [Japanese companion](../ja/KERNEL-LOGICAL-INDEPENDENCE.md).
Status: frozen design/audit; full tier; implementation conditional on concrete findings.
Owner: [mizar-kernel](../../mizar-kernel/en/00.crate_plan.md); consumers: Core, VC, Driver, Proof.
Authority: [§21.7.1](../../../spec/en/21.source_code_annotation_and_atp.md#2171-minimum-kernel-architecture-and-de-bruijn-criterion), [§7.8](../../../spec/en/07.modes.md#78-correctness-conditions), [§17.3.4](../../../spec/en/17.clusters_and_registrations.md#1734-inhabitation-evidence-and-existential-registrations).
Dependencies: finalized [B1](./VC-PREMISE-ADMISSIBILITY.md) at `b43ef856f` and [B2](./DEF-INTRODUCTION-ORDER.md) at `5e913532f`; consume their audits without importing unrelated branch changes.
Reuse [soundness argument](../../mizar-kernel/en/soundness_argument.md), P6 native-rule inventory and [FOL boundary design](./FOL-OBLIGATION-EXPORT.md); preserve P6→P13, VC53 and existing owner gates.

## Frozen scope
State a conditional logical theorem for the actual supported formula/profile and goal polarity: acceptance of well-formed evidence for the exact sequent entails its goal under stated admissible assumptions, conditional on encoding, substitution, equality and SAT correctness. The Atom/Not/And/Or evidence API is not a complete quantified FOL calculus.
Distinguish exact context/identity matching, logical validity, and authority of every premise at its actual scope/state/site/signature stage. No source guarantee follows from a valid implication with an unjustified false premise. Genuine scoped contradiction hypotheses remain legitimate.
Inventory current acceptance entry points, legacy/equality/native Algorithm routes and future theory hooks. Separate logical replay from parsing, provenance/admission, source-specific semantic replay and Proof/Artifact/cache composition. Record checked, trusted/assumed and unsupported boundaries; do not duplicate P6's rule audit or claim verified production from reference-checker soundness.
Consume B1 origins/support and B2 introduction conditions: no pending/failed claim, premature defining axiom, self-justification, retroactive registration or stale environment may acquire source authority through hashes or logical validity. Translation validation remains independent of trusted caller admission.
Assess existing module/API separation before proposing a crate split. Logical evidence must be callable without source resolution, type inference or CFG construction; native rules remain explicitly trusted until checked refinement exists. Keep source checks and fail-closed context/provenance admission. Do not move checks into untrusted producers, add unchecked axioms, expand the calculus or create a speculative crate/API.
Coordinate [PERF-D07](./PERF-D07.md): current SAT search stays trusted until separately reviewed certificate migration; retain formula/CNF and admission obligations. Reachable trusted code differs from crate LOC; a small logical core is a research target, not a line-count gate.

## Deliverable and correction boundary
Record paired EN/JA classification and the conditional theorem in the existing soundness argument. Initial gap is architectural clarification, not a demonstrated production defect. Retain implementation if existing separation suffices. Only concrete supported-path findings justify bounded corrections or missing targeted tests; freeze a bounded owning contract before any acceptance-boundary change. Language-specification intent changes stop for Muse.
No new mandatory pipeline, full-build duplication, owner-gate activation or coverage-audit credit. Do not edit specification, test intent, AGENTS.md or protocol documents.

## Audit matrix and exit
Six classes (cap six; an extra case requires a cited authority):
1. Supported source-independent formula evidence: valid refutation accepts under its exact assumptions; no source semantics executed.
2. Malformed/wrong target/context/polarity/import evidence: reject or policy-taint as specified; identity alone grants no premise truth.
3. Equality/substitution: only supported validated instances and capture-avoiding replay; unsupported rules reject.
4. Native source/Core/CFG mismatch: reject through existing semantic rules/adoption; native success alone grants no whole-source acceptance.
5. Premise/introduction authority: consume B1/B2 supported, fixture-only and unsupported classifications; preserve contradiction scope and prerequisite stages.
6. Policy/status/reuse/legacy: assumed, external, diagnostic and audit-only outcomes never become unqualified logical verification.
Map existing tests to these classes; add tests only for concrete supported gaps. Record missing genuine producers without claiming E2E coverage.
Reviews: independent specification/test intent before freeze, then sufficiency, precision, removable volume and source/document consistency; task-scoped full gates and quality scoring.
Verification: both complete lint_policy suites and changed-document local links/fragments for documentation; executable corrections additionally require fmt, all-target/all-feature Clippy, owner tests and representative E2E. Full cargo test only on cadence trigger; no push.
Exit: reviewed classification, explicit theorem/native boundary, remaining assumptions and unsupported paths; bounded findings resolved or owner-local successors identified. No general source-soundness or verified-production claim.
