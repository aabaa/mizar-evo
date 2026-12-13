# TG sethood and predicate identity

**Owner decision, 2026-12-12 JST.** [Issue 32](https://github.com/aabaa/mizar-evo/issues/32) supersedes [Phase 3E §3.1](spec_phase3e_review_resolution.md#31-tg-and-source-setmembership-m-04-m-05) M-04/M-05 and the conflicting foundation part of [E-2 and follow-up 3](spec_phase3e_normative_reconciliation.md). This qualification also applies to [19A's inherited authority](spec_phase4_19a_decisions.md#authority-and-use). Retain the historical findings, proofs still owed, M-07/M-08 and all other decisions. The [English specification](../spec/en/00.index.md) governs language behavior. The [approved design](https://github.com/aabaa/mizar-evo/pull/28#issuecomment-7651580557) remains a draft pending joint review under the [recovery plan](todo.md#ready-order).

Every value is mathematically a TG set. A static type tells the checker which declarations apply. A Structure can therefore be an element of a singleton while its use as the right argument of primitive membership still requires static set typing. An ordinary predicate on a Structure can instead mean membership in its carrier. Overload resolution fixes the relation before proof. Withdraw [Base's singleton-image proposal](https://github.com/aabaa/mizar-evo-base/blob/88822d861a07d76ce689100cb05bdb67c83c36ec/foundation/design.md), including its guard, pack/unpack, recursive J, alternate numerals and special bootstrap. Ordinary singletons remain.

**[Round 2 disposition](https://github.com/aabaa/mizar-evo/pull/33#issuecomment-7650568180).** Replace the single-atom and declaration restrictions of [the first draft](https://github.com/aabaa/mizar-evo/commit/7055f7b8e1afa5ffb51a8e6798659d394d81e6a9). Reserved `in` participates in ordinary predicate syntax. New notation and references have different scopes. A coherent description of primitive membership proves equivalence to the old mapped, signed atom under the full restricted domain. It neither defines the primitive nor competes with it. Only the designated identity licenses TG laws. Fixed binary `=` and `<>` can start or continue a chain.

The owner inspected [the classical parser](https://github.com/MizarProject/system/blob/main/base/parser.pas#L753-L841), blob `ea7d1b91c45c86069e6741ca99df3395aeefa257`. Its general predicate, equality and negation continuations motivate the syntax. This is source evidence only. [§14.2.1](../spec/en/14.formulas.md#1421-predicate-applications) specifies the local shared-boundary expansion. No transitivity, property registration or execution strategy follows.

**Owner-approved choices (2026-12-12 JST).** [§12.3](../spec/en/12.modules_and_namespaces.md#123-import-statements) names the implicit language interface `miz_core` and permits a fresh prelude alias under lexical shadowing. This makes primitive selection expressible without a Cargo dependency or hidden ranking. For `x P[a,b]` the suffix on a postfix Template and a bracket right operand can both complete. Use the existing Template-capable name priority when active, with `x P ([a,b])` for the term. Resolve dots and parentheses by existing contextual rules and reject any residual grouping ambiguity. Keep a relational call at a shared boundary subject to §20.2.1. An unlicensed evaluation order cannot run. The owner chose `miz_core` to follow the lowercase namespace convention while avoiding confusion with Rust's `core`, and accepted the Template suffix priority. Broader naming and collision rules for Rust interoperability (Cargo names and dependency aliases, Mizar namespace components, generated Rust identifiers and native-binding paths) remain a separate design-review item; this amendment does not settle or change those rules.

## Evidence and limits

In Mizar 8.1.15 / MML 5.94.1493, [HIDDEN](https://mizar.uwb.edu.pl/version/8.1.15_5.94.1493/html/hidden.html) documents primitive object × set membership. [TARSKI:1](https://mizar.uwb.edu.pl/version/8.1.15_5.94.1493/html/tarski.html) cites TARSKI_0:1 for universal sethood. [STRUCT_0:def 5](https://mizar.uwb.edu.pl/version/8.1.15_5.94.1493/html/struct_0.html) defines another predicate via the carrier of a 1-sorted structure. [Korniłowicz §6.2.2](https://doi.org/10.1007/s10817-015-9331-7) explains how object typing avoids irrelevant expansions. These examples motivate the distinction without importing a compiler's resolution algorithm. Keep §20.5.3 certification separate from the [G2 lock](release_criteria.md#g2--native-library-covering-at-least-100-legacy-mml-articles) at 8.1.15 / 5.106.1517.

Record exactly which ordinary TG principles are trusted in the pinned Foundation interface. Audit sethood, extensionality, pairing, union, regularity, replacement and the Tarski universe axiom against that basis. Identify derived results separately, including separation, empty set, finite ordinals and the precise dependent image laws used. For example TARSKI:2, defs 1–5 and scheme 1 distinguish extensionality, constructions and functional replacement. Require checked hypotheses, existence and uniqueness where applicable, conservative constructor/projection and representation proofs and source-to-logic correspondence. This list grants no new axiom, universe restriction, proof or legacy transfer.

## TG authority pin prerequisite

**Interface approved; final authority pending.** Owner [Issue 32](https://github.com/aabaa/mizar-evo/issues/32#issuecomment-7671530063)
and [Issue 30](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7671533248)
release S-LOCAL freeze and local implementation under the reviewed interface.
The [TG-PIN ready-order entry](todo.md#ready-order) retains final authority. The language
prelude precedes Foundation (§12.3); Base source cannot create its authority.

### Candidate source binding

The candidate specification revision is
[`27c42f256423e76a8768336aaa92c67cfa055086`](https://github.com/aabaa/mizar-evo/commit/27c42f256423e76a8768336aaa92c67cfa055086).
The following Git blobs bind the complete files at that revision; the cited
sections locate the declarations and constraints being proposed. This is a
source pin; the Owner separately approved language edition `2026`. It is not an authenticated TG interface.

| Source and location | Git blob |
|---|---|
| [Type system §§3.4–5](../spec/en/03.type_system.md#34-built-in-types) | `d7ca585a5496ff2062f8a4025862b36182f32ef5` |
| [Primitive encoding §9.9.2](../spec/en/09.predicates.md#992-built-in-predicates) | `dbca5739b36e2cad15630f7a76c13ac89b50a269` |
| [Language prelude §12.3.2](../spec/en/12.modules_and_namespaces.md#1232-resolution-rules) | `f3fb5a9d428fa7e89b0d45a60d2dc0761cd99895` |
| [Membership §14.5.3](../spec/en/14.formulas.md#1453-set-membership) | `1dedb2cac9e821fa49ba1db4791b025812b12739` |
| [Virtual-module identity §23.2](../spec/en/23.package_management_and_build_system.md#232-versioning-and-dependency-resolution) | `29f5855757aad3789443ba4001035f683f5702ad` |

The §23.2 authority tuple remains `(language edition: 2026,
authenticated TG interface digest: missing, miz_core)`. The edition is independent of Rust edition, processor and package versions.
The interface's immutable content, digest and authentication evidence are
not supplied. None of the source blobs above substitutes for that digest.

### Primitive declaration binding proposed for approval

| Declaration selector in the pinned sources | Required interpretation and static boundary |
|---|---|
| §3.4 built-in table, `object` row | All values of ordinary TG domain U; static object identity. |
| §3.4 built-in table, `set` row | Mathematically all values of U, but a distinct static radix; built-in widening only set → object (§3.5). |
| §12.3.2 language prelude, sole predicate export `miz_core.in` | One designated non-Template root, signature object × set → formula, interpreted as TG membership in that argument order (§§9.9.2, 14.5.3). |

These source selectors describe the proposed declarations; they are not
executable declaration IDs. Their binding to the authenticated interface
remains missing. `TGMembership` is only the coherence target label, not an
identity digest or theorem. Equality remains logical identity in U.
Universal mathematical sethood supplies no reverse static widening,
Structure inheritance from set or implicit carrier projection.

Qualification and a fresh `import miz_core as C;` preserve the same module
and primitive root, including under lexical shadowing. A hidden or unresolved
qualified path must fail without retrying unqualified lookup. An ordinary
`in` predicate retains its own root and guarded definition. For an alias of
the primitive, restore its operand map and composed polarity before applying
any TG law; a refinement additionally requires admitted coherence and its
complete guards. Spelling or a shared root alone transfers no unconditional law.

### Basis allocation and evidence still required

The Owner accepted this allocation as a working plan, not an approved exact
axiom inventory. Universal sethood follows §3.4 semantics without a duplicate axiom. It refines the [existing audit obligations](#evidence-and-limits).
Exact axiom formulas, schema parameters, side conditions, source declarations
and their authenticated interface bindings remain required for every trusted
row; a principle's name cannot serve as its formulation.

| Proposed trusted-basis item | Review obligation |
|---|---|
| Universal sethood | Bind the §3.4 interpretation of both guards throughout U; distinguish this from static compatibility. |
| Extensionality | Bind equality from identical members for sets; check the designated membership and domain guards. |
| Pairing and union | Identify the existential set-construction principles; separately justify the named constructors' definitions, result guards and uniqueness. |
| Regularity | Supply its exact nonempty-set formulation and hypotheses; do not infer an unconditional property of an arbitrary ordinary `in`. |
| Replacement | Supply the precise schema and checked functionality, parameter and domain conditions; distinguish partial relational images from total functions. |
| Tarski universe axiom | Supply the exact universe statement, closure/cardinality clauses and dependencies. No universe restriction or additional principle is selected here. |

Separation, empty set, finite ordinals and dependent images remain derived
obligations, not additional trusted axioms. Require exact admitted statements
and dependency proofs. For separation identify the bounding set and predicate
parameters. For a dependent image prove domain formation, all guards and
functionality, and totality where claimed; do not infer a bound from inhabitation.
Every used constructor/projection also needs existence, uniqueness where
applicable, conservative definition, result guards, representation and
source-to-logic correspondence. No such evidence is supplied by this record.

The versioned [HIDDEN](https://mizar.uwb.edu.pl/version/8.1.15_5.94.1493/html/hidden.html)
and [TARSKI](https://mizar.uwb.edu.pl/version/8.1.15_5.94.1493/html/tarski.html)
sources are reference material only. HIDDEN explicitly documents primitives
outside standard verification. TARSKI:2, defs 1–5 and scheme 1 illustrate the distinct
roles of extensionality, constructors, subset, ordered pairs and functional
replacement; they do not authenticate this language interface or transfer
legacy proofs. The exact universe axiom is not supplied by those examples.

### Owner disposition and hold

The requested decision is approval of that complete, immutable authority
record: identify the reviewed record's Git blob, approved language edition,
authenticated TG interface and declaration bindings, accepted exact basis,
and each outstanding proof obligation with its admission owner. The final digest, declaration bindings and exact basis remain pending.
The approved interface uses one processor-embedded canonical semantic record
bound to the reviewed distribution, covering declarations, signatures and basis.
Reuse stable identity/digest machinery; exclude prose, process IDs and enum order.
A hash alone is not authorization; user code and Base cannot override authority.
No external authentication service, signing system or generic registry is required.
X-BASE must separately supply its source, dependency, declaration and
compatibility pins and demonstrate agreement with the approved interface.
Missing, changed, stale or incompatible authority or required correspondence
blocks final S-LOCAL acceptance; a changed pin requires renewed review.
Local scopes, symbols, binders, qualification, deterministic keys and negative
tests may proceed with isolated unfinished-binding inputs. Production must fail
closed on absent or inconsistent authority; provisional identities earn no
trusted semantic, proof, export, cache reuse or coverage credit. The existing first-source handoff and later admission owners remain
unchanged. This draft supplies no source admission, Foundation proof, semantic
implementation, coverage credit or publication authority.

## Bounded impact at [planning input](https://github.com/aabaa/mizar-evo/commit/7f5d58ad9d4c2bd4267d9b0b5d1a9e790ea7d37f)

| Surface or judgment | Target and regression boundary |
|---|---|
| §§2.4–5, 9.3/6–10, 11.1/6, 12.3/7, 14.2/5/8, 16.6, 18.6, 22.3, A.2/9/11/14/16, B.3 | Exercise new and qualified reference patterns, logical actuals, active Template suffixes, lists and segment negation. Preserve the 133 words, longest match, selectors, loop delimiter, term precedence and iterative `.=`. Check every link of mixed chains including repeated equality. Reject incomplete continuations, ambiguous targets and circular coherence. |
| §§3.4–7, 4.4, 5.5/8, 7.7–9, 8.2, 13.1/4, 15.5, 17.7, 18.2/4, 19.2–4 | Test directed compatibility, explicit same-value typing, inherited views and independent bound evidence with the [formula controls](../spec/en/14.formulas.md#1453-set-membership). Preserve the finite signed attribute universe and complete actuals. |
| §§13.11, 16.3/5, 20.2/5, 21.7, 23.5 | Reject root, operand, polarity, source, guard or context swaps through Core, VC, ATP, Kernel, Reflection, export and reuse. Require separate native mapping and operational evidence. |

## Handoffs before changing any contract

- **Parser and trace.** Reconcile tasks 13/24, G-AUD-001 and proposed PO-DECL-N01 under S-FRONT/S-TRACE. In [the mixed refusal](../../tests/miz/fail/parser/fail_parser_predicate_definitions_recovery_001.miz) line 3 the head becomes parsable. The fixture supplies no typing proof. Independently review the sidecar, `parser_recovers.rs:1163`, `mizar-test/tests/metadata.rs:7447` and `spec_trace.toml:1779` together. Isolate a well-typed positive and malformed controls. Preserve other refusals, recovery and stages.
- **Mixed chains.** [The active refusal](../../tests/miz/fail/parser/fail_parser_atomic_formula_mixed_chain_001.miz#L2) `x divides y = z` and `module/tests/malformed.rs:38–40` change **target** to parse acceptance. Review its sidecar, `misc.rs:1589–1635`, `metadata.rs:6557,6592,6884,7409` and trace 3046–3058 with PRED-ARG-PARENS and Task 13. Preserve missing RHS, delimiter recovery, following theorem and functor-priority controls. Audit the prior builtin node counts and Template postfix positives. No relabelling here.
- **Resolution.** S-LOCAL/S-IMPORT must carry the prelude identity, alias visibility and predicate role separately from the user-symbol dictionary. Revisit RESOLVE-PREDICATE-TERM-ARITY and STEP5A5-G4-NOTATION-ALIASES with S-FRONT. Check local predicate synonyms, reserved exports, explicit logical actuals and imported instances without admitting `func in`. M-DEF verifies old-signature coherence, M-ROOT checks competitor and refinement joins. Include distinct signed/permuted aliases even when the root is shared.
- **Checker and proofs.** Revisit CHECKER257C, 272B14/16, 278, STEP5C5/7, AST-TYPE/LOWER, PREATP-FORMULA-EVIDENCE and FOL-OBLIGATION-EXPORT at their [existing successors](phase4/contract-index.tsv). Inspect `type_checker.rs:13086,13318`, `source_set_term.rs:1141`, runner `source_atomic_formula.rs:1858`, Core `elaborator.rs:18490` and unsupported `binder_normalization.rs:1378`, VC `generator.rs:6269,6616,6936` and ATP `translator.rs:779`. Preserve proof-stage guarded comprehension and enumeration (trace lines 3021 and 3033), atomic parsing (3046) and primitive typing bridges (5060 and 6728). Distinguish reconsider classification (1750), inactive missing-bound seed (2775), historical ranking (4237) and numeral gap (6330). A token shortcut or an IR variant proves no end-to-end support.
- **[Base #1](https://github.com/aabaa/mizar-evo-base/issues/1#issuecomment-7649612108).** [PR #2 revised design](https://github.com/aabaa/mizar-evo-base/blob/beb8443269d604e570cb80045496716fe4cd0298/foundation/design.md) proposes ordinary 0 and 1 and their false and true bindings. Require noncircular admission and separate pin review for M-SEQ/A-BOOL, M-DEF, A-NUM and A-DATA at the respective X-BASE, X-REL, X-NUM and X-DATA handoffs. X-STD remains downstream. [Base reconciliation](https://github.com/aabaa/mizar-evo-base/pull/2#issuecomment-7651579629) must bind `miz_core.in` under shadowing and check alias maps, signs and refinement coherence. Verify each subset-body atom and require separate proof of any refined law. Keep the first pinned prelude free of unsupported competition. Reconcile extra proof and processor estimates against actual missing support before charging them.
- **[MML #3](https://github.com/aabaa/mizar-evo-mml/issues/3#issuecomment-7649612512).** Retain [PR #4's](https://github.com/aabaa/mizar-evo-mml/blob/8abeca87aa3c1ccf0d527e154de9bd367057b5d4/doc/design/first100.md) authentic order, members, edges, licenses and requirements. Check [native correspondence](https://github.com/aabaa/mizar-evo-mml/pull/4#issuecomment-7651579101) for TARSKI_0:1/TARSKI:1 and both relations. The [locked source index](https://github.com/aabaa/mizar-evo-mml/blob/8abeca87aa3c1ccf0d527e154de9bd367057b5d4/doc/design/first100/README.md#membership-identities) distinguishes HIDDEN A47 (44–45, `hidden.R2`, target `miz_core.in`), TARSKI A60 (100–113, `1.R2` refining that root on sets, asymmetry proof required) and PBOOLE D1 (125–129, `40.R1`, separate ordinary root, pointwise with primitive index and refined component). Retain both constructor references and prove their correspondence. Preserve vacuity at the empty index and the nonempty premise for asymmetry. Review aliases and chains per occurrence, keeping actual guards, static, view and edition differences. No changes to 100 sources or 11,630 indexed rows. Count XBOOLE_1:23 once in MML unless a shared Base need is established.
- **[Formal #60](https://github.com/aabaa/mizar-evo-formal/issues/60#issuecomment-7651586042).** Preserve historical pins, targets and independent audit. Follow up [merged #61](https://github.com/aabaa/mizar-evo-formal/blob/e218408130ad12d399f98ac70485e5b982c96d7e/docs/migration-assurance.md) at a separately reviewed specification/fragment pin. Independently reconstruct token grouping, expansion, lexical selection under shadowing, static typing, signed correspondence and coherence from source. Check TG representations, both boundary roles, raw versus semantic Reflection and finite decisions against those judgments. Apply the [pilot readiness conditions](todo.md#first-source-pairs-to-freeze). Retain strict export, independent R, exact P ⇒ R coverage and separately checked production validity.
- **[SAT #29](https://github.com/aabaa/mizar-evo/issues/29#issuecomment-7649613322).** [PR #31](https://github.com/aabaa/mizar-evo/blob/d4d453197487aac1a7d7355aa99c8f84e626e388/doc/design/sat_evaluation.md) at design review covers root swaps even with identical CNF. [For reconciliation](https://github.com/aabaa/mizar-evo/pull/31#issuecomment-7651580087), rebuild affected claims, atom maps and canonical CNF under reviewed pins. Retain authenticated reuse for unaffected exact claims under current policy. Validate both source roles of each shared term and reject a changed occurrence, sign, instance, operand order or refinement dependency even with byte-identical canonical CNF. Keep independent checking, producer isolation and selection after real comparisons. Carry new steps into local `evidence: true` and D07 clause/deletion controls into future contract review.
- **Recovery.** Under [#30](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7649613722) disjoint repairs continue. No change to R-ENV evidence, R-WORD's 133 words or authorized consumer migrations, R-DIAG summaries, R-TRUST refusals or R-ATP reliability work. On the combined diff retain both R-WORD and predicate changes to Parser grammar, SurfaceAst and coverage. Muse must re-review affected tests, scopes, bases and custody inputs and obtain owner approval for changes. Apply the [local recovery order](todo.md#ready-order) and separate [publication controls](ci_receipt_model.md#verification-stages). No direct merge or feature authority.
