# Task X-REL: Elementary relation source and compatibility pin
Canonical language: English. [Japanese pointer](../ja/X-REL.md).
Full tier. Primary owner: Base; local transport/checks: [mizar-test](../../mizar-test/en/00.crate_plan.md).
Consumer M-DEF; requires the reviewed X-BASE source pin. This is a new relation/source interface, outside the X-BASE test pattern.

Authority: [ready-order row and extension checks](../../todo.md#ready-order), [Base
mathematics](https://github.com/aabaa/mizar-evo-base/blob/f62f0752f5c122e4681de96643cf472c2211dced/foundation/design.md#shared-mathematics-after-x-base),
[types](../../../spec/en/03.type_system.md), [Attributes](../../../spec/en/06.attributes.md), [Modes](../../../spec/en/07.modes.md),
[functors](../../../spec/en/10.functors.md), [certification §20.5.3](../../../spec/en/20.algorithm_and_verification.md#library-certification) and [Cargo
identity](../../../spec/en/23.package_management_and_build_system.md#232-versioning-and-dependency-resolution). Reuse the [Build Cargo
reader](../../mizar-build/en/planner.md#cargo-package-identity), Session loading and existing `foundation_pin` integration harness.

Deliver a local Base commit extending X-BASE revision `173426c29117f8e0931cf5eadb45036711a680c7`, an exact Processor transport, and a reviewed
dependency/correspondence inventory for M-DEF. Preserve every inherited file and declaration identity, including both historical positive subset-body `miz_core.in`
atoms (the replacement target is `core.in` under Issue 56), static object/set distinction, ordinary zero/one and truth. Keep Cargo package/version/source lineage and lock compatible; no dependencies. The
source/test gap is elementary set, pair, relation and function declarations. One self-contained new relation module minimizes unimplemented import
consumers. No Processor production change is intended; a missing parser/consumer seam that needs a different task is a stop, not permission to extend this
unit.

The source interface supplies empty, binary union/intersection, unordered and Kuratowski ordered pairs, Cartesian product, relational graphs, domain/range,
single-valuedness, mathematical application and partial/total function views. Use ordinary labeled functors, Attributes, existence registrations and Modes.
Preserve noncircular order; record TG set bounds, existence/uniqueness and independent inhabitation derivations before their dependent declarations. Mode
names may differ from legacy names; correspondence is explicit by resolved declaration, full guard and defining formula, never by spelling. Application on
a function graph returns its unique value on the actual domain and the inherited empty-set value outside it. Empty output alone determines neither domain
membership nor nonmembership. Partial functions have domain within A and range within B. The legacy Function-of guard requires exact domain A when B is
nonempty, and the empty graph when B is empty; exact domain A therefore requires B empty implies A empty. Preserve that exception and the inhabitation
witnesses for all A,B. Review pair injectivity/product membership including empty factors, actual construction-scheme premises and FUNCT_1:2 equality
including empty domains. Record intersection projection without nonemptiness, union projection's counterexample and the XBOOLE_0:def1–4 /
XBOOLE_1:2,7,17,19 correspondences. Distributivity XBOOLE_1:23 remains MML-owned.

These are reviewed source/derivation descriptions, as in X-BASE. M-DEF owns actual declaration and theorem admission; TG-PIN owns authenticated authority.
No new axiom, accepted proof, native mapping, execution, coverage/trace credit, specification/expectation change, arithmetic, Stdlib or MML dependency
follows. Do not activate unchecked registrations in Processor. Keep original MIT source separate from exact legacy reference evidence retained outside
`doc/`.

Test cap six, extending the existing harness while retaining its six cases:
1. One shared source fixture first reaches locked offline Cargo, exact Session
   byte/provenance loading and actual frontend parse; repeat deterministically.
2. Inherited identity and dependency closure compare against X-BASE; reject
   changed membership/subset/zero/pair context, missing files or dependencies.
3. Original and appended M-DEF formation-client spans remain distinct. Parse
   a renamed client and changed layout; no theorem-success credit.
4. Review guarded mathematical laws, TG construction/uniqueness and witnesses;
   check intersection projection and the union counterexample.
5. Check empty/nonempty domain and codomain, empty-factor products and pair
   injectivity, in-domain empty output and off-domain empty fallback; refuse
   missing guards and unconditional exact-domain claims.
6. Mutated source, stale pin/lock/version and duplicate/stale declarations
   refuse packet reuse; compatible aliases preserve official package identity.
Cases 4–5 check the source packet and independent mathematical derivations,
not a fixture-only substitute for M-DEF or independent Formal certification.

Require independent preimplementation intent/sufficiency and dedicated soundness review, actual-diff soundness and one combined final review. Run fmt,
affected and workspace Clippy, both policy lints, the complete foundation-pin harness, affected documentation/link checks and protocol regression cadence.
New trust or pin handling and requested main integration require exact-candidate full verification with genuine solvers. Exit with compatible
Base/Processor pins, source setup and mutation checks, reviewed derivations and all gates passed.
