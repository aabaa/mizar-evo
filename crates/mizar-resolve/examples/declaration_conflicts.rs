//! Inspect declaration conflicts in an import-free source. From the workspace root run
//! cargo run -p mizar-resolve --example declaration_conflicts -- studio crates/mizar-resolve/examples/conflicts src/optics/lenses.miz 81 229
//! Supply the local package ID, package root, package-relative path and zero-based original
//! byte offsets. Select inside a declaration, including at its first byte. Ranges are half-open.
//! Prefix the offsets with --others (e.g. --others 69 335 145) to jump from every
//! candidate covering each byte to the other declarations in each of its diagnostics.
//! Use a destination's first byte to follow it back. Spelling alone gives no destination.
//! Use --split START END (e.g. --split 229 358) for a nonempty original byte range.
//! A split requires both a wholly selected candidate and a disjoint candidate.
//! Jump to each outside destination at its first byte. Partial overlaps are shown separately.
//! Use --closure START END (e.g. --closure 229 358) to grow the selection until every
//! diagnostic with a fully enclosed candidate has all its candidates enclosed. Each step
//! lists the triggering declarations, required peers and newly enclosed candidates.
//! Use --disjoint SHELL (e.g. --disjoint 8) to follow diagnostics sharing candidates
//! from one conflict shell. Only selected declarations participate. Gaps show the extra
//! original bytes a single continuous selection would include.
//! Use --hide SHELL MARKER (e.g. --hide 8 Facet) to preview that selection in memory.
//! Each marker has a byte range in the hidden source. Restore in original order, even
//! when the marker also occurs in untouched text. Overlapping declarations are refused.
//! Use --expand SHELL MARKER BYTE (e.g. --expand 8 Facet 296) to open just the marker
//! containing BYTE in that hidden source. Remaining ranges refer to the expanded view.
//! Use --extract SHELL MARKER BYTE START END (e.g. --extract 8 Facet 296 269 320)
//! to select [START, END) in that expanded view. Source fragments must respect UTF-8
//! boundaries. Even one byte of a remaining marker yields only a candidate range.
//! Use --plan SHELL MARKER BYTE START END [START END ...] to plan each selection
//! independently (e.g. --plan 8 Facet 296 269 317 272 320 269 320). Each touched
//! marker requires its entire declaration. Additional bytes count original text only.
//! Included bytes belong to the open declaration. Gaps are other selected source.
//! Use --budget SHELL MARKER BYTE START END BUDGET ... to compare original byte limits
//! for one plan (e.g. --budget 8 Facet 296 269 320 42 43 46 89). Take the most whole
//! targets, cheapest first, breaking equal costs in source order. Ties list the entire
//! group split by the cutoff. Deficits measure extra bytes needed for one more or all.
//! Insert --mandatory ID before the budgets to reserve one target first (e.g.
//! --budget 8 Facet 296 269 320 --mandatory 6 45 46 89). If it fits, maximize
//! the number of extra targets as above. Otherwise report the missing bytes.
//! Use --switch SHELL MARKER BYTE START END IDS BUDGET ... to change budgets in order.
//! IDS lists displayed targets separated by commas, or - for none. At each step keep
//! as many as possible, then show as many whole targets as possible at minimum cost.
//! Equal costs follow source order. Use --from IDS to start another sequence, e.g.
//! --switch 8 Facet 296 269 320 - 89 46 43 --from 6 46 43 --from - 46.
//! Use --band SHELL MARKER BYTE START END IDS [IDS ...] to find the inclusive byte
//! budgets that leave each displayed set unchanged after one step. Both outside
//! neighbors start from that same set. Compare --band 8 Facet 296 269 320 6 9 6,9 -.
//! Replace all offsets with --queue to list each module conflict diagnostic once.
//! The primary is also a candidate. Shared candidates appear in each diagnostic but count
//! once in distinct_candidates. Same-spelling rows are outside that diagnostic's candidates
//! and imply no validity judgment.
//! Only diagnostic candidates are competitors. Groups and shell IDs belong to this run.
//! Quoted source preserves the original UTF-8 slice with Rust escaping.
//! The package ID is an input to this standalone collection. No dependency or proof checks.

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
    env::NamespacePath,
    resolved_ast::ModuleId,
    symbols::{SignatureProjectionExtractor, SymbolDiagnostic, SymbolDiagnosticClass},
};
use mizar_session::{
    DiskSourceLoader, Edition, InMemorySessionIdAllocator, ModulePath, PackageId,
    SessionIdAllocator, SnapshotRegistry, SourceAnchor, SourceInput, SourceOriginInput, TextRange,
    ToolchainInfo, WorkspaceRoot, hash_text, normalize_path,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt::Write,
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
                message: "only import-free sources are supported".into(),
            });
        }
        Ok(ResolvedImports {
            imports: vec![],
            summaries: vec![],
            diagnostics: vec![],
        })
    }
}

enum Query {
    Points(Vec<usize>),
    Others(Vec<usize>),
    Queue,
    Split(TextRange),
    Closure(TextRange),
    Disjoint(usize),
    Preview(usize, String, Preview),
}

