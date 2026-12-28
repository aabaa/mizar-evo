# Module: parsing

> Canonical language: English. Japanese companion: [../ja/parsing.md](../ja/parsing.md).

Status: parser-input assembly, source-position-aware operator metadata, the
stub parser seam, a minimal real `mizar-parser` seam, task-12 parser recovery
passthrough, task-20 position-sensitive parser lexing-plan integration, and
task-28 nested block-end recovery follow-through are implemented.

## Purpose

This module implements the frontend pipeline Step 5 (parser invocation). It
calls a parser seam to turn a `TokenStream` into an AST, supplies the parser
inputs derived from the active lexical environment (operator fixity,
string-required grammar contexts), and defines the narrow parser-facing contract
that orchestration uses to precompute parser lexing plans before Step 4
tokenization.

It does not own `SurfaceAst` node definitions (those live in `mizar-syntax` for
the real parser seam) or the grammar, Pratt precedence, recovery, or
annotation-attachment logic (those live in `mizar-parser` for the real parser
seam). It only adapts inputs and outputs at the crate boundary.

See
[architecture/en/02.source_and_frontend.md](../../architecture/en/02.source_and_frontend.md)
"Step 5: Parse", "Syntax and Parser Are Separate Crate Boundaries", and
"Annotations Are Parser-Owned Syntax".

## Public API

```rust
pub const DEFAULT_PARSER_CACHE_KEY_VERSION: &str;
pub const STUB_PARSER_CACHE_KEY_VERSION: &str;
pub const MIZAR_PARSER_CACHE_KEY_VERSION: &str;

pub struct ParseRequest<'a> {
    pub tokens: &'a TokenStream,
    pub parser_inputs: ParserInputs,
}

impl<'a> ParseRequest<'a> {
    pub fn new(tokens: &'a TokenStream, parser_inputs: ParserInputs) -> Self;
}

pub struct ParserInputs {
    pub edition: Edition,
    pub operator_fixity: OperatorFixityTable,
    pub string_required_positions: StringRequiredContext,
}

impl ParserInputs {
    pub fn new(
        edition: Edition,
        operator_fixity: OperatorFixityTable,
        string_required_positions: StringRequiredContext,
    ) -> Self;

    pub fn from_active_environment(
        edition: Edition,
        environment: &ActiveLexicalEnvironment,
    ) -> Self;

    pub fn from_active_environment_and_local_declarations(
        edition: Edition,
        environment: &ActiveLexicalEnvironment,
        local_declarations: &LocalLexicalDeclarations,
    ) -> Self;

    pub fn try_from_active_environment_and_local_declarations<E>(
        edition: Edition,
        environment: &ActiveLexicalEnvironment,
        local_declarations: &LocalLexicalDeclarations,
        map_active_from: impl FnMut(usize) -> Result<usize, E>,
    ) -> Result<Self, E>;
}

pub struct OperatorFixityTable {
    pub entries: Vec<OperatorFixityEntry>,
}

impl OperatorFixityTable {
    pub fn empty() -> Self;
    pub fn is_empty(&self) -> bool;
    pub fn try_from_active_environment_and_local_declarations<E>(
        environment: &ActiveLexicalEnvironment,
        local_declarations: &LocalLexicalDeclarations,
        map_active_from: impl FnMut(usize) -> Result<usize, E>,
    ) -> Result<Self, E>;
}

pub struct OperatorFixityEntry {
    pub spelling: Arc<str>,
    pub fixity: OperatorFixity,
    pub precedence: u8,
    pub active_from: usize,
}

pub enum OperatorFixity {
    Prefix,
    Infix(OperatorAssociativity),
    Postfix,
}

pub enum OperatorAssociativity {
    Left,
    Right,
    NonAssociative,
}

pub enum StringRequiredContext {
    None,
    PositionSensitive,
    UniformForTest,
}

impl StringRequiredContext {
    pub fn parser_lex_context(self) -> ParserLexContext;
    pub fn parser_lexing_plan(self, lexical_text: &str) -> ParserLexingPlan;
}

pub trait ParserSeam {
    type Ast;
    type Diagnostic;

    fn cache_key_version(&self) -> ParserCacheKeyVersion;
    fn parse(&self, request: ParseRequest<'_>) -> ParseOutput<Self::Ast, Self::Diagnostic>;
}

pub struct ParserCacheKeyVersion {
    pub version: Arc<str>,
}

impl ParserCacheKeyVersion {
    pub fn new(version: impl Into<Arc<str>>) -> Self;
}

pub struct ParseOutput<A, D> {
    pub ast: Option<A>,
    pub diagnostics: Vec<D>,
}

impl<A, D> ParseOutput<A, D> {
    pub fn new(ast: Option<A>, diagnostics: Vec<D>) -> Self;
}

pub struct StubParserSeam;

pub struct MizarParserSeam;
```

