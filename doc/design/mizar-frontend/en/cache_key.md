# Module: cache_key

> Canonical language: English. Japanese companion: [../ja/cache_key.md](../ja/cache_key.md).

Status: implemented by task 19, updated for the task-20 parser lexing plan,
source-position-aware operator metadata, Step 5A.6 dependent-mode parsing, and
Step 5A.8 empty-justification parsing.

## Purpose

This module exposes the frontend-owned content cache keys for the layered
outputs described in
[architecture/en/02.source_and_frontend.md](../../architecture/en/02.source_and_frontend.md)
"Incrementality".

`mizar-frontend` computes the deterministic content keys because it has the
phase inputs in hand: source identity, source hashes, lexical hashes, active
lexical-environment fingerprints, parser lexing context, and parser seam
version. The driver / artifact layer still owns cache storage, cache-hit
validation, freshness metadata, snapshot membership, and any task key that
combines these content keys with scheduler-specific identity.

## Public API

```rust
pub const SOURCE_UNIT_CACHE_KEY_VERSION: &str;
pub const PREPROCESSED_SOURCE_CACHE_KEY_VERSION: &str;
pub const ACTIVE_LEXICAL_ENVIRONMENT_CACHE_KEY_VERSION: &str;
pub const PARSER_LEXING_PLAN_CACHE_KEY_VERSION: &str;
pub const TOKEN_STREAM_CACHE_KEY_VERSION: &str;
pub const SURFACE_AST_CACHE_KEY_VERSION: &str;

pub struct FrontendCacheKeys {
    pub source: SourceUnitCacheKey,
    pub preprocessed: PreprocessedSourceCacheKey,
    pub active_lexical_environment: ActiveLexicalEnvironmentCacheKey,
    pub tokens: TokenStreamCacheKey,
    pub ast: Option<SurfaceAstCacheKey>,
}

pub struct SourceUnitCacheKey {
    pub version: Arc<str>,
    pub package_id: PackageId,
    pub module_path: ModulePath,
    pub normalized_path: NormalizedPath,
    pub source_hash: Hash,
    pub edition: Edition,
}

impl SourceUnitCacheKey {
    pub fn from_source(source: &SourceUnit) -> Self;
    pub fn stable_hash(&self) -> Hash;
}

pub struct PreprocessedSourceCacheKey {
    pub version: Arc<str>,
    pub source_hash: Hash,
}

impl PreprocessedSourceCacheKey {
    pub fn from_source(source: &SourceUnit) -> Self;
    pub fn stable_hash(&self) -> Hash;
}

pub struct ActiveLexicalEnvironmentCacheKey {
    pub version: Arc<str>,
    pub fingerprint: LexicalEnvironmentFingerprint,
}

impl ActiveLexicalEnvironmentCacheKey {
    pub fn new(fingerprint: LexicalEnvironmentFingerprint) -> Self;
    pub fn stable_hash(&self) -> Hash;
}

pub struct ParserLexingPlanCacheKey {
    pub version: Arc<str>,
    pub default_context: ParserLexContext,
    pub contexts: Vec<ParserLexingPlanContextCacheKey>,
}

pub struct ParserLexingPlanContextCacheKey {
    pub range: LexicalByteRange,
    pub context: ParserLexContext,
}

impl ParserLexingPlanCacheKey {
    pub fn current() -> Self;
    pub fn from_plan(plan: &ParserLexingPlan) -> Self;
}

pub struct TokenStreamCacheKey {
    pub version: Arc<str>,
    pub lexical_hash: Hash,
    pub active_lexical_environment: LexicalEnvironmentFingerprint,
    pub parser_context: ParserLexContext,
    pub parser_lexing_plan: ParserLexingPlanCacheKey,
}

impl TokenStreamCacheKey {
    pub fn new(
        preprocessed: &PreprocessedSource,
        active_lexical_environment: LexicalEnvironmentFingerprint,
        parser_context: ParserLexContext,
        parser_lexing_plan: ParserLexingPlanCacheKey,
    ) -> Self;
    pub fn stable_hash(&self) -> Hash;
}

pub struct SurfaceAstCacheKey {
    pub version: Arc<str>,
    pub token_stream_hash: Hash,
    pub parser_version: ParserCacheKeyVersion,
    pub parser_inputs_hash: Hash,
    pub edition: Edition,
}

impl SurfaceAstCacheKey {
    pub fn new(
        token_stream_hash: Hash,
        parser_version: ParserCacheKeyVersion,
        parser_inputs: &ParserInputs,
    ) -> Self;
    pub fn stable_hash(&self) -> Hash;
}

pub fn parser_inputs_hash(inputs: &ParserInputs) -> Hash;
```