enum Preview {
    Hide,
    Expand(usize),
    Extract(usize, TextRange),
    Plan(usize, Vec<TextRange>),
    Budget(usize, TextRange, Option<usize>, Vec<usize>),
    Switch(usize, TextRange, Vec<(Vec<usize>, Vec<usize>)>),
    Band(usize, TextRange, Vec<Vec<usize>>),
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let [package, root, file, offsets @ ..] = &args[..] else {
        return Err(
            "expected PACKAGE ROOT src/PATH.miz ([--others] BYTE ... | --queue | --split START END | --closure START END | --disjoint SHELL | --hide SHELL MARKER | --expand SHELL MARKER BYTE | --extract SHELL MARKER BYTE START END | --plan SHELL MARKER BYTE START END [START END ...] | --budget SHELL MARKER BYTE START END [--mandatory ID] BUDGET ... | --switch SHELL MARKER BYTE START END IDS BUDGET ... [--from IDS BUDGET ...] | --band SHELL MARKER BYTE START END IDS [IDS ...])"
                .into(),
        );
    };
    let selection = |start: &str, end: &str| -> Result<TextRange, Box<dyn Error>> {
        TextRange::try_new(start.parse()?, end.parse()?)
            .filter(|r| !r.is_empty())
            .ok_or_else(|| "expected a nonempty selection with START < END".into())
    };
    let displayed = |ids: &String| {
        if ids == "-" {
            Ok(Vec::new())
        } else {
            ids.split(',')
                .map(str::parse)
                .collect::<Result<Vec<usize>, _>>()
        }
    };
    let query = match offsets {
        [mode] if mode == "--queue" => Query::Queue,
        [mode, shell] if mode == "--disjoint" => Query::Disjoint(shell.parse()?),
        [mode, shell, marker] if mode == "--hide" => {
            Query::Preview(shell.parse()?, marker.clone(), Preview::Hide)
        }
        [mode, shell, marker, byte] if mode == "--expand" => Query::Preview(
            shell.parse()?,
            marker.clone(),
            Preview::Expand(byte.parse()?),
        ),
        [mode, shell, marker, byte, start, end] if mode == "--extract" => Query::Preview(
            shell.parse()?,
            marker.clone(),
            Preview::Extract(byte.parse()?, selection(start, end)?),
        ),
        [mode, shell, marker, byte, bounds @ ..] if mode == "--plan" => {
            let (pairs, rest) = bounds.as_chunks::<2>();
            if !rest.is_empty() {
                return Err("expected paired START END bounds".into());
            }
            let ranges = pairs
                .iter()
                .map(|[start, end]| selection(start, end))
                .collect::<Result<_, _>>()?;
            Query::Preview(
                shell.parse()?,
                marker.clone(),
                Preview::Plan(byte.parse()?, ranges),
            )
        }
        [mode, shell, marker, byte, start, end, budgets @ ..] if mode == "--budget" => {
            let (mandatory, budgets) = match budgets {
                [flag, id, rest @ ..] if flag == "--mandatory" => (Some(id.parse()?), rest),
                _ => (None, budgets),
            };
            Query::Preview(
                shell.parse()?,
                marker.clone(),
                Preview::Budget(
                    byte.parse()?,
                    selection(start, end)?,
                    mandatory,
                    budgets
                        .iter()
                        .map(|s| s.parse())
                        .collect::<Result<_, _>>()?,
                ),
            )
        }
        [mode, shell, marker, byte, start, end, steps @ ..] if mode == "--switch" => {
            let mut sequences = Vec::new();
            for sequence in steps.split(|s| s == "--from") {
                let [ids, budgets @ ..] = sequence else {
                    return Err("expected displayed target IDs or -".into());
                };
                sequences.push((
                    displayed(ids)?,
                    budgets
                        .iter()
                        .map(|s| s.parse())
                        .collect::<Result<_, _>>()?,
                ));
            }
            Query::Preview(
                shell.parse()?,
                marker.clone(),
                Preview::Switch(byte.parse()?, selection(start, end)?, sequences),
            )
        }
        [mode, shell, marker, byte, start, end, sets @ ..] if mode == "--band" => {
            if sets.is_empty() {
                return Err("expected displayed target IDs or -".into());
            }
            Query::Preview(
                shell.parse()?,
                marker.clone(),
                Preview::Band(
                    byte.parse()?,
                    selection(start, end)?,
                    sets.iter().map(displayed).collect::<Result<_, _>>()?,
                ),
            )
        }
        [mode, rest @ ..] if mode == "--split" || mode == "--closure" => {
            let [start, end] = rest else {
                return Err(format!("expected {mode} START END").into());
            };
            let range = selection(start, end)?;
            if mode == "--split" {
                Query::Split(range)
            } else {
                Query::Closure(range)
            }
        }
        _ => {
            let (others, offsets) = match offsets {
                [flag, rest @ ..] if flag == "--others" => (true, rest),
                _ => (false, offsets),
            };
            if offsets.is_empty() {
                return Err("select at least one original byte offset".into());
            }
            let bytes = offsets
                .iter()
                .map(|s| s.parse())
                .collect::<Result<_, _>>()?;
            if others {
                Query::Others(bytes)
            } else {
                Query::Points(bytes)
            }
        }
    };
    let report = inspect(package, Path::new(root), Path::new(file), query)?;
    print!("{report}");
    Ok(())
}