`SurfaceAst` and `SyntaxDiagnostic` are owned by `mizar-syntax`. The real
`MizarParserSeam` delegates to the `mizar-parser` entry point and returns those
outputs unchanged. `StubParserSeam` remains available for source-to-token
coordinator paths and returns `ast = None` plus an empty diagnostic list.
`ParserInputs` is derived by the frontend from the active lexical environment
and edition after Step 3; callers do not supply it to the top-level frontend
coordinator.
`ParserSeam::cache_key_version` supplies the parser component of
`SurfaceAstCacheKey`; `MizarParserSeam` and `StubParserSeam` use explicit
versions, while custom seams inherit a conservative custom-seam version unless
they override it.

`SurfaceAst` reuse requires the token stream hash, parser version, parser input
hash, range-aware operator view hash, and edition to match. Parser output is
syntax only; it is not a semantic `DependencySlice` and cannot authorize proof
reuse.

`OperatorFixity` and `OperatorAssociativity` are deliberately exhaustive in the
frontend parser-input API. They mirror the parser-facing closed operator
metadata currently accepted by `mizar-parser`: prefix, postfix, and infix
fixity, with left/right/non-associative infix associativity. Any future
operator model that adds a fixity or associativity class must update this API,
`mizar-parser`, cache-key hashing, and the public enum lint-policy guard
together rather than silently falling through a non-exhaustive match.

`operator_fixity` is populated from dependency lexical summaries and
current-module local declarations. For any visible symbolic functor whose
notation is operator-shaped, the summary producer is responsible for exposing
either the declared metadata or the Chapter 10 / Appendix B default (`64`,
non-associative for infix forms with no declaration). The lexer exposes local
operator declarations in lexical-text byte coordinates; orchestration maps each
activation point through the `SpanBridge` so `OperatorFixityEntry.active_from`
is in the same source-coordinate byte space as parser token spans.
`ParserInputs` copies only those grammar-affecting spelling-level facts into
deterministic parser entries. It does not infer missing notation forms,
synthesize default precedence after the summary boundary, or choose an
overload root. Symbols with no exposed operator metadata are omitted, and
callers may still provide explicit synthetic parser inputs for bounded seam
tests.
`StringRequiredContext::PositionSensitive` is the normal source-to-token mode:
it asks the frontend to precompute a `ParserLexingPlan` over lexical byte ranges
before tokenization. `StringRequiredContext::None` remains available for
synthetic parser inputs that intentionally disable parser-assisted lexing, and
`UniformForTest` is only for bounded tests that intentionally run the whole lexer
under `ParserLexContext::string_required()`. Position-specific string-required
spans and parser-driven symbol-kind filters are represented by
`ParserLexingPlan`; they do not expose arbitrary parser state to the lexer.

With the stub parser seam, `ast = None` is the expected placeholder result. The
real parser seam returns a minimal `SurfaceAst` for recovered token streams,
including recovery nodes for missing `end` after block-stack matching and for
expected string literal positions. It may return `ast = None` when
parsing cannot recover enough structure for downstream phases. Lexical and
syntax diagnostics are still returned.

## Dependencies

- Internal: `lexing` (provides `TokenStream`), `lexical_env` (provides the data
  for `ParserInputs`), `orchestration` (consumes `ParseOutput`).
- External: `mizar-session` (`Edition`, `SourceRange` carried inside AST nodes),
  `mizar-syntax` (`SurfaceAst`, `SyntaxDiagnostic`), and `mizar-parser`
  (grammar entry point and minimal Pratt parsing).

This module is consumed by orchestration to assemble `FrontendOutput`.

## Data Structures

### Parser Inputs

