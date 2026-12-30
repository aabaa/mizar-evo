//! Locked source interfaces and the references owned by one importing module.

use super::*;
use crate::env::{NamespacePath, SymbolEntry, SymbolEnv, SymbolKind, Visibility};
use crate::names::{
    BuiltinNameProjection, NameReferenceCandidate, NameSymbolProjection, SymbolNameResolver,
};
use crate::resolved_ast::{
    BuiltinId, NameRefTable, NameResolution, ReferenceSite, ResolvedNode, ResolvedNodeId as Id,
    SemanticOrigin, SurfaceResolvedArena, SymbolId,
};
use mizar_artifact::module_summary::SourceRangeSummary;
use mizar_build::planner::{
    CargoPackage, CargoPackageKey, default_runtime_hash, read_cargo_workspace,
};
use mizar_syntax::SurfaceNodeKind as K;

#[derive(Debug)]
struct ModuleSource {
    arena: SurfaceResolvedArena,
    comments: Option<mizar_frontend::orchestration::CommentMetadata>,
    manifest: Option<Hash>,
    symbols: SymbolEnv,
    declarations: BTreeMap<SymbolId, Id>,
    parents: ScopeEdges,
}

// One incoming edge per resolved node except the root. Never index a
// caller-supplied site without checking that it belongs to the arena.
struct ScopeEdges(Vec<Option<ScopeEdge>>);

#[derive(Clone, Copy)]
struct ScopeEdge {
    child: Id,
    parent: Id,
    previous_binding: Option<Id>,
}

impl ScopeEdges {
    fn edge(&self, child: Id) -> Option<&ScopeEdge> {
        self.0.get(child.index())?.as_ref()
    }

    fn get(&self, child: &Id) -> Option<&Id> {
        self.edge(*child).map(|edge| &edge.parent)
    }
}

impl std::ops::Index<&Id> for ScopeEdges {
    type Output = Id;

    fn index(&self, child: &Id) -> &Id {
        self.get(child).expect("validated structural parent")
    }
}

// Keep the structural parent map's existing debug representation.
impl std::fmt::Debug for ScopeEdges {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_map()
            .entries(self.0.iter().flatten().map(|e| (e.child, e.parent)))
            .finish()
    }
}

fn binding_segments<'a>(id: &'a Id, node: &'a ResolvedNode) -> &'a [Id] {
    match node.kind() {
        K::QuantifierVariableSegment | K::VariableBinding | K::ReserveSegment => {
            std::slice::from_ref(id)
        }
        K::DefinitionParameter
        | K::ConsiderStatement
        | K::GivenStatement
        | K::LetStatement
        | K::ReserveItem
        | K::VariableDeclaration => node.children(),
        _ => &[],
    }
}

/// One locked CLI selection. Only Build can supply the package identities.
pub struct LockedWorkspace {
    packages: BTreeMap<CargoPackageKey, CargoPackage>,
    members: BTreeMap<CargoPackageKey, Hash>,
}

impl LockedWorkspace {
    pub fn read(
        workspace: &mizar_session::WorkspaceRoot,
        name: Option<&str>,
    ) -> Result<Self, String> {
        let packages = read_cargo_workspace(
            workspace,
            &env!("CARGO_PKG_VERSION")
                .parse()
                .map_err(|_| "intake.version")?,
        )?;
        let mut members = BTreeMap::new();
        for (key, package) in &packages {
            if package.workspace_member && name.is_none_or(|n| n == key.name) {
                let hash =
                    default_runtime_hash(&package.root, None).ok_or("missing member inputs")?;
                members.insert(key.clone(), hash);
            }
        }
        Ok(Self { packages, members })
    }

    pub fn packages(&self) -> &BTreeMap<CargoPackageKey, CargoPackage> {
        &self.packages
    }

    pub fn members(&self) -> impl Iterator<Item = (&CargoPackageKey, &CargoPackage, Hash)> {
        self.members.iter().map(|(k, h)| (k, &self.packages[k], *h))
    }

    /// Complete source-only theorem and lemma index for the locked selection.
    /// The key is the original declaration, even across forwarding and renames.
    /// Ranges use the supplied Session capture, never graph-local source ids.
    pub fn theorem_references(
        &self,
        snapshot: mizar_session::BuildSnapshotId,
        ids: &dyn mizar_session::SessionIdAllocator,
        sources: &[(mizar_session::LoadedSource, mizar_session::SourceInput)],
    ) -> Option<BTreeMap<SymbolId, (SourceRange, Vec<SourceRange>)>> {
        let mut captured = BTreeMap::new();
        for (source, _) in sources {
            let module = ModuleId::new(source.package_id.clone(), source.module_path.clone());
            if captured.insert(module, source).is_some() {
                return None;
            }
        }
        let mut pending = BTreeSet::new();
        for package in self.packages.values() {
            for file in &package.files {
                let path = file
                    .source_relative_path
                    .strip_suffix(".miz")?
                    .replace('/', ".");
                let module = ModuleId::new(package.package_id.clone(), ModulePath::new(path));
                if captured.get(&module)?.normalized_path.as_str() != file.normalized_path
                    || !pending.insert(module)
                {
                    return None;
                }
            }
        }
        if pending.len() != sources.len() {
            return None;
        }
        let mut declarations = BTreeMap::new();
        let mut uses = Vec::new();
        while let Some(entry) = pending.first() {
            let graph = ModuleResolver::load_packages(
                &self.packages,
                entry,
                captured[entry].source_hash,
                snapshot,
                ids,
                &BTreeMap::new(),
                |_, _, _| Ok(()),
            )
            .ok()?;
            for (module, source) in &graph.sources {
                let loaded = captured.get(module)?;
                let unit = source.arena.source_context()?;
                if unit.source_hash != loaded.source_hash
                    || unit.source_text != loaded.text
                    || unit.normalized_path != loaded.normalized_path
                    || unit.edition != loaded.edition
                    || unit.loading_map.as_ref().map(|m| &m.segments)
                        != loaded.loading_map.as_ref().map(|m| &m.segments)
                {
                    return None;
                }
                // Overlapping closures must agree on bytes and maps, but a module
                // contributes its occurrences only once, in its own import view.
                if !pending.remove(module) {
                    continue;
                }
                let range = |node: &ResolvedNode| {
                    let mut span = source_range(node.origin()).ok()?;
                    if span.source_id != unit.source_id || span.start >= span.end {
                        return None;
                    }
                    span.source_id = loaded.source_id;
                    loaded.line_map.validate_range(span).ok()?;
                    Some(span)
                };
                let arena = source.arena.arena();
                let mut citations = BTreeSet::new();
                for (id, node) in arena.iter() {
                    match node.kind() {
                        K::Reference | K::QualifiedReference => {
                            citations.insert(id);
                        }
                        K::PlaceholderItem
                        | K::ErrorRecovery(_)
                        | K::BulkReference
                        | K::GroupedReference => return None,
                        _ => {}
                    }
                }
                for owner in source.symbols.symbols().iter() {
                    if !matches!(owner.kind(), SymbolKind::Theorem | SymbolKind::Lemma) {
                        continue;
                    }
                    let node = arena.node(graph.declaration(owner.symbol()).ok()?)?;
                    let mut labels = node.children().windows(3).filter_map(|parts| {
                        let role = arena.node(parts[0])?;
                        let colon = arena.node(parts[2])?;
                        (matches!(role.kind(), K::Token(t) if matches!(t.text.as_ref(), "theorem" | "lemma"))
                            && matches!(colon.kind(), K::Token(t) if t.text.as_ref() == ":"))
                            .then_some(arena.node(parts[1])?)
                    });
                    let label = labels.next()?;
                    if labels.next().is_some()
                        || !matches!(node.kind(), K::TheoremItem | K::LemmaItem)
                        || owner.origin().anchor() != node.origin().anchor()
                        || !matches!(label.kind(), K::Token(t) if t.kind == SurfaceTokenKind::Identifier && t.text.as_ref() == owner.primary_spelling())
                        || declarations
                            .insert(owner.symbol().clone(), (range(label)?, Vec::new()))
                            .is_some()
                    {
                        return None;
                    }
                }
                let (table, inferred) = graph.references_and_selectors(module, None).ok()?;
                if !inferred.is_empty() {
                    return None;
                }
                for (_, reference) in table.iter() {
                    let id = reference.site().node();
                    if !citations.remove(&id) {
                        continue;
                    }
                    let NameResolution::Resolved(target) = reference.resolution() else {
                        return None;
                    };
                    let owner = graph
                        .sources
                        .get(target.symbol().module())?
                        .symbols
                        .symbols()
                        .get(target.symbol())?;
                    if matches!(owner.kind(), SymbolKind::Theorem | SymbolKind::Lemma) {
                        uses.push((target.symbol().clone(), range(arena.node(id)?)?));
                    }
                }
                if !citations.is_empty() {
                    return None;
                }
            }
        }
        for (symbol, site) in uses {
            declarations.get_mut(&symbol)?.1.push(site);
        }
        Some(declarations)
    }

    /// Reuse intake only for a single-source local member. The caller must
    /// still recheck Cargo before and after proof and after staging.
    pub fn load_local(
        &self,
        key: &CargoPackageKey,
        entry: &ModuleId,
        expected_source: Hash,
        snapshot: mizar_session::BuildSnapshotId,
        ids: &dyn mizar_session::SessionIdAllocator,
    ) -> Result<ModuleResolver, String> {
        let manifest = self.members.get(key).ok_or("intake.package")?;
        let package = &self.packages[key];
        if &package.package_id != entry.package()
            || !package.dependencies.is_empty()
            || package.files.len() != 1
        {
            return Err("intake.package".into());
        }
        let graph = ModuleResolver::load_packages(
            &self.packages,
            entry,
            expected_source,
            snapshot,
            ids,
            &BTreeMap::new(),
            |_, _, _| Ok(()),
        )?;
        if graph.sources[entry].manifest != Some(*manifest) {
            return Err("stale staging inputs".into());
        }
        Ok(graph)
    }
}

/// Source-bound resolution of a locked entry and its reachable interfaces.
/// The retained sources authenticate references, without admitting claims.
#[derive(Debug)]
pub struct ModuleResolver {
    snapshot: mizar_session::BuildSnapshotId,
    sources: BTreeMap<ModuleId, ModuleSource>,
    imports: Vec<PublishedImportView>,
    summary: ModuleSummary,
}

impl ModuleResolver {
    pub fn entry(&self) -> &ModuleId {
        self.imports().module()
    }

