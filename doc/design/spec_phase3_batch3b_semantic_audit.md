# Phase 3 Batch 3B — semantic and example audit (2026-12-11 JST)

## 1. Scope, status and authority

PR #25, branch `docs/spec-phase2-pilot`, starting revision `429529e65af70cc0eaf06df239ba7f3885f1910d` (owner-approved Batch 3A). Preserve Phase 1 decisions, Phase 2 reference semantics, and §6 of [Batch 3A](spec_phase3_batch3a_grammar_audit.md). No changes to implementation or task ledger, no merge, restart or normative freeze. This is a first semantic audit plus mechanical correction of confirmed residual inconsistencies, **not a completed Phase 3B acceptance gate**. Review was focused on English examples, load-bearing reference rules and corresponding Japanese edits; not exhaustive bilingual parity (3C), full parser, complete sample execution, proof, TG correspondence or CI. A broad paired chapter extraction exceeded the connector call budget in one attempt; no full corpus count or all-example pass is claimed.

## 2. Confirmed findings and corrections

| ID | Authority | Residual problem and disposition |
|---|---|---|
| B3B-01 | Ch.17 §§17.7, 17.9.6; Ch.19 §19.4 | Ch.23 §§23.7–8 graph sketches formerly treated plain attribute names as fact keys, permitted newly constructed actuals, unconditional inheritance/rule unions and one-shot seed/shortest path semantics. Replaced the obsolete sketches with a subordinate frozen-episode index model: full keys, source-bound loci, exact guard/substitution and support, no reverse-flow writes or new keys, monotone finite closure. Removed the constructed-actual example rather than introduce new syntax. |
| B3B-02 | Ch.17 §17.7.3; Ch.19 §19.5; Ch.3, §17.3 | Ch.22/23 conflated local signed collision, missing mandatory inhabitation, structural/view incompatibility and global inconsistency. Retain the baseline and both supported facts locally; E0122 only for missing required inhabitation evidence, E0204 for incompatible join, E0430 for authenticated global registration inconsistency. E0401 requires validated global assumption/definition inconsistency, not a bare ATP claim. |
| B3B-03 | Ch.19 §19.4 | Ch.23 minimal/unique path language and explanatory selection metadata wrongly suggested graph ranking. Use justified greatest against the full viable set; only admitted ties, no assumed transitivity or arbitrary proof-failure fallback. DAG is an acceleration subject to exact comparison and visibility; trace is evidence of actual supported premises, not an algorithmic path-length score. |
| B3B-04 | Ch.3, 6–8, 15–17, 20 | Ch.22 stale cast/assignment examples, unprovided `axiom` syntax, diagnostic registry summaries. Correct proof vs executable introductions, assumed theorem example and meanings. Diagnostic identifiers remain stable; no new diagnostic IDs or unsupported syntax. |
| B3B-05 | Ch.17, Ch.21, App. A | Ch.21 unsupported blanket linear-time replay/one BFS and built-in @resolve behavior; annotation removal cannot guarantee proof search success. Replace with exact finite-episode evidence, semantic neutrality not search completeness. Show-resolution illustration is attached to a set statement rather than bare term statement. Exact multiple-occurrence target is a review item. |
| B3B-06 | Ch.3, Ch.20 §§20.2–3 | `finite set of Integer` was not a built-in type form. PickLess now uses explicitly schematic separately admitted `FiniteIntegerSet` Mode, with inhabitation, integer-member guard and typed executable enumeration prerequisites. This is not a new predefined API. |
| B3B-07 | Ch.2 string grammar, Ch.10/11, Ch.20, Ch.21/24 | LaTeX examples escaped backslash incorrectly and had incomplete unlabelled declaration headers. Show schematic labelled definition fragments with explicit omitted definitions/proofs; escaped backslashes; no claim of executable or verified library definitions. Use the explicit Algorithm label when admitted, otherwise identifier for documentation; exact anchor allocation remains Doc10 work. |
| B3B-08 | Elementary arithmetic, Ch.24 §24.3 | Rendering illustration incorrectly claimed gcd(n!,n+1)=1 for all n≥2; n=3 gives gcd(6,4)=2. Change to gcd(n!,n!+1)=1 (a common divisor divides 1). |