`ParserInputs` is the frontend-assembled bundle of grammar-affecting
configuration: language edition, operator fixity derived from the active
lexical environment plus local declarations, and the registry of
string-required argument positions. Fixity entries contain spelling, fixity
kind, precedence, infix associativity when applicable, and the source byte
offset from which the metadata is active. They intentionally do not carry a
symbol id because operator metadata attaches to a spelling, not a selected
overload root. It is the parser-facing counterpart to the lexer's
`ParserLexContext`: it never carries arbitrary scope or resolver state.

### Parser Seam and Surface AST Handoff

The parser seam lets the frontend compile and test either the stubbed
source-to-token pipeline or the real parser boundary. The real seam preserves
source order and `SourceRange`s in `SurfaceAst` token nodes, supports explicit
prefix/postfix/infix fixity through the parser Pratt boundary, and forwards
parser recovery markers unchanged. Later parser tasks expand that same boundary
with full module/item nodes, annotation attachment, doc-comment attachment, and
broader recovery markers. The frontend passes parser output through unchanged;
it does not rewrite, prune, or interpret nodes.

## Algorithm / Logic

### Parse a token stream

1. Use `StringRequiredContext::PositionSensitive` to build the
   `ParserLexingPlan` before tokenization.
2. Tokenization collects current-module local lexical declarations and returns
   them on `TokenStream`.
3. Build final `ParserInputs` from the active lexical environment, local
   declarations, and edition. Local operator activation offsets are mapped from
   lexical-text bytes to source bytes before reaching the parser.
4. Invoke the configured `ParserSeam` with the `TokenStream` and inputs. The
   stub seam returns `ast = None` with no syntax diagnostics.
5. The parser preserves token nodes in source order, builds operator
   expression nodes when operator fixity is supplied, and preserves recovery
   markers for missing `end` after block-stack matching and expected string
   literals. Later parser tasks add full module/item parsing,
   annotation and doc-comment attachment, and broader synchronization coverage.
6. Return the `SurfaceAst` plus syntax diagnostics, or `ast = None` when the
   parser reports unrecoverable input.

Parser-assisted disambiguation uses a precomputed, position-sensitive plan rather
than interleaving parser and lexer execution. The parser-facing inputs select
`StringRequiredContext::PositionSensitive`, orchestration derives one
`ParserLexingPlan` from the lexical text, and Step 4 applies the plan by passing
only `ParserLexContext` values to the lexer. The lexer still must not receive
arbitrary parser state, and the parser must not mutate lexer internals directly.

## Error Handling

Syntax diagnostics come from `mizar-parser`; the frontend does not add syntax
error categories. The parser can emit `UnexpectedErrorToken`, `DanglingOperator`,
`NonAssociativeOperatorChain`, `MissingEnd`, `MissingStringLiteral`, and
`UnrecoverableInput`. Recoverable missing constructs are represented by explicit
`SurfaceNodeKind::ErrorRecovery` nodes marked `recovered`; unrecoverable input
returns diagnostics with `ast = None`. Broader diagnostics such as general
unexpected tokens, unmatched delimiters, and malformed annotation argument lists
remain future parser/recovery work. The stub seam still emits no syntax
diagnostics and returns `ast = None`.
`DiagnosticClass::AnnotationSyntax` is therefore still an orchestration-level
reserved class rather than a parser-backed producer surface.

## Tests

Key scenarios:

- the stub seam returns `ast = None` and no diagnostics;
- `ParserInputs` derives deterministic operator-fixity entries from active
  lexical environment summaries and local declarations that expose declared or
  spec-defaulted fixity, maps local activation offsets into parser source
  coordinates, omits symbols without operator metadata, and uses
  `StringRequiredContext::PositionSensitive` for normal source-to-token paths;
- the real seam parses a well-formed token stream to a `SurfaceAst` with
  preserved source order and `SourceRange`s;
- the real seam preserves token-kind adaptation and returns parser diagnostics
  unchanged;
- explicit and summary-derived operator fixity drive Pratt precedence and
  associativity/fixity for supported prefix, infix, and postfix operators;
- `active_from` reaches the real parser seam, and future operator metadata
  does not affect an earlier token;
- recovered and unknown tokens are preserved but do not become infix operators;
- non-associative chains of the same operator are diagnosed while different
  operators at the same precedence remain distinct;
- missing `end` recovers conservatively at EOF with an explicit recovery node
  for still-open block starts after matching available `end` tokens;
