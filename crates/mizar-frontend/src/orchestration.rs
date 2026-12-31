//! End-to-end frontend orchestration for source-to-syntax processing.
//!
//! Canonical behavior is specified in the
//! [orchestration design spec](../../../../doc/design/mizar-frontend/en/orchestration.md).

use crate::cache_key::{
    ActiveLexicalEnvironmentCacheKey, FrontendCacheKeys, ParserLexingPlanCacheKey,
    PreprocessedSourceCacheKey, SourceUnitCacheKey, SurfaceAstCacheKey, TokenStreamCacheKey,
};
use crate::lexical_env::{
    FrontendLexicalEnvironmentError, LexicalEnvironmentDiagnostic,
    LexicalEnvironmentDiagnosticCode, LexicalEnvironmentRequest, LexicalSummaryProvider, ModuleId,
    build_active_lexical_environment,
};
use crate::lexing::{
    LexRecoveryHint, LexingDiagnostic, LexingDiagnosticKind, LexingDiagnosticPayload, TokenStream,
    TokenizeRequest, tokenize,
};
use crate::parsing::{ParseRequest, ParserInputs, ParserSeam};
use crate::preprocess::{
    ImportPrescanDiagnosticCode, PreprocessDiagnostic, PreprocessDiagnosticKind,
    PreprocessedSource, SourcePreprocessDiagnosticCode,
};
use crate::source::{SourceUnit, SourceUnitLoader, SourceUnitRequest, register_source_unit};
use crate::span_bridge::{
    LexerByteSpan, SpanBridge, SpanBridgeError, decode_source_anchor, decode_source_range,
    encode_source_anchor, encode_source_range,
};
use mizar_lexer::{LexDiagnosticCode, ScopeSkeletonDiagnosticCode};
use mizar_session::{
    DocumentUri, NormalizedPath, SessionIdAllocator, SourceAnchor, SourceId, SourceInput,
    SourceLoadError, SourceOriginInput, SourceRange,
};
use std::cmp::Ordering;
use std::error::Error;
use std::fmt;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

const FRONTEND_OUTPUT_DISK_PREFIX: &[u8] = b"mizar-frontend-output-disk-v1";
const FRONTEND_OUTPUT_OPEN_BUFFER_PREFIX: &[u8] = b"mizar-frontend-output-open-buffer-v1";
const FRONTEND_OUTPUT_DISK_MAX_BYTES: usize = 64 * 1024 * 1024;
const DIAGNOSTIC_CODES: [DiagnosticCode; 28] = [
    DiagnosticCode::SourceLoad,
    DiagnosticCode::Preprocess(PreprocessDiagnosticKind::SourcePrecondition(
        SourcePreprocessDiagnosticCode::CarriageReturn,
    )),
    DiagnosticCode::Preprocess(PreprocessDiagnosticKind::SourcePrecondition(
        SourcePreprocessDiagnosticCode::NonAsciiCode,
    )),
    DiagnosticCode::Preprocess(PreprocessDiagnosticKind::SourcePrecondition(
        SourcePreprocessDiagnosticCode::UnterminatedMultiLineComment,
    )),
    DiagnosticCode::Preprocess(PreprocessDiagnosticKind::ImportPrescan(
        ImportPrescanDiagnosticCode::MissingModulePath,
    )),
    DiagnosticCode::Preprocess(PreprocessDiagnosticKind::ImportPrescan(
        ImportPrescanDiagnosticCode::EmptyModulePathComponent,
    )),
    DiagnosticCode::Preprocess(PreprocessDiagnosticKind::ImportPrescan(
        ImportPrescanDiagnosticCode::MissingAlias,
    )),
    DiagnosticCode::Preprocess(PreprocessDiagnosticKind::ImportPrescan(
        ImportPrescanDiagnosticCode::MissingSemicolon,
    )),
    DiagnosticCode::Preprocess(PreprocessDiagnosticKind::ImportPrescan(
        ImportPrescanDiagnosticCode::UnexpectedToken,
    )),
    DiagnosticCode::Preprocess(PreprocessDiagnosticKind::RawImportScan),
    DiagnosticCode::LexicalEnvironment(LexicalEnvironmentDiagnosticCode::UnresolvedImport),
    DiagnosticCode::LexicalEnvironment(LexicalEnvironmentDiagnosticCode::MissingSummary),
    DiagnosticCode::LexicalEnvironment(LexicalEnvironmentDiagnosticCode::UserSymbolImportConflict),
    DiagnosticCode::LexicalEnvironment(LexicalEnvironmentDiagnosticCode::InvalidUserSymbolSpelling),
    DiagnosticCode::LexicalEnvironment(LexicalEnvironmentDiagnosticCode::InvalidUserSymbolArity),
    DiagnosticCode::LexicalEnvironment(LexicalEnvironmentDiagnosticCode::ReservedWordCollision),
    DiagnosticCode::LexicalEnvironment(LexicalEnvironmentDiagnosticCode::ReservedSymbolCollision),
    DiagnosticCode::Lexing(LexingDiagnosticKind::RawScan),
    DiagnosticCode::Lexing(LexingDiagnosticKind::ScopeSkeleton(
        ScopeSkeletonDiagnosticCode::MalformedBinderList,
    )),
    DiagnosticCode::Lexing(LexingDiagnosticKind::ScopeSkeleton(
        ScopeSkeletonDiagnosticCode::UnsupportedBinderShape,
    )),
    DiagnosticCode::Lexing(LexingDiagnosticKind::ScopeSkeleton(
        ScopeSkeletonDiagnosticCode::DuplicateBindingName,
    )),
    DiagnosticCode::Lexing(LexingDiagnosticKind::ScopeSkeleton(
        ScopeSkeletonDiagnosticCode::UnmatchedEnd,
    )),
    DiagnosticCode::Lexing(LexingDiagnosticKind::ScopeSkeleton(
        ScopeSkeletonDiagnosticCode::MissingEnd,
    )),
    DiagnosticCode::Lexing(LexingDiagnosticKind::Lexer(
        LexDiagnosticCode::NoValidTokenCandidate,
    )),
    DiagnosticCode::Lexing(LexingDiagnosticKind::Lexer(
        LexDiagnosticCode::ParserContextRejectedCandidate,
    )),
    DiagnosticCode::Lexing(LexingDiagnosticKind::Lexer(
        LexDiagnosticCode::AmbiguousUserSymbol,
    )),
    DiagnosticCode::Lexing(LexingDiagnosticKind::Lexer(
        LexDiagnosticCode::MalformedStringLiteral,
    )),
    DiagnosticCode::Lexing(LexingDiagnosticKind::Lexer(
        LexDiagnosticCode::UnsupportedRawToken,
    )),
];
const DIAGNOSTIC_CLASSES: [DiagnosticClass; 9] = [
    DiagnosticClass::SourceLoad,
    DiagnosticClass::LexicalPrecondition,
    DiagnosticClass::CommentStructure,
    DiagnosticClass::ImportPrescan,
    DiagnosticClass::LexicalEnvironment,
    DiagnosticClass::ScopeSkeleton,
    DiagnosticClass::Tokenization,
    DiagnosticClass::Syntax,
    DiagnosticClass::AnnotationSyntax,
];

/// Complete frontend output for one source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrontendOutput<A> {
    /// Loaded source unit.
    pub source: SourceUnit,
    /// Preprocessed source and import stubs.
    pub preprocessed: PreprocessedSource,
    /// Token stream produced from the preprocessed source.
    pub tokens: TokenStream,
    /// Parser AST, absent when the configured parser produced no AST.
    pub ast: Option<A>,
    /// Recoverable diagnostics merged across frontend phases.
    pub diagnostics: Vec<FrontendDiagnostic>,
    /// Layered content cache keys for the output.
    pub cache_keys: FrontendCacheKeys,
}

impl FrontendOutput<mizar_syntax::SurfaceAst> {
    /// Encodes a complete disk-source frontend output for retained storage.
    pub fn canonical_disk_bytes(&self) -> Option<Vec<u8>> {
        self.canonical_storage_bytes(None)
    }

    /// Encodes complete native OpenBuffer output bound to the captured raw input.
    pub fn canonical_open_buffer_bytes(&self, input: &SourceInput) -> Option<Vec<u8>> {
        if !matches!(input.origin, SourceOriginInput::OpenBuffer { .. }) {
            return None;
        }
        self.canonical_storage_bytes(Some(input))
    }

    fn comment_metadata_fingerprint(
        &self,
        original_text: &Arc<str>,
    ) -> Option<mizar_session::Hash> {
        use mizar_session::{LoadingOrigin, SourceOrigin};
        let bytes = match self.source.origin {
            SourceOrigin::Disk => self.canonical_disk_bytes(),
            SourceOrigin::OpenBuffer { version } => {
                let mut portable = self.clone();
                if let Some(map) = &mut portable.source.loading_map {
                    let LoadingOrigin::OpenBufferText { uri, .. } = &mut map.origin else {
                        return None;
                    };
                    // URI is local capture provenance, not portable metadata identity.
                    uri.clear();
                }
                portable.canonical_open_buffer_bytes(&SourceInput {
                    package_id: self.source.package_id.clone(),
                    module_path: self.source.module_path.clone(),
                    normalized_path: self.source.normalized_path.clone(),
                    edition: self.source.edition.clone(),
                    origin: SourceOriginInput::OpenBuffer {
                        uri: String::new(),
                        expected_version: version,
                        actual_version: version,
                        text: original_text.clone(),
                    },
                })
            }
            _ => None,
        }?;
        Some(mizar_session::Hash::from_bytes(
            *blake3::hash(&bytes).as_bytes(),
        ))
    }