`FrontendOutput.cache_keys` carries one `FrontendCacheKeys` bundle. `ast` is
`None` when the configured parser seam produced no AST artifact.

Conceptually, the bundle is also the frontend-owned `FrontendDependencyFootprint`
for phase 1-3 reuse:

```text
FrontendDependencyFootprint
  source_hash
  lexical_hash
  import_pre_scan_hash
  active_lexical_environment_fingerprint
  dependency lexical-summary fingerprints
  parser_lexing_plan_hash
  parser_input_hash
  source_position_aware_operator_view_hash
  parser/schema version
  lexer/schema version
  language edition
```

This footprint is not a semantic `DependencySlice` and does not record used theorems, definitions, registrations, or proof facts.

## Data Structures

The key structs retain readable components and provide `stable_hash()` for
drivers that need a compact content-addressed lookup value. The hashes are
domain-separated and include the relevant per-key version string.

`SourceUnitCacheKey` follows source-version identity: package id, module path,
normalized path, source hash, and edition. Display paths, source ids, origins,
and open-buffer versions are freshness or diagnostic metadata and are excluded.

`PreprocessedSourceCacheKey` is keyed by source hash plus a frontend
preprocessing key version. Later reuse can still use `PreprocessedSource`'s
`lexical_hash` to avoid invalidating token and AST content for comment-only
edits.

`ActiveLexicalEnvironmentCacheKey` wraps the lexer-owned
`LexicalEnvironmentFingerprint`; that fingerprint already summarizes canonical
resolved imports, dependency lexical-summary fingerprints, import order, and the
active lexical shape.

`TokenStreamCacheKey` combines the lexical hash, active lexical-environment
fingerprint, current default `ParserLexContext`, and parser-assisted lexing plan
key. The task-20 plan key records the plan version, default context, and every
position-sensitive lexical byte range plus its `ParserLexContext`; changing a
string-required range or user-symbol kind filter invalidates tokenization even
when the version string is unchanged. This is a content key for the token
sequence and diagnostics, not a complete range-faithful artifact key; a driver
that reuses source-spanned tokens must compose it with source-version or
source-map identity when exact source ranges matter.