- one-token unrecoverable `end` input preserves `ast = None` plus syntax
  diagnostics;
- missing string literals at uniform string-required positions are diagnosed
  using synthetic token streams, while real source-text annotation string
  arguments are tokenized through the position-sensitive plan;
- annotation nodes, malformed annotation recovery, and doc-comment attachment
  remain future parser/recovery coverage.

## Constraints and Assumptions

- This module does not own AST node definitions or grammar/recovery logic.
- The parser consumes the token stream produced by the frontend. If
  parser-assisted lexing is needed for string literals, the parser communicates
  only through the agreed narrow context/plan object and never exposes arbitrary
  parser state to the lexer.
- `ParserInputs` carries only grammar-affecting configuration, not resolver state.
- `SurfaceAst` may contain recovery nodes; later phases must tolerate or reject
  them explicitly.
- The `SurfaceAst` cache key is the token-stream hash plus parser version,
  parser inputs hash, and edition.

## `PARSER-RECOVERY-B1B1P-P1-FE` Passthrough Freeze

The real seam needs no production change for the nine parser-owned fallback
corrections: it already returns `SurfaceAst` and syntax diagnostics unchanged.
A real-provider regression in `tests/determinism.rs` must observe recovered
AST/recovery structure and diagnostics for every frozen byte mutation and
compare two complete frontend runs. The five documented unmatched-`end`
`ast = None` mutations remain outside the slice. No parser input, public seam
API, grammar, or diagnostic contract changes.

Implementation result: the regression now observes all nine recovered cases,
the unchanged valid source, and all five excluded `ast = None` controls
through `MizarParserSeam`; no production seam change was needed.

## `PARSER-TEMPLATE-TYPEHEAD-277P1` Parser Version Freeze

The [central contract](../../task_contracts/en/PARSER-TEMPLATE-TYPEHEAD-277P1.md)
is implemented with `MIZAR_PARSER_CACHE_KEY_VERSION` moved from
`mizar-parser/surface-ast-v2` to v3. The target source previously returned a
recovered AST and now returns the exact complete AST with zero parser
diagnostics, so v2 cannot identify both artifacts. The seam API and token
adaptation are unchanged, and this cache change does not interpret template
parameters. The focused real-seam replay/control test passes; final closure
state remains owned by the central contract.

## Step 5A.2 Local Notation Parser Version

The [central contract](../../task_contracts/en/STEP5A2-G1-LOCAL-NOTATION.md)
moves `MIZAR_PARSER_CACHE_KEY_VERSION` from v3 to v4. Local functor defaults
enter the existing `ParserInputs` fixity table, and prefix template applications
preserve template arguments before the operand. The seam API and token
adaptation remain unchanged; completion state is contract-owned.

## Step 5A.4 Then-Linking Parser Version

The [central contract](../../task_contracts/en/STEP5A4-G3-THEN-LINKING.md)
moves `MIZAR_PARSER_CACHE_KEY_VERSION` from v4 to v5. The same token stream now
produces a complete omitted-justification compact statement, including beneath
`then`, instead of parser recovery. The seam API and token adaptation remain
unchanged; completion state is contract-owned.

## Step 5A.6 Dependent-Mode Parser Version

The [central contract](../../task_contracts/en/STEP5A6-G6-DEPENDENT-MODE-USE.md)
moves `MIZAR_PARSER_CACHE_KEY_VERSION` from v5 to v6 because the same tokens and
parser inputs now retain an outer type-expression follow token without a
recovery diagnostic. The seam and token-adaptation APIs remain unchanged. A
real-source frontend regression parses both exact G6 sources without
diagnostics; final closure state remains contract-owned.

## Step 5A.8 Empty-Justification Parser Version

The [central contract](../../task_contracts/en/STEP5A8-G7-EMPTY-JUSTIFICATIONS.md)
moves `MIZAR_PARSER_CACHE_KEY_VERSION` from
`mizar-parser/surface-ast-v6` to v7. The same tokens and parser inputs can now
produce an AST without fabricated justification or recovery nodes when an
obligation is legally followed immediately by `;`. The frontend seam and token
adaptation APIs remain unchanged; the frontend only forwards the parser result
and invalidates the previous AST-cache namespace.