    pub fn source(
        &self,
        module: &ModuleId,
    ) -> Option<(&SurfaceResolvedArena, &crate::env::SymbolEnv)> {
        self.sources
            .get(module)
            .map(|input| (&input.arena, &input.symbols))
    }

    /// Original frontend witness for documentation trivia or a loading map.
    /// Neither an attachment nor evidence of verification.
    pub fn source_comments(
        &self,
        module: &ModuleId,
    ) -> Option<&mizar_frontend::orchestration::CommentMetadata> {
        self.sources.get(module)?.comments.as_ref()
    }

    pub fn imports(&self) -> &PublishedImportView {
        self.import_views().last().expect("load requires the entry")
    }

    /// Locked import environments in dependency order, ending with the entry.
    pub fn import_views(&self) -> &[PublishedImportView] {
        &self.imports
    }

    pub fn summary(&self) -> &ModuleSummary {
        &self.summary
    }

    /// A pure forwarding module contributes no declarations to execute or
    /// prove. Its full import view and original inputs still require checking.
    pub fn is_reexport_only(&self) -> bool {
        self.reexport_only(self.entry())
    }

    fn reexport_only(&self, module: &ModuleId) -> bool {
        let arena = self.sources[module].arena.arena();
        let mut lists = arena.iter().filter(|(_, n)| n.kind() == &K::ItemList);
        let Some((_, list)) = lists.next() else {
            return false;
        };
        let kinds = || {
            list.children()
                .iter()
                .map(|&id| arena.node(id).map(|n| n.kind()))
        };
        lists.next().is_none()
            && kinds().any(|k| k == Some(&K::ExportItem))
            && kinds().all(|k| matches!(k, Some(K::ImportItem | K::ExportItem)))
    }

    /// Withhold public inventory counts when the source contains unrepresented items.
    /// The consumer must still check the semantics of each declaration.
    pub fn public_inventory(&self) -> Option<&[ExportedSymbolSummary]> {
        let (source, _) = self.source(self.entry())?;
        let arena = source.arena();
        crate::symbols::source_type_aliases(source).ok()?;
        arena
            .iter()
            .all(|(_, node)| match node.kind() {
                K::ItemList => node.children().iter().all(|&id| {
                    arena.node(id).is_some_and(|item| {
                        matches!(
                            item.kind(),
                            K::ImportItem
                                | K::ExportItem
                                | K::TypeAliasDeclaration
                                | K::DefinitionBlockItem
                                | K::TheoremItem
                                | K::LemmaItem
                                | K::VisibleItem
                        )
                    })
                }),
                K::VisibleItem => matches!(node.children(), [marker, item]
                    if arena.node(*marker).is_some_and(|n| n.kind() == &K::VisibilityMarker)
                        && arena.node(*item).is_some_and(|n| matches!(n.kind(), K::TheoremItem | K::LemmaItem
                            | K::PredicateDefinition | K::FunctorDefinition | K::AttributeDefinition | K::ModeDefinition))),
                K::DefinitionBlockItem => node.children().iter().all(|&id| {
                    arena.node(id).is_some_and(|item| {
                        matches!(
                            item.kind(),
                            K::Token(_)
                                | K::DefinitionParameter
                                | K::TypeAliasDeclaration
                                | K::PredicateDefinition
                                | K::FunctorDefinition
                                | K::AttributeDefinition
                                | K::ModeDefinition
                                | K::VisibleItem
                                | K::AssumptionStatement
                                | K::PropertyClause
                                | K::CorrectnessCondition
                        ) || item.kind() == &K::TemplateParameter
                            && node.children().iter().any(|&child| {
                                arena
                                    .node(child)
                                    .is_some_and(|n| n.kind() == &K::TypeAliasDeclaration)
                            })
                    })
                }),
                _ => true,
            })
            .then_some(&self.summary.exported_symbols)
    }

    /// Check the complete locked graph, including forwarding modules, before
    /// using its interface as an execution or citation dependency.
    pub fn current_interface(&self, snapshot: mizar_session::BuildSnapshotId) -> Option<Hash> {
        self.check_sources(snapshot, false)?;
        Some(self.summary.interface_hash)
    }

    /// Check the original disk inputs for source browsing only.
    pub fn documentation_current(&self, snapshot: mizar_session::BuildSnapshotId) -> bool {
        self.check_sources(snapshot, true).is_some()
    }

    fn check_sources(
        &self,
        snapshot: mizar_session::BuildSnapshotId,
        documentation: bool,
    ) -> Option<()> {
        if self.snapshot != snapshot {
            return None;
        }
        for source in self.sources.values() {
            let unit = source.arena.source_context()?;
            let root = unit.file_path.ancestors().nth(
                std::path::Path::new(unit.normalized_path.as_str())
                    .components()
                    .count(),
            )?;
            let expected = if documentation && unit.loading_map.is_some() {
                source.comments.as_ref()?.original_text()
            } else {
                &unit.source_text
            };
            if mizar_build::planner::default_runtime_hash(root, None)? != source.manifest?
                || !unit.file_path.symlink_metadata().ok()?.is_file()
                || unit.file_path.canonicalize().ok()? != unit.file_path
                || std::fs::read(&unit.file_path).ok()? != expected.as_bytes()
            {
                return None;
            }
        }
        Some(())
    }

    /// Authenticate the complete set of source theorem and forwarding summaries.
    /// This metadata view grants no proof status and never replaces the locked graph's
    /// ordinary interfaces. Recheck graph currentness before reuse across edits.
    pub fn source_imports(
        &self,
        snapshot: mizar_session::BuildSnapshotId,
        artifact_root: &std::path::Path,
        references: &[crate::module_index::DependencyModuleSummaryRef],
    ) -> Option<PublishedImportView> {
        use mizar_artifact::{
            module_summary::{
                MODULE_SUMMARY_SCHEMA_FAMILY, ModuleSummaryReadOptions, read_module_summary,
            },
            store::{
                PublishedArtifactPath, PublishedArtifactReadOptions, artifact_hash_domain,
                read_published_artifact,
            },
        };
        if self.snapshot != snapshot || references.len() != self.imports().summaries.len() {
            return None;
        }
        let view = self.source_leaf_imports()?;
        for summary in &view.summaries {
            let id = summary_module(&summary.module);
            let target = indexed_module_id(&id);
            let reference = references.iter().find(|r| r.module == target)?;
            let path = PublishedArtifactPath::new(&reference.artifact).ok()?;
            let read = read_published_artifact(
                artifact_root,
                &path,
                PublishedArtifactReadOptions {
                    artifact_hash_domain: Some(&artifact_hash_domain(
                        MODULE_SUMMARY_SCHEMA_FAMILY,
                        summary.schema_version,
                    )),
                    hash_excluded_paths: &[],
                    expected_artifact_hash: Some(reference.content_hash),
                },
            )
            .ok()?;
            let saved = read_module_summary(
                &read.value,
                ModuleSummaryReadOptions {
                    artifact_path: Some(path.as_str()),
                    expected_module: Some(&summary.module),
                    expected_interface_hash: Some(summary.interface_hash),
                },
            )
            .ok()?;
            if &saved != summary {
                return None;
            }
        }
        self.current_interface(snapshot)?;
        Some(view)
    }

    /// Reproduce unpublished theorem metadata through explicit module reexports.
    /// Never substitute this view for authentication of supplied artifacts or proof inputs.
    pub fn source_leaf_imports(&self) -> Option<PublishedImportView> {
        let view = self.replay_leaf_imports()?;
        self.current_interface(self.snapshot)?;
        Some(view)
    }

    /// Replay the same declarations against the original bytes for source browsing.
    pub fn documentation_leaf_imports(&self) -> Option<PublishedImportView> {
        let view = self.replay_leaf_imports()?;
        self.documentation_current(self.snapshot).then_some(view)
    }

    fn replay_leaf_imports(&self) -> Option<PublishedImportView> {
        use mizar_frontend::{
            orchestration::Frontend, parsing::MizarParserSeam, source::FrontendSourceLoader,
        };

        let mut view = self.imports().clone();
        // Keep the original visibility indexes. Dependency hashes also cover imports
        // that are not forwarded, so rebuild the entire closure in dependency order.
        let mut pending = view
            .summaries
            .iter_mut()
            .map(|summary| (summary_module(&summary.module), summary))
            .collect::<BTreeMap<_, _>>();
        let mut hashes = BTreeMap::new();
        let (_, inputs) = self.imports.split_last()?;
        for input in inputs {
            let id = input.module();
            let summary = pending.remove(id)?;
            let (arena, symbols) = self.source(id)?;
            let unit = arena.source_context()?;
            view.source_captures.insert(
                summary.module.clone(),
                (unit.source_id, unit.origin.clone(), unit.source_hash),
            );
            if !input.resolution.resolved().is_empty() {
                if !self.reexport_only(id) {
                    return None;
                }
                for dependency in &mut summary.dependency_interfaces {
                    dependency.interface_hash = *hashes.get(&dependency.module)?;
                }
                summary.refresh_interface_hash().ok()?;
                hashes.insert(summary.module.clone(), summary.interface_hash);
                continue;
            }
            // Replay only the retained, witnessed input. No artifact supplies syntax,
            // a source id, or a lexical environment.
            let root = unit.file_path.ancestors().nth(
                std::path::Path::new(unit.normalized_path.as_str())
                    .components()
                    .count(),
            )?;
            let output = Frontend::new(
                FrontendSourceLoader::new(mizar_session::DiskSourceLoader::new(root)),
                ImportLexicon(&input.resolution, &BTreeMap::new()),
                MizarParserSeam,
            )
            .run_loaded(unit.clone())
            .ok()?;
            let ast = output.ast.as_ref()?;
            let shells = crate::declarations::DeclarationShellCollector::new(ast, id).collect();
            let collection = crate::symbols::SignatureProjectionExtractor::new(
                ast,
                &shells,
                NamespacePath::new(id.path().as_str()),
            )
            .collect(id);
            if collection.env() != symbols {
                return None;
            }
            // Select by syntax, never by retrying a failed semantic projection.
            if shells.declarations().iter().any(|shell| {
                shell.kind() == crate::declarations::DeclarationShellKind::Lemma
                    && shell.visibility().marker_range().is_some()
            }) {
                arena.validate_against(ast, id).ok()?;
                if !collection.diagnostics().is_empty()
                    || !output.diagnostics.is_empty()
                    || !output.preprocessed.import_stubs.is_empty()
                    || !collection
                        .export_frontend_lexical_contributions(&output, &summary.module)?
                        .is_empty()
                {
                    return None;
                }
                self.project_source_declarations(ast, arena, symbols, summary)?;
            } else {
                *summary = collection
                    .source_theorem_module_summary_candidate(&output, &summary.module)
                    .ok()??;
            }
            hashes.insert(summary.module.clone(), summary.interface_hash);
        }
        for dependency in &mut view.dependency_interfaces {
            dependency.interface_hash = *hashes.get(&dependency.module)?;
        }
        let mut owners = BTreeMap::new();
        for (_, module, row, path) in view.visible_symbols()? {
            let owner = (module, &row.origin_id);
            if owners
                .insert(path, owner)
                .is_some_and(|prior| prior != owner)
            {
                return None;
            }
        }
        view.visible_labels()?;
        Some(view)
    }