fn inspect(
    package: &str,
    root: &Path,
    file: &Path,
    query: Query,
) -> Result<String, Box<dyn Error>> {
    let root = root.canonicalize()?;
    let normalized_path = normalize_path(&root, file)?;
    let path = root.join(normalized_path.as_str());
    let input = SourceInput {
        package_id: PackageId::new(package),
        module_path: ModulePath::new(
            normalized_path
                .as_str()
                .strip_prefix("src/")
                .and_then(|s| s.strip_suffix(".miz"))
                .ok_or("expected src/PATH.miz")?
                .replace('/', "."),
        ),
        normalized_path,
        edition: Edition::new("2026"),
        origin: SourceOriginInput::Disk { path: path.clone() },
    };
    let loader = DiskSourceLoader::new(&root);
    let registry = SnapshotRegistry::new();
    let (_, _lease, mut sources) = registry.load_snapshot(
        InMemorySessionIdAllocator::new().next_request_id()?,
        (
            WorkspaceRoot::new(root.to_str().ok_or("non-UTF8 root")?),
            vec![],
            hash_text(""),
            ToolchainInfo::new("declaration_conflicts"),
            hash_text(""),
        ),
        vec![(loader.clone(), input)],
    )?;
    let (loaded, _) = sources.pop().ok_or("missing source")?;
    let raw = std::fs::read_to_string(&path)?;
    let (out, witness) = Frontend::new(
        FrontendSourceLoader::new(loader),
        LocalOnly,
        MizarParserSeam,
    )
    .run_loaded_with_comment_metadata(source_unit_from_loaded(loaded, path), &raw)?;
    let original = witness
        .as_ref()
        .ok_or("original source unavailable or changed")?
        .original_text();
    if !out.diagnostics.is_empty() {
        return Err(format!("frontend diagnostics: {:?}", out.diagnostics).into());
    }
    let ast = out.ast.as_ref().ok_or("missing AST")?;
    let module = ModuleId::new(
        out.source.package_id.clone(),
        out.source.module_path.clone(),
    );
    let shells = DeclarationShellCollector::new(ast, &module).collect();
    let extractor =
        SignatureProjectionExtractor::new(ast, &shells, NamespacePath::new(module.path().as_str()));
    let collected = extractor.collect(&module);
    let env = collected.env();
    let mut projections = BTreeMap::new();
    for p in extractor.extract() {
        let range = shells
            .declaration(p.shell())
            .ok_or("missing shell")?
            .range();
        if projections.insert((range.start, range.end), p).is_some() {
            return Err("ambiguous source projection".into());
        }
    }
    // Only the collector assigns symbol IDs. Join policy through a unique source shell.
    let mut rows = BTreeMap::new();
    for entry in env.symbols().iter() {
        let origin = entry.origin();
        let SourceAnchor::Range(range) = origin.anchor() else {
            return Err("missing declaration range".into());
        };
        if origin.module_id() != &module
            || origin.source_id() != ast.source_id
            || origin.is_recovered()
        {
            return Err("unavailable declaration origin".into());
        }
        let projection = projections
            .remove(&(range.start, range.end))
            .filter(|p| {
                p.namespace() == entry.namespace()
                    && p.symbol_kind() == entry.kind()
                    && p.primary_spelling() == entry.primary_spelling()
                    && p.notation_spelling() == entry.notation_spelling()
            })
            .ok_or("no matching source projection")?;
        out.source
            .line_map
            .validate_range(*range)
            .map_err(|e| format!("{e:?}"))?;
        let loaded = TextRange::new(range.start, range.end);
        let bytes = match &out.source.loading_map {
            Some(map) => {
                map.original_range_for_loaded(range.source_id, loaded)
                    .map_err(|e| format!("{e:?}"))?
                    .original
            }
            None => loaded,
        };
        let text = original
            .get(bytes.start..bytes.end)
            .ok_or("missing original bytes")?;
        if rows
            .insert(entry.symbol(), (projection, bytes, text))
            .is_some()
        {
            return Err("ambiguous symbol identity".into());
        }
    }
    let mut report = format!(
        "package={:?} source={:?}\n",
        module.package().as_str(),
        out.source.normalized_path.as_str()
    );
    let conflicts = collected.diagnostics().iter().filter(|d| {
        matches!(
            d.class(),
            SymbolDiagnosticClass::DuplicateDeclaration
                | SymbolDiagnosticClass::IllegalOverloadGroup
                | SymbolDiagnosticClass::SameSignatureDefinitionConflict
                | SymbolDiagnosticClass::SameSignatureReturnConflict
        )
    });
    let primary_shell = |diagnostic: &SymbolDiagnostic| {
        if diagnostic.candidates().len() < 2 {
            return Err("missing competing declaration");
        }
        let primary = diagnostic.shell().ok_or("missing diagnostic anchor")?;
        if !shells
            .declaration(primary)
            .is_some_and(|shell| shell.range() == diagnostic.range())
        {
            return Err("missing primary source");
        }
        Ok(primary)
    };
    // Queue, interval and peer queries validate every diagnostic before returning.
    let Query::Points(offsets) = &query else {
        if let Query::Split(range) | Query::Closure(range) = query {
            original
                .get(range.start..range.end)
                .ok_or("selection is outside the source or cuts a UTF-8 character")?;
            writeln!(report, "selection={}..{}", range.start, range.end)?;
        }
        if !projections.is_empty() {
            return Err("unmatched source projection".into());
        }
        let write_shell = |report: &mut String, role: &str, id| {
            let (p, bytes, text) = &rows[id];
            writeln!(
                report,
                "  {role} shell={} kind={:?} spelling={:?} bytes={}..{} source={:?}",
                p.shell().index(),
                p.symbol_kind(),
                p.primary_spelling(),
                bytes.start,
                bytes.end,
                text
            )
        };
        let encloses = |range: TextRange, bytes: TextRange| {
            range.start <= bytes.start && bytes.end <= range.end
        };
        let mut diagnostics = BTreeSet::new();
        let mut distinct = BTreeSet::new();
        let mut memberships: BTreeMap<_, Vec<_>> = BTreeMap::new();
        let mut splits = 0;
        for diagnostic in conflicts.clone() {
            if !diagnostics.insert(diagnostic.id()) {
                return Err("ambiguous diagnostic identity".into());
            }
            let primary = primary_shell(diagnostic)?;
            let mut candidates = BTreeSet::new();
            let mut spellings = BTreeSet::new();
            let mut anchor = None;
            for id in diagnostic.candidates() {
                let (p, _, _) = rows.get(id).ok_or("unavailable conflict candidate")?;
                if !candidates.insert(id) {
                    return Err("ambiguous conflict candidate".into());
                }
                if p.shell() == primary {
                    if anchor.is_some() {
                        return Err("ambiguous primary candidate".into());
                    }
                    anchor = Some(id);
                }
                spellings.insert(p.primary_spelling());
            }
            let anchor = anchor.ok_or("missing primary candidate")?;
            if matches!(query, Query::Closure(_)) {
                distinct.extend(candidates);
                continue;
            }
            if let Query::Split(range) = query {
                let mut inside = Vec::new();
                let mut outside = Vec::new();
                for id in diagnostic.candidates() {
                    let bytes = rows[id].1;
                    if encloses(range, bytes) {
                        inside.push(id);
                    } else if bytes.end <= range.start || range.end <= bytes.start {
                        outside.push(id);
                    } else {
                        writeln!(
                            report,
                            "excluded partial candidate diagnostic={} {:?}",
                            diagnostic.id().index(),
                            diagnostic.class()
                        )?;
                        write_shell(&mut report, "partial", id)?;
                    }
                }
                if !inside.is_empty() && !outside.is_empty() {
                    splits += 1;
                    writeln!(
                        report,
                        "split diagnostic={} {:?} candidates={} inside={} outside={}",
                        diagnostic.id().index(),
                        diagnostic.class(),
                        candidates.len(),
                        inside.len(),
                        outside.len()
                    )?;
                    for id in inside {
                        write_shell(&mut report, "inside", id)?;
                    }
                    for id in outside {
                        write_shell(&mut report, "destination", id)?;
                    }
                }
                continue;
            }
            if matches!(
                query,
                Query::Others(_) | Query::Disjoint(_) | Query::Preview(..)
            ) {
                for id in candidates {
                    memberships.entry(id).or_default().push(diagnostic);
                }
                continue;
            }
            writeln!(
                report,
                "diagnostic={} {:?} spelling={:?} candidates={}",
                diagnostic.id().index(),
                diagnostic.class(),
                diagnostic.spelling(),
                candidates.len()
            )?;
            write_shell(&mut report, "primary", anchor)?;
            for id in diagnostic.candidates() {
                write_shell(&mut report, "candidate", id)?;
            }
            for (id, (p, _, _)) in &rows {
                if !candidates.contains(id) && spellings.contains(p.primary_spelling()) {
                    write_shell(&mut report, "same-spelling", id)?;
                }
            }
            distinct.extend(candidates);
        }
        if matches!(query, Query::Split(_)) {
            writeln!(report, "splits={splits}")?;
            return Ok(report);
        }
        if let Query::Closure(mut range) = query {
            loop {
                // Test all triggers against the same interval, including candidates
                // swept up between required peers in the previous step.
                let inside = |id| encloses(range, rows[id].1);
                let mut next = range;
                for diagnostic in conflicts.clone() {
                    let ids = diagnostic.candidates();
                    if !ids.iter().any(inside) || ids.iter().all(inside) {
                        continue;
                    }
                    writeln!(
                        report,
                        "reason diagnostic={} {:?} spelling={:?}",
                        diagnostic.id().index(),
                        diagnostic.class(),
                        diagnostic.spelling()
                    )?;
                    for id in ids {
                        if inside(id) {
                            write_shell(&mut report, "trigger", id)?;
                        } else {
                            let (p, bytes, _) = &rows[id];
                            writeln!(report, "  required shell={}", p.shell().index())?;
                            next.start = next.start.min(bytes.start);
                            next.end = next.end.max(bytes.end);
                        }
                    }
                }
                if next == range {
                    writeln!(report, "closure={}..{}", range.start, range.end)?;
                    return Ok(report);
                }
                writeln!(report, "expanded={}..{}", next.start, next.end)?;
                for &id in &distinct {
                    if !inside(id) && encloses(next, rows[id].1) {
                        write_shell(&mut report, "new", id)?;
                    }
                }
                range = next;
            }
        }
        if let Query::Disjoint(shell) | Query::Preview(shell, ..) = query {
            let mut seeds = memberships
                .keys()
                .copied()
                .filter(|id| rows[id].0.shell().index() == shell);
            let (Some(seed), None) = (seeds.next(), seeds.next()) else {
                return Err("expected one conflict candidate for SHELL".into());
            };
            // Traverse symbol memberships before considering any source intervals.
            let mut pending = vec![seed];
            while let Some(id) = pending.pop() {
                if !distinct.insert(id) {
                    continue;
                }
                for diagnostic in &memberships[id] {
                    if !diagnostics.remove(&diagnostic.id()) {
                        continue;
                    }
                    write!(
                        report,
                        "diagnostic={} {:?} via shell={} candidates=",
                        diagnostic.id().index(),
                        diagnostic.class(),
                        rows[id].0.shell().index()
                    )?;
                    for peer in diagnostic.candidates() {
                        write!(report, " {}", rows[peer].0.shell().index())?;
                        pending.push(peer);
                    }
                    writeln!(report)?;
                }
            }
            let mut selected = distinct.into_iter().collect::<Vec<_>>();
            selected.sort_by_key(|id| (rows[id].1.start, rows[id].1.end));
            if let Query::Preview(_, marker, mode) = query {
                let ranges = selected.into_iter().map(|id| {
                    let (p, bytes, _) = &rows[id];
                    (p.shell().index(), *bytes)
                });
                report.push_str(&marker_preview(original, ranges, &marker, mode)?);
                return Ok(report);
            }
            let mut end = rows[selected[0]].1.start;
            for id in selected {
                let bytes = rows[id].1;
                if end < bytes.start {
                    writeln!(
                        report,
                        "  gap bytes={end}..{} source={:?}",
                        bytes.start,
                        &original[end..bytes.start]
                    )?;
                }
                write_shell(&mut report, "selected", id)?;
                end = end.max(bytes.end);
            }
            return Ok(report);
        }
        if let Query::Others(offsets) = &query {
            for offset in offsets {
                writeln!(report, "byte={offset}")?;
                let mut found = false;
                for (&origin, containing) in &memberships {
                    let (_, bytes, _) = &rows[origin];
                    if !(bytes.start..bytes.end).contains(offset) {
                        continue;
                    }
                    found = true;
                    write_shell(&mut report, "origin", origin)?;
                    for diagnostic in containing {
                        writeln!(
                            report,
                            "    diagnostic={} {:?}",
                            diagnostic.id().index(),
                            diagnostic.class()
                        )?;
                        for id in diagnostic.candidates() {
                            if id != origin {
                                write_shell(&mut report, "    destination", id)?;
                            }
                        }
                    }
                }
                if !found {
                    writeln!(report, "  no conflict candidate")?;
                }
            }
            return Ok(report);
        }
        writeln!(
            report,
            "diagnostics={} distinct_candidates={}",
            diagnostics.len(),
            distinct.len()
        )?;
        return Ok(report);
    };
    let groups = env
        .overloads()
        .iter()
        .flat_map(|g| g.candidates().iter().map(move |id| (id, g.id().index())))
        .collect::<BTreeMap<_, _>>();
    for offset in offsets {
        let mut hits = rows
            .iter()
            .filter(|(_, (_, bytes, _))| (bytes.start..bytes.end).contains(offset));
        let (Some((&selected, (projection, _, _))), None) = (hits.next(), hits.next()) else {
            writeln!(
                report,
                "byte={offset} unresolved (expected one declaration)"
            )?;
            continue;
        };
        writeln!(
            report,
            "byte={offset} selected shell={}",
            projection.shell().index()
        )?;
        let mut related = BTreeSet::new();
        for diagnostic in conflicts
            .clone()
            .filter(|d| d.candidates().contains(selected))
        {
            let primary = primary_shell(diagnostic)?;
            write!(
                report,
                "  diagnostic={} {:?} spelling={:?} primary={} candidates=",
                diagnostic.id().index(),
                diagnostic.class(),
                diagnostic.spelling(),
                primary.index()
            )?;
            for id in diagnostic.candidates() {
                let (p, _, _) = rows.get(id).ok_or("unavailable conflict candidate")?;
                write!(report, " {}", p.shell().index())?;
                related.insert(id);
            }
            writeln!(report)?;
        }
        if related.is_empty() {
            writeln!(report, "  no conflict diagnostic for selected symbol")?;
        }
        for (id, (p, bytes, text)) in &rows {
            let role = if related.contains(id) {
                "candidate"
            } else if p.primary_spelling() == projection.primary_spelling() {
                "same-spelling"
            } else {
                continue;
            };
            let entry = env.symbols().get(id).ok_or("missing symbol")?;
            let conflict = env.definitions().by_symbol(id).and_then(|d| d.conflict());
            writeln!(
                report,
                "  {role} shell={} namespace={:?} kind={:?} spelling={:?} arity={:?} policy={:?} group={:?} conflict={:?} origin={:?} bytes={}..{} source={:?}",
                p.shell().index(),
                entry.namespace().as_str(),
                entry.kind(),
                entry.primary_spelling(),
                p.arity(),
                p.overload_policy(),
                groups.get(id),
                conflict,
                entry.origin().structural_path(),
                bytes.start,
                bytes.end,
                text
            )?;
        }
    }
    Ok(report)
}

