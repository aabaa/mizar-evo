use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use mizar_frontend::cache_key::FrontendCacheKeys;
use mizar_frontend::lexical_env::{
    ExportRank, ExportedSymbolShape, FrontendLexicalEnvironmentError, LexicalEnvironmentRequest,
    LexicalSummaryFingerprint, LexicalSummaryProvider, ModuleId, ModuleLexicalSummary,
    ResolvedImport, ResolvedImportEntry, ResolvedImports, SymbolId, UserSymbolArity,
    UserSymbolKind,
};
use mizar_frontend::lexing::{ParserLexingPlan, TokenKind, TokenizeRequest, tokenize};
use mizar_frontend::orchestration::{Frontend, FrontendOutput};
use mizar_frontend::parsing::{MizarParserSeam, ParseRequest, ParserInputs, ParserSeam};
use mizar_frontend::preprocess::preprocess;
use mizar_frontend::source::{
    FrontendSourceLoader, SourceUnitLoader, SourceUnitRequest, register_source_unit,
};
use mizar_frontend::span_bridge::SpanBridge;
use mizar_session::{
    BuildSnapshotId, DiskSourceLoader, Edition, InMemorySessionIdAllocator, ModulePath, PackageId,
    SourceInput, SourceOriginInput, normalize_path,
};
use std::fs;
use std::hint::black_box;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_FIXTURE_ID: AtomicUsize = AtomicUsize::new(0);

fn frontend_pipeline(c: &mut Criterion) {
    let fixture = PackageFixture::new();
    let baseline_source = large_miz_like_source(1_024, "alpha, beta");
    let comment_edit_source = large_miz_like_source_with_comment(1_024, "alpha, beta", "edited");
    let import_edit_source = large_miz_like_source(1_024, "beta");

    fixture.write("src/baseline.miz", &baseline_source);
    fixture.write("src/comment_edit.miz", &comment_edit_source);
    fixture.write("src/import_edit.miz", &import_edit_source);

    let mut group = c.benchmark_group("frontend_pipeline_large_miz_like");

    group.throughput(Throughput::Bytes(baseline_source.len() as u64));
    group.bench_with_input(
        BenchmarkId::new("cold_full_pipeline", baseline_source.len()),
        &fixture.request("src/baseline.miz"),
        |b, request| {
            b.iter(|| run_frontend(black_box(&fixture), black_box(request.clone())).cache_keys);
        },
    );

    group.throughput(Throughput::Bytes(comment_edit_source.len() as u64));
    group.bench_with_input(
        BenchmarkId::new("comment_only_edit_full_pipeline", comment_edit_source.len()),
        &fixture.request("src/comment_edit.miz"),
        |b, request| {
            b.iter(|| {
                consume_cache_keys(run_frontend(
                    black_box(&fixture),
                    black_box(request.clone()),
                ))
            });
        },
    );

    group.throughput(Throughput::Bytes(import_edit_source.len() as u64));
    group.bench_with_input(
        BenchmarkId::new("import_edit_full_pipeline", import_edit_source.len()),
        &fixture.request("src/import_edit.miz"),
        |b, request| {
            b.iter(|| {
                consume_cache_keys(run_frontend(
                    black_box(&fixture),
                    black_box(request.clone()),
                ))
            });
        },
    );

    group.finish();

    // Every sample runs the complete frontend; edit cases above are full reruns too.
    let mut geometric = c.benchmark_group("frontend_pipeline_geometric");
    for items in [8, 32, 128] {
        let source = large_miz_like_source(items, "alpha, beta");
        let relative = format!("src/geometric_{items}.miz");
        fixture.write(&relative, &source);
        geometric.throughput(Throughput::Bytes(source.len() as u64));
        geometric.bench_with_input(
            BenchmarkId::new("full_pipeline", items),
            &fixture.request(&relative),
            |b, request| {
                b.iter(|| run_frontend(black_box(&fixture), black_box(request.clone())).cache_keys);
            },
        );
    }
    geometric.finish();
}