    // Only mutate the unpublished copy. Do not collect proof labels, citations or facts.
    fn project_source_declarations(
        &self,
        ast: &SurfaceAst,
        arena: &SurfaceResolvedArena,
        symbols: &SymbolEnv,
        summary: &mut ModuleSummary,
    ) -> Option<()> {
        use crate::env::ExportStatus;

        let mut owners = BTreeMap::new();
        for entry in symbols.symbols().iter() {
            if owners
                .insert(self.declaration(entry.symbol()).ok()?, entry)
                .is_some()
            {
                return None;
            }
        }
        let mut lists = ast.node_views().filter(|n| n.kind() == &K::ItemList);
        let items = lists.next()?;
        if lists.next().is_some() {
            return None;
        }
        let mut formulas = BTreeMap::new();
        let mut labels = Vec::new();
        for item in items.child_views() {
            let (item, private) = if item.kind() == &K::VisibleItem {
                let [marker, inner] = item.children() else {
                    return None;
                };
                let marker = ast.node_view(*marker)?;
                let [word] = marker.children() else {
                    return None;
                };
                if marker.kind() != &K::VisibilityMarker {
                    return None;
                }
                let private = match ast.node_view(*word)?.as_token()?.text.as_ref() {
                    "private" => true,
                    "public" => false,
                    _ => return None,
                };
                (ast.node_view(*inner)?, private)
            } else {
                (item, false)
            };
            let owner = owners.remove(&arena.resolved_node_for(item.id())?)?;
            let kind = match (item.kind(), owner.kind()) {
                (K::TheoremItem, SymbolKind::Theorem) => "theorem",
                (K::LemmaItem, SymbolKind::Lemma) => "lemma",
                _ => return None,
            };
            let [role, name, colon, formula, proof, end] = item.children() else {
                return None;
            };
            let name = ast.node_view(*name)?;
            if source_range(owner.origin()).ok()? != item.range()
                || ast.node_view(*role)?.as_token()?.text.as_ref() != kind
                || name.as_token()?.kind != SurfaceTokenKind::Identifier
                || name.as_token()?.text.as_ref() != owner.primary_spelling()
                || ast.node_view(*colon)?.as_token()?.text.as_ref() != ":"
                || ast.node_view(*formula)?.kind() != &K::FormulaExpression
                || ast.node_view(*proof)?.kind() != &K::ProofBlock
                || ast.node_view(*end)?.as_token()?.text.as_ref() != ";"
            {
                return None;
            }
            match (private, owner.visibility(), owner.export_status()) {
                (true, Visibility::Private, ExportStatus::LocalOnly) => continue,
                (false, Visibility::Public, ExportStatus::Exported) => {}
                _ => return None,
            }
            formulas.insert(owner.symbol().clone(), *formula);
            let fqn = owner.symbol().fqn().as_str();
            labels.push(ExportedLabelSummary {
                origin_id: fqn.to_owned(),
                owner_fully_qualified_name: fqn.to_owned(),
                label: owner.primary_spelling().to_owned(),
                visibility: "public".into(),
                source_range: SourceRangeSummary {
                    start_byte: name.range().start.try_into().ok()?,
                    end_byte: name.range().end.try_into().ok()?,
                },
                target_kind: kind.into(),
            });
        }
        if !owners.is_empty() {
            return None;
        }
        labels.sort_by(|a, b| a.label.cmp(&b.label));
        summary.exported_labels = labels;
        summary.exported_symbols =
            crate::symbols::render_theorem_headers(ast, arena, symbols, &summary.module, formulas)
                .ok()??;
        summary.refresh_interface_hash().ok()?;
        mizar_artifact::module_summary::module_summary_json(summary).ok()?;
        Some(())
    }

    /// Reproduce all supplied summaries from the locked source graph before use.
    pub fn load(
        workspace: &mizar_session::WorkspaceRoot,
        entry: &ModuleId,
        expected_source: Hash,
        snapshot: mizar_session::BuildSnapshotId,
        ids: &dyn mizar_session::SessionIdAllocator,
        supplied: &BTreeMap<ModuleId, CanonicalJson>,
    ) -> Result<Self, String> {
        Self::load_with_frontends(
            workspace,
            entry,
            expected_source,
            snapshot,
            ids,
            supplied,
            |_, _, _| Ok(()),
        )
    }

    /// Observe the original disk inputs without retaining a second syntax graph.
    /// Discard all observations if the locked load fails.
    pub fn load_with_frontends(
        workspace: &mizar_session::WorkspaceRoot,
        entry: &ModuleId,
        expected_source: Hash,
        snapshot: mizar_session::BuildSnapshotId,
        ids: &dyn mizar_session::SessionIdAllocator,
        supplied: &BTreeMap<ModuleId, CanonicalJson>,
        observe: impl FnMut(
            &ModuleId,
            &mizar_frontend::orchestration::FrontendOutput<SurfaceAst>,
            &mizar_frontend::orchestration::CommentMetadata,
        ) -> Result<(), String>,
    ) -> Result<Self, String> {
        let packages = read_cargo_workspace(
            workspace,
            &env!("CARGO_PKG_VERSION")
                .parse()
                .map_err(|_| "intake.version")?,
        )?;
        Self::load_packages(
            &packages,
            entry,
            expected_source,
            snapshot,
            ids,
            supplied,
            observe,
        )
    }