fn marker_preview(
    original: &str,
    selected: impl Iterator<Item = (usize, TextRange)>,
    marker: &str,
    mode: Preview,
) -> Result<String, Box<dyn Error>> {
    if marker.is_empty() {
        return Err("expected a nonempty marker".into());
    }
    let mut preview = String::new();
    let mut positions = Vec::new();
    let mut end = 0;
    for (shell, bytes) in selected {
        if bytes.start < end || bytes.is_empty() {
            return Err("overlapping or empty declarations".into());
        }
        preview.push_str(&original[end..bytes.start]);
        positions.push((shell, bytes, preview.len()));
        preview.push_str(marker);
        end = bytes.end;
    }
    preview.push_str(&original[end..]);
    let mut report = String::new();
    if matches!(mode, Preview::Hide | Preview::Expand(_)) {
        writeln!(report, "hidden={preview:?}")?;
    }
    if let Preview::Expand(byte)
    | Preview::Extract(byte, _)
    | Preview::Plan(byte, _)
    | Preview::Budget(byte, ..)
    | Preview::Switch(byte, ..)
    | Preview::Band(byte, ..) = mode
    {
        let index = positions
            .iter()
            .position(|&(_, _, pos)| (pos..pos + marker.len()).contains(&byte))
            .ok_or("expected a byte inside a recorded marker")?;
        let (shell, bytes, pos) = positions[index];
        let text = &original[bytes.start..bytes.end];
        preview.replace_range(pos..pos + marker.len(), text);
        for (_, _, later) in &mut positions[index + 1..] {
            *later = *later - marker.len() + text.len();
        }
        let (selections, plan): (&[TextRange], bool) = match &mode {
            Preview::Extract(_, range) => (std::slice::from_ref(range), false),
            Preview::Plan(_, ranges) if ranges.is_empty() => {
                return Err("expected at least one selection".into());
            }
            Preview::Plan(_, ranges) => (ranges, true),
            Preview::Budget(_, _, _, budgets) if budgets.is_empty() => {
                return Err("expected at least one byte budget".into());
            }
            Preview::Budget(_, range, ..)
            | Preview::Switch(_, range, _)
            | Preview::Band(_, range, _) => (std::slice::from_ref(range), true),
            _ => (&[], false),
        };
        for range in selections {
            if range.is_empty() || range.end > preview.len() {
                return Err("expected a nonempty selection inside the expanded preview".into());
            }
            let mut targets = Vec::new();
            let mut by_cost = BTreeMap::<usize, Vec<usize>>::new();
            let mut mandatory_cost = 0;
            let (mut additional, mut included, mut gaps) = (0, 0, 0);
            if plan {
                writeln!(report, "selection={}..{}", range.start, range.end)?;
            }
            let mut source = |report: &mut String,
                              at: usize,
                              bytes: TextRange,
                              opened|
             -> Result<(), Box<dyn Error>> {
                let start = at.max(range.start);
                let end = (at + bytes.len()).min(range.end);
                if start < end {
                    let from = bytes.start + (start - at);
                    let to = bytes.start + (end - at);
                    let text = original
                        .get(from..to)
                        .ok_or("selection cuts a UTF-8 character")?;
                    if !plan {
                        write!(report, "source")?;
                    } else if opened {
                        included += text.len();
                        write!(report, "included shell={shell}")?;
                    } else {
                        gaps += text.len();
                        write!(report, "gap")?;
                    }
                    writeln!(
                        report,
                        " expanded={start}..{end} original={from}..{to} text={text:?}"
                    )?;
                }
                Ok(())
            };
            // Keep the opened entry as a boundary between its two untouched gaps.
            let (mut view, mut raw) = (0, 0);
            for (i, &(id, span, at)) in positions.iter().enumerate() {
                source(&mut report, view, TextRange::new(raw, span.start), false)?;
                if i == index {
                    source(&mut report, at, span, true)?;
                    view = at + span.len();
                } else {
                    view = at + marker.len();
                    let start = at.max(range.start);
                    let end = view.min(range.end);
                    if start < end && plan {
                        targets.push(id);
                        additional += span.len();
                        match &mode {
                            Preview::Budget(_, _, Some(required), _) if *required == id => {
                                if mandatory_cost != 0 {
                                    return Err("ambiguous mandatory target".into());
                                }
                                mandatory_cost = span.len();
                            }
                            Preview::Budget(..) | Preview::Switch(..) | Preview::Band(..) => {
                                by_cost.entry(span.len()).or_default().push(id);
                            }
                            _ => {}
                        }
                        writeln!(
                            report,
                            "target expanded={start}..{end} shell={id} original={}..{} additional={}",
                            span.start,
                            span.end,
                            span.len()
                        )?;
                    } else if start < end {
                        writeln!(
                            report,
                            "marker expanded={start}..{end} shell={id} candidate={}..{}",
                            span.start, span.end
                        )?;
                    }
                }
                raw = span.end;
            }
            source(
                &mut report,
                view,
                TextRange::new(raw, original.len()),
                false,
            )?;
            if plan {
                writeln!(
                    report,
                    "targets={targets:?} additional={additional} included={included} gaps={gaps}"
                )?;
            }
            let starts = match &mode {
                Preview::Switch(_, _, sequences) => sequences
                    .iter()
                    .map(|(ids, budgets)| (ids, Some(budgets.as_slice())))
                    .collect::<Vec<_>>(),
                Preview::Band(_, _, sets) => sets.iter().map(|ids| (ids, None)).collect(),
                _ => Vec::new(),
            };
            if !starts.is_empty() {
                let candidates = targets.iter().copied().collect::<BTreeSet<_>>();
                if candidates.len() != targets.len() {
                    return Err("ambiguous switch target".into());
                }
                for (ids, steps) in starts {
                    let mut displayed = ids.iter().copied().collect::<BTreeSet<_>>();
                    if displayed.len() != ids.len() || !displayed.is_subset(&candidates) {
                        return Err("expected distinct displayed targets in the selection".into());
                    }
                    writeln!(report, "displayed={ids:?}")?;
                    let neighbors;
                    let budgets = if let Some(budgets) = steps {
                        if budgets.is_empty() {
                            return Err("expected at least one byte budget".into());
                        }
                        budgets
                    } else {
                        // Retain the whole set at its cost. The first extra ends the band.
                        let mut lower = 0usize;
                        let mut extra = None;
                        for (&price, group) in &by_cost {
                            for id in group {
                                if displayed.contains(id) {
                                    lower += price;
                                } else {
                                    extra.get_or_insert(price);
                                }
                            }
                        }
                        let above = extra.map(|price| lower + price);
                        let upper =
                            above.map_or_else(|| "unbounded".to_owned(), |b| (b - 1).to_string());
                        writeln!(report, "one_step lower={lower} upper={upper}")?;
                        neighbors = lower
                            .checked_sub(1)
                            .into_iter()
                            .chain(above)
                            .collect::<Vec<_>>();
                        &neighbors
                    };
                    for &budget in budgets {
                        let (mut retained, mut hidden, mut new) =
                            (Vec::new(), Vec::new(), Vec::new());
                        let mut cost = 0;
                        // The cheapest maximum retention leaves the most room for new targets.
                        for (keep, chosen) in [(true, &mut retained), (false, &mut new)] {
                            for (&price, group) in &by_cost {
                                for &id in group {
                                    if displayed.contains(&id) != keep {
                                        continue;
                                    }
                                    if price <= budget - cost {
                                        chosen.push(id);
                                        cost += price;
                                    } else if keep {
                                        hidden.push(id);
                                    }
                                }
                            }
                        }
                        if steps.is_some() {
                            displayed = retained.iter().chain(&new).copied().collect();
                        }
                        writeln!(
                            report,
                            "budget={budget} retained={retained:?} hidden={hidden:?} new={new:?} count={} cost={cost}",
                            retained.len() + new.len()
                        )?;
                    }
                }
            }
            if let Preview::Budget(_, _, mandatory, budgets) = &mode {
                if let Some(id) = mandatory {
                    if mandatory_cost == 0 {
                        return Err("expected a mandatory target in the selection".into());
                    }
                    writeln!(report, "mandatory={id} cost={mandatory_cost}")?;
                }
                // After reserving the mandatory target, each cheapest prefix minimizes extra cost.
                for &budget in budgets {
                    let total_deficit = additional.saturating_sub(budget);
                    if budget < mandatory_cost {
                        writeln!(
                            report,
                            "budget={budget} infeasible mandatory_deficit={} total_deficit={total_deficit}",
                            mandatory_cost - budget
                        )?;
                        continue;
                    }
                    let mut selected = Vec::new();
                    selected.extend(mandatory);
                    let mut added = mandatory_cost;
                    let mut ties: &[usize] = &[];
                    let mut next_deficit = 0;
                    for (&cost, group) in &by_cost {
                        let take = group.len().min((budget - added) / cost);
                        selected.extend_from_slice(&group[..take]);
                        added += take * cost;
                        if take < group.len() {
                            if take > 0 {
                                ties = group;
                            }
                            next_deficit = cost - (budget - added);
                            break;
                        }
                    }
                    write!(report, "budget={budget}")?;
                    if mandatory.is_some() {
                        write!(report, " extra_count={}", selected.len() - 1)?;
                    }
                    writeln!(
                        report,
                        " selected={selected:?} count={} added={added} ties={ties:?} next_deficit={next_deficit} total_deficit={total_deficit}",
                        selected.len()
                    )?;
                }
            }
        }
        if !selections.is_empty() {
            return Ok(report);
        }
        positions.remove(index);
        writeln!(
            report,
            "expand shell={shell} hidden={pos}..{} original={}..{} source={text:?}",
            pos + marker.len(),
            bytes.start,
            bytes.end
        )?;
        writeln!(report, "expanded={preview:?}")?;
    }
    let view_len = preview.len();
    for (shell, bytes, pos) in positions {
        // Earlier restorations shift this marker but leave its distance from EOF intact.
        let start = preview.len() - (view_len - pos);
        let text = &original[bytes.start..bytes.end];
        preview.replace_range(start..start + marker.len(), text);
        if matches!(mode, Preview::Expand(_)) {
            writeln!(
                report,
                "remaining shell={shell} expanded={pos}..{} original={}..{}",
                pos + marker.len(),
                bytes.start,
                bytes.end
            )?;
        } else {
            writeln!(
                report,
                "restore shell={shell} hidden={pos}..{} original={}..{} source={text:?}",
                pos + marker.len(),
                bytes.start,
                bytes.end
            )?;
        }
    }
    if preview != original {
        return Err("restored source differs from original".into());
    }
    writeln!(report, "restored={preview:?}")?;
    Ok(report)
}

