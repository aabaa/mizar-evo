//! Single-file reader for frontend examples, extracted from the surface inspector.
use mizar_frontend::lexical_env::{
    FrontendLexicalEnvironmentError, LexicalEnvironmentRequest, LexicalSummaryProvider,
    ResolvedImports,
};
use mizar_frontend::orchestration::{Frontend, FrontendOutput};
use mizar_frontend::parsing::MizarParserSeam;
use mizar_frontend::source::{FrontendSourceLoader, SourceUnit, source_unit_from_loaded};
use mizar_session::{
    DiskSourceLoader, Edition, InMemorySessionIdAllocator, ModulePath, PackageId,
    SessionIdAllocator, SnapshotRegistry, SourceInput, SourceOriginInput, SourceRange, TextRange,
    ToolchainInfo, WorkspaceRoot, hash_text, normalize_path, normalize_source_text,
};
use mizar_syntax::SurfaceAst;
use std::error::Error;
use std::ops::Range;
use std::path::Path;

struct NoDependencies;

impl LexicalSummaryProvider for NoDependencies {
    fn resolve_imports(
        &self,
        request: &LexicalEnvironmentRequest<'_>,
    ) -> Result<ResolvedImports, FrontendLexicalEnvironmentError> {
        if !request.import_stubs.is_empty() {
            return Err(FrontendLexicalEnvironmentError::ProviderUnavailable {
                message: "this inspector only accepts dependency-free sources".into(),
            });
        }
        Ok(ResolvedImports {
            imports: vec![],
            summaries: vec![],
            diagnostics: vec![],
        })
    }
}

pub(super) fn read(file: &str) -> Result<(FrontendOutput<SurfaceAst>, String), Box<dyn Error>> {
    let path = std::path::absolute(file)?;
    let root = path
        .ancestors()
        .find(|p| p.ends_with("src"))
        .and_then(Path::parent)
        .ok_or("expected a file under src/")?;
    let normalized_path = normalize_path(root, &path)?;
    let module = normalized_path
        .as_str()
        .strip_prefix("src/")
        .and_then(|name| name.strip_suffix(".miz"))
        .ok_or("unexpected normalized source path")?;
    let input = SourceInput {
        package_id: PackageId::new("inspector"),
        module_path: ModulePath::new(module.replace('/', ".")),
        normalized_path,
        edition: Edition::new("2026"),
        origin: SourceOriginInput::Disk { path: path.clone() },
    };
    let disk = DiskSourceLoader::new(root);
    let registry = SnapshotRegistry::new();
    // One local module with an empty dependency lock and no verifier settings.
    let (_, _lease, mut files) = registry.load_snapshot(
        InMemorySessionIdAllocator::new().next_request_id()?,
        (
            WorkspaceRoot::new(root.to_str().ok_or("non-UTF-8 root")?),
            vec![],
            hash_text(""),
            ToolchainInfo::new("surface_recovery"),
            hash_text(""),
        ),
        vec![(disk.clone(), input)],
    )?;
    let (loaded, _) = files.pop().ok_or("no disk source")?;
    let frontend = Frontend::new(
        FrontendSourceLoader::new(disk),
        NoDependencies,
        MizarParserSeam,
    );
    let output = frontend.run_loaded(source_unit_from_loaded(loaded, path.clone()))?;
    let source = &output.source;

    // Disk loading retains normalized text. Check the captured text and map
    // together, since different on-disk line endings can load identically.
    let original = std::fs::read_to_string(&path)?;
    let (text, segments) = normalize_source_text(&original);
    if text != source.source_text.as_ref()
        || segments.as_ref() != source.loading_map.as_ref().map(|map| &map.segments)
    {
        return Err("source changed during inspection".into());
    }
    Ok((output, original))
}

pub(super) fn bytes(source: &SourceUnit, r: SourceRange) -> Result<Range<usize>, String> {
    source
        .line_map
        .validate_range(r)
        .map_err(|e| format!("{e:?}"))?;
    let mut span = TextRange::new(r.start, r.end);
    if let Some(map) = &source.loading_map {
        span = map
            .original_range_for_loaded(r.source_id, span)
            .map_err(|e| format!("{e:?}"))?
            .original;
    }
    Ok(span.start..span.end)
}