    fn load_packages(
        packages: &BTreeMap<CargoPackageKey, CargoPackage>,
        entry: &ModuleId,
        expected_source: Hash,
        snapshot: mizar_session::BuildSnapshotId,
        ids: &dyn mizar_session::SessionIdAllocator,
        supplied: &BTreeMap<ModuleId, CanonicalJson>,
        mut observe: impl FnMut(
            &ModuleId,
            &mizar_frontend::orchestration::FrontendOutput<SurfaceAst>,
            &mizar_frontend::orchestration::CommentMetadata,
        ) -> Result<(), String>,
    ) -> Result<Self, String> {
        use crate::module_index::{ModuleIndex, ModuleIndexEntry, ModuleIndexLocation};
        use mizar_artifact::module_summary::{
            ModuleSummaryReadOptions, module_summary_json, read_module_summary,
        };
        use mizar_frontend::{
            lexical_env::LexicalEnvironmentRequest,
            orchestration::Frontend,
            parsing::MizarParserSeam,
            source::{FrontendSourceLoader, register_source_unit, source_unit_from_loaded},
            span_bridge::SpanBridge,
        };
        use mizar_session::{
            DiskSourceLoader, SourceInput, SourceLoader, SourceOriginInput, normalize_source_path,
        };

        let mut index = ModuleIndex {
            packages: Vec::new(),
            namespace_bindings: Vec::new(),
            modules: Vec::new(),
            dependency_summaries: Vec::new(),
        };
        let mut contexts = BTreeMap::new();
        for (key, package) in packages {
            let mut roots = BTreeMap::from([(key.name.clone(), package.package_id.clone())]);
            for (alias, dependency) in &package.dependencies {
                roots.insert(alias.clone(), packages[dependency].package_id.clone());
            }
            contexts.insert(package.package_id.as_str(), (package, key, roots));
            for file in &package.files {
                let path = ModulePath::new(
                    file.source_relative_path
                        .strip_suffix(".miz")
                        .ok_or("intake.path")?
                        .replace('/', "."),
                );
                index.modules.push(ModuleIndexEntry {
                    module: IndexedModuleId::new(package.package_id.clone(), path.clone()),
                    package_id: package.package_id.clone(),
                    module_path: path,
                    edition: package.edition.clone(),
                    location: ModuleIndexLocation::WorkspaceFile {
                        source_root: "src".into(),
                        normalized_path: file.normalized_path.clone(),
                        source_relative_path: file.source_relative_path.clone(),
                    },
                });
            }
        }
        let index = ModuleIndexInput::new(&index);
        let resolver = |id: &ModuleId| -> Result<_, String> {
            Ok(ImportPathResolver {
                module_index: index,
                cargo_roots: Some(
                    &contexts
                        .get(id.package().as_str())
                        .ok_or("intake.package")?
                        .2,
                ),
            })
        };
        let core = ModuleId::language_core()?;
        let mut pending = vec![entry.clone()];
        let mut inputs = BTreeMap::new();
        let mut candidates = Vec::new();
        while let Some(module) = pending.pop() {
            if inputs.contains_key(&module) {
                continue;
            }
            let current = index
                .module(&indexed_module_id(&module))
                .map_err(|_| "intake.module")?;
            let ModuleIndexLocation::WorkspaceFile {
                normalized_path, ..
            } = &current.location
            else {
                return Err("intake.path".into());
            };
            let package = contexts[module.package().as_str()].0;
            let path = package.root.join(normalized_path);
            let loader = DiskSourceLoader::new(&package.root);
            let loaded = loader
                .load(
                    snapshot,
                    SourceInput {
                        package_id: package.package_id.clone(),
                        module_path: module.path().clone(),
                        normalized_path: normalize_source_path(&package.root, &path)
                            .map_err(|_| "intake.path")?,
                        edition: package.edition.clone(),
                        origin: SourceOriginInput::Disk { path: path.clone() },
                    },
                    ids,
                )
                .map_err(|error| error.to_string())?;
            let source = source_unit_from_loaded(loaded, path);
            if &module == entry && source.source_hash != expected_source {
                return Err("intake.source-mismatch".into());
            }
            let mut bridge = SpanBridge::new();
            register_source_unit(&mut bridge, &source).map_err(|_| "intake.source-map")?;
            let pre = mizar_frontend::preprocess::preprocess(&source, &mut bridge)
                .map_err(|_| "intake.preprocess")?;
            let paths = ImportPathCandidate::from_frontend_imports(&LexicalEnvironmentRequest {
                source_id: source.source_id,
                import_stubs: &pre.import_stubs,
                edition: source.edition.clone(),
            })
            .ok_or("path.invalid-prelude")?;
            let resolution = resolver(&module)?.resolve(&module, &paths);
            if let Some(failure) = resolution.unresolved().first() {
                return Err(format!("path.{:?}", failure.class()));
            }
            let mut edges = resolution.module_candidates(module.clone());
            edges.imports.retain(|edge| edge.target() != &core);
            pending.extend(edges.imports().iter().map(|edge| edge.target.clone()));
            candidates.push(edges);
            inputs.insert(module, (source, loader, resolution));
        }

        let graph = ImportGraphBuilder::new(index)
            .build(&candidates)
            .map_err(|_| "graph.invalid-edge")?;
        if graph.has_cycles() {
            return Err("graph.cycle".into());
        }
        let (_, digest) = crate::resolved_ast::builtin_tg_interface().ok_or("intake.core")?;
        // The virtual module has no source declarations. Only the builtin identity
        // licenses membership, including through an explicitly forwarded alias.
        let empty = |id: &ModuleId, hash: Hash, version: Option<String>| ModuleSummary {
            schema_version: mizar_artifact::module_summary::current_schema_version(),
            module: ModuleSummaryIdentity {
                package_id: id.package().as_str().into(),
                module_path: id.path().as_str().into(),
                package_version: version,
                lockfile_identity: None,
                language_edition: "2026".into(),
            },
            source_hash: hash,
            interface_hash: hash,
            exported_symbols: vec![],
            exported_labels: vec![],
            reexports: vec![],
            dependency_interfaces: vec![],
            lexical_summary: mizar_artifact::module_summary::ModuleLexicalSummary {
                schema_version: "mizar-resolve/exported-lexical/v1".into(),
                fingerprint: None,
                contributions: vec![],
            },
        };
        let mut prelude = empty(&core, digest, None);
        prelude
            .refresh_interface_hash()
            .map_err(|e| e.to_string())?;
        if supplied
            .keys()
            .any(|id| id != &core && !inputs.contains_key(id))
        {
            return Err("summary.foreign-module".into());
        }
        if let Some(saved) = supplied.get(&core) {
            if !inputs.values().any(|(_, _, imports)| {
                imports
                    .resolved()
                    .iter()
                    .any(|binding| binding.target() == &core)
            }) {
                return Err("summary.foreign-module".into());
            }
            // Keep the edition's own prelude even when the saved copy matches.
            if module_summary_json(&prelude).map_err(|e| e.to_string())? != *saved {
                return Err("summary.interface-mismatch".into());
            }
        }
        let mut summaries = BTreeMap::from([(core, prelude)]);
        let mut sources = BTreeMap::new();
        let mut views = Vec::new();
        for module in graph.graph().topological_order() {
            let (source, loader, imports) = inputs.remove(module).ok_or("intake.module")?;
            let text =
                std::fs::read_to_string(&source.file_path).map_err(|_| "intake.source-mismatch")?;
            let frontend = Frontend::new(
                FrontendSourceLoader::new(loader),
                ImportLexicon(&imports, &summaries),
                MizarParserSeam,
            );
            let (output, witness) = frontend
                .run_loaded_with_comment_metadata(source.clone(), &text)
                .map_err(|e| e.to_string())?;
            if !output.diagnostics.is_empty() {
                return Err(format!("frontend.{:?}", output.diagnostics));
            }
            let witness = witness.ok_or("missing source witness")?;
            let arena = SurfaceResolvedArena::lower_edition_bound_frontend(
                &output,
                Some(&source),
                Some(&witness),
            )?;
            observe(module, &output, &witness)?;
            let view = resolver(module)?
                .publish(&output, &source, |id, _, _| {
                    summaries.get(&index.resolver_module_id(id)).cloned()
                })
                .ok_or("export.not-imported")?;
            if view.resolution.has_unresolved() {
                return Err("path.invalid-prelude".into());
            }
            let ast = output.ast.as_ref().ok_or("intake.missing-ast")?;
            let shells = crate::declarations::DeclarationShellCollector::new(ast, module).collect();
            let collected = crate::symbols::SignatureProjectionExtractor::new(
                ast,
                &shells,
                crate::env::NamespacePath::new(module.path().as_str()),
            )
            .collect(module);
            if !collected.diagnostics().is_empty() {
                return Err("declaration.conflict".into());
            }
            let mut base = empty(
                module,
                source.source_hash,
                Some(contexts[module.package().as_str()].1.version.to_string()),
            );
            base.lexical_summary.contributions = collected
                .export_frontend_lexical_contributions(&output, &base.module)
                .ok_or("declaration.unsupported-notation")?;

            // Use original header tokens, never the opaque local signature (it includes bodies).
            let mut declarations = BTreeMap::new();
            for symbol in collected.env().symbols().iter() {
                let range = source_range(symbol.origin())?;
                let shell = shells
                    .declarations()
                    .iter()
                    .find(|shell| shell.range() == range)
                    .ok_or("declaration.missing-origin")?;
                let id = arena
                    .resolved_node_for(shell.node_id())
                    .ok_or("declaration.missing-origin")?;
                declarations.insert(symbol.symbol().clone(), id);
                if symbol.visibility() != Visibility::Public
                    || shell.kind() == crate::declarations::DeclarationShellKind::PropertyClause
                {
                    continue;
                }
                let origin_id = symbol.symbol().local().as_str();
                let (kind, spelling) = match symbol.kind() {
                    kind @ (SymbolKind::Predicate
                    | SymbolKind::Functor
                    | SymbolKind::Mode
                    | SymbolKind::Structure
                    | SymbolKind::Attribute) => {
                        let shape = base
                            .lexical_summary
                            .contributions
                            .iter()
                            .find(|row| row.key == origin_id)
                            .and_then(|row| {
                                mizar_lexer::ExportedSymbolShape::from_canonical_bytes(
                                    row.payload.as_bytes(),
                                )
                            })
                            .ok_or("declaration.unsupported-notation")?;
                        let kind = match kind {
                            SymbolKind::Predicate => "predicate",
                            SymbolKind::Functor => "functor",
                            SymbolKind::Mode => "mode",
                            SymbolKind::Structure => "structure",
                            _ => "attribute",
                        };
                        (kind, shape.spelling)
                    }
                    // Members stay in the structure signature and the original symbol table.
                    SymbolKind::Selector => continue,
                    SymbolKind::Theorem => ("theorem", symbol.primary_spelling().to_owned()),
                    SymbolKind::Lemma => ("lemma", symbol.primary_spelling().to_owned()),
                    SymbolKind::Algorithm => ("algorithm", symbol.primary_spelling().to_owned()),
                    // Retain declaration identity only. Admission requires the original proof.
                    SymbolKind::Registration => {
                        ("registration", symbol.primary_spelling().to_owned())
                    }
                    _ => return Err("declaration.unsupported-interface".into()),
                };
                let mut header = Vec::new();
                let parent = shell.parent().and_then(|id| shells.declaration(id));
                if symbol.kind() == SymbolKind::Structure {
                    let block = parent
                        .and_then(|block| ast.node_view(block.node_id()))
                        .ok_or("declaration.missing-block")?;
                    let structure = ast
                        .node_view(shell.node_id())
                        .ok_or("declaration.missing-origin")?;
                    if block.child_views().any(|n| {
                        matches!(n.kind(), K::DefinitionParameter | K::TemplateParameter)
                            && n.range().end <= range.start
                    }) || !structure.child_views().all(|part| match part.kind() {
                        K::Token(_) => true,
                        K::StructurePattern => part.children().len() == 1,
                        // field name -> type ;   (no default)
                        K::StructureField => part.children().len() == 5,
                        _ => false,
                    }) {
                        return Err("declaration.unsupported-interface".into());
                    }
                } else if let Some(block) = parent {
                    let block = ast
                        .node_view(block.node_id())
                        .ok_or("declaration.missing-block")?;
                    for parameter in block.child_views().filter(|n| {
                        matches!(n.kind(), K::DefinitionParameter | K::RegistrationParameter)
                            && n.range().end <= range.start
                    }) {
                        header.extend(tokens(
                            &arena,
                            arena
                                .resolved_node_for(parameter.id())
                                .ok_or("declaration.missing-parameter")?,
                        )?);
                    }
                }
                let first = header.len();
                header.extend(tokens(&arena, id)?.into_iter().take_while(|token| {
                    symbol.kind() == SymbolKind::Structure
                        || !matches!(
                            token.as_str(),
                            "means" | "proof" | "by" | "from" | "do" | ";"
                        )
                }));
                let mut row = ExportedSymbolSummary {
                    origin_id: origin_id.to_owned(),
                    fully_qualified_name: format!(
                        "{}::{}::{spelling}",
                        base.module.package_id, base.module.module_path
                    ),
                    namespace_path: vec![],
                    visibility: "public".into(),
                    declaration_kind: kind.into(),
                    source_range: SourceRangeSummary {
                        start_byte: range.start as u64,
                        end_byte: range.end as u64,
                    },
                    rendered_signature: header.join(" "),
                    interface_fingerprint: source.source_hash,
                    proof_status: None,
                };
                row.interface_fingerprint = row
                    .compute_interface_fingerprint(base.schema_version, &base.module)
                    .map_err(|e| e.to_string())?;
                let label = match &header[first..] {
                    [status, role, label, colon, ..]
                        if matches!(status.as_str(), "draft" | "open" | "assumed")
                            && matches!(role.as_str(), "theorem" | "lemma")
                            && colon == ":" =>
                    {
                        Some(label)
                    }
                    [keyword, label, colon, ..]
                        if colon == ":"
                            && matches!(
                                keyword.as_str(),
                                "pred" | "func" | "mode" | "attr" | "theorem" | "lemma"
                            ) =>
                    {
                        Some(label)
                    }
                    [termination, keyword, label, colon, ..]
                        if kind == "algorithm"
                            && termination == "terminating"
                            && keyword == "algorithm"
                            && colon == ":" =>
                    {
                        Some(label)
                    }
                    _ => None,
                };
                if let Some(label) = label {
                    base.exported_labels.push(ExportedLabelSummary {
                        origin_id: row.origin_id.clone(),
                        label: label.clone(),
                        owner_fully_qualified_name: row.fully_qualified_name.clone(),
                        visibility: row.visibility.clone(),
                        source_range: row.source_range,
                        target_kind: match kind {
                            "predicate" | "functor" | "mode" | "attribute" => "definition",
                            "algorithm" => "terminating-algorithm",
                            "lemma" => "lemma",
                            _ => "theorem",
                        }
                        .into(),
                    });
                }
                base.exported_symbols.push(row);
            }
            base.refresh_interface_hash().map_err(|e| e.to_string())?;
            let mut summary = view
                .compose_summary(base)
                .ok_or("summary.invalid-composition")?;
            if let Some(value) = supplied.get(module) {
                let read = read_module_summary(value, ModuleSummaryReadOptions::default())
                    .map_err(|_| "summary.invalid")?;
                if read.module != summary.module {
                    return Err("summary.foreign-module".into());
                }
                if read.source_hash != source.source_hash {
                    return Err("summary.stale-source".into());
                }
                if module_summary_json(&summary).map_err(|e| e.to_string())? != *value {
                    return Err("summary.interface-mismatch".into());
                }
                summary = read;
            }
            let (_, structural) = crate::names::validate_variable_surface_with_mode(ast, true)
                .map_err(|_| "name.invalid-scope")?;
            let mut edges = vec![None; arena.arena().len()];
            for (child, parent) in structural {
                let child = arena.resolved_node_for(child).ok_or("name.invalid-scope")?;
                let parent = arena
                    .resolved_node_for(parent)
                    .ok_or("name.invalid-scope")?;
                edges[child.index()] = Some(ScopeEdge {
                    child,
                    parent,
                    previous_binding: None,
                });
            }
            for (parent, owner) in arena.arena().iter() {
                let mut previous = None;
                for &id in owner.children() {
                    let edge = edges[id.index()].as_mut().ok_or("name.invalid-scope")?;
                    // The root also lists tokens owned by their structural parents.
                    if edge.parent != parent {
                        continue;
                    }
                    edge.previous_binding = previous;
                    let node = arena.arena().node(id).ok_or("name.invalid-scope")?;
                    // A qualified segment depends on the lookup site. Keep
                    // it as a candidate and apply the condition there.
                    if matches!(
                        node.kind(),
                        K::QualifiedVariableSegment | K::AnnotatedAlgorithmStatement
                    ) || !binding_segments(&id, node).is_empty()
                    {
                        previous = Some(id);
                    }
                }
            }
            sources.insert(
                module.clone(),
                ModuleSource {
                    arena,
                    comments: (source.loading_map.is_some()
                        || !output.preprocessed.doc_comments.is_empty())
                    .then_some(witness),
                    manifest: mizar_build::planner::default_runtime_hash(
                        &contexts[module.package().as_str()].0.root,
                        None,
                    ),
                    symbols: collected.into_env(),
                    declarations,
                    parents: ScopeEdges(edges),
                },
            );
            views.push(view);
            if module == entry {
                return Ok(Self {
                    snapshot,
                    sources,
                    imports: views,
                    summary,
                });
            }
            summaries.insert(module.clone(), summary);
        }
        Err("graph.missing-entry".into())
    }
}

