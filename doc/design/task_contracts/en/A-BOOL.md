# Task A-BOOL: bounded TG validation and Boolean Algorithms

Canonical language: English. Japanese pointer: [../ja/A-BOOL.md](../ja/A-BOOL.md).
Status: full tier; Owner authorized the bounded extension on 2026-12-14 21:12 JST (option 1). Primary owner: [mizar-vc](../../mizar-vc/en/00.crate_plan.md); supporting owners: mizar-kernel, mizar-checker, mizar-core, mizar-parser, mizar-resolve. Consumers: A-CHECK/A1a.
Dependencies: S-LOCAL/X-BASE; scope is the A-BOOL ready-order row plus this extension.

Authority: [terms §13.1.4](../../../spec/en/13.term_expression.md#1314-numerals),
[Algorithms §§20.1.1–2,20.2.6,20.13.1–3](../../../spec/en/20.algorithm_and_verification.md),
[attributes](../../../spec/en/06.attributes.md), [modes](../../../spec/en/07.modes.md),
the approved TG interface and unchanged pinned base.boolean source.

Admit ordinary ordinal 0=empty and 1=singleton(0), distinctness, noncircular
truth_value, its existence registration, Boolean, then false=0/true=1 with full
guards. Numerals must be reusable independently of Boolean. Preserve all TG
axioms, X-BASE originals/pins, core-only implicit import, explicit base,
identity-preserving std re-export and mml naming. Add no language symbols.
Arithmetic, generic literals, Native/Rust execution, E5, general E1 and a uniqueness premise are excluded. Unsupported fragments refuse.

Kernel reconstructs fixed partial replacement with phi=not(x=x), checking
vacuous functionality, capture-free substitutions and nonempty-domain use.
Its exact empty-image existential must precede fresh witness naming;
extensionality proves uniqueness, never existence. Pairing at (0,0) supplies
another existential and unique singleton name. Membership laws and equality
congruence prove 0!=1 independently of distinct names. No caller formula,
unlicensed witness, unchecked premise or registration supplies authority.

VC authenticates original source/typed/resolver/package/module/export identity,
body, guard, citation and order. Admit numerals before the fresh attribute;
prove existence using 0 and reflexivity while registration/mode remain inactive,
then admit mode and literal correspondence. Retain these exact dependencies.
Extend existing Algorithm checking/lowering and shared CFG/VC paths, preserving
actual mode identity and complete guards. Check terminating identity, renamed
identity and both-return branch. Produce E2 guard/postcondition obligations and
full nonvacuous E4: an initial/maximal execution exists for each guarded input,
and every maximal permitted path is finite and normally returns; keep failure
and stuck states. Kernel validates returns; VC authenticates source/Core/CFG/
obligation/snapshot association. E2 alone never establishes existence.
Audit P6 object-return rules; retain proof-only choice and prior controls.

Gaps: source_drift in object-only typing/lowering, literal term intake and
structural void/bare CFG transport; test_gap in TG/Base admission and E2/E4.
Parser retains reserved true/false as existing NumeralTerm, resolver excludes literal variable uses and checks explicit base.boolean import. No new AST kind.

Tests: establish one genuine shared fixture before expanding; cap 32 functions.
`crates/mizar-test/tests/boolean_validation.rs` directly consumes test-first
`tests/fixtures/a-bool/`: identity/renamed/branch.miz pass typing and E2/E4;
bare/void/fallthrough/pick/branch-gap.miz parse then refuse typing/admission;
wrong-literal.miz passes typing then fails E2. Rust mutations reject changed TG,
primitive identity/polarity/order, capture/free variables, unlicensed/reused
witness, collapsed ordinals, forged consequence, circular/premature definitions,
changed body/guard/citation/export, foreign mode and stale source/Typed/Core/CFG/
VC/snapshot at authentication before adoption. Check deterministic replay and
existing algorithm_ensures_return_001.miz/object/proof-choice controls.

Owners: Kernel [checker](../../mizar-kernel/en/checker.md), Checker [types](../../mizar-checker/en/type_checker.md),
Core [lowering](../../mizar-core/en/elaborator.md), VC [generator](../../mizar-vc/en/generator.md),
Parser [grammar](../../mizar-parser/en/grammar.md), Resolver [names](../../mizar-resolve/en/names.md).
Update changed boundaries/audit only. Independent intent and soundness reviews precede implementation; combined and specialist actual-diff reviews close all nine gates. Require fmt, workspace Clippy-Dwarnings, both lint_policy suites, focused/E2E, planning/links and exact-tree genuine-solver unfiltered full tests
with inherited identity/solver-control reconciliation. CARGO_BUILD_JOBS=4;
dedicated target, heavy/full flock /tmp/mizar-full-test.lock; logs outside doc. Completion requires reviewed checks, commit, branch/PR publication and permitted normal merge. No broader foundation, arithmetic or runtime coverage follows.