## Bare algorithm failure cache namespace
Bare fail required namespacev8, expr types v9 and Binder set/grouped/body roots v10. Binder list/algorithm roots used v11; container-value roots used v12. Optional match otherwise used v13. Mathematical/definition Binder roots used v14. Ordinary qua constructor-field ownership used v15. Of/over constructor and generic-template Binder actuals used v16. Ordinary formula/iterative Binder term slots used v17. Complete general-constructor and generic-template bracket term candidates used v18. Unary attribute argument ownership at root types and ordinary qua targets used mizar-parser/surface-ast-v19 for identical caller-supplied tokens/parser inputs mishandled by v18; attribute argument-list continuation past stale recovery endpoints requires mizar-parser/surface-ast-v20 for identical inputs mishandled by v19. Complete attribute dispatch at bracket/template and single-reference bare-is sites requires mizar-parser/surface-ast-v21 for identical inputs mishandled by v20. Retiring exhaustive also changes the existing reserved-vocabulary token fingerprint. Token namespace/key shapes/storage stay unchanged; coordinator token keys already fingerprint the full reserved vocabulary. Explicit-ending bare attribute chains, including uppercase spellings, require mizar-parser/surface-ast-v22 for identical inputs mishandled by v21. Contextual replay boolean options require mizar-parser/surface-ast-v23 for identical inputs mishandled by v22. Terminating definition labels require mizar-parser/surface-ast-v24 for identical inputs mishandled by v23. Explicit formula algorithm RHS candidates require mizar-parser/surface-ast-v25 for identical inputs mishandled by v24. Explicit ordinary-term computation calls require mizar-parser/surface-ast-v26 for identical inputs mishandled by v25. Explicit formula MatchCase patterns require mizar-parser/surface-ast-v27 because the same tokens and parser inputs now produce FormulaExpression pattern children. Bare Boolean pattern operands require mizar-parser/surface-ast-v28 because those same tokens and inputs now produce contextual TermExpression children. Selected algorithm RHS bare Boolean references and strict declaration-tail stops require mizar-parser/surface-ast-v29 for the same parser inputs. Separately, lexical comma ownership changes scope bindings/diagnostics and may change tokens on the same source, so the token cache advances v4 to v5; key shapes/storage remain unchanged. Explicit contextual computation FormulaExpression inputs and direct thesis placement require mizar-parser/surface-ast-v30 for identical tokens/parser inputs; token namespace, key shapes and storage are unchanged.

[Parser v58](cache_key.md) combines [term-list recovery at `end`](../../mizar-parser/en/recovery.md), [compact statements whose proofs contain iterative equality](../../mizar-parser/en/grammar.md#task-19-conclusions-then-and-iterative-equality) and [bracket operands in predicate chains](../../../spec/en/14.formulas.md#1421-predicate-applications). Identical tokens and parser inputs can produce different trees or diagnostics from each separate candidate.

AC1 introduced `mizar-parser/surface-ast-v54` for [mandatory result annotations and valued returns](../../mizar-parser/en/grammar.md#algorithm-formula-rhs-boundary).

Historical `mizar-parser/surface-ast-v53` covered #252 R8 legacy Algorithm placeholder recovery. Module parsing and block recovery share the existing declaration-start recognition, including modifier-prefixed and incomplete named headers. Unrecognized legacy placeholders open one outer recovery block without a later `;` or `end` cancelling it. Recognized declarations keep the existing header-boundary and body recovery; syntax acceptance and external-declaration eligibility are unchanged. Token v11 is unchanged. Historical v52 covered #252 R7 block recovery when the next effective token after a bare `algorithm` is reserved `end`. The inner Algorithm consumes the real `end`, leaving the outer definition missing its `end`. This applies across spaces/newlines and with or without a trailing semicolon. Named incomplete headers retain their existing recovery. Token v11 separately covers the lexical scope change. Historical v51 covered #252 R3 recovery before a sibling Algorithm following an unterminated header decreasing clause. Historical v50 covered AC2/R1 typed bodyless Algorithm boundaries and recovery. The [cache-key owner](cache_key.md) records the unused-generation provenance. Version 36 covered repeated and unsafe clauses, tuple writes and literal failure. Version 35 covered contiguous mixed predicate heads; v34 covered ordinary `in`, mixed chains and removal of the snapshot and claim productions. Version 33 separated inputs because the Boolean option key changed from `replay` to `evidence` even for identical parser inputs. Reserved-word membership also enters the lexical environment fingerprint.