struct ImportLexicon<'a>(
    &'a ImportPathResolution,
    &'a BTreeMap<ModuleId, ModuleSummary>,
);

impl mizar_frontend::lexical_env::LexicalSummaryProvider for ImportLexicon<'_> {
    fn resolve_imports(
        &self,
        request: &mizar_frontend::lexical_env::LexicalEnvironmentRequest<'_>,
    ) -> Result<
        mizar_frontend::lexical_env::ResolvedImports,
        mizar_frontend::lexical_env::FrontendLexicalEnvironmentError,
    > {
        use mizar_frontend::lexical_env::{
            FrontendLexicalEnvironmentError, ModuleLexicalSummary, ResolvedImport,
            ResolvedImportEntry, ResolvedImports,
        };
        let unavailable = || FrontendLexicalEnvironmentError::ProviderUnavailable {
            message: "missing or invalid source lexical summary".into(),
        };
        let mut pending = self
            .0
            .resolved
            .iter()
            .map(|b| b.target.clone())
            .collect::<Vec<_>>();
        let mut visible = BTreeSet::new();
        let mut shapes = Vec::new();
        while let Some(module) = pending.pop() {
            if !visible.insert(module.clone()) {
                continue;
            }
            let summary = self.1.get(&module).ok_or_else(unavailable)?;
            pending.extend(
                summary
                    .reexports
                    .iter()
                    .map(|edge| summary_module(&edge.target_module)),
            );
            for row in &summary.lexical_summary.contributions {
                shapes.push(
                    mizar_lexer::ExportedSymbolShape::from_canonical_bytes(row.payload.as_bytes())
                        .ok_or_else(unavailable)?,
                );
            }
        }
        // One lexical environment retains all same-spelling candidates. Their
        // source_module and symbol_id stay bound to the separate declarations.
        let module_id = mizar_lexer::ModuleId::new(mizar_artifact::store::canonical_json_string(
            &CanonicalJson::array(
                visible
                    .iter()
                    .map(|id| self.1[id].module.canonical_json())
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(|_| unavailable())?,
            ),
        ));
        let imports = request
            .import_stubs
            .iter()
            .enumerate()
            .map(|(stub_ordinal, stub)| ResolvedImportEntry {
                stub_ordinal,
                stub_span: stub.span,
                import: ResolvedImport {
                    module_id: module_id.clone(),
                },
            })
            .collect();
        Ok(ResolvedImports {
            imports,
            summaries: vec![
                ModuleLexicalSummary::from_exported_symbols(module_id, shapes)
                    .ok_or_else(unavailable)?,
            ],
            diagnostics: Vec::new(),
        })
    }
}

impl ModuleResolver {
    /// Resolves supported original-source occurrences against the locked import view.
    pub fn references(&self) -> Result<NameRefTable, String> {
        self.references_in(None)
    }

    /// Select an entry Algorithm without resolving independent theorem proofs.
    pub fn references_in(&self, algorithm: Option<Id>) -> Result<NameRefTable, String> {
        let (table, inferred) = self.references_and_selectors(self.entry(), algorithm)?;
        // Without an operand checker no inferred receiver can justify a field.
        if let Some(name) = inferred.values().next() {
            return Err(format!("name.hidden-qualifier: {name}"));
        }
        Ok(table)
    }