#[test]
fn restores_by_position_across_identical_markers_and_untouched_text() {
    let ranges = [
        (1, TextRange::new(3, 4)),
        (2, TextRange::new(7, 8)),
        (3, TextRange::new(8, 9)),
    ];
    let report = marker_preview("◆a◆bc", ranges.into_iter(), "◆", Preview::Hide).unwrap();
    assert_eq!(
        report,
        concat!(
            "hidden=\"◆◆◆◆◆\"\n",
            "restore shell=1 hidden=3..6 original=3..4 source=\"a\"\n",
            "restore shell=2 hidden=9..12 original=7..8 source=\"b\"\n",
            "restore shell=3 hidden=12..15 original=8..9 source=\"c\"\n",
            "restored=\"◆a◆bc\"\n",
        )
    );

    let expand = |byte| marker_preview("◆a◆bc", ranges.into_iter(), "◆", Preview::Expand(byte));
    assert!(expand(6).is_err());
    assert_eq!(
        expand(4).unwrap(),
        concat!(
            "hidden=\"◆◆◆◆◆\"\n",
            "expand shell=1 hidden=3..6 original=3..4 source=\"a\"\n",
            "expanded=\"◆a◆◆◆\"\n",
            "remaining shell=2 expanded=7..10 original=7..8\n",
            "remaining shell=3 expanded=10..13 original=8..9\n",
            "restored=\"◆a◆bc\"\n",
        )
    );
}