fn contextual_local_scaling(c: &mut Criterion) {
    let fixture = PackageFixture::new();
    let environment =
        mizar_lexer::build_lexical_environment(&[], &[]).expect("empty environment should build");
    let mut group = c.benchmark_group("perf_e01_contextual_frontend");
    for size in [8, 32, 128] {
        let mut text = String::new();
        for index in 0..size {
            text.push_str(&format!(
                "func F{index}: local{index}(X) -> set equals X;\n"
            ));
        }
        for index in 0..size {
            text.push_str(&format!("local{index}(X);\n"));
        }
        text.push_str("@[label(\"benchmark\")]\n");
        fixture.write("src/contextual.miz", &text);
        let source = FrontendSourceLoader::new(DiskSourceLoader::new(fixture.root()))
            .load_source_unit(
                fixture.request("src/contextual.miz"),
                &InMemorySessionIdAllocator::new(),
            )
            .expect("contextual benchmark source should load");
        let mut bridge = SpanBridge::new();
        register_source_unit(&mut bridge, &source).expect("source maps should register");
        let preprocessed = preprocess(&source, &mut bridge).expect("source should preprocess");
        assert!(preprocessed.diagnostics.is_empty());
        let plan = ParserLexingPlan::for_lexical_text(preprocessed.lexical_text.as_str());
        assert_eq!(plan.contexts.len(), 1);
        let request = TokenizeRequest::with_plan(&preprocessed, &environment, plan)
            .with_current_module(ModuleId::new("bench.locals"));
        let stream = tokenize(request.clone(), &bridge).expect("source should tokenize");
        assert!(stream.diagnostics.is_empty(), "{:?}", stream.diagnostics);
        assert_eq!(stream.local_declarations.user_symbols.len(), size);
        assert_eq!(
            stream
                .tokens
                .iter()
                .filter(|token| token.kind == TokenKind::UserSymbol)
                .count(),
            size
        );
        assert_eq!(
            stream
                .tokens
                .iter()
                .filter(|token| token.kind == TokenKind::StringLiteral)
                .count(),
            1
        );
        group.throughput(Throughput::Bytes(text.len() as u64));
        group.bench_function(BenchmarkId::new("tokenize", size), |b| {
            b.iter(|| {
                tokenize(black_box(request.clone()), black_box(&bridge))
                    .expect("source should tokenize")
            });
        });
    }
    group.finish();
}

fn run_frontend(
    fixture: &PackageFixture,
    request: SourceUnitRequest,
) -> FrontendOutput<mizar_syntax::SurfaceAst> {
    let frontend = Frontend::new(
        FrontendSourceLoader::new(DiskSourceLoader::new(fixture.root())),
        BenchmarkSummaryProvider,
        MizarParserSeam,
    );

    frontend
        .run(request, &InMemorySessionIdAllocator::new())
        .expect("benchmark fixture should produce recovered frontend output")
}