    fn canonical_storage_bytes(&self, input: Option<&SourceInput>) -> Option<Vec<u8>> {
        // Native correction evidence is retained in memory, never in the phase codec.
        if self
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.export_semicolon_insertion.is_some())
        {
            return None;
        }
        let open_input =
            input.filter(|input| matches!(input.origin, SourceOriginInput::OpenBuffer { .. }));
        let prefix = if open_input.is_some() {
            FRONTEND_OUTPUT_OPEN_BUFFER_PREFIX
        } else {
            FRONTEND_OUTPUT_DISK_PREFIX
        };
        let source_id = self.source.source_id;
        if self.preprocessed.source_id != source_id || self.tokens.source_id != source_id {
            return None;
        }
        if self
            .ast
            .as_ref()
            .is_some_and(|ast| ast.source_id != source_id)
            || self.cache_keys.source.normalized_path != self.source.normalized_path
        {
            return None;
        }
        let diagnostics = self
            .diagnostics
            .iter()
            .map(|diagnostic| {
                let code = match &diagnostic.code {
                    DiagnosticCode::Syntax(code) => serde_json::json!([28, code.as_ref()]),
                    code => serde_json::json!([DIAGNOSTIC_CODES
                        .iter()
                        .position(|entry| entry == code)?]),
                };
                let class = DIAGNOSTIC_CLASSES
                    .iter()
                    .position(|class| *class == diagnostic.class)?;
                let DiagnosticLocation::SourceRange(primary) = &diagnostic.location else {
                    return None;
                };
                let secondary = diagnostic
                    .secondary
                    .iter()
                    .map(|anchor| encode_source_anchor(anchor, source_id))
                    .collect::<Option<Vec<_>>>()?;
                Some(serde_json::json!([
                    code,
                    diagnostic.message.as_ref(),
                    class,
                    encode_source_range(*primary, source_id)?,
                    secondary,
                    diagnostic.recovery_note
                ]))
            })
            .collect::<Option<Vec<_>>>()?;
        let diagnostic_bytes = serde_json::to_vec(&diagnostics).ok()?;
        let fields = [
            match open_input {
                Some(input) => self.source.canonical_open_buffer_bytes(input)?,
                None => self.source.canonical_disk_bytes()?,
            },
            self.preprocessed.canonical_bytes()?,
            self.tokens.canonical_bytes()?,
            match &self.ast {
                Some(ast) => ast.canonical_bytes()?,
                None => Vec::new(),
            },
            diagnostic_bytes,
            self.cache_keys.canonical_bytes()?,
        ];
        let total = fields.iter().try_fold(prefix.len(), |size, field| {
            size.checked_add(8)?.checked_add(field.len())
        })?;
        if total > FRONTEND_OUTPUT_DISK_MAX_BYTES {
            return None;
        }
        let mut bytes = Vec::with_capacity(total);
        bytes.extend_from_slice(prefix);
        for field in fields {
            bytes.extend_from_slice(&u64::try_from(field.len()).ok()?.to_le_bytes());
            bytes.extend_from_slice(&field);
        }
        Some(bytes)
    }

    /// Restores retained storage with caller-validated disk input and a current source ID.
    pub fn from_canonical_disk_bytes(
        bytes: &[u8],
        source_id: SourceId,
        input: &SourceInput,
    ) -> Option<Self> {
        if !matches!(input.origin, SourceOriginInput::Disk { .. }) {
            return None;
        }
        Self::from_canonical_storage_bytes(bytes, source_id, input)
    }

    /// Restores complete OpenBuffer storage with a captured input and current identity.
    pub fn from_canonical_open_buffer_bytes(
        bytes: &[u8],
        source_id: SourceId,
        input: &SourceInput,
    ) -> Option<Self> {
        if !matches!(input.origin, SourceOriginInput::OpenBuffer { .. }) {
            return None;
        }
        Self::from_canonical_storage_bytes(bytes, source_id, input)
    }

    /// Restores complete Disk or OpenBuffer storage without executing frontend phases.
    pub fn from_canonical_storage_bytes(
        bytes: &[u8],
        source_id: SourceId,
        input: &SourceInput,
    ) -> Option<Self> {
        if bytes.len() > FRONTEND_OUTPUT_DISK_MAX_BYTES {
            return None;
        }
        let prefix = match &input.origin {
            SourceOriginInput::Disk { .. } => FRONTEND_OUTPUT_DISK_PREFIX,
            SourceOriginInput::OpenBuffer { .. } => FRONTEND_OUTPUT_OPEN_BUFFER_PREFIX,
            _ => return None,
        };
        let mut remaining = bytes.strip_prefix(prefix)?;
        let mut fields = Vec::with_capacity(6);
        for _ in 0..6 {
            let (length, rest) = remaining.split_at_checked(8)?;
            let length = usize::try_from(u64::from_le_bytes(length.try_into().ok()?)).ok()?;
            let (field, rest) = rest.split_at_checked(length)?;
            fields.push(field);
            remaining = rest;
        }
        if !remaining.is_empty() {
            return None;
        }
        let [
            source_bytes,
            preprocess_bytes,
            token_bytes,
            ast_bytes,
            diagnostic_bytes,
            key_bytes,
        ] = fields.try_into().ok()?;
        let source = SourceUnit::from_canonical_storage_bytes(source_bytes, source_id, input)?;
        let preprocessed = PreprocessedSource::from_canonical_bytes(preprocess_bytes, source_id)?;
        let tokens = TokenStream::from_canonical_bytes(token_bytes, source_id)?;
        let ast = if ast_bytes.is_empty() {
            None
        } else {
            Some(mizar_syntax::SurfaceAst::from_canonical_bytes(
                ast_bytes, source_id,
            )?)
        };
        let records: serde_json::Value = serde_json::from_slice(diagnostic_bytes).ok()?;
        let diagnostics = records
            .as_array()?
            .iter()
            .map(|record| {
                let [code, message, class, primary, secondary, recovery_note] =
                    record.as_array()?.as_slice()
                else {
                    return None;
                };
                let code = match code.as_array()?.as_slice() {
                    [tag] => DIAGNOSTIC_CODES
                        .get(usize::try_from(tag.as_u64()?).ok()?)?
                        .clone(),
                    [tag, syntax] if tag.as_u64()? == 28 => {
                        DiagnosticCode::Syntax(Arc::from(syntax.as_str()?))
                    }
                    _ => return None,
                };
                let class = *DIAGNOSTIC_CLASSES.get(usize::try_from(class.as_u64()?).ok()?)?;
                let secondary = secondary
                    .as_array()?
                    .iter()
                    .map(|anchor| decode_source_anchor(anchor, source_id))
                    .collect::<Option<Vec<_>>>()?;
                let recovery_note = if recovery_note.is_null() {
                    None
                } else {
                    Some(recovery_note.as_str()?.to_owned())
                };
                Some(FrontendDiagnostic {
                    code,
                    message: Arc::from(message.as_str()?),
                    class,
                    location: DiagnosticLocation::SourceRange(decode_source_range(
                        primary, source_id,
                    )?),
                    secondary,
                    recovery_note,
                    export_semicolon_insertion: None,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        let cache_keys =
            FrontendCacheKeys::from_canonical_bytes(key_bytes, &source.normalized_path)?;
        let output = Self {
            source,
            preprocessed,
            tokens,
            ast,
            diagnostics,
            cache_keys,
        };
        (output.canonical_storage_bytes(Some(input))?.as_slice() == bytes).then_some(output)
    }
}

/// Frontend coordinator parameterized by loader, provider, and parser seam.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frontend<L, P, PS>
where
    L: SourceUnitLoader,
    P: LexicalSummaryProvider,
    PS: ParserSeam,
{
    loader: L,
    provider: P,
    parser: PS,
}

impl<L, P, PS> Frontend<L, P, PS>
where
    L: SourceUnitLoader,
    P: LexicalSummaryProvider,
    PS: ParserSeam,
    PS::Diagnostic: FrontendParserDiagnostic,
{
    /// Creates a frontend coordinator.
    pub fn new(loader: L, provider: P, parser: PS) -> Self {
        Self {
            loader,
            provider,
            parser,
        }
    }

    /// Runs the frontend pipeline for one source request.
    /// `MIZAR_FRONTEND_PHASE_TIMINGS` enables per-call counts and elapsed nanoseconds on stderr.
    /// These cover load, preprocess, environment, tokenize and parse calls only;
    /// cache keys, parser-input construction and finalization are outside the intervals.
    pub fn run(
        &self,
        request: SourceUnitRequest,
        ids: &dyn SessionIdAllocator,
    ) -> Result<FrontendOutput<PS::Ast>, FrontendError> {
        let mut report = |phase, elapsed: Duration| {
            eprintln!(
                "mizar_frontend_phase phase={phase} calls=1 elapsed_ns={}",
                elapsed.as_nanos()
            );
        };
        let observe = std::env::var_os("MIZAR_FRONTEND_PHASE_TIMINGS").is_some();
        self.run_observed(request, ids, observe.then_some(&mut report))
    }

    fn run_observed(
        &self,
        request: SourceUnitRequest,
        ids: &dyn SessionIdAllocator,
        mut observer: Option<&mut dyn FnMut(&'static str, Duration)>,
    ) -> Result<FrontendOutput<PS::Ast>, FrontendError> {
        let source_load_input = request.input.clone();
        let source = measure_phase(&mut observer, "source_load", || {
            self.loader.load_source_unit(request, ids)
        })
        .map_err(|source| FrontendError::SourceLoad {
            diagnostic: Box::new(source_load_diagnostic(&source_load_input, &source)),
            source: Box::new(source),
        })?;

        self.run_loaded_observed(source, observer)
    }

    /// Runs the existing frontend pipeline on an already loaded source.
    /// Supports the same optional phase observations as [`Self::run`], without source loading.
    /// Preserves its identity and maps without loading or allocating source ids.
    /// The caller is responsible for validating the source's snapshot binding.
    ///
    /// Span-map and lexical-provider failures are returned unchanged.
    /// Recoverable diagnostics remain in the output even when no AST is produced.
    /// Source-loading failures are exclusive to [`Self::run`].
    pub fn run_loaded(&self, source: SourceUnit) -> Result<FrontendOutput<PS::Ast>, FrontendError> {
        let mut report = |phase, elapsed: Duration| {
            eprintln!(
                "mizar_frontend_phase phase={phase} calls=1 elapsed_ns={}",
                elapsed.as_nanos()
            );
        };
        let observe = std::env::var_os("MIZAR_FRONTEND_PHASE_TIMINGS").is_some();
        self.run_loaded_observed(source, observe.then_some(&mut report))
    }

    fn run_loaded_observed(
        &self,
        source: SourceUnit,
        mut observer: Option<&mut dyn FnMut(&'static str, Duration)>,
    ) -> Result<FrontendOutput<PS::Ast>, FrontendError> {
        let mut bridge = SpanBridge::new();
        register_source_unit(&mut bridge, &source)
            .map_err(|source| FrontendError::SpanBridge { source })?;
        let preprocessed = measure_phase(&mut observer, "preprocess", || {
            crate::preprocess::preprocess(&source, &mut bridge)
        })
        .map_err(|source| FrontendError::SpanBridge { source })?;
        let lexical_environment = measure_phase(&mut observer, "lexical_environment", || {
            build_active_lexical_environment(
                &LexicalEnvironmentRequest {
                    source_id: source.source_id,
                    import_stubs: &preprocessed.import_stubs,
                    edition: source.edition.clone(),
                },
                &self.provider,
            )
        })
        .map_err(|source| FrontendError::LexicalEnvironment { source })?;

        let parser_input_policy = ParserInputs::from_active_environment(
            source.edition.clone(),
            &lexical_environment.environment,
        );
        let parser_lexing_plan = parser_input_policy
            .string_required_positions
            .parser_lexing_plan(preprocessed.lexical_text.as_str());
        let tokens = measure_phase(&mut observer, "tokenize", || {
            tokenize(
                TokenizeRequest::with_plan(
                    &preprocessed,
                    &lexical_environment.environment,
                    parser_lexing_plan,
                )
                .with_current_module(ModuleId::new(source.module_path.as_str())),
                &bridge,
            )
        })
        .map_err(|source| FrontendError::SpanBridge { source })?;
        let token_cache_key = TokenStreamCacheKey::new(
            &preprocessed,
            lexical_environment.fingerprint,
            tokens.parser_context,
            ParserLexingPlanCacheKey::from_plan(&tokens.parser_lexing_plan),
        );
        let token_stream_hash = token_cache_key.stable_hash();
        let parser_inputs = ParserInputs::try_from_active_environment_and_local_declarations(
            source.edition.clone(),
            &lexical_environment.environment,
            tokens.local_declarations(),
            |position| lexical_activation_source_offset(source.source_id, &bridge, position),
        )
        .map_err(|source| FrontendError::SpanBridge { source })?;
        let parser_cache_key_version = self.parser.cache_key_version();
        let parser_inputs_for_cache = parser_inputs.clone();
        let parser_output = measure_phase(&mut observer, "parse", || {
            self.parser.parse(ParseRequest::new(&tokens, parser_inputs))
        });
        let ast_cache_key = parser_output.ast.as_ref().map(|_| {
            SurfaceAstCacheKey::new(
                token_stream_hash,
                parser_cache_key_version,
                &parser_inputs_for_cache,
            )
        });

        let diagnostics = merge_phase_diagnostics(
            &preprocessed.diagnostics,
            &lexical_environment.diagnostics,
            &tokens.diagnostics,
            parser_output.diagnostics,
        );
        let cache_keys = FrontendCacheKeys {
            source: SourceUnitCacheKey::from_source(&source),
            preprocessed: PreprocessedSourceCacheKey::from_source(&source),
            active_lexical_environment: ActiveLexicalEnvironmentCacheKey::new(
                lexical_environment.fingerprint,
            ),
            tokens: token_cache_key,
            ast: ast_cache_key,
        };

        Ok(FrontendOutput {
            source,
            preprocessed,
            tokens,
            ast: parser_output.ast,
            diagnostics,
            cache_keys,
        })
    }
}

fn measure_phase<T>(
    observer: &mut Option<&mut dyn FnMut(&'static str, Duration)>,
    phase: &'static str,
    run: impl FnOnce() -> T,
) -> T {
    let Some(observer) = observer.as_deref_mut() else {
        return run();
    };
    let started = Instant::now();
    let output = run();
    observer(phase, started.elapsed());
    output
}

/// Immutable, portable evidence from one fresh real-parser invocation.
/// Text ranges and comments use loaded-source bytes; map segments name their frames.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentMetadata {
    output_fingerprint: Option<mizar_session::Hash>,
    package_id: mizar_session::PackageId,
    module_path: mizar_session::ModulePath,
    normalized_path: NormalizedPath,
    edition: mizar_session::Edition,
    origin: mizar_session::SourceOrigin,
    source_hash: mizar_session::Hash,
    original_text: Arc<str>,
    loaded_text: Arc<str>,
    lexical_text: Arc<str>,
    loading_segments: Vec<mizar_session::LoadingMapSegment>,
    preprocess_map: mizar_lexer::SourcePreprocessMap,
    comments: Vec<mizar_lexer::CommentTrivia>,
    whitespace: Vec<mizar_session::TextRange>,
    boundaries: Vec<CommentBoundary>,
}

impl CommentMetadata {
    /// Checks the complete portable payload against this invocation's private evidence.
    /// Unsupported canonical representations cannot establish a binding.
    pub fn matches_output(&self, output: &FrontendOutput<mizar_syntax::SurfaceAst>) -> bool {
        self.output_fingerprint.is_some_and(|expected| {
            output.comment_metadata_fingerprint(&self.original_text) == Some(expected)
        })
    }

    /// Returns the captured package id.
    pub fn package_id(&self) -> &mizar_session::PackageId {
        &self.package_id
    }
    /// Returns the captured module path.
    pub fn module_path(&self) -> &mizar_session::ModulePath {
        &self.module_path
    }
    /// Returns the captured normalized path.
    pub fn normalized_path(&self) -> &NormalizedPath {
        &self.normalized_path
    }
    /// Returns the captured edition.
    pub fn edition(&self) -> &mizar_session::Edition {
        &self.edition
    }
    /// Returns the captured origin.
    pub fn origin(&self) -> &mizar_session::SourceOrigin {
        &self.origin
    }
    /// Returns the captured source hash.
    pub fn source_hash(&self) -> &mizar_session::Hash {
        &self.source_hash
    }
    /// Returns the captured original text.
    pub fn original_text(&self) -> &str {
        &self.original_text
    }
    /// Returns the captured loaded text.
    pub fn loaded_text(&self) -> &str {
        &self.loaded_text
    }
    /// Returns the captured lexical text.
    pub fn lexical_text(&self) -> &str {
        &self.lexical_text
    }
    /// Returns the captured loading segments.
    pub fn loading_segments(&self) -> &[mizar_session::LoadingMapSegment] {
        &self.loading_segments
    }
    /// Returns the captured preprocess map.
    pub fn preprocess_map(&self) -> &mizar_lexer::SourcePreprocessMap {
        &self.preprocess_map
    }
    /// Returns the captured comments.
    pub fn comments(&self) -> &[mizar_lexer::CommentTrivia] {
        &self.comments
    }
    /// Returns the captured whitespace.
    pub fn whitespace(&self) -> &[mizar_session::TextRange] {
        &self.whitespace
    }
    /// Returns the captured boundaries.
    pub fn boundaries(&self) -> &[CommentBoundary] {
        &self.boundaries
    }
}

/// A syntactic landmark, without an AST handle or a verified attachment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentBoundary {
    kind: mizar_syntax::SyntaxKind,
    range: mizar_session::TextRange,
    parent: Option<usize>,
    recovered: bool,
}

impl CommentBoundary {
    /// Returns the actual syntax kind.
    pub fn kind(&self) -> mizar_syntax::SyntaxKind {
        self.kind
    }
    /// Returns the loaded-source byte range.
    pub fn range(&self) -> mizar_session::TextRange {
        self.range
    }
    /// Returns the nearest enclosing landmark's index in the metadata boundary slice.
    pub fn parent(&self) -> Option<usize> {
        self.parent
    }
    /// Returns the parser's recovery flag.
    pub fn recovered(&self) -> bool {
        self.recovered
    }
}

impl<L: SourceUnitLoader, P: LexicalSummaryProvider>
    Frontend<L, P, crate::parsing::MizarParserSeam>
{
    /// Runs the real parser and optionally retains complete portable source evidence.
    /// Invalid captured metadata is refused without changing ordinary pipeline behavior.
    pub fn run_loaded_with_comment_metadata(
        &self,
        source: SourceUnit,
        captured_text: &str,
    ) -> Result<
        (
            FrontendOutput<mizar_syntax::SurfaceAst>,
            Option<CommentMetadata>,
        ),
        FrontendError,
    > {
        let output = self.run_loaded(source)?;
        let metadata = (|| {
            use mizar_session::{LoadingMapSegment, LoadingOrigin, SourceOrigin, TextRange};
            let source = &output.source;
            let (loaded, loading_segments) = mizar_session::normalize_source_text(captured_text);
            if loaded != source.source_text.as_ref()
                || loading_segments.as_ref() != source.loading_map.as_ref().map(|map| &map.segments)
            {
                return None;
            }
            let original_text: Arc<str> = Arc::from(captured_text);
            match &source.origin {
                SourceOrigin::Disk => {
                    source.canonical_disk_bytes()?;
                }
                SourceOrigin::OpenBuffer { version } => {
                    let uri = match source.loading_map.as_ref().map(|map| &map.origin) {
                        Some(LoadingOrigin::OpenBufferText { uri, .. }) => uri.clone(),
                        None => String::new(),
                        _ => return None,
                    };
                    let input = SourceInput {
                        package_id: source.package_id.clone(),
                        module_path: source.module_path.clone(),
                        normalized_path: source.normalized_path.clone(),
                        edition: source.edition.clone(),
                        origin: SourceOriginInput::OpenBuffer {
                            uri,
                            expected_version: *version,
                            actual_version: *version,
                            text: original_text.clone(),
                        },
                    };
                    source.canonical_open_buffer_bytes(&input)?;
                }
                _ => return None,
            };
            let preprocessed = mizar_lexer::preprocess_source_for_lexing(&loaded);
            if preprocessed.lexical_text != output.preprocessed.lexical_text.as_str()
                || preprocessed.preprocess_map != output.preprocessed.source_map.preprocess_map
            {
                return None;
            }
            let mut occupied = Vec::new();
            let mut previous_end = 0;
            for comment in &preprocessed.comments {
                if comment.span.start < previous_end
                    || loaded.get(comment.span.start..comment.span.end)
                        != Some(comment.lexeme.as_str())
                {
                    return None;
                }
                occupied.push((comment.span.start, comment.span.end));
                previous_end = comment.span.end;
            }
            for token in &output.tokens.tokens {
                if token.span.source_id != source.source_id
                    || loaded.get(token.span.start..token.span.end).is_none()
                {
                    return None;
                }
                occupied.push((token.span.start, token.span.end));
            }
            occupied.sort_unstable();
            let mut whitespace = Vec::new();
            let mut cursor = 0;
            for (start, end) in occupied
                .into_iter()
                .chain(std::iter::once((loaded.len(), loaded.len())))
            {
                let mut run = None;
                for (offset, ch) in loaded.get(cursor..start.max(cursor))?.char_indices() {
                    let offset = cursor + offset;
                    if ch.is_whitespace() {
                        run.get_or_insert(offset);
                    } else if let Some(start) = run.take() {
                        whitespace.push(TextRange { start, end: offset });
                    }
                }
                if let Some(run_start) = run {
                    whitespace.push(TextRange {
                        start: run_start,
                        end: start.max(cursor),
                    });
                }
                cursor = cursor.max(end);
            }
            let ast = output.ast.as_ref()?;
            use mizar_syntax::SyntaxKind;
            if ast.source_id != source.source_id {
                return None;
            }
            let mut boundaries = Vec::new();
            let mut seen = vec![false; ast.nodes().len()];
            let mut pending = vec![(ast.root()?, None, None, SyntaxKind::Root)];
            while let Some((id, parent, containing, parent_kind)) = pending.pop() {
                let node = ast.node(id)?;
                // The AST shares token leaves between its flat token list and structural tree.
                if (*seen.get(id.index())?
                    && !matches!(node.kind, mizar_syntax::SurfaceNodeKind::Token(_)))
                    || node.range.source_id != source.source_id
                    || source
                        .source_text
                        .get(node.range.start..node.range.end)
                        .is_none()
                    || containing.is_some_and(|range: mizar_session::TextRange| {
                        range.start > node.range.start || range.end < node.range.end
                    })
                {
                    return None;
                }
                seen[id.index()] = true;
                let range = mizar_session::TextRange {
                    start: node.range.start,
                    end: node.range.end,
                };
                let kind = node.kind.syntax_kind();
                let landmark = !matches!(node.kind, mizar_syntax::SurfaceNodeKind::Token(_))
                    && (matches!(
                        parent_kind,
                        SyntaxKind::ItemList
                            | SyntaxKind::DefinitionBlockItem
                            | SyntaxKind::RegistrationBlockItem
                    ) || matches!(
                        kind,
                        SyntaxKind::VisibleItem
                            | SyntaxKind::ExportItem
                            | SyntaxKind::VisibilityMarker
                            | SyntaxKind::TheoremItem
                            | SyntaxKind::LemmaItem
                            | SyntaxKind::DefinitionBlockItem
                            | SyntaxKind::RegistrationBlockItem
                            | SyntaxKind::AttributeDefinition
                            | SyntaxKind::PredicateDefinition
                            | SyntaxKind::FunctorDefinition
                            | SyntaxKind::ModeDefinition
                            | SyntaxKind::StructureDefinition
                            | SyntaxKind::AttributeRedefinition
                            | SyntaxKind::PredicateRedefinition
                            | SyntaxKind::FunctorRedefinition
                            | SyntaxKind::InheritanceDefinition
                            | SyntaxKind::FieldRedefinition
                            | SyntaxKind::PropertyRedefinition
                            | SyntaxKind::NotationAlias
                            | SyntaxKind::ExistentialRegistration
                            | SyntaxKind::ConditionalRegistration
                            | SyntaxKind::FunctorialRegistration
                            | SyntaxKind::ReductionRegistration
                            | SyntaxKind::AlgorithmDefinition
                            | SyntaxKind::Annotation
                            | SyntaxKind::LibraryAnnotation
                            | SyntaxKind::StandaloneDiagnosticAnnotation
                            | SyntaxKind::AnnotatedStatement
                            | SyntaxKind::AnnotatedAlgorithmStatement
                            | SyntaxKind::AnnotatedDefinitionContent
                            | SyntaxKind::AnnotatedRegistrationContent
                    ));
                let nearest = if landmark {
                    let index = boundaries.len();
                    boundaries.push(CommentBoundary {
                        kind,
                        range,
                        parent,
                        recovered: node.recovered,
                    });
                    Some(index)
                } else {
                    parent
                };
                for &child in node.children.iter().rev() {
                    pending.push((child, nearest, Some(range), kind));
                }
            }
            let mut order: Vec<_> = (0..boundaries.len()).collect();
            order.sort_by_key(|&index| {
                (
                    boundaries[index].range.start,
                    std::cmp::Reverse(boundaries[index].range.end),
                )
            });
            let mut positions = vec![0; boundaries.len()];
            for (position, &index) in order.iter().enumerate() {
                positions[index] = position;
            }
            let boundaries = order
                .into_iter()
                .map(|index| {
                    let mut boundary = boundaries[index].clone();
                    boundary.parent = boundary.parent.map(|index| positions[index]);
                    boundary
                })
                .collect();
            Some(CommentMetadata {
                output_fingerprint: output.comment_metadata_fingerprint(&original_text),
                package_id: source.package_id.clone(),
                module_path: source.module_path.clone(),
                normalized_path: source.normalized_path.clone(),
                edition: source.edition.clone(),
                origin: source.origin.clone(),
                source_hash: source.source_hash,
                original_text,
                loaded_text: source.source_text.clone(),
                lexical_text: output.preprocessed.lexical_text.text.clone(),
                loading_segments: loading_segments.unwrap_or_else(|| {
                    vec![LoadingMapSegment::Original {
                        loaded: TextRange {
                            start: 0,
                            end: loaded.len(),
                        },
                        original: TextRange {
                            start: 0,
                            end: captured_text.len(),
                        },
                    }]
                }),
                preprocess_map: preprocessed.preprocess_map,
                comments: preprocessed.comments,
                whitespace,
                boundaries,
            })
        })();
        Ok((output, metadata))
    }
}

/// Recoverable frontend diagnostic with source or load-location context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrontendDiagnostic {
    /// Stable diagnostic code.
    pub code: DiagnosticCode,
    /// Human-readable diagnostic message.
    pub message: Arc<str>,
    /// Diagnostic class used for deterministic merge ordering.
    pub class: DiagnosticClass,
    /// Primary diagnostic location.
    pub location: DiagnosticLocation,
    /// Secondary source anchors for related context.
    pub secondary: Vec<SourceAnchor>,
    /// Optional recovery note from lower phases.
    pub recovery_note: Option<String>,
    /// Parser-authenticated empty export terminator insertion in loaded coordinates.
    pub export_semicolon_insertion: Option<SourceRange>,
}

/// Location for a frontend diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiagnosticLocation {
    /// Diagnostic points at a source range.
    SourceRange(SourceRange),
    /// Diagnostic points at source-loading metadata.
    SourceLoad(SourceLoadLocation),
}

/// Source-loading location used when no loaded source range exists.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourceLoadLocation {
    /// Filesystem path location.
    Path {
        /// Filesystem path.
        path: PathBuf,
    },
    /// Normalized source path location.
    NormalizedPath {
        /// Normalized source path.
        path: NormalizedPath,
    },
    /// Open-buffer document URI location.
    OpenBuffer {
        /// Open-buffer document URI.
        uri: DocumentUri,
    },
    /// Generated source location with an optional anchor.
    Generated {
        /// Optional generated-source anchor.
        anchor: Option<SourceAnchor>,
    },
    /// No stable load location is available.
    Unknown,
}

/// Stable frontend diagnostic code.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DiagnosticCode {
    /// Source-loading diagnostic.
    SourceLoad,
    /// Preprocessing diagnostic.
    Preprocess(PreprocessDiagnosticKind),
    /// Lexical-environment diagnostic.
    LexicalEnvironment(LexicalEnvironmentDiagnosticCode),
    /// Lexing diagnostic.
    Lexing(LexingDiagnosticKind),
    /// Parser syntax diagnostic code.
    Syntax(Arc<str>),
}

/// Frontend diagnostic class used for grouping and ordering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DiagnosticClass {
    /// Source-loading failure.
    SourceLoad,
    /// Lexical source precondition issue.
    LexicalPrecondition,
    /// Comment structure issue.
    CommentStructure,
    /// Import pre-scan issue.
    ImportPrescan,
    /// Lexical-environment issue.
    LexicalEnvironment,
    /// Scope skeleton issue.
    ScopeSkeleton,
    /// Tokenization issue.
    Tokenization,
    /// Parser syntax issue.
    Syntax,
    /// Annotation syntax issue.
    AnnotationSyntax,
}

/// Unrecoverable frontend pipeline error.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum FrontendError {
    /// Source loading failed before a source unit was available.
    SourceLoad {
        /// Underlying source loading error.
        source: Box<SourceLoadError>,
        /// Diagnostic describing the source loading failure.
        diagnostic: Box<FrontendDiagnostic>,
    },
    /// Span conversion or source-map registration failed.
    SpanBridge {
        /// Underlying span bridge error.
        source: SpanBridgeError,
    },
    /// Active lexical-environment construction failed unrecoverably.
    LexicalEnvironment {
        /// Underlying lexical-environment error.
        source: FrontendLexicalEnvironmentError,
    },
}

/// Converts parser diagnostics into merged frontend diagnostics.
pub trait FrontendParserDiagnostic {
    /// Converts one parser diagnostic, or drops it when the seam has no diagnostics.
    fn into_frontend_diagnostic(self) -> Option<FrontendDiagnostic>;
}

impl FrontendParserDiagnostic for () {
    fn into_frontend_diagnostic(self) -> Option<FrontendDiagnostic> {
        None
    }
}

impl FrontendParserDiagnostic for mizar_syntax::SyntaxDiagnostic {
    fn into_frontend_diagnostic(self) -> Option<FrontendDiagnostic> {
        Some(FrontendDiagnostic {
            code: DiagnosticCode::Syntax(syntax_code_key(&self.code)),
            message: self.message,
            class: DiagnosticClass::Syntax,
            location: DiagnosticLocation::SourceRange(self.primary),
            secondary: self.secondary,
            recovery_note: self.recovery_note.map(|note| note.to_string()),
            export_semicolon_insertion: self.export_semicolon_insertion,
        })
    }
}

impl fmt::Display for FrontendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SourceLoad { source, .. } => {
                write!(f, "frontend source load failed: {source}")
            }
            Self::SpanBridge { source } => {
                write!(f, "frontend span bridge failed: {source}")
            }
            Self::LexicalEnvironment { source } => {
                write!(f, "frontend lexical environment failed: {source}")
            }
        }
    }
}

impl Error for FrontendError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::SourceLoad { source, .. } => Some(source),
            Self::SpanBridge { source } => Some(source),
            Self::LexicalEnvironment { source } => Some(source),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CollectedDiagnostic {
    diagnostic: FrontendDiagnostic,
    emission_ordinal: usize,
}

fn lexical_activation_source_offset(
    source_id: SourceId,
    bridge: &SpanBridge,
    position: usize,
) -> Result<usize, SpanBridgeError> {
    if position == 0 {
        return Ok(0);
    }
    bridge
        .lexical_span(
            source_id,
            LexerByteSpan {
                start: position,
                end: position,
            },
        )
        .map(|mapped| mapped.primary.start)
}

fn merge_phase_diagnostics<D>(
    preprocess: &[PreprocessDiagnostic],
    lexical_environment: &[LexicalEnvironmentDiagnostic],
    lexing: &[LexingDiagnostic],
    syntax: Vec<D>,
) -> Vec<FrontendDiagnostic>
where
    D: FrontendParserDiagnostic,
{
    let mut diagnostics = Vec::new();
    diagnostics.extend(
        preprocess
            .iter()
            .enumerate()
            .map(|(emission_ordinal, diagnostic)| CollectedDiagnostic {
                diagnostic: frontend_preprocess_diagnostic(diagnostic),
                emission_ordinal,
            }),
    );
    diagnostics.extend(lexical_environment.iter().enumerate().map(
        |(emission_ordinal, diagnostic)| CollectedDiagnostic {
            diagnostic: frontend_lexical_environment_diagnostic(diagnostic),
            emission_ordinal,
        },
    ));
    diagnostics.extend(
        lexing
            .iter()
            .enumerate()
            .map(|(emission_ordinal, diagnostic)| CollectedDiagnostic {
                diagnostic: frontend_lexing_diagnostic(diagnostic),
                emission_ordinal,
            }),
    );
    diagnostics.extend(syntax.into_iter().enumerate().filter_map(
        |(emission_ordinal, diagnostic)| {
            diagnostic
                .into_frontend_diagnostic()
                .map(|diagnostic| CollectedDiagnostic {
                    diagnostic,
                    emission_ordinal,
                })
        },
    ));

    sort_collected_diagnostics(diagnostics)
}

fn sort_collected_diagnostics(
    mut diagnostics: Vec<CollectedDiagnostic>,
) -> Vec<FrontendDiagnostic> {
    diagnostics.sort_by(compare_collected_diagnostics);
    diagnostics
        .into_iter()
        .map(|diagnostic| diagnostic.diagnostic)
        .collect()
}

fn compare_collected_diagnostics(
    left: &CollectedDiagnostic,
    right: &CollectedDiagnostic,
) -> Ordering {
    class_rank(left.diagnostic.class)
        .cmp(&class_rank(right.diagnostic.class))
        .then_with(|| {
            location_primary_key(&left.diagnostic.location)
                .cmp(&location_primary_key(&right.diagnostic.location))
        })
        .then_with(|| {
            diagnostic_code_key(&left.diagnostic.code)
                .cmp(&diagnostic_code_key(&right.diagnostic.code))
        })
        .then_with(|| {
            left.diagnostic
                .message
                .as_ref()
                .cmp(right.diagnostic.message.as_ref())
        })
        .then_with(|| {
            secondary_key(&left.diagnostic.secondary)
                .cmp(&secondary_key(&right.diagnostic.secondary))
        })
        .then_with(|| {
            left.diagnostic
                .recovery_note
                .cmp(&right.diagnostic.recovery_note)
        })
        .then_with(|| left.emission_ordinal.cmp(&right.emission_ordinal))
}

fn frontend_preprocess_diagnostic(diagnostic: &PreprocessDiagnostic) -> FrontendDiagnostic {
    FrontendDiagnostic {
        code: DiagnosticCode::Preprocess(diagnostic.kind),
        message: diagnostic.message.clone(),
        class: preprocess_class(diagnostic.kind),
        location: DiagnosticLocation::SourceRange(diagnostic.primary),
        secondary: diagnostic.secondary.clone(),
        recovery_note: None,
        export_semicolon_insertion: None,
    }
}