#[test]
fn extracts_source_and_clips_only_the_preview_side_of_markers() {
    let ranges = [
        (1, TextRange::new(1, 3)),
        (2, TextRange::new(6, 8)),
        (3, TextRange::new(8, 11)),
    ];
    // Opening shell 1 leaves zaa◆◆◆!! with adjacent markers at 6..9 and 9..12.
    let extract = |byte, start, end| {
        let mode = Preview::Extract(byte, TextRange::new(start, end));
        marker_preview("zaa◆bcdef!!", ranges.into_iter(), "◆", mode)
    };
    assert_eq!(
        extract(2, 2, 13).unwrap(),
        concat!(
            "source expanded=2..3 original=2..3 text=\"a\"\n",
            "source expanded=3..6 original=3..6 text=\"◆\"\n",
            "marker expanded=6..9 shell=2 candidate=6..8\n",
            "marker expanded=9..12 shell=3 candidate=8..11\n",
            "source expanded=12..13 original=11..12 text=\"!\"\n",
        )
    );
    assert_eq!(
        extract(2, 7, 8).unwrap(),
        "marker expanded=7..8 shell=2 candidate=6..8\n"
    );
    assert_eq!(
        extract(2, 3, 6).unwrap(),
        "source expanded=3..6 original=3..6 text=\"◆\"\n"
    );
    assert!(extract(2, 4, 7).is_err());
    assert!(extract(2, 6, 6).is_err());
    assert!(extract(2, 0, 15).is_err());
    assert!(extract(4, 0, 1).is_err());
}

