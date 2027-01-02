//! List sites in one import-free src/<module>.miz or select one or more positions.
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
    let mode = args.next_if(|arg| {
        matches!(
            arg.as_str(),
            "--shared"
                | "--reading-order"
                | "--reading-delta"
                | "--reading-ready"
                | "--reading-check"
                | "--reading-repair"
                | "--reading-layers"
                | "--reading-critical-path"
                | "--reading-avoidance"
                | "--reading-partition"
                | "--reading-edge"
        )
    });
    let delta = mode.as_deref() == Some("--reading-delta");
    let stages = mode.as_deref() == Some("--reading-ready");
    let check = mode.as_deref() == Some("--reading-check");
    let layers = mode.as_deref() == Some("--reading-layers");
    let avoidance = mode.as_deref() == Some("--reading-avoidance");
    let edge = mode.as_deref() == Some("--reading-edge");
    let paired = edge || mode.as_deref() == Some("--reading-partition");
    let critical = avoidance || paired || mode.as_deref() == Some("--reading-critical-path");
    let repair = layers || critical || mode.as_deref() == Some("--reading-repair");
    let avoidance_usage =
        "expected --reading-avoidance TARGET STEP ... --avoid STEP ... [--avoid STEP ...]";
    if avoidance && args.len() < 4 {
        return Err(avoidance_usage.into());
    }
    let pair_usage = if edge {
        "expected --reading-edge TARGET STEP ... --pair PREREQUISITE DEPENDENT [--pair PREREQUISITE DEPENDENT ...]"
    } else {
        "expected --reading-partition TARGET STEP ... --pair FIRST SECOND [--pair FIRST SECOND ...]"
    };
    if paired && args.len() < 5 {
        return Err(pair_usage.into());
    }
    if let Some(flag) = &mode
        && (check || repair)
        && args.len() < 2
    {
        return Err(format!("expected {flag} TARGET STEP [STEP ...]").into());
    }
    if stages && args.len() == 0 {
        let usage = "--reading-ready TARGET [READ ...] [--then READ ...] [--undo READ]";
        return Err(format!("expected {usage}").into());
    }
    if delta && args.len() != 2 {
        return Err("expected --reading-delta READ_LINE:COLUMN NEXT_LINE:COLUMN".into());
    }
    let multi_step = delta || stages || check || repair;
    if let Some(flag) = &mode
        && !multi_step
        && args.len() != 1
    {
        return Err(format!("expected {flag} LINE:COLUMN").into());
    }
    let reading_order = multi_step || mode.as_deref() == Some("--reading-order");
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
    let mut unowned = Vec::new();
    let mut sites = BTreeSet::new();
    for (_, entry) in table.iter() {
        sites.insert(entry.site().node());
        let key = owner(entry.origin().structural_path());
        if reading_order && key.is_err() {
            unowned.push(entry);
            continue;
        }
        outgoing.entry(key?).or_insert_with(Vec::new).push(entry);
    }
    println!("{file} (1-based line:column, Unicode characters)");
    println!("Only collected explicit citations. Nested proofs and blocks have separate owners.");
    println!("Order does not imply necessity. Zero citations do not imply safe deletion.");
    println!("Proof acceptance and complete dependencies are outside this view.");
    if mode.is_none() {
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
    let lines = source.source_text.lines().collect::<Vec<_>>();
    let context = |range| lines[position(range).start.line as usize - 1];
    let selected_at = |selection: &str| -> Result<_, Box<dyn Error>> {
        let (line, column) = selection.split_once(':').ok_or("expected LINE:COLUMN")?;
        let point = (line.parse::<u32>()?, column.parse::<u32>()?);
        Ok(move |range| {
            let span = position(range);
            (span.start.line, span.start.column) <= point
                && point < (span.end.line, span.end.column)
        })
    };
    let mut read = None;
    while let Some(selection) = args.next() {
        let selected = selected_at(&selection)?;
        let root = if let Some((_, entry)) = table.iter().find(|(_, e)| selected(e.site().range()))
        {
            let line = context(entry.site().range());
            println!("citation {}\n    {line}", citation(entry));
            let Some(label) = target(entry) else {
                if multi_step {
                    return Err("select a resolved local proof step".into());
                }
                if reading_order {
                    println!("  open reference, no local starting step");
                }
                continue;
            };
            label
        } else if let Some(label) = labels
            .projections()
            .iter()
            .find(|l| selected(l.declaration_range()))
        {
            label
        } else {
            if multi_step {
                return Err(format!("{selection} outside collected labels and citations").into());
            }
            println!("{selection} outside collected labels and citations");
            continue;
        };
        let declaration = root.declaration_range();
        if !reading_order {
            let line = context(declaration);
            println!("{:?} {}\n    {line}", root.kind(), show(declaration));
        }
        if mode.is_some() {
            // A statement's citations can only be attributed to a single local label.
            let mut labels_per_owner = BTreeMap::new();
            for step in labels
                .projections()
                .iter()
                .filter(|l| l.kind() == LabelKind::ProofStep)
            {
                let key = owner(step.origin().structural_path());
                if reading_order && key.is_err() {
                    continue;
                }
                *labels_per_owner.entry(key?).or_insert(0_usize) += 1;
            }
            let unique_owner = |step: &LabelProjection| {
                let key = owner(step.origin().structural_path()).ok()?;
                (step.kind() == LabelKind::ProofStep && labels_per_owner.get(&key) == Some(&1))
                    .then_some(key)
            };
            let Some(start) = unique_owner(root) else {
                if reading_order && !multi_step {
                    println!("  open {} (external or unknown owner)", show(declaration));
                    return Ok(());
                }
                return Err("select a uniquely owned local proof step".into());
            };
            let local = |entry: &LabelRefEntry| {
                let step = target(entry).ok_or("no local target")?;
                if step.kind() != LabelKind::ProofStep {
                    return Err("external");
                }
                let key = unique_owner(step).ok_or("unknown owner")?;
                (key.0 == start.0)
                    .then_some((step.origin_path(), key))
                    .ok_or("external")
            };

            if reading_order {
                if let Some((theorem, _)) = &read
                    && *theorem != start.0
                {
                    return Err("select two local steps in the same theorem".into());
                }
                if delta {
                    let side = if read.is_none() { "Read" } else { "Next" };
                    println!("{side} step {}", show(declaration));
                }
                for entry in &unowned {
                    if entry.origin().structural_path().first() == Some(&start.0) {
                        println!("  open (unknown owner) {}", citation(entry));
                    }
                }
                let range = |id| declarations[&(id, LabelKind::ProofStep)].declaration_range();
                let mut pending = vec![(root.origin_path(), start)];
                let mut remaining = BTreeMap::new();
                let mut cited_by = BTreeMap::new();
                let mut ready = BTreeSet::new();
                while let Some((id, key)) = pending.pop() {
                    if remaining.contains_key(&id) {
                        continue;
                    }
                    let mut count = 0_usize;
                    for &entry in outgoing.get(&key).into_iter().flatten() {
                        match local(entry) {
                            Ok((prerequisite, owner)) => {
                                pending.push((prerequisite, owner));
                                cited_by
                                    .entry(prerequisite)
                                    .or_insert_with(Vec::new)
                                    .push((id, entry.site().range()));
                                count += 1;
                            }
                            Err(reason) => println!(
                                "  open ({reason}) from {} by {}",
                                show(range(id)),
                                citation(entry)
                            ),
                        }
                    }
                    remaining.insert(id, count);
                    if count == 0 {
                        ready.insert((range(id).start, id));
                    }
                }

                // Count and release one edge per site, even for repeated citations.
                let mut order = Vec::new();
                while let Some((_, id)) = ready.pop_first() {
                    order.push(id);
                    for &(caller, _) in cited_by.get(&id).into_iter().flatten() {
                        let count = remaining.get_mut(&caller).expect("reachable caller");
                        *count -= 1;
                        if *count == 0 {
                            ready.insert((range(caller).start, caller));
                        }
                    }
                }
                if stages {
                    let mut steps = remaining.keys().copied().collect::<Vec<_>>();
                    steps.sort_by_key(|&id| range(id).start);
                    let mut marked = BTreeSet::new();
                    let marks = args.collect::<Vec<_>>();
                    let (marks, undo) = match marks.as_slice() {
                        [before @ .., flag, mark] if flag == "--undo" => {
                            (before, Some((true, std::slice::from_ref(mark))))
                        }
                        all => (all, None),
                    };
                    let batches = marks.split(|arg| arg == "--then").map(|set| (false, set));
                    println!(
                        "Local reading progress for {} (open references stay open)",
                        show(declaration)
                    );
                    for (stage, (remove, batch)) in batches.chain(undo).enumerate() {
                        if stage > 0 && batch.is_empty() {
                            return Err("expected read positions after --then".into());
                        }
                        for mark in batch {
                            let selected = selected_at(mark)?;
                            let id = steps
                                .iter()
                                .copied()
                                .find(|&id| selected(range(id)))
                                .ok_or_else(|| {
                                    format!("{mark} outside reachable local declarations")
                                })?;
                            // A whole cycle could otherwise pass a predecessor-closure check.
                            if remaining[&id] != 0 {
                                return Err(format!("{mark} depends on a citation cycle").into());
                            }
                            if !remove {
                                marked.insert(id);
                                continue;
                            }
                            if !marked.remove(&id) {
                                return Err(format!("{mark} is not marked read").into());
                            }
                            // Follow only read callers. First discovery gives each removed
                            // step one shortest chain of citation sites back to the selection.
                            let mut queue = VecDeque::from([id]);
                            let mut reason = BTreeMap::new();
                            println!("Undo {}", show(range(id)));
                            while let Some(step) = queue.pop_front() {
                                print!("  removed {}", show(range(step)));
                                let mut current = step;
                                while let Some(&(site, next)) = reason.get(&current) {
                                    print!(" via {} -> {}", show(site), show(range(next)));
                                    current = next;
                                }
                                println!();
                                for &(caller, site) in cited_by.get(&step).into_iter().flatten() {
                                    if marked.remove(&caller) {
                                        reason.insert(caller, (site, step));
                                        queue.push_back(caller);
                                    }
                                }
                            }
                        }
                        let mut blocked = BTreeSet::new();
                        let mut blockers = Vec::new();
                        for (&id, uses) in &cited_by {
                            if marked.contains(&id) {
                                continue;
                            }
                            for &(caller, site) in uses {
                                if marked.contains(&caller) {
                                    return Err(format!(
                                        "{} still needs {}",
                                        show(range(caller)),
                                        show(site)
                                    )
                                    .into());
                                }
                                blocked.insert(caller);
                                blockers.push((site, caller, id));
                            }
                        }
                        let ready_count = steps.len() - marked.len() - blocked.len();
                        println!(
                            "Stage {} ({} read, {ready_count} ready)",
                            stage + 1,
                            marked.len()
                        );
                        for &id in &steps {
                            if marked.contains(&id) {
                                println!("  read {}", show(range(id)));
                            } else if !blocked.contains(&id) {
                                println!("  ready {}", show(range(id)));
                            }
                        }
                        blockers.sort_by_key(|(site, _, _)| site.start);
                        for (site, caller, id) in blockers {
                            println!(
                                "  {} waits at {} for {}",
                                show(range(caller)),
                                show(site),
                                show(range(id))
                            );
                        }
                        if order.len() != remaining.len() {
                            println!("  cycle remains in resolved local citations");
                        }
                    }
                    return Ok(());
                }
                if order.len() != remaining.len() {
                    println!("  cycle in resolved citations, no reading order");
                    return Ok(());
                }
                if check || repair {
                    let mut plan = Vec::new();
                    let mut requested = BTreeMap::new();
                    let mut exclusions = Vec::new();
                    let mut pairs = Vec::new();
                    for mark in args {
                        if paired && mark == "--pair" {
                            pairs.push(Vec::new());
                            continue;
                        }
                        if avoidance && mark == "--avoid" {
                            exclusions.push(BTreeSet::new());
                            continue;
                        }
                        let selected = selected_at(&mark)?;
                        let id = order
                            .iter()
                            .copied()
                            .find(|&id| selected(range(id)))
                            .ok_or_else(|| {
                                format!("{mark} outside reachable local declarations")
                            })?;
                        if let Some(pair) = pairs.last_mut() {
                            pair.push(id);
                            continue;
                        }
                        if let Some(set) = exclusions.last_mut() {
                            set.insert(id);
                            continue;
                        }
                        let positions = requested.entry(id).or_insert_with(Vec::new);
                        if check && !positions.is_empty() {
                            return Err(format!("duplicate step {}", show(range(id))).into());
                        }
                        positions.push(plan.len() + 1);
                        plan.push(id);
                    }
                    if avoidance
                        && (plan.is_empty()
                            || exclusions.is_empty()
                            || exclusions.iter().any(BTreeSet::is_empty))
                    {
                        return Err(avoidance_usage.into());
                    }
                    if paired && (plan.is_empty() || pairs.is_empty()) {
                        return Err(pair_usage.into());
                    }
                    for pair in &pairs {
                        let [first, second] = pair.as_slice() else {
                            return Err(pair_usage.into());
                        };
                        if first == second {
                            return Err("select two distinct steps for --pair".into());
                        }
                    }
                    let mut prerequisites = BTreeMap::new();
                    for (&id, uses) in &cited_by {
                        for &(caller, site) in uses {
                            prerequisites
                                .entry(caller)
                                .or_insert_with(Vec::new)
                                .push((site, id));
                        }
                    }
                    let mut done = BTreeSet::new();
                    if repair {
                        for sites in prerequisites.values_mut() {
                            sites.sort_by_key(|(site, _)| site.start);
                        }
                        println!("Repaired reading plan for {}", show(declaration));
                        let mut repaired = Vec::new();
                        for (index, step) in plan.into_iter().enumerate() {
                            let request = index + 1;
                            let mut stack = vec![(step, None, false)];
                            while let Some((id, reason, expanded)) = stack.pop() {
                                if done.contains(&id) {
                                    continue;
                                }
                                // Emit after the prerequisites, visiting the first citation first.
                                if !expanded && let Some(sites) = prerequisites.get(&id) {
                                    stack.push((id, reason, true));
                                    for &(site, dep) in sites.iter().rev() {
                                        stack.push((dep, Some((id, site)), false));
                                    }
                                    continue;
                                }
                                done.insert(id);
                                if layers || critical {
                                    repaired.push(id);
                                }
                                let label = show(range(id));
                                if let Some(positions) = requested.get(&id) {
                                    let action = if reason.is_some() { "move" } else { "keep" };
                                    print!("  {action} {label} (requested {positions:?})");
                                } else {
                                    print!("  insert {label}");
                                }
                                if let Some((caller, site)) = reason {
                                    print!(
                                        " before request {request}, {} cites {}",
                                        show(range(caller)),
                                        show(site)
                                    );
                                }
                                println!();
                            }
                        }
                        if critical {
                            for id in exclusions.iter().flatten().chain(pairs.iter().flatten()) {
                                if !done.contains(id) {
                                    return Err(format!(
                                        "{} outside repaired plan",
                                        show(range(id))
                                    )
                                    .into());
                                }
                            }
                            // Keep only the longest alternatives, adding their counts on ties.
                            let overflow = "local chain count exceeds u128";
                            let longest = |best: (usize, u128), next: (usize, u128)| {
                                if best.0 != next.0 {
                                    return Ok(best.max(next));
                                }
                                best.1
                                    .checked_add(next.1)
                                    .map(|n| (best.0, n))
                                    .ok_or(overflow)
                            };
                            let mut forward = BTreeMap::new();
                            let mut backward = BTreeMap::new();
                            // Count step sequences, so repeated citation sites give one edge.
                            for &id in &repaired {
                                let deps = prerequisites
                                    .get(&id)
                                    .into_iter()
                                    .flatten()
                                    .map(|&(_, dep)| dep)
                                    .collect::<BTreeSet<_>>();
                                let (len, count) = deps
                                    .into_iter()
                                    .map(|dep| forward[dep])
                                    .try_fold((0, 1), longest)?;
                                forward.insert(id, (len + 1, count));
                            }
                            for &id in repaired.iter().rev() {
                                let users = cited_by
                                    .get(&id)
                                    .into_iter()
                                    .flatten()
                                    .map(|&(caller, _)| caller)
                                    .filter(|caller| done.contains(caller))
                                    .collect::<BTreeSet<_>>();
                                let (len, count) = users
                                    .into_iter()
                                    .map(|caller| backward[caller])
                                    .try_fold((0, 1), longest)?;
                                backward.insert(id, (len + 1, count));
                            }
                            let (length, total) =
                                forward.values().copied().try_fold((0, 0), longest)?;
                            let (mut all, mut some, mut none) =
                                (Vec::new(), Vec::new(), Vec::new());
                            for &id in &repaired {
                                let (prefix, starts) = forward[id];
                                let (suffix, ends) = backward[id];
                                // The two halves share exactly this step.
                                let group = if prefix + suffix - 1 != length {
                                    &mut none
                                } else if starts.checked_mul(ends).ok_or(overflow)? == total {
                                    &mut all
                                } else {
                                    &mut some
                                };
                                group.push(show(range(id)));
                            }
                            println!("Longest local chains: {total} (length {length} in steps)");
                            for (name, steps) in [("all", all), ("some", some), ("none", none)] {
                                let list = if steps.is_empty() {
                                    "(empty)".to_owned()
                                } else {
                                    steps.join(", ")
                                };
                                println!("  on {name}: {list}");
                            }
                            let report = |name: &str,
                                          required: &[_],
                                          excluded: &BTreeSet<_>,
                                          cut| {
                                let mut paths = BTreeMap::new();
                                let mut surviving = 0_u128;
                                let mut last = None;
                                for &id in &repaired {
                                    let depth = forward[id].0;
                                    // Each longest chain visits exactly one step at each depth.
                                    if depth + backward[id].0 - 1 != length
                                        || excluded.contains(id)
                                        || required
                                            .iter()
                                            .any(|&step| forward[step].0 == depth && step != id)
                                    {
                                        continue;
                                    }
                                    // Only consecutive original depths can extend a longest chain.
                                    let mut count = u128::from(depth == 1);
                                    let mut previous = None;
                                    let mut seen = BTreeSet::new();
                                    for &(_, dep) in prerequisites.get(&id).into_iter().flatten() {
                                        if forward[dep].0 + 1 == depth
                                            && cut != Some((dep, id))
                                            && seen.insert(dep)
                                            && let Some(&(ways, _)) = paths.get(dep)
                                        {
                                            count = count.checked_add(ways).ok_or(overflow)?;
                                            previous.get_or_insert(dep);
                                        }
                                    }
                                    if count == 0 {
                                        continue;
                                    }
                                    paths.insert(id, (count, previous));
                                    if depth == length {
                                        surviving = surviving.checked_add(count).ok_or(overflow)?;
                                        last.get_or_insert(id);
                                    }
                                }
                                if edge {
                                    println!("  using edge: {}", total - surviving);
                                }
                                println!("{name}: {surviving}");
                                let mut chain = Vec::new();
                                while let Some(id) = last {
                                    chain.push(show(range(id)));
                                    last = paths[id].1;
                                }
                                chain.reverse();
                                if !chain.is_empty() {
                                    println!("  representative: {}", chain.join(" -> "));
                                }
                                Ok::<_, &'static str>(())
                            };
                            for excluded in exclusions {
                                let names = repaired
                                    .iter()
                                    .filter(|id| excluded.contains(*id))
                                    .map(|&id| show(range(id)))
                                    .collect::<Vec<_>>()
                                    .join(", ");
                                let title = format!("Original longest chains avoiding {names}");
                                report(&title, &[], &excluded, None)?;
                            }
                            for pair in pairs {
                                let (first, second) = (pair[0], pair[1]);
                                if edge {
                                    println!(
                                        "Step pair {} -> {}",
                                        show(range(first)),
                                        show(range(second))
                                    );
                                    let sites = prerequisites
                                        .get(&second)
                                        .into_iter()
                                        .flatten()
                                        .filter(|&&(_, dep)| dep == first)
                                        .map(|&(site, _)| show(site))
                                        .collect::<Vec<_>>();
                                    if sites.is_empty() {
                                        println!("  no direct edge (0 citation sites)");
                                    } else {
                                        println!(
                                            "  citation sites ({}): {}",
                                            sites.len(),
                                            sites.join(", ")
                                        );
                                    }
                                    report(
                                        "  avoiding edge",
                                        &[],
                                        &BTreeSet::new(),
                                        Some((first, second)),
                                    )?;
                                    continue;
                                }
                                println!(
                                    "Original longest chains for {} and {}",
                                    show(range(first)),
                                    show(range(second))
                                );
                                report("  both", &pair, &BTreeSet::new(), None)?;
                                report("  first only", &[first], &BTreeSet::from([second]), None)?;
                                report("  second only", &[second], &BTreeSet::from([first]), None)?;
                                report("  neither", &[], &BTreeSet::from([first, second]), None)?;
                            }
                        } else if layers {
                            let mut paths = BTreeMap::<_, (usize, Option<_>)>::new();
                            let mut groups = BTreeMap::new();
                            for id in repaired {
                                // Repair emitted every prerequisite first. Keep the first tie.
                                let mut layer = 1;
                                let mut previous = None;
                                for &(_, dep) in prerequisites.get(&id).into_iter().flatten() {
                                    let candidate = paths[dep].0 + 1;
                                    if candidate > layer {
                                        layer = candidate;
                                        previous = Some(dep);
                                    }
                                }
                                paths.insert(id, (layer, previous));
                                groups
                                    .entry(layer)
                                    .or_insert_with(Vec::new)
                                    .push(show(range(id)));
                            }
                            println!("Earliest local reading layers");
                            for (layer, steps) in groups {
                                let note = if steps.len() > 1 {
                                    " (read together)"
                                } else {
                                    ""
                                };
                                println!("  layer {layer}{note}: {}", steps.join(", "));
                            }
                            if done.contains(root.origin_path()) {
                                let mut chain = Vec::new();
                                let mut next = Some(root.origin_path());
                                while let Some(id) = next {
                                    chain.push(show(range(id)));
                                    next = paths[id].1;
                                }
                                chain.reverse();
                                println!("One longest local chain: {}", chain.join(" -> "));
                            } else {
                                println!("Target absent from repaired plan, no chain to target");
                            }
                        }
                        return Ok(());
                    }
                    for (index, step) in plan.into_iter().enumerate() {
                        let mut unread = prerequisites
                            .get(&step)
                            .into_iter()
                            .flatten()
                            .filter(|(_, id)| !done.contains(id))
                            .copied()
                            .collect::<Vec<_>>();
                        if unread.is_empty() {
                            done.insert(step);
                            continue;
                        }
                        println!("First break at step {}: {}", index + 1, show(range(step)));
                        unread.sort_by_key(|(site, _)| site.start);
                        let mut needed = BTreeSet::new();
                        for (site, id) in unread {
                            println!("  unread citation {} -> {}", show(site), show(range(id)));
                            needed.insert(id);
                        }
                        // In reverse order each caller precedes all its prerequisites.
                        for &id in order.iter().rev() {
                            if needed.contains(&id) {
                                for &(_, dep) in prerequisites.get(&id).into_iter().flatten() {
                                    if !done.contains(&dep) {
                                        needed.insert(dep);
                                    }
                                }
                            }
                        }
                        for id in order {
                            if needed.contains(&id) {
                                println!("  insert {}", show(range(id)));
                            }
                        }
                        return Ok(());
                    }
                    println!(
                        "All {} proposed steps respect local citation order",
                        done.len()
                    );
                    return Ok(());
                }
                for uses in cited_by.values_mut() {
                    uses.sort_by_key(|(_, site)| site.start);
                }
                // Check both full closures for cycles before subtracting the read steps.
                if delta {
                    let Some((_, read)) = &read else {
                        read = Some((start.0, order.into_iter().collect::<BTreeSet<_>>()));
                        continue;
                    };
                    let (shared, additional): (Vec<_>, Vec<_>) =
                        order.into_iter().partition(|id| read.contains(id));
                    println!("Shared steps already read ({})", shared.len());
                    for id in shared {
                        println!("  {}", show(range(id)));
                        for &(caller, site) in cited_by.get(&id).into_iter().flatten() {
                            if !read.contains(&caller) {
                                println!(
                                    "    return from {} via {}",
                                    show(range(caller)),
                                    show(site)
                                );
                            }
                        }
                    }
                    println!("Additional reading order ({})", additional.len());
                    for id in additional {
                        println!("  {}", show(range(id)));
                    }
                    return Ok(());
                }
                println!("Reading order for resolved local citations");
                for id in order {
                    println!("  {}", show(range(id)));
                    if let Some(uses) = cited_by.get(&id) {
                        for &(caller, site) in uses {
                            let at = position(site).start;
                            println!(
                                "    cited at {}:{} by {}",
                                at.line,
                                at.column,
                                show(range(caller))
                            );
                        }
                    }
                }
                return Ok(());
            }

            // Group repeated sites before expanding each distinct first target once.
            let mut branches = BTreeMap::new();
            for &entry in outgoing.get(&start).into_iter().flatten() {
                if let Ok(branch) = local(entry) {
                    branches.entry(branch).or_insert_with(Vec::new).push(entry);
                } else {
                    println!("  excluded direct citation {}", citation(entry));
                }
            }
            let mut matches = BTreeMap::new();
            for branch in branches.keys() {
                for &entry in outgoing.get(&branch.1).into_iter().flatten() {
                    if let Ok((base, _)) = local(entry) {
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
