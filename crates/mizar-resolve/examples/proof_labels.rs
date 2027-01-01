//! List sites in one import-free src/<module>.miz, survey incoming citations with
//! `--survey`, or select one or more positions.
//! `cargo run -p mizar-resolve --example proof_labels -- examples/proof-labels/src/routes.miz 7:17 6:3`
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
    declarations::DeclarationShellCollector,
    env::{ContributionKind, NamespacePath},
    labels::{LabelResolver, ProofLabelSourceCollector},
    resolved_ast::{LabelKind, LabelRefEntry, LabelResolution, ModuleId, SurfaceResolvedArena},
    symbols::{SignatureProjectionExtractor, validated_source_symbol_ast},
};
use mizar_session::{
    DiskSourceLoader, Edition, InMemorySessionIdAllocator, ModulePath, PackageId,
    SessionIdAllocator, SnapshotRegistry, SourceInput, SourceOriginInput, SourceRange,
    ToolchainInfo, WorkspaceRoot, hash_text, normalize_path,
};
use mizar_syntax::SurfaceNodeKind;
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    error::Error,
    path::Path,
};

struct LocalOnly;

impl LexicalSummaryProvider for LocalOnly {
    fn resolve_imports(
        &self,
        request: &LexicalEnvironmentRequest<'_>,
    ) -> Result<ResolvedImports, FrontendLexicalEnvironmentError> {
        if !request.import_stubs.is_empty() {
            return Err(FrontendLexicalEnvironmentError::ProviderUnavailable {
                message: "proof navigation requires an import-free source".into(),
            });
        }
        Ok(ResolvedImports {
            imports: vec![],
            summaries: vec![],
            diagnostics: vec![],
        })
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1).peekable();
    let file = args.next().ok_or("expected a path to src/<module>.miz")?;
    let survey = args.len() == 1 && args.peek().is_some_and(|arg| arg == "--survey");
    let path = Path::new(&file).canonicalize()?;
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or("invalid module")?;
    let root = path
        .parent()
        .and_then(Path::parent)
        .ok_or("missing package root")?;
    let loader = DiskSourceLoader::new(root);
    let input = SourceInput {
        package_id: PackageId::new("local"),
        module_path: ModulePath::new(stem),
        normalized_path: normalize_path(root, &path)?,
        edition: Edition::new("2025"),
        origin: SourceOriginInput::Disk { path: path.clone() },
    };
    // Capture the disk text once. This standalone package has no dependencies
    // or verifier configuration.
    let registry = SnapshotRegistry::new();
    let (_, lease, mut sources) = registry.load_snapshot(
        InMemorySessionIdAllocator::new().next_request_id()?,
        (
            WorkspaceRoot::new(root.to_str().ok_or("invalid package root")?),
            vec![],
            hash_text(""),
            ToolchainInfo::new(env!("CARGO_PKG_VERSION")),
            hash_text(""),
        ),
        vec![(loader.clone(), input)],
    )?;
    let (loaded, _) = sources.pop().ok_or("missing captured source")?;
    let output = Frontend::new(
        FrontendSourceLoader::new(loader),
        LocalOnly,
        MizarParserSeam,
    )
    .run_loaded(source_unit_from_loaded(loaded, path))?;
    registry.release_lease(lease.snapshot, lease.lease_id)?;
    if !output.diagnostics.is_empty() {
        return Err(format!("frontend diagnostics: {:?}", output.diagnostics).into());
    }
    let source = output.source;
    let ast = output.ast.ok_or("missing surface AST")?;
    let module = ModuleId::new(source.package_id, source.module_path);
    let namespace = NamespacePath::new(module.path().as_str());
    let shells = DeclarationShellCollector::new(&ast, &module).collect();
    let symbols =
        SignatureProjectionExtractor::new(&ast, &shells, namespace.clone()).collect(&module);
    if !symbols.diagnostics().is_empty() {
        return Err(format!("symbol diagnostics: {:?}", symbols.diagnostics()).into());
    }
    let env = symbols.env();
    let arena = SurfaceResolvedArena::lower(&ast, &module)?;
    arena.validate_against(&ast, &module)?;
    validated_source_symbol_ast(&arena, env)?;
    let contributions = env.contributions().by_source(source.source_id);
    let [local] = contributions.as_slice() else {
        return Err("expected one source contribution".into());
    };
    let expected = ContributionKind::LocalSource {
        source_id: ast.source_id,
    };
    if local.module() != &module || local.kind() != &expected {
        return Err("foreign contribution".into());
    }
    let labels =
        ProofLabelSourceCollector::new(&ast, &module, namespace.clone(), local.id(), &arena)?
            .collect_with_native_proof_organization(env)
            .map_err(|e| format!("native label collection stopped: {e}"))?;
    let result =
        LabelResolver::new(labels.projections()).resolve(&module, &namespace, labels.references());
    let mut declarations = BTreeMap::new();
    for label in labels.projections() {
        let identity = (label.origin_path(), label.kind());
        if declarations.insert(identity, label).is_some() {
            return Err("non-unique label identity".into());
        }
    }
    let target = |entry: &LabelRefEntry| match entry.resolution() {
        LabelResolution::Resolved(link) => declarations.get(&(link.origin(), link.kind())).copied(),
        _ => None,
    };
    let position = |range| {
        source
            .line_map
            .line_column_range(range)
            .expect("validated source range")
    };
    let coordinates = |range| {
        let span = position(range);
        let start = span.start;
        if survey {
            format!(
                "{}:{}..{}:{}",
                start.line, start.column, span.end.line, span.end.column
            )
        } else {
            format!("{}:{}", start.line, start.column)
        }
    };
    let show = |range: SourceRange| {
        let location = coordinates(range);
        let text = &source.source_text[range.start..range.end];
        format!("{location} {text}")
    };
    let citation = |entry: &LabelRefEntry| {
        let destination = match entry.resolution() {
            LabelResolution::Resolved(_) => match target(entry) {
                Some(label) => format!("{:?} {}", label.kind(), show(label.declaration_range())),
                None => "outside collected declarations".into(),
            },
            LabelResolution::Ambiguous(choices) => {
                let candidates = choices
                    .candidates()
                    .iter()
                    .map(|c| show(c.range()))
                    .collect::<Vec<_>>();
                format!("ambiguous (candidates only) {}", candidates.join(", "))
            }
            LabelResolution::Unresolved(_) => "unresolved".into(),
            _ => "unsupported resolution".into(),
        };
        format!("{} -> {destination}", show(entry.site().range()))
    };
    let table = result.table();
    // The native collector records [theorem, owner, token or reference].
    // A conclusion labels its proposition but owns its own justification.
    // Equality steps instead carry the citations for their enclosing chain.
    let mut parents = BTreeMap::new();
    for node in ast.node_views() {
        let child_kind = match node.kind() {
            SurfaceNodeKind::ConclusionStatement => SurfaceNodeKind::Proposition,
            SurfaceNodeKind::IterativeEqualityStatement => SurfaceNodeKind::IterativeEqualityStep,
            _ => continue,
        };
        for child in node.child_views().filter(|c| c.kind() == &child_kind) {
            parents.insert(child.id().index(), node.id().index());
        }
    }
    let owner = |path: &[u32]| {
        let [theorem, statement, _] = path else {
            return Err("missing local owner");
        };
        let id = *statement as usize;
        Ok((*theorem, parents.get(&id).copied().unwrap_or(id)))
    };
    let mut outgoing = BTreeMap::new();
    let mut resolved = BTreeMap::<_, Vec<_>>::new();
    let mut ambiguous = BTreeMap::<_, Vec<_>>::new();
    let mut other = Vec::new();
    let mut sites = BTreeSet::new();
    for (_, entry) in table.iter() {
        sites.insert(entry.site().node());
        let key = owner(entry.origin().structural_path())?;
        if !survey {
            outgoing.entry(key).or_insert_with(Vec::new).push(entry);
            continue;
        }
        let site = entry.site().range();
        if let Some(step) = target(entry).filter(|l| l.kind() == LabelKind::ProofStep) {
            let id = (step.origin_path(), step.kind());
            resolved.entry(id).or_default().push(site);
        } else if let LabelResolution::Ambiguous(choices) = entry.resolution() {
            for candidate in choices.candidates() {
                let id = (candidate.origin(), candidate.kind());
                let range = candidate.range();
                // A range can corroborate an identity, never supply one.
                let confirmed = declarations
                    .get(&id)
                    .filter(|l| l.declaration_range() == range);
                match confirmed {
                    Some(step) if step.kind() == LabelKind::ProofStep => {
                        ambiguous.entry(id).or_default().push(site);
                    }
                    Some(label) => other.push(format!(
                        "{} -> ambiguous candidate {:?} {}",
                        show(site),
                        label.kind(),
                        show(range)
                    )),
                    None => other.push(format!(
                        "{} -> ambiguous candidate {} (identity unknown)",
                        show(site),
                        coordinates(range)
                    )),
                }
            }
        } else {
            other.push(citation(entry));
        }
    }
    println!("{file} (1-based line:column, Unicode characters)");
    println!("Only collected explicit citations. Nested proofs and blocks have separate owners.");
    println!("Order does not imply necessity. Zero citations do not imply safe deletion.");
    println!("Proof acceptance and complete dependencies are outside this view.");
    for diagnostic in result.diagnostics() {
        let primary = show(diagnostic.primary_range());
        print!("{:?} {primary}", diagnostic.kind());
        for &related in diagnostic.related_ranges() {
            print!(" related {}", show(related));
        }
        println!();
    }
    for node in ast.node_views() {
        if node.kind() != &SurfaceNodeKind::Reference {
            continue;
        }
        let id = arena
            .resolved_node_for(node.id())
            .ok_or("missing reference node")?;
        if !sites.contains(&id) {
            println!("outside collection {}", show(node.range()));
        }
    }
    if survey {
        println!("Local proof steps (loaded text, end exclusive).");
        println!("Zero means no collected citation resolved to this step. It may still be needed.");
        for label in labels
            .projections()
            .iter()
            .filter(|l| l.kind() == LabelKind::ProofStep)
        {
            let id = (label.origin_path(), label.kind());
            println!(
                "{:?} {} origin_path={}",
                label.kind(),
                show(label.declaration_range()),
                label.origin_path().as_str()
            );
            for (category, rows) in [
                ("resolved incoming", &resolved),
                ("ambiguous candidate", &ambiguous),
            ] {
                let ranges = rows.get(&id).map_or(&[][..], Vec::as_slice);
                println!("  {category} ({})", ranges.len());
                for &range in ranges {
                    println!("    {}", show(range));
                }
            }
        }
        for row in other {
            println!("citation {row}");
        }
        return Ok(());
    }
    if args.len() == 0 {
        for label in labels.projections() {
            println!("{:?} {}", label.kind(), show(label.declaration_range()));
        }
        for (_, entry) in table.iter() {
            println!("citation {}", citation(entry));
        }
        return Ok(());
    }
    let lines = source.source_text.lines().collect::<Vec<_>>();
    let context = |range| lines[position(range).start.line as usize - 1];
    for selection in args {
        let (line, column) = selection.split_once(':').ok_or("expected LINE:COLUMN")?;
        let point = (line.parse::<u32>()?, column.parse::<u32>()?);
        let selected = |range| {
            let span = position(range);
            (span.start.line, span.start.column) <= point
                && point < (span.end.line, span.end.column)
        };
        let root = if let Some((_, entry)) = table.iter().find(|(_, e)| selected(e.site().range()))
        {
            let line = context(entry.site().range());
            println!("citation {}\n    {line}", citation(entry));
            let Some(label) = target(entry) else { continue };
            label
        } else if let Some(label) = labels
            .projections()
            .iter()
            .find(|l| selected(l.declaration_range()))
        {
            label
        } else {
            println!("{selection} outside collected labels and citations");
            continue;
        };
        let declaration = root.declaration_range();
        let line = context(declaration);
        println!("{:?} {}\n    {line}", root.kind(), show(declaration));
        let uses = table
            .iter()
            .filter(|(_, e)| target(e) == Some(root))
            .map(|(_, e)| e.site().range())
            .collect::<Vec<_>>();
        println!("  resolved citations ({})", uses.len());
        for site in uses {
            println!("    {} | {}", show(site), context(site));
        }

        // Keep every incoming edge, expanding each step once even on converging paths.
        let mut pending = VecDeque::from([(root, 1)]);
        let mut expanded = BTreeSet::new();
        while let Some((step, depth)) = pending.pop_front() {
            let from = show(step.declaration_range());
            if !expanded.insert((step.origin_path(), step.kind())) {
                println!("  {from} reached again (already expanded)");
                continue;
            }
            if step.kind() != LabelKind::ProofStep {
                println!("  {from} outside local steps");
                continue;
            }
            let key = owner(step.origin().structural_path())?;
            let Some(edges) = outgoing.get(&key) else {
                println!("  {from} no direct citations collected for this owner");
                continue;
            };
            for entry in edges {
                println!("  depth {depth} {from} by {}", citation(entry));
                if let Some(next) = target(entry) {
                    pending.push_back((next, depth + 1));
                }
            }
        }
    }
    Ok(())
}
