//! Isolated documentation fragments and local asset readiness.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    ops::Range,
    path::Path,
};

use mizar_artifact::{
    manifest::PackageIdentity, module_summary::ModuleSummaryIdentity, store::CanonicalJson,
    verified_artifact::VerifiedExport,
};

use mizar_diagnostics::{
    failure_record::{
        DiagnosticDetailValue as Value, DiagnosticDetails, DiagnosticDraft, DiagnosticDraftInput,
        DiagnosticPrimaryLocation, DiagnosticSpan, FailureCategory, PipelinePhase,
    },
    registry::{DiagnosticCode, DiagnosticRegistry, DiagnosticSeverity},
};
use mizar_session::{
    Hash, SessionIdAllocator, SnapshotRegistry, SourceRange, TextRange, WorkspaceRoot,
};
use pulldown_cmark::{Event, Tag};

use crate::{
    allocations::{
        DocAllocationTable, DocDestinationAllocations, DocPageAllocation, ValidatedDocAllocations,
        allocate_doc_destinations, encode_doc_href,
    },
    comments::{CommentTarget, attach_comments},
    doc_build::{
        AuthenticatedDocDirectBy, AuthenticatedDocIdentities, AuthenticatedDocImports,
        AuthenticatedDocSources, DocBuildError, DocBuildPlan, DocImportCoverage,
        authenticate_doc_identities, validate_coordinate_range,
    },
    links::{
        ClassifiedDocOccurrence, DocLinkOutcome, DocReferenceClassification, DocReferenceForm,
        DocReferenceResolution, ResolvedDocLinks, resolve_doc_links,
    },
    markdown::{MarkdownBlock, ParsedComments, occurrence, parse_comments, same_target},
};

/// Render public, unpublished source headers and adjacent comments. No artifact
/// attachment, proof status, citation graph or verified search index is implied.
pub fn source_documentation(
    package: &str,
    modules: &[mizar_resolve::imports::ModuleResolver],
) -> Result<String, String> {
    let first = &modules
        .first()
        .ok_or("missing documentation module")?
        .summary()
        .module;
    let version = first
        .package_version
        .as_deref()
        .ok_or("missing package version")?;
    let title = format!("{} {}", escape(package, true), escape(version, true));
    let mut page = format!(
        "<!doctype html>\n<html lang=\"en\"><meta charset=\"utf-8\"><title>{title}</title>\n<h1>{title}</h1>\n<p>Public source declarations · Verification: unknown · Used by: unavailable</p>\n<nav><ul>\n"
    );
    let mut body = String::new();
    let mut pending_links = Vec::new();
    let mut inbound = BTreeMap::<_, BTreeMap<_, usize>>::new();
    let mut declarations = BTreeMap::new();
    let mut by_kind = BTreeMap::<_, String>::new();
    let mut external_modules = BTreeMap::new();
    let mut paths: BTreeMap<_, BTreeSet<_>> = BTreeMap::new();
    let mut filters = BTreeMap::new();
    for graph in modules {
        let summary = graph.summary();
        let owner = &summary.module;
        let source = graph
            .source(graph.entry())
            .and_then(|(arena, _)| arena.source_context())
            .ok_or("missing documentation source")?;
        if owner.package_id != first.package_id
            || owner.package_version != first.package_version
            || owner.package_id != source.package_id.as_str()
            || owner.module_path != source.module_path.as_str()
            || owner.language_edition != source.edition.as_str()
            || summary.source_hash != source.source_hash
            || !summary.reexports.is_empty()
        {
            return Err("unsupported source documentation binding".into());
        }
        let module = escape(&owner.module_path, true);
        let href = encode_doc_href("", Some(&owner.module_path));
        writeln!(page, "<li><a href=\"{href}\">{module}</a></li>").unwrap();
        writeln!(body, "<section id=\"{module}\"><h2>{module}</h2>").unwrap();
        let api_start = body.len();
        let first_link = pending_links.len();
        let mut module_kinds = BTreeMap::<_, String>::new();
        let exports = graph
            .public_inventory()
            .ok_or("incomplete public source inventory")?;
        let mut rows = Vec::new();
        let mut links = std::collections::HashMap::new();
        for item in exports {
            if item.visibility != "public" || item.proof_status.is_some() {
                return Err("unsupported source export".into());
            }
            let mut labels = summary.exported_labels.iter().filter(|label| {
                label.origin_id == item.origin_id
                    && label.owner_fully_qualified_name == item.fully_qualified_name
                    && label.source_range == item.source_range
                    && label.visibility == item.visibility
            });
            let (heading, name) = match (labels.next(), labels.next()) {
                (Some(label), None) => {
                    let href =
                        encode_doc_href(&format!("../{}", source.normalized_path.as_str()), None);
                    links
                        .entry((graph.entry().clone(), label.label.clone()))
                        .and_modify(|target| *target = None)
                        .or_insert(Some((href, (owner.clone(), item.source_range))));
                    (
                        format!("{} {}", item.declaration_kind, label.label),
                        label.label.clone(),
                    )
                }
                _ => {
                    // Display the local public spelling without exposing Cargo's disk identity.
                    let prefix = format!("{}::{}::", owner.package_id, owner.module_path);
                    let name = item
                        .fully_qualified_name
                        .strip_prefix(&prefix)
                        .unwrap_or(&item.rendered_signature);
                    (item.declaration_kind.clone(), name.to_owned())
                }
            };
            rows.push((
                graph.entry().clone(),
                source,
                item,
                source.normalized_path.as_str(),
                heading,
                name,
                None,
            ));
        }
        let summaries = graph.imports().summaries();
        let external = summaries
            .iter()
            .any(|s| s.module.package_id != owner.package_id && s.module.package_version.is_some());
        let sibling = summaries
            .iter()
            .any(|s| s.module.package_id == owner.package_id);
        let imports = if external || sibling {
            graph.documentation_leaf_imports()
        } else {
            None
        };
        // Only external imports require a listing. Without a complete view,
        // sibling-only modules keep their declarations but gain no access paths.
        if external && imports.is_none() {
            return Err("unsupported source imports".into());
        }
        if external || sibling {
            filters.insert(
                &owner.module_path,
                imports.as_ref().map(|_| BTreeMap::new()),
            );
        }
        if let Some(imports) = &imports {
            let root = source
                .file_path
                .ancestors()
                .nth(
                    Path::new(source.normalized_path.as_str())
                        .components()
                        .count(),
                )
                .ok_or("missing source root")?;
            let locked = mizar_resolve::imports::LockedWorkspace::read(
                &WorkspaceRoot::new(root.to_str().ok_or("invalid source root")?),
                None,
            )?;
            let mut visible = imports
                .visible_symbols()
                .ok_or("unavailable source imports")?;
            // Index the consumer's complete visible paths, including sibling modules.
            // Import order is not a lookup priority.
            visible.sort_by(|a, b| a.3.cmp(&b.3));
            for (binding, target, item, access) in visible {
                let (key, leaf) = locked
                    .packages()
                    .iter()
                    .find(|(_, p)| p.package_id.as_str() == target.package_id)
                    .ok_or("missing dependency package")?;
                let id = mizar_resolve::resolved_ast::ModuleId::new(
                    leaf.package_id.clone(),
                    mizar_session::ModulePath::new(&target.module_path),
                );
                let unit = graph
                    .source(&id)
                    .and_then(|(arena, _)| arena.source_context())
                    .ok_or("missing dependency source")?;
                if target.package_id != unit.package_id.as_str()
                    || target.module_path != unit.module_path.as_str()
                    || target.package_version.as_deref() != Some(&key.version.to_string())
                    || target.language_edition != unit.edition.as_str()
                    || leaf.root.join(unit.normalized_path.as_str()) != unit.file_path
                    || item.visibility != "public"
                    || item.proof_status.is_some()
                {
                    return Err("unsupported dependency source binding".into());
                }
                let path = unit
                    .file_path
                    .strip_prefix(root)
                    .ok()
                    .and_then(Path::to_str)
                    .ok_or("dependency outside documentation root")?;
                let link = encode_doc_href(&format!("../{path}"), None);
                // Resolver pairs each source theorem with its actual declared label.
                // The consumer alias is not in scope inside the original owner's comment.
                let label = access.last().ok_or("missing source access path")?.clone();
                let access = access.join(".");
                let destination = (link, (target.clone(), item.source_range));
                for key in [
                    (id.clone(), label.clone()),
                    (graph.entry().clone(), access.clone()),
                    (graph.entry().clone(), label.clone()),
                ] {
                    links
                        .entry(key)
                        .and_modify(|prior| {
                            // A local label wins. Multiple import paths must agree on the original.
                            if let Some((_, (module, _))) = prior
                                && module != owner
                                && prior.as_ref() != Some(&destination)
                            {
                                *prior = None;
                            }
                        })
                        .or_insert_with(|| Some(destination.clone()));
                }
                let (via, entry) = if binding.target() == &id {
                    (String::new(), String::new())
                } else {
                    // Different versions of the same facade can forward one declaration.
                    let (package, _) = locked
                        .packages()
                        .iter()
                        .find(|(_, p)| &p.package_id == binding.target().package())
                        .ok_or("missing dependency package")?;
                    let relay = escape(binding.target().path().as_str(), true);
                    let name = escape(&package.name, true);
                    (
                        format!(" (re-export via {relay})"),
                        format!("Entry package: {name} {} · ", package.version),
                    )
                };
                paths
                    .entry((target.clone(), item.source_range))
                    .or_default()
                    .insert((
                        &owner.module_path,
                        escape(&access, true),
                        via,
                        label.clone(),
                        entry,
                    ));
                if !external {
                    continue;
                }
                let from = format!(
                    "{} {} · {}",
                    escape(&key.name, true),
                    key.version,
                    escape(&target.module_path, true)
                );
                rows.push((id, unit, item, path, access, label, Some((target, from))));
            }
        }
        let mut original_lines = std::collections::HashMap::new();
        let mut token_spans = std::collections::HashMap::new();
        for (id, source, item, path, heading, name, from) in rows {
            // Resolver shells and comment boundaries share the loaded frame.
            // The displayed position and heading refer to the original file.
            let loaded = TextRange {
                start: usize::try_from(item.source_range.start_byte)
                    .map_err(|_| "invalid source start")?,
                end: usize::try_from(item.source_range.end_byte)
                    .map_err(|_| "invalid source end")?,
            };
            validate_coordinate_range(&source.source_text, loaded)
                .map_err(|_| "invalid declaration range")?;
            let (original, lines) = if let Some(map) = &source.loading_map {
                let witness = graph.source_comments(&id).ok_or("missing source witness")?;
                let raw = witness.original_text();
                let original = map
                    .original_range_for_loaded(source.source_id, loaded)
                    .map_err(|_| "invalid source projection")?
                    .original;
                validate_coordinate_range(raw, original)
                    .map_err(|_| "invalid original declaration range")?;
                let lines = original_lines
                    .entry(source.source_id)
                    .or_insert_with(|| mizar_session::LineMap::new(source.source_id, raw));
                (original, &*lines)
            } else {
                (loaded, &source.line_map)
            };
            let TextRange { start, end } = original;
            let position = lines
                .line_column_for_source(source.source_id, start)
                .map_err(|_| "invalid declaration line")?;
            let line = position.line;
            let link = encode_doc_href(&format!("../{path}"), None);
            let heading = escape(&heading, true);
            let signature = escape(&item.rendered_signature, true);
            let path = escape(path, true);
            let comment = match item.declaration_kind.as_str() {
                "theorem" | "lemma" => crate::comments::source_lines(graph, &id, loaded)
                    .map(MarkdownBlock::from_source_lines),
                _ => None,
            };
            // Local and replayed symbols have different opaque IDs. Within this
            // snapshot the owning module and original shell identify the declaration.
            let mut navigation = String::new();
            let mut detail = None;
            let mut external_anchor = None;
            if from.is_none() || id.package() != graph.entry().package() {
                let (target, display) = match &from {
                    Some((target, display)) => (*target, display.clone()),
                    None => (owner, format!("{title} · {module}")),
                };
                let anchor = format!("source-{}", declarations.len());
                if let std::collections::btree_map::Entry::Vacant(entry) =
                    declarations.entry((target.clone(), item.source_range))
                {
                    detail = Some(entry.key().clone());
                    writeln!(body, "<div id=\"{anchor}\">").unwrap();
                    let kind = escape(&item.declaration_kind, true);
                    let label = escape(&name, true);
                    write!(
                        navigation,
                        "<nav><a\n  aria-label=\"Declaration index for {label} · {display}\"\n  href=\"#index-{anchor}\">Declaration index</a>"
                    )
                    .unwrap();
                    // Only the root package has module sections on this page.
                    if from.is_none() {
                        // An unavailable summary must not suppress the full preview.
                        let mut summary = String::new();
                        if let Some(block) = &comment
                            && !block.fallback
                            && let Ok(Some(text)) = block.first_summary()
                            && !text.is_empty()
                        {
                            summary = format!(" · {}", escape(&text, true));
                        }
                        writeln!(
                            module_kinds.entry(kind.clone()).or_default(),
                            "<li><a\n  aria-label=\"{kind} {label} in {module}\"\n  href=\"#{anchor}\">{label}</a>{summary}</li>"
                        )
                        .unwrap();
                        write!(
                            navigation,
                            " · <a\n  aria-label=\"Owning module {module}\"\n  href=\"{href}\">Module {module}</a>"
                        )
                        .unwrap();
                    } else {
                        // Every route lands here, but the displayed alias belongs to this consumer.
                        writeln!(
                            body,
                            "<h3>{kind} {label} · {display} <small>(import in {module})</small></h3>"
                        )
                        .unwrap();
                        let (_, items) = external_modules
                            .entry(target.clone())
                            .or_insert_with(|| (display.clone(), Vec::new()));
                        items.push((format!("{kind} {label}"), anchor.clone()));
                        external_anchor = Some(anchor.clone());
                    }
                    navigation.push_str("</nav>");
                    // The shell can include a proof. Only reproduce the public signature's
                    // exact token prefix, with whitespace alone between its original tokens.
                    let mut original_heading = || {
                        let text = &source.source_text;
                        let (arena, _) = graph.source(&id)?;
                        let spans = token_spans.entry(source.source_id).or_insert_with(|| {
                            arena
                                .arena()
                                .iter()
                                .filter_map(|(_, node)| {
                                    let origin = node.origin();
                                    let mizar_session::SourceAnchor::Range(r) = origin.anchor()
                                    else {
                                        return None;
                                    };
                                    (r.source_id == source.source_id
                                        && !node.kind().is_structural()
                                        && !origin.is_recovered())
                                    .then_some((r.start, r.end))
                                })
                                .collect::<BTreeMap<_, _>>()
                        });
                        let mut tokens = spans.range(loaded.start..loaded.end);
                        let mut stop = loaded.start;
                        for expected in item.rendered_signature.split(' ') {
                            let (&left, &right) = tokens.next()?;
                            if right > loaded.end
                                || text.get(left..right)? != expected
                                || !text.get(stop..left)?.chars().all(char::is_whitespace)
                            {
                                return None;
                            }
                            stop = right;
                        }
                        if let Some(map) = &source.loading_map {
                            stop = map
                                .original_offset_for_loaded(source.source_id, stop)
                                .ok()?;
                        }
                        lines.source().get(start..stop)
                    };
                    if let Some(raw) = original_heading() {
                        let column = position.column;
                        let raw = escape(raw, false);
                        write!(navigation, "<details><summary>Original declaration · {display} · {path}:{line}:{column}</summary><pre><code>{raw}</code></pre></details>").unwrap();
                    }
                    let description = format!("{kind} · {display} · {path}:{line}");
                    let scope = if from.is_none() { "Local" } else { "External" };
                    writeln!(
                        by_kind.entry(kind).or_default(),
                        "<li><a href=\"#index-{anchor}\">{label} · {scope} · {display}</a></li>"
                    )
                    .unwrap();
                    entry.insert((name, anchor, description, display));
                }
            }
            if let Some((_, from)) = from {
                writeln!(body, "<p>Imported <a href=\"{link}\">{heading}</a> from {from}<br><code>{signature}</code> · Source: {path}:{line}</p>").unwrap();
                body.push_str(&navigation);
            } else {
                writeln!(body, "<article data-start=\"{start}\" data-end=\"{end}\"><h3>{heading}</h3><pre><code>{signature}</code></pre>{navigation}<a href=\"{link}\">Source: {path}:{line}</a></article>").unwrap();
            }
            let mut targets = Vec::new();
            if let Some(block) = comment {
                let html = block
                    .source_preview(|name| {
                        let (href, origin) = links.get(&(id.clone(), name.to_owned()))?.as_ref()?;
                        // Only the original detail owns the description, even on repeated imports.
                        if let Some(source) = &detail {
                            *inbound
                                .entry(origin.clone())
                                .or_default()
                                .entry(source.clone())
                                .or_default() += 1;
                        }
                        targets.push((escape(name, true), origin.clone()));
                        Some(href.clone())
                    })
                    .map_err(|_| "invalid source comment")?;
                writeln!(body, "<blockquote>{html}</blockquote>").unwrap();
            }
            if detail.is_some() || !targets.is_empty() {
                pending_links.push((body.len(), targets, detail, None));
            }
            if !navigation.is_empty() {
                body.push_str("</div>\n");
                if external_anchor.is_some() {
                    pending_links.push((body.len(), Vec::new(), None, external_anchor));
                }
            }
        }
        let mut api = format!("<nav aria-label=\"Public API of {module}\"><h3>Public API</h3>\n");
        if module_kinds.is_empty() {
            api.push_str("<p>No public declarations in this module.</p>\n");
        }
        for (kind, links) in module_kinds {
            writeln!(api, "<h4>{kind}</h4>\n<ul>\n{links}</ul>").unwrap();
        }
        api.push_str("</nav>\n");
        body.insert_str(api_start, &api);
        // Only this section's deferred links moved with its details.
        for (end, ..) in &mut pending_links[first_link..] {
            *end += api.len();
        }
        body.push_str("</section>\n");
    }
    page.push_str("</ul></nav>\n");
    if !external_modules.is_empty() {
        // A list of links omits the enclosing module summaries.
        let mut owners = BTreeMap::<_, BTreeSet<_>>::new();
        for (target, (_, items)) in &external_modules {
            for (label, _) in items {
                owners.entry(label).or_default().insert(target);
            }
        }
        page.push_str(
            "<nav aria-label=\"External declarations\">\n<h2>External declarations</h2>\n",
        );
        for (display, items) in external_modules.values() {
            writeln!(page, "<details><summary>{display}</summary>\n<ul>").unwrap();
            for (label, anchor) in items {
                let owner = if owners[label].len() > 1 {
                    format!(" aria-label=\"{label} · {display}\"")
                } else {
                    String::new()
                };
                writeln!(page, "<li><a{owner} href=\"#{anchor}\">{label}</a></li>").unwrap();
            }
            page.push_str("</ul>\n</details>\n");
        }
        page.push_str("</nav>\n");
    }
    if !by_kind.is_empty() {
        page.push_str("<nav aria-label=\"Declarations by kind\">\n<h2>Declarations by kind</h2>\n");
        for (kind, links) in by_kind {
            writeln!(
                page,
                "<details><summary>{kind}</summary>\n<ul>\n{links}</ul>\n</details>"
            )
            .unwrap();
        }
        page.push_str("</nav>\n");
    }
    // A sibling's own row can follow its consumers. Join only after all rows exist.
    for (origin, accesses) in &paths {
        // Both views number the same ordered set of paths within this declaration.
        for (position, (consumer, access, via, label, entry)) in accesses.iter().enumerate() {
            let filter = filters.entry(*consumer).or_default();
            let Some((_, anchor, description, _)) = declarations.get(origin) else {
                *filter = None;
                continue;
            };
            if let Some(names) = filter {
                let owners: &mut BTreeMap<_, _> = names.entry(label).or_default();
                let (_, _, links) = owners
                    .entry(origin)
                    .or_insert_with(|| (anchor, description, Vec::new()));
                links.push((position, access, via, entry));
            }
        }
    }
    for (consumer, filter) in &filters {
        let consumer = escape(consumer, true);
        writeln!(page, "<details><summary>Imports in {consumer}</summary>").unwrap();
        match filter {
            None => page.push_str("<p>Import paths unavailable.</p>\n"),
            Some(names) if names.is_empty() => page.push_str("<p>No public imports.</p>\n"),
            Some(names) => {
                page.push_str("<dl>\n");
                for (label, owners) in names {
                    let ambiguity = if owners.len() > 1 {
                        " (ambiguous name)"
                    } else {
                        ""
                    };
                    writeln!(page, "<dt>{}{ambiguity}</dt>", escape(label, true)).unwrap();
                    for (anchor, description, links) in owners.values() {
                        page.push_str("<dd>");
                        for (position, access, via, entry) in links {
                            write!(
                                page,
                                "<a id=\"access-{anchor}-{position}\" href=\"#{anchor}\">{access}</a>{via} · {entry}"
                            )
                            .unwrap();
                        }
                        writeln!(page, "{description}</dd>").unwrap();
                    }
                }
                page.push_str("</dl>\n");
            }
        }
        page.push_str("</details>\n");
    }
    page.push_str("<h2>Declaration index</h2>\n<p>Use browser Find for a name or access path. Only available import paths are shown. Actual usage: unavailable.</p>\n<ul>\n");
    let mut workspace_paths = BTreeMap::<_, String>::new();
    let mut entries: Vec<_> = declarations.iter().collect();
    entries.sort_by(|(_, a), (_, b)| a.0.cmp(&b.0));
    for (i, &(origin, (name, anchor, description, display))) in entries.iter().enumerate() {
        // In a links list the adjacent owner description is absent.
        let repeated = (i > 0 && &entries[i - 1].1.0 == name)
            || entries.get(i + 1).is_some_and(|(_, next)| &next.0 == name);
        let name = escape(name, true);
        page.push_str("<li><a");
        if repeated {
            write!(page, " aria-label=\"{name} · {display}\"").unwrap();
        }
        write!(
            page,
            " id=\"index-{anchor}\" href=\"#{anchor}\">{name}</a> · {description}"
        )
        .unwrap();
        if let Some(accesses) = paths.get(origin) {
            for (position, (consumer, access, via, ..)) in accesses.iter().enumerate() {
                if !filters.get(*consumer).is_some_and(Option::is_some) {
                    continue;
                }
                let consumer = escape(consumer, true);
                if external_modules.contains_key(&origin.0) {
                    write!(
                        workspace_paths.entry(anchor).or_default(),
                        "<li><a\n  href=\"#access-{anchor}-{position}\">{consumer}: {access}</a>{via}</li>"
                    )
                    .unwrap();
                }
                write!(
                    page,
                    "<br>In {consumer}: <a href=\"#{anchor}\">{access}</a>{via} · <a href=\"#access-{anchor}-{position}\">Imports in {consumer}</a>"
                )
                .unwrap();
            }
        }
        page.push_str("</li>\n");
    }
    page.push_str("</ul>\n");
    // Later modules can supply both comment destinations and additional import paths.
    // In a page-wide list of links the same spelling can name different
    // declarations. Count resolved originals, never occurrences or routes.
    let mut reference_owners = BTreeMap::<_, BTreeSet<_>>::new();
    for (_, targets, _, _) in &pending_links {
        for (name, origin) in targets {
            if let Some((_, anchor, _, _)) = declarations.get(origin) {
                reference_owners.entry(name).or_default().insert(anchor);
            }
        }
    }
    let mut start = 0;
    for (end, targets, detail, external) in &pending_links {
        page.push_str(&body[start..*end]);
        start = *end;
        if let Some(anchor) = external {
            if let Some(items) = workspace_paths.get(anchor) {
                writeln!(
                    page,
                    "<nav aria-label=\"Import paths in this workspace\"><p>Import paths in this workspace</p><ul>{items}</ul></nav>"
                )
                .unwrap();
            }
            continue;
        }
        let mut items = String::new();
        for (name, origin) in targets {
            if let Some((_, anchor, description, _)) = declarations.get(origin) {
                let owner = if reference_owners[name].len() > 1 {
                    format!(" · {description}")
                } else {
                    String::new()
                };
                writeln!(
                    items,
                    "<li><a\n  aria-label=\"Declaration for {name}{owner}\"\n  href=\"#{anchor}\">{name}</a> · {description}</li>"
                )
                .unwrap();
            }
        }
        if !items.is_empty() {
            writeln!(page, "<nav aria-label=\"Comment references\"><p>Referenced declarations</p><ul>\n{items}</ul></nav>").unwrap();
        }
        if let Some(sources) = detail.as_ref().and_then(|origin| inbound.remove(origin)) {
            page.push_str("<nav aria-label=\"Incoming description links\"><p>Linked from public descriptions. These links do not establish proof dependencies or actual use.</p>\n");
            let occurrences = sources.values().sum::<usize>();
            writeln!(
                page,
                "<p>Distinct sources: {} · Link occurrences: {occurrences}</p>",
                sources.len()
            )
            .unwrap();
            for (source, count) in sources {
                let (name, anchor, description, _) = &declarations[&source];
                let name = escape(name, true);
                writeln!(
                    page,
                    "<p><a\n  href=\"#{anchor}\">{name} · {description}</a> · Occurrences: {count}</p>"
                )
                .unwrap();
            }
            page.push_str("</nav>\n");
        }
    }
    page.push_str(&body[start..]);
    page.push_str("</html>\n");
    Ok(page)
}