`TOKEN_STREAM_CACHE_KEY_VERSION` is
`mizar-frontend/token-stream-cache-key/v11`. Version 11 keeps the reserved `end` immediately after a bare `algorithm` in the inner block, leaving the outer definition missing its `end` (#252 R7). Version 10 separates clean typed bodyless Algorithm boundaries and sibling recovery scopes/diagnostics (AC2/R1). Version 9 distinguishes the X-BASE
`c=` predicate declaration tokenization for the same source and lexical
environment. Version 8 distinguishes single-colon symbols, comment boundaries and reserved `in` alias collection. Version 7 separates quantified Algorithm clause scopes and diagnostics from v6. Version 6 separates readable
Mode/Attribute/Structure declaration-head tokenization from v5 and retains the earlier reasons: local
notation aliases can register an alternative spelling after the alias item
completes, and adjacent Word tokens `do not` no longer open a conservative `Do`
block, changing same-input scope-skeleton diagnostics. It also separates
same-source/environment inputs whose algorithm `var` / `const` comma recognition
changes scope bindings and duplicate-name diagnostics, and may change lexically
disambiguated tokens. The probe stops at its exact declaration-tail
discriminator without scanning initializer/type text. Key shape/storage are unchanged;
the parser seam version remains owned by the AST cache key; its current value
and invalidation reason are recorded in the [parsing owner](parsing.md#bare-algorithm-failure-cache-namespace).

`SurfaceAstCacheKey` combines the token-stream content hash, parser seam cache
version, parser-input hash, and edition. Parser seams expose their version
through `ParserSeam::cache_key_version`. `parser_inputs_hash` includes edition,
string-required context, and operator fixity entries because those inputs can
change AST shape even when the token stream is unchanged. Each fixity entry hash
includes spelling, fixity kind, precedence, the source byte offset where the
metadata becomes active, and infix associativity when the fixity kind is infix.
It does not hash a symbol id because parser-facing operator metadata is attached
to spelling-level notation rather than a selected overload root.

`TokenStream` reuse requires matching lexical hash, active lexical environment
fingerprint, imported lexical-summary fingerprints, parser lexing plan / filter
hash, and relevant lexer/schema versions. Bundle/source-level reuse still
requires a compatible language edition before token and AST entries are
considered. `SurfaceAst` reuse requires matching token stream hash, parser
version, parser input hash, range-aware operator view hash, and edition.

Stable encodings for lexer-owned non-exhaustive context enums include explicit
keys for known variants plus debug fallback text for future variants. This keeps
future lexer changes visible in cache keys until this module can add a new
intentional key version.

For historical #252 R2, v10 and parser v50 used identifiers confirmed unused by the orchestrator
([authority](https://github.com/aabaa/mizar-evo/pull/252#issuecomment-8048139633),
[#244 decision](https://github.com/aabaa/mizar-evo/issues/244#issuecomment-8048118656));
the orchestrator surveyed 266 refs and published token v1–9/parser v1–49.
The Owner authorized the bounded scope.
For historical #252 R3, Parser v51 separated the changed header-decreasing sibling recovery
from v50; Token v10 was unchanged. The orchestrator supplied the unused-v51
survey of 266 remote branch/tag/PR refs, five #244 commits, all reachable history,
Releases and issue records ([R3 authority](https://github.com/aabaa/mizar-evo/pull/252#issuecomment-8048904145));
the local editor did not repeat that network audit. Full verification remains deferred.
For historical #252 R7, Token v11 and Parser v52 separately invalidated the changed lexical
scope and parser recovery for a bare `algorithm` immediately followed by reserved
`end` ([R7 authority](https://github.com/aabaa/mizar-evo/pull/252#issuecomment-8052649079)).
The orchestrator confirmed no prior v11/v52 use across 266 remote refs (28 branches,
7 tags, 231 PR heads), 5,276 reachable commits including five #244 commits,
Releases and issue records. The local editor did not repeat that audit.
For #252 R8, Parser v53 separates legacy-placeholder recovery from v52;
Token v11 is unchanged. The orchestrator supplied the #244 unused-v53 preflight
against main `5ae9e7a3`: 266 remote refs, 5,277 reachable commits, Releases and
issue records. The local editor did not repeat the network audit. The
[parsing owner](parsing.md#bare-algorithm-failure-cache-namespace) defines the
recovery boundary. Driver's two fixed dependency digests use the independently
derived v53 keys and Frontend parent hashes with unchanged non-generation inputs.
Token hashes propagate to AST keys; parser generation also invalidates ASTs
independently. AST key format remains v1; lexing-plan and storage formats are unchanged.
Decode is not reuse authorization. Driver compares current source/parents,
complete keys (including plan/version) and dependencies; its native hit path
independently derives expected payload bytes and retains corruption refusal.
No restored value is relabeled. #252 remains HOLD/NO-RETEST.

AC1 advances Parser to v54 under the Owner's #232/#245 dispatch, leaving Token v11 unchanged. The local run performs no external generation survey; coordinator audit remains pending. Both Driver dependency vectors are reconstructed from their fixed inputs and publication algorithms, first reproducing v53 before deriving v54. This does not reopen #252 full runs or grant cache admission.

Parser `mizar-parser/surface-ast-v58` identifies the [combined parser](parsing.md). The separate candidates retain v55 (#257), v56 (#265) and v57 (#283). The local survey found no prior use of v58 across 24 distinct tips, 5,039 reachable commits and the archived reservations. Both Driver dependency digests use the same fixed inputs with the new parser generation. Token v11 and all key and storage formats remain unchanged.

Parser `mizar-parser/surface-ast-v59` separates [branch-import alias recovery](../../mizar-parser/en/recovery.md) from v58 for identical parser inputs. Token v11 and the key and storage formats are unchanged.

Parser `mizar-parser/surface-ast-v60` separates [recovery before the next module item](../../mizar-parser/en/recovery.md) from v59. Both Driver dependency digests reflect the new Parser generation. Token v11, source identity and storage formats are unchanged.

Parser `mizar-parser/surface-ast-v61` distinguishes [lone keyword recovery after import `as`](../../mizar-parser/en/recovery.md) from v60. Both Driver dependency digests change with the Parser generation alone. Token v11 is unchanged.

## Algorithm / Logic

`Frontend::run` computes cache keys after each phase has produced the needed
inputs and stores the bundle on `FrontendOutput`. The crate does not persist
cache records. A driver that caches source-spanned artifacts should compose
these content keys with its own source-version or snapshot task identity before
publishing records, because the frontend keys deliberately omit scheduler-local
ids. For comment-only edits that preserve lexical text, token and AST content
keys can stay stable even if displayed source ranges shift; source-version
composition is therefore required for caches that need exact range reuse.

## Tests

Key scenarios:

- source cache keys ignore open-buffer version and display-path freshness
  metadata but change for every content identity component;
- comment-only edits with identical lexical text change the preprocessing key
  but keep token and AST keys stable when the environment, parser context,
  parser inputs, parser version, and edition are unchanged;
- import edits and dependency lexical-environment fingerprint changes invalidate
  token keys;
- parser context / parser-assisted lexing-plan changes invalidate token keys;
- parser version, parser inputs, token stream hash, edition, and operator-fixity
  activation offset changes invalidate AST keys;
- crate-level determinism tests verify `FrontendOutput.cache_keys` for
  comment-equivalent frontend runs and end-to-end import/dependency invalidation.

## `PARSER-RECOVERY-B1B1P-P1-FE` Cache Assessment

`MIZAR_PARSER_CACHE_KEY_VERSION` remains
`mizar-parser/surface-ast-v2`. The bounded parser fix creates output only for
nine inputs that previously panicked before producing an AST or
`FrontendOutput`; there is therefore no old AST artifact that could be reused
under v2. Previously returning inputs are explicitly outside and unchanged by
the frozen contract. New recovered AST keys remain separated by exact token
stream, imported fixity-bearing parser inputs, edition, and parser version.
The real frontend regression must compare replay keys for all nine cases. No
cache-key source, version constant, storage policy, or public API changes.

Implementation result: replay keys match for all nine recovered cases, the
unchanged valid source retains its AST shape and v2 key, and the five excluded
cases retain `cache_keys.ast = None`. The no-bump assessment is therefore
closed without a cache source change.

## `PARSER-TEMPLATE-TYPEHEAD-277P1` Cache Assessment

This task differs from the v2 no-bump recovery correction: the frozen
Fraenkel input already had a recoverable v2 AST, and the parser now alters its
tree/ranges/diagnostics. The real-parser key therefore enters v3. The one
focused replay test passes and proves v3 for that source plus the exact stable
AST behavior of an unchanged control; token-stream, parser-input, edition,
storage, and public cache-key shape remain unchanged.

## Step 5A.2 Local Notation Cache Assessment

The [central contract](../../task_contracts/en/STEP5A2-G1-LOCAL-NOTATION.md)
requires v3-to-v4 invalidation because prefix template parsing changes AST
semantics for an already valid fixity input. Local default metadata also enters
the existing parser-input hash; cache-key structure and storage policy do not
change.

## Step 5A.3 Declaration-Site Symbolic User Symbols

The [central contract](../../task_contracts/en/STEP5A3-G2-SYMBOLIC-USER-SYMBOLS.md)
requires the token-stream namespace to advance from v1 to v2 because the same
source and imported environment can now produce a different token stream at
local punctuation-shaped Functor/Predicate declaration starts. The parser seam
remained v4 for that tokenization-only change; no AST cache-key shape or storage
policy changed.

## Step 5A.4 Then-Linking Cache Assessment

The [central contract](../../task_contracts/en/STEP5A4-G3-THEN-LINKING.md)
requires v4-to-v5 invalidation because omitted-justification compact statements
now produce a different AST/diagnostic result for the same token and parser
inputs. The token-stream namespace remains v2; cache-key shape and storage
policy do not change.

## Step 5A.5 Local Notation Alias Cache Invalidation

The [central contract](../../task_contracts/en/STEP5A5-G4-NOTATION-ALIASES.md)
requires token-stream invalidation from v2 to v3: the same source and imported
environment can now produce different tokens when an alternative spelling is
registered from an active local original and becomes visible after the alias
semicolon. This is a namespace invalidation only; cache-key shapes, storage
policy, and the frontend public API do not change. `MIZAR_PARSER_CACHE_KEY_VERSION`
remains `mizar-parser/surface-ast-v5` because the parser continues consuming the
existing raw `NotationAlias` tree.

## Step 5A.6 Dependent-Mode Cache Assessment

The [central contract](../../task_contracts/en/STEP5A6-G6-DEPENDENT-MODE-USE.md)
requires v5-to-v6 invalidation because unbracketed type arguments now preserve
their enclosing follow token and avoid recovery for identical tokens and
parser inputs. The v3 token namespace, key shapes, storage policy, and public
frontend API do not change. Focused tests reject historical v5 reuse.

## Step 5A.8 Empty-Justification Cache Assessment

The [central contract](../../task_contracts/en/STEP5A8-G7-EMPTY-JUSTIFICATIONS.md)
requires v6-to-v7 invalidation because legal omitted justifications can change
the AST and diagnostic result for identical token and parser inputs. The token
namespace, cache-key shape, storage policy, and frontend public API remain
unchanged. The real frontend seam regression checks a legal omitted-justification
source, confirms the v7 parser namespace, and compares deterministic replay.

## Retained cache-key storage

`FrontendCacheKeys::canonical_bytes() -> Option<Vec<u8>>` and
`from_canonical_bytes(bytes: &[u8], normalized_path: &NormalizedPath) -> Option<Self>`
transport the complete retained bundle without computing new keys or accepting a cache hit.
The caller supplies the session-owned normalized path; decoding checks its exact wire spelling
and clones it without filesystem access. Versions, identities, editions and fingerprints are
opaque retained values, not checked against current producers or one another.

Canonical UTF-8 JSON is bounded to 16 MiB, including the limit; exact re-encoding must equal
input bytes. The array schema is `["mizar-frontend/cache-keys/v1", source, preprocessed,
active, tokens, ast]`. Records have these fixed positional fields:

- source: `[version, package_id, module_path, normalized_path, source_hash, edition]`;
- preprocessed: `[version, source_hash]`; active: `[version, fingerprint]`;
- tokens: `[version, lexical_hash, active_fingerprint, parser_context, plan]`;
- plan: `[version, default_context, contexts]`; each ordered context is `[start, end, context]`;
- ast: null or `[version, token_stream_hash, parser_version, parser_inputs_hash, edition]`.

Strings are preserved exactly. Hashes are arrays of exactly 32 integer bytes, fingerprints
are u64, and range endpoints are usize with start <= end. Contexts use the existing
[TokenStream context encoding](./lexing.md#tokenstream-storage), shared by crate-private
helpers in lexing. Context order, overlaps and duplicates are retained. No plan topology,
producer version, cross-key relationship, provenance or cache reuse validation is performed.
Unknown schema/tags, wrong shapes/types/widths, reversed ranges, noncanonical bytes and
oversized payloads return None. No SourceId allocation, file access, parser, lexer or new public
type is involved. Existing stable hashes and key version constants do not change.

Inline tests pin fixed wire fields and all context tags independently of the encoder, preserve
all keys and stable hashes (including absent AST, opaque versions and nonuniform plans), and
reject malformed, noncanonical, oversized, path-mismatched and out-of-range inputs.