Mechanical document edits: `e5317e6c2d6dce7e6c87b68cb21bdf91da771682`, `0c9122e92a270af9b1b552e57370ca82d65ff891`, `df7a8189f366008a4c902b31f0f1eef4a691e5f8`, and the commit containing this report. Chapters 20–24 EN/JA only, plus this design record and decision-index handoff. No new parser production.

## 3. Executed reduced reference controls

Executed Python and Lark 1.3.1 (Earley, explicit ambiguity) outside the repository, using handwritten restricted identifier/application/option grammar transcribed from Appendix A and §20.9.2. Keywords computation/by/ensures/unsafe excluded from identifier subset; initial harness omitted that exclusion and incorrectly reported ambiguity for bare computation; corrected the harness before the reported run. This excludes general term/formula/Template grammar, actual role/visibility resolution and theorem checking. Option key counts, explicit attached run and unsafe-mandatory checks were separate semantic checks on parse trees.

| Group | Result | Cases |
|---|---:|---|
| Computation syntax and option admission | 20/20 | ordinary bare, options-only, explicit call, nested/multiple calls, mixed ordinary reference, two references with independent options; reject empty parentheses, ordinary run, misplaced application, duplicate key, obsolete check, invalid Boolean; attached mandatory, optional with evidence, unsafe certificate_only; reject unsafe mandatory, missing run, no root, duplicate run, call after options |
| Finite signed closure and shared locus | 9/9 | both premises, missing premise, new key not allowed, other-subject write not allowed, unseeded cycle, seeded cycle, opposite polarity retained without unrelated D; shared-locus identical and unequal identities |
| Greatest candidate | 5/5 | missing A>=C despite A>=B and B>=C; full comparisons choose A; incomparable; equal-signature comparison leaves two for tie policy; singleton |
| PickLess finite reference enumeration | 941/941 | all permutations of subsets of {-2,-1,0,1,2} of size 0–4, thresholds -3…3, filtered to true existential precondition; check prior processed values ≥ threshold and successful member return before advancement |
| Rendering arithmetic | original counterexample confirmed; corrected 18/18 | n=3 invalidates old example; n=2…19 confirms revised arithmetic on bounded sample |

Reference closure harness used already-instantiated rules and fixed K, adding b when b in K, b belongs to current subject and all premises supported; iterates until no new fact. It is not the real dependent matcher; shared-locus identity was checked separately, not a full unifier. Greatest harness checks x against every member of V using supplied comparisons and reflexivity, without deriving transitive comparisons or applying tie rules. PickLess is Python mathematical reference behavior, not a Mizar executable. These are small controls of the design, not proofs or implementation results. For example the bounded enumeration cannot establish representation correctness or universal termination.

## 4. Owner review and remaining design decisions (not adopted here)

### Q1 — f-1 semantic alias elaboration

Recommend the Phase 2 draft: expand still-unbound groups as the RHS dependency schema; preserve already fixed indices/captures and public dependency-closed interface; reject escaping/unresolved required groups. Do not reinterpret an already-fixed group on alias use. Confirm owner acceptance of this initial elaboration convention, not the already-approved ordinary type-alias identity rule.

### Q2 — f-6 default grouping and precise source convention

Basic f-6 policy was approved in Phase 1/2: explicit distinct groups and exact compatible I adaptation, no arbitrary logical context merge or changed ordinary Template deduction. Confirm the draft default: one abstract group for otherwise unbound outer input positions, retain statically identifiable independent binders and fixed references, require deterministic result group before body verification; use explicit mathematical parameters/raw guards if surface declarations cannot identify separate groups. Extension/restriction and overlap proof remain obligations. No new group-name syntax is proposed.

### Q3 — val operand grouping

The existing initial grammar is val_expression ::= "val" term_primary. Recommend primary-only operand, explicit parentheses for compound operand: val (f(x)+g(x)), not a greedy full term. Distinguish (val p).member (postfix of evaluated result) from val (p.member). Preserve indexed proof/ghost roles; no unrestricted val in executable mode or implicit evaluation of represented Booleans. Review actual parser role/precedence interactions before freeze.

### Q4 — mixed citations and explicit failed computations