/// Composes complete selected-publication search data with canonical version-1 bytes.
/// Reauthenticates the original G1 producers before returning; emits no files.
pub fn canonical_search_json<A: SessionIdAllocator>(
    registry: &SnapshotRegistry<A>,
    workspace_root: &WorkspaceRoot,
    inventory: &[(&PackageIdentity, Hash, &Path)],
    inputs: &AuthenticatedDocImports,
    identities: &AuthenticatedDocIdentities,
    parsed: &[&ParsedComments<'_, '_>],
    allocation: (&DocDestinationAllocations, &str),
) -> Result<String, DocBuildError> {
    let refuse = || DocBuildError::Binding("search composition binding mismatch");
    let (destinations, specification_version) = allocation;
    if !identities.matches_inputs(inputs)
        || !destinations
            .allocations()
            .matches_inputs(inputs, specification_version)
    {
        return Err(refuse());
    }
    let publication = inputs.publications().first().ok_or_else(refuse)?;
    let version = publication
        .manifest
        .package
        .package_version
        .as_deref()
        .ok_or_else(refuse)?;
    let selected = identities
        .identities()
        .iter()
        .filter(|identity| identity.publication_hash() == publication.artifact_hash)
        .collect::<Vec<_>>();
    if parsed.len() != selected.len()
        || parsed
            .iter()
            .any(|parsed| !inputs.matches_plan(parsed.attachments.plan))
    {
        return Err(refuse());
    }
    let mut output = String::from("{\"format_version\":1,\"package_version\":");
    search_json_string(&mut output, Some(version));
    output.push_str(",\"items\":[");
    let mut first = true;
    for identity in selected {
        let artifact = identity.artifact();
        let module = &artifact.module;
        let mut matching = parsed
            .iter()
            .filter(|parsed| parsed.attachments.module == module);
        let parsed = matching.next().ok_or_else(refuse)?;
        if matching.next().is_some() {
            return Err(refuse());
        }
        let mut summaries = search_summaries(parsed)?;
        summaries.sort_by(|(left, _), (right, _)| {
            left.fully_qualified_name
                .cmp(&right.fully_qualified_name)
                .then_with(|| left.origin_id.cmp(&right.origin_id))
        });
        if summaries.len() != artifact.exports.len()
            || summaries
                .iter()
                .zip(&artifact.exports)
                .any(|((export, _), original)| *export != original)
        {
            return Err(refuse());
        }
        let module_version = module.package_version.as_deref().ok_or_else(refuse)?;
        for (export, summary) in summaries {
            let (path, fragment, _) = destinations
                .dedicated_item(module, identity.publication_hash(), export)
                .ok_or_else(refuse)?;
            if !first {
                output.push(',');
            }
            first = false;
            output.push_str("{\"identity\":[");
            search_json_string(&mut output, Some(&module.package_id));
            output.push(',');
            search_json_string(&mut output, Some(module_version));
            output.push(',');
            search_json_string(&mut output, module.lockfile_identity.as_deref());
            output.push_str(",[");
            for (ordinal, component) in identity.module_components().iter().enumerate() {
                if ordinal != 0 {
                    output.push(',');
                }
                search_json_string(&mut output, Some(component));
            }
            output.push_str("],");
            search_json_string(&mut output, Some(&module.language_edition));
            output.push(',');
            search_json_string(&mut output, Some(&export.origin_id));
            output.push(',');
            search_json_string(
                &mut output,
                Some(&identity.publication_hash().to_lower_hex()),
            );
            output.push(']');
            let href = encode_doc_href(path, Some(fragment));
            for (key, value) in [
                ("fqn", Some(export.fully_qualified_name.as_str())),
                ("kind", Some(export.export_kind.as_str())),
                ("summary", summary.as_deref()),
                ("signature", Some(export.rendered_signature.as_str())),
                ("href", Some(href.as_str())),
            ] {
                write!(output, ",\"{key}\":").expect("string write succeeds");
                search_json_string(&mut output, value);
            }
            output.push('}');
        }
    }
    output.push_str("]}\n");
    let producers = identities.identities().iter().collect::<Vec<_>>();
    if authenticate_doc_identities(registry, workspace_root, inputs, inventory, &producers)?
        != *identities
    {
        return Err(refuse());
    }
    Ok(output)
}

