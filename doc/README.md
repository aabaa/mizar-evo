# Mizar Evolution documentation

[Read your first proof](tutorial/en/README.md) · [最初の証明を読む](tutorial/ja/README.md)

## Choose a starting point

| Goal | Start here |
| --- | --- |
| Read a short proof | [Subset transitivity](tutorial/en/README.md) |
| Trace variable uses to their binders before proof checking | [Inspect a local definition and theorem](../examples/local-sequent/README.md) |
| Find the matching `end` of a nested proof | [Inspect proof boundaries at saved byte positions](../crates/mizar-frontend/examples/proof_boundary.rs) |
| Check a language rule | [English specification](spec/en/00.index.md) · [日本語版](spec/ja/00.index.md) |
| Find the cases and missing coverage for one spec reference | [Follow a requirement or expectation file](../examples/spec-trace/README.md) |
| Build the development version | [Development setup](../README.md#restore-a-development-environment) |
| Explain a rejected string at an input byte | [Inspect the parser’s lexical context, candidates and recovery](../crates/mizar-frontend/examples/explain_lexer_diagnostics.rs) |
| Investigate consumer imports after a public API change | [Follow direct imports and re-exports offline](../examples/analysis_routes.md) |
| Read saved SemVer and dependency reports offline | [jq example for Cargo Mizar](../examples/analysis.jq) |
| Compare saved reports before and after a repair | [Offline Python example](../examples/analysis_before_after.py) |
| Find direct and indirect consumers of a versioned module | [Query a saved deps graph offline](../examples/analysis_consumers.py) |
| Compare workspace and package diagnostics offline | [Which member failed?](../examples/selected-diagnostics/README.md) |
| Check several local sources for normalization and missing final LF | [Read-only Rust example](../crates/mizar-session/examples/check_sources.rs) |
| Trace a local file to its Cargo packages and back | [Which package owns this file?](../examples/local-ownership/README.md) |
| Locate orphan documentation and see which prose reaches a declaration | [Inspect comments in a saved source file](../crates/mizar-doc/examples/locate_comments.rs) |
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