fn preprocess_class(kind: PreprocessDiagnosticKind) -> DiagnosticClass {
    match kind {
        PreprocessDiagnosticKind::SourcePrecondition(code) => match code {
            crate::preprocess::SourcePreprocessDiagnosticCode::UnterminatedMultiLineComment => {
                DiagnosticClass::CommentStructure
            }
            _ => DiagnosticClass::LexicalPrecondition,
        },
        PreprocessDiagnosticKind::ImportPrescan(_) | PreprocessDiagnosticKind::RawImportScan => {
            DiagnosticClass::ImportPrescan
        }
    }
}

fn frontend_lexical_environment_diagnostic(
    diagnostic: &LexicalEnvironmentDiagnostic,
) -> FrontendDiagnostic {
    FrontendDiagnostic {
        code: DiagnosticCode::LexicalEnvironment(diagnostic.code),
        message: diagnostic.message.clone(),
        class: DiagnosticClass::LexicalEnvironment,
        location: DiagnosticLocation::SourceRange(diagnostic.primary),
        secondary: diagnostic.secondary.clone(),
        recovery_note: None,
        export_semicolon_insertion: None,
    }
}

fn frontend_lexing_diagnostic(diagnostic: &LexingDiagnostic) -> FrontendDiagnostic {
    FrontendDiagnostic {
        code: DiagnosticCode::Lexing(diagnostic.kind),
        message: diagnostic.message.clone(),
        class: lexing_class(diagnostic.kind),
        location: DiagnosticLocation::SourceRange(diagnostic.primary),
        secondary: diagnostic.secondary.clone(),
        recovery_note: lexing_recovery_note(&diagnostic.payload),
        export_semicolon_insertion: None,
    }
}

fn lexing_class(kind: LexingDiagnosticKind) -> DiagnosticClass {
    match kind {
        LexingDiagnosticKind::RawScan | LexingDiagnosticKind::Lexer(_) => {
            DiagnosticClass::Tokenization
        }
        LexingDiagnosticKind::ScopeSkeleton(_) => DiagnosticClass::ScopeSkeleton,
    }
}

fn lexing_recovery_note(payload: &LexingDiagnosticPayload) -> Option<String> {
    match payload {
        LexingDiagnosticPayload::NoValidTokenCandidate { recovery, .. }
        | LexingDiagnosticPayload::ParserContextRejectedCandidate { recovery, .. }
        | LexingDiagnosticPayload::MalformedStringLiteral { recovery, .. }
        | LexingDiagnosticPayload::UnsupportedRawToken { recovery, .. } => {
            Some(lex_recovery_note(*recovery).to_owned())
        }
        LexingDiagnosticPayload::None | LexingDiagnosticPayload::UnsupportedLexerPayload => None,
    }
}

fn lex_recovery_note(recovery: LexRecoveryHint) -> &'static str {
    match recovery {
        LexRecoveryHint::EmitErrorRecoveryToken => "emitted an error-recovery token",
        _ => "applied lexer recovery",
    }
}

fn source_load_diagnostic(input: &SourceInput, source: &SourceLoadError) -> FrontendDiagnostic {
    FrontendDiagnostic {
        code: DiagnosticCode::SourceLoad,
        message: Arc::<str>::from(source.to_string()),
        class: DiagnosticClass::SourceLoad,
        location: DiagnosticLocation::SourceLoad(source_load_location(input)),
        secondary: Vec::new(),
        recovery_note: None,
        export_semicolon_insertion: None,
    }
}

fn source_load_location(input: &SourceInput) -> SourceLoadLocation {
    match &input.origin {
        SourceOriginInput::Disk { path } => SourceLoadLocation::Path { path: path.clone() },
        SourceOriginInput::OpenBuffer { uri, .. } => {
            SourceLoadLocation::OpenBuffer { uri: uri.clone() }
        }
        SourceOriginInput::Generated { anchor, .. } => SourceLoadLocation::Generated {
            anchor: anchor.clone(),
        },
        _ => SourceLoadLocation::NormalizedPath {
            path: input.normalized_path.clone(),
        },
    }
}

fn class_rank(class: DiagnosticClass) -> u8 {
    match class {
        DiagnosticClass::SourceLoad => 0,
        DiagnosticClass::LexicalPrecondition => 1,
        DiagnosticClass::CommentStructure => 2,
        DiagnosticClass::ImportPrescan => 3,
        DiagnosticClass::LexicalEnvironment => 4,
        DiagnosticClass::ScopeSkeleton => 5,
        DiagnosticClass::Tokenization => 6,
        DiagnosticClass::Syntax | DiagnosticClass::AnnotationSyntax => 7,
    }
}

fn location_primary_key(location: &DiagnosticLocation) -> String {
    match location {
        DiagnosticLocation::SourceRange(range) => {
            format!(
                "{:?}:{:020}:{:020}",
                range.source_id, range.start, range.end
            )
        }
        DiagnosticLocation::SourceLoad(location) => source_load_location_key(location),
    }
}

fn source_load_location_key(location: &SourceLoadLocation) -> String {
    match location {
        SourceLoadLocation::Path { path } => format!("path:{}", path.display()),
        SourceLoadLocation::NormalizedPath { path } => {
            format!("normalized:{}", path.as_str())
        }
        SourceLoadLocation::OpenBuffer { uri } => format!("open-buffer:{uri}"),
        SourceLoadLocation::Generated { anchor } => {
            format!(
                "generated:{}",
                anchor.as_ref().map(source_anchor_key).unwrap_or_default()
            )
        }
        SourceLoadLocation::Unknown => "unknown".to_owned(),
    }
}

fn diagnostic_code_key(code: &DiagnosticCode) -> String {
    match code {
        DiagnosticCode::SourceLoad => "source_load".to_owned(),
        DiagnosticCode::Preprocess(kind) => format!("preprocess:{kind:?}"),
        DiagnosticCode::LexicalEnvironment(code) => {
            format!("lexical_environment:{code:?}")
        }
        DiagnosticCode::Lexing(kind) => format!("lexing:{kind:?}"),
        DiagnosticCode::Syntax(code) => format!("syntax:{code}"),
    }
}

fn secondary_key(secondary: &[SourceAnchor]) -> Vec<String> {
    secondary.iter().map(source_anchor_key).collect()
}

fn source_anchor_key(anchor: &SourceAnchor) -> String {
    match anchor {
        SourceAnchor::Range(range) => {
            format!(
                "range:{:?}:{:020}:{:020}",
                range.source_id, range.start, range.end
            )
        }
        SourceAnchor::Point { source_id, offset } => {
            format!("point:{source_id:?}:{offset:020}")
        }
        SourceAnchor::Generated(origin) => format!("generated:{origin:?}"),
        _ => format!("unknown:{anchor:?}"),
    }
}

fn syntax_code_key(code: &mizar_syntax::SyntaxDiagnosticCode) -> Arc<str> {
    Arc::<str>::from(match code {
        mizar_syntax::SyntaxDiagnosticCode::UnexpectedErrorToken => "unexpected_error_token",
        mizar_syntax::SyntaxDiagnosticCode::DanglingOperator => "dangling_operator",
        mizar_syntax::SyntaxDiagnosticCode::NonAssociativeOperatorChain => {
            "non_associative_operator_chain"
        }
        mizar_syntax::SyntaxDiagnosticCode::MissingEnd => "missing_end",
        mizar_syntax::SyntaxDiagnosticCode::MissingSemicolon => "missing_semicolon",
        mizar_syntax::SyntaxDiagnosticCode::MissingStringLiteral => "missing_string_literal",
        mizar_syntax::SyntaxDiagnosticCode::MalformedImport => "malformed_import",
        mizar_syntax::SyntaxDiagnosticCode::MalformedExport => "malformed_export",
        mizar_syntax::SyntaxDiagnosticCode::MalformedVisibility => "malformed_visibility",
        mizar_syntax::SyntaxDiagnosticCode::MalformedTypeExpression => "malformed_type_expression",
        mizar_syntax::SyntaxDiagnosticCode::MalformedTermExpression => "malformed_term_expression",
        mizar_syntax::SyntaxDiagnosticCode::MalformedFormulaExpression => {
            "malformed_formula_expression"
        }
        mizar_syntax::SyntaxDiagnosticCode::MalformedJustification => "malformed_justification",
        mizar_syntax::SyntaxDiagnosticCode::MalformedAnnotation => "malformed_annotation",
        mizar_syntax::SyntaxDiagnosticCode::UnexpectedTopLevelToken => "unexpected_top_level_token",
        mizar_syntax::SyntaxDiagnosticCode::UnrecoverableInput => "unrecoverable_input",
        _ => "syntax_diagnostic",
    })
}

#[cfg(test)]
mod tests {
    use super::{
        CollectedDiagnostic, DiagnosticClass, DiagnosticCode, DiagnosticLocation, Frontend,
        FrontendDiagnostic, FrontendError, SourceLoadLocation, compare_collected_diagnostics,
        sort_collected_diagnostics,
    };
    use crate::cache_key::parser_inputs_hash;
    use crate::lexical_env::{
        LexicalEnvironmentDiagnostic, LexicalEnvironmentDiagnosticCode, LexicalEnvironmentRequest,
        LexicalSummaryProvider, ResolvedImports,
    };
    use crate::lexing::{
        LexDiagnosticCode, LexingDiagnostic, LexingDiagnosticKind, LexingDiagnosticPayload,
        ParserLexMode, TokenKind,
    };
    use crate::parsing::{
        MIZAR_PARSER_CACHE_KEY_VERSION, MizarParserSeam, OperatorAssociativity, OperatorFixity,
        ParseOutput, ParseRequest, ParserInputs, ParserSeam, StubParserSeam,
    };
    use crate::source::{FrontendSourceLoader, SourceUnit, SourceUnitLoader, SourceUnitRequest};
    use crate::span_bridge::SpanBridgeError;
    use mizar_session::{
        BuildSnapshotId, DiskSourceLoader, Edition, GeneratedSourceKind,
        InMemorySessionIdAllocator, LineMap, ModulePath, PackageId, SessionIdAllocator,
        SourceAnchor, SourceId, SourceInput, SourceLoadError, SourceMapError, SourceOrigin,
        SourceOriginInput, SourceRange, hash_text, normalize_path,
    };
    use mizar_syntax::{SurfaceNodeKind, SyntaxDiagnostic, SyntaxDiagnosticCode};
    use std::fs;
    use std::io;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    static NEXT_FIXTURE_ID: AtomicUsize = AtomicUsize::new(0);

    use super::FrontendOutput;
    use crate::preprocess::PreprocessDiagnosticKind;
    use mizar_session::{GeneratedSpanAnchor, GeneratedSpanOrigin};
    const A23_PREFIX: &[u8] = b"mizar-frontend-output-disk-v1";

    #[test]
    fn malformed_export_tail_keeps_the_next_reserve_and_its_semicolon() {
        let fixture = PackageFixture::new();
        let text = "export Aspen 87\nreserve fern for set;";
        fixture.write("src/fern.miz", text);
        let output = frontend_for_fixture(&fixture, MizarParserSeam)
            .run(
                fixture.request("src/fern.miz"),
                &InMemorySessionIdAllocator::new(),
            )
            .unwrap();
        let ast = output.ast.as_ref().unwrap();
        assert_eq!(ast.source_id, output.source.source_id);
        let span = |start, end| SourceRange {
            source_id: output.source.source_id,
            start,
            end,
        };
        assert_eq!(output.diagnostics.len(), 2, "{:?}", output.diagnostics);
        for (diagnostic, (code, location)) in output.diagnostics.iter().zip([
            ("malformed_export", span(13, 15)),
            ("missing_semicolon", span(16, 23)),
        ]) {
            assert_eq!(diagnostic.code, DiagnosticCode::Syntax(code.into()));
            assert_eq!(
                diagnostic.location,
                DiagnosticLocation::SourceRange(location)
            );
            assert_eq!(diagnostic.export_semicolon_insertion, None);
        }
        let items = ast
            .nodes()
            .iter()
            .find(|n| n.kind == SurfaceNodeKind::ItemList)
            .unwrap();
        assert_eq!(items.children.len(), 2);
        let export = ast.node(items.children[0]).unwrap();
        let reserve = ast.node(items.children[1]).unwrap();
        assert_eq!(export.kind, SurfaceNodeKind::ExportItem);
        assert_eq!(export.range, span(0, 15));
        assert_eq!(reserve.kind, SurfaceNodeKind::ReserveItem);
        assert_eq!(reserve.range, span(16, text.len()));
        let skipped = ast.trivia().skipped_token_ranges();
        assert_eq!(skipped.len(), 1);
        assert_eq!(skipped[0].range, span(13, 15));
        let keys = &output.cache_keys;
        assert_eq!(
            keys.tokens.version.as_ref(),
            "mizar-frontend/token-stream-cache-key/v11"
        );
        let key = keys.ast.as_ref().unwrap();
        assert_eq!(key.token_stream_hash, keys.tokens.stable_hash());
        assert_eq!(
            key.parser_version.version.as_ref(),
            "mizar-parser/surface-ast-v61"
        );
        let mut old = key.clone();
        old.parser_version.version = "mizar-parser/surface-ast-v59".into();
        assert_ne!(key.stable_hash(), old.stable_hash());
    }

    #[test]
    fn branch_import_rejects_alias_without_losing_the_next_declaration() {
        use mizar_syntax::SyntaxRecoveryKind::SkippedToken;

        let fixture = PackageFixture::new();
        let text = "import grove.{elm,oak} as Trees, pond.reed as Reed; export pond.reed;";
        fixture.write("src/grove.miz", text);
        let request = fixture.request("src/grove.miz");
        let output = frontend_for_fixture(&fixture, MizarParserSeam)
            .run(request.clone(), &InMemorySessionIdAllocator::new())
            .unwrap();
        let ast = output.ast.as_ref().unwrap();
        let range = |s: &str| {
            let start = text.find(s).unwrap();
            SourceRange {
                source_id: ast.source_id,
                start,
                end: start + s.len(),
            }
        };
        let syntax = output
            .diagnostics
            .iter()
            .filter(|d| matches!(d.code, DiagnosticCode::Syntax(_)))
            .collect::<Vec<_>>();
        assert_eq!(syntax.len(), 1, "{:?}", output.diagnostics);
        // The import prescan and empty summary provider run before parsing.
        assert!(matches!(
            output.diagnostics.as_slice(),
            [prescan, elm, oak, _]
                if prescan.class == DiagnosticClass::ImportPrescan
                    && elm.code == DiagnosticCode::LexicalEnvironment(LexicalEnvironmentDiagnosticCode::UnresolvedImport)
                    && oak.code == elm.code
        ));
        assert_eq!(
            syntax[0].code,
            DiagnosticCode::Syntax("malformed_import".into())
        );
        assert_eq!(
            syntax[0].location,
            DiagnosticLocation::SourceRange(range("as"))
        );
        let spans = |kind| {
            ast.nodes()
                .iter()
                .filter(|node| node.kind == kind)
                .map(|node| node.range)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            spans(SurfaceNodeKind::ErrorRecovery(SkippedToken)),
            [range("as Trees")]
        );
        let skipped = ast.trivia().skipped_token_ranges();
        assert_eq!(skipped.len(), 1);
        assert_eq!(skipped[0].range, range("as Trees"));
        assert_eq!(
            spans(SurfaceNodeKind::ModuleBranchImport),
            [range("grove.{elm,oak} as Trees")]
        );
        assert_eq!(
            spans(SurfaceNodeKind::ImportAliasDecl),
            [range("pond.reed as Reed")]
        );
        assert_eq!(
            spans(SurfaceNodeKind::ImportItem),
            [range(text.split_inclusive(';').next().unwrap())]
        );
        assert_eq!(
            spans(SurfaceNodeKind::ExportItem),
            [range("export pond.reed;")]
        );
        let keys = &output.cache_keys;
        let key = keys.ast.as_ref().unwrap();
        assert_eq!(
            keys.tokens.version.as_ref(),
            "mizar-frontend/token-stream-cache-key/v11"
        );
        assert_eq!(key.token_stream_hash, keys.tokens.stable_hash());
        assert_eq!(
            key.parser_version.version.as_ref(),
            "mizar-parser/surface-ast-v61"
        );
        for generation in 55..=58 {
            let mut previous = key.clone();
            previous.parser_version.version =
                format!("mizar-parser/surface-ast-v{generation}").into();
            assert_ne!(key.stable_hash(), previous.stable_hash());
        }
        let bytes = output.canonical_disk_bytes().unwrap();
        assert_eq!(
            FrontendOutput::from_canonical_disk_bytes(
                &bytes,
                output.source.source_id,
                &request.input
            ),
            Some(output)
        );
    }