/// Composes authenticated version-1 reference, citation and UsedBy data in memory.
/// Section references remain gated on authenticated section-publication provenance.
pub fn canonical_auxiliary_json<A: SessionIdAllocator>(
    registry: &SnapshotRegistry<A>,
    workspace_root: &WorkspaceRoot,
    inventory: &[(&PackageIdentity, Hash, &Path)],
    inputs: &AuthenticatedDocImports,
    products: (
        &AuthenticatedDocIdentities,
        &AuthenticatedDocSources,
        &AuthenticatedDocDirectBy,
    ),
    parsed: &[(&ParsedComments<'_, '_>, &[Vec<DocReferenceClassification>])],
    allocation: (&DocDestinationAllocations, &str),
) -> Result<String, DocBuildError> {
    use mizar_artifact::direct_by::DirectByTarget;
    let (identities, sources, direct_by) = products;
    let refuse = || DocBuildError::Binding("auxiliary composition binding mismatch");
    let (destinations, specification_version) = allocation;
    if !identities.matches_inputs(inputs)
        || !sources.matches_inputs(inputs)
        || !direct_by.matches_inputs(inputs)
        || !destinations
            .allocations()
            .matches_inputs(inputs, specification_version)
    {
        return Err(refuse());
    }
    let publication = inputs.publications().first().ok_or_else(refuse)?;
    let version = publication
        .manifest
        .package
        .package_version
        .as_deref()
        .ok_or_else(refuse)?;
    let selected = identities
        .identities()
        .iter()
        .filter(|identity| identity.publication_hash() == publication.artifact_hash)
        .collect::<Vec<_>>();
    if parsed.len() != selected.len() {
        return Err(refuse());
    }
    let mut output = String::from("{\"format_version\":1,\"package_version\":");
    search_json_string(&mut output, Some(version));
    output.push_str(",\"references\":[");
    let mut first = true;
    let mut used_by = Vec::new();
    for identity in selected {
        let artifact = identity.artifact();
        let module = &artifact.module;
        let hash = identity.publication_hash();
        let mut matching = parsed
            .iter()
            .filter(|(parsed, _)| parsed.attachments.module == module);
        let (parsed, classes) = matching.next().ok_or_else(refuse)?;
        if matching.next().is_some()
            || !inputs.matches_plan(parsed.attachments.plan)
            || classes
                .iter()
                .flatten()
                .any(|class| *class == DocReferenceClassification::Section)
        {
            return Err(refuse());
        }
        let resolved = if parsed.available() {
            let canonical = parse_comments(parsed.attachments, &[]);
            if canonical.blocks.len() != parsed.blocks.len() {
                return Err(refuse());
            }
            for (ordinal, (provided, original)) in
                parsed.blocks.iter().zip(&canonical.blocks).enumerate()
            {
                if provided.text != original.text
                    || provided.events != original.events
                    || provided.destinations != original.destinations
                    || provided.fallback != original.fallback
                    || provided.paragraphs != original.paragraphs
                    || !provided
                        .fields
                        .iter()
                        .map(|field| (&field.marker, &field.slot, &field.body, &field.payload))
                        .eq(original
                            .fields
                            .iter()
                            .map(|field| (&field.marker, &field.slot, &field.body, &field.payload)))
                    || !provided
                        .math
                        .iter()
                        .map(|math| (&math.range, &math.content, math.display))
                        .eq(original
                            .math
                            .iter()
                            .map(|math| (&math.range, &math.content, math.display)))
                {
                    return Err(refuse());
                }
                if provided.fallback {
                    if provided.source_map != original.source_map {
                        return Err(refuse());
                    }
                } else {
                    // Authenticate retained segments even for blocks with no references.
                    crate::markdown::original_ranges(sources, parsed, ordinal, &[])?;
                }
            }
            comment_fragments(
                &canonical,
                CommentTarget::Module,
                inputs,
                direct_by,
                destinations.allocations(),
                specification_version,
                classes,
            )?
            .1
        } else {
            if !parsed.attachments.blocks.is_empty()
                || !parsed.blocks.is_empty()
                || !classes.is_empty()
                || !std::ptr::eq(
                    parsed.attachments.input,
                    parsed
                        .attachments
                        .plan
                        .index
                        .modules
                        .get(module)
                        .ok_or_else(refuse)?,
                )
            {
                return Err(refuse());
            }
            resolve_doc_links(
                parsed,
                inputs,
                direct_by,
                destinations.allocations(),
                specification_version,
                &[],
            )?
        };
        let original = attach_comments(parsed.attachments.plan, module, None).ok_or_else(refuse)?;
        for subject in std::iter::once(CommentTarget::Module)
            .chain(artifact.exports.iter().map(CommentTarget::Item))
        {
            for reference in &resolved.references {
                let occurrence = &reference.occurrence;
                if matches!(
                    occurrence.classification,
                    DocReferenceClassification::Ordinary | DocReferenceClassification::External
                ) {
                    continue;
                }
                let target = original
                    .blocks
                    .get(occurrence.block)
                    .and_then(|block| block.target)
                    .ok_or_else(refuse)?;
                if !match (subject, target) {
                    (CommentTarget::Module, CommentTarget::Module) => true,
                    (CommentTarget::Item(left), CommentTarget::Item(right)) => left == right,
                    _ => false,
                } {
                    continue;
                }
                let ordinal = reference.encounter_ordinal().ok_or_else(refuse)?;
                let (segments, mapping) = crate::markdown::original_ranges(
                    sources,
                    parsed,
                    occurrence.block,
                    &occurrence.destination_ranges,
                )?;
                if !first {
                    output.push(',');
                }
                first = false;
                output.push_str("{\"subject\":[");
                auxiliary_json_identity(&mut output, identities, module, hash, None)?;
                output.push_str(",[");
                match subject {
                    CommentTarget::Module => output.push_str("\"module\""),
                    CommentTarget::Item(export) => {
                        output.push_str("\"item\",");
                        search_json_string(&mut output, Some(&export.origin_id));
                        output.push(',');
                        search_json_string(&mut output, Some(&export.fully_qualified_name));
                    }
                }
                output.push_str("]],\"form\":");
                search_json_string(
                    &mut output,
                    Some(match occurrence.form {
                        DocReferenceForm::Code => "code",
                        DocReferenceForm::Explicit => "explicit",
                        DocReferenceForm::See => "see",
                    }),
                );
                output.push_str(",\"reference\":[");
                search_json_string(
                    &mut output,
                    Some(
                        parsed.blocks[occurrence.block]
                            .text
                            .get(occurrence.range.clone())
                            .ok_or_else(refuse)?,
                    ),
                );
                output.push(',');
                search_json_string(&mut output, occurrence.interpreted.as_deref());
                output.push_str("],\"state\":");
                search_json_string(
                    &mut output,
                    Some(match reference.outcome {
                        DocLinkOutcome::Linked { .. } => "resolved",
                        DocLinkOutcome::Unresolved => "unresolved",
                        DocLinkOutcome::Ambiguous => "ambiguous",
                        DocLinkOutcome::Incomplete => "incomplete",
                        DocLinkOutcome::Excluded => return Err(refuse()),
                    }),
                );
                output.push_str(",\"targets\":[");
                for (index, candidate) in reference.candidates.iter().enumerate() {
                    if index != 0 {
                        output.push(',');
                    }
                    auxiliary_json_target(&mut output, identities, candidate)?;
                }
                output.push_str("],\"routes\":[");
                for (index, route) in reference.routes.iter().enumerate() {
                    if index != 0 {
                        output.push(',');
                    }
                    output.push('[');
                    auxiliary_json_target(&mut output, identities, &route.candidate)?;
                    output.push(',');
                    search_json_string(&mut output, Some(route.kind));
                    output.push(',');
                    match route.position {
                        Some(position) => auxiliary_json_ordinal(&mut output, position)?,
                        None => output.push_str("null"),
                    }
                    output.push(',');
                    auxiliary_json_identity(
                        &mut output,
                        identities,
                        &route.endpoint.0,
                        route.endpoint.1,
                        None,
                    )?;
                    output.push(']');
                }
                output.push_str("],\"destinations\":[");
                let mut first_destination = true;
                for candidate in &reference.candidates {
                    if let Some((path, fragment, _)) = destinations.allocations().item(
                        &candidate.module,
                        candidate.publication_hash,
                        &candidate.export,
                    ) {
                        if !first_destination {
                            output.push(',');
                        }
                        first_destination = false;
                        output.push('[');
                        auxiliary_json_target(&mut output, identities, candidate)?;
                        output.push_str(",[[");
                        for (index, component) in path.split('/').enumerate() {
                            if index != 0 {
                                output.push(',');
                            }
                            search_json_string(&mut output, Some(component));
                        }
                        output.push_str("],");
                        search_json_string(&mut output, Some(fragment));
                        output.push_str("]]");
                    }
                }
                output.push_str("],\"provenance\":{\"block\":");
                auxiliary_json_ordinal(&mut output, occurrence.block)?;
                output.push_str(",\"occurrence\":");
                auxiliary_json_ordinal(&mut output, ordinal)?;
                output.push_str(",\"logical_range\":[");
                auxiliary_json_ordinal(&mut output, occurrence.range.start)?;
                output.push(',');
                auxiliary_json_ordinal(&mut output, occurrence.range.end)?;
                output.push_str("],\"mapping\":");
                search_json_string(&mut output, Some(auxiliary_coverage(mapping)));
                output.push_str(",\"segments\":[");
                for (index, segment) in segments.iter().enumerate() {
                    if index != 0 {
                        output.push(',');
                    }
                    let (path, digest) = sources.source_binding(module, hash).ok_or_else(refuse)?;
                    output.push_str("[[");
                    auxiliary_json_identity(&mut output, identities, module, hash, None)?;
                    output.push(',');
                    search_json_string(&mut output, Some(path));
                    output.push(',');
                    search_json_string(
                        &mut output,
                        Some(&digest.ok_or_else(refuse)?.to_lower_hex()),
                    );
                    output.push_str("],");
                    auxiliary_json_ordinal(&mut output, segment.start)?;
                    output.push(',');
                    auxiliary_json_ordinal(&mut output, segment.end)?;
                    output.push(']');
                }
                output.push_str("]}}");
            }
        }
        used_by.extend(resolved.used_by);
    }
    let mut citations = Vec::new();
    let mut examined = Vec::new();
    for producer in direct_by.producers() {
        for examination in producer.examinations() {
            if let Some(owner) = &examination.owner {
                examined.push((owner, examination));
            }
        }
        for occurrence in producer.occurrences() {
            if matches!(occurrence.target, DirectByTarget::NonTheorem) {
                continue;
            }
            let citing = occurrence.citing.as_ref().ok_or_else(refuse)?;
            citations.push((citing, producer, occurrence));
        }
    }
    citations.sort_by_key(|(citing, _, occurrence)| {
        (
            &citing.module,
            &citing.export.fully_qualified_name,
            &citing.export.origin_id,
            citing.publication_hash.to_lower_hex(),
            occurrence.by_ordinal,
            occurrence.target_ordinal,
        )
    });
    examined.sort_by_key(|(owner, _)| {
        (
            &owner.module,
            &owner.export.fully_qualified_name,
            &owner.export.origin_id,
            owner.publication_hash.to_lower_hex(),
        )
    });
    output.push_str("],\"citations\":[");
    for (index, (citing, producer, occurrence)) in citations.iter().enumerate() {
        if index != 0 {
            output.push(',');
        }
        output.push_str("{\"citing\":");
        auxiliary_json_identity(
            &mut output,
            identities,
            &citing.module,
            citing.publication_hash,
            Some(&citing.export),
        )?;
        output.push_str(",\"cited\":");
        if let DirectByTarget::Theorem(cited) = &occurrence.target
            && inputs
                .exports(&cited.module, cited.publication_hash)
                .is_some()
        {
            auxiliary_json_identity(
                &mut output,
                identities,
                &cited.module,
                cited.publication_hash,
                Some(&cited.export),
            )?;
        } else {
            output.push_str("null");
        }
        output.push_str(",\"by_ordinal\":");
        auxiliary_json_ordinal(&mut output, occurrence.by_ordinal)?;
        output.push_str(",\"target_ordinal\":");
        auxiliary_json_ordinal(&mut output, occurrence.target_ordinal)?;
        let (segments, mapping) = sources.citation_ranges(producer, &[occurrence.target_range])?;
        output.push_str(",\"provenance\":{\"mapping\":");
        search_json_string(&mut output, Some(auxiliary_coverage(mapping)));
        output.push_str(",\"segments\":[");
        for (index, segment) in segments.iter().enumerate() {
            if index != 0 {
                output.push(',');
            }
            let (path, digest) = sources
                .source_binding(producer.module(), producer.publication_hash())
                .ok_or_else(refuse)?;
            output.push_str("[[");
            auxiliary_json_identity(
                &mut output,
                identities,
                producer.module(),
                producer.publication_hash(),
                None,
            )?;
            output.push(',');
            search_json_string(&mut output, Some(path));
            output.push(',');
            search_json_string(
                &mut output,
                Some(&digest.ok_or_else(refuse)?.to_lower_hex()),
            );
            output.push_str("],");
            auxiliary_json_ordinal(&mut output, segment.start)?;
            output.push(',');
            auxiliary_json_ordinal(&mut output, segment.end)?;
            output.push(']');
        }
        output.push_str("]}}");
    }
    output.push_str("],\"used_by\":[");
    for (index, entry) in used_by.iter().enumerate() {
        if index != 0 {
            output.push(',');
        }
        output.push_str("{\"target\":");
        let target = &entry.target;
        auxiliary_json_identity(
            &mut output,
            identities,
            &target.module,
            target.publication_hash,
            Some(&target.export),
        )?;
        output.push_str(",\"state\":");
        let state = match (entry.closure_coverage, entry.citation_coverage) {
            (DocImportCoverage::Unavailable, _) | (_, DocImportCoverage::Unavailable) => {
                DocImportCoverage::Unavailable
            }
            (DocImportCoverage::Incomplete, _) | (_, DocImportCoverage::Incomplete) => {
                DocImportCoverage::Incomplete
            }
            _ => DocImportCoverage::Complete,
        };
        search_json_string(&mut output, Some(auxiliary_coverage(state)));
        output.push_str(",\"citing\":[");
        for (index, citing) in entry.citing.iter().enumerate() {
            if index != 0 {
                output.push(',');
            }
            auxiliary_json_identity(
                &mut output,
                identities,
                &citing.module,
                citing.publication_hash,
                Some(&citing.export),
            )?;
        }
        output.push_str("]}");
    }
    output.push_str("],\"coverage\":{\"closure_state\":");
    search_json_string(
        &mut output,
        Some(auxiliary_coverage(inputs.closure_coverage())),
    );
    output.push_str(",\"closure\":[");
    for (index, (module, hash)) in inputs.inventory().enumerate() {
        if index != 0 {
            output.push(',');
        }
        auxiliary_json_identity(&mut output, identities, module, hash, None)?;
    }
    output.push_str("],\"citation_state\":");
    search_json_string(
        &mut output,
        Some(auxiliary_coverage(direct_by.citation_coverage())),
    );
    output.push_str(",\"examined\":[");
    for (index, (owner, examination)) in examined.iter().enumerate() {
        if index != 0 {
            output.push(',');
        }
        output.push('[');
        auxiliary_json_identity(
            &mut output,
            identities,
            &owner.module,
            owner.publication_hash,
            Some(&owner.export),
        )?;
        output.push_str(",[\"body\"");
        if examination.proof_range.is_some() {
            output.push_str(",\"proof\"");
        }
        output.push_str("]]");
    }
    output.push_str("]}}\n");
    let producers = identities.identities().iter().collect::<Vec<_>>();
    if authenticate_doc_identities(registry, workspace_root, inputs, inventory, &producers)?
        != *identities
        || crate::doc_build::authenticate_doc_sources(
            registry,
            workspace_root,
            inputs,
            inventory,
            direct_by,
        )? != *sources
    {
        return Err(refuse());
    }
    Ok(output)
}

