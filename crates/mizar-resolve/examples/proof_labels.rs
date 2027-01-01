//! List sites in one import-free src/<module>.miz or select positions or a citation boundary.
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
    labels::{LabelProjection, LabelResolver, ProofLabelSourceCollector},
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
    let shared = args.next_if(|arg| arg == "--shared").is_some();
    if shared && args.len() != 1 {
        return Err("expected --shared LINE:COLUMN".into());
    }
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
    let show = |range: SourceRange| {
        let start = position(range).start;
        let text = &source.source_text[range.start..range.end];
        format!("{}:{} {text}", start.line, start.column)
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
    let lines = source.source_text.lines().collect::<Vec<_>>();
    let context = |range| lines[position(range).start.line as usize - 1];
    if !shared && args.next_if(|arg| arg == "--boundary").is_some() {
        let usage = "expected --boundary START..END [BYTE]";
        let interval = args.next().ok_or(usage)?;
        let (start, end) = interval.split_once("..").ok_or(usage)?;
        let selection = start.parse::<usize>()?..end.parse::<usize>()?;
        let cursor = args.next().map(|s| s.parse::<usize>()).transpose()?;
        if selection.is_empty() || args.len() != 0 {
            return Err(usage.into());
        }

        let original = |offset| match &source.loading_map {
            Some(map) => map
                .original_offset_for_loaded(source.source_id, offset)
                .map_err(|_| "missing original offset"),
            None => Ok(offset),
        };
        // Only exact character boundaries survive the inverse lookup. Never
        // round a cursor inside a removed BOM, a CRLF pair or a UTF-8 character.
        for byte in [selection.start, selection.end].into_iter().chain(cursor) {
            let (mut low, mut high) = (0, source.source_text.len());
            while low < high {
                let mid = low + (high - low) / 2;
                if original(mid)? < byte {
                    low = mid + 1;
                } else {
                    high = mid;
                }
            }
            if original(low)? != byte || !source.source_text.is_char_boundary(low) {
                return Err(format!("invalid original byte boundary {byte}").into());
            }
        }
        let bytes = |range: SourceRange| -> Result<_, &'static str> {
            if range.source_id != source.source_id || range.start >= range.end {
                return Err("expected a nonempty range in the captured source");
            }
            Ok(original(range.start)?..original(range.end)?)
        };
        // Both native paths start with the enclosing theorem node index.
        let mut theorem = None;
        for node in ast.node_views() {
            if !matches!(
                node.kind(),
                SurfaceNodeKind::TheoremItem | SurfaceNodeKind::LemmaItem
            ) {
                continue;
            }
            let span = bytes(node.range())?;
            if span.start <= selection.start && selection.end <= span.end {
                if theorem.is_some() {
                    return Err("ambiguous enclosing theorem".into());
                }
                theorem = Some(u32::try_from(node.id().index())?);
            }
        }
        let theorem = theorem.ok_or("select an interval within one theorem")?;
        let inside = |span: &std::ops::Range<usize>| {
            if selection.start <= span.start && span.end <= selection.end {
                Some(true)
            } else if span.end <= selection.start || selection.end <= span.start {
                Some(false)
            } else {
                None
            }
        };
        println!("{file} original bytes {selection:?} (1-based line:column, Unicode characters)");
        println!("Only collected explicit citations. Proof acceptance is outside this view.");
        let mut found = false;
        for (_, entry) in table.iter() {
            if entry.origin().structural_path().first() != Some(&theorem) {
                continue;
            }
            let site = entry.site().range();
            let from = bytes(site)?;
            let Some(site_inside) = inside(&from) else {
                println!("partial overlap {}", citation(entry));
                continue;
            };
            let Some(label) = target(entry) else {
                println!("excluded {}", citation(entry));
                continue;
            };
            if label.kind() != LabelKind::ProofStep
                || label.origin().structural_path().first() != Some(&theorem)
            {
                println!("outside theorem {}", citation(entry));
                continue;
            }
            let declaration = label.declaration_range();
            let to = bytes(declaration)?;
            let Some(label_inside) = inside(&to) else {
                println!("partial overlap {}", citation(entry));
                continue;
            };
            if site_inside == label_inside
                || cursor.is_some_and(|byte| !from.contains(&byte) && !to.contains(&byte))
            {
                continue;
            }
            found = true;
            let direction = if site_inside { "outgoing" } else { "incoming" };
            let line = context(site);
            println!(
                "{direction} site {} {from:?} -> declaration {} {to:?}\n    {line}",
                show(site),
                show(declaration)
            );
        }
        if !found {
            println!("no matching crossing citations");
        }
        return Ok(());
    }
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
    let mut sites = BTreeSet::new();
    for (_, entry) in table.iter() {
        sites.insert(entry.site().node());
        outgoing
            .entry(owner(entry.origin().structural_path())?)
            .or_insert_with(Vec::new)
            .push(entry);
    }
    println!("{file} (1-based line:column, Unicode characters)");
    println!("Only collected explicit citations. Nested proofs and blocks have separate owners.");
    println!("Order does not imply necessity. Zero citations do not imply safe deletion.");
    println!("Proof acceptance and complete dependencies are outside this view.");
    if !shared {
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
        if shared {
            // A statement's citations can only be attributed to a single local label.
            let mut labels_per_owner = BTreeMap::new();
            for step in labels
                .projections()
                .iter()
                .filter(|l| l.kind() == LabelKind::ProofStep)
            {
                let key = owner(step.origin().structural_path())?;
                *labels_per_owner.entry(key).or_insert(0_usize) += 1;
            }
            let unique_owner = |step: &LabelProjection| {
                let key = owner(step.origin().structural_path()).ok()?;
                (step.kind() == LabelKind::ProofStep && labels_per_owner.get(&key) == Some(&1))
                    .then_some(key)
            };
            let start = unique_owner(root).ok_or("select a uniquely owned local proof step")?;
            let local = |entry: &LabelRefEntry| {
                let step = target(entry)?;
                let key = unique_owner(step)?;
                (key.0 == start.0).then_some((step.origin_path(), key))
            };

            // Group repeated sites before expanding each distinct first target once.
            let mut branches = BTreeMap::new();
            for &entry in outgoing.get(&start).into_iter().flatten() {
                if let Some(branch) = local(entry) {
                    branches.entry(branch).or_insert_with(Vec::new).push(entry);
                } else {
                    println!("  excluded direct citation {}", citation(entry));
                }
            }
            let mut matches = BTreeMap::new();
            for branch in branches.keys() {
                for &entry in outgoing.get(&branch.1).into_iter().flatten() {
                    if let Some((base, _)) = local(entry) {
                        matches
                            .entry(base)
                            .or_insert_with(BTreeMap::new)
                            .entry(branch)
                            .or_insert_with(Vec::new)
                            .push(entry);
                    }
                }
            }
            matches.retain(|_, paths| paths.len() >= 2);
            if matches.is_empty() {
                println!("  no shared second hop among eligible citations");
            }
            for (base, paths) in matches {
                let label = declarations[&(base, LabelKind::ProofStep)];
                println!("  shared second hop {}", show(label.declaration_range()));
                for (branch, sites) in paths {
                    for first in &branches[branch] {
                        println!("    via {}", citation(first));
                    }
                    for site in sites {
                        println!("      by {}", citation(site));
                    }
                }
            }
            return Ok(());
        }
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
