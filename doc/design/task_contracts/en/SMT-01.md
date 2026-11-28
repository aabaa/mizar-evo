# Task SMT-01: Theory mapping design

Canonical language: English; [Japanese pointer](../ja/SMT-01.md).
Status: frozen design-only unit; gate tier: full (new theory/trust-boundary design, no reviewed family predecessor).
Owner: [atp plan](../../mizar-atp/en/00.crate_plan.md); consumers: Core, Checker, Kernel, Proof.
Dependencies: owner decision G-SMT-OWNER-REVIEW (2026-11-28, immediate mizar execution); implementation requires separately reviewed contracts.
Authority: [soft types §3.7](../../../spec/en/03.type_system.md#37-logic-encoding-details), [partial domains §10.4](../../../spec/en/10.functors.md#104-partial-functions-and-assume), [functor guards §§10.12.3–6](../../../spec/en/10.functors.md#10123-means-definitions-as-unique-existence), [ATP evidence §21.7](../../../spec/en/21.source_code_annotation_and_atp.md), and [encoding/polarity](../../architecture/en/09.atp_interface_protocol.md#encoding-strategy).

## Scope

Define typed, resolved-symbol mappings between library definitions and solver sorts/operators, including guards, coercions, partial operations, quantifier domains and mixed-theory boundaries. Establish the direction of semantic preservation required for refutation and for countermodels separately. Specify mapping identity, dependencies, provenance and evidence/model projection interfaces. Compare a small built-in mapping table with a later library-supplied extension; do not trust arbitrary declarations or require a general plugin framework.

## Tests and exit

Review examples of integer division/modulo, signed/unsigned operations, finite array bounds and unsupported/mixed sorts. Require explicit rejection or a sound fallback, with no silent reinterpretation. Exit: reviewed paired design, selected initial fragment and owner boundaries; no proof acceptance or implementation credit.

## Frozen artifacts and boundaries

Extend paired `mizar-atp/{en,ja}/smtlib_encoder.md` with a distinct future theory-mapping design section. It owns future mapping requirements, not the current [uninterpreted emitter](../../mizar-atp/en/smtlib_encoder.md#dialect-coverage). Select one initial fragment and state admission obligations without activating any mapping. Core/Checker retain resolution and typing; ATP owns translation/candidate projection; Kernel owns evidence checking; Proof owns acceptance/publication. SMT-02 encoding, SMT-03 evidence checking, SMT-04 model extraction and SMT-05 sessions remain separate.

Forbidden: Rust or fixture changes, new syntax, arbitrary declaration trust, general plugin machinery, semantic/acceptance changes, owner-gated work, or implementation/coverage credit. A needed semantic/acceptance decision stops this unit for owner review; unsupported future mappings may instead remain explicitly deferred. Existing native-theory deferrals and audit/trace status remain unchanged.

## Review matrix and verification

Six design cases (cap six): (1) resolved integer linear operations and same-spelled impostor: admit only a reviewed exact identity; (2) signed division/modulo including zero: specify obligations or reject; (3) signed/unsigned fixed-width overflow/order: reject initial fragment; (4) finite array access at/in/out of bounds: require domain/identity bridge or reject; (5) restricted quantifiers, coercions and mixed/unsupported sorts: retain guards and bridges or reject; (6) refutation versus solver model: require forward model lifting versus validated reverse projection, with no acceptance from either alone. These are document review examples, not executable test claims.

Existing regression anchors: `crates/mizar-atp/src/smtlib_encoder/tests.rs` (profile/sort/native rejection, guard and polarity preservation) and `crates/mizar-atp/src/translator/tests.rs` (resolved symbol/provenance and projection refusal). No test intent changes.

Required independent phases: specification/trust review before freeze; matrix sufficiency; design precision/trust; volume/scope; paired owner/source consistency; final gate/evidence review. Run both `cargo test -p mizar-checker --test lint_policy` and `cargo test -p mizar-test --test lint_policy`, including documentation/link/fragment checks. No executable changes: fmt, Clippy, corpus/E2E and heavy matrices are inapplicable; full regression follows cadence only. Exit is the reviewed paired design, selected fragment and owner boundaries; no implementation credit.