fn auxiliary_coverage(coverage: DocImportCoverage) -> &'static str {
    match coverage {
        DocImportCoverage::Unavailable => "unavailable",
        DocImportCoverage::Incomplete => "incomplete",
        DocImportCoverage::Complete => "complete",
    }
}

fn auxiliary_json_ordinal(output: &mut String, ordinal: usize) -> Result<(), DocBuildError> {
    let value = u64::try_from(ordinal)
        .map_err(|_| DocBuildError::Binding("auxiliary ordinal exceeds u64"))?;
    search_json_string(output, Some(&value.to_string()));
    Ok(())
}

fn auxiliary_json_target(
    output: &mut String,
    identities: &AuthenticatedDocIdentities,
    target: &crate::links::DocLinkTarget,
) -> Result<(), DocBuildError> {
    output.push_str("[\"item\",");
    auxiliary_json_identity(
        output,
        identities,
        &target.module,
        target.publication_hash,
        Some(&target.export),
    )?;
    output.push(']');
    Ok(())
}

fn auxiliary_json_identity(
    output: &mut String,
    identities: &AuthenticatedDocIdentities,
    module: &ModuleSummaryIdentity,
    hash: Hash,
    export: Option<&VerifiedExport>,
) -> Result<(), DocBuildError> {
    let refuse = || DocBuildError::Binding("auxiliary identity binding mismatch");
    let identity = identities
        .identities()
        .iter()
        .find(|identity| {
            &identity.artifact().module == module && identity.publication_hash() == hash
        })
        .ok_or_else(refuse)?;
    if export.is_some_and(|export| !identity.artifact().exports.contains(export)) {
        return Err(refuse());
    }
    output.push('[');
    search_json_string(output, Some(&module.package_id));
    output.push(',');
    search_json_string(
        output,
        Some(module.package_version.as_deref().ok_or_else(refuse)?),
    );
    output.push(',');
    search_json_string(output, module.lockfile_identity.as_deref());
    output.push_str(",[");
    for (index, component) in identity.module_components().iter().enumerate() {
        if index != 0 {
            output.push(',');
        }
        search_json_string(output, Some(component));
    }
    output.push_str("],");
    search_json_string(output, Some(&module.language_edition));
    output.push(',');
    if let Some(export) = export {
        search_json_string(output, Some(&export.origin_id));
        output.push(',');
    }
    search_json_string(output, Some(&hash.to_lower_hex()));
    output.push(']');
    Ok(())
}

fn search_json_string(output: &mut String, value: Option<&str>) {
    let Some(value) = value else {
        output.push_str("null");
        return;
    };
    output.push('"');
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\0'..='\u{1f}' => {
                write!(output, "\\u{:04x}", u32::from(character)).expect("string write succeeds");
            }
            _ => output.push(character),
        }
    }
    output.push('"');
}

/// Expands only the selected package's Modules section using matching G2 destinations.
/// Includes zero-export modules in full identity order, without dependency-only modules.
pub fn package_modules_template_fragment(
    plan: &DocBuildPlan,
    inputs: &AuthenticatedDocImports,
    destinations: &DocDestinationAllocations,
    specification_version: &str,
    containing_page: &str,
) -> Result<String, DocBuildError> {
    let allocations = destinations.allocations();
    if !inputs.matches_plan(plan)
        || !allocations.matches_inputs(inputs, specification_version)
        || !allocations.contains_page(containing_page)
    {
        return Err(DocBuildError::Binding("package Modules binding mismatch"));
    }
    let mut rows = String::new();
    for module in plan.index.modules.keys() {
        let path = allocations
            .module_page(module, plan.manifest.artifact_hash)
            .ok_or(DocBuildError::Binding(
                "package Modules destination unavailable",
            ))?;
        let href = relative_source_href(containing_page, path, None);
        let name = escape(&module.module_path, false);
        writeln!(rows, "<li><a href=\"{href}\">{name}</a></li>").expect("string write succeeds");
    }
    Ok(format!(
        "<section class=\"mizar-modules\"><h2>Modules</h2><ul>{rows}</ul></section>\n"
    ))
}

/// Projects the first eligible successful paragraph for this exact attached target.
/// Known absence is `None`; available comments without a paragraph are empty text.
pub fn summary_text(
    parsed: &ParsedComments<'_, '_>,
    target: CommentTarget<'_>,
) -> Result<Option<String>, DocBuildError> {
    let refuse = || DocBuildError::Binding("documentation summary binding mismatch");
    let attachments = parsed.attachments;
    if !parsed.available()
        || !attachments
            .plan
            .index
            .modules
            .get(attachments.module)
            .is_some_and(|input| std::ptr::eq(input, attachments.input))
        || matches!(target, CommentTarget::Item(export) if !attachments.input.exports.iter().any(|item| std::ptr::eq(item, export)))
    {
        return Err(refuse());
    }
    let original =
        attach_comments(attachments.plan, attachments.module, None).ok_or_else(refuse)?;
    if parsed.blocks.len() != attachments.blocks.len()
        || original.blocks.len() != attachments.blocks.len()
        || attachments
            .blocks
            .iter()
            .zip(&original.blocks)
            .enumerate()
            .any(|(ordinal, (raw, original))| {
                raw.range != original.range
                    || if parsed.blocks[ordinal].fallback {
                        // Failed maps may differ, but raw recovery must retain publication text.
                        raw.lines.len() != original.lines.len()
                            || raw
                                .lines
                                .iter()
                                .zip(&original.lines)
                                .any(|(raw, original)| match (raw, original) {
                                    (CanonicalJson::Array(raw), CanonicalJson::Array(original)) => {
                                        raw.len() != original.len()
                                            || raw.first() != original.first()
                                            || raw.get(2..) != original.get(2..)
                                    }
                                    _ => true,
                                })
                    } else {
                        raw.lines != original.lines
                    }
                    || match (raw.target, original.target) {
                        (Some(left), Some(right)) => !same_target(left, right),
                        (None, None) => false,
                        _ => true,
                    }
            })
        || parsed
            .blocks
            .iter()
            .zip(&attachments.blocks)
            .enumerate()
            .any(|(ordinal, (block, raw))| {
                if block.fallback {
                    // A warning cannot authenticate caller-writable recovery state.
                    if !parse_comments(attachments, &[]).blocks[ordinal].fallback {
                        return true;
                    }
                    let expected = occurrence(attachments, ordinal, raw, 411, None);
                    !parsed.warnings.iter().any(|warning| {
                        warning.code().to_string() == "W0411"
                            && warning.details().entries().get("documentation.occurrence")
                                == Some(&expected)
                    })
                } else {
                    !block.summary_view_complete(raw, attachments)
                }
            })
    {
        return Err(refuse());
    }
    let mut attached = false;
    for (raw, block) in attachments.blocks.iter().zip(&parsed.blocks) {
        if !raw
            .target
            .is_some_and(|candidate| same_target(candidate, target))
        {
            continue;
        }
        attached = true;
        if !block.fallback
            && let Some(text) = block.first_summary()?
        {
            return Ok(Some(text));
        }
    }
    Ok(attached.then(String::new))
}

/// Returns every original export in stored order with the shared plain summary.
pub fn search_summaries<'a>(
    parsed: &ParsedComments<'_, 'a>,
) -> Result<Vec<(&'a VerifiedExport, Option<String>)>, DocBuildError> {
    let exports = &parsed.attachments.input.exports;
    if exports.is_empty() {
        summary_text(parsed, CommentTarget::Module)?;
    }
    exports
        .iter()
        .map(|export| Ok((export, summary_text(parsed, CommentTarget::Item(export))?)))
        .collect()
}

/// Escapes the same shared summaries once into isolated module listing fragments.
pub fn module_summary_fragments<'a>(
    parsed: &ParsedComments<'_, 'a>,
) -> Result<Vec<(&'a VerifiedExport, String)>, DocBuildError> {
    Ok(search_summaries(parsed)?
        .into_iter()
        .map(|(export, text)| {
            (
                export,
                format!(
                    "<p class=\"mizar-summary\">{}</p>\n",
                    escape(text.as_deref().unwrap_or_default(), false)
                ),
            )
        })
        .collect())
}

/// Isolated source views retaining one authenticated source and allocation handoff.
#[derive(Debug)]
pub struct DocSourceViews<'a> {
    inputs: &'a AuthenticatedDocImports,
    sources: &'a AuthenticatedDocSources,
    destinations: DocDestinationAllocations,
    paths: BTreeMap<ModuleSummaryIdentity, String>,
}

impl<'a> DocSourceViews<'a> {
    /// Declares all available source views in the complete G2 auxiliary namespace.
    pub fn allocate(
        inputs: &'a AuthenticatedDocImports,
        identities: &AuthenticatedDocIdentities,
        sources: &'a AuthenticatedDocSources,
        doc_dir: &Path,
        specification_version: &str,
        mut auxiliary: DocAllocationTable,
    ) -> Result<Self, DocBuildError> {
        if !sources.matches_inputs(inputs) {
            return Err(DocBuildError::Binding("source view inventory mismatch"));
        }
        let mut paths = BTreeMap::new();
        for (module, publication) in inputs.inventory() {
            let (source_file, digest) = sources
                .source_binding(module, publication)
                .ok_or(DocBuildError::Binding("source view binding mismatch"))?;
            if digest.is_some() {
                let path = format!("sources/{source_file}.html");
                auxiliary.pages.push(DocPageAllocation {
                    path: path.clone(),
                    module: None,
                    items: Vec::new(),
                    section_ids: Vec::new(),
                });
                paths.insert(module.clone(), path);
            }
        }
        let destinations = allocate_doc_destinations(
            inputs,
            identities,
            doc_dir,
            specification_version,
            auxiliary,
        )?;
        Ok(Self {
            inputs,
            sources,
            destinations,
            paths,
        })
    }