#[test]
fn plans_only_intersected_markers_and_counts_whole_originals() {
    let ranges = [
        (1, TextRange::new(1, 3)),
        (2, TextRange::new(6, 8)),
        (3, TextRange::new(8, 11)),
    ];
    let plan = |byte, selections| {
        let mode = Preview::Plan(byte, selections);
        marker_preview("zaa◆bcdef!!", ranges.into_iter(), "◆", mode)
    };
    // The literal diamond ends where the two adjacent markers begin.
    let range = TextRange::new;
    assert_eq!(
        plan(
            2,
            vec![range(2, 7), range(9, 13), range(8, 10), range(3, 6)]
        )
        .unwrap(),
        concat!(
            "selection=2..7\n",
            "included shell=1 expanded=2..3 original=2..3 text=\"a\"\n",
            "gap expanded=3..6 original=3..6 text=\"◆\"\n",
            "target expanded=6..7 shell=2 original=6..8 additional=2\n",
            "targets=[2] additional=2 included=1 gaps=3\n",
            "selection=9..13\n",
            "target expanded=9..12 shell=3 original=8..11 additional=3\n",
            "gap expanded=12..13 original=11..12 text=\"!\"\n",
            "targets=[3] additional=3 included=0 gaps=1\n",
            "selection=8..10\n",
            "target expanded=8..9 shell=2 original=6..8 additional=2\n",
            "target expanded=9..10 shell=3 original=8..11 additional=3\n",
            "targets=[2, 3] additional=5 included=0 gaps=0\n",
            "selection=3..6\n",
            "gap expanded=3..6 original=3..6 text=\"◆\"\n",
            "targets=[] additional=0 included=0 gaps=3\n",
        )
    );
    assert!(plan(2, vec![range(6, 7), range(4, 7)]).is_err());
    assert!(plan(2, vec![]).is_err());
    assert!(plan(2, vec![range(6, 6)]).is_err());
    assert!(plan(2, vec![range(0, 15)]).is_err());
    assert!(plan(4, vec![range(0, 1)]).is_err());
}

#[test]
fn budgets_whole_targets_and_reports_cutoff_ties() {
    let ranges = [
        (1, TextRange::new(0, 4)),
        (2, TextRange::new(4, 6)),
        (4, TextRange::new(9, 11)),
        (3, TextRange::new(11, 13)),
    ];
    let compare = |start, end, budgets| {
        let mode = Preview::Budget(4, TextRange::new(start, end), None, budgets);
        marker_preview("λλab◆éxy!", ranges.into_iter(), "◆", mode)
    };
    // In ◆ab◆◆◆! the second diamond is literal. Cut both outer markers.
    let report = compare(1, 13, vec![4, 3, 0, 7, usize::MAX]).unwrap();
    assert_eq!(
        report.split_once("targets=").unwrap().1,
        format!(
            concat!(
                "[1, 4, 3] additional=8 included=2 gaps=3\n",
                "budget=4 selected=[4, 3] count=2 added=4 ties=[] next_deficit=4 total_deficit=4\n",
                "budget=3 selected=[4] count=1 added=2 ties=[4, 3] next_deficit=1 total_deficit=5\n",
                "budget=0 selected=[] count=0 added=0 ties=[] next_deficit=2 total_deficit=8\n",
                "budget=7 selected=[4, 3] count=2 added=4 ties=[] next_deficit=1 total_deficit=1\n",
                "budget={} selected=[4, 3, 1] count=3 added=8 ties=[] next_deficit=0 total_deficit=0\n"
            ),
            usize::MAX
        )
    );
    assert!(compare(3, 8, vec![8]).unwrap().ends_with(
        "budget=8 selected=[] count=0 added=0 ties=[] next_deficit=0 total_deficit=0\n"
    ));
    assert!(compare(1, 13, vec![]).is_err());
    assert!(compare(6, 13, vec![8]).is_err());
}

#[test]
fn reserves_mandatory_target_before_budgeting_extras() {
    let ranges = [
        (1, TextRange::new(0, 4)),
        (2, TextRange::new(4, 6)),
        (4, TextRange::new(9, 11)),
        (3, TextRange::new(11, 13)),
        (5, TextRange::new(13, 15)),
    ];
    let compare = |id, end, budgets| {
        let mode = Preview::Budget(4, TextRange::new(1, end), Some(id), budgets);
        marker_preview("λλab◆éxyzz!", ranges.into_iter(), "◆", mode)
    };
    // Clip the outer markers in ◆ab◆◆◆◆! and leave the literal diamond free.
    let report = compare(1, 16, vec![3, 4, 9, 10]).unwrap();
    assert!(report.ends_with(concat!(
        "targets=[1, 4, 3, 5] additional=10 included=2 gaps=3\n",
        "mandatory=1 cost=4\n",
        "budget=3 infeasible mandatory_deficit=1 total_deficit=7\n",
        "budget=4 extra_count=0 selected=[1] count=1 added=4 ties=[] next_deficit=2 total_deficit=6\n",
        "budget=9 extra_count=2 selected=[1, 4, 3] count=3 added=8 ties=[4, 3, 5] next_deficit=1 total_deficit=1\n",
        "budget=10 extra_count=3 selected=[1, 4, 3, 5] count=4 added=10 ties=[] next_deficit=0 total_deficit=0\n"
    )));
    assert!(compare(3, 16, vec![4]).unwrap().ends_with(
        "budget=4 extra_count=1 selected=[3, 4] count=2 added=4 ties=[4, 5] next_deficit=2 total_deficit=6\n"
    ));
    assert!(compare(2, 16, vec![10]).is_err()); // already open
    assert!(compare(5, 14, vec![10]).is_err()); // outside selection
    assert!(compare(99, 16, vec![10]).is_err());
}

