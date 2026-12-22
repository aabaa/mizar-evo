use mizar_frontend::cache_key::{
    ActiveLexicalEnvironmentCacheKey, FrontendCacheKeys, ParserLexingPlanCacheKey,
    PreprocessedSourceCacheKey, SourceUnitCacheKey, SurfaceAstCacheKey, TokenStreamCacheKey,
};
use mizar_frontend::lexical_env::{
    ActiveLexicalEnvironmentResult, ExportRank, ExportedOperatorAssociativity,
    ExportedOperatorFixity, ExportedOperatorMetadata, ExportedSymbolShape,
    FrontendLexicalEnvironmentError, LexicalEnvironmentDiagnostic,
    LexicalEnvironmentDiagnosticCode, LexicalEnvironmentFingerprint, LexicalEnvironmentRequest,
    LexicalSummaryFingerprint, LexicalSummaryProvider, ModuleId, ModuleLexicalSummary,
    ResolvedImport, ResolvedImportEntry, ResolvedImports, SymbolId, UserSymbolArity,
    UserSymbolKind, build_active_lexical_environment,
};
use mizar_frontend::lexing::{Token, TokenKind};
use mizar_frontend::orchestration::{DiagnosticClass, Frontend};
use mizar_frontend::parsing::{MizarParserSeam, ParserInputs, ParserSeam};
use mizar_frontend::preprocess::ImportStub;
use mizar_frontend::source::{FrontendSourceLoader, SourceUnitRequest};
use mizar_session::{
    BuildSnapshotId, DiskSourceLoader, Edition, InMemorySessionIdAllocator, ModulePath, PackageId,
    SourceId, SourceInput, SourceOriginInput, SourceRange, normalize_path,
};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_FIXTURE_ID: AtomicUsize = AtomicUsize::new(0);

const IDENTICAL_SOURCE: &str = "\
import beta, missing_late, alpha, gamma, missing_early;
definition
?
x+*+y";

const COMMENT_EQUIVALENT_SOURCE_A: &str = "\
:: short provider-local comment
import alpha, beta;
definition
x+*+y
end;
";

const COMMENT_EQUIVALENT_SOURCE_B: &str = "\
:: this comment body changed without changing lexical text
import alpha, beta;
definition
x+*+y
end;
";

const IMPORT_SOURCE_ALPHA_BETA: &str = "\
import alpha, beta;
definition
x+*+y
end;
";

const IMPORT_SOURCE_BETA_ONLY: &str = "\
import beta;
definition
x**y
end;
";

const B1B1P_RECOVERY_SOURCE: &str = concat!(
    "import parser.type_fixtures;\n",
    "reserve x for set;\n",
    "theorem FormulaStatementParenthesizedApplicationWitnessSmoke: x = x proof\n",
    "  take (1 ++ 2);\n",
    "  thus x = x;\n",
    "end;\n",
);

#[test]
fn frontend_output_order_and_token_spans_are_independent_of_provider_scheduling() {
    let fixture = PackageFixture::new();
    fixture.write("src/determinism.miz", IDENTICAL_SOURCE);
    let baseline = run_frontend(&fixture, "src/determinism.miz", ProviderSchedule::InOrder);
    let baseline_diagnostics = baseline.diagnostics.clone();
    let baseline_tokens = token_span_signature(baseline.tokens.tokens());

    assert!(
        baseline
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.class == DiagnosticClass::LexicalEnvironment),
        "fixture should exercise provider/import scheduling through frontend diagnostics"
    );
    assert!(
        baseline
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.class == DiagnosticClass::Tokenization),
        "fixture should include tokenization recovery so token spans are checked after diagnostics"
    );
    assert!(
        baseline_tokens
            .iter()
            .any(|(kind, text, _)| { *kind == TokenKind::UserSymbol && text.as_str() == "+*+" }),
        "fixture should prove the scheduled lexical environment affects tokenization"
    );

    for schedule in [ProviderSchedule::Reverse, ProviderSchedule::RotateLeft] {
        let output = run_frontend(&fixture, "src/determinism.miz", schedule);

        assert_eq!(
            output.diagnostics, baseline_diagnostics,
            "{schedule:?} should preserve deterministic diagnostic merge order"
        );
        assert_eq!(
            token_span_signature(output.tokens.tokens()),
            baseline_tokens,
            "{schedule:?} should preserve token kinds/text and source spans"
        );
        assert_eq!(
            output.preprocessed.lexical_hash, baseline.preprocessed.lexical_hash,
            "{schedule:?} should not perturb the lexical cache component"
        );
    }
}

#[test]
fn lexical_environment_fingerprint_and_cache_key_are_stable_for_equivalent_inputs() {
    let fixture = PackageFixture::new();
    fixture.write("src/comment_a.miz", COMMENT_EQUIVALENT_SOURCE_A);
    fixture.write("src/comment_b.miz", COMMENT_EQUIVALENT_SOURCE_B);

    let first = run_frontend(&fixture, "src/comment_a.miz", ProviderSchedule::Reverse);
    let second = run_frontend(&fixture, "src/comment_b.miz", ProviderSchedule::RotateLeft);

    assert_eq!(
        first.preprocessed.lexical_text.as_str(),
        second.preprocessed.lexical_text.as_str(),
        "the fixture texts should differ only in removed comment bodies"
    );
    assert_eq!(
        first.preprocessed.lexical_hash, second.preprocessed.lexical_hash,
        "comment-only edits that preserve lexical text should keep the lexical hash stable"
    );

    let first_fingerprint = lexical_environment_fingerprint(
        first.source.source_id,
        &first.preprocessed.import_stubs,
        ProviderSchedule::Reverse,
    );
    let second_fingerprint = lexical_environment_fingerprint(
        second.source.source_id,
        &second.preprocessed.import_stubs,
        ProviderSchedule::RotateLeft,
    );

    assert_eq!(
        first_fingerprint, second_fingerprint,
        "equivalent import and dependency-summary inputs should keep the lexical environment fingerprint stable"
    );
    assert_eq!(
        first.cache_keys.tokens, second.cache_keys.tokens,
        "the token cache key should be stable for equivalent lexical text, environment, and parser context"
    );
    assert_eq!(
        first.cache_keys.ast, second.cache_keys.ast,
        "the AST cache key should be stable when tokenization, parser version, and edition are unchanged"
    );
    assert_ne!(
        first.cache_keys.preprocessed, second.cache_keys.preprocessed,
        "comment-only edits still invalidate preprocessing because source_hash changes"
    );
    assert_eq!(
        first.cache_keys.tokens.active_lexical_environment, first_fingerprint,
        "the token key should expose the active lexical environment fingerprint"
    );
    assert_eq!(
        second.cache_keys.tokens.active_lexical_environment, second_fingerprint,
        "the token key should expose the active lexical environment fingerprint"
    );
    assert_eq!(
        first.cache_keys,
        expected_cache_keys(&first, ProviderSchedule::Reverse, DEFAULT_BETA_FINGERPRINT),
        "FrontendOutput should expose the cache keys computed from its phase artifacts"
    );
    assert_eq!(
        second.cache_keys,
        expected_cache_keys(
            &second,
            ProviderSchedule::RotateLeft,
            DEFAULT_BETA_FINGERPRINT
        ),
        "FrontendOutput should expose the cache keys computed from its phase artifacts"
    );
}

#[test]
fn dependency_export_edits_invalidate_frontend_cache_keys_end_to_end() {
    let fixture = PackageFixture::new();
    fixture.write("src/dependency_change.miz", IMPORT_SOURCE_ALPHA_BETA);

    let baseline = run_frontend(
        &fixture,
        "src/dependency_change.miz",
        ProviderSchedule::InOrder,
    );
    let changed_dependency = run_frontend_with_beta_fingerprint(
        &fixture,
        "src/dependency_change.miz",
        ProviderSchedule::InOrder,
        DEFAULT_BETA_FINGERPRINT + 1,
    );

    assert_eq!(
        baseline.cache_keys.source,
        changed_dependency.cache_keys.source
    );
    assert_eq!(
        baseline.cache_keys.preprocessed,
        changed_dependency.cache_keys.preprocessed
    );
    assert_ne!(
        baseline.cache_keys.active_lexical_environment,
        changed_dependency.cache_keys.active_lexical_environment
    );
    assert_ne!(
        baseline.cache_keys.tokens,
        changed_dependency.cache_keys.tokens
    );
    assert_ne!(baseline.cache_keys.ast, changed_dependency.cache_keys.ast);
}

#[test]
fn import_edits_invalidate_frontend_cache_keys_end_to_end() {
    let fixture = PackageFixture::new();
    fixture.write("src/import_change.miz", IMPORT_SOURCE_ALPHA_BETA);
    let baseline = run_frontend(&fixture, "src/import_change.miz", ProviderSchedule::InOrder);

    fixture.write("src/import_change.miz", IMPORT_SOURCE_BETA_ONLY);
    let changed_import = run_frontend(&fixture, "src/import_change.miz", ProviderSchedule::InOrder);

    assert_ne!(baseline.cache_keys.source, changed_import.cache_keys.source);
    assert_ne!(
        baseline.cache_keys.preprocessed,
        changed_import.cache_keys.preprocessed
    );
    assert_ne!(
        baseline.cache_keys.active_lexical_environment,
        changed_import.cache_keys.active_lexical_environment
    );
    assert_ne!(baseline.cache_keys.tokens, changed_import.cache_keys.tokens);
    assert_ne!(baseline.cache_keys.ast, changed_import.cache_keys.ast);
}