    /// Returns the complete validated destination handoff.
    pub fn destinations(&self) -> &DocDestinationAllocations {
        &self.destinations
    }

    /// Renders the fixed source shell with the owner's authoritative package display name.
    /// Legacy original text remains unavailable; version comes from the bound publication.
    pub fn view(
        &self,
        module: &ModuleSummaryIdentity,
        publication: Hash,
        package_display_name: &str,
    ) -> Result<Option<(&str, String)>, DocBuildError> {
        let (source_file, digest) = self
            .sources
            .source_binding(module, publication)
            .ok_or(DocBuildError::Binding("source view binding mismatch"))?;
        let Some(digest) = digest else {
            return Ok(None);
        };
        let text = self
            .sources
            .original_text(module, publication, source_file, digest)?
            .ok_or(DocBuildError::Binding("source view text mismatch"))?;
        let path = self
            .paths
            .get(module)
            .ok_or(DocBuildError::Binding("source view allocation mismatch"))?;
        let package = &self
            .inputs
            .publications()
            .iter()
            .find(|published| published.artifact_hash == publication)
            .ok_or(DocBuildError::Binding("source view publication mismatch"))?
            .manifest
            .package;
        let mut rows = String::new();
        for (index, line) in text.split('\n').enumerate() {
            let mut visible = String::new();
            for ch in line.chars() {
                if (ch <= '\u{1f}' && ch != '\t') || ch == '\u{7f}' {
                    write!(visible, "\\u{{{:x}}}", u32::from(ch))
                        .expect("writing to String cannot fail");
                } else {
                    visible.push(ch);
                }
            }
            writeln!(
                rows,
                "<li id=\"L{}\"><pre><code>{}</code></pre></li>",
                index + 1,
                escape(&visible, false)
            )
            .expect("writing to String cannot fail");
        }
        let version = package
            .package_version
            .as_ref()
            .map_or_else(String::new, |version| {
                format!(
                    " <span class=\"mizar-version\">{}</span>",
                    escape(version, false)
                )
            });
        let title = escape(source_file, false);
        let package = escape(package_display_name, false);
        let style = relative_source_href(path, "assets/style.css", None);
        let search_script = relative_source_href(path, "assets/search.js", None);
        let math_client = relative_source_href(path, "assets/katex/client.js", None);
        let search_index = relative_source_href(path, "search.json", None);
        Ok(Some((
            path,
            format!(
                "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<title>{title}</title>\n<link rel=\"stylesheet\" href=\"{style}\">\n<script defer src=\"{search_script}\"></script>\n<script defer src=\"{math_client}\"></script>\n</head>\n<body>\n<header><span class=\"mizar-package\">{package}</span>{version}</header>\n<section class=\"mizar-search\" data-mizar-index=\"{search_index}\"><label>Search <input type=\"search\" class=\"mizar-search-query\"></label><p class=\"mizar-search-status\" role=\"status\"></p><ul class=\"mizar-search-results\"></ul></section>\n<main>\n<h1>{title}</h1>\n<ol class=\"mizar-source-lines\">{rows}</ol>\n</main>\n</body>\n</html>\n"
            ),
        )))
    }

    /// Uses the exact authenticated Artifact export range in the loaded frame.
    pub fn item_source_slot(
        &self,
        module: &ModuleSummaryIdentity,
        publication: Hash,
        export: &VerifiedExport,
        containing_page: &str,
    ) -> Result<String, DocBuildError> {
        if !self
            .inputs
            .exports(module, publication)
            .is_some_and(|exports| exports.contains(export))
        {
            return Err(DocBuildError::Binding("source item binding mismatch"));
        }
        let start = usize::try_from(export.source_range.start_byte)
            .map_err(|_| DocBuildError::Binding("source item range overflow"))?;
        let end = usize::try_from(export.source_range.end_byte)
            .map_err(|_| DocBuildError::Binding("source item range overflow"))?;
        self.loaded_source_slot(
            module,
            publication,
            &[TextRange { start, end }],
            containing_page,
        )
    }

    /// Expands the isolated Source section from a freshly authenticated item slot.
    /// Preserves the owner's fragment bytes and all binding/range refusals.
    pub fn item_source_template_fragment(
        &self,
        module: &ModuleSummaryIdentity,
        publication: Hash,
        export: &VerifiedExport,
        containing_page: &str,
    ) -> Result<String, DocBuildError> {
        let fragment = self.item_source_slot(module, publication, export, containing_page)?;
        Ok(format!(
            "<section class=\"mizar-source\"><h2>Source</h2>{fragment}</section>\n"
        ))
    }

    /// Projects ordered loaded segments through the retained G3 maps without coalescing.
    /// Exact ranges and their provenance remain with the caller.
    pub fn loaded_source_slot(
        &self,
        module: &ModuleSummaryIdentity,
        publication: Hash,
        ranges: &[TextRange],
        containing_page: &str,
    ) -> Result<String, DocBuildError> {
        if !self
            .destinations
            .allocations()
            .contains_page(containing_page)
        {
            return Err(DocBuildError::Binding("source containing page mismatch"));
        }
        let (source_file, digest) = self
            .sources
            .source_binding(module, publication)
            .ok_or(DocBuildError::Binding("source slot binding mismatch"))?;
        let Some(digest) = digest else {
            return Ok("<p class=\"mizar-source-unavailable\">Source unavailable</p>\n".to_owned());
        };
        let text = self
            .sources
            .original_text(module, publication, source_file, digest)?
            .ok_or(DocBuildError::Binding("source slot text mismatch"))?;
        let path = self
            .paths
            .get(module)
            .ok_or(DocBuildError::Binding("source slot allocation mismatch"))?;
        let (segments, coverage) =
            self.sources
                .loaded_ranges(module, publication, source_file, digest, ranges)?;
        source_slot(text, &segments, coverage, containing_page, path)
    }
}

fn source_slot(
    text: &str,
    segments: &[TextRange],
    coverage: DocImportCoverage,
    containing_page: &str,
    path: &str,
) -> Result<String, DocBuildError> {
    if segments.is_empty() {
        return Ok(
            "<p class=\"mizar-source-unavailable\">Source location unavailable</p>\n".to_owned(),
        );
    }
    let mut starts = vec![0];
    starts.extend(text.match_indices('\n').map(|(offset, _)| offset + 1));
    let mut links = Vec::new();
    for segment in segments {
        validate_coordinate_range(text, *segment)?;
        let line = starts.partition_point(|start| *start <= segment.start);
        let href = relative_source_href(containing_page, path, Some(&format!("L{line}")));
        links.push(format!("<a href=\"{href}\">line {line}</a>"));
    }
    let mapping = if coverage == DocImportCoverage::Complete {
        ""
    } else {
        " <span class=\"mizar-source-mapping\">incomplete mapping</span>"
    };
    Ok(format!(
        "<p class=\"mizar-source\">Source: {}{mapping}</p>\n",
        links.join("; ")
    ))
}

fn relative_source_href(from: &str, to: &str, fragment: Option<&str>) -> String {
    let mut from = from.split('/').collect::<Vec<_>>();
    from.pop();
    let to = to.split('/').collect::<Vec<_>>();
    let shared = from
        .iter()
        .zip(&to)
        .take_while(|(left, right)| left == right)
        .count();
    let path = std::iter::repeat_n("..", from.len() - shared)
        .chain(to[shared..].iter().copied())
        .collect::<Vec<_>>()
        .join("/");
    escape(&encode_doc_href(&path, fragment), false)
}

/// Emits one safe flow fragment per Doc9 theorem, in the returned UsedBy order.
/// The fresh resolver result retains coverage, repeated occurrences and warnings.
/// No comment reference occurrences are resolved by this isolated presentation.
pub fn used_by_fragments(
    parsed: &ParsedComments<'_, '_>,
    inputs: &AuthenticatedDocImports,
    direct_by: &AuthenticatedDocDirectBy,
    allocations: &ValidatedDocAllocations,
    specification_version: &str,
) -> Result<(Vec<String>, ResolvedDocLinks), DocBuildError> {
    let resolved = resolve_doc_links(
        parsed,
        inputs,
        direct_by,
        allocations,
        specification_version,
        &[],
    )?;
    let mut fragments = Vec::new();
    for entry in &resolved.used_by {
        let mut html = String::new();
        if !entry.available {
            html.push_str("<p>Used by: unavailable (coverage is incomplete or unavailable).</p>\n");
        } else if entry.citing.is_empty() {
            html.push_str("<p>Used by: none.</p>\n");
        }
        if !entry.citing.is_empty() {
            html.push_str("<ul>\n");
            for citing in &entry.citing {
                html.push_str("<li>");
                let label = escape(&citing.export.fully_qualified_name, false);
                if let Some((path, fragment, _)) =
                    allocations.item(&citing.module, citing.publication_hash, &citing.export)
                {
                    let href = encode_doc_href(path, Some(fragment));
                    write!(html, "<a href=\"{}\">{label}</a>", escape(&href, false))
                        .expect("writing to String cannot fail");
                } else {
                    html.push_str(&label);
                }
                html.push_str("</li>\n");
            }
            html.push_str("</ul>\n");
        }
        fragments.push(html);
    }
    Ok((fragments, resolved))
}

/// Safe fragments for the three comment owner slots, retaining each tag occurrence.
#[derive(Debug)]
pub struct DocCommentFragments {
    /// Known absence is `None`; an attached empty comment is `Some("")`.
    pub complete: Option<String>,
    /// Source-ordered param/returns labels and flow bodies; missing slots are empty.
    pub parameters: Vec<(String, String)>,
    /// One phrasing entry for every See field, including missing reference slots.
    pub see: Vec<String>,
}

/// Expands authenticated comment, parameters and See slots into isolated templates.
/// Known absence stays `None`; attached empty comments retain all three wrappers.
/// The fresh resolver result and all owner-fragment bytes remain unchanged.
pub fn comment_template_fragments(
    parsed: &ParsedComments<'_, '_>,
    target: CommentTarget<'_>,
    inputs: &AuthenticatedDocImports,
    direct_by: &AuthenticatedDocDirectBy,
    allocations: &ValidatedDocAllocations,
    specification_version: &str,
    classifications: &[Vec<DocReferenceClassification>],
) -> Result<(Option<[String; 3]>, ResolvedDocLinks), DocBuildError> {
    let (fragments, resolved) = comment_fragments(
        parsed,
        target,
        inputs,
        direct_by,
        allocations,
        specification_version,
        classifications,
    )?;
    let Some(complete) = fragments.complete else {
        return Ok((None, resolved));
    };
    let comment = format!("<div class=\"mizar-comment\">{complete}</div>\n");
    let mut parameters = String::from(
        "<section class=\"mizar-parameters\"><h2>Parameters and returns</h2><table><tbody>",
    );
    for (label, body) in fragments.parameters {
        writeln!(
            parameters,
            "<tr><th scope=\"row\">{}</th><td>{body}</td></tr>",
            escape(&label, false)
        )
        .expect("writing to String cannot fail");
    }
    parameters.push_str("</tbody></table></section>\n");
    let mut see = String::from("<section class=\"mizar-see-also\"><h2>See also</h2><ul>");
    for entry in fragments.see {
        writeln!(see, "<li>{entry}</li>").expect("writing to String cannot fail");
    }
    see.push_str("</ul></section>\n");
    Ok((Some([comment, parameters, see]), resolved))
}

/// Wraps each freshly authenticated UsedBy fragment in its isolated section.
pub fn used_by_template_fragments(
    parsed: &ParsedComments<'_, '_>,
    inputs: &AuthenticatedDocImports,
    direct_by: &AuthenticatedDocDirectBy,
    allocations: &ValidatedDocAllocations,
    specification_version: &str,
) -> Result<(Vec<String>, ResolvedDocLinks), DocBuildError> {
    let (fragments, resolved) = used_by_fragments(
        parsed,
        inputs,
        direct_by,
        allocations,
        specification_version,
    )?;
    Ok((
        fragments
            .into_iter()
            .map(|fragment| {
                format!("<section class=\"mizar-used-by\"><h2>Used by</h2>{fragment}</section>\n")
            })
            .collect(),
        resolved,
    ))
}

impl MarkdownBlock {
    // Source links go only to the witnessed public inventory. No publication,
    // target allocation, external URL or citation evidence is synthesized.
    fn source_preview(
        &self,
        mut lookup: impl FnMut(&str) -> Option<String>,
    ) -> Result<String, DocBuildError> {
        if self.fallback {
            return Ok(format!("<pre>{}</pre>", escape(&self.text, true)));
        }
        let slots = self.reference_slots(0)?;
        let mut references = Vec::new();
        for (occurrence, event) in slots {
            if event.is_some_and(|i| matches!(self.events[i].0, Event::Start(Tag::Image { .. }))) {
                continue;
            }
            let Some(href) = occurrence.interpreted.as_deref().and_then(&mut lookup) else {
                continue;
            };
            references.push((
                DocReferenceResolution {
                    encounter_ordinal: None,
                    occurrence,
                    outcome: DocLinkOutcome::Linked { href },
                    candidates: Vec::new(),
                    routes: Vec::new(),
                },
                event,
            ));
        }
        let references = references.iter().map(|(r, i)| (r, i)).collect::<Vec<_>>();
        let math = self
            .math
            .iter()
            .map(|m| escape(&self.text[m.range.clone()], true))
            .collect::<Vec<_>>();
        comment_view(
            self,
            std::slice::from_ref(&(0..self.text.len())),
            &references,
            &math,
            false,
        )
    }

