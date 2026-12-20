# Task T2-STRUCTURE-ARGUMENTS: bounded Structure argument design
Canonical language: English; [Japanese pointer](../ja/T2-STRUCTURE-ARGUMENTS.md).
Status: design and isolated tests only. Tier: full. Owner:
[checker](../../mizar-checker/en/00.crate_plan.md); consumer: future assertion collector.
Authority: TODO 252 T2, [processor directive](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7862933756),
[Formal handoff](https://github.com/aabaa/mizar-evo-formal/issues/60#issuecomment-7862937773),
EN §§5.7–5.8, 9.1, 10.3/10.6, 12.1/12.6, 16.5, 20.4.2/20.13.3.
Depend on #194 updated candidate; stack a separate Draft and rebase after its merge.
S2 [Formal #129](https://github.com/aabaa/mizar-evo-formal/pull/129) owns the
115-site inventory: direct local predicates 18, imported predicates 5, set Functors 2.
The 15728 preceding-statement stop belongs to T3. No other T/R/S unit is repeated.
## Design
Gaps: all-set assertion heads and non-Predicate Structure-formal refusal.
Preserve the [owner's static rules](../../mizar-checker/en/source_sequent.md#local-definitions).
Propose plain Structures with checked set fields and set coformals. Defer dependent
indices, inheritance, views, overloads, new alias elaboration, mutable Structure
reconstruction and Structure results. Unsupported shapes refuse.
Retain original declaration identities and ordered parameter domains. Check local
declarations in source order and imported public originals in their own environment.
Visibility and aliases do not supply proof or change originals. Preserve citation roles.
Require exact Structure identity and complete actuals; distinguish set and object,
retain existing object widening and never widen Structure to set. Functor results
are limited to static set, even when other result guards simplify.
Retain the full Structure guard for the same resolved lexical binding, quantifier
identity and current value/version. Check selector owner, receiver and declared
result; a set projection is not the record. Same names and layouts confer no identity.
The guard supplies typing only: never infer semantic `src_input`, requires clauses,
well-formedness or old/current field equality. These need separate checked premises.
Freshen binders without capture. Preserve checked writes, immutable captures, branch
and loop scope; reject stale correspondence. Never premise an unproved prior assert.
No premise-discovery, assertion-window, citation, Kernel, normalization or policy change.
## Isolated tests and exit
Use inline `module_imports.rs` tests, the locked Workspace and unchanged Kernel.
An isolated runner copies the pinned tree, allowing only plain Structure-formal
set Functors there; restrict only those new results. Log its diff/hashes. Establish a fixture
before its matrix. Inspect original modules, Structure slots and parameter guards.
The harness uses ordinary theorem closures with distinct pre/post variables; these
are auxiliary experiments, not accepted Algorithm assertions or actual state extraction.
Leave the direct typed Algorithm collector refusing. Adoption requires a separately
reviewed binding/state bridge and original-program-position tests.

For each of the three families require: guarded same-receiver success; different
Structure and same-spelled foreign owner static refusal; different bound receiver
and old-premise/current-conclusion proof refusal; object receiver without Structure
guard refusal; type guard without semantic premise proof refusal; record-as-set
refusal; wrong field and projection-as-record refusal; unchanged Algorithm refusal.
Also reject a broken imported definition before the goal. Probe non-set Functor
results with all-set formals, separately from Structure-parameter refusals.
Cap: 45 conditions plus replay checks (specialist sufficiency: EN §§5.7–5.8/10.6/12.1/20.4.2).
Preserve existing version/Structure and linked-definition tests. No new public seam,
sealed-evidence fabrication, product edits, spec/test-intent/trace or coverage credit.
Keep processor baselines and Formal 388/417 series distinct; reuse S2 positions/hashes.
Record stage counts and measured/unverified scope outside doc/.
Tracked four remain historical 1/4, including 31790; claim no original success here.
Require frozen independent criteria, pre-test soundness review, combined final review
and actual-diff specialist review. Pin this English blob after review. Verify fmt,
Clippy, both lint policies, module_imports, links/docs and full cargo test with solver
pre/postflight and inventory reconciliation. Publish Draft and tagged Issue #30 report;
keep Issue open. Formal pin, TCB, axioms, rules, strict execution, independent R,
integrated P⇒R and acceptance remain unchanged. N1/product adoption remain pending.
