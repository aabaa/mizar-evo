# Task M-RAW: Raw syntax and structural patterns
Canonical language: English. [Japanese pointer](../ja/M-RAW.md).
Owner: [mizar-core](../../mizar-core/en/00.crate_plan.md#task-index).
Consumers: M-MEAN and A-RAW. Status: open; no implementation or coverage credit.

## Authority and scope

The [ready-order row](../../todo.md#ready-order) alone owns sequencing and dependencies.
Apply EN [13.11](../../../spec/en/13.term_expression.md#1311-reflection-syntax-data-and-meaning),
[14](../../../spec/en/14.formulas.md), [20.2.5](../../../spec/en/20.algorithm_and_verification.md#2025-ast-pattern-match-match)
and [20.5.3](../../../spec/en/20.algorithm_and_verification.md#2053-reflected-syntax), with Q1-6 in the
[approved decisions](../../spec_phase4_19a_decisions.md).

Verify distinct primitive and ordinary heads, ordered chain expansion, negation, shared UIDs and repeated captures.
Construct quantified syntax with ordered groups, restrictions, captures and fresh UIDs.
Resolve contextual roles and consume structural match/nonmatch in Core under an ordinary formula control.
Reject invalid scope and ambiguous heads. Distinguish invalid pattern from nonmatch and raw UID identity from FOL alpha equality.

Core consumes checked source records under its [responsibility boundary](../../mizar-core/en/00.crate_plan.md#responsibility)
and [reflected handoff](../../mizar-core/en/core_ir.md#reflected-syntax-handoff).
Keep resolver identity and Checker classification with their producers; do not fill missing checked payloads by walking raw syntax in Core.
M-ROOT owns general root resolution; M-MEAN owns semantic meaning and admission; A-RAW owns compiled branches and their VCs.
This contract changes neither language behavior nor those boundaries. No new axiom, proof acceptance, semantic truth or compiled execution follows from raw matching.

## Readiness

The existing [match controls](../../../../crates/mizar-test/src/runner/tests/match_cases.rs)
provide parser structure and downstream refusals, not the required source-to-Core raw consumer.
This is a source/test gap. Establish one genuine shared source fixture through the existing producers and confirm one positive Core observation before adding the remaining cases.
Preserve existing test intent, including the ordinary formula control; parser acceptance or hand-built Core seeds cannot substitute for the terminal observation.

Before implementation, derive and independently review the exact source pass/fail matrix and case cap under the full-tier workflow.
This extraction grants no implementation freeze.

## Verification and exit

Feature implementation is full tier; require independent intent/sufficiency and combined actual-diff, test-integrity and final review under the [workflow](../../autonomous_crate_development.md#task-workflow).
Run fmt, affected/workspace Clippy, both policy suites, affected producer/Core and source corpus tests, documentation/link and planning checks.
Apply [verification cadence](../../autonomous_crate_development.md#verification-cadence); requested main publication requires exact-candidate unfiltered genuine-solver full success.
Exit only with the complete row observations and required M-ROOT verification; an earlier subset cannot claim full M-RAW completion.
Update the coverage audit only when actual coverage changes. This documentation extraction leaves its status unchanged.