    fn reference_slots(
        &self,
        ordinal: usize,
    ) -> Result<Vec<(ClassifiedDocOccurrence, Option<usize>)>, DocBuildError> {
        let refuse = || DocBuildError::Binding("documentation comment binding mismatch");
        let mut slots = Vec::new();
        let block = self;
        if !block.fallback {
            for (index, (event, range)) in block.events.iter().enumerate() {
                if matches!(
                    event,
                    Event::Code(_) | Event::Start(Tag::Link { .. } | Tag::Image { .. })
                ) && block.fields.iter().any(|field| {
                    field
                        .slot
                        .as_ref()
                        .is_some_and(|slot| slot.start < range.end && range.start < slot.end)
                }) {
                    continue;
                }
                let candidate =
                    if let Some(destination) = block
                        .destinations
                        .iter()
                        .position(|(event, _)| *event == index)
                    {
                        Some((
                            DocReferenceForm::Explicit,
                            block.destinations[destination].1.clone(),
                            block
                                .interpreted_destination(destination)
                                .ok_or_else(refuse)?
                                .into_owned(),
                        ))
                    } else if let Event::Code(text) = event {
                        (!block.math.iter().any(|math| {
                            math.range.start < range.end && range.start < math.range.end
                        }) && !block.events.iter().any(|(event, outer)| {
                            matches!(event, Event::Start(Tag::Link { .. } | Tag::Image { .. }))
                                && outer.start <= range.start
                                && range.end <= outer.end
                        }))
                        .then(|| (DocReferenceForm::Code, range.clone(), text.to_string()))
                    } else {
                        None
                    };
                if let Some((form, destination, interpreted)) = candidate {
                    slots.push((range.start, Some(index), form, destination, interpreted));
                }
            }
            for field in &block.fields {
                if &block.text[field.marker.clone()] == "@see"
                    && let Some(slot) = &field.slot
                {
                    slots.push((
                        slot.start,
                        None,
                        DocReferenceForm::See,
                        slot.clone(),
                        block.text[slot.clone()].to_owned(),
                    ));
                }
            }
        }
        slots.sort_by_key(|(position, _, _, _, _)| *position);
        Ok(slots
            .into_iter()
            .map(|(_, event, form, range, interpreted)| {
                (
                    ClassifiedDocOccurrence {
                        block: ordinal,
                        destination_ranges: vec![range.clone()],
                        range,
                        form,
                        interpreted: Some(interpreted),
                        classification: DocReferenceClassification::Unavailable,
                    },
                    event,
                )
            })
            .collect())
    }
}

/// Composes one exact target from authenticated original events, without reparsing bodies.
/// Classifications have one vector per original block, including empty fallback blocks.
/// Within a block, genuine code events, explicit link/image start events and present
/// See slots occur in source encounter order (the owning event, not a reference
/// definition's destination position). Code within link labels, opaque tag slots or
/// math creates no additional occurrence; missing See slots consume no classification.
pub fn comment_fragments(
    parsed: &ParsedComments<'_, '_>,
    target: CommentTarget<'_>,
    inputs: &AuthenticatedDocImports,
    direct_by: &AuthenticatedDocDirectBy,
    allocations: &ValidatedDocAllocations,
    specification_version: &str,
    classifications: &[Vec<DocReferenceClassification>],
) -> Result<(DocCommentFragments, ResolvedDocLinks), DocBuildError> {
    let refuse = || DocBuildError::Binding("documentation comment binding mismatch");
    let attached = summary_text(parsed, target)?.is_some();
    if classifications.len() != parsed.blocks.len() {
        return Err(refuse());
    }
    let mut occurrences = Vec::new();
    let mut bindings = Vec::new();
    for (ordinal, (block, classes)) in parsed.blocks.iter().zip(classifications).enumerate() {
        if block.fallback {
            // Recovery views must still be the exact parser product, not caller HTML.
            let expected = parse_comments(parsed.attachments, &[]);
            let original = &expected.blocks[ordinal];
            if !original.fallback
                || block.text != original.text
                || block.source_map != original.source_map
                || block.events != original.events
                || !block.fields.is_empty()
                || !block.math.is_empty()
                || !block.destinations.is_empty()
            {
                return Err(refuse());
            }
        }
        let slots = block.reference_slots(ordinal)?;
        if slots.len() != classes.len() {
            return Err(refuse());
        }
        for (encounter, ((mut occurrence, event), classification)) in
            slots.into_iter().zip(classes).enumerate()
        {
            bindings.push((event, encounter));
            occurrence.classification = *classification;
            occurrences.push(occurrence);
        }
    }
    let mut resolved = resolve_doc_links(
        parsed,
        inputs,
        direct_by,
        allocations,
        specification_version,
        &occurrences,
    )?;
    // Apply the same URL policy once per original occurrence, never per derived view.
    for (reference, (event, encounter)) in resolved.references.iter_mut().zip(&bindings) {
        reference.encounter_ordinal = Some(*encounter);
        let occurrence = &reference.occurrence;
        if occurrence.classification == DocReferenceClassification::External
            && let Some(url) = occurrence.interpreted.as_deref()
            && !accepted_url(url)
        {
            let block = &parsed.blocks[occurrence.block];
            let Some(destination) = event.and_then(|event| {
                block
                    .destinations
                    .iter()
                    .position(|(index, _)| *index == event)
            }) else {
                continue;
            };
            let image = event.is_some_and(|event| {
                matches!(block.events[event].0, Event::Start(Tag::Image { .. }))
            });
            resolved.warnings.push(url_draft(
                parsed,
                occurrence.block,
                destination,
                image,
                &occurrence.range,
                url,
            ));
        }
    }
    let math = opaque_math_fragments(parsed)?;
    let mut math_offset = 0;
    let mut result = DocCommentFragments {
        complete: attached.then(String::new),
        parameters: Vec::new(),
        see: Vec::new(),
    };
    for (ordinal, (block, raw)) in parsed
        .blocks
        .iter()
        .zip(&parsed.attachments.blocks)
        .enumerate()
    {
        let block_math = &math[math_offset..math_offset + block.math.len()];
        math_offset += block.math.len();
        if !raw
            .target
            .is_some_and(|candidate| same_target(candidate, target))
        {
            continue;
        }
        if block.fallback {
            let complete = result.complete.as_mut().ok_or_else(refuse)?;
            complete.push_str("<pre>");
            for row in &raw.lines {
                if let mizar_artifact::store::CanonicalJson::Array(fields) = row
                    && let Some(mizar_artifact::store::CanonicalJson::String(text)) = fields.get(2)
                {
                    complete.push_str(&escape(text, true));
                }
            }
            complete.push_str("</pre>\n");
            continue;
        }
        let references: Vec<_> = resolved
            .references
            .iter()
            .zip(bindings.iter().map(|(event, _)| event))
            .filter(|(reference, _)| reference.occurrence.block == ordinal)
            .collect();
        result
            .complete
            .as_mut()
            .ok_or_else(refuse)?
            .push_str(&comment_view(
                block,
                std::slice::from_ref(&(0..block.text.len())),
                &references,
                block_math,
                false,
            )?);
        for field in &block.fields {
            let marker = &block.text[field.marker.clone()];
            match marker {
                "@param" | "@returns" => {
                    let label = if marker == "@returns" {
                        "Returns".to_owned()
                    } else {
                        field
                            .slot
                            .as_ref()
                            .map(|slot| block.text[slot.clone()].to_owned())
                            .unwrap_or_default()
                    };
                    result.parameters.push((
                        label,
                        comment_view(block, &field.body, &references, block_math, false)?,
                    ));
                }
                "@see" => {
                    let mut entry = String::new();
                    if let Some(slot) = &field.slot {
                        entry.push_str(&comment_view(
                            block,
                            std::slice::from_ref(slot),
                            &references,
                            block_math,
                            true,
                        )?);
                    }
                    let body = comment_view(block, &field.body, &references, block_math, true)?;
                    if !entry.is_empty() && !body.is_empty() {
                        entry.push(' ');
                    }
                    entry.push_str(&body);
                    result.see.push(entry);
                }
                _ => {}
            }
        }
    }
    Ok((result, resolved))
}

fn reference_wrapper(reference: &DocReferenceResolution) -> (String, String) {
    match &reference.outcome {
        DocLinkOutcome::Linked { href }
            if reference.occurrence.classification != DocReferenceClassification::External
                || accepted_url(href) =>
        {
            (
                format!("<a href=\"{}\">", escape(href, false)),
                "</a>".to_owned(),
            )
        }
        DocLinkOutcome::Incomplete => (
            "<span class=\"mizar-unavailable\">".to_owned(),
            " (unavailable)</span>".to_owned(),
        ),
        _ => (String::new(), String::new()),
    }
}

fn comment_view(
    block: &MarkdownBlock,
    selected: &[Range<usize>],
    references: &[(&DocReferenceResolution, &Option<usize>)],
    math: &[String],
    phrasing: bool,
) -> Result<String, DocBuildError> {
    let refuse = || DocBuildError::Binding("documentation comment projection mismatch");
    let overlaps = |range: &Range<usize>| {
        selected
            .iter()
            .any(|part| part.start < range.end && range.start < part.end)
    };
    let mut html = String::new();
    // Original event nesting supplies balanced clipped wrappers, including tight lists.
    let mut stack: Vec<(String, String, bool)> = Vec::new();
    let mut emitted_math = vec![false; math.len()];
    let mut emitted_see = Vec::new();
    let mut skip_image = 0;
    for (index, (event, range)) in block.events.iter().enumerate() {
        if skip_image > 0 {
            match event {
                Event::Start(_) => skip_image += 1,
                Event::End(_) => skip_image -= 1,
                _ => {}
            }
            continue;
        }
        if let Event::End(_) = event {
            let (_, close, _) = stack.pop().ok_or_else(refuse)?;
            html.push_str(&close);
            continue;
        }
        let inside_math = block
            .math
            .iter()
            .any(|math| math.range.start <= range.start && range.end <= math.range.end);
        if let Event::Start(tag) = event {
            let active = overlaps(range) && !inside_math;
            let reference = references
                .iter()
                .find(|(_, event)| **event == Some(index))
                .map(|(reference, _)| *reference);
            if let Tag::Image { .. } = tag {
                let opaque_slot = references.iter().find(|(reference, _)| {
                    reference.occurrence.form == DocReferenceForm::See
                        && reference.occurrence.range.start <= range.start
                        && range.end <= reference.occurrence.range.end
                });
                let image_url = reference.and_then(|reference| match &reference.outcome {
                    DocLinkOutcome::Linked { href }
                        if reference.occurrence.classification
                            != DocReferenceClassification::External
                            || accepted_url(href) =>
                    {
                        Some(href)
                    }
                    _ => None,
                });
                if opaque_slot.is_some() || image_url.is_some() {
                    if active {
                        if let Some((reference, _)) = opaque_slot {
                            let occurrence = &reference.occurrence;
                            if !emitted_see.contains(&occurrence.range) {
                                emitted_see.push(occurrence.range.clone());
                                let (open, close) = reference_wrapper(reference);
                                html.push_str(&open);
                                html.push_str(&escape(&block.text[occurrence.range.clone()], true));
                                html.push_str(&close);
                            }
                        } else if let Some(href) = image_url {
                            let mut label = String::new();
                            let mut depth = 1;
                            for (event, _) in &block.events[index + 1..] {
                                match event {
                                    Event::Start(_) => depth += 1,
                                    Event::End(_) => depth -= 1,
                                    Event::Text(text)
                                    | Event::Code(text)
                                    | Event::InlineHtml(text) => label.push_str(text),
                                    Event::SoftBreak | Event::HardBreak => label.push(' '),
                                    _ => {}
                                }
                                if depth == 0 {
                                    break;
                                }
                            }
                            write!(
                                html,
                                "<img src=\"{}\" alt=\"{}\">",
                                escape(href, false),
                                escape(&label, true)
                            )
                            .expect("String write");
                            // Alt remains the original flattened label. Opaque inline math
                            // needs an actual element, placed immediately after the image.
                            for (ordinal, candidate) in block.math.iter().enumerate() {
                                if range.start <= candidate.range.start
                                    && candidate.range.end <= range.end
                                    && overlaps(&candidate.range)
                                    && !emitted_math[ordinal]
                                {
                                    html.push_str(&math[ordinal]);
                                    emitted_math[ordinal] = true;
                                }
                            }
                        }
                    }
                    skip_image = 1;
                    continue;
                }
                // Rejected/unlinked images retain their original inline label events,
                // including formatting and opaque math, without an image load.
            }
            let phrasing_wrapper = matches!(
                tag,
                Tag::Paragraph
                    | Tag::Heading { .. }
                    | Tag::Emphasis
                    | Tag::Strong
                    | Tag::Link { .. }
                    | Tag::Image { .. }
            );
            let (open, close) = if !active {
                (String::new(), String::new())
            } else {
                match tag {
                    Tag::Emphasis => ("<em>".into(), "</em>".into()),
                    Tag::Strong => ("<strong>".into(), "</strong>".into()),
                    Tag::Link { .. } | Tag::Image { .. } => {
                        reference.map(reference_wrapper).unwrap_or_default()
                    }
                    _ if phrasing => (String::new(), String::new()),
                    Tag::Paragraph => ("<p>".into(), "</p>\n".into()),
                    Tag::Heading { level, .. } => (format!("<{level}>"), format!("</{level}>\n")),
                    Tag::BlockQuote(_) => ("<blockquote>\n".into(), "</blockquote>\n".into()),
                    Tag::List(Some(start)) => {
                        (format!("<ol start=\"{start}\">\n"), "</ol>\n".into())
                    }
                    Tag::List(None) => ("<ul>\n".into(), "</ul>\n".into()),
                    Tag::Item => ("<li>".into(), "</li>\n".into()),
                    Tag::CodeBlock(_) => ("<pre><code>".into(), "</code></pre>\n".into()),
                    Tag::HtmlBlock => (String::new(), String::new()),
                    _ => return Err(refuse()),
                }
            };
            html.push_str(&open);
            stack.push((open, close, phrasing_wrapper));
            continue;
        }
        if !overlaps(range) {
            continue;
        }
        let mut overlays: Vec<(Range<usize>, String, bool)> = block
            .math
            .iter()
            .enumerate()
            .filter(|(_, math)| {
                overlaps(&math.range)
                    && math.range.start < range.end
                    && range.start < math.range.end
            })
            .map(|(ordinal, candidate)| {
                let fragment = if emitted_math[ordinal] {
                    String::new()
                } else {
                    emitted_math[ordinal] = true;
                    math[ordinal].clone()
                };
                (candidate.range.clone(), fragment, candidate.display)
            })
            .collect();
        for (reference, _) in references {
            let occurrence = &reference.occurrence;
            if occurrence.form == DocReferenceForm::See
                && occurrence.range.start < range.end
                && range.start < occurrence.range.end
                && overlaps(&occurrence.range)
            {
                let fragment = if emitted_see.contains(&occurrence.range) {
                    String::new()
                } else {
                    emitted_see.push(occurrence.range.clone());
                    let (open, close) = reference_wrapper(reference);
                    format!(
                        "{open}{}{close}",
                        escape(&block.text[occurrence.range.clone()], true)
                    )
                };
                overlays.push((occurrence.range.clone(), fragment, false));
            }
        }
        overlays.sort_by_key(|(range, _, _)| range.start);
        let text = match event {
            Event::Text(text) | Event::Code(text) | Event::Html(text) | Event::InlineHtml(text) => {
                text.as_ref()
            }
            Event::SoftBreak => "\n",
            Event::HardBreak => "",
            Event::Rule => "",
            _ => return Err(refuse()),
        };
        let code = matches!(event, Event::Code(_));
        let reference = references
            .iter()
            .find(|(_, event)| **event == Some(index))
            .map(|(reference, _)| *reference);
        let (open, close) = if code && overlays.is_empty() {
            reference.map(reference_wrapper).unwrap_or_default()
        } else {
            (String::new(), String::new())
        };
        html.push_str(&open);
        let code_wrapped = code && overlays.is_empty();
        if code_wrapped {
            html.push_str("<code>");
        }
        let mut cursor = range.start;
        for (overlay, fragment, display) in overlays.into_iter().chain(std::iter::once((
            range.end..range.end,
            String::new(),
            false,
        ))) {
            let end = overlay.start.min(range.end);
            for part in selected {
                let start = cursor.max(part.start);
                let stop = end.min(part.end);
                if start < stop {
                    let visible = if start == range.start && stop == range.end {
                        text.to_owned()
                    } else if code {
                        // Project the genuine code payload through CommonMark's
                        // delimiter/newline/edge-space transformation, then verify
                        // it against the authoritative original event text.
                        let source = &block.text[range.clone()];
                        let delimiter = source.bytes().take_while(|byte| *byte == b'`').count();
                        let end = source.len().checked_sub(delimiter).ok_or_else(refuse)?;
                        let payload = source.get(delimiter..end).ok_or_else(refuse)?;
                        let mut characters = payload.char_indices().peekable();
                        let mut mapped = Vec::new();
                        while let Some((offset, character)) = characters.next() {
                            let mut length = character.len_utf8();
                            if character == '\r'
                                && characters.peek().is_some_and(|(_, next)| *next == '\n')
                            {
                                characters.next();
                                length += 1;
                            }
                            let position = range.start + delimiter + offset;
                            mapped.push((
                                position..position + length,
                                if matches!(character, '\r' | '\n') {
                                    ' '
                                } else {
                                    character
                                },
                            ));
                        }
                        // Doc8 already removed container prefixes from these exact
                        // paragraph segments; keep that original coordinate handoff.
                        mapped.retain(|(source, _)| {
                            block.paragraphs.iter().any(|paragraph| {
                                paragraph.segments.iter().any(|segment| {
                                    segment.start <= source.start && source.end <= segment.end
                                })
                            })
                        });
                        if mapped
                            .first()
                            .is_some_and(|(_, character)| *character == ' ')
                            && mapped
                                .last()
                                .is_some_and(|(_, character)| *character == ' ')
                            && mapped.iter().any(|(_, character)| *character != ' ')
                        {
                            mapped.pop();
                            mapped.remove(0);
                        }
                        if mapped
                            .iter()
                            .map(|(_, character)| *character)
                            .collect::<String>()
                            != text
                        {
                            return Err(refuse());
                        }
                        mapped
                            .into_iter()
                            .filter(|(source, _)| source.start < stop && start < source.end)
                            .map(|(_, character)| character)
                            .collect()
                    } else {
                        let prefix = &block.text[range.start..start];
                        let suffix = &block.text[stop..range.end];
                        text.strip_prefix(prefix)
                            .and_then(|text| text.strip_suffix(suffix))
                            .ok_or_else(refuse)?
                            .to_owned()
                    };
                    html.push_str(&escape(&visible, true));
                }
            }
            if !fragment.is_empty() {
                let suspend = display.then(|| {
                    stack
                        .iter()
                        .position(|(open, _, phrasing_wrapper)| {
                            *phrasing_wrapper && !open.is_empty()
                        })
                        .unwrap_or(stack.len())
                });
                if let Some(start) = suspend {
                    for (_, close, _) in stack[start..].iter().rev() {
                        html.push_str(close);
                    }
                }
                html.push_str(&fragment);
                if let Some(start) = suspend {
                    for (open, _, _) in &stack[start..] {
                        html.push_str(open);
                    }
                }
            }
            cursor = cursor.max(overlay.end);
        }
        if code_wrapped {
            html.push_str("</code>");
        }
        html.push_str(&close);
        if !inside_math && matches!(event, Event::HardBreak) {
            html.push_str("<br>\n");
        }
        if !inside_math && matches!(event, Event::Rule) && !phrasing {
            html.push_str("<hr>\n");
        }
    }
    if !stack.is_empty() {
        return Err(refuse());
    }
    Ok(html)
}

