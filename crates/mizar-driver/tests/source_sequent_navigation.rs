use mizar_checker::source_sequent::check_source_sequent;
use mizar_core::{
    core_ir::{
        CoreItemKind::{Predicate, Theorem},
        CoreProofStatus, CoreSourceAnchor, CoreSourceMap,
    },
    source_sequent::lower_source_sequent,
};
use mizar_frontend::{
    lexical_env::{
        FrontendLexicalEnvironmentError, LexicalEnvironmentRequest, LexicalSummaryProvider,
        ResolvedImports,
    },
    orchestration::Frontend,
    parsing::MizarParserSeam,
    source::{FrontendSourceLoader, source_unit_from_loaded},
};
use mizar_resolve::{
    declarations::DeclarationShellCollector, env::NamespacePath,
    resolved_ast::SurfaceResolvedArena, symbols::SignatureProjectionExtractor,
};
use mizar_session::{
    DiskSourceLoader, Edition, InMemorySessionIdAllocator, ModulePath, PackageId,
    SessionIdAllocator, SnapshotRegistry, SourceInput, SourceOriginInput, TextRange, ToolchainInfo,
    WorkspaceRoot, hash_text, normalize_source_path,
};
use std::fs;

struct NoImports;

impl LexicalSummaryProvider for NoImports {
    fn resolve_imports(
        &self,
        request: &LexicalEnvironmentRequest<'_>,
    ) -> Result<ResolvedImports, FrontendLexicalEnvironmentError> {
        assert!(request.import_stubs.is_empty());
        Ok(ResolvedImports {
            imports: vec![],
            summaries: vec![],
            diagnostics: vec![],
        })
    }
}

#[test]
fn lowered_items_navigate_to_original_source() {
    let prefix = ":: Δ on the shore\r\ndefinition\r\n  let Bay, Sea be set;\r\n  ";
    let declaration =
        "pred Inlet: Bay c= Sea means\r\n    for p being object st p in Bay holds p in Sea;";
    let gap = "\r\nend;\r\n\r\n";
    let theorem =
        "theorem Tide:\r\n  for A, B, C being set st B c= C & A c= B holds A c= C by Inlet;";
    let original = format!("{prefix}{declaration}{gap}{theorem}\r\n");
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    fs::create_dir_all(tmp).unwrap();
    let root = tmp.join(format!("sequent-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let path = root.join("src/Shore.miz");
    fs::create_dir(root.join("src")).unwrap();
    fs::write(&path, &original).unwrap();

    let loader = DiskSourceLoader::new(&root);
    let input = SourceInput {
        package_id: PackageId::new("coast"),
        module_path: ModulePath::new("Shore"),
        normalized_path: normalize_source_path(&root, &path).unwrap(),
        edition: Edition::new("2026"),
        origin: SourceOriginInput::Disk { path: path.clone() },
    };
    let (_, _, mut loaded) = SnapshotRegistry::new()
        .load_snapshot(
            InMemorySessionIdAllocator::new().next_request_id().unwrap(),
            (
                WorkspaceRoot::new(root.to_str().unwrap()),
                vec![],
                hash_text(""),
                ToolchainInfo::new(env!("CARGO_PKG_VERSION")),
                hash_text("navigation"),
            ),
            vec![(loader.clone(), input)],
        )
        .unwrap();
    let unit = source_unit_from_loaded(loaded.pop().unwrap().0, path.clone());
    let frontend = Frontend::new(
        FrontendSourceLoader::new(loader),
        NoImports,
        MizarParserSeam,
    );
    let (output, witness) = frontend
        .run_loaded_with_comment_metadata(unit, &original)
        .unwrap();
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    let witness = witness.unwrap();
    let arena = SurfaceResolvedArena::lower_edition_bound_frontend(
        &output,
        Some(&output.source),
        Some(&witness),
    )
    .unwrap();
    let ast = output.ast.as_ref().unwrap();
    let module = arena.module();
    let shells = DeclarationShellCollector::new(ast, module).collect();
    let symbols =
        SignatureProjectionExtractor::new(ast, &shells, NamespacePath::new(module.path().as_str()))
            .collect(module);
    let checked = check_source_sequent(&arena, symbols.env()).unwrap();
    let core = lower_source_sequent(&checked).unwrap();
    assert_eq!(core.source_id(), output.source.source_id);
    assert_eq!(core.module_id(), module);
    assert_eq!(witness.original_text(), original);
    println!("Shore.miz {original:?}");

    assert_eq!(core.definitions().len(), 1);
    assert_eq!(core.proofs().len(), 1);
    let (definition_id, definition) = core.definitions().iter().next().unwrap();
    let predicate = definition.owner.item().unwrap();
    let (_, proof) = core.proofs().iter().next().unwrap();
    assert_eq!(proof.status, CoreProofStatus::PendingAutomaticProof);
    let map = core.source_map();
    assert_eq!(map.definition_sources[&definition_id], definition.source);
    assert_eq!(map.item_sources[&predicate], definition.source);
    assert_eq!(map.proof_sources[&proof.root], proof.source);
    assert_eq!(map.item_sources[&proof.item], proof.source);

    // Core ranges address loaded text. Only the captured loading map can
    // recover the original CRLF bytes, including breaks inside each item.
    let navigate = |map: &CoreSourceMap, id| {
        let origin = map.item_sources.get(&id).ok_or("missing item mapping")?;
        let CoreSourceAnchor::SourceRange(range) = origin.anchor else {
            return Err("indirect origin");
        };
        let loaded = TextRange::new(range.start, range.end);
        let raw = output
            .source
            .loading_map
            .as_ref()
            .ok_or("missing loading map")?
            .original_range_for_loaded(range.source_id, loaded)
            .map_err(|_| "invalid loaded range")?
            .original;
        let excerpt = witness
            .original_text()
            .get(raw.start..raw.end)
            .ok_or("invalid original range")?;
        Ok((range, raw, excerpt))
    };
    let (inlet, tide) = checked.symbols();
    let (decl_span, theorem_span) = checked.ranges();
    let theorem_start = prefix.len() + declaration.len() + gap.len();
    for (id, symbol, kind, expected_range, start, expected) in [
        (
            predicate,
            inlet,
            Predicate,
            decl_span,
            prefix.len(),
            declaration,
        ),
        (
            proof.item,
            tide,
            Theorem,
            theorem_span,
            theorem_start,
            theorem,
        ),
    ] {
        let item = core.items().get(id).unwrap();
        assert_eq!(&item.symbol, symbol);
        assert_eq!(item.kind, kind);
        assert_eq!(item.source, map.item_sources[&id]);
        let (range, raw, excerpt) = navigate(map, id).unwrap();
        assert_eq!(range, expected_range);
        assert_eq!(raw, TextRange::new(start, start + expected.len()));
        assert_eq!(excerpt, expected);
        println!("{kind:?} {id:?} {range:?} -> {raw:?} {excerpt:?}");
    }

    // Withhold one entry only from the reader. The real theorem still exists.
    let mut partial = map.clone();
    partial.item_sources.remove(&proof.item);
    assert_eq!(navigate(&partial, proof.item), Err("missing item mapping"));
    assert_eq!(fs::read(&path).unwrap(), original.as_bytes());
    fs::remove_file(path).unwrap();
    fs::remove_dir(root.join("src")).unwrap();
    fs::remove_dir(root).unwrap();
}