#[test]
fn imported_postfix_parser_recovery_is_deterministic_end_to_end() {
    const RECOVERABLE_MUTATIONS: [usize; 9] = [48, 49, 50, 51, 52, 53, 54, 112, 148];

    assert_eq!(B1B1P_RECOVERY_SOURCE.len(), 158);
    assert_eq!(&B1B1P_RECOVERY_SOURCE[48..55], "theorem");
    assert_eq!(&B1B1P_RECOVERY_SOURCE[112..113], "=");
    assert_eq!(&B1B1P_RECOVERY_SOURCE[116..121], "proof");
    assert_eq!(&B1B1P_RECOVERY_SOURCE[148..149], "=");

    let fixture = PackageFixture::new();
    fixture.write("src/recovery.miz", B1B1P_RECOVERY_SOURCE);
    let control = run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);
    let control_replay = run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);
    let control_ast = control
        .ast
        .as_ref()
        .expect("the unchanged source must retain its previously returning AST");
    assert!(
        !control
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.class == DiagnosticClass::Syntax),
        "the unchanged source must remain syntax-diagnostic free"
    );
    assert_eq!(
        control_ast
            .nodes()
            .iter()
            .filter(|node| matches!(node.kind, mizar_syntax::SurfaceNodeKind::TheoremItem))
            .count(),
        1,
        "the unchanged source must retain its theorem structure"
    );
    assert_eq!(
        control_ast
            .nodes()
            .iter()
            .filter(|node| matches!(node.kind, mizar_syntax::SurfaceNodeKind::ProofBlock))
            .count(),
        1,
        "the unchanged source must retain its proof boundary"
    );
    assert!(
        !control_ast
            .nodes()
            .iter()
            .any(|node| matches!(node.kind, mizar_syntax::SurfaceNodeKind::ErrorRecovery(_))),
        "the unchanged source must not gain recovery structure"
    );
    assert_eq!(
        control.ast, control_replay.ast,
        "the unchanged source AST must remain deterministic"
    );
    assert_eq!(
        control.cache_keys, control_replay.cache_keys,
        "the unchanged source cache keys must remain deterministic"
    );

    for mutation in RECOVERABLE_MUTATIONS {
        let mut source = B1B1P_RECOVERY_SOURCE.as_bytes().to_vec();
        source[mutation] = b'!';
        let source = String::from_utf8(source).expect("single-byte mutations remain valid UTF-8");
        fixture.write("src/recovery.miz", &source);

        let first = run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);
        let second = run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);
        let first_ast = first
            .ast
            .as_ref()
            .unwrap_or_else(|| panic!("mutation byte {mutation} must retain a recovered AST"));

        assert!(
            first
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.class == DiagnosticClass::Syntax),
            "mutation byte {mutation} must retain a syntax diagnostic"
        );
        assert!(
            first_ast
                .nodes()
                .iter()
                .any(|node| matches!(node.kind, mizar_syntax::SurfaceNodeKind::ErrorRecovery(_))),
            "mutation byte {mutation} must retain explicit recovery structure"
        );
        assert!(
            first
                .tokens
                .tokens()
                .iter()
                .any(|token| { token.kind == TokenKind::UserSymbol && token.text.as_ref() == "!" }),
            "mutation byte {mutation} must tokenize imported postfix `!` as a user symbol"
        );
        assert!(
            first.tokens.tokens().iter().any(|token| {
                token.kind == TokenKind::UserSymbol && token.text.as_ref() == "++"
            }),
            "mutation byte {mutation} must retain imported infix `++` provenance"
        );
        assert_eq!(
            first.diagnostics, second.diagnostics,
            "mutation byte {mutation} diagnostics must be deterministic"
        );
        assert_eq!(
            first.ast, second.ast,
            "mutation byte {mutation} AST must be deterministic"
        );
        assert_eq!(
            first.cache_keys, second.cache_keys,
            "mutation byte {mutation} cache keys must be deterministic"
        );
    }

    for mutation in 116..=120 {
        let mut source = B1B1P_RECOVERY_SOURCE.as_bytes().to_vec();
        source[mutation] = b'!';
        let source = String::from_utf8(source).expect("single-byte mutations remain valid UTF-8");
        fixture.write("src/recovery.miz", &source);

        let first = run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);
        let second = run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);

        assert!(
            first.ast.is_none(),
            "excluded proof mutation byte {mutation} must retain the documented absent AST"
        );
        assert!(
            first
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.class == DiagnosticClass::Syntax),
            "excluded proof mutation byte {mutation} must retain syntax diagnostics"
        );
        assert_eq!(
            first.diagnostics, second.diagnostics,
            "excluded proof mutation byte {mutation} diagnostics must remain deterministic"
        );
        assert_eq!(
            first.cache_keys, second.cache_keys,
            "excluded proof mutation byte {mutation} cache keys must remain deterministic"
        );
        assert!(
            first.cache_keys.ast.is_none(),
            "excluded proof mutation byte {mutation} must not create a reusable AST artifact"
        );
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProviderSchedule {
    InOrder,
    Reverse,
    RotateLeft,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct DeterminismProvider {
    schedule: ProviderSchedule,
    beta_fingerprint: u64,
}

const DEFAULT_BETA_FINGERPRINT: u64 = 202;

impl LexicalSummaryProvider for DeterminismProvider {
    fn resolve_imports(
        &self,
        request: &LexicalEnvironmentRequest<'_>,
    ) -> Result<ResolvedImports, FrontendLexicalEnvironmentError> {
        let mut imports = Vec::new();
        let mut diagnostics = Vec::new();
        let mut uses_type_fixtures = false;

        for (stub_ordinal, stub) in request.import_stubs.iter().enumerate() {
            match stub.path.spelling.as_ref() {
                "alpha" | "beta" | "gamma" | "parser.type_fixtures" => {
                    uses_type_fixtures |= stub.path.spelling.as_ref() == "parser.type_fixtures";
                    imports.push(ResolvedImportEntry {
                        stub_ordinal,
                        stub_span: stub.span,
                        import: ResolvedImport {
                            module_id: ModuleId::new(stub.path.spelling.as_ref()),
                        },
                    });
                }
                unresolved => {
                    diagnostics.push(LexicalEnvironmentDiagnostic {
                        code: LexicalEnvironmentDiagnosticCode::UnresolvedImport,
                        message: Arc::<str>::from(format!(
                            "fixture provider could not resolve `{unresolved}`"
                        )),
                        primary: stub.span,
                        secondary: Vec::new(),
                        import_ordinal: Some(stub_ordinal),
                        module_id: None,
                    });
                }
            }
        }

        let mut summaries = vec![
            summary(
                "alpha",
                101,
                vec![symbol("+*+", "alpha.plus_star_plus", "alpha")],
            ),
            summary(
                "beta",
                self.beta_fingerprint,
                vec![symbol("**", "beta.times", "beta")],
            ),
        ];
        if uses_type_fixtures {
            summaries.push(summary(
                "parser.type_fixtures",
                303,
                vec![
                    operator_symbol(
                        "!",
                        "parser.type_fixtures.factorial",
                        "parser.type_fixtures",
                        UserSymbolArity::exact(1),
                        ExportedOperatorFixity::Postfix,
                        90,
                    ),
                    operator_symbol(
                        "++",
                        "parser.type_fixtures.append",
                        "parser.type_fixtures",
                        UserSymbolArity::exact(2),
                        ExportedOperatorFixity::Infix(ExportedOperatorAssociativity::Left),
                        10,
                    ),
                ],
            ));
        }

        Ok(ResolvedImports {
            imports: schedule_items(imports, self.schedule),
            summaries: schedule_items(summaries, self.schedule),
            diagnostics: schedule_items(diagnostics, self.schedule),
        })
    }
}

fn run_frontend(
    fixture: &PackageFixture,
    relative: &str,
    schedule: ProviderSchedule,
) -> mizar_frontend::orchestration::FrontendOutput<mizar_syntax::SurfaceAst> {
    let frontend = Frontend::new(
        FrontendSourceLoader::new(DiskSourceLoader::new(fixture.root())),
        DeterminismProvider {
            schedule,
            beta_fingerprint: DEFAULT_BETA_FINGERPRINT,
        },
        MizarParserSeam,
    );

    frontend
        .run(
            fixture.request(relative),
            &InMemorySessionIdAllocator::new(),
        )
        .expect("determinism fixtures should produce recovered frontend output")
}

fn run_frontend_with_beta_fingerprint(
    fixture: &PackageFixture,
    relative: &str,
    schedule: ProviderSchedule,
    beta_fingerprint: u64,
) -> mizar_frontend::orchestration::FrontendOutput<mizar_syntax::SurfaceAst> {
    let frontend = Frontend::new(
        FrontendSourceLoader::new(DiskSourceLoader::new(fixture.root())),
        DeterminismProvider {
            schedule,
            beta_fingerprint,
        },
        MizarParserSeam,
    );

    frontend
        .run(
            fixture.request(relative),
            &InMemorySessionIdAllocator::new(),
        )
        .expect("determinism fixtures should produce recovered frontend output")
}

fn lexical_environment_fingerprint(
    source_id: SourceId,
    import_stubs: &[ImportStub],
    schedule: ProviderSchedule,
) -> LexicalEnvironmentFingerprint {
    lexical_environment(source_id, import_stubs, schedule, DEFAULT_BETA_FINGERPRINT).fingerprint
}

fn lexical_environment(
    source_id: SourceId,
    import_stubs: &[ImportStub],
    schedule: ProviderSchedule,
    beta_fingerprint: u64,
) -> ActiveLexicalEnvironmentResult {
    build_active_lexical_environment(
        &LexicalEnvironmentRequest {
            source_id,
            import_stubs,
            edition: Edition::new("2026"),
        },
        &DeterminismProvider {
            schedule,
            beta_fingerprint,
        },
    )
    .expect("fixture provider should build a lexical environment")
}

fn expected_cache_keys(
    output: &mizar_frontend::orchestration::FrontendOutput<mizar_syntax::SurfaceAst>,
    schedule: ProviderSchedule,
    beta_fingerprint: u64,
) -> FrontendCacheKeys {
    let lexical_environment = lexical_environment(
        output.source.source_id,
        &output.preprocessed.import_stubs,
        schedule,
        beta_fingerprint,
    );
    let token_key = TokenStreamCacheKey::new(
        &output.preprocessed,
        lexical_environment.fingerprint,
        output.tokens.parser_context,
        ParserLexingPlanCacheKey::current(),
    );
    let parser_inputs = ParserInputs::from_active_environment(
        output.source.edition.clone(),
        &lexical_environment.environment,
    );
    let ast = output.ast.as_ref().map(|_| {
        SurfaceAstCacheKey::new(
            token_key.stable_hash(),
            MizarParserSeam.cache_key_version(),
            &parser_inputs,
        )
    });

    FrontendCacheKeys {
        source: SourceUnitCacheKey::from_source(&output.source),
        preprocessed: PreprocessedSourceCacheKey::from_source(&output.source),
        active_lexical_environment: ActiveLexicalEnvironmentCacheKey::new(
            lexical_environment.fingerprint,
        ),
        tokens: token_key,
        ast,
    }
}

fn token_span_signature(tokens: &[Token]) -> Vec<(TokenKind, String, SourceRange)> {
    tokens
        .iter()
        .map(|token| (token.kind, token.text.to_string(), token.span))
        .collect()
}

fn schedule_items<T>(mut items: Vec<T>, schedule: ProviderSchedule) -> Vec<T> {
    match schedule {
        ProviderSchedule::InOrder => items,
        ProviderSchedule::Reverse => {
            items.reverse();
            items
        }
        ProviderSchedule::RotateLeft => {
            if !items.is_empty() {
                items.rotate_left(1);
            }
            items
        }
    }
}

fn summary(
    module_id: &str,
    fingerprint: u64,
    exported_symbols: Vec<ExportedSymbolShape>,
) -> ModuleLexicalSummary {
    ModuleLexicalSummary {
        module_id: ModuleId::new(module_id),
        exported_symbols,
        fingerprint: LexicalSummaryFingerprint::new(fingerprint),
    }
}

fn symbol(spelling: &str, symbol_id: &str, source_module: &str) -> ExportedSymbolShape {
    ExportedSymbolShape {
        spelling: spelling.to_owned(),
        symbol_id: SymbolId::new(symbol_id),
        source_module: ModuleId::new(source_module),
        export_rank: ExportRank::new(0),
        kind: UserSymbolKind::Functor,
        arity: UserSymbolArity::exact(2),
        operator: None,
    }
}

fn operator_symbol(
    spelling: &str,
    symbol_id: &str,
    source_module: &str,
    arity: UserSymbolArity,
    fixity: ExportedOperatorFixity,
    precedence: u8,
) -> ExportedSymbolShape {
    ExportedSymbolShape {
        spelling: spelling.to_owned(),
        symbol_id: SymbolId::new(symbol_id),
        source_module: ModuleId::new(source_module),
        export_rank: ExportRank::new(0),
        kind: UserSymbolKind::Functor,
        arity,
        operator: Some(ExportedOperatorMetadata { fixity, precedence }),
    }
}

struct PackageFixture {
    root: PathBuf,
}

impl PackageFixture {
    fn new() -> Self {
        let id = NEXT_FIXTURE_ID.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "mizar-frontend-determinism-test-{}-{id}",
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
        SourceUnitRequest {
            snapshot: snapshot_id(1),
            input: SourceInput {
                package_id: PackageId::new("fixture"),
                module_path: ModulePath::new(module_path_from_relative(relative)),
                normalized_path: normalize_path(&self.root, &path).unwrap(),
                edition: Edition::new("2026"),
                origin: SourceOriginInput::Disk { path },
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

fn snapshot_id(id: u8) -> BuildSnapshotId {
    BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{id:064x}"
    ))
    .unwrap()
}

fn module_path_from_relative(relative: &str) -> String {
    relative
        .strip_prefix("src/")
        .unwrap_or(relative)
        .strip_suffix(".miz")
        .unwrap_or(relative)
        .replace('/', ".")
}

mod comment_metadata {
    use super::*;
    use mizar_frontend::orchestration::{CommentMetadata, FrontendOutput};
    use mizar_frontend::source::{SourceUnit, SourceUnitLoader};
    use mizar_lexer::{CommentKind, SourcePreprocessMapSegment};
    use mizar_session::{
        GeneratedSourceKind, LineMap, LoadingMap, LoadingMapSegment, LoadingOrigin,
        SessionIdAllocator, SourceOrigin, TextRange, hash_text,
    };
    use mizar_syntax::{SurfaceAst, SyntaxKind};

    fn frontend(
        fixture: &PackageFixture,
    ) -> Frontend<FrontendSourceLoader<DiskSourceLoader>, DeterminismProvider, MizarParserSeam>
    {
        Frontend::new(
            FrontendSourceLoader::new(DiskSourceLoader::new(fixture.root())),
            DeterminismProvider {
                schedule: ProviderSchedule::InOrder,
                beta_fingerprint: DEFAULT_BETA_FINGERPRINT,
            },
            MizarParserSeam,
        )
    }

    fn load(
        fixture: &PackageFixture,
        request: SourceUnitRequest,
        ids: &InMemorySessionIdAllocator,
    ) -> SourceUnit {
        FrontendSourceLoader::new(DiskSourceLoader::new(fixture.root()))
            .load_source_unit(request, ids)
            .unwrap()
    }

    fn capture(
        fixture: &PackageFixture,
        text: &str,
    ) -> (FrontendOutput<SurfaceAst>, CommentMetadata) {
        fixture.write("src/metadata.miz", text);
        let source = load(
            fixture,
            fixture.request("src/metadata.miz"),
            &InMemorySessionIdAllocator::new(),
        );
        let (output, metadata) = frontend(fixture)
            .run_loaded_with_comment_metadata(source, text)
            .unwrap();
        (
            output,
            metadata.expect("genuine capture should provide complete metadata"),
        )
    }

    #[test]
    fn disk_preserves_interleaved_raw_comments_and_whitespace() {
        let fixture = PackageFixture::new();
        let text = " \t:: ordinary β\n\n::= multi\nline =:: \t::: doc Ω\n:::";
        let (output, metadata) = capture(&fixture, text);
        assert_eq!(metadata.original_text(), text);
        assert_eq!(metadata.loaded_text(), text);
        assert_eq!(
            metadata
                .comments()
                .iter()
                .map(|comment| (comment.kind, comment.lexeme.as_str()))
                .collect::<Vec<_>>(),
            vec![
                (CommentKind::SingleLine, ":: ordinary β\n"),
                (CommentKind::MultiLine, "::= multi\nline =::"),
                (CommentKind::Documentation, "::: doc Ω\n"),
                (CommentKind::Documentation, ":::"),
            ]
        );
        for comment in metadata.comments() {
            assert_eq!(&text[comment.span.start..comment.span.end], comment.lexeme);
        }
        assert!(
            metadata
                .comments()
                .windows(2)
                .all(|pair| pair[0].span.end <= pair[1].span.start)
        );
        assert_eq!(
            metadata
                .whitespace()
                .iter()
                .map(|range| &text[range.start..range.end])
                .collect::<Vec<_>>(),
            vec![" \t", "\n", " \t"]
        );
        assert_eq!(
            output
                .preprocessed
                .doc_comments
                .iter()
                .map(|comment| comment.raw_body.as_ref())
                .collect::<Vec<_>>(),
            vec![" doc Ω\n", ""]
        );
        assert_eq!(
            metadata.lexical_text(),
            output.preprocessed.lexical_text.as_str()
        );
    }

    #[test]
    fn normalized_disk_and_open_buffer_keep_explicit_frames_and_map_segments() {
        let fixture = PackageFixture::new();
        let original = "\u{feff}theorem::= β =::T: thesis;\r\n";
        let (output, metadata) = capture(&fixture, original);
        let loaded = "theorem::= β =::T: thesis;\n";
        assert_eq!(metadata.original_text(), original);
        assert_eq!(metadata.loaded_text(), loaded);
        assert_eq!(metadata.lexical_text(), "theorem T: thesis;\n");
        assert!(matches!(
            metadata.loading_segments()[0],
            LoadingMapSegment::RemovedLeadingBom {
                original: TextRange { start: 0, end: 3 }
            }
        ));
        assert!(
            matches!(metadata.loading_segments().last().unwrap(), LoadingMapSegment::NormalizedNewline { loaded: newline, original: raw } if *newline == (TextRange { start: loaded.len()-1, end: loaded.len() }) && *raw == (TextRange { start: original.len()-2, end: original.len() }))
        );
        assert_eq!(
            metadata
                .preprocess_map()
                .source_ranges_for_lexical(mizar_lexer::SourceRange { start: 0, end: 7 }),
            Some(vec![mizar_lexer::SourceRange { start: 0, end: 7 }])
        );
        assert!(metadata.preprocess_map().segments.iter().any(|segment| matches!(segment, SourcePreprocessMapSegment::SyntheticWhitespace { lexical, anchor } if *lexical == (mizar_lexer::SourceRange { start: 7, end: 8 }) && &loaded[anchor.start..anchor.end] == "::= β =::")));
        assert!(metadata.preprocess_map().segments.iter().any(|segment| matches!(segment, SourcePreprocessMapSegment::RemovedComment { source, kind: CommentKind::MultiLine } if &loaded[source.start..source.end] == "::= β =::")));
        assert_eq!(
            metadata
                .preprocess_map()
                .source_ranges_for_lexical(mizar_lexer::SourceRange { start: 8, end: 9 }),
            Some(vec![mizar_lexer::SourceRange { start: 17, end: 18 }])
        );
        assert_eq!(
            metadata.comments()[0].span,
            mizar_lexer::SourceRange { start: 7, end: 17 }
        );
        assert_eq!(
            &metadata.original_text()[10..20],
            metadata.comments()[0].lexeme
        );
        assert_eq!(metadata.source_hash(), &output.source.source_hash);
        let mut previous = None;
        for version in [3, 4] {
            let mut request = fixture.request("src/metadata.miz");
            request.input.origin = SourceOriginInput::OpenBuffer {
                uri: format!("file://{}", fixture.path("src/metadata.miz").display()),
                expected_version: version,
                actual_version: version,
                text: Arc::from(original),
            };
            let input = request.input.clone();
            let source = load(&fixture, request, &InMemorySessionIdAllocator::new());
            let (output, metadata) = frontend(&fixture)
                .run_loaded_with_comment_metadata(source, original)
                .unwrap();
            let metadata = metadata.unwrap();
            assert_eq!(metadata.origin(), &SourceOrigin::OpenBuffer { version });
            assert_eq!(metadata.original_text(), original);
            assert_eq!(metadata.loaded_text(), loaded);
            let bytes = output.canonical_open_buffer_bytes(&input).unwrap();
            let restored = FrontendOutput::from_canonical_open_buffer_bytes(
                &bytes,
                output.source.source_id,
                &input,
            )
            .unwrap();
            assert_eq!(restored, output);
            if let Some(previous) = previous {
                assert_ne!(metadata, previous);
            }
            previous = Some(metadata);
        }
    }

    const UNIQUENESS: &str = "definition let z be set; func IdDef: ident(z) -> set means it = z; \
        existence proof take z; thus thesis; end; uniqueness proof ";
    const LATER: &str = "func Later: later(z) -> set equals ident(z); ";
    const AFTER: &str = "theorem After: for z being set holds ident(z) = z by IdDef;";
    const FIRST: &str =
        "definition\nfunc First: f -> T means it = z;\nexistence;\nuniqueness proof\n";

    fn owner(ast: &SurfaceAst, kind: SyntaxKind, start: usize) -> Option<SyntaxKind> {
        ast.node_views()
            .find(|parent| {
                parent
                    .child_views()
                    .any(|n| n.syntax_kind() == kind && n.range().start == start)
            })
            .map(|n| n.syntax_kind())
    }

    // EN §§15.12, 16.8, 21.5–6. Exercise each caller of the reasoning reader.
    #[test]
    fn diagnostics_stay_in_their_reasoning_body() {
        use SyntaxKind::*;
        let fixture = PackageFixture::new();
        let check = |text: &str, parent| {
            fixture.write("src/recovery.miz", text);
            let output = run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);
            if let Some(start) = text.find("compatibility") {
                use mizar_frontend::orchestration::DiagnosticLocation;
                assert_eq!(output.diagnostics.len(), 1);
                let diagnostic = &output.diagnostics[0];
                assert!(diagnostic.message.contains("compatibility"));
                assert!(
                    matches!(diagnostic.location, DiagnosticLocation::SourceRange(r) if r.start == start)
                );
            } else {
                assert!(
                    output.diagnostics.is_empty(),
                    "{text} {:?}",
                    output.diagnostics
                );
            }
            let ast = output.ast.unwrap();
            for (marker, kind) in [
                ("@eval", StandaloneDiagnosticAnnotation),
                ("@show_type", StandaloneDiagnosticAnnotation),
                ("@show_resolution", AnnotatedStatement),
                ("@show_thesis", AnnotatedStatement),
                ("set q", SetStatement),
                ("func Later", FunctorDefinition),
                ("theorem After", TheoremItem),
            ] {
                for (start, _) in text.match_indices(marker) {
                    let expected = match kind {
                        FunctorDefinition => DefinitionBlockItem,
                        TheoremItem => ItemList,
                        _ => parent,
                    };
                    assert_eq!(owner(&ast, kind, start), Some(expected), "{text}");
                }
            }
            ast
        };
        for body in ["@eval(z)", "set q = z;", "@show_type(z)"] {
            let text = format!(
                "definition func First: f -> T means it = z; existence proof {body} end; uniqueness; end;\n"
            );
            let ast = check(&text, ProofBlock);
            let proof = ast
                .node_views()
                .find(|n| n.syntax_kind() == ProofBlock)
                .unwrap();
            assert_eq!(
                (proof.range().start, proof.range().end),
                (54, text.find("end;").unwrap() + 3)
            );
            assert_eq!(
                owner(&ast, CorrectnessCondition, text.find("uniqueness").unwrap()),
                Some(DefinitionBlockItem)
            );
        }
        check(
            "definition\nfunc First: f -> T means it = z;\nexistence proof @eval(z) end;\nuniqueness proof\nthus thesis;\nend;\nfunc Later: g -> T equals z;\nend;\ntheorem After: z = z;\n",
            ProofBlock,
        );

        let body = "@eval(z) @show_resolution thus thesis; @show_thesis thus thesis; @show_type(z)";
        for clause in [
            "existence",
            "uniqueness",
            "coherence",
            "compatibility",
            "consistency",
            "reducibility",
        ] {
            check(
                &format!("definition {clause} proof {body} end; end;"),
                ProofBlock,
            );
        }
        for host in [
            "theorem P: z = z #;",
            "definition theorem P: z = z #; end;",
            "lemma L: thesis #;",
            "theorem P: thesis proof Law: z = z #; thus thesis #; reconsider x as set #; end;",
            "definition let x be set such that x = x #; end;",
            "import alpha; definition let M be +*+; property M.simple means thesis; existence #; uniqueness #; end;",
            "definition mode SimpleDef: Simple is set; sethood #; reflexivity #; end;",
            "definition inherit X extends Y where field f from f; coherence #; end; end;",
            "definition redefine func F: f x -> set equals x; coherence #; end;",
            "import alpha; registration cluster A: non +*+ set; existence #; cluster B: +*+ -> +*+ for set; coherence #; cluster C: f(x) -> +*+ for set; coherence #; reduce D: f(x) to x; reducibility #; end;",
            "definition algorithm f() do var y := z as set #; const c := y as set #; assert thesis #; return y #; end; end;",
            "definition algorithm f() do while thesis do invariant thesis #; decreasing z #; break; end; end; end;",
        ] {
            check(&host.replace('#', &format!("proof {body} end")), ProofBlock);
        }
        for (start, kind) in [
            ("now", NowStatement),
            ("hereby", HerebyStatement),
            ("per cases; case thesis;", CaseItem),
            ("per cases; suppose thesis;", SupposeItem),
        ] {
            check(
                &format!("theorem P: thesis proof {start} {body} end; end;"),
                kind,
            );
        }
    }

    #[test]
    fn explicit_sorry_inherits_only_draft_and_open_theorem_owners() {
        use SyntaxKind::*;
        let fixture = PackageFixture::new();
        let check = |text: &str, valid| {
            fixture.write("src/recovery.miz", text);
            let output = run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);
            assert_eq!(
                output.diagnostics.is_empty(),
                valid,
                "{text} {:?}",
                output.diagnostics
            );
            if valid {
                let ast = output.ast.unwrap();
                for (at, _) in text.match_indices("sorry;") {
                    assert!(
                        ast.node_views().any(|n| n.syntax_kind() == StatementItem
                            && n.range().start == at
                            && n.range().end == at + 6
                            && n.child_views().filter(|c| c.syntax_kind() == Token).count() == 2),
                        "{text}"
                    );
                }
            }
        };
        for status in ["draft", "open"] {
            for role in ["theorem", "lemma"] {
                for body in [
                    "thus thesis;",
                    "sorry;",
                    "@eval(z) sorry;",
                    "type A = set; sorry;",
                    "@show_type(z) type A = set; @show_resolution sorry;",
                    "now sorry; end;",
                    "hereby sorry; end;",
                    "per cases; case thesis; sorry; end;",
                    "per cases; suppose thesis; sorry; end;",
                    "Law: z = z proof sorry; end;",
                    "thus thesis proof sorry; end;",
                    "hence thesis proof sorry; end;",
                    "reconsider x as set proof sorry; end;",
                ] {
                    check(
                        &format!("{status} {role} P: z = z proof {body} end;\n"),
                        true,
                    );
                }
                check(
                    &format!("definition {status} {role} P[X,Y]: thesis proof sorry; end; end;"),
                    true,
                );
                check(
                    &format!("public {status} {role} P: thesis proof sorry; end;"),
                    true,
                );
            }
        }
        for text in [
            "theorem P: thesis proof sorry; end;",
            "assumed lemma P: thesis proof sorry; end;",
            "draft theorem P: thesis proof then sorry; end;",
            "open lemma L: thesis proof sorry end;",
            "open theorem P: thesis proof sorry; end; theorem Q: thesis proof sorry; end;",
            "definition existence proof sorry; end; end;",
            "registration reduce X: f(z) to z; reducibility proof sorry; end; end;",
            "definition algorithm f() do return z proof sorry; end; end; end;",
        ] {
            check(text, false);
        }
    }

    #[test]
    fn compound_alias_arguments_keep_their_declaration_and_host() {
        use SyntaxKind::*;
        let fixture = PackageFixture::new();
        let check = |text: &str, host| {
            fixture.write("src/recovery.miz", text);
            let output = run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);
            assert!(
                output.diagnostics.is_empty(),
                "{text} {:?}",
                output.diagnostics
            );
            let ast = output.ast.unwrap();
            let at = text.find("type A").unwrap();
            assert_eq!(owner(&ast, TypeAliasDeclaration, at), Some(host), "{text}");
            assert!(
                ast.node_views()
                    .any(|n| n.syntax_kind() == TypeAliasDeclaration
                        && n.range().start == at
                        && n.range().end == at + text[at..].find(';').unwrap() + 1)
            );
            if let Some(at) = text.find("func Later") {
                assert_eq!(
                    owner(&ast, FunctorDefinition, at),
                    Some(DefinitionBlockItem)
                );
            }
        };
        for rhs in [
            "Element of z",
            "Box of z",
            "Box over z",
            "Box[z]",
            "ns.Box over z",
            "Box of Element over z",
            "Box[Element of z]",
            "Box of ns.A[z], set",
            "Box over Pair[Box of z, object]",
            "expr of Box[z]",
            "set",
            "object",
            "+*+ of z",
            "+*+ over Box[z]",
            "+*+[Element of z]",
            "alpha.+*+ over z",
            "non +*+ Box of z",
            "Box of non +*+ Box[z]",
            "Box of z qua Box of y",
            "Box[z qua A[x]]",
            "Box of ns.F[T](z)",
            "Box[ns.f(z)]",
        ] {
            let imports = if rhs.contains("+*+") {
                "import alpha; "
            } else {
                ""
            };
            for (prefix, host, close) in [
                ("", ItemList, ""),
                ("theorem P: thesis proof ", ProofBlock, " end;"),
                ("definition uniqueness proof ", ProofBlock, " end; end;"),
                ("definition ", DefinitionBlockItem, " end;"),
                (
                    "definition algorithm f() do ",
                    AlgorithmStatementList,
                    " end; end;",
                ),
            ] {
                check(&format!("{imports}{prefix}type A = {rhs};{close}\n"), host);
            }
        }
        // A.3. Exercise both the local trial and the consuming reader.
        for rhs in ["expr", "expr of set", "Box[expr]", "Box[expr of set]"] {
            let alias = format!("type A = {rhs};");
            for (site, host) in [
                ("#", ItemList),
                ("definition # end;", DefinitionBlockItem),
                ("theorem P: thesis proof # end;", ProofBlock),
                (
                    "definition func Prime: h -> set means it = z; existence proof # end; uniqueness; func Later: g -> set equals z; end; theorem After: z = z;",
                    ProofBlock,
                ),
                (
                    "definition func Prime: h -> set means it = z; existence; uniqueness proof # end; func Later: g -> set equals z; end; theorem After: z = z;",
                    ProofBlock,
                ),
                (
                    "definition algorithm f() -> set do # end; end;",
                    AlgorithmStatementList,
                ),
            ] {
                check(&site.replace('#', &alias), host);
                let suffix = if host == DefinitionBlockItem {
                    "lemma Neigh: thesis;"
                } else {
                    "@eval(z)"
                };
                check(&site.replace('#', &format!("{alias} {suffix}")), host);
                if host == ProofBlock {
                    check(
                        &site.replace(
                            '#',
                            &format!("type B = set; @show_type(z) @show_resolution {alias}"),
                        ),
                        AnnotatedStatement,
                    );
                }
                if site.contains("uniqueness proof") {
                    check(
                        &site.replace(
                            '#',
                            &format!("Seen: z = z; let w be set; @eval(z) {alias} thus thesis;"),
                        ),
                        host,
                    );
                }
            }
        }
        for source in [
            "theorem Main: z = z proof type A = Element of z; end;",
            "definition let z be set; func IdDef: ident(z) -> set means it = z; existence proof take z; thus thesis; end; uniqueness proof type A = Element of z; end; func Later: later(z) -> set equals ident(z); end;",
        ] {
            check(
                &format!("{source} theorem After: for z being set holds ident(z) = z by IdDef;\n"),
                ProofBlock,
            );
        }
    }

    const ALGORITHM_LISTS: [&str; 9] = [
        "#",
        "if thesis do # else break; end;",
        "if thesis do break; else # end;",
        "if thesis do break; else if thesis do # else break; end;",
        "while thesis do # end;",
        "for i = 1 to 3 do # end;",
        "for i in xs do # end;",
        "match z do case z do # end; end;",
        "match z do case z do break; end; otherwise # end; end;",
    ];

    #[test]
    fn algorithm_lists_admit_the_same_local_statements() {
        use SyntaxKind::*;
        let fixture = PackageFixture::new();
        let check = |text: &str, valid| {
            fixture.write("src/recovery.miz", text);
            let output = run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);
            assert_eq!(
                output.diagnostics.is_empty(),
                valid,
                "{text} {:?}",
                output.diagnostics
            );
            if valid && let Some(at) = text.find("type A") {
                let host = if text.contains("@note type") {
                    AnnotatedAlgorithmStatement
                } else {
                    AlgorithmStatementList
                };
                assert_eq!(
                    owner(&output.ast.unwrap(), TypeAliasDeclaration, at),
                    Some(host),
                    "{text}"
                );
            }
        };
        for site in ALGORITHM_LISTS {
            for body in [
                "type A = set;",
                "@eval(z)",
                "@eval(z) type A = set;",
                "type A = set; @eval(z)",
                "@show_type(z)",
                "@show_type(z) type A = set;",
                "type A = set; @show_type(z)",
                "@eval(z) @show_resolution return z; @show_type(z)",
                "@note type A = set;",
                "@show_resolution @eval(z) @note @show_type(z)",
                "var x := z; const y := z; ghost var b := z; ghost const c := z;",
                "x := z; x.y := z; (x,y) := z; assert thesis; break; continue; fail(\"x\"); return z;",
                "while thesis do break; end; if thesis do break; end; for i = 2 downto 1 do break; end; for i in xs do break; end; match z do case z do break; end; end;",
            ] {
                check(
                    &format!(
                        "definition algorithm work() do {} end; end; theorem After: for z being set holds ident(z) = z by IdDef;\n",
                        site.replace('#', body)
                    ),
                    true,
                );
            }
        }
        for body in ["type A = set;", "return z;", "@eval(z)", "@show_type(z)"] {
            check(
                &format!("definition algorithm f() do {body} end; end;\n"),
                true,
            );
        }
        for body in [
            "public type A = set;",
            "private type A = set;",
            "type A[X] = set;",
            "then type A = set;",
            "ghost type A = set;",
            "let w be set;",
            "thus thesis;",
            "sorry;",
        ] {
            check(
                &format!("definition algorithm f() do {body} end; end;"),
                false,
            );
        }
    }

    #[test]
    fn algorithm_storage_keeps_local_alias_types_and_justifications() {
        use SyntaxKind::*;
        let fixture = PackageFixture::new();
        for site in ALGORITHM_LISTS {
            for declaration in ["var", "const", "ghost var", "ghost const"] {
                for keyword in ["be", "being"] {
                    for ty in ["A", "set"] {
                        for justification in [
                            "",
                            " by Ref",
                            " proof thus thesis; end",
                            " proof type C = set; @eval(z) end",
                        ] {
                            let body = format!(
                                "type A = set; {declaration} y := z {keyword} {ty}{justification};"
                            );
                            let text = format!(
                                "definition algorithm f() -> set do {} end; end;\n",
                                site.replace('#', &body)
                            );
                            fixture.write("src/recovery.miz", &text);
                            let output = run_frontend(
                                &fixture,
                                "src/recovery.miz",
                                ProviderSchedule::InOrder,
                            );
                            assert!(
                                output.diagnostics.is_empty(),
                                "{text} {:?}",
                                output.diagnostics
                            );
                            let ast = output.ast.unwrap();
                            let at = text.find(&body).unwrap();
                            assert_eq!(
                                owner(&ast, TypeAliasDeclaration, at),
                                Some(AlgorithmStatementList)
                            );
                            let start = at + body.find(keyword).unwrap() + keyword.len() + 1;
                            assert_eq!(
                                owner(&ast, TypeExpression, start),
                                Some(VariableDeclaration),
                                "{text}"
                            );
                            assert!(ast.node_views().any(|n| n.syntax_kind() == TypeHead
                                && n.range().start == start
                                && n.range().end == start + ty.len()));
                            if let Some(proof) = text.find("proof") {
                                assert_eq!(
                                    owner(&ast, ProofBlock, proof),
                                    Some(VariableDeclaration),
                                    "{text}"
                                );
                            }
                            if let Some(alias) = text.find("type C") {
                                assert_eq!(
                                    owner(&ast, TypeAliasDeclaration, alias),
                                    Some(ProofBlock)
                                );
                                assert_eq!(
                                    owner(
                                        &ast,
                                        StandaloneDiagnosticAnnotation,
                                        text.find("@eval").unwrap()
                                    ),
                                    Some(ProofBlock)
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn annotated_aliases_and_complete_terms_keep_their_owners() {
        use SyntaxKind::*;
        let fixture = PackageFixture::new();
        for prefix in ["@show_resolution", "@show_thesis", "@[mark]", "@note(x)"] {
            for visibility in ["", "private ", "public "] {
                let text = format!("{prefix} {visibility}type C = set;\n");
                fixture.write("src/recovery.miz", &text);
                let output = run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);
                assert!(
                    output.diagnostics.is_empty(),
                    "{text} {:?}",
                    output.diagnostics
                );
                let ast = output.ast.unwrap();
                assert_eq!(owner(&ast, TypeAliasDeclaration, 0), Some(ItemList));
                assert_eq!(owner(&ast, Annotation, 0), Some(TypeAliasDeclaration));
            }
        }
        for marker in ["@eval", "@show_type"] {
            for term in [
                "x |-> x",
                "(x,y) |-> x",
                "the C",
                "x qua C",
                "x qua +*+ of set",
                "x qua +*+ over object",
            ] {
                let text = format!(
                    "import alpha; theorem P: thesis proof type C = set; {marker}({term}) end;\n"
                );
                fixture.write("src/recovery.miz", &text);
                let output = run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);
                assert!(
                    output.diagnostics.is_empty(),
                    "{text} {:?}",
                    output.diagnostics
                );
                let ast = output.ast.unwrap();
                let start = text.find(marker).unwrap() + marker.len() + 1;
                assert_eq!(
                    owner(&ast, TermExpression, start),
                    Some(StandaloneDiagnosticAnnotation)
                );
                assert!(ast.node_views().any(|n| n.syntax_kind() == TermExpression
                    && n.range().start == start
                    && n.range().end == start + term.len()));
            }
        }
    }

    #[test]
    fn storage_proofs_and_property_siblings_preserve_the_definition() {
        use SyntaxKind::*;
        let fixture = PackageFixture::new();
        for ty in ["non +*+ A", "+*+[non +*+ A]", "expr of non +*+ A"] {
            let text = format!(
                "import alpha; definition let M be +*+; property M.simple means thesis; existence; uniqueness; algorithm act() -> set do type A = set; var y := z being {ty} proof type C = set; let z be C; assume thesis; end; end; func Later: g -> set equals z; end;\n"
            );
            fixture.write("src/recovery.miz", &text);
            let output = run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);
            assert!(
                output.diagnostics.is_empty(),
                "{text} {:?}",
                output.diagnostics
            );
            let ast = output.ast.unwrap();
            for (kind, needle, parent) in [
                (PropertyImplementation, "property", DefinitionBlockItem),
                (TypeExpression, ty, VariableDeclaration),
                (ProofBlock, "proof", VariableDeclaration),
                (LetStatement, "let z", ProofBlock),
                (FunctorDefinition, "func Later", DefinitionBlockItem),
            ] {
                assert_eq!(
                    owner(&ast, kind, text.find(needle).unwrap()),
                    Some(parent),
                    "{text}"
                );
            }
        }
    }

    #[test]
    fn diagnostic_recovery_keeps_closes_assignments_and_compact_hosts() {
        use SyntaxKind::*;
        let fixture = PackageFixture::new();
        for marker in ["@eval", "@show_type"] {
            for extra in ["the set", "f(the set)", "{the set}", "the expr of set"] {
                let diagnostic = format!("{marker}(x, {extra})");
                let text = format!(
                    "definition func Prime: h -> set means it = z; existence; uniqueness proof {diagnostic} end; func Later: g -> set equals z; end;\n"
                );
                fixture.write("src/recovery.miz", &text);
                let output = run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);
                assert_eq!(
                    output.diagnostics.len(),
                    1,
                    "{text} {:?}",
                    output.diagnostics
                );
                let ast = output.ast.unwrap();
                let start = text.find(marker).unwrap();
                assert_eq!(
                    owner(&ast, StandaloneDiagnosticAnnotation, start),
                    Some(ProofBlock)
                );
                assert_eq!(
                    owner(&ast, Token, start + diagnostic.len() - 1),
                    Some(StandaloneDiagnosticAnnotation)
                );
                assert_eq!(
                    owner(&ast, Token, text.find("end;").unwrap()),
                    Some(ProofBlock)
                );
                assert_eq!(
                    owner(&ast, FunctorDefinition, text.find("func Later").unwrap()),
                    Some(DefinitionBlockItem)
                );
            }
            for opener in ["(", "f(g(", "[", "{"] {
                for target in ["(a,b)", "a", "a.x"] {
                    let text = format!(
                        "definition algorithm act() -> set do {marker}({opener}  {target} := z; end; end;\n"
                    );
                    fixture.write("src/recovery.miz", &text);
                    let output =
                        run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);
                    assert!(!output.diagnostics.is_empty());
                    let ast = output.ast.unwrap();
                    let start = text.find(" := ").unwrap() - target.len();
                    assert_eq!(
                        owner(&ast, AssignmentStatement, start),
                        Some(AlgorithmStatementList),
                        "{text}"
                    );
                    assert_eq!(
                        owner(&ast, Token, text.rfind("end;").unwrap()),
                        Some(DefinitionBlockItem)
                    );
                }
            }
        }
        let text = "theorem P: thesis proof @[blue(x, x = z by Ref; end;\n";
        fixture.write("src/recovery.miz", text);
        let output = run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);
        assert!(!output.diagnostics.is_empty());
        assert_eq!(
            owner(&output.ast.unwrap(), CompactStatement, 34),
            Some(ProofBlock)
        );
    }

    #[test]
    fn hostless_annotations_and_wrong_block_content_are_diagnosed() {
        use mizar_frontend::orchestration::DiagnosticLocation;
        let fixture = PackageFixture::new();
        for (text, start) in [
            ("@show_resolution", 0),
            ("@[bad(", 0),
            ("@tag(x)", 0),
            ("definition @eval(x) end;", 11),
            ("registration @eval(x) end;", 13),
            ("definition @show_type(x) end;", 11),
            ("registration @show_type(x) end;", 13),
            ("definition thus thesis; end;", 11),
            ("registration thus thesis; end;", 13),
        ] {
            fixture.write("src/recovery.miz", text);
            let output = run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);
            assert!(
                output.diagnostics.iter().any(
                    |d| matches!(d.location, DiagnosticLocation::SourceRange(r) if r.start == start)
                ),
                "{text}"
            );
        }
    }

    #[test]
    fn interrupted_attachments_keep_the_earlier_proof_close() {
        use SyntaxKind::*;
        use mizar_frontend::orchestration::DiagnosticLocation;
        let fixture = PackageFixture::new();
        let prime = "definition func Prime: h -> set means it = z; ";
        let unique = format!("{prime}existence; uniqueness proof ");
        let existence = format!("{prime}existence proof ");
        for (prefix, intro, kind) in [
            (existence.as_str(), "type A = set;", TypeAliasDeclaration),
            (&unique, "type A = set;", TypeAliasDeclaration),
            (&unique, "let w be set;", LetStatement),
            (&unique, "assume R: thesis;", AssumptionStatement),
            (&unique, "Seen: thesis; let w be set;", LetStatement),
            (
                &unique,
                "Seen: thesis; assume H: thesis;",
                AssumptionStatement,
            ),
            (
                "theorem P: thesis proof ",
                "type A = set;",
                TypeAliasDeclaration,
            ),
            (
                "theorem P: thesis proof now ",
                "type A = set;",
                TypeAliasDeclaration,
            ),
        ] {
            let parent = if prefix.ends_with("now ") {
                NowStatement
            } else {
                ProofBlock
            };
            let suffix = if prefix == existence {
                " uniqueness;"
            } else {
                ""
            };
            let outer = if prefix.starts_with("definition") {
                " func Later: g -> set equals z; end;"
            } else if parent == NowStatement {
                " end;"
            } else {
                ""
            };
            for (marker, statement) in [
                ("@eval(x)", StandaloneDiagnosticAnnotation),
                ("@show_type(y)", StandaloneDiagnosticAnnotation),
                (
                    "@eval(f(x,y)) @show_type(z)",
                    StandaloneDiagnosticAnnotation,
                ),
                ("@eval(x qua set)", StandaloneDiagnosticAnnotation),
                ("x = y by Ref;", CompactStatement),
                ("K: z = z;", CompactStatement),
                ("f(z) = z;", CompactStatement),
            ] {
                for later in [
                    "",
                    " definition",
                    " registration",
                    " theorem Open: thesis proof",
                ] {
                    for fault in [
                        "@flag(",
                        "@[blue(",
                        "@proof_hint(",
                        "@suppress(",
                        "@latex(",
                        "@show_resolution(",
                        "@show_thesis(",
                        "@tag @flag(",
                        "@[blue(y",
                    ] {
                        let ordinary = if statement == CompactStatement {
                            format!("{:<width$}", "take ;", width = fault.len())
                        } else {
                            format!("{:<width$}(", "take", width = fault.len() - 1)
                        };
                        for (body, broken) in [
                            (fault, true),
                            (&ordinary, true),
                            ("@flag(x) thus thesis;", false),
                        ] {
                            let text = format!(
                                "{prefix}{intro} {body} {marker} end;{suffix}{outer} theorem After: z = z;{later}\n"
                            );
                            fixture.write("src/recovery.miz", &text);
                            let output = run_frontend(
                                &fixture,
                                "src/recovery.miz",
                                ProviderSchedule::InOrder,
                            );
                            let start = prefix.len() + intro.len() + 1;
                            let resume = start + body.len() + 1;
                            let close = resume + marker.len() + 1;
                            let after = text.find("theorem After").unwrap();
                            let local_error = output.diagnostics.iter().any(|d| {
                                matches!(d.location, DiagnosticLocation::SourceRange(r)
                                    if (start..=resume).contains(&r.start))
                            });
                            assert_eq!(local_error, broken, "{text} {:?}", output.diagnostics);
                            let ast = output.ast.unwrap();
                            let pos = prefix.len() + intro.find("; ").map_or(0, |i| i + 2);
                            assert_eq!(owner(&ast, kind, pos), Some(parent), "{text}");
                            assert_eq!(owner(&ast, statement, resume), Some(parent), "{text}");
                            assert_eq!(owner(&ast, Token, close), Some(parent), "{text}");
                            assert!(
                                ast.node_views().any(|n| n.syntax_kind() == ProofBlock
                                    && n.range().start == text.find("proof").unwrap()
                                    && n.range().end
                                        == close + if parent == NowStatement { 8 } else { 3 }),
                                "{text}"
                            );
                            if let Some(pos) = text.find("func Later") {
                                assert_eq!(
                                    owner(&ast, Token, close + 3),
                                    Some(CorrectnessCondition),
                                    "{text}"
                                );
                                assert_eq!(
                                    owner(&ast, FunctorDefinition, pos),
                                    Some(DefinitionBlockItem),
                                    "{text}"
                                );
                                assert_eq!(
                                    owner(&ast, Token, after - 5),
                                    Some(DefinitionBlockItem),
                                    "{text}"
                                );
                            }
                            assert_eq!(owner(&ast, TheoremItem, after), Some(ItemList), "{text}");
                        }
                    }
                }
            }
        }
    }

    // Compare each fault to its own ordinary error and to its local repair.
    #[test]
    fn annotation_damage_preserves_the_ordinary_close_and_suffix() {
        use SyntaxKind::*;
        use mizar_frontend::orchestration::DiagnosticLocation;
        let fixture = PackageFixture::new();
        let check = |prefix: &str, fault: &str, ordinary: &str, repair: &str, tail: &str| {
            assert_eq!(fault.len(), ordinary.len(), "{fault} vs {ordinary}");
            for (body, broken) in [(fault, true), (ordinary, true), (repair, false)] {
                let text = format!("{prefix}{body} {tail}\n");
                fixture.write("src/recovery.miz", &text);
                let output = run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);
                let ast = output.ast.unwrap();
                let end = prefix.len() + body.len() + 1;
                let bad = text.find("= ;");
                let at = |r: std::ops::RangeInclusive<usize>| {
                    output.diagnostics.iter().any(|d|
                    matches!(d.location,DiagnosticLocation::SourceRange(loc) if r.contains(&loc.start)))
                };
                assert_eq!(
                    at(prefix.len()..=end),
                    broken,
                    "{text} {:?}",
                    output.diagnostics
                );
                if let Some(bad) = bad {
                    assert!(at(bad + 2..=bad + 2), "{text}");
                } else {
                    assert_eq!(
                        output.diagnostics.len(),
                        usize::from(broken) + usize::from(body.starts_with("take")),
                        "{text} {:?}",
                        output.diagnostics
                    );
                }
                assert!(
                    !at(text.find("proof").unwrap()..=prefix.len() - 1),
                    "{text}"
                );
                let proof = ast
                    .node_views()
                    .find(|n| n.syntax_kind() == ProofBlock)
                    .unwrap();
                assert_eq!(proof.range().end, end + 3, "{text}");
                assert!(
                    proof
                        .child_views()
                        .any(|n| n.range().start == prefix.len() && n.range().end <= end),
                    "{text}"
                );
                let clause = if prefix.starts_with("theorem") {
                    TheoremItem
                } else {
                    CorrectnessCondition
                };
                for (pos, parent) in [(end, ProofBlock), (end + 3, clause)] {
                    assert_eq!(owner(&ast, Token, pos), Some(parent), "{text}");
                }
                if let Some(pos) = text.find("func Later") {
                    assert_eq!(
                        owner(&ast, FunctorDefinition, pos),
                        Some(DefinitionBlockItem),
                        "{text}"
                    );
                    let close = pos + text[pos..].find("end;").unwrap();
                    for pos in [close, close + 3] {
                        assert_eq!(owner(&ast, Token, pos), Some(DefinitionBlockItem), "{text}");
                    }
                }
                for item in ["theorem Bad", "theorem After"]
                    .into_iter()
                    .filter(|item| text.contains(item))
                {
                    assert_eq!(
                        owner(&ast, TheoremItem, text.find(item).unwrap()),
                        Some(ItemList),
                        "{text}"
                    );
                }
                if broken && body.trim_end().ends_with(')') {
                    let close = prefix.len() + body.trim_end().len() - 1;
                    assert!(
                        proof
                            .child_views()
                            .any(|n| n.range().start == prefix.len() && n.range().end == close + 1),
                        "{text}"
                    );
                }
            }
        };
        let unique = "definition uniqueness proof ";
        let later =
            "end; func Later: g -> set equals z; end; theorem Bad: z = ; theorem After: z = z;";
        for (prefix, tail) in [
            ("theorem P: thesis proof ", "end;"),
            (
                "definition func Prime: h -> set means it = z; existence; uniqueness proof ",
                "end; func Later: g -> set equals z; end; theorem After: z = z;",
            ),
            (
                "definition func Prime: h -> set means it = z; existence proof ",
                "end; uniqueness; func Later: g -> set equals z; end; theorem After: z = z;",
            ),
        ] {
            for marker in ["@eval", "@show_type"] {
                for extra in [
                    "x qua set",
                    "x qua object",
                    "x qua expr",
                    "x qua expr of set",
                    "x qua Box[set]",
                    "x qua Box of set",
                    "x qua Box over set",
                    "x qua Box[Pair[set,object],set]",
                    "x qua obj",
                    "(x qua set)",
                    "f(y qua set)",
                    "x qua set qua object",
                ] {
                    let fault = format!("{marker}(x, {extra})");
                    let width = (marker.len() - 1).max("take ".len());
                    let spaces = fault.len() - width - "f(x,)".len();
                    let ordinary = format!("{:<width$}f(x,{:spaces$})", "take", "");
                    check(prefix, &fault, &ordinary, &format!("{marker}(x)"), tail);
                }
            }
        }
        let unclosed = format!("{later}definition");
        let closed = format!("{later}definition end;");
        for (prefix, tail) in [
            (
                "definition uniqueness proof type A = set; ",
                unclosed.as_str(),
            ),
            ("definition existence proof type A = set; ", &unclosed),
            ("definition uniqueness proof assume H: z = z; ", &unclosed),
            ("definition uniqueness proof let w be set; ", &unclosed),
            (
                "theorem P: thesis proof type A = set; ",
                "end; theorem Bad: z = ; theorem After: z = z;definition",
            ),
            ("definition uniqueness proof type A = set; ", &closed),
            (unique, &unclosed),
            (
                "definition uniqueness proof thus thesis; @note let w be set; ",
                &unclosed,
            ),
            (
                "definition uniqueness proof @show_resolution assume H: z = z; ",
                &unclosed,
            ),
            (
                "definition uniqueness proof @note type A = set; ",
                &unclosed,
            ),
        ] {
            for (marker, value, repair) in [
                ("@eval", "z", "@eval(z)"),
                ("@show_type", "z", "@show_type(z)"),
                ("@show_resolution", "z", "@show_resolution thus thesis;"),
                ("@show_thesis", "z", "@show_thesis thus thesis;"),
                (
                    "@proof_hint",
                    "timeout:1",
                    "@proof_hint(timeout:1) thus thesis;",
                ),
                ("@latex", "\"z\"", "@latex(\"z\") thus thesis;"),
                ("@suppress", "z", "@suppress(z) thus thesis;"),
                ("@note", "z", "@note(z) thus thesis;"),
                ("@[mark", "z", "@[mark(z)] thus thesis;"),
                ("@note @eval", "z", "@note @eval(z)"),
                ("@[mark] @show_type", "z", "@[mark] @show_type(z)"),
            ] {
                for (damage, control) in [
                    ("", ""),
                    ("(", "("),
                    ("()", "()"),
                    (&format!("({value}"), "(z"),
                ] {
                    let fault = format!("{marker}{damage}");
                    let ordinary = format!(
                        "{:<width$}{control}",
                        "take",
                        width = fault.len() - control.len()
                    );
                    check(prefix, &fault, &ordinary, repair, tail);
                }
            }
        }
        check(
            unique,
            "@show_type(z,w)",
            "take     f(z, )",
            "@show_type(z)",
            later,
        );
        check(unique, "@eval(z,w)", "take f(z,)", "@eval(z)", later);
        check(
            "definition uniqueness proof type A = set; ",
            "@eval(f(z)",
            "take (f(z)",
            "@eval(f()) thus thesis;",
            &unclosed,
        );
        for (marker, repair) in [
            ("@show_type", "@show_type(z)"),
            ("@eval", "@eval(z)"),
            ("@show_thesis", "@show_thesis thus thesis;"),
            ("@show_resolution", "@show_resolution thus thesis;"),
            ("@note", "@note(z) thus thesis;"),
            ("@[mark", "@[mark(z)] thus thesis;"),
            ("@proof_hint", "@proof_hint(timeout:1) thus thesis;"),
            ("@latex", "@latex(\"z\") thus thesis;"),
            ("@suppress", "@suppress(z) thus thesis;"),
        ] {
            for args in [
                "",
                ",",
                ",z",
                "z,",
                "z,,w",
                "z,w",
                "z,f(w)",
                "z w",
                "timeout:",
                "x, x qua set",
                "x, x qua expr of set",
                "x, x qua Box[set]",
                "x, x qua Box of set",
            ] {
                if args == "z,w" && matches!(marker, "@note" | "@[mark") {
                    continue;
                }
                let bracket = if marker == "@[mark" { "]" } else { "" };
                let fault = format!("{marker}({args}){bracket}");
                let control = if fault.len() < 10 {
                    "take ()"
                } else {
                    "take f(z,)"
                };
                let ordinary = format!(
                    "take{}{}",
                    " ".repeat(fault.len() - control.len()),
                    &control[4..]
                );
                check(unique, &fault, &ordinary, repair, later);
            }
        }
    }

    #[test]
    fn broken_attachments_hand_back_the_next_head() {
        use SyntaxKind::*;
        use mizar_frontend::orchestration::DiagnosticLocation;
        let fixture = PackageFixture::new();
        let check =
            |before: &str, fault: &str, ordinary: &str, repair: &str, tail: &str, parent| {
                assert_eq!(fault.len(), ordinary.len());
                let mut expected = None;
                for (fragment, broken) in [(repair, false), (ordinary, true), (fault, true)] {
                    let sep = if tail.starts_with('\n') { "" } else { " " };
                    let text = format!(
                        "{before}{fragment}{sep}{tail} theorem Bad: z = ; theorem After: z = z;\n"
                    );
                    fixture.write("src/recovery.miz", &text);
                    let output =
                        run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);
                    let ast = output
                        .ast
                        .unwrap_or_else(|| panic!("{text} {:?}", output.diagnostics));
                    let start = before.len() + fragment.len() + 1;
                    let bad = text.find("= ; theorem After").unwrap() + 2;
                    let orphan = tail.starts_with("compatibility;");
                    if orphan {
                        let misplaced = output
                            .diagnostics
                            .iter()
                            .find(|d| d.message.contains("compatibility"))
                            .expect("orphan compatibility must be diagnosed");
                        let DiagnosticLocation::SourceRange(range) = misplaced.location else {
                            panic!("expected clause span");
                        };
                        assert_eq!(range.start, start, "{text}");
                    }
                    let error = |lo, hi| {
                        output.diagnostics.iter().any(|d| {
                            !d.message.contains("compatibility")
                                && matches!(d.location,
                    DiagnosticLocation::SourceRange(r) if lo<=r.start && r.start<=hi)
                        })
                    };
                    assert_eq!(
                        error(before.len(), start),
                        broken,
                        "{text} {:?}",
                        output.diagnostics
                    );
                    assert!(error(bad, bad), "{text}");
                    let singleton = tail.starts_with("(w) :=");
                    if singleton {
                        assert!(
                            error(start + 2, start + 2),
                            "{text} {:?}",
                            output.diagnostics
                        );
                    }
                    if !broken {
                        assert_eq!(
                            output.diagnostics.len(),
                            1 + usize::from(singleton) + usize::from(orphan),
                            "{text} {:?}",
                            output.diagnostics
                        );
                    }
                    for item in ["theorem Bad", "theorem After"] {
                        assert_eq!(
                            owner(&ast, TheoremItem, text.find(item).unwrap()),
                            Some(ItemList),
                            "{text}"
                        );
                    }
                    if let Some(later) = text.find("func Later") {
                        assert_eq!(
                            owner(&ast, FunctorDefinition, later),
                            Some(DefinitionBlockItem),
                            "{text}"
                        );
                    }
                    let head = ast
                        .node_views()
                        .filter(|n| n.syntax_kind() == parent)
                        .flat_map(|n| n.child_views())
                        .find(|n| n.range().start == start && n.range().end > start)
                        .unwrap_or_else(|| panic!("{text} {parent:?} {:?}", output.diagnostics));
                    if tail.trim_start().starts_with("consider ") {
                        assert_eq!(head.syntax_kind(), ConsiderStatement, "{text}");
                    }
                    if tail.contains(":= f(z);") {
                        assert_eq!(head.syntax_kind(), AssignmentStatement, "{text}");
                        assert_eq!(
                            head.range().end,
                            start + tail.find(';').unwrap() + 1,
                            "{text}"
                        );
                    }
                    let actual = (head.syntax_kind(), head.range().end - start);
                    assert_eq!(*expected.get_or_insert(actual), actual, "{text}");
                    if matches!(head.syntax_kind(), CaseItem | SupposeItem) {
                        let branches: Vec<_> = ast
                            .node_views()
                            .filter(|n| n.syntax_kind() == head.syntax_kind())
                            .map(|n| (n.range().start, n.range().end))
                            .collect();
                        assert_eq!(
                            branches,
                            [
                                (40, before.len() + fragment.trim_end().len()),
                                (start, start + tail.find("end;").unwrap() + 4)
                            ],
                            "{text}"
                        );
                    }
                }
            };
        for fault in ["@[blue(", "@[first,blue("] {
            let ordinary = format!("{:<width$}(", "take", width = fault.len() - 1);
            for (fragment, broken) in [(fault, true), (&ordinary, true), ("", false)] {
                let prefix = "theorem P: thesis proof ";
                let space = if broken { " " } else { "" };
                let text = format!(
                    "{prefix}{fragment}{space}consider x being set such that x = x by Ref; end;\n"
                );
                fixture.write("src/recovery.miz", &text);
                let output = run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);
                let start = text.find("consider").unwrap();
                assert_eq!(
                    output.diagnostics.iter().any(|d| {
                        matches!(d.location, DiagnosticLocation::SourceRange(r) if r.start==start)
                    }),
                    broken,
                    "{text} {:?}",
                    output.diagnostics
                );
                let ast = output.ast.unwrap();
                assert_eq!(owner(&ast, ConsiderStatement, start), Some(ProofBlock));
                let end = text.find("end;").unwrap();
                assert_eq!(owner(&ast, Token, end), Some(ProofBlock));
                assert_eq!(owner(&ast, Token, end + 3), Some(TheoremItem));
            }
        }
        for site in ALGORITHM_LISTS {
            let (before, after) = site.split_once('#').unwrap();
            for (fault, repair) in [
                ("@eval(  ", "@eval((z))"),
                ("@show_type(", "@show_type((z))"),
            ] {
                for target in ["(w,q)", "(w,q,r)", "(w)", "w", "w.carrier"] {
                    check(
                        &format!("definition algorithm act() -> set do {before}"),
                        fault,
                        &format!("{:<width$}", "assert ;", width = fault.len()),
                        repair,
                        &format!(
                            "{target} := f(z);{after} end; func Later: g -> set equals z; end;"
                        ),
                        AlgorithmStatementList,
                    );
                }
            }
        }
        for branch in ["case", "suppose"] {
            let start = format!("theorem P: thesis proof per cases by F; {branch} thesis; ");
            for marker in [
                "@note(",
                "@show_resolution(",
                "@proof_hint(",
                "@show_thesis(",
                "@latex(",
                "@suppress(",
                "@[mark(",
                "@eval(",
                "@show_type(",
            ] {
                let width = marker.len();
                let repair = if matches!(marker, "@eval(" | "@show_type(") {
                    "@eval(z) end;"
                } else {
                    "@note(z) thus thesis; end;"
                };
                check(
                    &start,
                    marker,
                    &format!("{:<width$}", "take ("),
                    repair,
                    &format!("{branch} thesis; end; end;"),
                    CaseReasoningStatement,
                );
            }
        }
        for host in ["type A = set;", "thus thesis;"] {
            check(
                "definition uniqueness proof ",
                "@note(",
                "take (",
                "@note(z) thus thesis;",
                &format!("{host} end; func Later: g -> set equals z; end;"),
                ProofBlock,
            );
        }
        check(
            "theorem P: thesis; ",
            "@[alpha,]     ",
            "type A = T[z,]",
            "@[alpha] theorem Good: thesis;",
            "@show_resolution theorem Next: z = z;",
            ItemList,
        );
        for host in [
            "type A = set;",
            "thus thesis;",
            "hence thesis;",
            "then thus thesis;",
            "now end;",
            "N: now end;",
            "hereby end;",
            "per cases; case thesis; end;",
            "let x be set;",
            "assume H: z = z;",
            "given v be set such that v = z;",
            "take z;",
            "set q = z;",
            "consider b be set such that b = z by Fact;",
            "consider x being set such that x = x by Ref;",
            "reconsider x as set by Ref;",
            "x = y by Ref;",
            "f(z) = z;",
            "x = y proof thus thesis; end;",
            "reconsider v = z as set;",
            "deffunc h(u being set) -> set equals u;",
            "defpred p(u being set) means u = u;",
            "sorry;",
            "L: z = z;",
            "z = z;",
            "z = z by Fact .= z by Fact;",
            "(z = z);",
            "thesis;",
            "not thesis;",
            "for z being object holds z = z;",
            "@eval(z)",
            "@show_type(z)",
            "@show_resolution thus thesis;",
            "@[mark] thus thesis;",
        ] {
            check(
                "draft theorem P: thesis proof ",
                "@note(",
                "take ;",
                "@note(z) thus thesis;",
                &format!("{host} end;"),
                ProofBlock,
            );
            for sep in ["", "\n"] {
                check(
                    "draft theorem Vale: thesis proof ",
                    "@[blue(",
                    if host.starts_with("consider ") {
                        "take  ("
                    } else {
                        "take ; "
                    },
                    "take z;",
                    &format!("{sep}{host} end;"),
                    ProofBlock,
                );
            }
        }
        for host in [
            "theorem Q: thesis;",
            "lemma Q: thesis;",
            "draft theorem Q: thesis;",
            "open lemma Q: thesis;",
            "assumed theorem Q: thesis;",
            "public theorem Q: thesis;",
            "private lemma Q: thesis;",
            "definition end;",
            "registration end;",
            "reserve x for set;",
            "type B = set;",
            "infix_operator(\"+\", left, 10);",
            "prefix_operator(\"+\", 10);",
            "postfix_operator(\"+\", 10);",
            "synonym h for f;",
            "antonym h for f;",
        ] {
            check(
                "theorem P: thesis; ",
                "@[alpha,]     ",
                "type A = T[z,]",
                "@[alpha] theorem Good: thesis;",
                host,
                ItemList,
            );
        }
        for host in [
            "let w be set;",
            "assume H: z = z;",
            "type B = set;",
            "theorem Q: thesis;",
            "func F: f -> set equals z;",
            "pred P: p means thesis;",
            "mode M: Simple is set;",
            "attr A: x is nice means thesis;",
            "algorithm f() do return z; end;",
            "struct S where field x -> set; end;",
            "inherit X extends Y where field f from f; end;",
            "redefine func F: f x -> set equals x; coherence by Fact;",
            "property M.simple means thesis; existence; uniqueness;",
            "existence;",
            "uniqueness;",
            "coherence;",
            "compatibility;",
            "consistency;",
            "reducibility;",
            "symmetry;",
            "asymmetry;",
            "connectedness;",
            "reflexivity;",
            "irreflexivity;",
            "commutativity;",
            "idempotence;",
            "involutiveness;",
            "projectivity;",
            "sethood;",
        ] {
            check(
                if host.starts_with("property ") {
                    "import alpha; definition let M be +*+; "
                } else {
                    "definition "
                },
                "@note(         ",
                "type A = T[z,];",
                "type A = set;",
                &format!("{host} end;"),
                DefinitionBlockItem,
            );
        }
        for host in [
            "let w be set;",
            "cluster X: non +*+ set; existence;",
            "reduce X: f(z) to z; reducibility;",
        ] {
            check(
                "import alpha; registration ",
                "@note(   ",
                "let x be;",
                "let x be set;",
                &format!("{host} end;"),
                RegistrationBlockItem,
            );
        }
        check(
            "definition algorithm f() do if thesis do ",
            "@note(  ",
            "assert ;",
            "assert thesis;",
            "else break; end; end; end;",
            IfStatement,
        );
        for host in [
            "type B = set;",
            "if thesis do break; end;",
            "while thesis do break; end;",
            "for i in xs do break; end;",
            "for i = 1 to 2 do break; end;",
            "match z do case z do break; end; end;",
            "assert thesis;",
            "break;",
            "continue;",
            "return z;",
            "fail(\"x\");",
            "var x := z;",
            "const x := z;",
            "ghost var x := z;",
            "x := z;",
            "x.y := z;",
            "(x,y) := z;",
        ] {
            check(
                "definition algorithm f() do ",
                "@note(  ",
                "assert ;",
                "assert thesis;",
                &format!("{host} end; end;"),
                AlgorithmStatementList,
            );
        }
    }

    #[test]
    fn damaged_annotations_recover_inside_the_proof_at_the_ordinary_boundary() {
        use SyntaxKind::*;
        use mizar_syntax::{SurfaceNodeKind, SyntaxRecoveryKind};
        let fixture = PackageFixture::new();
        let check =
            |body: &str, tail: &str, kind, insertion: bool| {
                let text =
                    format!("{FIRST}{body}{tail}end;\ntheorem Bad: z = ;\ntheorem After: z = z;\n");
                fixture.write("src/recovery.miz", &text);
                let output = run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);
                let ast = output.ast.unwrap();
                let proof = ast
                    .node_views()
                    .find(|n| n.syntax_kind() == ProofBlock)
                    .unwrap();
                let close = text.rfind("\nend;\n").unwrap();
                let first = FIRST.len() + body.len() + tail.find("end;").unwrap();
                assert_eq!(
                    (proof.range().start, proof.range().end),
                    (66, first + 3),
                    "{text}"
                );
                assert_eq!(owner(&ast, kind, FIRST.len()), Some(ProofBlock), "{text}");
                for (at, host) in [
                    (first, ProofBlock),
                    (first + 3, CorrectnessCondition),
                    (close + 1, DefinitionBlockItem),
                    (close + 4, DefinitionBlockItem),
                ] {
                    assert!(
                        ast.node_views().any(|n| n.syntax_kind() == host
                            && n.child_views()
                                .any(|c| c.syntax_kind() == Token && c.range().start == at)),
                        "{text} {at}"
                    );
                }
                for (marker, node, host) in [
                    ("thus thesis", ConclusionStatement, ProofBlock),
                    ("@show_resolution type", AnnotatedStatement, ProofBlock),
                    ("type B", TypeAliasDeclaration, AnnotatedStatement),
                    ("func Later", FunctorDefinition, DefinitionBlockItem),
                    ("theorem Bad", TheoremItem, ItemList),
                    ("theorem After", TheoremItem, ItemList),
                ] {
                    if let Some(at) = text.find(marker) {
                        assert_eq!(owner(&ast, node, at), Some(host), "{text}");
                    }
                }
                assert!(
                    !ast.node_views().any(|n| matches!(
                        n.kind(),
                        SurfaceNodeKind::ErrorRecovery(SyntaxRecoveryKind::MissingEnd)
                    )),
                    "{text}"
                );
                if insertion {
                    let at = FIRST.len() + body.len() + tail.len() - tail.trim_start().len();
                    let mut pending = vec![
                        proof
                            .child_views()
                            .find(|n| n.range().start == FIRST.len())
                            .unwrap(),
                    ];
                    let mut found = false;
                    while let Some(n) = pending.pop() {
                        found |= n.syntax_kind() == ErrorRecovery
                            && n.range().start == at
                            && n.range().end == at;
                        pending.extend(n.child_views());
                    }
                    assert!(found, "{text}");
                }
                let bad = text.find(";\ntheorem After").unwrap();
                assert!(output.diagnostics.iter().any(|d| matches!(
                    d.location, mizar_frontend::orchestration::DiagnosticLocation::SourceRange(r)
                    if r.start == bad
                )), "{text}");
                assert_eq!(
                    output.diagnostics.len() == 1,
                    matches!(body, "@eval(z)" | "set q = z"),
                    "{text}"
                );
            };
        let end = "\nend;\n";
        let semi = ";\nthus thesis;\nend;\nfunc Later: g -> T equals z;\n";
        let alias = "\n@show_resolution type B = T;\nend;\nfunc Later: g -> T equals z;\n";
        for (tail, fault, ordinary, kind) in [
            (end, "@eval(z", "take (z", TakeStatement),
            (end, "@eval", "set q =", SetStatement),
            (semi, "@eval(z", "set q = f(z", SetStatement),
            (alias, "@eval", "now end", NowStatement),
        ] {
            check(ordinary, tail, kind, kind != NowStatement && tail != semi);
            check(fault, tail, StandaloneDiagnosticAnnotation, true);
            if tail == semi {
                check("set q = z", tail, SetStatement, false);
            } else {
                check("@eval(z)", tail, StandaloneDiagnosticAnnotation, false);
            }
        }
        for marker in ["@eval", "@show_type"] {
            for nested in ["(f(g(z)", "(f(", "(f(z,"] {
                let fault = format!("{marker}{nested}");
                let width = fault.len();
                let control = format!("take {nested}");
                check(&format!("{control:width$}"), end, TakeStatement, true);
                check(&fault, end, StandaloneDiagnosticAnnotation, true);
                check(&fault, alias, StandaloneDiagnosticAnnotation, true);
            }
        }
        for (marker, value) in [
            ("@eval", "z"),
            ("@show_type", "z"),
            ("@show_thesis", "z"),
            ("@show_resolution", "z"),
            ("@proof_hint", "timeout:1"),
            ("@latex", "\"z\""),
            ("@suppress", "z"),
            ("@tag", "z"),
            ("@[mark", "z"),
            ("@tag @eval", "z"),
            ("@[mark] @show_type", "z"),
            ("@[mark] @tag", "z"),
        ] {
            let kind = if matches!(marker, "@eval" | "@show_type") {
                StandaloneDiagnosticAnnotation
            } else {
                AnnotatedStatement
            };
            for (damage, control, ordinary) in [
                ("", "set q =", SetStatement),
                ("(", "take (", TakeStatement),
                (&format!("({value}"), "take (z", TakeStatement),
            ] {
                let fault = format!("{marker}{damage}");
                let width = fault.len().max(control.len());
                for tail in [end, semi] {
                    check(&format!("{control:width$}"), tail, ordinary, true);
                    check(&format!("{fault:width$}"), tail, kind, true);
                }
                // A complete argumentless prefix may stack with the alias prefix.
                if !damage.is_empty()
                    || !matches!(
                        marker,
                        "@tag" | "@show_thesis" | "@show_resolution" | "@[mark] @tag"
                    )
                {
                    check(&format!("{fault:width$}"), alias, kind, true);
                }
            }
        }
    }

    #[test]
    fn uniqueness_local_alias_preserves_the_proof_and_following_functor() {
        use SyntaxKind::*;
        let fixture = PackageFixture::new();
        for (body, kind) in [
            ("set y = x;", SetStatement),
            ("type A = T;", TypeAliasDeclaration),
        ] {
            let text = format!("{FIRST}{body}\nend;\nend;\n");
            let (output, _) = capture(&fixture, &text);
            assert!(output.diagnostics.is_empty(), "{text}");
            let ast = output.ast.unwrap();
            let proof = ast
                .node_views()
                .find(|n| n.syntax_kind() == ProofBlock)
                .unwrap();
            assert_eq!(proof.range().end, text.find("end;").unwrap() + 3);
            let children = proof.child_views().collect::<Vec<_>>();
            assert_eq!(children.len(), 3);
            assert_eq!(children[1].syntax_kind(), kind);
            assert_eq!(
                &text[children[1].range().start..children[1].range().end],
                body
            );
        }

        // The quantified binder inside the type argument needs the import
        // prelude or a preceding alias in both lookahead and the real parse.
        let alias = "type A = Family[{x where x is set : for y being E holds x = y}];";
        for (prelude, start, parent) in [
            ("import alpha, beta;", "definition", DefinitionBlockItem),
            (
                "import alpha, beta;",
                "theorem Law: thesis proof",
                ProofBlock,
            ),
            ("type E = set;", "theorem Law: thesis proof", ProofBlock),
        ] {
            let text = format!("{prelude} {start} {alias} end;");
            fixture.write("src/recovery.miz", &text);
            let output = run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);
            assert!(
                output.diagnostics.is_empty(),
                "{text} {:?}",
                output.diagnostics
            );
            let ast = output.ast.unwrap();
            assert_eq!(
                owner(&ast, TypeAliasDeclaration, text.find(alias).unwrap()),
                Some(parent)
            );
        }
        for body in [
            "type A = T;\nlet x be T;\nassume x = x;",
            "type A = T;\n@show_type(x)\n@eval(x)\n@show_resolution let x be T;\nassume x = x;",
            "@show_type(x)\n@eval(x)\n@[mark] type A = T;\n@eval(x)\n@show_type(x)\n\
             @show_resolution let x be T;\n@[mark] assume x = x;",
            "@show_resolution let x be T;\n@eval(x)\ntype A = T;\n@show_type(x)\n@[mark] assume x = x;",
        ] {
            let text = format!(
                "import alpha, beta;\ntheorem Before: z = z;\n{FIRST}Seen: z = z;\n\
                {body}\nthus Done: x = x by Before;\nend;\nfunc Later: g -> T equals z;\nend;\ntheorem After: z = z;\n"
            );
            let (output, _) = capture(&fixture, &text);
            assert!(
                output.diagnostics.is_empty(),
                "{text} {:?}",
                output.diagnostics
            );
            let ast = output.ast.unwrap();
            let alias = text.find("type A").unwrap();
            let parent = if body.contains("@[mark] type") {
                AnnotatedStatement
            } else {
                ProofBlock
            };
            assert_eq!(owner(&ast, TypeAliasDeclaration, alias), Some(parent));
            for (kind, start, parent) in [
                (ConclusionStatement, "thus Done", ProofBlock),
                (FunctorDefinition, "func Later", DefinitionBlockItem),
                (TheoremItem, "theorem After", ItemList),
            ] {
                assert_eq!(owner(&ast, kind, text.find(start).unwrap()), Some(parent));
            }
        }
    }

    #[test]
    fn uniqueness_recovery_keeps_empty_diagnostic_arguments_in_the_proof() {
        use SyntaxKind::*;
        use mizar_frontend::orchestration::DiagnosticCode;
        use mizar_syntax::{SurfaceNodeKind, SyntaxRecoveryKind};
        let fixture = PackageFixture::new();
        for (body, kind, missing) in [
            ("set u =", SetStatement, Some(80)),
            ("@eval(x)", StandaloneDiagnosticAnnotation, None),
            ("@eval()", StandaloneDiagnosticAnnotation, Some(78)),
            ("@show_type()", StandaloneDiagnosticAnnotation, Some(83)),
        ] {
            let text = format!("{FIRST}{body}\nend;\nend;\n");
            fixture.write("src/recovery.miz", &text);
            let output = run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);
            let ast = output.ast.unwrap();
            assert_eq!(owner(&ast, kind, 72), Some(ProofBlock), "{text}");
            for (kind, end) in [
                (ProofBlock, text.find("end;").unwrap() + 3),
                (DefinitionBlockItem, text.len() - 1),
            ] {
                assert_eq!(
                    ast.node_views()
                        .find(|n| n.syntax_kind() == kind)
                        .unwrap()
                        .range()
                        .end,
                    end
                );
            }
            let errors = ast
                .node_views()
                .filter_map(|n| match n.kind() {
                    SurfaceNodeKind::ErrorRecovery(k) => Some((*k, n.range().start)),
                    _ => None,
                })
                .collect::<Vec<_>>();
            assert_eq!(
                errors,
                missing
                    .map(|at| (SyntaxRecoveryKind::MissingTerm, at))
                    .as_slice()
            );
            assert_eq!(output.diagnostics.is_empty(), missing.is_none());
            if let (StandaloneDiagnosticAnnotation, Some(at)) = (kind, missing) {
                assert_eq!(output.diagnostics.len(), 1);
                assert_eq!(
                    output.diagnostics[0].code,
                    DiagnosticCode::Syntax("malformed_term_expression".into())
                );
                assert_eq!(owner(&ast, ErrorRecovery, at), Some(kind));
            }
        }

        let text = format!(
            "import alpha, beta;\ntheorem Before: z = z;\n{FIRST}Seen: z = z;\n\
             @show_resolution let x be T;\nassume x = x;\nthus Done: x = x by Before;\n\
             @eval()\nend;\nfunc Later: g -> T equals z;\nend;\ntheorem After: z = z;\n"
        );
        fixture.write("src/recovery.miz", &text);
        let output = run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);
        assert_eq!(output.diagnostics.len(), 1);
        let ast = output.ast.unwrap();
        for (kind, start, parent) in [
            (AnnotatedStatement, "@show_resolution", ProofBlock),
            (StandaloneDiagnosticAnnotation, "@eval", ProofBlock),
            (FunctorDefinition, "func Later", DefinitionBlockItem),
            (TheoremItem, "theorem After", ItemList),
        ] {
            assert_eq!(owner(&ast, kind, text.find(start).unwrap()), Some(parent));
        }
    }

    #[test]
    fn uniqueness_recovery_returns_the_fresh_definition_prefix() {
        use SyntaxKind::*;
        use mizar_frontend::orchestration::{DiagnosticCode, DiagnosticLocation};
        use mizar_syntax::{SurfaceNodeKind, SyntaxRecoveryKind};
        let fixture = PackageFixture::new();
        for (body, code) in [
            ("set u =", "malformed_term_expression"),
            ("@[mark", "malformed_annotation"),
        ] {
            let text = format!("{FIRST}{body}\n@[fresh] definition end;\n");
            let boundary = text.find("@[fresh]").unwrap();
            fixture.write("src/recovery.miz", &text);
            let output = run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);
            assert!(output.diagnostics.iter().any(|d| d.code == DiagnosticCode::Syntax(code.into())
                && matches!(d.location, DiagnosticLocation::SourceRange(r) if r.start == boundary)));
            let ast = output.ast.unwrap();
            assert_eq!(owner(&ast, DefinitionBlockItem, boundary), Some(ItemList));
            assert_eq!(owner(&ast, Annotation, boundary), Some(DefinitionBlockItem));
            for kind in [ProofBlock, DefinitionBlockItem] {
                let block = ast.node_views().find(|n| n.syntax_kind() == kind).unwrap();
                assert!(block.range().end <= boundary);
                assert!(block.child_views().any(|n| matches!(
                    n.kind(),
                    SurfaceNodeKind::ErrorRecovery(SyntaxRecoveryKind::MissingEnd)
                ) && n.range().start == boundary
                    && n.range().end == boundary));
            }
        }
    }

    // EN §§15.12, 16.8. A truncated proof also loses its source witness.
    #[test]
    fn uniqueness_introductions_preserve_proof_children_and_source_metadata() {
        use SyntaxKind::*;
        let fixture = PackageFixture::new();
        let law = "Law: z = z proof thus thesis; end; ";
        let keep = format!("{law}Keep: z = z proof thus thesis by Law; end; ");
        for (prefix, preceding) in [("", 0), ("Seen: z = z; ", 1), (law, 1), (keep.as_str(), 2)] {
            for annotation in ["", "@[mark] @tag "] {
                for (intro, kind) in [
                    ("let x, y be set;", LetStatement),
                    ("assume H: z = z;", AssumptionStatement),
                ] {
                    let text = format!(
                        "{UNIQUENESS}{prefix}{annotation}{intro} thus thesis; end; {LATER}end; {AFTER}"
                    );
                    let (output, _) = capture(&fixture, &text);
                    assert!(
                        output.diagnostics.is_empty(),
                        "{text} {:?}",
                        output.diagnostics
                    );
                    let ast = output.ast.unwrap();
                    let proof = ast
                        .node_views()
                        .find(|n| {
                            n.syntax_kind() == ProofBlock
                                && n.range().start == UNIQUENESS.len() - "proof ".len()
                        })
                        .unwrap();
                    let statements: Vec<_> = proof
                        .child_views()
                        .filter(|n| n.as_token().is_none())
                        .collect();
                    assert_eq!(statements.len(), preceding + 2);
                    assert!(
                        statements[..preceding]
                            .iter()
                            .all(|n| n.syntax_kind() == CompactStatement)
                    );
                    let mut step = statements[preceding];
                    if !annotation.is_empty() {
                        assert_eq!(step.syntax_kind(), AnnotatedStatement);
                        step = step.child_views().last().unwrap();
                    }
                    assert_eq!(step.syntax_kind(), kind);
                    assert_eq!(&text[step.range().start..step.range().end], intro);
                    assert_eq!(statements[preceding + 1].syntax_kind(), ConclusionStatement);
                    let later = owner(&ast, FunctorDefinition, text.find(LATER).unwrap());
                    let after = owner(&ast, TheoremItem, text.find(AFTER).unwrap());
                    assert_eq!((later, after), (Some(DefinitionBlockItem), Some(ItemList)));
                }
            }
        }
    }

    // EN §§15.12, 16.8, 21.6.1. Neither diagnostic takes a semicolon or a host.
    #[test]
    fn uniqueness_diagnostics_are_separate_proof_statements() {
        use SyntaxKind::*;
        let fixture = PackageFixture::new();
        for diagnostic in ["@eval(z)", "@show_type(z)"] {
            for (before, after, next) in [
                ("let w be set; ", "thus thesis;", ConclusionStatement),
                ("thus thesis; let w be set; ", "", Token),
                ("", "assume H: z = z;", AssumptionStatement),
                ("Seen: z = z; ", "@[mark] let w be set;", AnnotatedStatement),
                (
                    "@[mark] assume H: z = z; ",
                    "@eval(f(z))",
                    StandaloneDiagnosticAnnotation,
                ),
            ] {
                let text =
                    format!("{UNIQUENESS}{before}{diagnostic} {after} end; {LATER}end; {AFTER}");
                let (output, _) = capture(&fixture, &text);
                assert!(output.diagnostics.is_empty(), "{text}");
                let ast = output.ast.unwrap();
                let mut proof = ast
                    .node_views()
                    .find(|n| {
                        n.syntax_kind() == ProofBlock
                            && n.range().start == UNIQUENESS.len() - "proof ".len()
                    })
                    .unwrap()
                    .child_views();
                let node = proof
                    .find(|n| n.range().start == UNIQUENESS.len() + before.len())
                    .unwrap();
                assert_eq!(node.syntax_kind(), StandaloneDiagnosticAnnotation);
                assert_eq!(&text[node.range().start..node.range().end], diagnostic);
                let following = proof.next().unwrap();
                assert_eq!(following.syntax_kind(), next);
                assert_eq!(
                    &text[following.range().start..following.range().end],
                    if after.is_empty() { "end" } else { after }
                );
                assert_eq!(
                    owner(&ast, FunctorDefinition, text.find(LATER).unwrap()),
                    Some(DefinitionBlockItem)
                );
                assert_eq!(
                    owner(&ast, TheoremItem, text.find(AFTER).unwrap()),
                    Some(ItemList)
                );
            }
        }
    }

    #[test]
    fn uniqueness_rejects_broken_diagnostics_and_surplus_ends() {
        use mizar_frontend::orchestration::DiagnosticCode;
        let fixture = PackageFixture::new();
        for marker in ["@eval", "@show_type"] {
            for (tail, code) in [
                ("()", "malformed_term_expression"),
                ("(z", "malformed_annotation"),
                ("(z) end;", "unrecoverable_input"),
            ] {
                let text = format!(
                    "{UNIQUENESS}thus thesis; let w be set; {marker}{tail} end; {LATER}end; {AFTER}"
                );
                fixture.write("src/recovery.miz", &text);
                let output = run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);
                assert!(
                    output
                        .diagnostics
                        .iter()
                        .any(|d| d.code == DiagnosticCode::Syntax(code.into())),
                    "{text}"
                );
            }
        }
    }

    #[test]
    fn uniqueness_lookahead_skips_nested_proofs_and_local_case_lists() {
        use SyntaxKind::*;
        let fixture = PackageFixture::new();
        let text = format!(
            "{UNIQUENESS}assume H: z = z; Law: z = z proof now thus thesis; end; end; \
            per cases; case z = z; thus thesis; end; case z = z; thus thesis; end; \
            @[mark] let w be set; assume Eq: w = w; thus thesis; end; {LATER}end; {AFTER}"
        );
        let (output, _) = capture(&fixture, &text);
        assert!(output.diagnostics.is_empty());
        let ast = output.ast.unwrap();
        for (kind, step) in [
            (AssumptionStatement, "assume H"),
            (CompactStatement, "Law:"),
            (CaseReasoningStatement, "per cases"),
            (AnnotatedStatement, "@[mark]"),
            (AssumptionStatement, "assume Eq"),
        ] {
            assert_eq!(
                owner(&ast, kind, text.find(step).unwrap()),
                Some(ProofBlock)
            );
        }
    }

    // EN §§12.7, 15.12, 16.8, 21.6.1, 22.2.2. Compare only the two closed items.
    #[test]
    fn uniqueness_prefix_survives_edits_to_the_next_definition() {
        use SyntaxKind::*;
        use mizar_frontend::orchestration::{DiagnosticCode, DiagnosticLocation};
        use mizar_session::SourceAnchor;

        let fixture = PackageFixture::new();
        let prefix = |ast: &SurfaceAst| {
            let mut stack: Vec<_> = ast
                .node_views()
                .find(|n| n.syntax_kind() == ItemList)
                .unwrap()
                .child_views()
                .take(2)
                .collect();
            let mut nodes = Vec::new();
            while let Some(n) = stack.pop() {
                nodes.push((
                    n.syntax_kind(),
                    n.range().start,
                    n.range().end,
                    n.children().len(),
                    n.is_recovered(),
                ));
                stack.extend(n.child_views());
            }
            nodes
        };
        for body in [
            "let x, y be set; assume Both: x = z & y = z; thus thesis by Both;",
            "assume H: z = z; Law: z = z proof now thus thesis; end; end; @eval(z) thus thesis;",
            "Seen: z = z proof thus thesis; end; @[mark] @tag let x be set; @show_type(x) thus thesis;",
            "let w be set; @[mark(a, b)] @tag(z) assume H: z = z; thus thesis;",
            "@eval(z) per cases; case z = z; thus thesis; end; case z = z; thus thesis; end;",
        ] {
            let closed = format!("{UNIQUENESS}{body} end; {LATER}end; {AFTER}\n");
            let (baseline, _) = capture(&fixture, &closed);
            assert!(baseline.diagnostics.is_empty(), "{closed}");
            let ast = baseline.ast.unwrap();
            assert_eq!(
                owner(&ast, FunctorDefinition, closed.find(LATER).unwrap()),
                Some(DefinitionBlockItem)
            );
            assert_eq!(
                owner(&ast, TheoremItem, closed.find(AFTER).unwrap()),
                Some(ItemList)
            );
            let expected = prefix(&ast);
            for suffix in [
                "definition\n",
                "definition\nend\n",
                "definition\nend;\n",
                "definition\n",
                "",
            ] {
                let text = format!("{closed}{suffix}");
                fixture.write("src/metadata.miz", &text);
                let output = run_frontend(&fixture, "src/metadata.miz", ProviderSchedule::InOrder);
                let fresh = run_frontend(&fixture, "src/metadata.miz", ProviderSchedule::InOrder);
                let restored = FrontendOutput::from_canonical_disk_bytes(
                    &output.canonical_disk_bytes().unwrap(),
                    fresh.source.source_id,
                    &fixture.request("src/metadata.miz").input,
                );
                assert_eq!(restored, Some(fresh));
                let ast = output.ast.unwrap();
                assert_eq!(prefix(&ast), expected, "{text}");
                assert!(
                    output.diagnostics.iter().all(|d| matches!(d.location,
                    DiagnosticLocation::SourceRange(r) if r.start >= closed.len())),
                    "{text}"
                );
                match suffix {
                    "definition\n" => assert!(output.diagnostics.iter().any(|d| {
                        d.code == DiagnosticCode::Syntax("missing_end".into())
                            && matches!(d.location, DiagnosticLocation::SourceRange(r)
                                if r.start == text.trim_end().len() && r.start == r.end)
                            && matches!(d.secondary.as_slice(), [SourceAnchor::Range(r)]
                                if r.start == closed.len() && r.end == text.trim_end().len())
                    })),
                    "definition\nend\n" => assert!(
                        output
                            .diagnostics
                            .iter()
                            .any(|d| d.code == DiagnosticCode::Syntax("missing_semicolon".into()))
                    ),
                    _ => assert!(output.diagnostics.is_empty()),
                }
                if !suffix.is_empty() {
                    assert_eq!(
                        owner(&ast, DefinitionBlockItem, closed.len()),
                        Some(ItemList)
                    );
                }
            }
        }
    }

    #[test]
    fn closed_uniqueness_survives_an_unclosed_outer_definition() {
        use SyntaxKind::*;
        use mizar_frontend::orchestration::{DiagnosticCode, DiagnosticLocation};
        use mizar_session::SourceAnchor;

        let fixture = PackageFixture::new();
        let prefix = concat!(
            "definition\n  let x be set;\n",
            "  func Keep: keep(x) -> set means it = x;\n",
            "  existence proof\n    take x;\n    thus thesis;\n  end;\n",
            "  uniqueness proof\n    let u,v be set;\n",
            "    assume u = x;\n    assume v = x;\n    thus u = v;\n  end;\n",
        );
        let closed = format!("{prefix}end;\n");
        let (baseline, _) = capture(&fixture, &closed);
        assert!(baseline.diagnostics.is_empty());
        let proof_start = prefix.find("uniqueness proof").unwrap() + "uniqueness ".len();
        let proof_range = proof_start..prefix.trim_end().len() - 1;

        for suffix in [
            "definition\nend;\n",
            "definition\n",
            "@[mark] definition\nend;\n",
        ] {
            let text = format!("{prefix}{suffix}");
            fixture.write("src/metadata.miz", &text);
            let output = run_frontend(&fixture, "src/metadata.miz", ProviderSchedule::InOrder);
            let fresh = run_frontend(&fixture, "src/metadata.miz", ProviderSchedule::InOrder);
            let restored = FrontendOutput::from_canonical_disk_bytes(
                &output.canonical_disk_bytes().unwrap(),
                fresh.source.source_id,
                &fixture.request("src/metadata.miz").input,
            );
            assert_eq!(restored, Some(fresh));
            let key = output.cache_keys.ast.as_ref().unwrap();
            assert_eq!(
                key.parser_version.version.as_ref(),
                "mizar-parser/surface-ast-v48"
            );
            let mut old = key.clone();
            old.parser_version.version = Arc::from("mizar-parser/surface-ast-v36");
            assert_ne!(key.stable_hash(), old.stable_hash());

            let ast = output.ast.as_ref().unwrap();
            let proof = ast
                .node_views()
                .find(|n| n.syntax_kind() == ProofBlock && n.range().start == proof_start)
                .unwrap();
            assert_eq!(
                proof.range().start..proof.range().end,
                proof_range,
                "{text}"
            );
            assert!(!proof.is_recovered());
            assert_eq!(
                proof
                    .child_views()
                    .map(|n| n.syntax_kind())
                    .collect::<Vec<_>>(),
                [
                    Token,
                    LetStatement,
                    AssumptionStatement,
                    AssumptionStatement,
                    ConclusionStatement,
                    Token
                ]
            );
            assert_eq!(
                owner(ast, LetStatement, prefix.find("let u").unwrap()),
                Some(ProofBlock)
            );
            assert_eq!(
                owner(ast, DefinitionBlockItem, prefix.len()),
                Some(ItemList)
            );
            assert!(
                output
                    .diagnostics
                    .iter()
                    .filter(|d| d.code == DiagnosticCode::Syntax("missing_end".into()))
                    .all(
                        |d| matches!(d.secondary.as_slice(), [SourceAnchor::Range(r)]
                    if &text[r.start..r.end] == "definition")
                    ),
                "{text}"
            );
            assert!(
                output.diagnostics.iter().any(|d| d.code
                    == DiagnosticCode::Syntax("missing_end".into())
                    && matches!(d.secondary.as_slice(), [SourceAnchor::Range(r)] if r.start == 0)
                    && matches!(d.location, DiagnosticLocation::SourceRange(r)
                        if r.start == prefix.len())),
                "{text}"
            );

            // Root lists tokens for compatibility; only non-Root edges own syntax.
            let mut parents = std::collections::HashMap::new();
            for parent in ast.node_views().filter(|n| n.syntax_kind() != Root) {
                for child in parent.children() {
                    assert!(parents.insert(*child, parent.id()).is_none(), "{text}");
                }
            }
            let token = ast
                .token_views()
                .find(|n| n.range().start == prefix.find("let u").unwrap())
                .unwrap();
            assert!(parents.contains_key(&token.id()));
            assert!(ast.root_view().unwrap().children().contains(&token.id()));
        }
    }

    #[test]
    fn uniqueness_recovery_keeps_the_original_definition_boundaries() {
        use SyntaxKind::*;
        use mizar_frontend::orchestration::{DiagnosticCode, DiagnosticLocation};
        use mizar_syntax::{SurfaceNodeKind, SyntaxRecoveryKind};
        let fixture = PackageFixture::new();
        let check = |text: &str, stop: &str, later: bool, after: SyntaxKind| {
            fixture.write("src/recovery.miz", text);
            let output = run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);
            let offset = text.find(stop).unwrap();
            let first = output
                .diagnostics
                .iter()
                .find(|d| d.class == DiagnosticClass::Syntax)
                .unwrap();
            assert_eq!(
                first.code,
                DiagnosticCode::Syntax("missing_end".into()),
                "{text}"
            );
            assert!(
                matches!(first.location, DiagnosticLocation::SourceRange(r) if r.start == offset),
                "{text}"
            );
            let ast = output.ast.unwrap();
            assert!(
                ast.node_views().any(|n| n.syntax_kind() == ProofBlock
                    && n.range().start
                        == text.find("uniqueness proof").unwrap() + "uniqueness ".len()
                    && n.child_views().any(|child| matches!(
                        child.kind(),
                        SurfaceNodeKind::ErrorRecovery(SyntaxRecoveryKind::MissingEnd)
                    ) && child.range().start == offset)),
                "{text}"
            );
            let functor = owner(&ast, FunctorDefinition, text.find(LATER).unwrap());
            let theorem = owner(&ast, TheoremItem, text.find(AFTER).unwrap());
            assert_eq!(functor, later.then_some(DefinitionBlockItem), "{text}");
            assert_eq!(theorem, Some(after), "{text}");
            ast
        };

        let intro = "let x, y be set; assume Both: x = z & y = z; thus thesis by Both; ";
        let broken =
            format!("{UNIQUENESS}Seen: z = z proof thus thesis; {intro}end; {LATER}end; {AFTER}");
        let ast = check(&broken, LATER, true, ItemList);
        let inner = owner(&ast, LetStatement, broken.find(intro).unwrap());
        assert_eq!(inner, Some(ProofBlock));

        for (proof_end, definition_end, later, after) in [
            ("", "end; ", true, ItemList),
            ("", "", true, DefinitionBlockItem),
        ] {
            let text = format!("{UNIQUENESS}{intro}{proof_end}{LATER}{definition_end}{AFTER}");
            let ast = check(&text, intro, later, after);
            let parameter = owner(&ast, DefinitionParameter, text.find(intro).unwrap());
            assert_eq!(parameter, Some(DefinitionBlockItem));
        }

        // EN §§12.7, 16.8: only the definition lacks an end. A theorem is
        // legal definition content and cannot force recovery to module scope.
        let text = format!("{UNIQUENESS}{intro}end; {LATER}{AFTER}");
        fixture.write("src/recovery.miz", &text);
        let output = run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);
        let missing = output
            .diagnostics
            .iter()
            .filter(|d| d.code == DiagnosticCode::Syntax("missing_end".into()))
            .collect::<Vec<_>>();
        assert_eq!(missing.len(), 1);
        assert!(matches!(missing[0].location,
            DiagnosticLocation::SourceRange(r) if r.start == text.len() && r.end == text.len()));
        assert!(matches!(missing[0].secondary.as_slice(),
            [mizar_session::SourceAnchor::Range(r)] if r.start == 0 && r.end == "definition".len()));
        let ast = output.ast.unwrap();
        assert_eq!(
            owner(&ast, LetStatement, text.find(intro).unwrap()),
            Some(ProofBlock)
        );
        assert_eq!(
            owner(&ast, FunctorDefinition, text.find(LATER).unwrap()),
            Some(DefinitionBlockItem)
        );
        assert_eq!(
            owner(&ast, TheoremItem, text.find(AFTER).unwrap()),
            Some(DefinitionBlockItem)
        );
        assert!(
            ast.node_views()
                .filter(|n| n.syntax_kind() == ProofBlock)
                .all(|n| n.child_views().all(|child| !matches!(
                    child.kind(),
                    SurfaceNodeKind::ErrorRecovery(SyntaxRecoveryKind::MissingEnd)
                )))
        );

        // The spare end after Later balances the count, even with a complete nested proof.
        for (step, kind) in [
            ("let w be set;", DefinitionParameter),
            ("assume Eq: z = z;", AssumptionStatement),
        ] {
            for nested in ["", "Law: z = z proof thus thesis; end; "] {
                let text =
                    format!("{UNIQUENESS}thus thesis; {step} {nested}{LATER}end; end; {AFTER}");
                let ast = check(&text, step, true, ItemList);
                let parent = owner(&ast, kind, text.find(step).unwrap());
                assert_eq!(parent, Some(DefinitionBlockItem));
            }
        }
        for boundary in [
            "coherence;",
            "theorem T: z = z;",
            "case z = z; end;",
            "suppose z = z; end;",
            "per cases; case z = z; end; suppose z = z; end;",
        ] {
            let text = format!(
                "{UNIQUENESS}thus thesis; let w be set; {boundary} end; {LATER}end; {AFTER}"
            );
            check(&text, "let w", false, ItemList);
        }
        for diagnostic in ["@eval(z)", "@show_type(z)"] {
            for spare in ["", "end; "] {
                let text = format!(
                    "{UNIQUENESS}thus thesis; let w be set; {diagnostic} {LATER}end; {spare}{AFTER}"
                );
                check(&text, "let w", true, ItemList);
            }
        }
        let text =
            format!("{UNIQUENESS}let x be set; @[mark] assume H: z = z; {LATER}end; end; {AFTER}");
        check(&text, "@[mark]", true, ItemList);
        for spare in ["", "end; "] {
            let text = format!("{UNIQUENESS}type A = T; {LATER}end; {spare}{AFTER}");
            let ast = check(&text, "type A", true, ItemList);
            assert_eq!(
                owner(&ast, TypeAliasDeclaration, UNIQUENESS.len()),
                Some(DefinitionBlockItem)
            );
        }

        // EN §§21.2, 21.4.1. Even a later incomplete attachment invalidates
        // the lookahead at the first introduction, before any tokens move.
        for (host, complete, broken) in [
            ("let", "@[mark(a,b)]", "@[mark(a,,b)]"),
            ("assume", "@[mark(a,b)]", "@[mark(a,,b)]"),
            ("assume", "@[mark,x]", "@[mark,]"),
            ("assume", "@tag(a,b)", "@tag(a,)"),
            ("thus", "@proof_hint(timeout:1)", "@proof_hint(timeout:)"),
            (
                "thus",
                "@proof_hint(timeout:1,solver:cvc5)",
                "@proof_hint(timeout:1,solver:)",
            ),
        ] {
            let body = intro.replacen(host, &format!("{complete} {host}"), 1);
            let text = format!("{UNIQUENESS}{body}end; {LATER}end; {AFTER} definition");
            fixture.write("src/recovery.miz", &text);
            let output = run_frontend(&fixture, "src/recovery.miz", ProviderSchedule::InOrder);
            let suffix = text.rfind("definition").unwrap();
            assert!(
                output.diagnostics.iter().all(|d| matches!(d.location,
                DiagnosticLocation::SourceRange(r) if r.start >= suffix)),
                "{text}"
            );
            let ast = output.ast.unwrap();
            assert_eq!(
                owner(&ast, AnnotatedStatement, text.find(complete).unwrap()),
                Some(ProofBlock),
                "{text}"
            );

            let damaged = text.replace(complete, broken);
            let (stop, kind) = if host == "let" {
                (broken, AnnotatedDefinitionContent)
            } else {
                ("let x", DefinitionParameter)
            };
            let ast = check(&damaged, stop, false, ItemList);
            assert_eq!(
                owner(&ast, kind, UNIQUENESS.len()),
                Some(DefinitionBlockItem),
                "{damaged}"
            );
        }

        // A later unmatched definition cannot certify a damaged proof either.
        for body in [
            "@[mark let w be set; thus thesis; end;",
            "@tag(z let w be set; thus thesis; end;",
            "let w be set; @tag(a a a) assume H: z = z; thus thesis; end;",
            "let w be set; @eval() thus thesis; end;",
            "let w be set; @show_type(z thus thesis; end;",
            "let w be set; Seen: z = z proof thus thesis; end thus thesis; end;",
            "let w be set; thus thesis; end",
            "let w be set; @tag coherence; end;",
            "let w be set; case z = z; end; end;",
        ] {
            let text = format!("{UNIQUENESS}{body} {LATER}end; {AFTER} definition");
            check(&text, body, false, ItemList);
        }
        for nested in ["", "Seen: z = z proof thus thesis; end; "] {
            let text =
                format!("{UNIQUENESS}let w be set; {nested}{LATER}end; end; {AFTER} definition");
            check(&text, "let w", true, ItemList);
        }
    }

    #[test]
    fn real_ast_preserves_ordered_wrappers_annotations_nested_candidates_and_recovery() {
        let fixture = PackageFixture::new();
        let text = concat!(
            "export Demo;\n",
            "@[label(\"attached\")] public theorem Named: thesis;\n",
            "@show_type(x);\n",
            "definition\n  algorithm choose() do return; end;\nend;\n",
            "registration\n  cluster Exists: non empty set; existence by Ref;\nend;\n",
            "definition algorithm broken() do return; end;\n",
        );
        let (output, metadata) = capture(&fixture, text);
        let boundaries = metadata.boundaries();
        for kind in [
            SyntaxKind::ExportItem,
            SyntaxKind::VisibleItem,
            SyntaxKind::Annotation,
            SyntaxKind::StandaloneDiagnosticAnnotation,
            SyntaxKind::TheoremItem,
            SyntaxKind::DefinitionBlockItem,
            SyntaxKind::AlgorithmDefinition,
            SyntaxKind::RegistrationBlockItem,
            SyntaxKind::ExistentialRegistration,
        ] {
            assert!(
                boundaries.iter().any(|boundary| boundary.kind() == kind),
                "missing {kind:?}"
            );
        }
        assert!(
            boundaries
                .windows(2)
                .all(|pair| pair[0].range().start <= pair[1].range().start)
        );
        let (visible_index, visible) = boundaries
            .iter()
            .enumerate()
            .find(|(_, boundary)| boundary.kind() == SyntaxKind::VisibleItem)
            .unwrap();
        assert_eq!(
            &text[visible.range().start..visible.range().end],
            "@[label(\"attached\")] public theorem Named: thesis;"
        );
        assert_eq!(visible.parent(), None);
        let (annotation_index, attached) = boundaries
            .iter()
            .enumerate()
            .find(|(_, boundary)| boundary.kind() == SyntaxKind::Annotation)
            .unwrap();
        assert_eq!(
            &text[attached.range().start..attached.range().end],
            "@[label(\"attached\")]"
        );
        assert_eq!(attached.parent(), Some(visible_index));
        let library = boundaries
            .iter()
            .find(|boundary| boundary.kind() == SyntaxKind::LibraryAnnotation)
            .unwrap();
        assert_eq!(library.range(), attached.range());
        assert_eq!(library.parent(), Some(annotation_index));
        let standalone = boundaries
            .iter()
            .find(|boundary| boundary.kind() == SyntaxKind::StandaloneDiagnosticAnnotation)
            .unwrap();
        assert_eq!(
            &text[standalone.range().start..standalone.range().end],
            "@show_type(x)"
        );
        let standalone_item = &boundaries[standalone.parent().unwrap()];
        assert_eq!(standalone_item.kind(), SyntaxKind::StatementItem);
        assert_eq!(standalone_item.range(), standalone.range());
        assert_eq!(standalone_item.parent(), None);
        let named = boundaries
            .iter()
            .find(|boundary| boundary.kind() == SyntaxKind::TheoremItem)
            .unwrap();
        assert_eq!(
            &text[named.range().start..named.range().end],
            "theorem Named: thesis;"
        );
        assert_eq!(named.parent(), Some(visible_index));
        let algorithm = boundaries
            .iter()
            .find(|boundary| {
                boundary.kind() == SyntaxKind::AlgorithmDefinition
                    && text[boundary.range().start..boundary.range().end].contains("choose")
            })
            .unwrap();
        assert_eq!(
            &text[algorithm.range().start..algorithm.range().end],
            "algorithm choose() do return; end;"
        );
        assert_eq!(
            boundaries[algorithm.parent().unwrap()].kind(),
            SyntaxKind::DefinitionBlockItem
        );
        let cluster = boundaries
            .iter()
            .find(|boundary| boundary.kind() == SyntaxKind::ExistentialRegistration)
            .unwrap();
        assert_eq!(
            boundaries[cluster.parent().unwrap()].kind(),
            SyntaxKind::RegistrationBlockItem
        );
        assert!(boundaries.iter().any(|boundary| boundary.recovered()));
        assert!(
            !output.diagnostics.is_empty(),
            "missing end remains a real parser recovery"
        );
        for (index, boundary) in boundaries.iter().enumerate() {
            let range = boundary.range();
            assert!(text.get(range.start..range.end).is_some());
            if let Some(parent) = boundary.parent() {
                assert!(parent < index);
                let outer = boundaries[parent].range();
                assert!(outer.start <= range.start && range.end <= outer.end);
            }
        }
    }

    #[test]
    fn available_empty_and_empty_doc_differ_and_comment_edits_keep_lexical_reuse() {
        let fixture = PackageFixture::new();
        let (_, empty) = capture(&fixture, "theorem T: thesis;\n");
        assert!(empty.comments().is_empty());
        let (_, doc) = capture(&fixture, ":::");
        assert_eq!(doc.comments().len(), 1);
        assert_eq!(doc.comments()[0].lexeme, ":::");
        let (first, first_metadata) = capture(&fixture, COMMENT_EQUIVALENT_SOURCE_A);
        let (second, second_metadata) = capture(&fixture, COMMENT_EQUIVALENT_SOURCE_B);
        assert_ne!(first_metadata, second_metadata);
        assert_ne!(first_metadata.source_hash(), second_metadata.source_hash());
        assert_eq!(
            first_metadata.lexical_text(),
            second_metadata.lexical_text()
        );
        assert_eq!(first.cache_keys.tokens, second.cache_keys.tokens);
        assert_eq!(first.cache_keys.ast, second.cache_keys.ast);
    }

    #[test]
    fn invalid_capture_identity_maps_and_origins_refuse_metadata_without_pipeline_changes() {
        let fixture = PackageFixture::new();
        let text = "::: β\ntheorem T: thesis;\n";
        fixture.write("src/metadata.miz", text);
        let ids = InMemorySessionIdAllocator::new();
        let source = load(&fixture, fixture.request("src/metadata.miz"), &ids);
        let foreign_id = ids.next_source_id(snapshot_id(1)).unwrap();
        let mut variants = vec![(source.clone(), "::: changed\ntheorem T: thesis;\n")];
        let mut bad = source.clone();
        bad.source_hash = hash_text("foreign hash");
        variants.push((bad, text));
        let mut bad = source.clone();
        bad.line_map = LineMap::new(foreign_id, text);
        variants.push((bad, text));
        let mut bad = source.clone();
        bad.line_map = LineMap::new(source.source_id, "foreign text");
        variants.push((bad, text));
        let identity = LoadingMap::identity(
            source.source_id,
            text,
            LoadingOrigin::DiskBytes {
                normalized_path: source.normalized_path.clone(),
            },
        );
        let mut bad = source.clone();
        let mut map = identity.clone();
        map.source_id = foreign_id;
        bad.loading_map = Some(map);
        variants.push((bad, text));
        let mut bad = source.clone();
        let mut map = identity.clone();
        map.origin = LoadingOrigin::Generated;
        bad.loading_map = Some(map);
        variants.push((bad, text));
        let mut bad = source.clone();
        let mut map = identity;
        map.segments = vec![
            LoadingMapSegment::Original {
                loaded: TextRange { start: 0, end: 5 },
                original: TextRange { start: 0, end: 5 },
            },
            LoadingMapSegment::Original {
                loaded: TextRange {
                    start: 5,
                    end: text.len(),
                },
                original: TextRange {
                    start: 5,
                    end: text.len(),
                },
            },
        ];
        bad.loading_map = Some(map);
        variants.push((bad, text));
        let mut bad = source.clone();
        bad.origin = SourceOrigin::OpenBuffer { version: -1 };
        variants.push((bad, text));
        let mut bad = source;
        bad.origin = SourceOrigin::Generated {
            generator: GeneratedSourceKind::new("test"),
        };
        variants.push((bad, text));
        for (source, captured) in variants {
            let ordinary = frontend(&fixture).run_loaded(source.clone());
            let captured = frontend(&fixture).run_loaded_with_comment_metadata(source, captured);
            match (ordinary, captured) {
                (Ok(ordinary), Ok((output, metadata))) => {
                    assert!(metadata.is_none());
                    assert_eq!(ordinary, output);
                }
                (Err(ordinary), Err(captured)) => assert_eq!(ordinary, captured),
                other => panic!("metadata must preserve pipeline acceptance: {other:?}"),
            }
        }
    }

    #[test]
    fn equivalent_captures_ignore_runtime_ids_and_local_paths_and_retain_storage() {
        let first_fixture = PackageFixture::new();
        let second_fixture = PackageFixture::new();
        let ids = InMemorySessionIdAllocator::new();
        for text in [
            "::: docs β\ntheorem::= Ω =::T: thesis;\n",
            "\u{feff}::: docs β\ntheorem::= Ω =::T: thesis;\n",
            "::: docs β\r\ntheorem::= Ω =::T: thesis;\r\n",
            "\u{feff}::: docs β\r\ntheorem::= Ω =::T: thesis;\r\n",
        ] {
            for open_buffer in [false, true] {
                let mut baseline = None;
                for (index, fixture) in [&first_fixture, &second_fixture, &first_fixture]
                    .into_iter()
                    .enumerate()
                {
                    fixture.write("src/metadata.miz", text);
                    let mut request = fixture.request("src/metadata.miz");
                    if open_buffer {
                        request.input.origin = SourceOriginInput::OpenBuffer {
                            uri: format!("file://{}", fixture.path("src/metadata.miz").display()),
                            expected_version: 3,
                            actual_version: 3,
                            text: Arc::from(text),
                        };
                    }
                    let source = load(fixture, request.clone(), &ids);
                    let (output, metadata) = frontend(fixture)
                        .run_loaded_with_comment_metadata(source.clone(), text)
                        .unwrap();
                    let metadata = metadata.unwrap();
                    assert_eq!(metadata.package_id(), &source.package_id);
                    assert_eq!(metadata.module_path(), &source.module_path);
                    assert_eq!(metadata.normalized_path(), &source.normalized_path);
                    assert_eq!(metadata.edition(), &source.edition);
                    assert!(metadata.matches_output(&output));
                    let debug = format!("{metadata:?}");
                    for root in [first_fixture.root(), second_fixture.root()] {
                        assert!(!debug.contains(root.to_str().unwrap()));
                    }
                    let bytes = if open_buffer {
                        output.canonical_open_buffer_bytes(&request.input)
                    } else {
                        output.canonical_disk_bytes()
                    }
                    .unwrap();
                    if let Some((previous_output, previous_metadata, previous_debug)) = &baseline {
                        let previous_output: &FrontendOutput<SurfaceAst> = previous_output;
                        assert_ne!(previous_output.source.source_id, source.source_id);
                        if index == 1 {
                            assert_ne!(previous_output.source.file_path, source.file_path);
                        }
                        assert_eq!(&metadata, previous_metadata);
                        assert_eq!(&debug, previous_debug);
                        assert!(metadata.matches_output(previous_output));
                        assert!(previous_metadata.matches_output(&output));
                    } else {
                        baseline = Some((output.clone(), metadata.clone(), debug));
                    }
                    let restored = FrontendOutput::from_canonical_storage_bytes(
                        &bytes,
                        ids.next_source_id(snapshot_id(1)).unwrap(),
                        &request.input,
                    )
                    .unwrap();
                    assert!(metadata.matches_output(&restored));
                    let restored_bytes = if open_buffer {
                        restored.canonical_open_buffer_bytes(&request.input)
                    } else {
                        restored.canonical_disk_bytes()
                    }
                    .unwrap();
                    assert_eq!(restored_bytes, bytes);
                    let (replayed, replay_metadata) = frontend(fixture)
                        .run_loaded_with_comment_metadata(restored.source.clone(), text)
                        .unwrap();
                    assert_eq!(replayed, restored);
                    assert_eq!(replay_metadata.as_ref(), Some(&metadata));

                    if open_buffer
                        && index == 0
                        && text.starts_with('\u{feff}')
                        && text.contains("\r\n")
                    {
                        let mut changed_source = output.clone();
                        changed_source.source.source_text = Arc::from("theorem Other: thesis;\n");
                        let mut changed_loading = output.clone();
                        changed_loading
                            .source
                            .loading_map
                            .as_mut()
                            .unwrap()
                            .segments
                            .clear();
                        let mut changed_preprocess = output.clone();
                        changed_preprocess
                            .preprocessed
                            .source_map
                            .preprocess_map
                            .segments
                            .clear();
                        let mut changed_tokens = output.clone();
                        changed_tokens.tokens.tokens.remove(0);
                        let mut changed_ast = output.clone();
                        assert!(changed_ast.ast.take().is_some());
                        let mut changed_version = output.clone();
                        changed_version.source.origin = SourceOrigin::OpenBuffer { version: 4 };
                        for (label, changed) in [
                            ("source", changed_source),
                            ("loading map", changed_loading),
                            ("preprocess map", changed_preprocess),
                            ("tokens", changed_tokens),
                            ("AST", changed_ast),
                            ("version", changed_version),
                        ] {
                            assert!(
                                !metadata.matches_output(&changed),
                                "accepted changed {label}"
                            );
                        }
                    }
                }
            }
        }
    }
}