/// Emits genuine External destinations and escaped raw HTML after resolver binding.
pub fn url_fragments(
    parsed: &ParsedComments<'_, '_>,
    inputs: &AuthenticatedDocImports,
    direct_by: &AuthenticatedDocDirectBy,
    allocations: &ValidatedDocAllocations,
    specification_version: &str,
    classifications: &[Vec<DocReferenceClassification>],
) -> Result<(Vec<String>, ResolvedDocLinks), DocBuildError> {
    let refuse = || DocBuildError::Binding("documentation URL destination binding mismatch");
    if !parsed.available() || classifications.len() != parsed.blocks.len() {
        return Err(refuse());
    }
    let original = parse_comments(parsed.attachments, &[]);
    if parsed.blocks.len() != original.blocks.len()
        || parsed
            .blocks
            .iter()
            .zip(&original.blocks)
            .any(|(block, original)| {
                block.fallback != original.fallback
                    || block.text != original.text
                    || block.events != original.events
                    || block.destinations != original.destinations
                    || !block
                        .math
                        .iter()
                        .map(|math| (&math.range, &math.content, math.display))
                        .eq(original
                            .math
                            .iter()
                            .map(|math| (&math.range, &math.content, math.display)))
                    || block
                        .source_map
                        .windows(2)
                        .any(|pair| pair[0].0.end > pair[1].0.start)
                    || block.source_map.iter().any(|(logical, loaded)| {
                        logical.start >= logical.end
                            || !original.source_map.iter().any(|(expected, source)| {
                                expected.start <= logical.start
                                    && logical.end <= expected.end
                                    && loaded.start == source.start + logical.start - expected.start
                                    && loaded.end == source.start + logical.end - expected.start
                            })
                    })
            })
    {
        return Err(refuse());
    }
    let mut occurrences = Vec::new();
    for (block_ordinal, (block, classes)) in parsed.blocks.iter().zip(classifications).enumerate() {
        if classes.len() != block.destinations.len() {
            return Err(refuse());
        }
        for (ordinal, ((_, range), classification)) in
            block.destinations.iter().zip(classes).enumerate()
        {
            occurrences.push(ClassifiedDocOccurrence {
                block: block_ordinal,
                range: range.clone(),
                destination_ranges: vec![range.clone()],
                form: DocReferenceForm::Explicit,
                interpreted: Some(
                    block
                        .interpreted_destination(ordinal)
                        .ok_or_else(refuse)?
                        .into_owned(),
                ),
                classification: *classification,
            });
        }
    }
    let mut resolved = resolve_doc_links(
        parsed,
        inputs,
        direct_by,
        allocations,
        specification_version,
        &occurrences,
    )?;
    let mut fragments = Vec::new();
    for (block_ordinal, block) in parsed.blocks.iter().enumerate() {
        if block.fallback {
            continue;
        }
        let mut destinations = block.destinations.iter().enumerate().peekable();
        let mut label_end = 0;
        for (index, (event, range)) in block.events.iter().enumerate() {
            if destinations
                .peek()
                .is_some_and(|(_, (event_index, _))| *event_index == index)
            {
                let (ordinal, (_, destination)) =
                    destinations.next().expect("matching destination");
                if classifications[block_ordinal][ordinal] != DocReferenceClassification::External {
                    continue;
                }
                let Event::Start(tag @ (Tag::Link { .. } | Tag::Image { .. })) = event else {
                    return Err(refuse());
                };
                let image = matches!(tag, Tag::Image { .. });
                let destination_value =
                    block.interpreted_destination(ordinal).ok_or_else(refuse)?;
                let dest_url = destination_value.as_ref();
                let mut label = String::new();
                let mut depth = 1;
                for (offset, (event, _)) in block.events[index + 1..].iter().enumerate() {
                    match event {
                        Event::Start(_) => depth += 1,
                        Event::End(_) => depth -= 1,
                        Event::Text(text) | Event::Code(text) | Event::InlineHtml(text) => {
                            label.push_str(text)
                        }
                        Event::SoftBreak | Event::HardBreak => label.push(' '),
                        _ => {}
                    }
                    if depth == 0 {
                        label_end = label_end.max(index + offset + 2);
                        break;
                    }
                }
                let label = escape(&label, true);
                if accepted_url(dest_url) {
                    let url = escape(dest_url, false);
                    fragments.push(if image {
                        format!("<img src=\"{url}\" alt=\"{label}\">")
                    } else {
                        format!("<a href=\"{url}\">{label}</a>")
                    });
                } else {
                    fragments.push(label);
                    resolved.warnings.push(url_draft(
                        parsed,
                        block_ordinal,
                        ordinal,
                        image,
                        destination,
                        dest_url,
                    ));
                }
            } else if let Event::Html(text) | Event::InlineHtml(text) = event
                && index >= label_end
                && !block.math.iter().any(|math| {
                    math.display && math.range.start < range.end && range.start < math.range.end
                })
            {
                fragments.push(escape(text, true));
            }
        }
    }
    Ok((fragments, resolved))
}

fn accepted_url(url: &str) -> bool {
    if url
        .chars()
        .any(|ch| ch <= '\u{1f}' || ch == '\u{7f}' || ch == '\\')
    {
        return false;
    }
    let checked = url.trim_matches(' ');
    let Some(colon) = checked.find(':') else {
        return true;
    };
    if checked
        .find(['/', '?', '#'])
        .is_some_and(|delimiter| delimiter < colon)
    {
        return true;
    }
    let scheme = &checked[..colon];
    scheme
        .as_bytes()
        .first()
        .is_some_and(u8::is_ascii_alphabetic)
        && scheme
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'.' | b'-'))
        && ["http", "https", "mailto"]
            .iter()
            .any(|allowed| scheme.eq_ignore_ascii_case(allowed))
}

fn url_draft(
    parsed: &ParsedComments<'_, '_>,
    block_ordinal: usize,
    ordinal: usize,
    image: bool,
    range: &std::ops::Range<usize>,
    interpreted: &str,
) -> DiagnosticDraft {
    let attachments = parsed.attachments;
    let raw = &attachments.blocks[block_ordinal];
    let block = &parsed.blocks[block_ordinal];
    let value = |text: &str| Value::String(text.to_owned());
    let mut details = DiagnosticDetails::new();
    details
        .insert(
            "documentation.occurrence",
            occurrence(attachments, block_ordinal, raw, 415, Some(range)),
        )
        .expect("adopted documentation occurrence key");
    details
        .insert(
            "documentation.render.url",
            Value::List(vec![
                value(if image { "image" } else { "link" }),
                value(&ordinal.to_string()),
                value(&block.text[range.clone()]),
                value(interpreted),
            ]),
        )
        .expect("adopted URL detail key");
    let mut spans = Vec::new();
    if let Some(source) = raw.source_range {
        for (logical, loaded) in &block.source_map {
            let start = logical.start.max(range.start);
            let end = logical.end.min(range.end);
            if start < end {
                let span = SourceRange {
                    source_id: source.source_id,
                    start: loaded.start + start - logical.start,
                    end: loaded.start + end - logical.start,
                };
                spans.push(span);
            }
        }
    }
    let module = attachments.module;
    let primary_location = if !spans.is_empty() {
        let span = spans.remove(0);
        DiagnosticPrimaryLocation::Span(
            DiagnosticSpan::primary(span, None).expect("nonempty mapped destination"),
        )
    } else {
        DiagnosticPrimaryLocation::Documentation {
            publication_hash: attachments.plan.manifest.artifact_hash,
            package_id: module.package_id.clone(),
            package_version: module.package_version.clone(),
            lockfile_identity: module.lockfile_identity.clone(),
            module_path: module.module_path.clone(),
            language_edition: module.language_edition.clone(),
            block_ordinal: block_ordinal as u64,
        }
    };
    let code =
        DiagnosticCode::from_parts(DiagnosticSeverity::Warning, 415).expect("allocated URL code");
    let descriptor = DiagnosticRegistry::builtin()
        .lookup(code)
        .expect("adopted URL descriptor");
    DiagnosticDraft::new(DiagnosticDraftInput {
        source_snapshot: attachments.plan.snapshot,
        code,
        phase: PipelinePhase::Documentation,
        category: FailureCategory::DocumentationWarning,
        stable_detail_key: descriptor.meaning_key.to_owned(),
        message: descriptor.summary.to_owned(),
        primary_location,
        secondary_spans: spans
            .into_iter()
            .map(|span| DiagnosticSpan::secondary(span, None).expect("nonempty mapped destination"))
            .collect(),
        notes: Vec::new(),
        details,
        fixes: Vec::new(),
        explanation: None,
    })
    .expect("bound URL diagnostic draft")
}