fn consume_cache_keys(output: FrontendOutput<mizar_syntax::SurfaceAst>) -> FrontendCacheKeys {
    black_box(output.cache_keys)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct BenchmarkSummaryProvider;

impl LexicalSummaryProvider for BenchmarkSummaryProvider {
    fn resolve_imports(
        &self,
        request: &LexicalEnvironmentRequest<'_>,
    ) -> Result<ResolvedImports, FrontendLexicalEnvironmentError> {
        let mut imports = Vec::new();
        for (stub_ordinal, stub) in request.import_stubs.iter().enumerate() {
            if matches!(stub.path.spelling.as_ref(), "alpha" | "beta") {
                imports.push(ResolvedImportEntry {
                    stub_ordinal,
                    stub_span: stub.span,
                    import: ResolvedImport {
                        module_id: ModuleId::new(stub.path.spelling.as_ref()),
                    },
                });
            }
        }

        Ok(ResolvedImports {
            imports,
            summaries: vec![
                summary(
                    "alpha",
                    101,
                    vec![symbol("+*+", "alpha.plus_star_plus", "alpha")],
                ),
                summary("beta", 202, vec![symbol("**", "beta.times", "beta")]),
            ],
            diagnostics: Vec::new(),
        })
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

fn large_miz_like_source(items: usize, imports: &str) -> String {
    large_miz_like_source_with_comment(items, imports, "baseline")
}

fn large_miz_like_source_with_comment(items: usize, imports: &str, comment: &str) -> String {
    let mut source = String::with_capacity(items * 112);
    source.push_str(":: frontend benchmark ");
    source.push_str(comment);
    source.push('\n');
    source.push_str("import ");
    source.push_str(imports);
    source.push_str(";\n\n");

    for index in 0..items {
        source.push_str("theorem th");
        source.push_str(&index.to_string());
        source.push_str(":\n");
        source.push_str("  for x,y being set holds x = x & y = y\n");
        source.push_str("proof\n");
        source.push_str("  thus x = x;\n");
        source.push_str("  thus y = y;\n");
        if index % 16 == 0 {
            source.push_str("  :: comment-only churn candidate\n");
        }
        source.push_str("end;\n\n");
    }

    source
}

struct PackageFixture {
    root: PathBuf,
}

impl PackageFixture {
    fn new() -> Self {
        let id = NEXT_FIXTURE_ID.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "mizar-frontend-pipeline-bench-{}-{id}",
            std::process::id()
        ));
        fs::create_dir_all(root.join("src")).expect("benchmark fixture root should be creatable");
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
            fs::create_dir_all(parent).expect("benchmark fixture directory should be creatable");
        }
        fs::write(path, text).expect("benchmark fixture source should be writable");
    }

    fn request(&self, relative: &str) -> SourceUnitRequest {
        let path = self.path(relative);
        SourceUnitRequest {
            snapshot: snapshot_id(),
            input: SourceInput {
                package_id: PackageId::new("bench"),
                module_path: ModulePath::new(module_path_from_relative(relative)),
                normalized_path: normalize_path(&self.root, &path)
                    .expect("benchmark fixture path should normalize"),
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

fn snapshot_id() -> BuildSnapshotId {
    BuildSnapshotId::from_published_schema_str(
        "mizar-session-build-snapshot-v1:0000000000000000000000000000000000000000000000000000000000000001",
    )
    .expect("static benchmark snapshot id should parse")
}

fn module_path_from_relative(relative: &str) -> String {
    relative
        .strip_prefix("src/")
        .unwrap_or(relative)
        .strip_suffix(".miz")
        .unwrap_or(relative)
        .replace('/', ".")
}

fn perf_a06_components(c: &mut Criterion) {
    let fixture = PackageFixture::new();
    let mut group = c.benchmark_group("perf_a06_frontend");
    for items in [8, 32, 128] {
        for rejected in [false, true] {
            let mut source = (0..items)
                .map(|index| {
                    format!(
                        "theorem T{index}: for X being set holds X = X proof let X be set; thus X = X; end;\n"
                    )
                })
                .collect::<String>();
            if rejected {
                source.push_str("bad\n");
            }
            let relative = format!("src/perf_a06_{items}_{rejected}.miz");
            fixture.write(&relative, &source);
            let request = fixture.request(&relative);
            let output = run_frontend(&fixture, request.clone());
            let ast = output
                .ast
                .as_ref()
                .expect("workload retains its theorem AST");
            assert_eq!(
                ast.nodes()
                    .iter()
                    .filter(|node| {
                        node.kind == mizar_syntax::SurfaceNodeKind::TheoremItem
                            && node.children.iter().any(|child| {
                                ast.node(*child).is_some_and(|child| {
                                    child.kind == mizar_syntax::SurfaceNodeKind::ProofBlock
                                })
                            })
                    })
                    .count(),
                items,
                "every generated theorem retains its proof"
            );
            assert_eq!(
                ast.nodes().iter().any(|node| matches!(
                    node.kind,
                    mizar_syntax::SurfaceNodeKind::ErrorRecovery(_)
                )),
                rejected
            );
            assert_eq!(output.diagnostics.is_empty(), !rejected);
            let environment = mizar_frontend::lexical_env::build_active_lexical_environment(
                &LexicalEnvironmentRequest {
                    source_id: output.source.source_id,
                    import_stubs: &output.preprocessed.import_stubs,
                    edition: output.source.edition.clone(),
                },
                &BenchmarkSummaryProvider,
            )
            .unwrap();
            let inputs = ParserInputs::from_active_environment_and_local_declarations(
                output.source.edition.clone(),
                &environment.environment,
                output.tokens.local_declarations(),
            );
            let parsed = MizarParserSeam.parse(ParseRequest::new(&output.tokens, inputs.clone()));
            assert_eq!(parsed.ast, output.ast);
            assert_eq!(parsed.diagnostics.is_empty(), !rejected);
            let shape = if rejected { "recovered" } else { "accepted" };
            group.throughput(Throughput::Bytes(source.len() as u64));
            group.bench_function(BenchmarkId::new(format!("parser_{shape}"), items), |b| {
                b.iter(|| {
                    MizarParserSeam.parse(ParseRequest::new(
                        black_box(&output.tokens),
                        black_box(inputs.clone()),
                    ))
                });
            });
            group.bench_function(
                BenchmarkId::new(format!("fresh_pipeline_{shape}"), items),
                |b| {
                    b.iter(|| run_frontend(black_box(&fixture), black_box(request.clone())));
                },
            );
        }
    }
    group.finish();
}

criterion_group!(
    benches,
    frontend_pipeline,
    perf_a06_components,
    contextual_local_scaling
);
criterion_main!(benches);