Appendix A permits by A, computation(f(x)), B. Separate each computation reference's admission/options/actual claim and ordinary cited premises; final justification must derive the exact target. Existing policy prohibits unsupported E5, silent downgrade, partial-clause promotion and circular evidence. Clarify whether a named computation that fails or exhausts resources must fail that explicit justification even if ordinary cited facts suffice. Recommend fail the explicit justification (a different justification may omit the failed reference), so explicit user-requested computations cannot silently be ignored; independent direct proofs may replace a route only with the exact evidence required and without pretending to have a returned value. Confirm exact distinction between unsuccessful computation and valid but unused premises; evidence:true applies to the scoped computation and relied-on newly required steps, not unrelated existing premises.

### Q5 — annotation occurrence target

@show_resolution is an advisory attachment, not a standalone term expression. For a following statement with multiple resolvable occurrences, exact target(s)/output policy is not yet defined. Recommend report all eligible occurrences in deterministic source order with source locations (no new target syntax or semantics), or explicitly specify a narrower target if preferred; validate permitted placement separately. Removing a hint cannot waive a proof obligation.

## 5. Remaining acceptance gates

- Full combined parser incl. declaration/notation/synonym/bracket patterns, dependent actuals, contextual roles, Binder, val, annotations, alias placement, lexical and recovery behavior; no proof-driven fallback.
- Verify the complete EN/JA example corpus and Getting Started, anchors, diagnostic table/samples and stable role distinctions; complete parity audit 3C. Schematic examples explicitly require pinned library signatures, actual admitted guards and proofs; test concrete versions only after those exist.
- Guarded type/let/quantifier/choice, exact dependent aliases, normalized storage, ghost/VC/termination and relational return/E2/E4/E5 controls, actual finite-key matching/stratification, exact evidence, Rust/native and TCB correspondence; no full proof/implementation execution in this audit. Retain f-9 Normalized_T expansion into ordinary TG and all formal source correspondence obligations.
- Independent checker and trust scope validation (including independent exact-CNF UNSAT), review (3D) and residual resolution/approval (3E) before Phase 4. No implementation restart or merge.

**Status:** confirmed findings corrected; reduced reference controls passed after harness fix; design questions Q1–Q5 and remaining full integrated validation are open. The audit report does not supersede the normative chapters or confer authorization to proceed with implementation.

## 6. Owner resolution (2026-12-11 JST)

Q1–Q5 approved, Q2 revised to bind otherwise-unbound outer G per quantifier or parameter-declaring let and inherit the target's group structure in proof let, not a single declaration-wide group. See [Batch E §6 (owner-approved Batch 3B decisions)](spec_semantics_phase1_batch_e_final_precision.md#6-owner-approved-batch-3b-semantic-decisions-2026-12-11-jst) for the controlling decision; it supersedes the open design status in §§4–5 for Q1–Q5 only. Normative reconciliation and full validation remain separate. No merge/restart authorization.

## 7. Normative reconciliation

Q1–Q5 owner decisions reflected in paired Chapters 3, 4, 13–16, 18, 20–23, Appendices A/B/E, Sample Codes and Getting Started. Commits `f3f2d742881aa5ab507924926e0fc6b64f71b58e`, `7dbade03aee69405433bffdfab74e6c521e4981d` and the commit containing this record. No grammar production changes or implementation work. The preceding Q1–Q5 recommendations remain historical; §6 and Batch E §6 control. The design decisions and document integration are complete; full integrated validation, including elaborated hidden binder correspondence, proof-let inhabitation, negative controls, all examples/pinned library, complete parser, bilingual parity and independent review, is not claimed. No merge or restart authorization.

### Read-back verification of owner-resolution edits

At `4c8291a896f5b6f8a5f05d234a1342ea9092be3c` (including the narrow exact-return evidence clarification in Chapter 20 and Batch E §6.4), all 16 changed EN/JA specification file pairs were read back. All 32 files had balanced Markdown fences; 59 paired EBNF blocks matched exactly (each edited EBNF block was also checked against its previous text during the edits), and the paired counts of fenced Mizar examples matched in all 16 pairs. Example count agreement is not syntax, content, or proof equivalence. The superseded single-declaration-wide group default was absent from the checked primary group-binding chapters. No new parser, proof, CI, library, or implementation tests were executed for these owner-resolution edits. Full integrated semantic validation and 3C parity/link audit remain open.