fn escape(text: &str, visible_controls: bool) -> String {
    let mut html = String::new();
    for ch in text.chars() {
        match ch {
            '&' => html.push_str("&amp;"),
            '<' => html.push_str("&lt;"),
            '>' => html.push_str("&gt;"),
            '"' => html.push_str("&quot;"),
            '\'' => html.push_str("&#39;"),
            ch if visible_controls && ch.is_control() && ch != '\n' && ch != '\t' => {
                write!(html, "\\u{{{:x}}}", u32::from(ch)).expect("writing to String cannot fail");
            }
            ch => html.push(ch),
        }
    }
    html
}

/// Emits source-ordered fragments; provenance remains in `parsed` at each ordinal.
pub fn opaque_math_fragments(
    parsed: &ParsedComments<'_, '_>,
) -> Result<Vec<String>, DocBuildError> {
    let refuse = || DocBuildError::Binding("opaque math source binding mismatch");
    if !parsed.available() || parsed.blocks.len() != parsed.attachments.blocks.len() {
        return Err(refuse());
    }
    let mut fragments = Vec::new();
    for (block_ordinal, block) in parsed.blocks.iter().enumerate() {
        let mut cursor = 0;
        for (occurrence, math) in block.math.iter().enumerate() {
            if math.range.start < cursor
                || math.range.start >= math.range.end
                || block.text.get(math.range.clone()).is_none()
                || block.fallback
            {
                return Err(refuse());
            }
            cursor = math.range.end;
            let mut payload = String::new();
            let mut end = math.range.start;
            for segment in &math.content {
                if segment.start < end || segment.end > math.range.end {
                    return Err(refuse());
                }
                payload.push_str(block.text.get(segment.clone()).ok_or_else(refuse)?);
                end = segment.end;
            }
            let tag = if math.display { "div" } else { "span" };
            let mut html = format!(
                "<{tag} class=\"mizar-math\" data-mizar-block=\"{block_ordinal}\" data-mizar-occurrence=\"{occurrence}\" data-mizar-display=\"{}\" data-mizar-tex=\"",
                math.display
            );
            for byte in payload.as_bytes() {
                write!(html, "{byte:02x}").expect("writing to String cannot fail");
            }
            html.push_str("\"><span role=\"status\">Mathematics pending</span><code>");
            html.push_str(&escape(&payload, true));
            writeln!(html, "</code></{tag}>").expect("writing to String cannot fail");
            fragments.push(html);
        }
    }
    Ok(fragments)
}

/// Refuses incomplete, duplicated, extra or changed local asset/configuration bytes.
pub fn validate_math_assets(assets: &[(&str, &[u8])]) -> Result<(), DocBuildError> {
    let expected = crate::math::bundled_math_assets();
    if assets.len() != expected.len()
        || expected.iter().any(|(path, bytes)| {
            let mut found = assets.iter().filter(|(candidate, _)| candidate == path);
            !found.next().is_some_and(|(_, supplied)| supplied == bytes) || found.next().is_some()
        })
    {
        return Err(DocBuildError::Binding("opaque math local assets mismatch"));
    }
    Ok(())
}

/// Fixed local search/style assets and their immutable integration manifest.
pub fn bundled_search_assets() -> &'static [(&'static str, &'static [u8])] {
    &[
        ("assets/style.css", include_bytes!("../assets/style.css")),
        ("assets/search.js", include_bytes!("../assets/search.js")),
        (
            "assets/search-manifest.json",
            include_bytes!("../assets/search-manifest.json"),
        ),
    ]
}

/// Refuses missing, extra, duplicated or changed search/style assets and manifest.
pub fn validate_search_assets(assets: &[(&str, &[u8])]) -> Result<(), DocBuildError> {
    let expected = bundled_search_assets();
    if assets.len() != expected.len()
        || expected.iter().any(|(path, bytes)| {
            let mut found = assets.iter().filter(|(candidate, _)| candidate == path);
            !found.next().is_some_and(|(_, supplied)| supplied == bytes) || found.next().is_some()
        })
    {
        return Err(DocBuildError::Binding("search/style local assets mismatch"));
    }
    Ok(())
}

#[cfg(test)]
mod source_tests {
    use super::*;

    #[test]
    fn source_preview_distinguishes_markdown_links_at_original_offsets() {
        use mizar_driver::cli::{CliInvocation, run_source_doc};
        use std::fs;

        let root = std::env::temp_dir().join(format!("mizar-doc-ford-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::create_dir(root.join("src")).unwrap();
        fs::write(root.join("src/lib.rs"), "").unwrap();
        fs::write(
            root.join("Cargo.toml"),
            "[package]\nname='rivers'\nversion='1.0.0'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n",
        )
        .unwrap();
        fs::write(
            root.join("Cargo.lock"),
            "version = 4\n[[package]]\nname='rivers'\nversion='1.0.0'\n",
        )
        .unwrap();
        fs::write(
            root.join("src/river.miz"),
            "\u{feff}public theorem Brook: 0 = 0;\r\n\
             ::: Brook `[ford](Brook)`\r\n\
             ::: λ [ford](Brook) [dry](Missing)\r\n\
             public theorem Crossing: 0 = 0;\r\n",
        )
        .unwrap();
        let invocation = CliInvocation::parse([
            "doc",
            "--locked",
            "--offline",
            "--workspace",
            root.to_str().unwrap(),
        ])
        .unwrap();
        let index = run_source_doc(&invocation, |package, graphs| {
            let graph = &graphs[0];
            let witness = graph.source_comments(graph.entry()).unwrap();
            let (arena, _) = graph.source(graph.entry()).unwrap();
            let source = arena.source_context().unwrap();
            let map = source.loading_map.as_ref().unwrap();
            let block = MarkdownBlock::from_source_lines(witness.comments());
            assert!(!block.fallback);
            let original = |range: &Range<usize>| {
                let (logical, loaded) = block
                    .source_map
                    .iter()
                    .find(|(span, _)| span.start <= range.start && range.end <= span.end)
                    .unwrap();
                let start = loaded.start + (range.start - logical.start);
                let loaded = TextRange::new(start, start + range.len());
                let projected = map
                    .original_range_for_loaded(source.source_id, loaded)
                    .unwrap();
                assert_eq!(
                    projected.kind,
                    mizar_session::LoadedToOriginalRangeKind::Exact
                );
                let TextRange { start, end } = projected.original;
                &witness.original_text()[start..end]
            };
            assert!(block.events.iter().any(|(event, range)| {
                matches!(event, Event::Text(_)) && original(range) == "Brook "
            }));
            assert!(block.events.iter().any(|(event, range)| {
                matches!(event, Event::Code(_)) && original(range) == "`[ford](Brook)`"
            }));
            let links = block
                .destinations
                .iter()
                .map(|(index, destination)| {
                    let (event, range) = &block.events[*index];
                    assert!(matches!(event, Event::Start(Tag::Link { .. })));
                    // The first line contains the same spelling inside code.
                    assert!(block.source_map[1].0.contains(&range.start));
                    assert!(range.start <= destination.start && destination.end <= range.end);
                    (original(range), original(destination))
                })
                .collect::<Vec<_>>();
            assert_eq!(
                links,
                [("[ford](Brook)", "Brook"), ("[dry](Missing)", "Missing")]
            );
            source_documentation(package, graphs)
        })
        .unwrap();
        let page = fs::read_to_string(index).unwrap();
        fs::remove_dir_all(root).unwrap();
        assert!(page.contains(
            "<blockquote><p>Brook <code>[ford](Brook)</code>\nλ <a href=\"../src/river.miz\">ford</a> dry</p>\n</blockquote>"
        ));
    }

    #[test]
    fn index_links_distinguish_same_named_declarations_by_owner() {
        use mizar_driver::cli::{CliInvocation, run_source_doc};
        use std::fs;

        let root = std::env::temp_dir().join(format!("mizar-doc-owners-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::create_dir(root.join("src")).unwrap();
        fs::write(root.join("src/lib.rs"), "").unwrap();
        fs::write(
            root.join("Cargo.toml"),
            "[package]\nname='ranges'\nversion='1.0.0'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n",
        )
        .unwrap();
        fs::write(
            root.join("Cargo.lock"),
            "version = 4\n[[package]]\nname='ranges'\nversion='1.0.0'\n",
        )
        .unwrap();
        for module in ["ridge", "ridge'"] {
            fs::write(
                root.join(format!("src/{module}.miz")),
                "private theorem Hidden: 1 = 1 proof thus 1 = 1; end;\n\
                 public theorem Peak: 1 = 1 proof thus 1 = 1 by Hidden; end;",
            )
            .unwrap();
        }
        fs::write(
            root.join("src/valley.miz"),
            "public theorem Brook: 1 = 1 proof thus 1 = 1; end;",
        )
        .unwrap();
        let invocation = CliInvocation::parse([
            "doc",
            "--locked",
            "--offline",
            "--workspace",
            root.to_str().unwrap(),
        ])
        .unwrap();
        let path = run_source_doc(&invocation, source_documentation).unwrap();
        let page = fs::read_to_string(path).unwrap();
        fs::remove_dir_all(&root).unwrap();
        assert!(!page.contains("Hidden") && !page.contains(root.to_str().unwrap()));
        let (_, index) = page.split_once("<h2>Declaration index</h2>").unwrap();
        let (index, body) = index.split_once("</ul>").unwrap();
        assert_eq!(index.matches("aria-label=").count(), 2);
        assert_eq!(index.matches(">Brook</a>").count(), 1);
        assert_eq!(index.matches(">Peak</a>").count(), 2);
        let mut targets = BTreeSet::new();
        for module in ["ridge", "ridge&#39;"] {
            let label = format!("<a aria-label=\"Peak · ranges 1.0.0 · {module}\"");
            let (_, rest) = index.split_once(&label).unwrap();
            let (link, _) = rest.split_once("\">Peak</a>").unwrap();
            let (_, target) = link.split_once("href=\"#").unwrap();
            assert!(targets.insert(target));
            let id = format!("<div id=\"{target}\">");
            assert_eq!(page.matches(&id).count(), 1);
            let (_, rest) = body.split_once(&id).unwrap();
            let (detail, _) = rest.split_once("</div>").unwrap();
            assert!(detail.contains(&format!("Source: src/{module}.miz:2")));
        }
    }

    #[test]
    fn opaque_display_suppresses_only_enclosed_breaks_and_rules() {
        let prefix = "a  \nb\n\n***\n\n";
        let payload = "x  \ny\n***\n";
        let text = format!("{prefix}$$\n{payload}$$");
        let mut offset = prefix.len() + "$$\n".len();
        let block = MarkdownBlock {
            events: pulldown_cmark::Parser::new(&text)
                .into_offset_iter()
                .map(|(event, range)| (event.into_static(), range))
                .collect(),
            math: vec![crate::markdown::MathRange {
                range: prefix.len()..text.len(),
                content: payload
                    .split_inclusive('\n')
                    .map(|line| {
                        let start = offset;
                        offset += line.len();
                        start..offset
                    })
                    .collect(),
                display: true,
            }],
            text,
            ..MarkdownBlock::default()
        };
        let selected = 0..block.text.len();
        let math = ["<div>opaque</div>".to_owned()];
        assert_eq!(
            comment_view(&block, std::slice::from_ref(&selected), &[], &math, false).unwrap(),
            "<p>a<br>\nb</p>\n<hr>\n<div>opaque</div>"
        );
    }

    #[test]
    fn package_modules_lower_escaping_preserves_unreachable_authored_bytes() {
        assert_eq!(
            escape("é&<>\"'{MODULES}\r\n", false),
            "é&amp;&lt;&gt;&quot;&#39;{MODULES}\r\n"
        );
        assert_eq!(
            relative_source_href("nested/page.html", "~c3~a9~25~23/index.html", None),
            "../~c3~a9~25~23/index.html"
        );
    }

    #[test]
    fn nested_source_hrefs_encode_original_components_once() {
        assert_eq!(
            relative_source_href(
                "深/nested/item.html",
                "sources/非%#&\"'.miz.html",
                Some("L2")
            ),
            "../../sources/%E9%9D%9E%25%23%26%22%27.miz.html#L2"
        );
    }

    #[test]
    fn partial_source_links_keep_order_repeats_points_and_no_end_links() {
        let segments = [
            TextRange { start: 2, end: 5 },
            TextRange { start: 0, end: 1 },
            TextRange { start: 2, end: 2 },
            TextRange { start: 5, end: 5 },
        ];
        assert_eq!(
            source_slot(
                "a\nβ\n",
                &segments,
                DocImportCoverage::Incomplete,
                "items/x.html",
                "sources/a.html"
            )
            .unwrap(),
            "<p class=\"mizar-source\">Source: <a href=\"../sources/a.html#L2\">line 2</a>; <a href=\"../sources/a.html#L1\">line 1</a>; <a href=\"../sources/a.html#L2\">line 2</a>; <a href=\"../sources/a.html#L3\">line 3</a> <span class=\"mizar-source-mapping\">incomplete mapping</span></p>\n"
        );
        assert!(
            source_slot(
                "β",
                &[TextRange { start: 1, end: 1 }],
                DocImportCoverage::Complete,
                "x.html",
                "sources/a.html"
            )
            .is_err()
        );
    }

    #[test]
    fn empty_mapping_never_invents_a_line() {
        for coverage in [
            DocImportCoverage::Complete,
            DocImportCoverage::Incomplete,
            DocImportCoverage::Unavailable,
        ] {
            assert_eq!(
                source_slot("", &[], coverage, "x.html", "sources/a.html").unwrap(),
                "<p class=\"mizar-source-unavailable\">Source location unavailable</p>\n"
            );
        }
    }
}