    /// Resolve in the original module on this locked graph.
    /// Also return field expressions whose inferred receiver hides a module
    /// qualifier. Only the Checker can recover their original owner.
    pub fn references_and_selectors(
        &self,
        module: &ModuleId,
        algorithm: Option<Id>,
    ) -> Result<(NameRefTable, BTreeMap<Id, String>), String> {
        let mut inferred = BTreeMap::new();
        let invalid = || "name.unresolved: unsupported source occurrence".to_owned();
        let (source, env) = self.source(module).ok_or_else(invalid)?;
        let imports = self
            .import_views()
            .iter()
            .find(|v| v.module() == module)
            .ok_or_else(invalid)?;
        let surfaces = imports
            .visible_surfaces()
            .ok_or_else(invalid)?
            .collect::<Vec<_>>();
        let core = ModuleId::language_core()?;
        let namespace = NamespacePath::new(source.module().path().as_str());
        let mut table = NameRefTable::new();
        let mut occurrences = Vec::new();
        let parents = &self.sources[module].parents;
        let kind = |id| source.arena().node(id).map(|n| n.kind());
        let context = |id| {
            parents
                .get(&id)
                .and_then(|p| parents.get(p))
                .and_then(|&p| kind(p))
        };
        let selected = algorithm
            .map(|id| {
                let node = source.arena().node(id).ok_or_else(invalid)?;
                if node.kind() != &K::AlgorithmDefinition {
                    return Err(invalid());
                }
                source_range(node.origin())
            })
            .transpose()?;
        for (id, node) in source.arena().iter() {
            if let Some(span) = selected {
                let range = source_range(node.origin())?;
                if range.start < span.start || range.end > span.end {
                    continue;
                }
            }
            let mut proof_label = None;
            let parts = match (node.kind(), node.children()) {
                (K::PredicateSegment, [head, _, ..]) if kind(*head) == Some(&K::PredicateHead) => {
                    tokens(source, *head)?
                }
                (K::PredicateSegment, [_, head, _]) => tokens(source, *head)?,
                (K::BuiltinPredicateApplication, [_, head, _]) if matches!(source.arena().node(*head).map(|n|n.kind()), Some(K::Token(t)) if t.text.as_ref()=="in") =>
                {
                    vec!["in".to_owned()]
                }
                (K::ApplicationTerm, [callee, ..]) => tokens(source, *callee)?,
                // A visible spelling parses as a symbol. Without that lexical
                // contribution the same use is an identifier or a selector.
                (K::TermReference, [_]) | (K::SelectorAccess, [_, _, _]) => {
                    if parents.get(&id).and_then(|&p| kind(p)) != Some(&K::TermExpression)
                        || context(id) == Some(&K::TypeArguments)
                    {
                        continue;
                    }
                    let parts = tokens(source, id)?;
                    if node.kind() == &K::SelectorAccess
                        && !matches!(parts.as_slice(), [base, _, _] if surfaces.iter().any(|(b, _)| b.alias() == base))
                    {
                        continue;
                    }
                    parts
                }
                (K::SelectorAccess, [base, dot, name, _, ..]) => {
                    let mut parts = tokens(source, *base)?;
                    parts.extend(tokens(source, *dot)?);
                    parts.extend(tokens(source, *name)?);
                    parts
                }
                // A label belongs to the containing statement, including
                // its entire justification. It is never a module symbol.
                (K::Proposition, [label, colon, _])
                    if matches!(kind(*label), Some(K::Token(t)) if t.kind == SurfaceTokenKind::Identifier)
                        && matches!(kind(*colon), Some(K::Token(t)) if t.text.as_ref() == ":") =>
                {
                    let mut step = parents[&id];
                    if kind(step) == Some(&K::ConditionList) {
                        step = parents[&step];
                    }
                    let block = parents[&step];
                    if !matches!(
                        kind(step),
                        Some(
                            K::AssumptionStatement
                                | K::CompactStatement
                                | K::ConclusionStatement
                                | K::ConsiderStatement
                                | K::GivenStatement
                                | K::LetStatement
                        )
                    ) || kind(block) != Some(&K::ProofBlock)
                    {
                        continue;
                    }
                    let end =
                        source_range(source.arena().node(step).ok_or_else(invalid)?.origin())?.end;
                    proof_label = Some((block, end));
                    tokens(source, *label)?
                }
                (K::Reference | K::QualifiedReference, _) => tokens(source, id)?,
                (K::InlinePredicateApplication, _) => {
                    return Err("name.unsupported-application".into());
                }
                (
                    K::PredicateSegment
                    | K::ApplicationTerm
                    | K::GroupedReference
                    | K::BulkReference,
                    _,
                ) => return Err(invalid()),
                _ => continue,
            };
            if parts.is_empty()
                || parts.iter().enumerate().any(
                    |(i, text)| {
                        if i % 2 == 1 { text != "." } else { text == "." }
                    },
                )
                || parts.len() % 2 == 0
            {
                return Err(invalid());
            }
            let path = parts.into_iter().step_by(2).collect::<Vec<_>>();
            occurrences.push((source_range(node.origin())?.start, id, path, proof_label));
        }
        occurrences.sort();
        let mut proof_labels = BTreeMap::new();
        for (_, id, path, proof_label) in occurrences {
            let node = source.arena().node(id).ok_or_else(invalid)?;
            let spelling = path.last().ok_or_else(invalid)?;
            // A later duplicate must not mask an earlier citation failure.
            if let Some((block, end)) = proof_label
                && proof_labels
                    .insert((block, spelling.clone()), end)
                    .is_some()
            {
                return Err(format!("name.ambiguous: {spelling}"));
            }
            let qualified = path.len() > 1;
            let nullary = matches!(
                (node.kind(), node.children()),
                (K::TermReference, _) | (K::SelectorAccess, [_, _, _])
            );
            if nullary && !qualified {
                let result = spelling == "result"
                    && std::iter::successors(parents.get(&id), |p| parents.get(p))
                        .any(|&p| kind(p) == Some(&K::AlgorithmEnsuresClause));
                if result || self.binding(module, id, spelling)?.is_some() {
                    continue;
                }
            }
            if qualified && let Some(binding) = self.binding(module, id, &path[0])? {
                // A field on a bound receiver cannot denote a module member.
                if algorithm.is_none()
                    && nullary
                    && path.len() == 2
                    && kind(binding) == Some(&K::VariableBinding)
                {
                    inferred.insert(parents[&id], path[0].clone());
                    continue;
                }
                if nullary
                    && path.len() == 2
                    && let Some(owner) = self.plain_structure(module, binding)?
                {
                    let (original, _) = self.source(owner.module()).ok_or_else(invalid)?;
                    let decl = original
                        .arena()
                        .node(self.declaration(owner)?)
                        .ok_or_else(invalid)?;
                    if decl.children().iter().any(|&field| {
                        original
                            .arena()
                            .node(field)
                            .is_some_and(|f| f.kind() == &K::StructureField)
                            && tokens(original, field).is_ok_and(|t| t.get(1) == Some(spelling))
                    }) {
                        continue;
                    }
                }
                return Err(format!("name.hidden-qualifier: {}", path[0]));
            }
            let citation = matches!(
                node.kind(),
                K::Reference | K::QualifiedReference | K::Proposition
            );
            let kind_matches = |entry: &SymbolEntry| match node.kind() {
                _ if nullary => {
                    entry.kind() == SymbolKind::Functor && entry.primary_spelling() == spelling
                }
                K::ApplicationTerm | K::SelectorAccess => {
                    entry.kind() == SymbolKind::Algorithm
                        || (entry.kind() == SymbolKind::Functor
                            && entry.primary_spelling() != spelling)
                }
                K::Reference | K::QualifiedReference | K::Proposition => matches!(
                    entry.kind(),
                    SymbolKind::Predicate
                        | SymbolKind::Functor
                        | SymbolKind::Mode
                        | SymbolKind::Attribute
                        | SymbolKind::Theorem
                        | SymbolKind::Lemma
                        | SymbolKind::Algorithm
                ),
                _ => entry.kind() == SymbolKind::Predicate,
            };
            let mut selected = BTreeMap::new();
            let mut private = false;
            let mut builtin =
                !citation && spelling == "in" && (!qualified || path == ["core", "in"]);
            let at = source_range(node.origin())?;
            let mut local_signatures = Vec::new();
            if !qualified {
                if matches!(node.kind(), K::ApplicationTerm)
                    && self.binding(module, id, spelling)?.is_some()
                {
                    return Err(format!("name.hidden-callee: {spelling}"));
                }
                for local in env.symbols().iter().filter(|entry| kind_matches(entry)) {
                    if source_range(local.origin())?.end <= at.start
                        && self.matches(local, spelling, citation)?
                    {
                        selected.insert(local.symbol(), local);
                        if !citation {
                            local_signatures.push(self.signature_key(local.symbol())?);
                        }
                    }
                }
            }
            for (binding, summary) in &surfaces {
                if qualified && (path.len() != 2 || path[0] != binding.alias()) {
                    continue;
                }
                let owner = summary_module(&summary.module);
                if owner == core {
                    builtin |= !citation && spelling == "in";
                    continue;
                }
                let (_, imported) = self.source(&owner).ok_or_else(invalid)?;
                for entry in imported
                    .symbols()
                    .iter()
                    .filter(|entry| kind_matches(entry))
                {
                    if entry.visibility() == Visibility::Private {
                        private |= self.matches(entry, spelling, citation)?;
                        continue;
                    }
                    let origin = entry.symbol().local().as_str();
                    let exported = if citation {
                        summary
                            .exported_labels
                            .iter()
                            .any(|row| row.origin_id == origin && row.label == *spelling)
                    } else {
                        summary.exported_symbols.iter().any(|row| {
                            row.origin_id == origin
                                && row.fully_qualified_name.rsplit("::").next() == Some(spelling)
                        })
                    };
                    if !exported
                        || (!citation
                            && entry.kind() == SymbolKind::Functor
                            && !self.matches(entry, spelling, false)?)
                        || (!local_signatures.is_empty()
                            && (nullary
                                || local_signatures.contains(&self.signature_key(entry.symbol())?)))
                    {
                        continue;
                    }
                    selected.insert(entry.symbol(), entry);
                }
            }
            if !qualified && citation {
                let declaration = node.kind() == &K::Proposition;
                let local = std::iter::successors(parents.get(&id), |p| parents.get(p))
                    .filter(|&&p| kind(p) == Some(&K::ProofBlock))
                    .any(|&p| {
                        proof_labels
                            .get(&(p, spelling.clone()))
                            .is_some_and(|&end| end <= at.start)
                    });
                if declaration || local {
                    if !selected.is_empty() || (declaration && local) {
                        return Err(format!("name.ambiguous: {spelling}"));
                    }
                    continue;
                }
            }
            // Keep ordinary operands and contract identifiers with their
            // existing checkers. A bare return has no enclosing application.
            if nullary
                && !qualified
                && selected.is_empty()
                && !private
                && context(id) != Some(&K::ReturnStatement)
                && matches!(kind(node.children()[0]), Some(K::Token(_)))
            {
                continue;
            }
            if (builtin && !selected.is_empty())
                || (!local_signatures.is_empty() && selected.len() > 1)
            {
                return Err(format!("name.ambiguous: {spelling}"));
            }
            let mut projections = Vec::new();
            for (symbol, entry) in selected {
                let range = source_range(entry.origin())?;
                projections.push(if symbol.module() == module {
                    NameSymbolProjection::current_module(
                        symbol.clone(),
                        namespace.clone(),
                        spelling,
                        entry.kind(),
                        entry.visibility(),
                        range,
                        range.start,
                    )
                } else {
                    NameSymbolProjection::imported(
                        symbol.clone(),
                        namespace.clone(),
                        spelling,
                        entry.kind(),
                        entry.visibility(),
                        range,
                    )
                });
            }
            let builtins = if builtin {
                vec![BuiltinNameProjection::new(
                    BuiltinId::language_core("in")?,
                    "in",
                )]
            } else {
                Vec::new()
            };
            let candidate = NameReferenceCandidate::unqualified(
                ReferenceSite::new(id, source_range(node.origin())?, spelling),
                node.origin().clone(),
                source_range(node.origin())?.start,
            );
            let resolution = SymbolNameResolver::new(&projections, &builtins).resolve(
                source.module(),
                &namespace,
                &[candidate],
            );
            let (_, entry) = resolution.table().iter().next().ok_or_else(invalid)?;
            match entry.resolution() {
                NameResolution::Resolved(_) | NameResolution::ResolvedBuiltin(_) => {
                    table.insert(entry.clone());
                }
                NameResolution::Ambiguous(_) => return Err(format!("name.ambiguous: {spelling}")),
                _ if private => return Err(format!("name.private: {spelling}")),
                _ => return Err(format!("name.unresolved: {}", path.join("."))),
            }
        }
        Ok((table, inferred))
    }

