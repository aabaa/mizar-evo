# Task S-LEMMA: Authenticated source lemma declarations
Canonical language: English. [Japanese pointer](../ja/S-LEMMA.md).
Full design for [mizar-resolve](../../mizar-resolve/en/00.crate_plan.md#task-index) on [locked source interfaces](../../mizar-resolve/en/imports.md#locked-source-interfaces).
[Driver](../../mizar-driver/en/cli.md), [Doc](../../mizar-doc/en/render.md) and [LSP](../../mizar-lsp/en/navigation.md) consume the existing view.

## Boundary
[Visibility and forwarding](../../../spec/en/12.modules_and_namespaces.md#125-visibility-control-privatepublic), [roles](../../../spec/en/16.theorems_and_proofs.md#161-theorem-roles-and-status) and the [parser fixture](../../../../tests/miz/pass/parser/pass_parser_module_skeleton_001.miz) permit explicit public lemmas.
The [fixed negative](../../../../crates/mizar-resolve/src/labels/tests.rs) in source_public_theorem_export_candidates_preserve_refusals_and_boundaries governs the original producer.
Close only the declaration information gap in dependency replay. Keep that refusal, ordinary summaries, proof, citation, cache, trust, API inventory and coverage unchanged. No fallback from failed semantic checking into admission.

## Matrix and exit
New genuine locked sources only, at most six cases across [Resolver](../../../../crates/mizar-resolve/src/imports/tests.rs) and [stdio](../../../../crates/mizar-lsp/tests/stdio.rs).

1. Mixed public lemma and theorem with a private sibling. Check exact roles, ranges, owner, visibility, no status, unchanged ordinary rejection and real summary authentication.
2. Unsupported sibling withholds the view.
3. Changed source invalidates captured metadata.
4. Multi-hop aliases to distinct versions of one package retain distinct declaration targets in definition requests.
5. Source documentation shows the public versioned headers without private declarations or proof credit.
6. Private or stale definition requests yield no target.

Require independent implementation and trust review before and after implementation. Run only new filtered Cargo tests and scoped formatting and link checks. Respect the dispatch disk cap and report any unverified evidence. No full regression or publication in this unit.
