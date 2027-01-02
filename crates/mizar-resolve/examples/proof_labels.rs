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
    collections::{BTreeMap, BTreeSet, VecDeque, btree_map::Entry},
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
                | "--open-routes"
                | "--closed-subset"
                | "--site-recovery"
                | "--minimum-sites"
                | "--site-budget"
        )
    });
    let delta = mode.as_deref() == Some("--reading-delta");
    let stages = mode.as_deref() == Some("--reading-ready");
    let routes = mode.as_deref() == Some("--open-routes");
    let recovery = mode.as_deref() == Some("--site-recovery");
    let budget = mode.as_deref() == Some("--site-budget");
    let requirements = budget || mode.as_deref() == Some("--minimum-sites");
    let subset = requirements || recovery || mode.as_deref() == Some("--closed-subset");
    let trace_open = routes || subset;
    if let Some(flag) = &mode
        && subset
        && args.len() == 0
    {
        return Err(format!("expected {flag} GOAL [GOAL ...]").into());
    }
    if stages && args.len() == 0 {
        return Err("expected --reading-ready TARGET [READ ...] [--then READ ...]".into());
    }
    if delta && args.len() != 2 {
        return Err("expected --reading-delta READ_LINE:COLUMN NEXT_LINE:COLUMN".into());
    }
    if let Some(flag) = &mode
        && !delta
        && !stages
        && !subset
        && args.len() != 1
    {
        return Err(format!("expected {flag} LINE:COLUMN").into());
    }
    let require_local = stages || delta || trace_open;
    let reading_order = require_local || mode.as_deref() == Some("--reading-order");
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
        if reading_order && !trace_open && key.is_err() {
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
    let mut pending = Vec::new();
    let mut goals = BTreeMap::new();
    let mut comparisons = Vec::new();
    while let Some(mut selection) = args.next() {
        if budget && selection == "--require" {
            comparisons.push((BTreeSet::new(), Vec::new()));
            selection = args.next().ok_or("expected --require GOAL [GOAL ...]")?;
        }
        let selected = selected_at(&selection)?;
        let root = if let Some((_, entry)) = table.iter().find(|(_, e)| selected(e.site().range()))
        {
            let line = context(entry.site().range());
            println!("citation {}\n    {line}", citation(entry));
            let Some(label) = target(entry) else {
                if require_local {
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
            if require_local {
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
                if reading_order && !trace_open && key.is_err() {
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
                if reading_order && !require_local {
                    println!("  open {} (external or unknown owner)", show(declaration));
                    return Ok(());
                }
                return Err("select a uniquely owned local proof step".into());
            };
            const EXTERNAL: &str = "external";
            let local = |entry: &LabelRefEntry| {
                let step = target(entry).ok_or("no local target")?;
                if step.kind() != LabelKind::ProofStep {
                    return Err(EXTERNAL);
                }
                let key = unique_owner(step).ok_or("unknown owner")?;
                (key.0 == start.0)
                    .then_some((step.origin_path(), key))
                    .ok_or(EXTERNAL)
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
                pending.push((root.origin_path(), start));
                if subset {
                    if requirements {
                        let goal = (declaration.start, root.origin_path());
                        if let Some((group, _)) = comparisons.last_mut() {
                            if !goals.contains_key(&goal) {
                                return Err("required goal must be among selected goals".into());
                            }
                            group.insert(goal);
                        } else {
                            goals.insert(goal, Vec::new());
                        }
                    } else {
                        println!("Goal {}", show(declaration));
                    }
                    // Pair a prohibition with the immediately preceding requirement.
                    // Keep positions until the selected goals' open sites are known.
                    while budget && args.next_if(|arg| arg == "--forbid").is_some() {
                        let mut positions = Vec::new();
                        while let Some(site) =
                            args.next_if(|arg| arg != "--forbid" && arg != "--require")
                        {
                            positions.push(site);
                        }
                        if positions.is_empty() {
                            return Err("expected --forbid SITE [SITE ...]".into());
                        }
                        match comparisons.last_mut() {
                            Some((_, sites)) if sites.is_empty() => *sites = positions,
                            _ => comparisons.push((BTreeSet::new(), positions)),
                        }
                    }
                    if args.peek().is_some() {
                        continue;
                    }
                    if pending.iter().any(|(_, key)| key.0 != start.0) {
                        return Err("select local steps in the same theorem".into());
                    }
                }
                let mut remaining = BTreeMap::new();
                let mut cited_by = BTreeMap::new();
                let mut open = Vec::new();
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
                            Err(reason) if trace_open => open.push((id, entry, reason)),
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

                open.sort_by_key(|(_, entry, _)| entry.site().range().start);
                if subset {
                    let can_allow = |entry: &LabelRefEntry, reason: &str| {
                        reason == EXTERNAL
                            || matches!(entry.resolution(), LabelResolution::Unresolved(_))
                    };
                    // Only callers inherit an open site. Shared prerequisites can survive.
                    let blocked_by = |mut excluded: BTreeSet<_>| {
                        let mut queue = VecDeque::from_iter(excluded.iter().copied());
                        while let Some(id) = queue.pop_front() {
                            for &(caller, _) in cited_by.get(&id).into_iter().flatten() {
                                if excluded.insert(caller) {
                                    queue.push_back(caller);
                                }
                            }
                        }
                        excluded
                    };
                    if requirements {
                        for &(_, entry, reason) in &open {
                            if !can_allow(entry, reason) {
                                return Err(
                                    format!("cannot allow ({reason}) {}", citation(entry)).into()
                                );
                            }
                        }
                        if budget {
                            println!("Hypothetical site budgets. Resolution is unchanged.");
                        } else {
                            println!(
                                "Minimum hypothetical set (size {}). Resolution is unchanged.",
                                open.len()
                            );
                        }
                        // With every other occurrence allowed, this one still blocks
                        // precisely the goals that reach its owner.
                        for (i, &(owner, entry, reason)) in open.iter().enumerate() {
                            let blocked = blocked_by(BTreeSet::from([owner]));
                            let mut affected = Vec::new();
                            for (&(_, id), needed) in &mut goals {
                                if blocked.contains(&id) {
                                    needed.push(i);
                                    affected.push(show(range(id)));
                                }
                            }
                            let scope = if affected.len() == 1 {
                                "specific to"
                            } else {
                                "common to"
                            };
                            println!(
                                "  {scope} {} | ({reason}) from {} by {}",
                                affected.join(", "),
                                show(range(owner)),
                                citation(entry)
                            );
                        }
                        if budget {
                            // Each index names one original occurrence, even across goals.
                            let site_list = |indices: &[usize]| {
                                indices
                                    .iter()
                                    .map(|&i| show(open[i].1.site().range()))
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            };
                            if comparisons.is_empty() {
                                comparisons.push((BTreeSet::new(), Vec::new()));
                            }
                            for (group, positions) in comparisons {
                                let mut forbidden = Vec::new();
                                for site in positions {
                                    let selected = selected_at(&site)?;
                                    let i = open
                                        .iter()
                                        .position(|(_, entry, _)| selected(entry.site().range()))
                                        .ok_or_else(|| {
                                            format!("{site} is not a reachable open citation")
                                        })?;
                                    forbidden.push(i);
                                }
                                forbidden.sort_unstable();
                                forbidden.dedup();
                                if !forbidden.is_empty() {
                                    println!("Forbid [{}]", site_list(&forbidden));
                                }
                                let excluded = |i: &usize| forbidden.binary_search(i).is_ok();
                                let mut possible = Vec::new();
                                let mut conflict = None;
                                for (&goal, needed) in &goals {
                                    let (_, id) = goal;
                                    let blockers =
                                        needed.iter().copied().filter(excluded).collect::<Vec<_>>();
                                    if let Some(&site) = blockers.first() {
                                        if group.contains(&goal) {
                                            conflict.get_or_insert((id, site));
                                        }
                                        println!(
                                            "  permanent under this exclusion {} | forbidden [{}]",
                                            show(range(id)),
                                            site_list(&blockers)
                                        );
                                    } else {
                                        possible.push((id, needed));
                                    }
                                }
                                let sites =
                                    (0..open.len()).filter(|i| !excluded(i)).collect::<Vec<_>>();
                                let choices = std::iter::once(vec![])
                                    .chain(sites.iter().map(|&i| vec![i]))
                                    .chain(sites.iter().enumerate().flat_map(|(k, &i)| {
                                        sites[k + 1..].iter().map(move |&j| vec![i, j])
                                    }));
                                let mut names = Vec::new();
                                let mut required = Vec::new();
                                for goal in group {
                                    names.push(show(range(goal.1)));
                                    required.extend_from_slice(&goals[&goal]);
                                }
                                required.sort_unstable();
                                required.dedup();
                                if !names.is_empty() {
                                    println!(
                                        "Require [{}] | required sites {} [{}]",
                                        names.join(", "),
                                        required.len(),
                                        site_list(&required)
                                    );
                                }
                                if let Some((id, i)) = conflict {
                                    let (owner, entry, _) = open[i];
                                    println!(
                                        "Infeasible at any budget | required {} needs forbidden citation from {} by {}",
                                        show(range(id)),
                                        show(range(owner)),
                                        citation(entry)
                                    );
                                    continue;
                                }
                                for limit in 0..=2 {
                                    if required.len() > limit {
                                        println!(
                                            "Limit {limit} | infeasible | deficit = {}",
                                            required.len() - limit
                                        );
                                        continue;
                                    }
                                    let scored = choices
                                        .clone()
                                        .take_while(|allowed| allowed.len() <= limit)
                                        .filter(|allowed| {
                                            required.iter().all(|i| allowed.contains(i))
                                        })
                                        .map(|allowed| {
                                            let readable = possible
                                                .iter()
                                                .filter(|(_, needed)| {
                                                    needed.iter().all(|i| allowed.contains(i))
                                                })
                                                .count();
                                            (allowed, readable)
                                        });
                                    let best = scored.clone().map(|(_, n)| n).max().unwrap_or(0);
                                    if forbidden.is_empty() {
                                        let shortfall = open.len().saturating_sub(limit);
                                        println!(
                                            "Limit {limit} | maximum readable {best}/{} | extra sites for all goals = {shortfall}",
                                            goals.len()
                                        );
                                    } else {
                                        println!(
                                            "Limit {limit} | maximum readable {best}/{} remaining goals",
                                            possible.len()
                                        );
                                    }
                                    let mut ties = 0;
                                    for (allowed, _) in scored.filter(|&(_, n)| n == best) {
                                        ties += 1;
                                        println!("  Allow [{}]", site_list(&allowed));
                                        for &(id, needed) in &possible {
                                            let goal = show(range(id));
                                            let missing = needed
                                                .iter()
                                                .copied()
                                                .filter(|i| !allowed.contains(i))
                                                .collect::<Vec<_>>();
                                            if missing.is_empty() {
                                                println!("    readable {goal}");
                                            } else {
                                                let reason = if forbidden.is_empty() {
                                                    "blocked"
                                                } else {
                                                    "budget blocked"
                                                };
                                                println!(
                                                    "    {reason} {goal} | needs {} [{}]",
                                                    missing.len(),
                                                    site_list(&missing)
                                                );
                                            }
                                        }
                                    }
                                    println!("  Optimal sets = {ties}");
                                }
                            }
                            return Ok(());
                        }
                        for ((_, id), needed) in goals {
                            println!("  {} | sites required = {}", show(range(id)), needed.len());
                        }
                        println!(
                            "Allowing all listed sites closes every selected goal under local citations."
                        );
                        return Ok(());
                    }
                    let mut steps = remaining.keys().copied().collect::<Vec<_>>();
                    steps.sort_by_key(|&id| range(id).start);
                    let mut cases = vec![None];
                    if recovery {
                        for (i, &(_, entry, reason)) in open.iter().enumerate() {
                            if can_allow(entry, reason) {
                                cases.push(Some(i));
                            }
                        }
                        println!(
                            "Baseline before hypothetical availability. Resolution is unchanged."
                        );
                    }
                    let mut baseline = BTreeSet::new();
                    for available in cases {
                        // Omit just this occurrence, even if another cites the same label.
                        let blockers = open
                            .iter()
                            .enumerate()
                            .filter_map(|(i, site)| (Some(i) != available).then_some(site));
                        let excluded = blocked_by(blockers.clone().map(|&(id, _, _)| id).collect());
                        if let Some(i) = available {
                            let (id, entry, reason) = open[i];
                            println!(
                                "If available ({reason}) from {} by {}",
                                show(range(id)),
                                citation(entry)
                            );
                            println!("Newly readable: {}", baseline.len() - excluded.len());
                        }
                        println!(
                            "Maximal closed local subset ({} of {} steps)",
                            remaining.len() - excluded.len(),
                            remaining.len()
                        );
                        for &id in &steps {
                            let blocked = excluded.contains(&id);
                            let action = if blocked {
                                "exclude"
                            } else if baseline.contains(&id) {
                                "recover"
                            } else {
                                "keep"
                            };
                            println!("  {action} {}", show(range(id)));
                            for &(caller, site) in cited_by.get(&id).into_iter().flatten() {
                                if blocked {
                                    println!(
                                        "    blocks {} via {}",
                                        show(range(caller)),
                                        show(site)
                                    );
                                } else if !excluded.contains(&caller) {
                                    println!(
                                        "    cited by {} at {}",
                                        show(range(caller)),
                                        show(site)
                                    );
                                }
                            }
                        }
                        for &(id, entry, reason) in blockers {
                            println!(
                                "  direct ({reason}) from {} by {}",
                                show(range(id)),
                                citation(entry)
                            );
                        }
                        if available.is_none() {
                            baseline = excluded;
                        }
                    }
                    println!(
                        "Every prerequisite of a kept step is kept. Every excluded step reaches an open site."
                    );
                    println!("This does not determine provability.");
                    return Ok(());
                }

                if routes {
                    println!(
                        "Open citation routes from {} ({} sites)",
                        show(declaration),
                        open.len()
                    );
                    for (direct, entry, reason) in open {
                        println!("  site ({reason}) {}", citation(entry));
                        println!("    direct from {}", show(range(direct)));
                        // Reverse BFS gives each caller one shortest next hop to this owner.
                        let mut queue = VecDeque::from([direct]);
                        let mut next = BTreeMap::from([(direct, None)]);
                        while let Some(id) = queue.pop_front() {
                            for &(caller, site) in cited_by.get(&id).into_iter().flatten() {
                                if let Entry::Vacant(slot) = next.entry(caller) {
                                    slot.insert(Some((id, site)));
                                    queue.push_back(caller);
                                    println!("    transitive from {}", show(range(caller)));
                                }
                            }
                        }
                        let mut step = root.origin_path();
                        print!("    shortest {}", show(declaration));
                        while let Some((target, site)) = next[&step] {
                            print!(" via {} -> {}", show(site), show(range(target)));
                            step = target;
                        }
                        println!(" by {}", show(entry.site().range()));
                    }
                    return Ok(());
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
                    println!(
                        "Local reading progress for {} (open references stay open)",
                        show(declaration)
                    );
                    for (stage, additions) in marks.split(|arg| arg == "--then").enumerate() {
                        if stage > 0 && additions.is_empty() {
                            return Err("expected read positions after --then".into());
                        }
                        for mark in additions {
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
                            marked.insert(id);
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
