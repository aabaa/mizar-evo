# Task PERF-A02: Split the measured library-test compilation target
Canonical language: English; [Japanese pointer](../ja/PERF-A02.md).
Status: frozen. Gate tier: full; test-target selection and receipt-inventory boundary change.
Owner: [test plan](../../mizar-test/en/00.crate_plan.md).
Authority: [test strategy](../../architecture/en/20.test_strategy.md), [development protocol](../../autonomous_crate_development.md), [local verification](../../ci_receipt_model.md).
Gap: `test_gap` / development velocity. Consumers: ordinary Cargo tests and local receipt inventory. Readiness: PERF-A01 reference and owner early-start/renewal decisions; active-lane integration remains with the orchestrator. Invariants: [harness ownership](../../mizar-test/en/harness.md#runner-source-ownership-checker-task-250-update); no semantic coverage or lower-stage ownership changes.

## Scope

Select the documentation-consumer family from the measured library-test families. Build its existing `doc.rs` and nested `doc8_math.rs` tests through the explicit `doc_profiles` Cargo integration target. The remaining library checks stay with their private owners; no production module is recompiled into the integration target and no production API is added for testing.

Move documentation-only fixture helpers into their consumer. Share only the enclosing-registration fixture and profile constructor used by both targets. Its test-only public-API construction must preserve the original frontend snapshot, source identity, resolver module, typed arena, artifact and witness bytes for both immutable registration fixtures; compare against the original private-owner construction before replacement. Keep private-owner constructor checks in place.

Preserve every assertion, test outcome, ignored status and leaf case name. Review a bijection from the old `runner::tests::doc::` library names to `doc::` in `doc_profiles`, including nested names. No language-specification, corpus, expectation, coverage-credit, test-frequency or receipt-custody change.

Owner decision G-PERF-A02-RECEIPT-RENEWAL permits the necessary inventory renewal. Change selected target identities and reconcile only independently verified pre-existing inventory additions; preserve all other policy pins. Keep that pre-existing delta separate from the split's bijection. Independent T2 audit and full reconciliation precede any external custody renewal.

## Test matrix and review

The matrix is the complete existing documentation family (including nested math/authentication modules), all retained library cases, and both immutable registration-fixture variants compared at input-tuple and artifact/witness-byte boundaries. Add zero semantic cases; temporary equivalence probes remain outside the committed test inventory. Review roles: specification/test intent/trust, test sufficiency, implementation precision/trust, removable volume, source/documentation consistency, and final full-tier quality.

## Verification and exit

- Record the baseline source/toolchain, family inventory and measured compile, execution, linker and peak RSS costs outside `doc/`; use PERF-A01's identical-revision baseline where applicable. State host-load, sampling and attribution limits.
- Confirm both original/new fixture tuples and complete artifact/witness outputs agree before expanding the split's checks.
- Independently build/select the new target; run every moved case and the remaining owner tests, and compare complete pre/post inventories and outcomes through the reviewed bijection.
- Compare warm-dependency cold-owner and focused real-body edit compile/link/RSS, focused/full execution, and unchanged-target reuse. Distinguish measured improvement from tradeoffs and unavailable attribution.
- Run fmt, all-target/all-feature Clippy, both lint-policy suites and receipt verification tests. Run unfiltered `cargo test` immediately because Cargo test-target selection changes; no test is omitted or ignored.

Exit: independently selectable target with measured improvement or explicit measured tradeoff; unchanged test obligations and reviewed inventory renewal, ready for the independent T2 audit. Freeze plus implementation counts as one changed task; no push.
