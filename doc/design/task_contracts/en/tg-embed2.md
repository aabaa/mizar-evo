# Task tg-embed2: Processor builtin TG authority record
Canonical language: English. [Japanese pointer](../ja/tg-embed2.md).
Full tier. Owner [mizar-resolve](../../mizar-resolve/en/00.crate_plan.md#task-index).
Consumers: S-LOCAL and X-BASE. Prerequisites: S-PKG, local R0 and the
[exact Owner approval](https://github.com/aabaa/mizar-evo/issues/32#issuecomment-7681362312).

## Frozen boundary

Implement the approved [TG record](../../spec_32_tg_membership.md#canonical-candidate-and-basis)
as a processor builtin, never a Base-supplied artifact or separate transport.
Apply types §3.4, predicates §9.9.2, prelude §12.3.2, membership §14.5.3 and
virtual-module identity §23.2 in the [English specification](../../../spec/en/00.index.md).
The absent executable binding is a source gap. The historical X-BASE packet
has edition 2025 and pending authority; it cannot confer compatible 2026 reuse.

The resolver's [identity owner](../../mizar-resolve/en/resolved_ast.md#stable-identity)
owns a private literal containing the unchanged approved canonical JSON.
`builtin_tg_interface` returns its bytes and recomputed approved digest or None
on inconsistency. `TgDeclarationIdentity::from_builtin` accepts only the exact
edition, digest, module and declaration selector; private fields prevent
caller-created identities. Accessors expose the module tuple and selector.
Existing Cargo module/symbol identities remain separate.

Inspect the sealed X-BASE declarations against this builtin using the existing
Foundation test harness. Preserve original bytes, source identities, guards,
operand order and sign. An explicit inspection correspondence is not source
admission or a migration of the historical edition. No new pin or transport.
No automatic prelude installation, resolved-reference claim, coherence or
Kernel inference is introduced. S-LOCAL final acceptance still requires its
verified integration and applicable compatible X-BASE source. Foundation
derivations and Kernel encoding/inference review remain with their owners.
No specification, fixture, expectation, trace or coverage-credit changes.

## Matrix and exit

Cap six inspection/regression cases in resolver and existing foundation_pin:
1. Embedded bytes reproduce the immutable Owner-approved record and digest;
   verify canonical serialization and all declaration/basis fields.
2. Exact selectors produce distinct deterministic keys on repeated calls.
   Source alias routing remains with S-LOCAL, reusing the same identity.
3. Missing, stale or foreign edition/digest/module/selector refuses identities.
4. Mutated semantic content fails builtin validation; no override input exists.
5. Sealed X-BASE subset and Boolean declarations correspond to the designated
   root, static types, ordered operands and polarity without becoming primitives.
6. Historical edition/pending authority refuses compatible reuse even when
   spellings agree; changed source, mapping, sign and guards remain refused.

Require independent contract, dedicated TG/trust and combined final review.
Run fmt, affected/workspace Clippy, resolver and foundation_pin tests, both
policy suites, links and a genuine-solver full run for the trust-boundary trigger.
Exit with the builtin binding and bounded correspondence checks; no final
S-LOCAL, theorem, certification or coverage acceptance follows.
