# Mizar Evolution documentation

[Read your first proof](tutorial/en/README.md) · [最初の証明を読む](tutorial/ja/README.md)

## Choose a starting point

| Goal | Start here |
| --- | --- |
| Read a short proof | [Subset transitivity](tutorial/en/README.md) |
| Check a language rule | [English specification](spec/en/00.index.md) · [日本語版](spec/ja/00.index.md) |
| Build the development version | [Development setup](../README.md#restore-a-development-environment) |
| Investigate consumer imports after a public API change | [Follow direct imports and re-exports offline](../examples/analysis_routes.md) |
| Read saved SemVer and dependency reports offline | [jq example for Cargo Mizar](../examples/analysis.jq) |
| Compare saved reports before and after a repair | [Offline Python example](../examples/analysis_before_after.py) |
| Choose where to start reading a module's dependencies | [Find independent entries and tied longest chains with `--layers`](../examples/analysis_consumers.py) |
| Find module consumers or edges shared by policy witnesses | [Query your saved deps and deps-check reports offline](../examples/analysis_consumers.py). Only `--counts` needs the author's alpha63 reports, which the checkout omits. |
| Locate an owned module by its full key | [Check a saved deps report and Cargo metadata against the original package](../crates/mizar-build/examples/module_source.rs) |
| Find selected modules an edit might affect | [Look up an original file URI](../examples/uri_impact.py) with the unchanged package, deps report, Cargo metadata and pinned checksum manifest. |
| Locate imports and re-exports for a saved direct edge | [Check occurrences with the local Resolver](../crates/mizar-driver/examples/import_occurrences.rs) |
| Locate imports and exports for a policy violation | [Inspect a witness hop in a fixed local package](../crates/mizar-driver/examples/witness_source.rs) |
| Compare workspace and package diagnostics offline | [Which member failed?](../examples/selected-diagnostics/README.md) |
| Inspect a saved editor diagnostic in its original text | [Rust example](../crates/mizar-lsp/examples/diagnostic_context.rs) · [Cove capture](../examples/cove.jsonl) |
| Explain one Cove diagnostic with a bounded local excerpt | [Offline Python example](../examples/explain_diagnostic.py) |
| Compare two selected editor ranges and their exact text | [Offline Python example for the bundled Cove capture only](../examples/compare_cove.py) |
| Inspect links in your exported Doc `index.html` or check an expected destination offline | [Page links and source references](../examples/inspect_doc_link.py) |
| Find implementation status | [Design index](design/README.md) · [Task roadmap](design/todo.md) |
| Explore library sources | [Base and Stdlib](https://github.com/aabaa/mizar-evo-base) · [MML](https://github.com/aabaa/mizar-evo-mml) |
| Understand independent validation | [Formal](https://github.com/aabaa/mizar-evo-formal) |
| Find talks and publications | [Research archive](https://github.com/aabaa/mizar-evo-research) |

The specification describes language rules. Check the implementation status and the revision attached to each example before relying on a feature in a development build.

## Where to contribute

Keep user documentation and its processor changes in the same PR. Use the following paths as material becomes available.

| Path | Purpose |
| --- | --- |
| `doc/getting-started/` | Installation and the first successful verification on supported systems |
| `doc/tutorial/` | Lessons with an example and an exercise |
| `doc/guide/` | Task-oriented instructions for proofs, Algorithms and Rust integration |
| `doc/reference/` | CLI options, diagnostic codes and configuration, with links to their governing specifications |
| `examples/` | Runnable user examples owned by this repository |

Keep one source for each example. Link or extract code from the same file for both languages. For library examples, pin the source and verification report in the owning repository. Keep library reference documentation with the declarations described in [Chapter 24](spec/en/24.documentation_generation.md). Publish research artifacts in the [research repository](https://github.com/aabaa/mizar-evo-research).

For runnable examples, check success with the documented toolchain and policy. For deliberate errors, check the expected diagnostic or proof failure. Identify excerpts, open claims and development-only checks explicitly. A syntax check alone does not establish a proof.

日本語の教材も英語版と同じ検証対象を参照します。言語仕様、実装状況、検証に使った版はそれぞれのリンクで確認できます。発表資料は[研究リポジトリ](https://github.com/aabaa/mizar-evo-research)に移しました。

## Documentation Language Policy

This repository uses **English as the canonical documentation language** and provides **Japanese companion documents** where helpful.

### Policy

- English documents are canonical for implementation decisions, terminology, APIs, and architectural boundaries.
- Japanese documents are companion translations or explanations intended to make review easier for Japanese readers.
- When documents disagree, the English document wins until the Japanese companion is synchronized.
- File names should match across languages whenever possible.
- New architecture documents should be written in English first, then mirrored or summarized in Japanese.

### Directory Convention

```text
doc/
  spec/
    README.md      # language entrypoint
    en/            # canonical English language specs
    ja/            # Japanese companion language specs

  design/
    architecture/
      README.md      # language entrypoint
      en/            # canonical English architecture docs
      ja/            # Japanese companion architecture docs
```

Other documentation areas may adopt the same `en/` / `ja/` split as they are reorganized.
