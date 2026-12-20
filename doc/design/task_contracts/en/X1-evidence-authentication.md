# Task X1-evidence-authentication: staged evidence authentication design

Canonical language: English. Japanese pointer: [../ja/X1-evidence-authentication.md](../ja/X1-evidence-authentication.md).

Status: design proposal; full tier. Primary owner: [reasoning architecture](../../architecture/en/08.reasoning_boundary.md#staged-evidence-handoff-x1-design-proposal).
Consumers: Checker/VC, ATP, Kernel and Proof; no client implementation is delivered.
Owner indexes: [Kernel](../../mizar-kernel/en/00.crate_plan.md), [Proof](../../mizar-proof/en/00.crate_plan.md).

Authority: [X1](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7866840953),
[Y3/Y5](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7867329998),
[S7 B1](https://github.com/aabaa/mizar-evo/pull/202#issuecomment-7866628951),
[§21.7](../../../spec/en/21.source_code_annotation_and_atp.md#2171-minimum-kernel-architecture-and-de-bruijn-criterion),
[§16.5](../../../spec/en/16.theorems_and_proofs.md#165-proof-justification-by),
[§20.4.2](../../../spec/en/20.algorithm_and_verification.md#2042-inline-assertions),
[§23.5.1](../../../spec/en/23.package_management_and_build_system.md#2351-mizirjson-artifact-format).

Scope: define the staged producer/checker handoff, exact obligation binding, scoped
substitutions, dependencies, deterministic/ATP evidence and fail-closed refusal.
The paired architecture section owns these details, migration stages and the twelve-family
acceptance matrix. Formal #138 C4 and #133 are fixed concrete inputs linked there.
The native search/evidence boundary is design drift; missing integrated evidence checks are
an implementation/test gap. #133's pinned syntax issue remains Formal-owned.

Forbidden: implementation, inference-rule, supported-input, diagnostic, pin, TCB, policy,
test-expectation or coverage-credit changes. No spec coverage audit status changes follow.
Lower-stage production, independent witness checking, integration, measurement and activation
require separate dispatches and their prescribed reviews. Owner retains activation decisions.
Design agreement cannot satisfy C4 or certify either Formal proof at its pinned standard.

Required review: dedicated soundness/trust specialist and one combined independent review
of intent, sufficiency, scope/volume, bilingual consistency and final evidence.
Verification: prose-only exception; check facts, source references, links/fragments,
paired ownership and document limits plus `git diff --check`, including the whole PR.
No executable or verification inputs change. Exit: reviewed English blob equals staged blob,
Draft PR targets main and Issue #30 receives the requested X1 summary; no merge or activation.
