# Task M-ACT: Ordered dependent application identities

Canonical language: English. [Japanese pointer](../ja/M-ACT.md). Full tier; frozen. Owner:
[mizar-checker](../../mizar-checker/en/00.crate_plan.md#task-index). Co-owner: [mizar-resolve](../../mizar-resolve/en/00.crate_plan.md#task-index). Resolver owns
declaration/binding provenance; Checker owns checking, normalization, facts and correspondence. Consumers: typed facts, future M-ALIAS/M-TPL; admission deferred.

## Authority and scope

Implement the [M-ACT row](../../todo.md#ready-order), EN [3.3](../../../spec/en/03.type_system.md#33-type-expressions),
[3.5](../../../spec/en/03.type_system.md#35-subtyping-and-widening), [3.7](../../../spec/en/03.type_system.md#37-logic-encoding-details),
[4.3](../../../spec/en/04.variables_and_constants.md#43-reserved-variables-reserve), [4.6](../../../spec/en/04.variables_and_constants.md#46-scoping-and-shadowing),
[8.1–3](../../../spec/en/08.type_inference.md#81-basic-type-inference), [5.6](../../../spec/en/05.structures.md#56-dependent-structures),
[18.2.2](../../../spec/en/18.templates.md#1822-type-parameters), [18.2.6–7](../../../spec/en/18.templates.md#1826-scoping-rules), and
[17.3.4](../../../spec/en/17.clusters_and_registrations.md#1734-inhabitation-evidence-and-existential-registrations). S-LOCAL edition/prelude/X-BASE acceptance
remains open; use existing stable local module/symbol identities with a given package, without prerequisite completion. One local Structure has explicit complete
formals: T:type, x:T, y:object; one builtin-set field; prior explicit Set/Object quantifier binders; and a quantified application supplying builtin type, bound value
and explicit same-value Set-to-Object qua value. Preserve arbitrary source spellings, original nodes, declaration order and dependency identity, not a fixture token
oracle. Derive formal roles from original declaration syntax/authenticated symbols, never argument spelling. Substitute T before checking x. A qua supplies a value
formal, not a third formal role. The full exposed list is mandatory; no deduction or holes. Produce checked application/formation facts; no Structure admission, constructor laws,
existence, executable storage or proof/Kernel acceptance. Quantifier formation requires no Structure inhabitant. The type actual's separate independent inhabitation
uses admitted builtin foundation evidence, not arbitrary Known status. Only builtin Set-to-Object same-value viewing is included. Unsupported structural views,
narrowing, imports, aliases, overloads, mode expansion, Template reconstruction, registration search, arbitrary compound terms and source diagnostics remain
deferred. Refusals stay internal and fail closed without changing existing diagnostics/recovery.

## Representation and ownership

Extend the existing NormalizedType argument spine with ordered Type, bound Value and explicit View variants; all type references use the existing
NormalizedTypeTable. Keep existing type-only input behavior and refusal boundaries. Update existing interning, structural equality/canonicalization/remapping and
consumers so no path drops or treats a value as a type. Existing raw SourceTypeArgument already distinguishes source forms. No second type IR or parallel mutable
actual table. Encode complete recursive type/declaration/value/view identities in canonical semantic keys, including unused parameters. Local binders use
authenticated module plus lexical owner/scope/declaration ordinal; dense IDs, SourceId, node IDs, ranges and debug output never supply persistent identity. Retain
selected formal/actual nodes and directed view correspondence separately as current-source metadata, authenticated against the original arena/environment. Keys
resolve only by strict complete canonical-content matching against freshly reconstructed checked entries in the existing normalized table. No key decoder constructs
an independently admitted type. Malformed/noncanonical/unknown keys refuse. A fresh genuine source reload reconstructs facts and resolves each persisted key to the
same complete application; stale/foreign correspondence refuses independently. Reuse canonical storage where available; no codec framework. Durable APIs/invariants belong in [source
typing](../../mizar-checker/en/source_type.md#constructor-actual-typing), [type checking](../../mizar-checker/en/type_checker.md), and [resolver
roles](../../mizar-resolve/en/symbols.md#constructor-actual-roles).

## Test matrix and exit

Establish the genuine shared Frontend/Resolver fixture before writing the remaining tests. Setup/API tests:
[step5c4.rs](../../../../crates/mizar-test/src/runner/tests/step5c4.rs), with the existing [dependent-mode
fixture](../../../../tests/miz/pass/modes/pass_type_elaboration_mode_dependent_of_params_001.miz) as regression authority. Runner owner:
[harness](../../mizar-test/en/harness.md). Cap at seven families and 24 distinct source inputs (key-byte mutations are bounded independently at eight variants):
ordered positive with x:T substitution and key round-trip; missing/extra/wrong-role actuals and object where T=set; dropped/reordered key spine; fresh
allocation/source/type/binding IDs versus changed module/binder/actual; same-spelling shadowing and stale/foreign correspondence; directed qua positive versus
reverse/unsupported view; recovered/unsupported declarations and absent required evidence. Check exact typed facts, complete role/dependency identities and separate
correspondence, with independent key framing and no acceptance receipts. Add spec-derived .miz/expectation/trace metadata for the supported source intent; preserve
every existing fixture, expectation and obligation. Coverage impact owner: [spec audit](../../spec_coverage_audit.md); record only bounded mixed-actual
formation/persistence coverage, leaving general constructor coverage partial. Gaps: source_drift (type-only arguments/missing role producer), test_gap (mixed-role
persistence), design_drift; no spec gap. Preserve frozen history. Require independent contract/sufficiency and dedicated soundness review before freeze, then
combined actual-diff/test-integrity/scope/all-nine/final-evidence review and specialist recheck. Run fmt, affected and workspace all-target/all-feature Clippy, both
lint policies, owner/interaction/source E2E regressions, changed planning/docs/link checks and an unfiltered genuine-solver full suite. Semantic identity and
fact/reload boundaries trigger full now. Keep logs outside doc; compare test identities/obligations and approved solver inputs. Exit only with every row obligation
demonstrated and required reviews/checks passed; preserve general S-LOCAL and other deferred owners without semantic credit.