    /// Source-only navigation and hover. Keep the caller's path and the signature
    /// of the replayed public leaf that authenticated the resolved symbol.
    // carry the two rendered strings alongside the existing location
    // Rationale: tuple without introducing a parallel public symbol type.
    #[allow(clippy::type_complexity)]
    pub fn imported_theorem_definitions(
        &self,
    ) -> Option<Vec<(SourceRange, SymbolId, SourceRange, String, String)>> {
        let entry = self.sources.get(self.entry())?;
        let nodes = entry.arena.arena();
        let imports = self.documentation_leaf_imports()?;
        // Only CRLF normalization is supported for imported editor locations.
        for source in self.sources.values() {
            let unit = source.arena.source_context()?;
            if unit.source_text.contains('\r')
                || (unit.loading_map.is_some()
                    && source
                        .comments
                        .as_ref()?
                        .original_text()
                        .starts_with('\u{feff}'))
            {
                return None;
            }
        }
        let visible = imports.visible_symbols()?;
        let mut definitions = Vec::new();
        for (_, reference) in self.references().ok()?.iter() {
            let NameResolution::Resolved(target) = reference.resolution() else {
                continue;
            };
            let symbol = target.symbol();
            let id = reference.site().node();
            if symbol.module() == self.entry()
                || !matches!(nodes.node(id)?.kind(), K::Reference | K::QualifiedReference)
            {
                continue;
            }
            let list = entry.parents.get(&id)?;
            let clause = nodes.node(*entry.parents.get(list)?)?;
            if !std::iter::successors(entry.parents.get(list), |node| entry.parents.get(node)).any(
                |&parent| {
                    matches!(
                        nodes.node(parent).map(|n| n.kind()),
                        Some(K::TheoremItem | K::LemmaItem)
                    )
                },
            ) || nodes.node(*list)?.kind() != &K::ReferenceList
                || clause.kind() != &K::JustificationClause
                || !matches!(nodes.node(*clause.children().first()?)?.kind(), K::Token(t) if t.text.as_ref() == "by")
            {
                continue;
            }
            let (arena, env) = self.source(symbol.module())?;
            let owner = env.symbols().get(symbol)?;
            let kind = match owner.kind() {
                SymbolKind::Theorem => "theorem",
                SymbolKind::Lemma => "lemma",
                _ => continue,
            };
            let declaration = arena.arena().node(self.declaration(symbol).ok()?)?;
            let range = source_range(declaration.origin()).ok()?;
            let path = tokens(&entry.arena, id)
                .ok()?
                .into_iter()
                .step_by(2)
                .collect::<Vec<_>>();
            if owner.visibility() != Visibility::Public
                || range != source_range(owner.origin()).ok()?
            {
                return None;
            }
            let (_, _, export, _) = visible.iter().find(|(_, module, export, access)| {
                summary_module(module) == *symbol.module()
                    && export.origin_id == symbol.fqn().as_str()
                    && export.declaration_kind == kind
                    && export.visibility == "public"
                    && export.proof_status.is_none()
                    && export.source_range.start_byte == range.start as u64
                    && export.source_range.end_byte == range.end as u64
                    && (access == &path || (path.len() == 1 && access.last() == path.last()))
            })?;
            definitions.push((
                reference.site().range(),
                symbol.clone(),
                range,
                path.join("."),
                export.rendered_signature.clone(),
            ));
        }
        Some(definitions)
    }

    /// Only a citation to an exported terminating label can bind a contract.
    pub fn imported_algorithm_label(&self, site: Id) -> Result<&SymbolEntry, String> {
        let invalid = || "name.algorithm-label".to_owned();
        let (source, _) = self.source(self.entry()).ok_or_else(invalid)?;
        if !matches!(
            source.arena().node(site).map(|n| n.kind()),
            Some(K::Reference | K::QualifiedReference)
        ) {
            return Err(invalid());
        }
        let references = self.references()?;
        let (_, entry) = references
            .iter()
            .find(|(_, r)| r.site().node() == site)
            .ok_or_else(invalid)?;
        let NameResolution::Resolved(target) = entry.resolution() else {
            return Err(invalid());
        };
        let origin = target.symbol();
        let (_, env) = self.source(origin.module()).ok_or_else(invalid)?;
        let owner = env.symbols().get(origin).ok_or_else(invalid)?;
        if origin.module() == self.entry()
            || owner.kind() != SymbolKind::Algorithm
            || !self.matches(owner, entry.site().spelling(), true)?
        {
            return Err(invalid());
        }
        Ok(owner)
    }

    /// Original declaration for a key resolved against this graph.
    pub fn declaration(&self, symbol: &SymbolId) -> Result<Id, String> {
        self.sources
            .get(symbol.module())
            .and_then(|m| m.declarations.get(symbol).copied())
            .ok_or_else(|| "name.missing-origin".into())
    }

    /// Locate the nearest active declaration, never a binder from a sibling scope.
    pub fn binding_type(
        &self,
        module: &ModuleId,
        site: Id,
        name: &str,
    ) -> Result<Option<Id>, String> {
        let binding = self.binding(module, site, name)?;
        if let Some(id) = binding
            && self.sources[module]
                .arena
                .arena()
                .node(id)
                .map(|n| n.kind())
                != Some(&K::TypeExpression)
        {
            return Err("name.unsupported-scope".into());
        }
        Ok(binding)
    }

    /// Like `binding_type`, but an open template formal also hides an alias,
    /// its qualifier or a value actual unless a nearer value binds the name.
    pub fn alias_binding_type(
        &self,
        module: &ModuleId,
        site: Id,
        name: &str,
    ) -> Result<Option<Id>, String> {
        let binding = self.binding_type(module, site, name)?;
        let input = &self.sources[module];
        let node = |id| input.arena.arena().node(id).ok_or("name.unsupported-scope");
        let range = |id| {
            let r = source_range(node(id)?.origin())?;
            if r.source_id != input.arena.source_id() || r.start >= r.end {
                return Err("name.unsupported-scope".to_owned());
            }
            Ok(r)
        };
        let nearest = binding.map(range).transpose()?;
        let at = range(site)?;
        let mut cursor = site;
        while let Some(&parent) = input.parents.get(&cursor) {
            let child = cursor;
            cursor = parent;
            let block = node(parent)?;
            if block.kind() != &K::DefinitionBlockItem {
                continue;
            }
            for &id in block.children().iter().take_while(|&&id| id != child) {
                let param = node(id)?;
                if param.kind() != &K::TemplateParameter {
                    continue;
                }
                let end = range(id)?.end;
                if end > at.start || nearest.is_some_and(|inner| inner.start >= end) {
                    continue;
                }
                for &token in param.children() {
                    let K::Token(t) = node(token)?.kind() else {
                        continue;
                    };
                    if matches!(t.text.as_ref(), "be" | "being") {
                        break;
                    }
                    if t.kind == SurfaceTokenKind::Identifier && t.text.as_ref() == name {
                        return Err("alias.uninstantiated".into());
                    }
                }
            }
        }
        Ok(binding)
    }

    /// Source inspection only. Return the collection variable's declaration
    /// token for a simple body use. This supplies no type or execution evidence.
    pub fn source_collection_binder(
        &self,
        module: &ModuleId,
        site: Id,
    ) -> Result<Option<Id>, String> {
        let invalid = || "name.unsupported-scope".to_owned();
        let input = self.sources.get(module).ok_or_else(invalid)?;
        let node = |id| input.arena.arena().node(id).ok_or_else(invalid);
        let identifier = |id| match node(id)?.kind() {
            K::Token(t) if t.kind == SurfaceTokenKind::Identifier => Ok(t.text.as_ref()),
            _ => Err(invalid()),
        };
        let use_node = node(site)?;
        let (K::TermReference, [token]) = (use_node.kind(), use_node.children()) else {
            return Err(invalid());
        };
        let name = identifier(*token)?;
        let mut cursor = site;
        while let Some(edge) = input.parents.edge(cursor) {
            let parent = node(edge.parent)?;
            // Only cross source forms with known lexical effects. Check the
            // path AND preceding siblings: wrappers can hide a declaration.
            match parent.kind() {
                K::AlgorithmBody => return Ok(None),
                K::AlgorithmStatementList => {
                    for &prior in parent.children().iter().take_while(|&&id| id != cursor) {
                        let mut id = prior;
                        while crate::symbols::is_statement_wrapper(node(id)?.kind()) {
                            id = *node(id)?.children().last().ok_or_else(invalid)?;
                        }
                        let statement = node(id)?;
                        match statement.kind() {
                            K::VariableDeclaration => {
                                let [_, binding, _] = binding_segments(&id, statement) else {
                                    return Err(invalid());
                                };
                                let local = node(*binding)?;
                                let (K::VariableBinding, [token, _, _]) =
                                    (local.kind(), local.children())
                                else {
                                    return Err(invalid());
                                };
                                if identifier(*token)? == name {
                                    return Ok(None);
                                }
                            }
                            K::AssignmentStatement
                            | K::IfStatement
                            | K::WhileStatement
                            | K::ForCollectionStatement
                            | K::ForRangeStatement
                            | K::AssertStatement => {}
                            _ => return Err(invalid()),
                        }
                    }
                }
                kind if crate::symbols::is_statement_wrapper(kind)
                    && parent.children().last() == Some(&cursor) => {}
                K::VariableDeclaration if matches!(parent.children(), [_, binding, _] if *binding == cursor) =>
                    {}
                K::VariableBinding if matches!(parent.children(), [_, _, init] if *init == cursor) =>
                    {}
                K::TermExpression
                | K::ParenthesizedTerm
                | K::ApplicationTerm
                | K::SetEnumeration
                | K::FormulaExpression
                | K::BuiltinPredicateApplication
                | K::PredicateApplication
                | K::PredicateSegment
                | K::ParenthesizedFormula
                | K::PrefixFormula(_)
                | K::BinaryFormula(_)
                | K::AssignmentStatement
                | K::IfStatement
                | K::WhileStatement
                | K::ReturnStatement => {}
                K::ForCollectionStatement | K::ForRangeStatement
                    if crate::symbols::is_loop_binding_scope(node(cursor)?.kind())
                        && node(cursor)?.kind() == &K::AlgorithmStatementList =>
                {
                    let [_, binder, _, _, do_token, ..] = parent.children() else {
                        return Err(invalid());
                    };
                    if parent.kind() == &K::ForRangeStatement {
                        if identifier(*binder)? == name {
                            return Ok(None);
                        }
                    } else {
                        // The optional processed binding needs its own scope rules.
                        if !matches!(node(*do_token)?.kind(), K::Token(t) if t.text.as_ref()=="do")
                        {
                            return Err(invalid());
                        }
                        if identifier(*binder)? == name {
                            return Ok(Some(*binder));
                        }
                    }
                }
                _ => return Err(invalid()),
            }
            cursor = edge.parent;
        }
        Ok(None)
    }

