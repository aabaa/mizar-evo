# TG sethood and predicate identity

**Owner decision, 2026-12-12 JST.** [Issue 32](https://github.com/aabaa/mizar-evo/issues/32) supersedes [Phase 3E §3.1](spec_phase3e_review_resolution.md#31-tg-and-source-setmembership-m-04-m-05) M-04/M-05 and the conflicting foundation part of [E-2 and follow-up 3](spec_phase3e_normative_reconciliation.md). This qualification also applies to [19A's inherited authority](spec_phase4_19a_decisions.md#authority-and-use). Retain the historical findings, proofs still owed, M-07/M-08 and all other decisions. The [English specification](../spec/en/00.index.md) governs language behavior. The [approved design](https://github.com/aabaa/mizar-evo/pull/28#issuecomment-7651580557) remains a draft pending joint review under the [recovery plan](todo.md#ready-order).

Every value is mathematically a TG set. A static type tells the checker which declarations apply. A Structure can therefore be an element of a singleton while its use as the right argument of primitive membership still requires static set typing. An ordinary predicate on a Structure can instead mean membership in its carrier. Overload resolution fixes the relation before proof. Withdraw [Base's singleton-image proposal](https://github.com/aabaa/mizar-evo-base/blob/88822d861a07d76ce689100cb05bdb67c83c36ec/foundation/design.md), including its guard, pack/unpack, recursive J, alternate numerals and special bootstrap. Ordinary singletons remain.

**[Round 2 disposition](https://github.com/aabaa/mizar-evo/pull/33#issuecomment-7650568180).** Replace the single-atom and declaration restrictions of [the first draft](https://github.com/aabaa/mizar-evo/commit/7055f7b8e1afa5ffb51a8e6798659d394d81e6a9). Reserved `in` participates in ordinary predicate syntax. New notation and references have different scopes. A coherent description of primitive membership proves equivalence to the old mapped, signed atom under the full restricted domain. It neither defines the primitive nor competes with it. Only the designated identity licenses TG laws. Fixed binary `=` and `<>` can start or continue a chain.

The owner inspected [the classical parser](https://github.com/MizarProject/system/blob/main/base/parser.pas#L753-L841), blob `ea7d1b91c45c86069e6741ca99df3395aeefa257`. Its general predicate, equality and negation continuations motivate the syntax. This is source evidence only. [§14.2.1](../spec/en/14.formulas.md#1421-predicate-applications) specifies the local shared-boundary expansion. No transitivity, property registration or execution strategy follows.

**Owner-approved choices (2026-12-12 JST; name superseded by [Issue 56](https://github.com/aabaa/mizar-evo/issues/56)).** The previous §12.3 named the implicit language interface `miz_core` and permitted a fresh prelude alias under lexical shadowing. This makes primitive selection expressible without a Cargo dependency or hidden ranking. For `x P[a,b]` the suffix on a postfix Template and a bracket right operand can both complete. Use the existing Template-capable name priority when active, with `x P ([a,b])` for the term. Resolve dots and parentheses by existing contextual rules and reject any residual grouping ambiguity. Keep a relational call at a shared boundary subject to §20.2.1. An unlicensed evaluation order cannot run. The owner chose `miz_core` to follow the lowercase namespace convention while avoiding confusion with Rust's `core`, and accepted the Template suffix priority. Broader naming and collision rules for Rust interoperability (Cargo names and dependency aliases, Mizar namespace components, generated Rust identifiers and native-binding paths) remain a separate design-review item; this amendment does not settle or change those rules.

## Evidence and limits

In Mizar 8.1.15 / MML 5.94.1493, [HIDDEN](https://mizar.uwb.edu.pl/version/8.1.15_5.94.1493/html/hidden.html) documents primitive object × set membership. [TARSKI:1](https://mizar.uwb.edu.pl/version/8.1.15_5.94.1493/html/tarski.html) cites TARSKI_0:1 for universal sethood. [STRUCT_0:def 5](https://mizar.uwb.edu.pl/version/8.1.15_5.94.1493/html/struct_0.html) defines another predicate via the carrier of a 1-sorted structure. [Korniłowicz §6.2.2](https://doi.org/10.1007/s10817-015-9331-7) explains how object typing avoids irrelevant expansions. These examples motivate the distinction without importing a compiler's resolution algorithm. Keep §20.5.3 certification separate from the [G2 lock](release_criteria.md#g2--native-library-covering-at-least-100-legacy-mml-articles) at 8.1.15 / 5.106.1517.

Record exactly which ordinary TG principles are trusted in the pinned Foundation interface. Audit sethood, extensionality, pairing, union, regularity, replacement and the Tarski universe axiom against that basis. Identify derived results separately, including separation, empty set, finite ordinals and the precise dependent image laws used. For example TARSKI:2, defs 1–5 and scheme 1 distinguish extensionality, constructions and functional replacement. Require checked hypotheses, existence and uniqueness where applicable, conservative constructor/projection and representation proofs and source-to-logic correspondence. This list grants no new axiom, universe restriction, proof or legacy transfer.

## TG authority pin prerequisite

**Replacement candidate; Owner approval required before merge.** [Issue 56](https://github.com/aabaa/mizar-evo/issues/56) replaces the prelude name with `core`, without a compatibility alias. The [previous exact approval](https://github.com/aabaa/mizar-evo/issues/32#issuecomment-7681362312) covers only the [historical record](https://github.com/aabaa/mizar-evo/blob/6967d162f15235570056f52e0820db559f09c579/doc/design/spec_32_tg_membership.md#canonical-candidate-and-basis), not the replacement bytes below. Historical snapshots and evidence retain their old names and hashes.
The earlier Owner [Issue 32](https://github.com/aabaa/mizar-evo/issues/32#issuecomment-7671530063)
and [Issue 30](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7671533248)
release S-LOCAL freeze and local implementation under the reviewed interface.
The [TG-PIN ready-order entry](todo.md#ready-order) retains final authority. The language
prelude precedes Foundation (§12.3); Base source cannot create its authority.

### Candidate source binding

The candidate specification revision is
[`4f673c3f16f972a66a711178ea70b80e42cd84d5`](https://github.com/aabaa/mizar-evo/commit/4f673c3f16f972a66a711178ea70b80e42cd84d5).
The following Git blobs bind the complete files at that revision; the cited
sections locate the declarations and constraints being proposed. This is a
source pin; the Owner separately approved language edition `2026`. It is not an authenticated TG interface.

| Source and location | Git blob |
|---|---|
| [Type system §§3.4–5](../spec/en/03.type_system.md#34-built-in-types) | `d7ca585a5496ff2062f8a4025862b36182f32ef5` |
| [Primitive encoding §9.9.2](../spec/en/09.predicates.md#992-built-in-predicates) | `fe34e1335c7651e7fdf1948a86485d933158b5fd` |
| [Language prelude §12.3.2](../spec/en/12.modules_and_namespaces.md#1232-resolution-rules) | `a03c504449cf0cc53f99b1afdfd6b622a58a33cf` |
| [Membership §14.5.3](../spec/en/14.formulas.md#1453-set-membership) | `21463dedcfc62c595be1bdd199b264727d4a264f` |
| [Virtual-module identity §23.2](../spec/en/23.package_management_and_build_system.md#232-versioning-and-dependency-resolution) | `c025258ca9e44e89ffec9d0ca3f7e4b9b1a73910` |

The §23.2 authority tuple remains `(language edition: 2026,
authenticated TG interface digest: missing, core)`. The edition is independent of Rust edition, processor and package versions.
The candidate content and digest below bind a proposal, not an authenticated
interface. None of these source blobs or hashes confers authority.

### Primitive declaration binding proposed for approval

| Declaration selector in the pinned sources | Required interpretation and static boundary |
|---|---|
| §3.4 built-in table, `object` row | All values of ordinary TG domain U; static object identity. |
| §3.4 built-in table, `set` row | Mathematically all values of U, but a distinct static radix; built-in widening only set → object (§3.5). |
| §12.3.2 language prelude, sole predicate export `core.in` | One designated non-Template root, signature object × set → formula, interpreted as TG membership in that argument order (§§9.9.2, 14.5.3). |

The candidate module key is `(2026, candidate digest, core)`; append the
exact selector `object`, `set` or `in` for its declaration key. These keys bind
only the proposed record below. They are installed only in the replacement review candidate, not an
approved semantic authority. Qualification and fresh aliases preserve the key;
ordinary predicates retain their own keys. `TGMembership` remains a coherence
label, not the root key or a theorem.

### Canonical candidate and basis

**Replacement proposed for approval; embedded only in the review candidate.** The Owner accepted the basis
classification as a working plan. The following record makes that candidate
exact for final review; no trusted axiom is activated by its inclusion here.
All formulas use the designated primitive and ordinary TG domain. The
`macros` are finite, acyclic formula abbreviations, not new primitives or
admitted constructors. Universal sethood is the interpretation of U and the
two guards, not a duplicate axiom or reverse static widening.

Canonicalize just this JSON value with
[`canonical_json_bytes`](../../crates/mizar-artifact/src/store.rs): sorted
object keys, compact UTF-8, array order preserved and one final LF. Hash those
bytes with [`domain_hasher`](../../crates/mizar-session/src/hashing.rs), domain
`mizar/tg-interface/v1` (little-endian u64 domain length, domain bytes, then
canonical bytes; BLAKE3). The digest field and surrounding Markdown are excluded.
The replacement TG-PIN task commit records the old-to-new field diff, exact
module/declaration keys, canonical-byte counts and hashes together.
Only `module`, `source_revision` and the affected `source_blobs` change;
all six basis entries and every other semantic field are byte-equivalent.
No old implicit root or dual pin is installed. Reproduce the digest from these
canonical bytes before approving that immutable binding.

```json
{
  "basis": {
    "extensionality": "(forall x (member(x,A) <=> member(x,B))) => A=B",
    "pairing": "exists p (Pair(p,a,b))",
    "regularity": "(exists x (member(x,A))) => exists B (member(B,A) & not exists x (member(x,A) & member(x,B)))",
    "replacement": {"domain":"Partial functional relations are permitted; no totality is assumed. A claimed total image additionally requires forall x (member(x,A) => exists y (phi(x,y,p))).","formula":"(forall x,y,z ((phi(x,y,p) & phi(x,z,p)) => y=z)) => exists B (forall y (member(y,B) <=> exists x (member(x,A) & phi(x,y,p))))","parameters":"For each finite tuple p of distinct parameter variables and each first-order formula phi(x,y,p) over equality and member with no other free variables: x,y and parameters are distinct; A,B,z are fresh for phi and the parameters; rename bound variables to avoid capture. This is a schema over formulas, not quantification over predicates."},
    "tarski": "exists M (member(N,M) & (forall X,Y ((member(X,M) & Sub(Y,X)) => member(Y,M))) & (forall X (member(X,M) => exists Z (member(Z,M) & forall Y (Sub(Y,X) => member(Y,Z))))) & (forall X (Sub(X,M) => (Equip(X,M) | member(X,M)))))",
    "union": "exists B (forall x (member(x,B) <=> exists Y (member(Y,A) & member(x,Y))))"
  },
  "declarations": {
    "in": {"arguments":["object","set"],"coherence_label":"TGMembership","interpretation":"member","kind":"non-Template-predicate","result":"formula"},
    "object": {"guard":"true","interpretation":"U","kind":"static-radix"},
    "set": {"guard":"true","interpretation":"U","kind":"static-radix"}
  },
  "derived_only": ["separation","empty-set","finite-ordinals","dependent-images","constructor/projection existence and uniqueness","representation and source-to-logic correspondence"],
  "edition": "2026",
  "logic": "Classical first-order logic with logical equality as identity; nonempty domain U; every value is an ordinary TG set; all formula variables range over U.",
  "macros": {
    "Edge(f,a,b)": "exists p (member(p,f) & KPair(p,a,b))",
    "Equip(A,B)": "exists f ((forall p (member(p,f) => exists a,b (member(a,A) & member(b,B) & KPair(p,a,b)))) & (forall a (member(a,A) => exists b (member(b,B) & Edge(f,a,b)))) & (forall b (member(b,B) => exists a (member(a,A) & Edge(f,a,b)))) & (forall a,b,c ((Edge(f,a,b) & Edge(f,a,c)) => b=c)) & (forall a,b,c ((Edge(f,a,c) & Edge(f,b,c)) => a=b)))",
    "KPair(p,a,b)": "exists s,t (Pair(s,a,a) & Pair(t,a,b) & Pair(p,s,t))",
    "Pair(p,a,b)": "forall x (member(x,p) <=> (x=a | x=b))",
    "Sub(A,B)": "forall x (member(x,A) => member(x,B))"
  },
  "module": "core",
  "notation": "forall/exists bind variables through the parenthesized formula; not, &, |, =>, <=> are logical connectives; = is logical equality; member(x,A) is positive primitive membership in that order. All free variables of each axiom are universally closed. Macro expansion is capture-avoiding, with fresh bound variables.",
  "schema": "mizar/tg-interface/v1",
  "selection": "Qualification and fresh prelude aliases preserve this module and root; hidden/unresolved paths fail without unqualified retry. Ordinary roots gain no TG law by spelling. Restore operand mapping and composed polarity before using primitive laws; refinements require admitted coherence and all guards. No proof-driven selection or retry.",
  "source_blobs": {
    "03.type_system.md": "d7ca585a5496ff2062f8a4025862b36182f32ef5",
    "09.predicates.md": "fe34e1335c7651e7fdf1948a86485d933158b5fd",
    "12.modules_and_namespaces.md": "a03c504449cf0cc53f99b1afdfd6b622a58a33cf",
    "14.formulas.md": "21463dedcfc62c595be1bdd199b264727d4a264f",
    "23.package_management_and_build_system.md": "c025258ca9e44e89ffec9d0ca3f7e4b9b1a73910"
  },
  "source_revision": "4f673c3f16f972a66a711178ea70b80e42cd84d5",
  "static": {"distinct_radices":["object","set"],"rule":"No reverse widening, alias equality, Structure-to-set compatibility or carrier projection follows from coextensive guards.","widening":[["set","object"]]}
}
```

Replacement permits a partial functional relation; total images require the
additional recorded totality premise. Parameters and substitutions must be
checked before an instance is admitted. The Tarski clause uses a set Z
containing every subset, not an undeclared power-set function. `Equip` expands
to a set of Kuratowski pairs that is a total bijection; it assumes no choice
function. No separate infinity, choice, power-set or universe-restriction
axiom is added. Any result needed from this candidate basis remains a proof
obligation until admitted.

The formulas follow the distinctions illustrated by
[TARSKI_0 axioms 2–5 and scheme 1](https://mizar.uwb.edu.pl/version/8.1.15_5.94.1493/html/tarski_0.html)
and [TARSKI_A:1](https://mizar.uwb.edu.pl/version/8.1.15_5.94.1493/html/tarski_a.html).
These are reference comparisons, not imported authority or legacy proof
transfer; no edition, G2 lock or certification pin changes.

| Outstanding evidence | Admission owner and hold |
|---|---|
| Exact record, digest, primitive bindings and six basis entries | Replacement exact Owner approval pending. Processor builtin binding is owned by resolver; Kernel review of actual encoding/inference remains required before use. |
| Separation and empty set | Foundation supplies bounded-predicate and empty-witness derivations from this basis; M-DEF and Kernel check definition/proof admission. |
| Finite ordinals and dependent images | Foundation supplies exact definitions, set bounds, parameters, guards, functionality and totality where claimed; M-DEF and Kernel admit each dependency. |
| Constructors, projections and representations actually used | Foundation supplies existence, uniqueness where applicable, conservativity, result guards and source-to-logic correspondence; M-DEF/Kernel and the consuming task require the evidence before use. |
| Foundation agreement and persistent primitive keys | X-BASE retains its source/dependency/declaration/compatibility correspondence; S-LOCAL and downstream owners validate the approved binding without deriving authority from Base. Independent certification remains separate. |

### Owner disposition and hold

The previous Owner decision approves only the historical immutable record.
Issue 56 authorizes this replacement candidate; its exact record, digest and
integrated PR require renewed Owner approval before merge. The resolver's
[builtin identity boundary](mizar-resolve/en/resolved_ast.md#builtin-tg-declarations)
binds the record to the processor. This does not admit Foundation declarations
or Kernel encodings; each outstanding proof obligation retains its owner.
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
- **[Base #1](https://github.com/aabaa/mizar-evo-base/issues/1#issuecomment-7649612108).** [PR #2 revised design](https://github.com/aabaa/mizar-evo-base/blob/beb8443269d604e570cb80045496716fe4cd0298/foundation/design.md) proposes ordinary 0 and 1 and their false and true bindings. Require noncircular admission and separate pin review for M-SEQ/A-BOOL, M-DEF, A-NUM and A-DATA at the respective X-BASE, X-REL, X-NUM and X-DATA handoffs. X-STD remains downstream. [Base reconciliation](https://github.com/aabaa/mizar-evo-base/pull/2#issuecomment-7651579629) must bind `core.in` under shadowing and check alias maps, signs and refinement coherence. Verify each subset-body atom and require separate proof of any refined law. Keep the first pinned prelude free of unsupported competition. Reconcile extra proof and processor estimates against actual missing support before charging them.
- **[MML #3](https://github.com/aabaa/mizar-evo-mml/issues/3#issuecomment-7649612512).** Retain [PR #4's](https://github.com/aabaa/mizar-evo-mml/blob/8abeca87aa3c1ccf0d527e154de9bd367057b5d4/doc/design/first100.md) authentic order, members, edges, licenses and requirements. Check [native correspondence](https://github.com/aabaa/mizar-evo-mml/pull/4#issuecomment-7651579101) for TARSKI_0:1/TARSKI:1 and both relations. The [locked source index](https://github.com/aabaa/mizar-evo-mml/blob/8abeca87aa3c1ccf0d527e154de9bd367057b5d4/doc/design/first100/README.md#membership-identities) distinguishes HIDDEN A47 (44–45, `hidden.R2`, target `core.in`), TARSKI A60 (100–113, `1.R2` refining that root on sets, asymmetry proof required) and PBOOLE D1 (125–129, `40.R1`, separate ordinary root, pointwise with primitive index and refined component). Retain both constructor references and prove their correspondence. Preserve vacuity at the empty index and the nonempty premise for asymmetry. Review aliases and chains per occurrence, keeping actual guards, static, view and edition differences. No changes to 100 sources or 11,630 indexed rows. Count XBOOLE_1:23 once in MML unless a shared Base need is established.
- **[Formal #60](https://github.com/aabaa/mizar-evo-formal/issues/60#issuecomment-7651586042).** Preserve historical pins, targets and independent audit. Follow up [merged #61](https://github.com/aabaa/mizar-evo-formal/blob/e218408130ad12d399f98ac70485e5b982c96d7e/docs/migration-assurance.md) at a separately reviewed specification/fragment pin. Independently reconstruct token grouping, expansion, lexical selection under shadowing, static typing, signed correspondence and coherence from source. Check TG representations, both boundary roles, raw versus semantic Reflection and finite decisions against those judgments. Apply the [pilot readiness conditions](todo.md#first-source-pairs-to-freeze). Retain strict export, independent R, exact P ⇒ R coverage and separately checked production validity.
- **[SAT #29](https://github.com/aabaa/mizar-evo/issues/29#issuecomment-7649613322).** [PR #31](https://github.com/aabaa/mizar-evo/blob/d4d453197487aac1a7d7355aa99c8f84e626e388/doc/design/sat_evaluation.md) at design review covers root swaps even with identical CNF. [For reconciliation](https://github.com/aabaa/mizar-evo/pull/31#issuecomment-7651580087), rebuild affected claims, atom maps and canonical CNF under reviewed pins. Retain authenticated reuse for unaffected exact claims under current policy. Validate both source roles of each shared term and reject a changed occurrence, sign, instance, operand order or refinement dependency even with byte-identical canonical CNF. Keep independent checking, producer isolation and selection after real comparisons. Carry new steps into local `evidence: true` and D07 clause/deletion controls into future contract review.
- **Recovery.** Under [#30](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7649613722) disjoint repairs continue. No change to R-ENV evidence, R-WORD's 133 words or authorized consumer migrations, R-DIAG summaries, R-TRUST refusals or R-ATP reliability work. On the combined diff retain both R-WORD and predicate changes to Parser grammar, SurfaceAst and coverage. Muse must re-review affected tests, scopes, bases and custody inputs and obtain owner approval for changes. Apply the [local recovery order](todo.md#ready-order) and separate [publication controls](ci_receipt_model.md#verification-stages). No direct merge or feature authority.