#[test]
fn switches_budgets_by_retention_then_count_then_cost() {
    let ranges = [
        (1, TextRange::new(0, 4)),
        (2, TextRange::new(4, 6)),
        (4, TextRange::new(9, 11)),
        (3, TextRange::new(11, 13)),
        (5, TextRange::new(13, 15)),
    ];
    let switch = |end, sequences| {
        let mode = Preview::Switch(4, TextRange::new(1, end), sequences);
        marker_preview("λλab◆éxyzz!", ranges.into_iter(), "◆", mode)
    };
    // Keeping 1 beats two cheaper targets. At 8, three targets can cost either 6 or 8.
    let report = switch(
        16,
        vec![
            (vec![1], vec![4, 3, 6, 4, 0]),
            (vec![1, 3], vec![4]),
            (vec![], vec![8]),
        ],
    )
    .unwrap();
    assert!(report.ends_with(concat!(
        "targets=[1, 4, 3, 5] additional=10 included=2 gaps=3\n",
        "displayed=[1]\n",
        "budget=4 retained=[1] hidden=[] new=[] count=1 cost=4\n",
        "budget=3 retained=[] hidden=[1] new=[4] count=1 cost=2\n",
        "budget=6 retained=[4] hidden=[] new=[3, 5] count=3 cost=6\n",
        "budget=4 retained=[4, 3] hidden=[5] new=[] count=2 cost=4\n",
        "budget=0 retained=[] hidden=[4, 3] new=[] count=0 cost=0\n",
        "displayed=[1, 3]\n",
        "budget=4 retained=[3] hidden=[1] new=[4] count=2 cost=4\n",
        "displayed=[]\n",
        "budget=8 retained=[] hidden=[] new=[4, 3, 5] count=3 cost=6\n"
    )));
    for ids in [vec![2], vec![5], vec![1, 1], vec![99]] {
        assert!(switch(14, vec![(ids, vec![10])]).is_err());
    }
    assert!(switch(16, vec![(vec![], vec![])]).is_err());
}

#[test]
fn bounds_one_step_budgets_from_the_same_displayed_set() {
    let ranges = [
        (1, TextRange::new(0, 4)),
        (2, TextRange::new(4, 6)),
        (4, TextRange::new(9, 11)),
        (3, TextRange::new(11, 13)),
        (5, TextRange::new(13, 15)),
    ];
    let band = |start, end, sets| {
        let mode = Preview::Band(4, TextRange::new(start, end), sets);
        marker_preview("λλab◆éxyzz!", ranges.into_iter(), "◆", mode)
    };
    // Carrying the result at 5 into 8 would keep 4 and 3 and add 5, losing 1.
    let report = band(1, 16, vec![vec![1, 3], vec![], vec![5, 3, 4, 1]]).unwrap();
    assert!(report.ends_with(concat!(
        "targets=[1, 4, 3, 5] additional=10 included=2 gaps=3\n",
        "displayed=[1, 3]\n",
        "one_step lower=6 upper=7\n",
        "budget=5 retained=[3] hidden=[1] new=[4] count=2 cost=4\n",
        "budget=8 retained=[3, 1] hidden=[] new=[4] count=3 cost=8\n",
        "displayed=[]\n",
        "one_step lower=0 upper=1\n",
        "budget=2 retained=[] hidden=[] new=[4] count=1 cost=2\n",
        "displayed=[5, 3, 4, 1]\n",
        "one_step lower=10 upper=unbounded\n",
        "budget=9 retained=[4, 3, 5] hidden=[1] new=[] count=3 cost=6\n"
    )));
    assert!(band(3, 8, vec![vec![]]).unwrap().ends_with(
        "targets=[] additional=0 included=2 gaps=3\ndisplayed=[]\none_step lower=0 upper=unbounded\n"
    ));
    for ids in [vec![2], vec![5], vec![1, 1], vec![99]] {
        assert!(band(1, 14, vec![ids]).is_err());
    }
}

#[test]
fn refuses_crossing_contained_or_equal_declarations() {
    for (start, end) in [(2, 5), (1, 2), (0, 3)] {
        let ranges = [(1, TextRange::new(0, 3)), (2, TextRange::new(start, end))];
        assert!(marker_preview("abcde", ranges.into_iter(), "...", Preview::Hide).is_err());
        assert!(marker_preview("abcde", ranges.into_iter(), "...", Preview::Expand(0)).is_err());
    }
}

#[test]
fn follows_only_diagnostic_candidates_from_either_end() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/conflicts");
    let file = Path::new("src/optics/lenses.miz");
    let source = std::fs::read_to_string(root.join(file)).unwrap();
    let offsets = [
        "Amber:",
        "Violet:",
        "Cobalt:",
        "theorem Facet",
        "lemma Facet",
        "Pale:",
        "SecondRay:",
        "::",
    ]
    .map(|marker| source.find(marker).unwrap());
    let report = inspect("studio", &root, file, Query::Points(offsets.into())).unwrap();
    let parts = report.split("\nbyte=").skip(1).collect::<Vec<_>>();
    let [first, last, other, theorem, lemma, attr, ray, outside] = &parts[..] else {
        panic!("{report}");
    };
    assert_eq!(
        first.split_once('\n').unwrap().1,
        last.split_once('\n').unwrap().1
    );
    assert!(first.contains("SameSignatureDefinitionConflict"));
    assert_eq!(first.matches("candidate shell=").count(), 2);
    for name in ["Amber:", "Violet:"] {
        let decl = source
            .lines()
            .find(|line| line.contains(name))
            .unwrap()
            .trim();
        let start = source.find(decl).unwrap();
        assert!(
            first.lines().any(|line| line.contains("candidate shell=")
                && line.contains("namespace=\"optics.lenses\" kind=Functor")
                && line.contains("arity=Some(1) policy=Overloadable group=Some(")
                && line.ends_with(&format!(
                    "bytes={start}..{} source={decl:?}",
                    start + decl.len()
                ))),
            "{first}"
        );
    }
    assert!(
        first
            .lines()
            .any(|l| l.contains("same-spelling") && l.contains("Cobalt:"))
    );
    assert!(other.contains("no conflict diagnostic"));
    assert!(theorem.contains("DuplicateDeclaration"));
    assert_eq!(theorem.matches("candidate shell=").count(), 3);
    assert!(theorem.lines().any(|l| l.contains("same-spelling")
        && l.contains("kind=Lemma")
        && l.contains("policy=NonOverloadable")));
    assert!(lemma.contains("no conflict diagnostic"));
    assert!(
        attr.contains("arity=Some(0)") && attr.contains("arity=Some(1)"),
        "{attr}"
    );
    assert!(ray.contains("SameSignatureReturnConflict"));
    assert_eq!(ray.matches("candidate shell=").count(), 2);
    assert!(outside.contains("unresolved"));
}