    /// Nearest lexical type, or the VariableBinding for an inferred local.
    /// Only the owning Algorithm supplies the result inside its postcondition.
    pub fn binding(&self, module: &ModuleId, site: Id, name: &str) -> Result<Option<Id>, String> {
        let invalid = || "name.unsupported-scope".to_owned();
        let input = self.sources.get(module).ok_or_else(invalid)?;
        let node = |id| input.arena.arena().node(id).ok_or_else(invalid);
        let mut cursor = site;
        while let Some(edge) = input.parents.edge(cursor) {
            let parent = edge.parent;
            if name == "it"
                && node(site)?.kind() == &K::ItTerm
                && node(cursor)?.kind() == &K::FormulaDefiniens
            {
                // A case guard is outside the result binding. Support only a
                // single unconditional formula in this Functor's own means.
                let owner = node(parent)?;
                if owner.kind() == &K::FunctorDefinition
                    && let [.., ty, style, body, _] = owner.children()
                    && *body == cursor
                    && node(*ty)?.kind() == &K::TypeExpression
                    && matches!(node(*style)?.kind(), K::Token(t) if t.text.as_ref() == "means")
                    && let [formula] = node(cursor)?.children()
                    && node(*formula)?.kind() == &K::FormulaExpression
                {
                    return Ok(Some(*ty));
                }
                return Ok(None);
            }
            if name == "result"
                && node(cursor)?.kind() == &K::AlgorithmEnsuresClause
                && node(parent)?.kind() == &K::AlgorithmDefinition
            {
                return node(parent)?
                    .children()
                    .iter()
                    .copied()
                    .find(|&id| node(id).is_ok_and(|n| n.kind() == &K::TypeExpression))
                    .map(Some)
                    .ok_or_else(invalid);
            }
            let mut found = None;
            // Visit every candidate at this level. A second match is an
            // error even when a nearer sibling has already bound the name.
            let mut prior = edge.previous_binding;
            while let Some(sibling) = prior {
                prior = input
                    .parents
                    .edge(sibling)
                    .ok_or_else(invalid)?
                    .previous_binding;
                // Keep the wrapper's sibling link, but inspect the statement it annotates.
                let mut previous = node(sibling)?;
                if previous.kind() == &K::AnnotatedAlgorithmStatement {
                    previous = node(*previous.children().last().ok_or_else(invalid)?)?;
                }
                let segments = match previous.kind() {
                    K::QualifiedVariableSegment
                        if matches!(
                            node(parent)?.kind(),
                            K::ConsiderStatement | K::GivenStatement | K::LetStatement
                        ) && node(cursor)?.kind() == &K::ConditionList =>
                    {
                        std::slice::from_ref(&sibling)
                    }
                    _ => binding_segments(&sibling, previous),
                };
                for &id in segments {
                    let segment = node(id)?;
                    if !matches!(
                        segment.kind(),
                        K::QuantifierVariableSegment
                            | K::QualifiedVariableSegment
                            | K::VariableBinding
                            | K::ReserveSegment
                    ) {
                        continue;
                    }
                    // An inferred local still hides a module alias, even when
                    // its type is outside the supported header profile.
                    let mut typed = if previous.kind() == &K::VariableDeclaration {
                        previous.children().iter().copied().find(|child| {
                            node(*child).is_ok_and(|n| n.kind() == &K::TypeExpression)
                        })
                    } else {
                        None
                    };
                    let mut matched = false;
                    for &child in segment.children() {
                        match node(child)?.kind() {
                            K::Token(t)
                                if t.kind == SurfaceTokenKind::Identifier
                                    && t.text.as_ref() == name =>
                            {
                                if matched {
                                    return Err(invalid());
                                }
                                matched = true;
                            }
                            K::TypeExpression => typed = Some(child),
                            _ => {}
                        }
                    }
                    if matched && found.replace(typed.unwrap_or(id)).is_some() {
                        return Err(invalid());
                    }
                }
            }
            if found.is_some() {
                return Ok(found);
            }
            cursor = parent;
        }
        Ok(None)
    }

    fn matches(&self, entry: &SymbolEntry, spelling: &str, citation: bool) -> Result<bool, String> {
        if citation && entry.kind() == SymbolKind::Algorithm {
            let source = &self.sources[entry.symbol().module()];
            return Ok(crate::symbols::source_algorithm_definition_labels(&source.arena, &source.symbols)?
                .iter().any(|(owner, id)| owner.symbol() == entry.symbol() && source.arena.resolved_node_for(*id)
                    .and_then(|id| source.arena.arena().node(id))
                    .is_some_and(|node| matches!(node.kind(), K::Token(t) if t.text.as_ref() == spelling))));
        }
        if matches!(entry.kind(), SymbolKind::Theorem | SymbolKind::Lemma)
            || (!citation && !matches!(entry.kind(), SymbolKind::Predicate | SymbolKind::Functor))
        {
            return Ok(entry.primary_spelling() == spelling);
        }
        let arena = &self.sources[entry.symbol().module()].arena;
        let node = arena
            .arena()
            .node(self.declaration(entry.symbol())?)
            .ok_or("name.missing-origin")?;
        let token_is = |id, text: &str| matches!(arena.arena().node(id).map(|n|n.kind()), Some(K::Token(t)) if t.text.as_ref()==text);
        if citation {
            return Ok(
                matches!(node.children(), [_, label, colon, ..] if token_is(*label, spelling) && token_is(*colon, ":")),
            );
        }
        Ok(node
            .children()
            .iter()
            .filter_map(|child| arena.arena().node(*child))
            .any(|node| {
                matches!(node.kind(), K::PredicatePattern | K::FunctorPattern)
                    && match node.children() {
                        [head] if entry.kind() == SymbolKind::Functor => token_is(*head, spelling),
                        [_, head, _] if entry.kind() == SymbolKind::Predicate => {
                            token_is(*head, spelling)
                        }
                        [head, open, .., close] => {
                            token_is(*head, spelling)
                                && token_is(*open, "(")
                                && token_is(*close, ")")
                        }
                        _ => false,
                    }
            }))
    }

    /// Resolve a bare Structure domain at the original type site. Use only
    /// public, unparameterized declarations checked by the interface loader.
    pub fn plain_structure(&self, module: &ModuleId, ty: Id) -> Result<Option<&SymbolId>, String> {
        let invalid = || "name.unsupported-signature".to_owned();
        let (source, env) = self.source(module).ok_or_else(invalid)?;
        let node = source.arena().node(ty).ok_or_else(invalid)?;
        if node.kind() != &K::TypeExpression {
            return Ok(None);
        }
        // A lexical Structure head may be wrapped in a QualifiedSymbol.
        // Dots, type arguments and attributes would add more tokens.
        let domain = tokens(source, ty)?;
        let [name] = domain.as_slice() else {
            return Ok(None);
        };
        if matches!(name.as_str(), "object" | "set") {
            return Ok(None);
        }
        let at = source_range(node.origin())?;
        let mut owners = BTreeSet::new();
        let mut conflict = false;
        for entry in env.symbols().iter() {
            if entry.primary_spelling() == name && source_range(entry.origin())?.end <= at.start {
                match entry.kind() {
                    SymbolKind::Structure if entry.visibility() == Visibility::Public => {
                        owners.insert(entry.symbol());
                    }
                    SymbolKind::Mode | SymbolKind::Structure => conflict = true,
                    _ => {}
                }
            }
        }
        if owners.is_empty() && !conflict {
            let view = self
                .import_views()
                .iter()
                .find(|v| v.module() == module)
                .ok_or_else(invalid)?;
            for (_, summary) in view.visible_surfaces().ok_or_else(invalid)? {
                for row in &summary.exported_symbols {
                    if row.fully_qualified_name.rsplit("::").next() != Some(name) {
                        continue;
                    }
                    match row.declaration_kind.as_str() {
                        "structure" => {
                            let (_, symbols) = self
                                .source(&summary_module(&summary.module))
                                .ok_or_else(invalid)?;
                            let owner = symbols
                                .symbols()
                                .iter()
                                .find(|e| e.symbol().local().as_str() == row.origin_id)
                                .ok_or_else(invalid)?;
                            owners.insert(owner.symbol());
                        }
                        "mode" | "type-alias" => conflict = true,
                        _ => {}
                    }
                }
            }
        }
        if owners.is_empty() {
            return Ok(None);
        }
        if conflict
            || owners.len() != 1
            || self.alias_binding_type(module, ty, name)?.is_some()
            || crate::symbols::source_type_aliases(source)?
                .get(name)
                .is_some_and(|a| a.iter().any(|a| a.visible_at(at)))
        {
            return Err(invalid());
        }
        Ok(owners.into_iter().next())
    }

    /// Original declaration tokens with the declared domains of the formal parameters.
    /// A Functor's result does not distinguish competing argument signatures.
    pub fn signature(&self, symbol: &SymbolId) -> Result<Vec<String>, String> {
        let (tokens, owners) = self.signature_key(symbol)?;
        if !owners.is_empty() {
            return Err("name.unsupported-signature".into());
        }
        Ok(tokens)
    }

    // Keep the ordered owners alongside the tokens for shadowing. Identical
    // spellings from different packages are different formal domains.
    fn signature_key(&self, symbol: &SymbolId) -> Result<(Vec<String>, Vec<SymbolId>), String> {
        let mut owners = Vec::new();
        let owner = self.declaration(symbol)?;
        let module = symbol.module();
        let source = &self.sources[module].arena;
        let node = source.arena().node(owner).ok_or("name.missing-origin")?;
        let mut signature = vec![];
        for &child in node.children() {
            let kind = source
                .arena()
                .node(child)
                .ok_or("name.missing-origin")?
                .kind();
            match kind {
                K::PredicatePattern | K::FunctorPattern | K::AlgorithmParameters => {
                    for token in tokens(source, child)? {
                        if let Some(ty) = self.binding_type(module, owner, &token)? {
                            let domain = tokens(source, ty)?;
                            if let Some(owner) = self.plain_structure(module, ty)? {
                                owners.push(owner.clone());
                            } else if domain.len() != 1
                                || !matches!(domain[0].as_str(), "object" | "set" | "Boolean")
                            {
                                return Err("name.unsupported-signature".into());
                            }
                            signature.extend(domain);
                        } else {
                            signature.push(token);
                        }
                    }
                }
                K::TypeExpression if node.kind() != &K::FunctorDefinition => {
                    let result = tokens(source, child)?;
                    if node.kind() == &K::AlgorithmDefinition {
                        if let Some(owner) = self.plain_structure(module, child)? {
                            owners.push(owner.clone());
                        } else if !owners.is_empty() && result != ["set"] {
                            return Err("name.unsupported-signature".into());
                        }
                    }
                    signature.extend(result)
                }
                K::TemplateLoci => return Err("name.unsupported-signature".into()),
                _ => {}
            }
        }
        Ok((signature, owners))
    }
}

fn source_range(origin: &SemanticOrigin) -> Result<SourceRange, String> {
    match origin.anchor() {
        SourceAnchor::Range(range) => Ok(*range),
        _ => Err("name.missing-origin".into()),
    }
}

fn tokens(source: &SurfaceResolvedArena, id: Id) -> Result<Vec<String>, String> {
    let mut result = Vec::new();
    let mut pending = vec![id];
    while let Some(id) = pending.pop() {
        let node = source.arena().node(id).ok_or("name.missing-origin")?;
        if let K::Token(t) = node.kind() {
            result.push(t.text.to_string());
        }
        pending.extend(node.children().iter().rev());
    }
    Ok(result)
}