    #[test]
    fn export_insertion_preserves_loaded_coordinates_without_extending_storage() {
        let fixture = PackageFixture::new();
        fixture.write(
            "src/sample.miz",
            "\u{feff}:: é\r\nexport Std, Other\r\ndefinition\r\nend;\r\n",
        );
        let output = frontend_for_fixture(&fixture, MizarParserSeam)
            .run(
                fixture.request("src/sample.miz"),
                &InMemorySessionIdAllocator::new(),
            )
            .unwrap();
        let diagnostic = output
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.export_semicolon_insertion.is_some())
            .unwrap();
        let insertion = diagnostic.export_semicolon_insertion.unwrap();
        assert_eq!(
            insertion.start,
            output.source.source_text.find("definition").unwrap()
        );
        assert_eq!(insertion.end, insertion.start);
        let DiagnosticLocation::SourceRange(primary) = diagnostic.location else {
            panic!("range");
        };
        assert_eq!(primary.start, insertion.start);
        assert!(primary.end > insertion.end);
        assert_eq!(insertion.source_id, output.source.source_id);
        assert!(output.canonical_disk_bytes().is_none());
    }

    #[test]
    fn current_storage_comparison_binds_actual_nested_frontend_source() {
        let fixture = PackageFixture::new();
        let frontend = frontend_for_fixture(&fixture, MizarParserSeam);
        let ids = InMemorySessionIdAllocator::new();
        fixture.write("src/current.miz", "\u{feff}definition\r\nend;\r\n");
        let request = fixture.request("src/current.miz");
        let old = frontend.run(request.clone(), &ids).unwrap();
        let bytes = old.canonical_disk_bytes().unwrap();
        fixture.write("src/current.miz", "definition\nend;\n");
        let current = frontend.run(request.clone(), &ids).unwrap();
        assert_eq!(old.source.source_hash, current.source.source_hash);
        assert_eq!(old.cache_keys, current.cache_keys);
        fs::remove_file(fixture.path("src/current.miz")).unwrap();
        let mut relocated = request.input.clone();
        relocated.origin = SourceOriginInput::Disk {
            path: PathBuf::from("relocated/current.miz"),
        };
        let restored = FrontendOutput::from_canonical_storage_bytes(
            &bytes,
            current.source.source_id,
            &relocated,
        )
        .unwrap();
        assert_eq!(restored.canonical_disk_bytes().unwrap(), bytes);
        assert!(
            restored
                .source
                .matches_canonical_storage(&old.source, &relocated)
        );
        assert!(
            !restored
                .source
                .matches_canonical_storage(&current.source, &request.input)
        );
        assert!(
            !current
                .source
                .matches_canonical_storage(&restored.source, &request.input)
        );
    }

    fn a23_fields(bytes: &[u8]) -> [Vec<u8>; 6] {
        let mut rest = bytes
            .strip_prefix(A23_PREFIX)
            .or_else(|| bytes.strip_prefix(b"mizar-frontend-output-open-buffer-v1"))
            .expect("aggregate prefix");
        let fields = std::array::from_fn(|_| {
            let length = u64::from_le_bytes(rest[..8].try_into().unwrap()) as usize;
            rest = &rest[8..];
            let (field, tail) = rest.split_at(length);
            rest = tail;
            field.to_vec()
        });
        assert!(rest.is_empty());
        fields
    }

    fn a23_join(fields: &[Vec<u8>; 6]) -> Vec<u8> {
        let mut bytes = A23_PREFIX.to_vec();
        for field in fields {
            bytes.extend_from_slice(&(field.len() as u64).to_le_bytes());
            bytes.extend_from_slice(field);
        }
        bytes
    }

    #[test]
    fn ac2_r2_public_key_bundle_distinguishes_missing_empty_unknown_generations() {
        let fixture = PackageFixture::new();
        let name = "src/bridge_keys.miz";
        fixture.write(
            name,
            "definition let a be set; algorithm bridge_keys(a) -> set do return a; end; end;",
        );
        let output = frontend_for_fixture(&fixture, MizarParserSeam)
            .run(fixture.request(name), &InMemorySessionIdAllocator::new())
            .unwrap();
        assert!(output.diagnostics.is_empty());
        let expected = output.cache_keys;
        let wire: serde_json::Value =
            serde_json::from_slice(&expected.canonical_bytes().unwrap()).unwrap();
        for (layer, field, label) in [(4, 0, "token"), (5, 2, "parser")] {
            for value in [None, Some(""), Some("ac2-bridge/unknown-generation")] {
                let mut candidate = wire.clone();
                if let Some(value) = value {
                    candidate[layer][field] = serde_json::json!(value);
                } else {
                    candidate[layer].as_array_mut().unwrap().remove(field);
                }
                let bytes = serde_json::to_vec(&candidate).unwrap();
                let decoded = crate::cache_key::FrontendCacheKeys::from_canonical_bytes(
                    &bytes,
                    &expected.source.normalized_path,
                );
                if value.is_none() {
                    assert!(
                        decoded.is_none(),
                        "missing {label} field must fail public decoding"
                    );
                } else {
                    let decoded = decoded.expect("opaque version strings are structurally valid");
                    assert_ne!(decoded, expected, "{label}: {value:?}");
                    assert_eq!(decoded.canonical_bytes().unwrap(), bytes);
                    assert_eq!(decoded.source, expected.source);
                    assert_eq!(
                        decoded.tokens.parser_lexing_plan,
                        expected.tokens.parser_lexing_plan
                    );
                }
                eprintln!(
                    "public key decode: {label} {value:?}; missing rejects, empty/unknown decode but differ from current expected bundle"
                );
            }
        }
    }

    #[test]
    fn membership_roles_follow_complete_predicate_patterns() {
        let fixture = PackageFixture::new();
        let name = "src/roles.miz";
        let frontend = frontend_for_fixture(&fixture, MizarParserSeam);
        for (declaration, formula, suffix) in [
            ("", "x in [a,b]", false),
            ("pred Mem: x in y means x = y;", "x in [a,b]", false),
            ("pred Mem: x in[t] y means x = y;", "x in[a,b]", true),
            ("pred Mem: x in[t] y means x = y;", "x in[t] y", true),
            ("pred Mem: x in[t] y means x = y;", "x in ([a,b])", false),
            ("pred Mem: x in[t] y means x = y;", "x core.in [a,b]", false),
            (
                "redefine pred Mem: x core.in y means x = y; coherence by Ref;",
                "x in y",
                false,
            ),
            (
                "synonym y contains x for x core.in y;",
                "y contains x in z",
                false,
            ),
            (
                "synonym y contains x for x core.in y;",
                "y contains [a,b]",
                false,
            ),
            (
                "synonym y contains x for x core.in y; synonym y encloses x for y contains x;",
                "y encloses [a,b]",
                false,
            ),
            (
                "synonym y contains[t] x for x in[t] y;",
                "y contains[a,b]",
                true,
            ),
            (
                "pred Mem: x in[t] y means x = y;",
                "x in [a,b].carrier",
                false,
            ),
            ("synonym x in[t] y for x related[t] y;", "x in[t] y", true),
        ] {
            let source =
                format!("definition let x, y be set; {declaration} end; theorem Use: {formula};");
            fixture.write(name, &source);
            let output = frontend
                .run(fixture.request(name), &InMemorySessionIdAllocator::new())
                .unwrap();
            assert!(
                output.diagnostics.is_empty(),
                "{source}: {:?}",
                output.diagnostics
            );
            let ast = output.ast.unwrap();
            assert_eq!(
                ast.nodes()
                    .iter()
                    .any(|node| matches!(node.kind, SurfaceNodeKind::TemplateArguments)),
                suffix,
                "{source}"
            );
        }
        for pattern in [
            "pred Bad: x ns.in y means x = y;",
            "synonym x ns.in y for x in y;",
            "func Bad: x in y -> set equals x;",
            "pred Bad: x = y means x = y;",
            "pred Bad: x <> y means x = y;",
        ] {
            fixture.write(
                name,
                &format!("definition let x, y be set; {pattern} end; theorem After: thesis;"),
            );
            let output = frontend
                .run(fixture.request(name), &InMemorySessionIdAllocator::new())
                .unwrap();
            assert!(!output.diagnostics.is_empty(), "{pattern}");
            assert!(
                output
                    .ast
                    .unwrap()
                    .nodes()
                    .iter()
                    .any(|node| matches!(node.kind, SurfaceNodeKind::TheoremItem)),
                "{pattern}"
            );
        }
    }

    #[test]
    fn predicate_chains_preserve_lexical_boundaries_and_replay_after_edits() {
        let fixture = PackageFixture::new();
        let name = "src/chains.miz";
        let frontend = frontend_for_fixture(&fixture, MizarParserSeam);
        let source = concat!(
            "::: relation\ndefinition let x, y be set;\n",
            "@latex(\"::= text =::\") pred Rel: x *:* y means x = y; end;\n",
            "theorem Pair: x *:*::= gap =:: y = z; :: tail",
        );
        let mut previous = None;
        for (text, valid) in [
            (source.to_owned(), true),
            (source.replace("= z;", "= ;"), false),
        ] {
            fixture.write(name, &text);
            let request = fixture.request(name);
            let run = || {
                frontend
                    .run(request.clone(), &InMemorySessionIdAllocator::new())
                    .unwrap()
            };
            let output = run();
            assert_eq!(
                output.diagnostics.is_empty(),
                valid,
                "{:?}",
                output.diagnostics
            );
            assert_eq!(output.preprocessed.comments.len(), 2);
            assert_eq!(output.preprocessed.doc_comments.len(), 1);
            let ast = output.ast.as_ref().unwrap();
            let segments = ast
                .nodes()
                .iter()
                .filter(|node| matches!(node.kind, SurfaceNodeKind::PredicateSegment))
                .map(|node| &text[node.range.start..node.range.end])
                .collect::<Vec<_>>();
            assert_eq!(
                segments,
                ["x *:*::= gap =:: y", if valid { "= z" } else { "=" }]
            );
            let key = output.cache_keys.ast.as_ref().unwrap();
            let mut old = key.clone();
            old.parser_version.version = Arc::from("mizar-parser/surface-ast-v33");
            assert_ne!(old.stable_hash(), key.stable_hash());
            let mut tokens = output.cache_keys.tokens.clone();
            tokens.version = Arc::from("mizar-frontend/token-stream-cache-key/v7");
            assert_ne!(tokens.stable_hash(), output.cache_keys.tokens.stable_hash());
            assert_ne!(previous.replace(key.stable_hash()), Some(key.stable_hash()));
            let bytes = output.canonical_disk_bytes().unwrap();
            let replay = FrontendOutput::from_canonical_disk_bytes(
                &bytes,
                output.source.source_id,
                &request.input,
            )
            .unwrap();
            assert_eq!(replay, run());
            let mut fields = a23_fields(&bytes);
            fields[3] = String::from_utf8(fields[3].clone())
                .unwrap()
                .replace("surface-ast/v2", "surface-ast/v1")
                .into_bytes();
            assert!(
                FrontendOutput::from_canonical_disk_bytes(
                    &a23_join(&fields),
                    output.source.source_id,
                    &request.input,
                )
                .is_none()
            );
        }
    }

    #[test]
    fn disk_output_round_trips_real_valid_recovered_and_absent_ast_without_files() {
        let fixture = PackageFixture::new();
        let frontend = frontend_for_fixture(&fixture, MizarParserSeam);
        let ids = InMemorySessionIdAllocator::new();
        for (name, text, ast_present, diagnostic_present) in [
            ("src/a23_valid.miz", "definition\nend;\n", true, false),
            (
                "src/a23_recovered.miz",
                full_merge_fixture_text(),
                true,
                true,
            ),
            ("src/a23_none.miz", "end", false, true),
        ] {
            fixture.write(name, text);
            let request = fixture.request(name);
            let output = frontend.run(request.clone(), &ids).unwrap();
            assert_eq!(output.ast.is_some(), ast_present, "{name}");
            assert_eq!(!output.diagnostics.is_empty(), diagnostic_present, "{name}");
            let bytes = output.canonical_disk_bytes().unwrap();
            let fields = a23_fields(&bytes);
            assert_eq!(fields[0], output.source.canonical_disk_bytes().unwrap());
            assert_eq!(fields[1], output.preprocessed.canonical_bytes().unwrap());
            assert_eq!(fields[2], output.tokens.canonical_bytes().unwrap());
            assert_eq!(
                fields[3],
                output
                    .ast
                    .as_ref()
                    .map(|ast| ast.canonical_bytes().unwrap())
                    .unwrap_or_default()
            );
            assert_eq!(fields[5], output.cache_keys.canonical_bytes().unwrap());
            assert_eq!(a23_join(&fields), bytes);
            assert_eq!(
                FrontendOutput::from_canonical_disk_bytes(
                    &bytes,
                    output.source.source_id,
                    &request.input
                ),
                Some(output.clone())
            );

            fs::remove_file(fixture.path(name)).unwrap();
            let fresh_id = ids.next_source_id(request.snapshot).unwrap();
            assert_ne!(fresh_id, output.source.source_id);
            let mut relocated = request.input.clone();
            relocated.origin = SourceOriginInput::Disk {
                path: fixture.path("src/not_on_disk.miz"),
            };
            let restored =
                FrontendOutput::from_canonical_disk_bytes(&bytes, fresh_id, &relocated).unwrap();
            assert_eq!(restored.source.source_id, fresh_id);
            assert_eq!(
                restored.source.file_path,
                fixture.path("src/not_on_disk.miz")
            );
            assert_eq!(restored.preprocessed.source_id, fresh_id);
            assert_eq!(restored.tokens.source_id, fresh_id);
            assert_eq!(restored.ast.is_some(), ast_present);
            assert_eq!(restored.diagnostics.len(), output.diagnostics.len());
            assert_eq!(restored.canonical_disk_bytes().unwrap(), bytes);
        }
    }

    #[test]
    fn open_buffer_output_roundtrips_real_frontend_and_rebinds_without_disk() {
        let fixture = PackageFixture::new();
        let frontend = frontend_for_fixture(&fixture, MizarParserSeam);
        let ids = InMemorySessionIdAllocator::new();
        for (raw, ast_present, diagnostic_present) in [
            (
                "\u{feff}definition\r\nend;\r\n:: α\r\n".to_owned(),
                true,
                false,
            ),
            (full_merge_fixture_text().replace('\n', "\r\n"), true, true),
            ("end".to_owned(), false, true),
        ] {
            fixture.write("src/editor_codec.miz", "different disk source");
            let request = fixture.open_buffer_request(
                "src/editor_codec.miz",
                &format!("file://{}", fixture.path("src/editor_codec.miz").display()),
                7,
                7,
                &raw,
            );
            let output = frontend.run(request.clone(), &ids).unwrap();
            let expected = frontend.run(request.clone(), &ids).unwrap();
            assert_eq!(output.ast.is_some(), ast_present);
            assert_eq!(!output.diagnostics.is_empty(), diagnostic_present);
            assert_ne!(output.source.source_id, expected.source.source_id);
            let bytes = output.canonical_open_buffer_bytes(&request.input).unwrap();
            assert!(bytes.starts_with(b"mizar-frontend-output-open-buffer-v1"));
            let fields = a23_fields(&bytes);
            assert_eq!(
                fields[0],
                output
                    .source
                    .canonical_open_buffer_bytes(&request.input)
                    .unwrap()
            );
            assert_eq!(fields[1], output.preprocessed.canonical_bytes().unwrap());
            assert_eq!(fields[2], output.tokens.canonical_bytes().unwrap());
            assert_eq!(
                fields[3],
                output
                    .ast
                    .as_ref()
                    .map(|ast| ast.canonical_bytes().unwrap())
                    .unwrap_or_default()
            );
            assert_eq!(fields[5], output.cache_keys.canonical_bytes().unwrap());
            fixture.write("src/editor_codec.miz", "changed disk source");
            fs::remove_file(fixture.path("src/editor_codec.miz")).unwrap();
            let restored = FrontendOutput::from_canonical_open_buffer_bytes(
                &bytes,
                expected.source.source_id,
                &request.input,
            )
            .unwrap();
            assert_eq!(restored, expected); // Full typed AST, diagnostics, anchors, maps and keys.
            assert_eq!(
                FrontendOutput::from_canonical_storage_bytes(
                    &bytes,
                    expected.source.source_id,
                    &request.input
                ),
                Some(expected)
            );
            assert_eq!(
                restored
                    .canonical_open_buffer_bytes(&request.input)
                    .unwrap(),
                bytes
            );
            assert!(output.canonical_disk_bytes().is_none());
            assert!(
                FrontendOutput::from_canonical_disk_bytes(
                    &bytes,
                    output.source.source_id,
                    &request.input
                )
                .is_none()
            );
        }
    }

    #[test]
    fn open_buffer_output_rejects_framing_context_and_noncanonical_nested_bytes() {
        let fixture = PackageFixture::new();
        fixture.write("src/editor_codec.miz", "disk");
        let request = fixture.open_buffer_request(
            "src/editor_codec.miz",
            &format!("file://{}", fixture.path("src/editor_codec.miz").display()),
            7,
            7,
            "\u{feff}definition\r\nend;\r\n",
        );
        let output = frontend_for_fixture(&fixture, MizarParserSeam)
            .run(request.clone(), &InMemorySessionIdAllocator::new())
            .unwrap();
        let bytes = output.canonical_open_buffer_bytes(&request.input).unwrap();
        let sid = output.source.source_id;
        let prefix = b"mizar-frontend-output-open-buffer-v1";
        for end in [0, prefix.len() - 1, prefix.len(), bytes.len() - 1] {
            assert!(
                FrontendOutput::from_canonical_storage_bytes(&bytes[..end], sid, &request.input)
                    .is_none()
            );
        }
        for kind in 0..3 {
            let mut corrupt = bytes.clone();
            match kind {
                0 => corrupt.push(0),
                1 => corrupt[0] = b'x',
                _ => {
                    corrupt[prefix.len()..prefix.len() + 8].copy_from_slice(&u64::MAX.to_le_bytes())
                }
            }
            assert!(
                FrontendOutput::from_canonical_storage_bytes(&corrupt, sid, &request.input)
                    .is_none()
            );
        }
        let fields = a23_fields(&bytes);
        for kind in 0..8 {
            let mut bad = fields.clone();
            match kind {
                0..=5 => bad[kind] = b"bad".to_vec(),
                6 => bad[4] = b" []".to_vec(), // Valid JSON, noncanonical diagnostic bytes.
                _ => bad[5].push(0),
            }
            let mut corrupt = prefix.to_vec();
            for field in bad {
                corrupt.extend_from_slice(&(field.len() as u64).to_le_bytes());
                corrupt.extend_from_slice(&field);
            }
            assert!(
                FrontendOutput::from_canonical_storage_bytes(&corrupt, sid, &request.input)
                    .is_none(),
                "nested {kind}"
            );
        }
        let mut changed = request.input.clone();
        let SourceOriginInput::OpenBuffer {
            expected_version,
            actual_version,
            ..
        } = &mut changed.origin
        else {
            unreachable!()
        };
        *expected_version = 8;
        *actual_version = 8;
        assert!(output.canonical_open_buffer_bytes(&changed).is_none());
        assert!(FrontendOutput::from_canonical_storage_bytes(&bytes, sid, &changed).is_none());
        let disk_request = fixture.request("src/editor_codec.miz");
        let disk_output = frontend_for_fixture(&fixture, MizarParserSeam)
            .run(disk_request.clone(), &InMemorySessionIdAllocator::new())
            .unwrap();
        let disk_bytes = disk_output.canonical_disk_bytes().unwrap();
        assert_eq!(
            FrontendOutput::from_canonical_storage_bytes(
                &disk_bytes,
                disk_output.source.source_id,
                &disk_request.input
            ),
            Some(disk_output)
        );
        assert!(
            FrontendOutput::from_canonical_open_buffer_bytes(&disk_bytes, sid, &request.input)
                .is_none()
        );
        assert!(
            FrontendOutput::from_canonical_storage_bytes(&bytes, sid, &disk_request.input)
                .is_none()
        );
    }

    #[test]
    fn open_buffer_output_accepts_exact_64_mib_and_rejects_one_more_byte() {
        let fixture = PackageFixture::new();
        fixture.write("src/editor_codec.miz", "disk");
        let request = fixture.open_buffer_request(
            "src/editor_codec.miz",
            &format!("file://{}", fixture.path("src/editor_codec.miz").display()),
            7,
            7,
            "definition\nend;\n",
        );
        let mut output = frontend_for_fixture(&fixture, MizarParserSeam)
            .run(request.clone(), &InMemorySessionIdAllocator::new())
            .unwrap();
        output.diagnostics.push(diagnostic(
            SourceRange {
                source_id: output.source.source_id,
                start: 0,
                end: 0,
            },
            "",
            vec![],
            None,
        ));
        let overhead = output
            .canonical_open_buffer_bytes(&request.input)
            .unwrap()
            .len();
        let limit = 64 * 1024 * 1024;
        output.diagnostics[0].message = Arc::from("x".repeat(limit - overhead));
        let exact = output.canonical_open_buffer_bytes(&request.input).unwrap();
        assert_eq!(exact.len(), limit);
        let restored = FrontendOutput::from_canonical_open_buffer_bytes(
            &exact,
            output.source.source_id,
            &request.input,
        )
        .unwrap();
        assert_eq!(restored, output);
        assert_eq!(
            restored
                .canonical_open_buffer_bytes(&request.input)
                .unwrap(),
            exact
        );
        output.diagnostics[0].message = Arc::from("x".repeat(limit - overhead + 1));
        assert!(output.canonical_open_buffer_bytes(&request.input).is_none());
        let mut too_long = exact;
        too_long.push(0);
        assert!(
            FrontendOutput::from_canonical_storage_bytes(
                &too_long,
                output.source.source_id,
                &request.input
            )
            .is_none()
        );
    }

    #[test]
    fn disk_output_diagnostic_vocabulary_and_all_anchor_forms_have_typed_oracles() {
        use mizar_lexer::{
            ImportPrescanDiagnosticCode as I, LexDiagnosticCode as D,
            ScopeSkeletonDiagnosticCode as S, SourcePreprocessDiagnosticCode as P,
        };
        use serde_json::json;

        let fixture = PackageFixture::new();
        fixture.write("src/a23_diagnostics.miz", "definition\nend;\n");
        let request = fixture.request("src/a23_diagnostics.miz");
        let mut output = frontend_for_fixture(&fixture, MizarParserSeam)
            .run(request.clone(), &InMemorySessionIdAllocator::new())
            .unwrap();
        let codes = [
            DiagnosticCode::SourceLoad,
            DiagnosticCode::Preprocess(PreprocessDiagnosticKind::SourcePrecondition(
                P::CarriageReturn,
            )),
            DiagnosticCode::Preprocess(PreprocessDiagnosticKind::SourcePrecondition(
                P::NonAsciiCode,
            )),
            DiagnosticCode::Preprocess(PreprocessDiagnosticKind::SourcePrecondition(
                P::UnterminatedMultiLineComment,
            )),
            DiagnosticCode::Preprocess(PreprocessDiagnosticKind::ImportPrescan(
                I::MissingModulePath,
            )),
            DiagnosticCode::Preprocess(PreprocessDiagnosticKind::ImportPrescan(
                I::EmptyModulePathComponent,
            )),
            DiagnosticCode::Preprocess(PreprocessDiagnosticKind::ImportPrescan(I::MissingAlias)),
            DiagnosticCode::Preprocess(PreprocessDiagnosticKind::ImportPrescan(
                I::MissingSemicolon,
            )),
            DiagnosticCode::Preprocess(PreprocessDiagnosticKind::ImportPrescan(I::UnexpectedToken)),
            DiagnosticCode::Preprocess(PreprocessDiagnosticKind::RawImportScan),
            DiagnosticCode::LexicalEnvironment(LexicalEnvironmentDiagnosticCode::UnresolvedImport),
            DiagnosticCode::LexicalEnvironment(LexicalEnvironmentDiagnosticCode::MissingSummary),
            DiagnosticCode::LexicalEnvironment(
                LexicalEnvironmentDiagnosticCode::UserSymbolImportConflict,
            ),
            DiagnosticCode::LexicalEnvironment(
                LexicalEnvironmentDiagnosticCode::InvalidUserSymbolSpelling,
            ),
            DiagnosticCode::LexicalEnvironment(
                LexicalEnvironmentDiagnosticCode::InvalidUserSymbolArity,
            ),
            DiagnosticCode::LexicalEnvironment(
                LexicalEnvironmentDiagnosticCode::ReservedWordCollision,
            ),
            DiagnosticCode::LexicalEnvironment(
                LexicalEnvironmentDiagnosticCode::ReservedSymbolCollision,
            ),
            DiagnosticCode::Lexing(LexingDiagnosticKind::RawScan),
            DiagnosticCode::Lexing(LexingDiagnosticKind::ScopeSkeleton(S::MalformedBinderList)),
            DiagnosticCode::Lexing(LexingDiagnosticKind::ScopeSkeleton(
                S::UnsupportedBinderShape,
            )),
            DiagnosticCode::Lexing(LexingDiagnosticKind::ScopeSkeleton(S::DuplicateBindingName)),
            DiagnosticCode::Lexing(LexingDiagnosticKind::ScopeSkeleton(S::UnmatchedEnd)),
            DiagnosticCode::Lexing(LexingDiagnosticKind::ScopeSkeleton(S::MissingEnd)),
            DiagnosticCode::Lexing(LexingDiagnosticKind::Lexer(D::NoValidTokenCandidate)),
            DiagnosticCode::Lexing(LexingDiagnosticKind::Lexer(
                D::ParserContextRejectedCandidate,
            )),
            DiagnosticCode::Lexing(LexingDiagnosticKind::Lexer(D::AmbiguousUserSymbol)),
            DiagnosticCode::Lexing(LexingDiagnosticKind::Lexer(D::MalformedStringLiteral)),
            DiagnosticCode::Lexing(LexingDiagnosticKind::Lexer(D::UnsupportedRawToken)),
            DiagnosticCode::Syntax(Arc::from("β_syntax")),
        ];
        let classes = [
            DiagnosticClass::SourceLoad,
            DiagnosticClass::LexicalPrecondition,
            DiagnosticClass::CommentStructure,
            DiagnosticClass::ImportPrescan,
            DiagnosticClass::LexicalEnvironment,
            DiagnosticClass::ScopeSkeleton,
            DiagnosticClass::Tokenization,
            DiagnosticClass::Syntax,
            DiagnosticClass::AnnotationSyntax,
        ];
        let sid = output.source.source_id;
        let range = SourceRange {
            source_id: sid,
            start: 0,
            end: 10,
        };
        let secondary = vec![
            SourceAnchor::Range(range),
            SourceAnchor::Point {
                source_id: sid,
                offset: 11,
            },
            SourceAnchor::Generated(
                GeneratedSpanOrigin::new(GeneratedSpanAnchor::Range(range), " range β ").unwrap(),
            ),
            SourceAnchor::Generated(
                GeneratedSpanOrigin::new(
                    GeneratedSpanAnchor::Point {
                        source_id: sid,
                        offset: 12,
                    },
                    " point ",
                )
                .unwrap(),
            ),
        ];
        output.diagnostics = codes
            .iter()
            .enumerate()
            .map(|(index, code)| FrontendDiagnostic {
                code: code.clone(),
                message: Arc::from(format!("message β {index}")),
                class: classes[index % classes.len()],
                location: DiagnosticLocation::SourceRange(range),
                secondary: if index == 0 {
                    secondary.clone()
                } else {
                    Vec::new()
                },
                recovery_note: (index == 0).then(|| " recovery β ".to_owned()),
                export_semicolon_insertion: None,
            })
            .collect();
        output.diagnostics.push(output.diagnostics[0].clone());
        let bytes = output.canonical_disk_bytes().unwrap();
        let fields = a23_fields(&bytes);
        let wire: serde_json::Value = serde_json::from_slice(&fields[4]).unwrap();
        assert_eq!(wire.as_array().unwrap().len(), 30);
        for index in 0..29 {
            let expected_code = if index == 28 {
                json!([28, "β_syntax"])
            } else {
                json!([index])
            };
            assert_eq!(wire[index][0], expected_code, "code {index}");
            assert_eq!(wire[index][1], json!(format!("message β {index}")));
            assert_eq!(wire[index][2], json!(index % 9), "class {index}");
            assert_eq!(wire[index][3], json!([0, 10]));
        }
        assert_eq!(
            wire[0][4],
            json!([
                ["range", [0, 10]],
                ["point", 11],
                ["generated", ["range", [0, 10]], " range β "],
                ["generated", ["point", 12], " point "]
            ])
        );
        assert_eq!(wire[0][5], json!(" recovery β "));
        assert!(wire[1][5].is_null());
        assert_eq!(wire[29], wire[0]);
        let ids = InMemorySessionIdAllocator::new();
        let _old_id = ids.next_source_id(snapshot_id(3)).unwrap();
        let fresh_id = ids.next_source_id(snapshot_id(4)).unwrap();
        assert_ne!(fresh_id, sid);
        let restored =
            FrontendOutput::from_canonical_disk_bytes(&bytes, fresh_id, &request.input).unwrap();
        assert_eq!(restored.diagnostics.len(), 30);
        for (index, expected) in codes.iter().enumerate() {
            assert_eq!(
                &restored.diagnostics[index].code, expected,
                "decoded code {index}"
            );
            assert_eq!(
                restored.diagnostics[index].class,
                classes[index % classes.len()],
                "decoded class {index}"
            );
        }
        assert_eq!(
            restored.diagnostics[0].secondary[0],
            SourceAnchor::Range(SourceRange {
                source_id: fresh_id,
                start: 0,
                end: 10
            })
        );
        assert_eq!(
            restored.diagnostics[0].secondary[1],
            SourceAnchor::Point {
                source_id: fresh_id,
                offset: 11
            }
        );
        assert_eq!(
            restored.diagnostics[0].secondary[2],
            SourceAnchor::Generated(
                GeneratedSpanOrigin::new(
                    GeneratedSpanAnchor::Range(SourceRange {
                        source_id: fresh_id,
                        start: 0,
                        end: 10
                    }),
                    " range β "
                )
                .unwrap()
            )
        );
        assert_eq!(
            restored.diagnostics[0].secondary[3],
            SourceAnchor::Generated(
                GeneratedSpanOrigin::new(
                    GeneratedSpanAnchor::Point {
                        source_id: fresh_id,
                        offset: 12
                    },
                    " point "
                )
                .unwrap()
            )
        );
        assert_eq!(restored.canonical_disk_bytes().unwrap(), bytes);
    }

    #[test]
    fn disk_output_rejects_bad_framing_nested_records_and_diagnostic_shapes() {
        use serde_json::{Value, json};
        let fixture = PackageFixture::new();
        fixture.write("src/a23_corrupt.miz", "definition\nend;\n");
        let request = fixture.request("src/a23_corrupt.miz");
        let mut output = frontend_for_fixture(&fixture, MizarParserSeam)
            .run(request.clone(), &InMemorySessionIdAllocator::new())
            .unwrap();
        let sid = output.source.source_id;
        output.diagnostics.push(FrontendDiagnostic {
            code: DiagnosticCode::Syntax(Arc::from("syntax")),
            message: Arc::from("x"),
            class: DiagnosticClass::Syntax,
            location: DiagnosticLocation::SourceRange(SourceRange {
                source_id: sid,
                start: 0,
                end: 1,
            }),
            secondary: vec![],
            recovery_note: None,
            export_semicolon_insertion: None,
        });
        let bytes = output.canonical_disk_bytes().unwrap();
        let fields = a23_fields(&bytes);
        for end in [0, A23_PREFIX.len() - 1, A23_PREFIX.len(), bytes.len() - 1] {
            assert!(
                FrontendOutput::from_canonical_disk_bytes(&bytes[..end], sid, &request.input)
                    .is_none(),
                "cut {end}"
            );
        }
        let mut trailing = bytes.clone();
        trailing.push(0);
        assert!(
            FrontendOutput::from_canonical_disk_bytes(&trailing, sid, &request.input).is_none()
        );
        let mut unknown = bytes.clone();
        unknown[0] = b'X';
        assert!(FrontendOutput::from_canonical_disk_bytes(&unknown, sid, &request.input).is_none());
        let mut impossible = bytes.clone();
        impossible[A23_PREFIX.len()..A23_PREFIX.len() + 8].copy_from_slice(&u64::MAX.to_le_bytes());
        assert!(
            FrontendOutput::from_canonical_disk_bytes(&impossible, sid, &request.input).is_none()
        );
        for index in [0, 1, 2, 3, 5] {
            let mut bad = fields.clone();
            bad[index] = b"bad".to_vec();
            assert!(
                FrontendOutput::from_canonical_disk_bytes(&a23_join(&bad), sid, &request.input)
                    .is_none(),
                "nested {index}"
            );
        }
        let value: Value = serde_json::from_slice(&fields[4]).unwrap();
        for invalid in [
            json!(null),
            json!({}),
            json!([[[29], "x", 7, [0, 1], [], null]]),
            json!([[[28], "x", 7, [0, 1], [], null]]),
            json!([[[28, 1], "x", 7, [0, 1], [], null]]),
            json!([[[28, "x"], "x", 9, [0, 1], [], null]]),
            json!([[[28, "x"], "x", 7, [2, 1], [], null]]),
            json!([[[28, "x"], "x", 7, [-1, 1], [], null]]),
            json!([[[28, "x"], "x", 7, [0, 1], [["point", -1]], null]]),
            json!([[
                [28, "x"],
                "x",
                7,
                [0, 1],
                [["generated", ["point", 0], "  "]],
                null
            ]]),
            json!([[[28, "x"], "x", 7, [0, 1], [], 7]]),
            json!([[[28, "x"], "x", 7, [0, 1], [], null, "extra"]]),
        ] {
            let mut bad = fields.clone();
            bad[4] = serde_json::to_vec(&invalid).unwrap();
            assert!(
                FrontendOutput::from_canonical_disk_bytes(&a23_join(&bad), sid, &request.input)
                    .is_none(),
                "{invalid}"
            );
        }
        let mut bad = fields.clone();
        bad[4] = serde_json::to_vec_pretty(&value).unwrap();
        assert!(
            FrontendOutput::from_canonical_disk_bytes(&a23_join(&bad), sid, &request.input)
                .is_none()
        );
        let mut bad = fields.clone();
        bad[4] = vec![0xff];
        assert!(
            FrontendOutput::from_canonical_disk_bytes(&a23_join(&bad), sid, &request.input)
                .is_none()
        );
        let mut changed = request.input.clone();
        changed.normalized_path = fixture.request("src/a23_other.miz").input.normalized_path;
        assert!(FrontendOutput::from_canonical_disk_bytes(&bytes, sid, &changed).is_none());
        changed = request.input.clone();
        changed.origin = SourceOriginInput::Generated {
            generator: GeneratedSourceKind::new("test"),
            text: Arc::from(""),
            anchor: None,
        };
        assert!(FrontendOutput::from_canonical_disk_bytes(&bytes, sid, &changed).is_none());
        let ids = InMemorySessionIdAllocator::new();
        let _old_id = ids.next_source_id(snapshot_id(80)).unwrap();
        let foreign_id = ids.next_source_id(snapshot_id(81)).unwrap();
        assert_ne!(foreign_id, sid);
        for branch in 0..3 {
            let mut foreign = output.clone();
            match branch {
                0 => {
                    foreign.preprocessed =
                        crate::preprocess::PreprocessedSource::from_canonical_bytes(
                            &fields[1], foreign_id,
                        )
                        .unwrap()
                }
                1 => {
                    foreign.tokens =
                        crate::lexing::TokenStream::from_canonical_bytes(&fields[2], foreign_id)
                            .unwrap()
                }
                _ => {
                    foreign.ast = Some(
                        mizar_syntax::SurfaceAst::from_canonical_bytes(&fields[3], foreign_id)
                            .unwrap(),
                    )
                }
            }
            assert!(foreign.preprocessed.canonical_bytes().is_some());
            assert!(foreign.tokens.canonical_bytes().is_some());
            assert!(foreign.ast.as_ref().unwrap().canonical_bytes().is_some());
            assert!(
                foreign.canonical_disk_bytes().is_none(),
                "foreign child {branch}"
            );
        }
        let mut mismatched = output.clone();
        mismatched.cache_keys.source.normalized_path =
            fixture.request("src/a23_other.miz").input.normalized_path;
        assert!(mismatched.canonical_disk_bytes().is_none());
        let mut non_disk = output.clone();
        non_disk.source.origin = SourceOrigin::OpenBuffer { version: 1 };
        assert!(non_disk.canonical_disk_bytes().is_none());
        let mut foreign = output.clone();
        foreign.diagnostics[0].location = DiagnosticLocation::SourceRange(SourceRange {
            source_id: foreign_id,
            start: 0,
            end: 1,
        });
        assert!(foreign.canonical_disk_bytes().is_none());
        for anchor in [
            SourceAnchor::Range(SourceRange {
                source_id: foreign_id,
                start: 0,
                end: 1,
            }),
            SourceAnchor::Point {
                source_id: foreign_id,
                offset: 0,
            },
            SourceAnchor::Generated(
                GeneratedSpanOrigin::new(
                    GeneratedSpanAnchor::Range(SourceRange {
                        source_id: foreign_id,
                        start: 0,
                        end: 1,
                    }),
                    "foreign",
                )
                .unwrap(),
            ),
            SourceAnchor::Generated(
                GeneratedSpanOrigin::new(
                    GeneratedSpanAnchor::Point {
                        source_id: foreign_id,
                        offset: 0,
                    },
                    "foreign",
                )
                .unwrap(),
            ),
        ] {
            let mut foreign = output.clone();
            foreign.diagnostics[0].secondary = vec![anchor];
            assert!(foreign.canonical_disk_bytes().is_none());
        }
        let mut load = output.clone();
        load.diagnostics[0].location = DiagnosticLocation::SourceLoad(SourceLoadLocation::Unknown);
        assert!(load.canonical_disk_bytes().is_none());
    }

    #[test]
    fn disk_output_preserves_opaque_keys_and_out_of_source_diagnostic_range() {
        let fixture = PackageFixture::new();
        fixture.write("src/a23_opaque.miz", "definition\nend;\n");
        let request = fixture.request("src/a23_opaque.miz");
        let mut output = frontend_for_fixture(&fixture, MizarParserSeam)
            .run(request.clone(), &InMemorySessionIdAllocator::new())
            .unwrap();
        assert!(output.ast.is_some());
        output.cache_keys.ast = None;
        output.diagnostics.push(FrontendDiagnostic {
            code: DiagnosticCode::SourceLoad,
            message: Arc::from("opaque"),
            class: DiagnosticClass::AnnotationSyntax,
            location: DiagnosticLocation::SourceRange(SourceRange {
                source_id: output.source.source_id,
                start: 10_000,
                end: 10_001,
            }),
            secondary: vec![],
            recovery_note: None,
            export_semicolon_insertion: None,
        });
        let bytes = output.canonical_disk_bytes().unwrap();
        let restored = FrontendOutput::from_canonical_disk_bytes(
            &bytes,
            output.source.source_id,
            &request.input,
        )
        .unwrap();
        assert_eq!(restored, output);
        assert_eq!(restored.canonical_disk_bytes().unwrap(), bytes);
    }

    #[test]
    fn disk_output_accepts_exact_64_mib_and_rejects_one_more_byte() {
        let fixture = PackageFixture::new();
        fixture.write("src/a23_limit.miz", "definition\nend;\n");
        let request = fixture.request("src/a23_limit.miz");
        let mut output = frontend_for_fixture(&fixture, MizarParserSeam)
            .run(request.clone(), &InMemorySessionIdAllocator::new())
            .unwrap();
        output.diagnostics.push(FrontendDiagnostic {
            code: DiagnosticCode::Syntax(Arc::from("limit")),
            message: Arc::from(""),
            class: DiagnosticClass::Syntax,
            location: DiagnosticLocation::SourceRange(SourceRange {
                source_id: output.source.source_id,
                start: 0,
                end: 0,
            }),
            secondary: vec![],
            recovery_note: None,
            export_semicolon_insertion: None,
        });
        let overhead = output.canonical_disk_bytes().unwrap().len();
        let limit = 64 * 1024 * 1024;
        assert!(overhead < limit);
        output.diagnostics[0].message = Arc::from("x".repeat(limit - overhead));
        let exact = output.canonical_disk_bytes().unwrap();
        assert_eq!(exact.len(), limit);
        let restored = FrontendOutput::from_canonical_disk_bytes(
            &exact,
            output.source.source_id,
            &request.input,
        )
        .unwrap();
        assert_eq!(
            restored.diagnostics[0].message,
            output.diagnostics[0].message
        );
        assert_eq!(restored.canonical_disk_bytes().unwrap(), exact);
        output.diagnostics[0].message = Arc::from("x".repeat(limit - overhead + 1));
        assert!(output.canonical_disk_bytes().is_none());
        let mut too_long = exact;
        too_long.push(0);
        assert!(
            FrontendOutput::from_canonical_disk_bytes(
                &too_long,
                output.source.source_id,
                &request.input
            )
            .is_none()
        );
    }

    #[test]
    fn stub_parser_frontend_returns_artifacts_without_parser_diagnostics() {
        let fixture = PackageFixture::new();
        fixture.write("src/basic.miz", "definition\nend;\n");
        let frontend = frontend_for_fixture(&fixture, StubParserSeam);
        let ids = InMemorySessionIdAllocator::new();

        let output = frontend
            .run(fixture.request("src/basic.miz"), &ids)
            .expect("well-formed source should run through the stub frontend");

        assert_eq!(output.source.source_text.as_ref(), "definition\nend;\n");
        assert_eq!(output.preprocessed.source_id, output.source.source_id);
        assert_eq!(output.tokens.source_id, output.source.source_id);
        assert!(output.ast.is_none());
        assert!(
            output
                .diagnostics
                .iter()
                .all(|diagnostic| !matches!(diagnostic.code, DiagnosticCode::Syntax(_))),
            "stub parser seam should not emit parser diagnostics"
        );
        assert!(output.diagnostics.is_empty());
    }

    #[test]
    fn phase_observation_preserves_canonical_bytes_and_counts_actual_calls() {
        let fixture = PackageFixture::new();
        fixture.write("src/phase_counts.miz", "definition\nend;\n");
        let frontend = frontend_for_fixture(&fixture, MizarParserSeam);
        let request = fixture.request("src/phase_counts.miz");
        let baseline = frontend
            .run_observed(request.clone(), &InMemorySessionIdAllocator::new(), None)
            .unwrap();
        let baseline_bytes = baseline.canonical_disk_bytes().unwrap();
        let mut phases = Vec::new();
        let measured = frontend
            .run_observed(
                request,
                &InMemorySessionIdAllocator::new(),
                Some(&mut |phase, _| phases.push(phase)),
            )
            .unwrap();
        assert_eq!(measured.canonical_disk_bytes().unwrap(), baseline_bytes);
        assert_eq!(
            phases,
            [
                "source_load",
                "preprocess",
                "lexical_environment",
                "tokenize",
                "parse"
            ]
        );
        phases.clear();
        let measured_loaded = frontend
            .run_loaded_observed(baseline.source, Some(&mut |phase, _| phases.push(phase)))
            .unwrap();
        assert_eq!(
            measured_loaded.canonical_disk_bytes().unwrap(),
            baseline_bytes
        );
        assert_eq!(
            phases,
            ["preprocess", "lexical_environment", "tokenize", "parse"]
        );
    }

    #[test]
    fn real_parser_frontend_returns_ast_and_merges_diagnostics_by_phase() {
        let fixture = PackageFixture::new();
        fixture.write("src/recovered.miz", full_merge_fixture_text());
        let frontend =
            frontend_for_fixture_with_provider(&fixture, DiagnosticProvider, MizarParserSeam);
        let ids = InMemorySessionIdAllocator::new();

        let output = frontend
            .run(fixture.request("src/recovered.miz"), &ids)
            .expect("recoverable diagnostics should stay in FrontendOutput");

        assert!(output.ast.is_some());
        assert_eq!(
            consecutive_classes(&output.diagnostics),
            vec![
                DiagnosticClass::ImportPrescan,
                DiagnosticClass::LexicalEnvironment,
                DiagnosticClass::ScopeSkeleton,
                DiagnosticClass::Tokenization,
                DiagnosticClass::Syntax,
            ]
        );
        let syntax = output
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.class == DiagnosticClass::Syntax)
            .collect::<Vec<_>>();
        assert!(
            syntax.iter().any(|diagnostic| matches!(
                &diagnostic.code,
                DiagnosticCode::Syntax(code) if code.as_ref() == "missing_end"
            )),
            "missing end diagnostics should use stable syntax keys"
        );
        assert!(
            syntax.iter().any(|diagnostic| matches!(
                &diagnostic.code,
                DiagnosticCode::Syntax(code) if code.as_ref() == "missing_semicolon"
            )),
            "missing semicolon diagnostics should use stable syntax keys"
        );
        let missing_end = syntax
            .iter()
            .find(|diagnostic| {
                matches!(
                    &diagnostic.code,
                    DiagnosticCode::Syntax(code) if code.as_ref() == "missing_end"
                )
            })
            .expect("missing end diagnostic should be present");
        assert_eq!(
            missing_end.recovery_note.as_deref(),
            Some("insert `end` before this synchronization point")
        );
    }

    #[test]
    fn real_parser_frontend_maps_malformed_formula_diagnostic_key() {
        let fixture = PackageFixture::new();
        fixture.write("src/formula_recovered.miz", "theorem T: x = y &;\n");
        let frontend = frontend_for_fixture(&fixture, MizarParserSeam);
        let ids = InMemorySessionIdAllocator::new();

        let output = frontend
            .run(fixture.request("src/formula_recovered.miz"), &ids)
            .expect("formula recovery diagnostics should stay in FrontendOutput");

        assert!(output.ast.is_some());
        assert!(output.diagnostics.iter().any(|diagnostic| matches!(
            &diagnostic.code,
            DiagnosticCode::Syntax(code) if code.as_ref() == "malformed_formula_expression"
        )));
    }

    #[test]
    fn real_parser_frontend_merges_preprocess_classes_before_tokenization_and_syntax() {
        let fixture = PackageFixture::new();
        fixture.write("src/preprocess_recovered.miz", "α\n?\n::=\nopen block");
        let frontend = frontend_for_fixture(&fixture, MizarParserSeam);
        let ids = InMemorySessionIdAllocator::new();

        let output = frontend
            .run(fixture.request("src/preprocess_recovered.miz"), &ids)
            .expect("preprocess diagnostics should be recoverable in FrontendOutput");

        assert!(output.ast.is_some());
        assert_eq!(
            consecutive_classes(&output.diagnostics),
            vec![
                DiagnosticClass::LexicalPrecondition,
                DiagnosticClass::CommentStructure,
                DiagnosticClass::ImportPrescan,
                DiagnosticClass::Tokenization,
                DiagnosticClass::Syntax,
            ]
        );
    }

    #[test]
    fn unclosed_term_lists_preserve_algorithm_end_and_sibling_predicate() {
        use mizar_syntax::SyntaxRecoveryKind::{
            MissingTerm, SkippedToken, UnmatchedOpeningDelimiter,
        };

        let fixture = PackageFixture::new();
        let frontend = frontend_for_fixture(&fixture, MizarParserSeam);
        let ids = InMemorySessionIdAllocator::new();
        let sibling = "pred After: ready means thesis;";
        for (prefix, binder, tail, closer) in [
            ("g(", "x |-> x", "", ")"),
            ("r.project(", "(x,y) |-> y", "", ")"),
            ("r with (value := ", "x |-> x", "", ")"),
            ("[", "x |->", "", "]"),
            ("{", "x |-> x", " : 7", "}"),
            ("g(", "x |-> x", ");", ""),
        ] {
            let statement = format!("return {prefix}{binder}{tail}");
            let algorithm = format!("algorithm f() -> set do {statement} end;");
            let text = format!("definition {algorithm} {sibling} end;");
            fixture.write("src/term_end.miz", &text);
            let output = frontend
                .run(fixture.request("src/term_end.miz"), &ids)
                .unwrap();
            let ast = output.ast.unwrap();
            let spans = |kind| {
                ast.nodes()
                    .iter()
                    .filter(|n| n.kind == kind)
                    .map(|n| &text[n.range.start..n.range.end])
                    .collect::<Vec<_>>()
            };
            assert_eq!(
                spans(SurfaceNodeKind::PredicateDefinition),
                [sibling],
                "{text}"
            );
            assert_eq!(
                spans(SurfaceNodeKind::AlgorithmDefinition),
                [algorithm.as_str()]
            );
            assert_eq!(
                spans(SurfaceNodeKind::ReturnStatement),
                [statement.as_str()]
            );
            assert_eq!(spans(SurfaceNodeKind::BinderExpression), [binder]);
            let end = ast
                .token_views()
                .find(|n| &text[n.range().start..n.range().end] == "end")
                .unwrap();
            let body = ast
                .node_views()
                .find(|n| *n.kind() == SurfaceNodeKind::AlgorithmBody)
                .unwrap();
            assert_eq!(body.children().last(), Some(&end.id()));
            let recovery = ast
                .node_views()
                .filter_map(|n| Some((n.as_recovery()?, n.range())))
                .collect::<Vec<_>>();
            if closer.is_empty() {
                assert!(output.diagnostics.is_empty() && recovery.is_empty());
                continue;
            }

            let range = |start, len: usize| SourceRange {
                source_id: ast.source_id,
                start,
                end: start + len,
            };
            let insertion = range(end.range().start, 0);
            let mut expected = Vec::new();
            if binder == "x |->" {
                expected.push((MissingTerm, insertion));
            }
            if !tail.is_empty() {
                let skipped = range(text.find(": 7").unwrap(), 3);
                expected.push((SkippedToken, skipped));
                assert_eq!(ast.trivia().skipped_token_ranges()[0].range, skipped);
            }
            expected.push((UnmatchedOpeningDelimiter, insertion));
            assert_eq!(recovery, expected, "{text}");
            assert_eq!(
                output.diagnostics.len(),
                expected.len() + 1,
                "{text}: {:?}",
                output.diagnostics
            );
            let open = text.find(prefix).unwrap() + prefix.find(['(', '[', '{']).unwrap();
            let message = format!("expected `{closer}` to close term delimiter");
            let delimiter = output
                .diagnostics
                .iter()
                .find(|d| d.message.as_ref() == message)
                .unwrap();
            assert_eq!(
                delimiter.location,
                DiagnosticLocation::SourceRange(end.range())
            );
            assert_eq!(delimiter.secondary, [SourceAnchor::Range(range(open, 1))]);
            let (semicolon, terms) = output.diagnostics.split_last().unwrap();
            assert_eq!(
                semicolon.code,
                DiagnosticCode::Syntax("missing_semicolon".into())
            );
            assert_eq!(
                semicolon.location,
                DiagnosticLocation::SourceRange(end.range())
            );
            assert!(terms.iter().all(|d| matches!(&d.code, DiagnosticCode::Syntax(code) if code.as_ref() == "malformed_term_expression")));

            let key = output.cache_keys.ast.unwrap();
            let mut old = key.clone();
            old.parser_version.version = "mizar-parser/surface-ast-v54".into();
            assert_ne!(old.stable_hash(), key.stable_hash());
        }
    }

    #[test]
    fn ac1_required_result_and_value_recover_without_consuming_boundaries() {
        use mizar_syntax::SyntaxRecoveryKind;
        let fixture = PackageFixture::new();
        let frontend = frontend_for_fixture(&fixture, MizarParserSeam);
        let ids = InMemorySessionIdAllocator::new();
        for (tail, message, missing, marker) in [
            (
                "do return a; end;",
                "expected `->` and algorithm return type",
                SyntaxRecoveryKind::MissingTypeExpression,
                "do",
            ),
            (
                "requires a = a do return a; end;",
                "expected `->` and algorithm return type",
                SyntaxRecoveryKind::MissingTypeExpression,
                "requires",
            ),
            (
                "ensures result = a do return a; end;",
                "expected `->` and algorithm return type",
                SyntaxRecoveryKind::MissingTypeExpression,
                "ensures",
            ),
            (
                "decreasing a do return a; end;",
                "expected `->` and algorithm return type",
                SyntaxRecoveryKind::MissingTypeExpression,
                "decreasing",
            ),
            (
                ";",
                "expected `->` and algorithm return type",
                SyntaxRecoveryKind::MissingTypeExpression,
                ";",
            ),
            (
                "-> do return a; end;",
                "expected algorithm return type",
                SyntaxRecoveryKind::MissingTypeExpression,
                "do",
            ),
            (
                "-> requires a = a do return a; end;",
                "expected algorithm return type",
                SyntaxRecoveryKind::MissingTypeExpression,
                "requires",
            ),
            (
                "-> ;",
                "expected algorithm return type",
                SyntaxRecoveryKind::MissingTypeExpression,
                ";",
            ),
            (
                "-> object do return; end;",
                "expected algorithm return value",
                SyntaxRecoveryKind::MissingTerm,
                ";",
            ),
            (
                "-> object do return a; return; end;",
                "expected algorithm return value",
                SyntaxRecoveryKind::MissingTerm,
                ";",
            ),
            (
                "-> object do return end;",
                "expected algorithm return value",
                SyntaxRecoveryKind::MissingTerm,
                "end",
            ),
        ] {
            let declaration = format!("algorithm f(a) {tail}");
            let text = format!("definition let a be object; {declaration} end; {AC2_NEXT}");
            fixture.write("src/ac1.miz", &text);
            let output = frontend.run(fixture.request("src/ac1.miz"), &ids).unwrap();
            let diagnostic = output
                .diagnostics
                .iter()
                .find(|d| d.message.as_ref() == message)
                .unwrap_or_else(|| panic!("{text}: {:?}", output.diagnostics));
            assert!(matches!(diagnostic.code, DiagnosticCode::Syntax(_)));
            let ast = output.ast.as_ref().unwrap();
            let node = ast
                .nodes()
                .iter()
                .find(|n| n.kind == SurfaceNodeKind::ErrorRecovery(missing))
                .unwrap();
            assert_eq!(node.range.start, node.range.end, "{text}");
            assert!(text[node.range.start..].starts_with(marker), "{text}");
            assert_eq!(
                output.diagnostics.len(),
                if tail == "-> object do return end;" {
                    2
                } else {
                    1
                },
                "{text}: {:?}",
                output.diagnostics
            );
            let algorithms = ast
                .nodes()
                .iter()
                .filter(|n| n.kind == SurfaceNodeKind::AlgorithmDefinition)
                .map(|n| &text[n.range.start..n.range.end])
                .collect::<Vec<_>>();
            assert_eq!(
                algorithms,
                [
                    declaration.as_str(),
                    "algorithm g(b) -> set do return b; end;"
                ],
                "{text}"
            );
            eprintln!(
                "AC1 first stop=frontend; input={text:?}; diagnostics={:?}; recovery={:?}",
                output.diagnostics, node.range
            );
        }
    }

    #[test]
    fn predicate_chain_bracket_operand_has_an_isolated_cache_generation() {
        let fixture = PackageFixture::new();
        let text = "definition let a,b,c,d be set; pred Edge: a in [c,d] b means a = b; end;\n\
                    theorem Pair: s <> t in [p,q] & p = p;";
        fixture.write("src/pair.miz", text);
        let request = fixture.request("src/pair.miz");
        let output = frontend_for_fixture(&fixture, MizarParserSeam)
            .run(request.clone(), &InMemorySessionIdAllocator::new())
            .unwrap();
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        assert!(output.ast.as_ref().unwrap().nodes().iter().any(|node| {
            node.kind == SurfaceNodeKind::ApplicationTerm
                && &text[node.range.start..node.range.end] == "[p,q]"
        }));
        let keys = &output.cache_keys;
        let ast = keys.ast.as_ref().unwrap();
        assert_eq!(
            keys.tokens.version.as_ref(),
            "mizar-frontend/token-stream-cache-key/v11"
        );
        assert_eq!(
            ast.version.as_ref(),
            "mizar-frontend/surface-ast-cache-key/v1"
        );
        assert_eq!(
            ast.parser_version.version.as_ref(),
            "mizar-parser/surface-ast-v61"
        );
        assert_eq!(ast.token_stream_hash, keys.tokens.stable_hash());
        // Compare keys only. Never restore an output from another generation.
        for generation in [54, 55, 56, 57] {
            let mut other = ast.clone();
            other.parser_version.version = format!("mizar-parser/surface-ast-v{generation}").into();
            assert_ne!(other.stable_hash(), ast.stable_hash());
        }
        let bytes = output.canonical_disk_bytes().unwrap();
        assert!(bytes.starts_with(A23_PREFIX));
        assert_eq!(
            FrontendOutput::from_canonical_disk_bytes(
                &bytes,
                output.source.source_id,
                &request.input
            )
            .unwrap(),
            output
        );
    }

    #[test]
    fn recovered_algorithm_keeps_bracket_chain_and_nested_equality_in_current_cache() {
        let fixture = PackageFixture::new();
        let text = "definition algorithm carry() -> set do return wrap(seed end; \
                    let a,b,c,d be set; pred Route: a in [c,d] b means a = b; end; \
                    theorem Walk: thesis proof i = j in [l,r] proof \
                    i = k by First .= j by Last; end; end;";
        fixture.write("src/walk.miz", text);
        let request = fixture.request("src/walk.miz");
        let output = frontend_for_fixture(&fixture, MizarParserSeam)
            .run(request.clone(), &InMemorySessionIdAllocator::new())
            .unwrap();
        let end = text.find("end;").unwrap();
        assert_eq!(output.diagnostics.len(), 2, "{:?}", output.diagnostics);
        for (diagnostic, code) in output
            .diagnostics
            .iter()
            .zip(["malformed_term_expression", "missing_semicolon"])
        {
            assert_eq!(diagnostic.code, DiagnosticCode::Syntax(code.into()));
            assert_eq!(
                diagnostic.location,
                DiagnosticLocation::SourceRange(SourceRange {
                    source_id: output.source.source_id,
                    start: end,
                    end: end + 3,
                })
            );
        }
        let bytes = output.canonical_disk_bytes().unwrap();
        let restored = FrontendOutput::from_canonical_disk_bytes(
            &bytes,
            output.source.source_id,
            &request.input,
        )
        .unwrap();
        assert_eq!(restored, output);
        let key = restored.cache_keys.ast.unwrap();
        assert_eq!(
            key.parser_version.version.as_ref(),
            "mizar-parser/surface-ast-v61"
        );
        assert_eq!(
            key.token_stream_hash,
            restored.cache_keys.tokens.stable_hash()
        );
        for version in [54, 55, 56, 57] {
            let mut other = key.clone();
            other.parser_version.version = format!("mizar-parser/surface-ast-v{version}").into();
            assert_ne!(other.stable_hash(), key.stable_hash());
        }
        let ast = restored.ast.unwrap();
        let node = |kind, spelling: &str| {
            ast.node_views()
                .find(|n| *n.kind() == kind && &text[n.range().start..n.range().end] == spelling)
                .unwrap_or_else(|| panic!("missing {kind:?} for {spelling}"))
        };
        use SurfaceNodeKind::{
            ApplicationTerm, CompactStatement, IterativeEqualityStatement, PredicateDefinition,
            ProofBlock,
        };
        node(PredicateDefinition, "pred Route: a in [c,d] b means a = b;");
        node(ApplicationTerm, "[l,r]");
        let host = node(
            CompactStatement,
            "i = j in [l,r] proof i = k by First .= j by Last; end;",
        );
        let proof = node(ProofBlock, "proof i = k by First .= j by Last; end");
        let chain = node(IterativeEqualityStatement, "i = k by First .= j by Last;");
        assert!(host.children().contains(&proof.id()));
        assert!(proof.children().contains(&chain.id()));
    }

    const AC2_NEXT: &str = "definition let b be set; algorithm g(b) -> set do return b; end; end;";

    #[test]
    fn ac2_external_owns_its_terminator_and_preserves_scope() {
        use mizar_lexer::{LexicalBlockKind, ScopeLexView, build_scope_skeleton, scan_raw};
        let fixture = PackageFixture::new();
        let frontend = frontend_for_fixture(&fixture, MizarParserSeam);
        let ids = InMemorySessionIdAllocator::new();
        for declarations in [
            &["algorithm f(a) -> set;"][..],
            &["algorithm f() -> set;"],
            &["terminating algorithm f(a) -> object ensures result = a;"],
            &["algorithm f(a) -> set requires a = a ensures result = a;"],
            &["algorithm f(a) -> set ensures for x being set holds not x in result;"],
            &["algorithm f(a) -> set;", "algorithm h(a) -> set;"],
            &[
                "algorithm f(a) -> set;",
                "algorithm h(a) -> set do return a; end;",
            ],
            &["algorithm f(a) -> set requires a = a ensures result = a do return a; end;"],
        ] {
            for next in [false, true] {
                let first = format!("definition let a be set; {} end;", declarations.join(" "));
                let text = if next {
                    format!("{first} {AC2_NEXT}")
                } else {
                    first.clone()
                };
                fixture.write("src/ac2.miz", &text);
                let request = fixture.request("src/ac2.miz");
                let output = frontend.run(request.clone(), &ids).unwrap();
                assert!(
                    output.diagnostics.is_empty(),
                    "{text}: {:?}",
                    output.diagnostics
                );
                let ast = output.ast.as_ref().unwrap();
                assert!(!ast.nodes().iter().any(|n| n.recovered || matches!(n.kind, SurfaceNodeKind::ErrorRecovery(_))));
                let scope = build_scope_skeleton(&scan_raw(&text).unwrap());
                assert!(scope.diagnostics.is_empty());
                let mut algorithms = ast
                    .nodes()
                    .iter()
                    .filter(|n| n.kind == SurfaceNodeKind::AlgorithmDefinition);
                let mut blocks = scope
                    .blocks
                    .iter()
                    .filter(|b| b.kind == LexicalBlockKind::Algorithm);
                for expected in declarations
                    .iter()
                    .copied()
                    .chain(next.then_some("algorithm g(b) -> set do return b; end;"))
                {
                    let node = algorithms.next().unwrap();
                    let block = blocks.next().unwrap();
                    let body = expected.contains(" do ");
                    assert_eq!(&text[node.range.start..node.range.end], expected);
                    assert_eq!(
                        block.range.start,
                        node.range.start + expected.find("algorithm").unwrap()
                    );
                    assert_eq!(block.range.end, node.range.end - usize::from(body));
                    let semi = ast.node(*node.children.last().unwrap()).unwrap();
                    assert_eq!(
                        (semi.range.start, semi.range.end),
                        (node.range.end - 1, node.range.end)
                    );
                    assert_eq!(
                        node.children
                            .iter()
                            .filter(
                                |id| ast.node(**id).unwrap().kind == SurfaceNodeKind::AlgorithmBody
                            )
                            .count(),
                        usize::from(body)
                    );
                    eprintln!(
                        "{expected} [{},{}) body={body}",
                        node.range.start, node.range.end
                    );
                }
                assert!(algorithms.next().is_none() && blocks.next().is_none());
                let definitions: Vec<_> = ast
                    .nodes()
                    .iter()
                    .filter(|n| n.kind == SurfaceNodeKind::DefinitionBlockItem)
                    .map(|n| &text[n.range.start..n.range.end])
                    .collect();
                assert_eq!(
                    definitions,
                    if next {
                        vec![first.as_str(), AC2_NEXT]
                    } else {
                        vec![first.as_str()]
                    }
                );
                if next {
                    let at = text.find("return b").unwrap();
                    assert!(scope.binding_overrides_symbol("b", at));
                    assert!(!scope.binding_overrides_symbol("a", at));
                    assert!(!scope.binding_overrides_symbol("x", at));
                }
                // Fresh output only. Never load an earlier parser generation here.
                let bytes = output.canonical_disk_bytes().unwrap();
                assert_eq!(
                    FrontendOutput::from_canonical_disk_bytes(
                        &bytes,
                        output.source.source_id,
                        &request.input
                    )
                    .unwrap(),
                    output
                );
                assert_eq!(
                    output
                        .cache_keys
                        .ast
                        .as_ref()
                        .unwrap()
                        .parser_version
                        .version
                        .as_ref(),
                    MIZAR_PARSER_CACHE_KEY_VERSION
                );
            }
        }
    }

    #[test]
    fn ac2_external_rejects_broken_headers_and_bodies_without_losing_next_definition() {
        let fixture = PackageFixture::new();
        let frontend = frontend_for_fixture(&fixture, MizarParserSeam);
        let ids = InMemorySessionIdAllocator::new();
        use mizar_lexer::{ScopeLexView, build_scope_skeleton, scan_raw};
        for tail in [
            "; end;",
            " -> ; end;",
            " -> set end;",
            " -> set ensures ; end;",
            " -> set requires (a = a;) end;",
            " -> set requires (a = a;); end;",
            " -> set ensures a = ; end;",
            " -> set return a; end; end;",
            " -> set do return a; end;",
            " -> set do return a;",
        ] {
            for next in [false, true] {
                let mut text = format!("definition let a be set; algorithm f(a){tail}");
                if next {
                    text.push(' ');
                    text.push_str(AC2_NEXT);
                }
                fixture.write("src/bad_ac2.miz", &text);
                let output = frontend
                    .run(fixture.request("src/bad_ac2.miz"), &ids)
                    .unwrap();
                assert!(!output.diagnostics.is_empty(), "{text}");
                let ast = output.ast.as_ref().expect("recovered definition");
                let items: Vec<_> = ast
                    .nodes()
                    .iter()
                    .filter(|n| n.kind == SurfaceNodeKind::AlgorithmDefinition)
                    .map(|n| &text[n.range.start..n.range.end])
                    .collect();
                eprintln!(
                    "{text} => {items:?}, {} diagnostics",
                    output.diagnostics.len()
                );
                assert_eq!(items.len(), 1 + usize::from(next), "{text}");
                if tail.contains(";)") {
                    assert_eq!(
                        items[0],
                        format!("algorithm f(a){}", tail.strip_suffix(" end;").unwrap())
                    );
                }
                let bodies = ast
                    .nodes()
                    .iter()
                    .filter(|n| n.kind == SurfaceNodeKind::AlgorithmBody)
                    .count();
                assert_eq!(
                    bodies,
                    usize::from(next) + usize::from(tail.contains("return")),
                    "{text}"
                );
                if !tail.contains("return") {
                    assert!(
                        ast.nodes()
                            .iter()
                            .any(|n| matches!(n.kind, SurfaceNodeKind::ErrorRecovery(_))),
                        "{text}"
                    );
                }
                if next {
                    let scope = build_scope_skeleton(&scan_raw(&text).unwrap());
                    let at = text.find("return b").unwrap();
                    assert!(scope.binding_overrides_symbol("b", at), "{text}");
                    assert!(!scope.binding_overrides_symbol("a", at), "{text}");
                    assert_eq!(items[1], "algorithm g(b) -> set do return b; end;");
                    assert!(
                        ast.nodes()
                            .iter()
                            .any(|n| n.kind == SurfaceNodeKind::DefinitionBlockItem
                                && &text[n.range.start..n.range.end] == AC2_NEXT)
                    );
                }
            }
        }
    }

    #[test]
    fn real_parser_frontend_returns_ast_without_diagnostics_for_well_formed_source() {
        let fixture = PackageFixture::new();
        fixture.write("src/real_ok.miz", "definition\nend;\n");
        let frontend = frontend_for_fixture(&fixture, MizarParserSeam);
        let ids = InMemorySessionIdAllocator::new();

        let output = frontend
            .run(fixture.request("src/real_ok.miz"), &ids)
            .expect("well-formed source should run through the real parser frontend");

        assert!(output.ast.is_some());
        assert!(output.diagnostics.is_empty());
    }

    #[test]
    fn same_module_distinguishes_disk_read_buffer_syntax_and_stale_version_stop() {
        let fixture = PackageFixture::new();
        let path = "src/seedbed.miz";
        let saved = "reserve seedling for set;";
        let edit = "reserve seedling for set";
        fixture.write(path, saved);
        let frontend = frontend_for_fixture(&fixture, MizarParserSeam);
        let ids = InMemorySessionIdAllocator::new();
        let disk = frontend.run(fixture.request(path), &ids).unwrap();
        assert_eq!(disk.source.origin, SourceOrigin::Disk);
        assert_eq!(disk.source.file_path, fixture.path(path));
        assert_eq!(disk.source.source_text.as_ref(), saved);
        assert!(disk.ast.is_some());
        assert!(disk.diagnostics.is_empty());

        let uri = format!("file://{}", fixture.path(path).display());
        let current = fixture.open_buffer_request(path, &uri, 7, 7, edit);
        let buffer = frontend.run(current, &ids).unwrap();
        assert_eq!(buffer.source.package_id, disk.source.package_id);
        assert_eq!(buffer.source.module_path, disk.source.module_path);
        assert_eq!(buffer.source.normalized_path, disk.source.normalized_path);
        assert_eq!(
            buffer.source.origin,
            SourceOrigin::OpenBuffer { version: 7 }
        );
        assert_eq!(buffer.source.source_text.as_ref(), edit);
        assert_ne!(buffer.source.source_id, disk.source.source_id);
        assert_eq!(buffer.ast.unwrap().source_id, buffer.source.source_id);
        let [syntax] = buffer.diagnostics.as_slice() else {
            panic!(
                "expected one syntax diagnostic, got {:?}",
                buffer.diagnostics
            );
        };
        assert_eq!(syntax.class, DiagnosticClass::Syntax);
        assert_eq!(
            syntax.code,
            DiagnosticCode::Syntax("missing_semicolon".into())
        );
        assert_eq!(
            syntax.location,
            DiagnosticLocation::SourceRange(SourceRange {
                source_id: buffer.source.source_id,
                start: edit.len(),
                end: edit.len(),
            })
        );

        let stale = fixture.open_buffer_request(path, &uri, 8, 7, edit);
        let mut phases = Vec::new();
        let error = frontend
            .run_observed(stale, &ids, Some(&mut |phase, _| phases.push(phase)))
            .unwrap_err();
        assert_eq!(phases, ["source_load"]);
        let FrontendError::SourceLoad { source, diagnostic } = error else {
            panic!("expected the version check to stop loading");
        };
        assert_eq!(
            *source,
            SourceLoadError::StaleLspDocumentVersion {
                expected: 8,
                actual: 7,
            }
        );
        assert_eq!(diagnostic.class, DiagnosticClass::SourceLoad);
        assert_eq!(
            diagnostic.location,
            DiagnosticLocation::SourceLoad(SourceLoadLocation::OpenBuffer { uri })
        );
    }

    #[test]
    fn loaded_frontend_preserves_full_output_after_source_file_is_deleted() {
        let fixture = PackageFixture::new();
        let frontend = frontend_for_fixture(&fixture, MizarParserSeam);
        let ids = InMemorySessionIdAllocator::new();
        for (text, recovered) in [
            ("\u{feff}definition\r\nend;\r\n", false),
            ("definition\n", true),
        ] {
            fixture.write("src/loaded.miz", text);
            let request = fixture.request("src/loaded.miz");
            let expected = frontend.run(request.clone(), &ids).unwrap();
            assert!(expected.ast.is_some());
            assert_eq!(!expected.diagnostics.is_empty(), recovered);
            fs::remove_file(fixture.path("src/loaded.miz")).unwrap();
            let actual = frontend.run_loaded(expected.source.clone()).unwrap();
            assert_eq!(actual, expected);
            assert!(matches!(
                frontend.run(request, &ids),
                Err(FrontendError::SourceLoad { .. })
            ));
        }
    }

    #[test]
    fn loaded_frontend_preserves_provider_and_span_failures() {
        let fixture = PackageFixture::new();
        fixture.write("src/loaded_failures.miz", "definition\nend;\n");
        let ids = InMemorySessionIdAllocator::new();
        let source = FrontendSourceLoader::new(DiskSourceLoader::new(fixture.root()))
            .load_source_unit(fixture.request("src/loaded_failures.miz"), &ids)
            .unwrap();
        let failing =
            frontend_for_fixture_with_provider(&fixture, FailingProvider, MizarParserSeam);
        assert!(matches!(
            failing.run_loaded(source.clone()),
            Err(FrontendError::LexicalEnvironment {
                source: crate::lexical_env::FrontendLexicalEnvironmentError::ProviderUnavailable { .. }
            })
        ));
        let mut invalid = source;
        invalid.line_map = LineMap::new(ids.next_source_id(snapshot_id(1)).unwrap(), "");
        let frontend = frontend_for_fixture(&fixture, MizarParserSeam);
        assert!(matches!(
            frontend.run_loaded(invalid),
            Err(FrontendError::SpanBridge {
                source: SpanBridgeError::SourceMap {
                    source: SourceMapError::UnknownSourceId { .. }
                }
            })
        ));
    }

    #[test]
    fn real_parser_frontend_accepts_parameterized_attribute_declaration_and_use() {
        let fixture = PackageFixture::new();
        fixture.write(
            "src/parameterized_attr.miz",
            concat!(
                "definition\n",
                "  let x be set;\n",
                "  attr RankedDef: x is 2-ranked means thesis;\n",
                "end;\n\n",
                "reserve y for ranked(2) set;\n",
            ),
        );
        let frontend = frontend_for_fixture(&fixture, MizarParserSeam);
        let ids = InMemorySessionIdAllocator::new();

        let output = frontend
            .run(fixture.request("src/parameterized_attr.miz"), &ids)
            .expect("parameterized attribute source should run through the real parser frontend");

        let ast = output
            .ast
            .as_ref()
            .expect("real parser frontend should return an AST");
        assert!(output.diagnostics.is_empty(), "{:#?}", output.diagnostics);
        assert!(output.tokens.tokens().windows(3).any(|window| {
            window[0].kind == TokenKind::Numeral
                && window[0].text.as_ref() == "2"
                && window[1].kind == TokenKind::ReservedSymbol
                && window[1].text.as_ref() == "-"
                && window[2].kind == TokenKind::UserSymbol
                && window[2].text.as_ref() == "ranked"
        }));
        assert_eq!(
            ast.nodes()
                .iter()
                .filter(|node| matches!(node.kind, SurfaceNodeKind::ParameterPrefix))
                .count(),
            1
        );
        let attribute_refs = ast
            .nodes()
            .iter()
            .filter(|node| matches!(node.kind, SurfaceNodeKind::AttributeRef))
            .collect::<Vec<_>>();
        assert_eq!(attribute_refs.len(), 1);
        assert!(
            attribute_refs[0].children.iter().any(|id| {
                matches!(ast.node(*id).unwrap().kind, SurfaceNodeKind::TermExpression)
            })
        );
    }

    #[test]
    fn real_parser_frontend_accepts_annotation_string_arguments_from_source() {
        let fixture = PackageFixture::new();
        fixture.write("src/annotation_string.miz", "@[label(\"α::β\")]\n");
        let frontend = frontend_for_fixture(&fixture, MizarParserSeam);
        let ids = InMemorySessionIdAllocator::new();

        let output = frontend
            .run(fixture.request("src/annotation_string.miz"), &ids)
            .expect("annotation string source should run through the real parser frontend");

        assert!(output.ast.is_some());
        assert!(output.diagnostics.is_empty());
        assert!(output.tokens.tokens().iter().any(
            |token| token.kind == TokenKind::StringLiteral && token.text.as_ref() == "\"α::β\""
        ));
        assert_eq!(
            output.cache_keys.tokens.parser_lexing_plan.contexts.len(),
            1
        );
        assert_eq!(
            output.cache_keys.tokens.parser_lexing_plan.contexts[0]
                .context
                .mode(),
            ParserLexMode::StringRequired
        );
    }

    #[test]
    fn orchestration_maps_local_operator_activation_and_current_module() {
        let fixture = PackageFixture::new();
        let text = concat!(
            "func Plus: +(x, y) -> set; :: comment before operator\n",
            "infix_operator(\"+\", left, 80); :: comment before use\n",
            "a + b;\n"
        );
        fixture.write("src/operators/local_ops.miz", text);
        let parser = RecordingParserSeam::default();
        let recorded_inputs = Arc::clone(&parser.inputs);
        let frontend = frontend_for_fixture(&fixture, parser);
        let ids = InMemorySessionIdAllocator::new();

        let output = frontend
            .run(fixture.request("src/operators/local_ops.miz"), &ids)
            .expect("source with local operator declaration should run");

        let local_declarations = output.tokens.local_declarations();
        let local_functor = local_declarations
            .user_symbols
            .iter()
            .find(|declaration| declaration.spelling == "+")
            .expect("local functor declaration should be collected");
        assert_eq!(local_functor.source_module.as_str(), "operators.local_ops");
        assert_eq!(
            local_functor.symbol_id.as_str(),
            "operators.local_ops#local:0:+"
        );
        let local_operator = local_declarations
            .operator_declarations
            .iter()
            .find(|declaration| declaration.spelling == "+")
            .expect("local operator declaration should be collected");
        assert_eq!(local_operator.source_module.as_str(), "operators.local_ops");

        let captured = recorded_inputs.lock().unwrap();
        assert_eq!(captured.len(), 1);
        let parser_inputs = &captured[0];
        assert_eq!(parser_inputs.operator_fixity.entries.len(), 1);
        let entry = &parser_inputs.operator_fixity.entries[0];
        assert_eq!(entry.spelling.as_ref(), "+");
        assert_eq!(
            entry.fixity,
            OperatorFixity::Infix(OperatorAssociativity::Left)
        );
        assert_eq!(entry.precedence, 80);
        assert_eq!(entry.active_from, nth_index(text, ";", 1) + 1);
        assert!(
            entry.active_from > local_operator.activation_start,
            "removed comments before the operator declaration should make parser source offsets exceed lexer lexical offsets"
        );
        assert_eq!(
            output
                .cache_keys
                .ast
                .as_ref()
                .expect("recording parser returns an AST")
                .parser_inputs_hash,
            parser_inputs_hash(parser_inputs)
        );
    }

    #[test]
    fn step5a6_exact_g6_sources_parse_clean_through_frontend() {
        const DEPENDENT_MODE: &str = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/miz/pass/modes/",
            "pass_type_elaboration_mode_dependent_of_params_001.miz"
        ));
        const DEPENDENT_RETURN: &str = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/miz/pass/functors/",
            "pass_type_elaboration_func_dependent_return_type_001.miz"
        ));
        let fixture = PackageFixture::new();
        let frontend = frontend_for_fixture(&fixture, MizarParserSeam);

        for (relative, source) in [
            ("src/dependent_mode.miz", DEPENDENT_MODE),
            ("src/dependent_return.miz", DEPENDENT_RETURN),
        ] {
            fixture.write(relative, source);
            let output = frontend
                .run(
                    fixture.request(relative),
                    &InMemorySessionIdAllocator::new(),
                )
                .expect("the exact G6 source should run through the frontend");
            let replay = frontend
                .run(
                    fixture.request(relative),
                    &InMemorySessionIdAllocator::new(),
                )
                .expect("the exact G6 source should replay through the frontend");

            assert!(
                output.diagnostics.is_empty(),
                "the exact G6 source {relative} should parse clean: {:#?}",
                output.diagnostics
            );
            assert!(
                output.ast.is_some(),
                "the exact G6 source should keep an AST"
            );
            let parser_version = output
                .cache_keys
                .ast
                .as_ref()
                .expect("the exact G6 AST should have a cache key")
                .parser_version
                .version
                .as_ref();
            assert_eq!(parser_version, MIZAR_PARSER_CACHE_KEY_VERSION);
            assert_eq!(parser_version, "mizar-parser/surface-ast-v61");
            assert_ne!(
                parser_version, "mizar-parser/surface-ast-v5",
                "the corrected G6 AST must not reuse the historical v5 namespace"
            );
            assert_eq!(output.ast, replay.ast);
            assert_eq!(output.diagnostics, replay.diagnostics);
            assert_eq!(output.cache_keys, replay.cache_keys);
        }
    }

    #[test]
    fn step5a8_empty_justifications_parse_clean_and_replay_with_parser_v7_cache_key() {
        const EMPTY_JUSTIFICATIONS: &str =
            "definition\n  mode EmptySethood: Bare is set;\n  sethood;\nend;\n";

        let fixture = PackageFixture::new();
        fixture.write("src/empty_justifications.miz", EMPTY_JUSTIFICATIONS);
        let frontend = frontend_for_fixture(&fixture, MizarParserSeam);
        let ids = InMemorySessionIdAllocator::new();

        let output = frontend
            .run(fixture.request("src/empty_justifications.miz"), &ids)
            .expect("the legal omitted-justification source should run through the frontend");
        let replay = frontend
            .run(
                fixture.request("src/empty_justifications.miz"),
                &InMemorySessionIdAllocator::new(),
            )
            .expect("the legal omitted-justification source should replay through the frontend");

        assert!(output.diagnostics.is_empty(), "{:#?}", output.diagnostics);
        let ast = output
            .ast
            .as_ref()
            .expect("the legal omitted-justification source should retain an AST");
        assert!(ast.nodes().iter().all(|node| {
            !matches!(
                node.kind,
                SurfaceNodeKind::JustificationClause | SurfaceNodeKind::ErrorRecovery(_)
            )
        }));
        assert_eq!(
            output
                .cache_keys
                .ast
                .as_ref()
                .expect("the parsed source should have an AST cache key")
                .parser_version
                .version
                .as_ref(),
            MIZAR_PARSER_CACHE_KEY_VERSION
        );
        assert_eq!(
            MIZAR_PARSER_CACHE_KEY_VERSION, "mizar-parser/surface-ast-v61",
            "legal omitted justifications must not reuse the historical v6 namespace"
        );
        assert_eq!(output.ast, replay.ast);
        assert_eq!(output.diagnostics, replay.diagnostics);
        assert_eq!(output.cache_keys, replay.cache_keys);
    }

    #[test]
    fn step5a7_exact_g9_sources_parse_clean_through_frontend() {
        const DUPLICATE_PREDICATE: &str = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/miz/fail/predicates/",
            "fail_type_elaboration_pred_duplicate_same_signature_001.miz"
        ));
        const SYNONYM_LOCI_MISMATCH: &str = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/miz/fail/resolve/",
            "fail_type_elaboration_synonym_loci_mismatch_001.miz"
        ));
        const REDEFINED_PREDICATE: &str = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/miz/pass/predicates/",
            "pass_type_elaboration_pred_redefine_narrower_loci_001.miz"
        ));
        let fixture = PackageFixture::new();
        let frontend = frontend_for_fixture(&fixture, MizarParserSeam);

        for (relative, source, active_spelling) in [
            (
                "src/duplicate_predicate.miz",
                DUPLICATE_PREDICATE,
                "duppred",
            ),
            ("src/synonym_loci.miz", SYNONYM_LOCI_MISMATCH, "synbase2"),
            ("src/redefined_predicate.miz", REDEFINED_PREDICATE, "eqv"),
        ] {
            fixture.write(relative, source);
            let output = frontend
                .run(
                    fixture.request(relative),
                    &InMemorySessionIdAllocator::new(),
                )
                .expect("the exact G9 source should run through the frontend");
            let replay = frontend
                .run(
                    fixture.request(relative),
                    &InMemorySessionIdAllocator::new(),
                )
                .expect("the exact G9 source should replay through the frontend");

            assert!(
                output.diagnostics.is_empty(),
                "the exact G9 source {relative} should parse clean: {:#?}",
                output.diagnostics
            );
            assert!(
                output.ast.is_some(),
                "the exact G9 source should keep an AST"
            );
            let spelling_tokens = output
                .tokens
                .tokens()
                .iter()
                .filter(|token| token.text.as_ref() == active_spelling)
                .collect::<Vec<_>>();
            assert_eq!(
                spelling_tokens.len(),
                2,
                "the G9 spelling should occur once at declaration and once while active"
            );
            assert_eq!(spelling_tokens[0].kind, TokenKind::Identifier);
            assert_eq!(spelling_tokens[1].kind, TokenKind::UserSymbol);
            assert_eq!(
                output
                    .cache_keys
                    .ast
                    .as_ref()
                    .expect("the exact G9 AST should have a cache key")
                    .parser_version
                    .version
                    .as_ref(),
                "mizar-parser/surface-ast-v61"
            );
            assert_eq!(output.ast, replay.ast);
            assert_eq!(output.diagnostics, replay.diagnostics);
            assert_eq!(output.cache_keys, replay.cache_keys);
        }
    }

    #[test]
    fn real_parser_frontend_merges_nested_missing_end_and_uses_parser_v7_cache_key() {
        let fixture = PackageFixture::new();
        fixture.write(
            "src/nested_missing_end.miz",
            "definition\nalgorithm\nend;\n",
        );
        let frontend = frontend_for_fixture(&fixture, MizarParserSeam);
        let ids = InMemorySessionIdAllocator::new();

        let output = frontend
            .run(fixture.request("src/nested_missing_end.miz"), &ids)
            .expect("nested missing end should recover through the real parser frontend");

        assert!(output.ast.is_some());
        let syntax = output
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.class == DiagnosticClass::Syntax)
            .expect("nested missing end should be merged as a syntax diagnostic");
        assert!(matches!(
            &syntax.code,
            DiagnosticCode::Syntax(code) if code.as_ref() == "missing_end"
        ));
        assert_eq!(
            syntax.recovery_note.as_deref(),
            Some("insert `end` before this synchronization point")
        );
        assert_eq!(
            output
                .cache_keys
                .ast
                .as_ref()
                .expect("recovered AST should have an AST cache key")
                .parser_version
                .version
                .as_ref(),
            MIZAR_PARSER_CACHE_KEY_VERSION
        );
        assert_eq!(
            MIZAR_PARSER_CACHE_KEY_VERSION, "mizar-parser/surface-ast-v61",
            "Step 5A.6 parser output semantics must not reuse the v5 AST cache namespace"
        );
    }

    #[test]
    fn task277p1_template_typehead_changes_ast_cache_namespace() {
        const TEMPLATE_FRAENKEL_SOURCE: &str = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/miz/fail/templates/fail_template_fraenkel_over_type_param_001.miz"
        ));
        const UNCHANGED_CONTROL: &str = "definition\nend;\n";

        assert_eq!(TEMPLATE_FRAENKEL_SOURCE.len(), 701);

        let fixture = PackageFixture::new();
        fixture.write("src/template_fraenkel.miz", TEMPLATE_FRAENKEL_SOURCE);
        fixture.write("src/unchanged_control.miz", UNCHANGED_CONTROL);
        let frontend = frontend_for_fixture(&fixture, MizarParserSeam);

        let target = frontend
            .run(
                fixture.request("src/template_fraenkel.miz"),
                &InMemorySessionIdAllocator::new(),
            )
            .expect("the frozen template Fraenkel source should run through the frontend");
        let target_replay = frontend
            .run(
                fixture.request("src/template_fraenkel.miz"),
                &InMemorySessionIdAllocator::new(),
            )
            .expect("the frozen template Fraenkel source should replay through the frontend");

        assert!(target.diagnostics.is_empty(), "{:#?}", target.diagnostics);
        let target_ast = target
            .ast
            .as_ref()
            .expect("the frozen template Fraenkel source should return a complete AST");
        assert_eq!(target_ast.nodes().len(), 57);
        assert_eq!(target_ast.root().map(|root| root.index()), Some(56));
        assert!(
            target_ast.nodes().iter().all(|node| {
                !node.recovered && !matches!(node.kind, SurfaceNodeKind::ErrorRecovery(_))
            }),
            "the complete target AST must not contain recovery nodes"
        );
        for (kind, start, end) in [
            (SurfaceNodeKind::TypeExpression, 678, 679),
            (SurfaceNodeKind::TypeHead, 678, 679),
            (SurfaceNodeKind::ComprehensionVariableSegment, 673, 679),
            (SurfaceNodeKind::FormulaExpression, 682, 692),
            (SurfaceNodeKind::SetComprehension, 663, 694),
            (SurfaceNodeKind::FunctorDefinition, 623, 695),
            (SurfaceNodeKind::DefinitionBlockItem, 593, 700),
        ] {
            assert_eq!(
                target_ast
                    .nodes()
                    .iter()
                    .filter(|node| {
                        node.kind == kind && node.range.start == start && node.range.end == end
                    })
                    .count(),
                1,
                "expected exactly one {kind:?} at {start}..{end}"
            );
        }
        assert_eq!(
            target
                .cache_keys
                .ast
                .as_ref()
                .expect("the complete target AST should have a cache key")
                .parser_version
                .version
                .as_ref(),
            "mizar-parser/surface-ast-v61"
        );
        assert_eq!(target.ast, target_replay.ast);
        assert_eq!(target.diagnostics, target_replay.diagnostics);
        assert_eq!(target.cache_keys, target_replay.cache_keys);

        let control = frontend
            .run(
                fixture.request("src/unchanged_control.miz"),
                &InMemorySessionIdAllocator::new(),
            )
            .expect("the unchanged control should run through the frontend");
        let control_replay = frontend
            .run(
                fixture.request("src/unchanged_control.miz"),
                &InMemorySessionIdAllocator::new(),
            )
            .expect("the unchanged control should replay through the frontend");
        let control_ast = control
            .ast
            .as_ref()
            .expect("the unchanged control should retain its complete AST");
        assert!(control.diagnostics.is_empty());
        assert_eq!(control_ast.nodes().len(), 7);
        assert_eq!(control_ast.root().map(|root| root.index()), Some(6));
        assert_eq!(control_ast.token_texts(), vec!["definition", "end", ";"]);
        for kind in [
            SurfaceNodeKind::DefinitionBlockItem,
            SurfaceNodeKind::ItemList,
            SurfaceNodeKind::CompilationUnit,
            SurfaceNodeKind::Root,
        ] {
            assert_eq!(
                control_ast
                    .nodes()
                    .iter()
                    .filter(|node| {
                        node.kind == kind && node.range.start == 0 && node.range.end == 15
                    })
                    .count(),
                1,
                "the unchanged control should retain one {kind:?} at 0..15"
            );
        }
        assert!(
            control_ast.nodes().iter().all(|node| {
                !node.recovered && !matches!(node.kind, SurfaceNodeKind::ErrorRecovery(_))
            }),
            "the unchanged control must remain recovery-free"
        );
        assert_eq!(
            control
                .cache_keys
                .ast
                .as_ref()
                .expect("the unchanged control should have a cache key")
                .parser_version
                .version
                .as_ref(),
            "mizar-parser/surface-ast-v61"
        );
        assert_eq!(control.ast, control_replay.ast);
        assert_eq!(control.diagnostics, control_replay.diagnostics);
        assert_eq!(control.cache_keys, control_replay.cache_keys);
        assert_ne!(target.cache_keys.ast, control.cache_keys.ast);
    }

    #[test]
    fn repeated_frontend_runs_preserve_diagnostic_order() {
        let fixture = PackageFixture::new();
        fixture.write("src/repeated.miz", full_merge_fixture_text());
        let frontend = frontend_for_fixture(&fixture, MizarParserSeam);

        let first = frontend
            .run(
                fixture.request("src/repeated.miz"),
                &InMemorySessionIdAllocator::new(),
            )
            .unwrap()
            .diagnostics;
        let second = frontend
            .run(
                fixture.request("src/repeated.miz"),
                &InMemorySessionIdAllocator::new(),
            )
            .unwrap()
            .diagnostics;

        assert_eq!(first, second);
    }

    #[test]
    fn diagnostic_sort_is_total_for_same_class_start_and_code() {
        let source_id = source_id();
        let primary = SourceRange {
            source_id,
            start: 4,
            end: 5,
        };
        let secondary = SourceAnchor::Range(SourceRange {
            source_id,
            start: 0,
            end: 1,
        });
        let first = diagnostic(primary, "same", Vec::new(), None);
        let second = diagnostic(primary, "same", vec![secondary], None);
        let third = diagnostic(primary, "same", Vec::new(), Some("recover"));
        let fourth = diagnostic(primary, "zzz", Vec::new(), None);

        let sorted_once = sort_collected_diagnostics(vec![
            collected(fourth.clone(), 0),
            collected(third.clone(), 0),
            collected(second.clone(), 0),
            collected(first.clone(), 1),
        ]);
        let sorted_twice = sort_collected_diagnostics(vec![
            collected(second, 0),
            collected(first, 1),
            collected(fourth, 0),
            collected(third, 0),
        ]);

        let key = |diagnostic: &FrontendDiagnostic| {
            (
                diagnostic.message.to_string(),
                diagnostic.secondary.len(),
                diagnostic.recovery_note.clone(),
            )
        };
        assert_eq!(
            sorted_once.iter().map(key).collect::<Vec<_>>(),
            vec![
                ("same".to_owned(), 0, None),
                ("same".to_owned(), 0, Some("recover".to_owned())),
                ("same".to_owned(), 1, None),
                ("zzz".to_owned(), 0, None),
            ]
        );
        assert_eq!(
            sorted_once.iter().map(key).collect::<Vec<_>>(),
            sorted_twice.iter().map(key).collect::<Vec<_>>()
        );
        assert_eq!(
            compare_collected_diagnostics(
                &collected(diagnostic(primary, "same", Vec::new(), None), 0),
                &collected(diagnostic(primary, "same", Vec::new(), None), 1),
            ),
            std::cmp::Ordering::Less,
            "identical diagnostics should fall back to phase-local emission ordinal"
        );
    }

    #[test]
    fn reserved_frontend_diagnostic_surfaces_have_stable_local_policy() {
        let fixture = PackageFixture::new();
        fixture.write("src/reserved_surface.miz", "definition\nend;\n");
        let normalized_path =
            normalize_path(fixture.root(), &fixture.path("src/reserved_surface.miz")).unwrap();
        let source_id = source_id();
        let primary = SourceRange {
            source_id,
            start: 0,
            end: 0,
        };
        let lexing = super::frontend_lexing_diagnostic(&LexingDiagnostic {
            kind: LexingDiagnosticKind::Lexer(LexDiagnosticCode::NoValidTokenCandidate),
            message: Arc::from("future lexer payload"),
            primary,
            secondary: Vec::new(),
            payload: LexingDiagnosticPayload::UnsupportedLexerPayload,
        });
        assert_eq!(lexing.class, DiagnosticClass::Tokenization);
        assert_eq!(
            lexing.recovery_note, None,
            "fallback payloads must not invent recovery advice"
        );

        let normalized = source_load_reserved_diagnostic(
            "normalized",
            SourceLoadLocation::NormalizedPath {
                path: normalized_path,
            },
        );
        let unknown = source_load_reserved_diagnostic("unknown", SourceLoadLocation::Unknown);
        let annotation = FrontendDiagnostic {
            code: DiagnosticCode::Syntax(Arc::from("annotation_reserved")),
            message: Arc::from("annotation"),
            class: DiagnosticClass::AnnotationSyntax,
            location: DiagnosticLocation::SourceRange(primary),
            secondary: Vec::new(),
            recovery_note: None,
            export_semicolon_insertion: None,
        };

        let sorted = sort_collected_diagnostics(vec![
            collected(annotation, 0),
            collected(unknown, 0),
            collected(normalized, 0),
        ]);

        assert_eq!(
            sorted
                .iter()
                .map(|diagnostic| diagnostic.message.as_ref())
                .collect::<Vec<_>>(),
            vec!["normalized", "unknown", "annotation"]
        );
    }

    #[test]
    fn source_load_error_uses_file_level_location() {
        let fixture = PackageFixture::new();
        let frontend = frontend_for_fixture(&fixture, StubParserSeam);
        let ids = InMemorySessionIdAllocator::new();

        let error = frontend
            .run(fixture.request("src/missing.miz"), &ids)
            .expect_err("missing disk source should be a FrontendError");

        let FrontendError::SourceLoad { diagnostic, .. } = error else {
            panic!("expected source-load error");
        };
        assert_eq!(diagnostic.class, DiagnosticClass::SourceLoad);
        assert_eq!(diagnostic.code, DiagnosticCode::SourceLoad);
        assert!(matches!(
            &diagnostic.location,
            DiagnosticLocation::SourceLoad(SourceLoadLocation::Path { .. })
        ));
    }

    #[test]
    fn source_load_error_for_open_buffer_keeps_non_range_location() {
        let fixture = PackageFixture::new();
        fixture.write("src/open_buffer.miz", "definition\nend;\n");
        let frontend = frontend_for_fixture(&fixture, StubParserSeam);
        let ids = InMemorySessionIdAllocator::new();
        let request = fixture.open_buffer_request(
            "src/open_buffer.miz",
            "file:///fixture/src/open_buffer.miz",
            2,
            1,
            "definition\nend;\n",
        );

        let error = frontend
            .run(request, &ids)
            .expect_err("stale open buffer should be a FrontendError");

        let FrontendError::SourceLoad { source, diagnostic } = error else {
            panic!("expected source-load error");
        };
        assert!(matches!(
            source.as_ref(),
            SourceLoadError::StaleLspDocumentVersion {
                expected: 2,
                actual: 1,
            }
        ));
        assert_eq!(diagnostic.class, DiagnosticClass::SourceLoad);
        assert!(matches!(
            &diagnostic.location,
            DiagnosticLocation::SourceLoad(SourceLoadLocation::OpenBuffer { uri })
                if uri == "file:///fixture/src/open_buffer.miz"
        ));
        assert!(
            !matches!(diagnostic.location, DiagnosticLocation::SourceRange(_)),
            "source-load diagnostics must not fabricate a zero-length SourceRange"
        );
    }

    #[test]
    fn source_load_error_for_generated_source_keeps_anchor_location() {
        let fixture = PackageFixture::new();
        let anchor = SourceAnchor::Range(SourceRange {
            source_id: source_id(),
            start: 1,
            end: 4,
        });
        let module_path = ModulePath::new("generated.failure");
        let frontend = Frontend::new(
            ErrorSourceLoader {
                error: SourceLoadError::GeneratedSourceWithoutMetadata {
                    module_path: module_path.clone(),
                },
            },
            EmptyProvider,
            StubParserSeam,
        );
        let ids = InMemorySessionIdAllocator::new();

        let error = frontend
            .run(
                fixture.generated_request(
                    "src/generated_failure.miz",
                    module_path,
                    "generated text",
                    Some(anchor.clone()),
                ),
                &ids,
            )
            .expect_err("generated load failure should be a FrontendError");

        let FrontendError::SourceLoad { diagnostic, .. } = error else {
            panic!("expected source-load error");
        };
        assert_eq!(diagnostic.code, DiagnosticCode::SourceLoad);
        assert_eq!(diagnostic.class, DiagnosticClass::SourceLoad);
        assert!(matches!(
            &diagnostic.location,
            DiagnosticLocation::SourceLoad(SourceLoadLocation::Generated {
                anchor: Some(returned_anchor),
            }) if returned_anchor == &anchor
        ));
        assert!(
            !matches!(diagnostic.location, DiagnosticLocation::SourceRange(_)),
            "generated source-load diagnostics must not fabricate a SourceRange"
        );
    }

    #[test]
    fn span_bridge_registration_hard_failure_returns_frontend_error() {
        let fixture = PackageFixture::new();
        fixture.write("src/span_bridge_registration.miz", "definition\nend;\n");
        let frontend = Frontend::new(
            BrokenSourceLoader::new(BrokenLineMapMode::WrongSourceId),
            EmptyProvider,
            StubParserSeam,
        );
        let ids = InMemorySessionIdAllocator::new();

        let error = frontend
            .run(fixture.request("src/span_bridge_registration.miz"), &ids)
            .expect_err("broken source registration should be a FrontendError");

        let FrontendError::SpanBridge { source } = error else {
            panic!("expected span-bridge error");
        };
        assert!(matches!(
            source,
            SpanBridgeError::SourceMap {
                source: SourceMapError::UnknownSourceId { .. },
            }
        ));
    }

    #[test]
    fn span_bridge_preprocess_hard_failure_returns_frontend_error() {
        let fixture = PackageFixture::new();
        fixture.write("src/span_bridge_preprocess.miz", "definition\nend;\n");
        let frontend = Frontend::new(
            BrokenSourceLoader::new(BrokenLineMapMode::WrongText),
            EmptyProvider,
            StubParserSeam,
        );
        let ids = InMemorySessionIdAllocator::new();

        let error = frontend
            .run(fixture.request("src/span_bridge_preprocess.miz"), &ids)
            .expect_err("broken preprocess mapping should be a FrontendError");

        let FrontendError::SpanBridge { source } = error else {
            panic!("expected span-bridge error");
        };
        assert!(matches!(
            source,
            SpanBridgeError::SourceMap {
                source: SourceMapError::RangeOutsideSourceText { .. },
            }
        ));
    }

    #[test]
    fn span_bridge_lexing_hard_failure_returns_frontend_error() {
        let fixture = PackageFixture::new();
        fixture.write("src/span_bridge_lexing.miz", "a b");
        let frontend = Frontend::new(
            BrokenSourceLoader::new(BrokenLineMapMode::LexingTokenBoundary),
            EmptyProvider,
            StubParserSeam,
        );
        let ids = InMemorySessionIdAllocator::new();

        let error = frontend
            .run(fixture.request("src/span_bridge_lexing.miz"), &ids)
            .expect_err("broken lexing span mapping should be a FrontendError");

        let FrontendError::SpanBridge { source } = error else {
            panic!("expected span-bridge error");
        };
        assert!(matches!(
            source,
            SpanBridgeError::SourceMap {
                source: SourceMapError::OffsetNotUtf8Boundary { offset: 2, .. },
            }
        ));
    }

    #[test]
    fn lexical_environment_hard_failure_returns_frontend_error() {
        let fixture = PackageFixture::new();
        fixture.write(
            "src/lexical_environment_hard_failure.miz",
            "definition\nend;\n",
        );
        let frontend =
            frontend_for_fixture_with_provider(&fixture, FailingProvider, StubParserSeam);
        let ids = InMemorySessionIdAllocator::new();

        let error = frontend
            .run(
                fixture.request("src/lexical_environment_hard_failure.miz"),
                &ids,
            )
            .expect_err("provider hard failure should be a FrontendError");

        let FrontendError::LexicalEnvironment { source } = error else {
            panic!("expected lexical-environment error");
        };
        assert_eq!(
            source,
            crate::lexical_env::FrontendLexicalEnvironmentError::ProviderUnavailable {
                message: "fixture provider unavailable".to_owned(),
            }
        );
    }

    #[test]
    fn none_ast_parser_seam_preserves_earlier_diagnostics() {
        let fixture = PackageFixture::new();
        fixture.write("src/none_ast_recovered.miz", full_merge_fixture_text());
        let frontend =
            frontend_for_fixture_with_provider(&fixture, DiagnosticProvider, NoneAstParserSeam);
        let ids = InMemorySessionIdAllocator::new();

        let output = frontend
            .run(fixture.request("src/none_ast_recovered.miz"), &ids)
            .expect("recoverable diagnostics should remain in FrontendOutput");

        assert!(output.ast.is_none());
        assert_eq!(
            consecutive_classes(&output.diagnostics),
            vec![
                DiagnosticClass::ImportPrescan,
                DiagnosticClass::LexicalEnvironment,
                DiagnosticClass::ScopeSkeleton,
                DiagnosticClass::Tokenization,
                DiagnosticClass::Syntax,
            ]
        );
        assert!(
            output
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.class == DiagnosticClass::ImportPrescan),
            "pre-parser diagnostics should be preserved when the parser returns ast = None"
        );
        assert!(
            output
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.class == DiagnosticClass::Syntax),
            "test seam should still contribute syntax diagnostics"
        );
    }

    #[test]
    fn merged_range_backed_diagnostics_have_valid_session_ranges() {
        let fixture = PackageFixture::new();
        fixture.write("src/range_backed.miz", full_merge_fixture_text());
        let frontend =
            frontend_for_fixture_with_provider(&fixture, DiagnosticProvider, MizarParserSeam);
        let ids = InMemorySessionIdAllocator::new();

        let output = frontend
            .run(fixture.request("src/range_backed.miz"), &ids)
            .expect("recoverable diagnostics should stay in FrontendOutput");

        assert!(!output.diagnostics.is_empty());
        assert!(
            output.diagnostics.iter().all(|diagnostic| matches!(
                diagnostic.location,
                DiagnosticLocation::SourceRange(_)
            )),
            "returned phase diagnostics should be range-backed"
        );
        assert!(
            output
                .diagnostics
                .iter()
                .any(|diagnostic| !diagnostic.secondary.is_empty()),
            "fixture should exercise secondary range validation"
        );
        for diagnostic in &output.diagnostics {
            let DiagnosticLocation::SourceRange(primary) = diagnostic.location else {
                unreachable!("asserted above");
            };
            assert_valid_source_range(&output.source, primary);
            for anchor in &diagnostic.secondary {
                assert_valid_source_anchor(&output.source, anchor);
            }
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct EmptyProvider;

    impl LexicalSummaryProvider for EmptyProvider {
        fn resolve_imports(
            &self,
            _request: &LexicalEnvironmentRequest<'_>,
        ) -> Result<ResolvedImports, crate::lexical_env::FrontendLexicalEnvironmentError> {
            Ok(ResolvedImports {
                imports: Vec::new(),
                summaries: Vec::new(),
                diagnostics: Vec::new(),
            })
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct DiagnosticProvider;

    impl LexicalSummaryProvider for DiagnosticProvider {
        fn resolve_imports(
            &self,
            request: &LexicalEnvironmentRequest<'_>,
        ) -> Result<ResolvedImports, crate::lexical_env::FrontendLexicalEnvironmentError> {
            Ok(ResolvedImports {
                imports: Vec::new(),
                summaries: Vec::new(),
                diagnostics: vec![LexicalEnvironmentDiagnostic {
                    code: LexicalEnvironmentDiagnosticCode::UnresolvedImport,
                    message: Arc::<str>::from("fixture lexical environment diagnostic"),
                    primary: SourceRange {
                        source_id: request.source_id,
                        start: 0,
                        end: 0,
                    },
                    secondary: Vec::new(),
                    import_ordinal: None,
                    module_id: None,
                }],
            })
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct FailingProvider;

    impl LexicalSummaryProvider for FailingProvider {
        fn resolve_imports(
            &self,
            _request: &LexicalEnvironmentRequest<'_>,
        ) -> Result<ResolvedImports, crate::lexical_env::FrontendLexicalEnvironmentError> {
            Err(
                crate::lexical_env::FrontendLexicalEnvironmentError::ProviderUnavailable {
                    message: "fixture provider unavailable".to_owned(),
                },
            )
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct NoneAstParserSeam;

    impl ParserSeam for NoneAstParserSeam {
        type Ast = ();
        type Diagnostic = SyntaxDiagnostic;

        fn parse(&self, request: ParseRequest<'_>) -> ParseOutput<Self::Ast, Self::Diagnostic> {
            let primary = request
                .tokens
                .tokens
                .first()
                .map(|token| token.span)
                .unwrap_or(SourceRange {
                    source_id: request.tokens.source_id,
                    start: 0,
                    end: 0,
                });
            ParseOutput::new(
                None,
                vec![
                    SyntaxDiagnostic::new(
                        SyntaxDiagnosticCode::UnrecoverableInput,
                        "fixture parser could not recover an AST",
                        primary,
                    )
                    .with_recovery_note("fixture parser stopped after preserving diagnostics"),
                ],
            )
        }
    }

    #[derive(Debug, Clone, Default)]
    struct RecordingParserSeam {
        inputs: Arc<Mutex<Vec<ParserInputs>>>,
    }

    impl ParserSeam for RecordingParserSeam {
        type Ast = ();
        type Diagnostic = ();

        fn parse(&self, request: ParseRequest<'_>) -> ParseOutput<Self::Ast, Self::Diagnostic> {
            self.inputs
                .lock()
                .expect("recording parser mutex should not be poisoned")
                .push(request.parser_inputs);
            ParseOutput::new(Some(()), Vec::new())
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum BrokenLineMapMode {
        WrongSourceId,
        WrongText,
        LexingTokenBoundary,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct BrokenSourceLoader {
        mode: BrokenLineMapMode,
    }

    impl BrokenSourceLoader {
        fn new(mode: BrokenLineMapMode) -> Self {
            Self { mode }
        }
    }

    impl SourceUnitLoader for BrokenSourceLoader {
        fn load_source_unit(
            &self,
            request: SourceUnitRequest,
            ids: &dyn SessionIdAllocator,
        ) -> Result<SourceUnit, SourceLoadError> {
            let source_id = ids
                .next_source_id(request.snapshot)
                .map_err(|error| SourceLoadError::SourceIdAllocation { error })?;
            let text: Arc<str> = Arc::from(match self.mode {
                BrokenLineMapMode::LexingTokenBoundary => "a b",
                BrokenLineMapMode::WrongSourceId | BrokenLineMapMode::WrongText => {
                    "definition\nend;\n"
                }
            });
            let line_map = match self.mode {
                BrokenLineMapMode::WrongSourceId => {
                    let other_source_id = ids
                        .next_source_id(request.snapshot)
                        .map_err(|error| SourceLoadError::SourceIdAllocation { error })?;
                    LineMap::new(other_source_id, &text)
                }
                BrokenLineMapMode::WrongText => LineMap::new(source_id, ""),
                BrokenLineMapMode::LexingTokenBoundary => LineMap::new(source_id, "aβ"),
            };
            let file_path = match &request.input.origin {
                SourceOriginInput::Disk { path } => path.clone(),
                _ => PathBuf::from(request.input.normalized_path.as_str()),
            };

            Ok(SourceUnit {
                source_id,
                package_id: request.input.package_id,
                module_path: request.input.module_path,
                normalized_path: request.input.normalized_path,
                edition: request.input.edition,
                file_path,
                source_text: text.clone(),
                source_hash: hash_text(&text),
                line_map,
                loading_map: None,
                origin: SourceOrigin::Disk,
                generated_anchor: None,
            })
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    struct ErrorSourceLoader {
        error: SourceLoadError,
    }

    impl SourceUnitLoader for ErrorSourceLoader {
        fn load_source_unit(
            &self,
            _request: SourceUnitRequest,
            _ids: &dyn SessionIdAllocator,
        ) -> Result<SourceUnit, SourceLoadError> {
            Err(self.error.clone())
        }
    }

    fn frontend_for_fixture<PS>(
        fixture: &PackageFixture,
        parser: PS,
    ) -> Frontend<FrontendSourceLoader<DiskSourceLoader>, EmptyProvider, PS>
    where
        PS: crate::parsing::ParserSeam,
        PS::Diagnostic: super::FrontendParserDiagnostic,
    {
        Frontend::new(
            FrontendSourceLoader::new(DiskSourceLoader::new(fixture.root())),
            EmptyProvider,
            parser,
        )
    }

    fn frontend_for_fixture_with_provider<P, PS>(
        fixture: &PackageFixture,
        provider: P,
        parser: PS,
    ) -> Frontend<FrontendSourceLoader<DiskSourceLoader>, P, PS>
    where
        P: LexicalSummaryProvider,
        PS: crate::parsing::ParserSeam,
        PS::Diagnostic: super::FrontendParserDiagnostic,
    {
        Frontend::new(
            FrontendSourceLoader::new(DiskSourceLoader::new(fixture.root())),
            provider,
            parser,
        )
    }

    fn diagnostic(
        primary: SourceRange,
        message: &str,
        secondary: Vec<SourceAnchor>,
        recovery_note: Option<&str>,
    ) -> FrontendDiagnostic {
        FrontendDiagnostic {
            code: DiagnosticCode::Syntax(Arc::<str>::from("same_code")),
            message: Arc::<str>::from(message),
            class: DiagnosticClass::Syntax,
            location: DiagnosticLocation::SourceRange(primary),
            secondary,
            recovery_note: recovery_note.map(str::to_owned),
            export_semicolon_insertion: None,
        }
    }

    fn collected(diagnostic: FrontendDiagnostic, emission_ordinal: usize) -> CollectedDiagnostic {
        CollectedDiagnostic {
            diagnostic,
            emission_ordinal,
        }
    }

    fn source_load_reserved_diagnostic(
        message: &str,
        location: SourceLoadLocation,
    ) -> FrontendDiagnostic {
        FrontendDiagnostic {
            code: DiagnosticCode::SourceLoad,
            message: Arc::from(message),
            class: DiagnosticClass::SourceLoad,
            location: DiagnosticLocation::SourceLoad(location),
            secondary: Vec::new(),
            recovery_note: None,
            export_semicolon_insertion: None,
        }
    }

    fn full_merge_fixture_text() -> &'static str {
        "import std.;\ndefinition\n?\nalpha"
    }

    fn consecutive_classes(diagnostics: &[FrontendDiagnostic]) -> Vec<DiagnosticClass> {
        let mut classes = Vec::new();
        for diagnostic in diagnostics {
            if classes.last() != Some(&diagnostic.class) {
                classes.push(diagnostic.class);
            }
        }
        classes
    }

    fn assert_valid_source_range(source: &SourceUnit, range: SourceRange) {
        assert_eq!(range.source_id, source.source_id);
        source
            .line_map
            .validate_range(range)
            .expect("range-backed diagnostic should be valid in the session line map");
        assert!(range.start <= range.end);
        assert!(range.end <= source.source_text.len());
        assert!(source.source_text.is_char_boundary(range.start));
        assert!(source.source_text.is_char_boundary(range.end));
    }

    fn assert_valid_source_anchor(source: &SourceUnit, anchor: &SourceAnchor) {
        match anchor {
            SourceAnchor::Range(range) => assert_valid_source_range(source, *range),
            SourceAnchor::Point { source_id, offset } => {
                assert_eq!(*source_id, source.source_id);
                assert!(*offset <= source.source_text.len());
                assert!(source.source_text.is_char_boundary(*offset));
            }
            SourceAnchor::Generated(_) => {}
            _ => {}
        }
    }

    fn source_id() -> SourceId {
        InMemorySessionIdAllocator::new()
            .next_source_id(snapshot_id(90))
            .unwrap()
    }

    fn snapshot_id(id: u8) -> BuildSnapshotId {
        BuildSnapshotId::from_published_schema_str(&format!(
            "mizar-session-build-snapshot-v1:{id:064x}"
        ))
        .unwrap()
    }

    struct PackageFixture {
        root: PathBuf,
    }

    impl PackageFixture {
        fn new() -> Self {
            let id = NEXT_FIXTURE_ID.fetch_add(1, Ordering::Relaxed);
            let root = std::env::temp_dir().join(format!(
                "mizar-frontend-orchestration-test-{}-{id}",
                std::process::id()
            ));
            fs::create_dir_all(root.join("src")).unwrap();
            Self { root }
        }

        fn root(&self) -> &Path {
            &self.root
        }

        fn path(&self, relative: &str) -> PathBuf {
            self.root.join(relative)
        }

        fn write(&self, relative: &str, text: &str) {
            let path = self.path(relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).unwrap();
            }
            fs::write(path, text).unwrap();
        }

        fn request(&self, relative: &str) -> SourceUnitRequest {
            let path = self.path(relative);
            let normalized_path = normalize_path(&self.root, &path).unwrap_or_else(|_| {
                let fallback = self.path("src/__fallback__.miz");
                if !fallback.exists() {
                    self.write("src/__fallback__.miz", "");
                }
                normalize_path(&self.root, &fallback).unwrap()
            });
            SourceUnitRequest {
                snapshot: snapshot_id(1),
                input: SourceInput {
                    package_id: PackageId::new("fixture"),
                    module_path: ModulePath::new(module_path_from_relative(relative)),
                    normalized_path,
                    edition: Edition::new("2026"),
                    origin: SourceOriginInput::Disk { path },
                },
            }
        }

        fn open_buffer_request(
            &self,
            relative: &str,
            uri: &str,
            expected_version: i64,
            actual_version: i64,
            text: &str,
        ) -> SourceUnitRequest {
            let path = self.path(relative);
            let normalized_path = normalize_path(&self.root, &path).unwrap();
            SourceUnitRequest {
                snapshot: snapshot_id(1),
                input: SourceInput {
                    package_id: PackageId::new("fixture"),
                    module_path: ModulePath::new(module_path_from_relative(relative)),
                    normalized_path,
                    edition: Edition::new("2026"),
                    origin: SourceOriginInput::OpenBuffer {
                        uri: uri.to_owned(),
                        expected_version,
                        actual_version,
                        text: Arc::<str>::from(text),
                    },
                },
            }
        }

        fn generated_request(
            &self,
            relative: &str,
            module_path: ModulePath,
            text: &str,
            anchor: Option<SourceAnchor>,
        ) -> SourceUnitRequest {
            if !self.path(relative).exists() {
                self.write(relative, "");
            }
            let path = self.path(relative);
            let normalized_path = normalize_path(&self.root, &path).unwrap();
            SourceUnitRequest {
                snapshot: snapshot_id(1),
                input: SourceInput {
                    package_id: PackageId::new("fixture"),
                    module_path,
                    normalized_path,
                    edition: Edition::new("2026"),
                    origin: SourceOriginInput::Generated {
                        generator: GeneratedSourceKind::new("fixture-generator"),
                        text: Arc::<str>::from(text),
                        anchor,
                    },
                },
            }
        }
    }

    impl Drop for PackageFixture {
        fn drop(&mut self) {
            match fs::remove_dir_all(&self.root) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(_) => {}
            }
        }
    }

    fn module_path_from_relative(relative: &str) -> String {
        relative
            .strip_prefix("src/")
            .unwrap_or(relative)
            .strip_suffix(".miz")
            .unwrap_or(relative)
            .replace('/', ".")
    }

    fn nth_index(haystack: &str, needle: &str, nth: usize) -> usize {
        haystack
            .match_indices(needle)
            .nth(nth)
            .map(|(index, _)| index)
            .unwrap_or_else(|| panic!("needle {needle:?} occurrence {nth} should exist"))
    }
}
