//! Syntax-free source-item and binding-context projection for checker phase 6.

use crate::{
    binding_env::{
        BinderIdentity, BindingContextDraft, BindingContextId, BindingContextLayer,
        BindingContextOwner, BindingContextRecovery, BindingContextTable, BindingDiagnosticClass,
        BindingDiagnosticDraft, BindingDiagnosticId, BindingDiagnosticRecovery,
        BindingDiagnosticSeverity, BindingDiagnosticTable, BindingDraft, BindingEnv,
        BindingEnvParts, BindingId, BindingKind, BindingRecoveryState, BindingStatus, BindingTable,
        BindingTypeSite, CapturedFreeVariables,
    },
    type_checker::TermFormulaChecker,
    typed_ast::{
        BindingTypeRef, ContextRecoveryState, LocalTypeContextDraft, LocalTypeContextId,
        LocalTypeContextTable, TypeContextLayer, TypedSiteRef,
    },
};
use mizar_resolve::{
    declarations::{DeclarationShellId, DeclarationShellKind, DeclarationShellVisibilityState},
    env::SymbolEnv,
    names::{LocalTermBinding, LocalTermScope, ResolvedVariableScope, SourceVariableBindingKind},
    resolved_ast::{ModuleId, SurfaceResolvedArena},
    symbols::source_declaration_shells,
};
use mizar_session::{SourceAnchor, SourceId, SourceRange};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt::{self, Write as _},
    sync::Arc,
};

macro_rules! dense_id {
    ($name:ident) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(usize);

        impl $name {
            pub const fn new(index: usize) -> Self {
                Self(index)
            }

            pub const fn index(self) -> usize {
                self.0
            }
        }
    };
}

dense_id!(SourceItemId);
dense_id!(SourceDeclarationId);

/// Complete syntax-free input for one source/binding-context transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceBindingContextInput {
    pub source_id: SourceId,
    pub module_id: ModuleId,
    pub module_site: TypedSiteRef,
    pub items: Vec<SourceItemInput>,
    pub bindings: Vec<SourceBindingSiteInput>,
}

/// One resolver-shell projection. Raw syntax identities never cross this seam.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceItemInput {
    pub shell: DeclarationShellId,
    pub shell_ordinal: usize,
    pub role: SourceItemRole,
    pub module_id: ModuleId,
    pub source_range: SourceRange,
    pub parent: Option<DeclarationShellId>,
    pub visibility: SourceItemVisibility,
    pub site: TypedSiteRef,
    pub local_scope: Option<LocalTermScope>,
    pub recovery: SourceItemRecovery,
}

/// Source-item roles admitted by Task 248.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum SourceItemRole {
    Reserve,
    DefinitionBlock,
    PropertyImplementation,
    Theorem,
    Lemma,
}

/// Source-shaped visibility. Task 248 admits only `Unspecified`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum SourceItemVisibility {
    Unspecified,
    Public,
    Private,
    Recovered,
}

/// Source-item recovery state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum SourceItemRecovery {
    Normal,
    Recovered,
}

/// The context in which a source binding is introduced.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourceBindingContextOwner {
    Module,
    Shell(DeclarationShellId),
}

/// One syntax-free source declaration/binding projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceBindingSiteInput {
    pub shell: DeclarationShellId,
    pub context_owner: SourceBindingContextOwner,
    pub source_ordinal: usize,
    pub spelling: String,
    pub declaration_range: SourceRange,
    pub written_type_range: SourceRange,
    pub site: TypedSiteRef,
    pub role: SourceBindingSiteRole,
    pub recovery: BindingRecoveryState,
}

/// Binding roles admitted by Task 248.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourceBindingSiteRole {
    ReserveDefault,
    DefinitionParameter { local: LocalTermBinding },
    QuantifierBinder,
    ProofLet,
}

/// Result of validating and building one source-context input.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourceBindingContextBuild {
    Complete(SourceBindingContextProjection),
    Incomplete(SourceBindingContextIncomplete),
}

impl SourceBindingContextBuild {
    pub fn into_complete(self) -> Result<SourceBindingContextProjection, SourceContextError> {
        match self {
            Self::Complete(projection) => Ok(projection),
            Self::Incomplete(_) => Err(SourceContextError::IncompleteRecovery),
        }
    }
}

/// Complete transaction ready for `TypedAst` installation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceBindingContextProjection {
    handoff: SourceBindingContextHandoff,
}

impl SourceBindingContextProjection {
    pub const fn handoff(&self) -> &SourceBindingContextHandoff {
        &self.handoff
    }

    pub const fn local_contexts(&self) -> &LocalTypeContextTable {
        self.handoff.local_contexts()
    }

    pub fn into_handoff(self) -> SourceBindingContextHandoff {
        self.handoff
    }
}

/// Incomplete recovered context. It cannot be installed in a typed AST.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceBindingContextIncomplete {
    binding_env: BindingEnv,
    recovered_shell: DeclarationShellId,
    recovered_context: BindingContextId,
    diagnostic: BindingDiagnosticId,
}

impl SourceBindingContextIncomplete {
    pub const fn binding_env(&self) -> &BindingEnv {
        &self.binding_env
    }

    pub const fn recovered_shell(&self) -> DeclarationShellId {
        self.recovered_shell
    }

    pub const fn recovered_context(&self) -> BindingContextId {
        self.recovered_context
    }

    pub const fn diagnostic(&self) -> BindingDiagnosticId {
        self.diagnostic
    }
}

/// Immutable final source/binding-context table bundle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceBindingContextHandoff {
    source_id: SourceId,
    module_id: ModuleId,
    binding_env: BindingEnv,
    local_contexts: LocalTypeContextTable,
    items: SourceItemTable,
    declarations: SourceDeclarationTable,
    context_links: SourceContextLinkTable,
}

impl SourceBindingContextHandoff {
    pub const fn source_id(&self) -> SourceId {
        self.source_id
    }

    pub const fn module_id(&self) -> &ModuleId {
        &self.module_id
    }

    pub const fn binding_env(&self) -> &BindingEnv {
        &self.binding_env
    }

    pub const fn local_contexts(&self) -> &LocalTypeContextTable {
        &self.local_contexts
    }

    pub const fn items(&self) -> &SourceItemTable {
        &self.items
    }

    pub const fn declarations(&self) -> &SourceDeclarationTable {
        &self.declarations
    }

    pub const fn context_links(&self) -> &SourceContextLinkTable {
        &self.context_links
    }

    pub fn debug_text(&self) -> String {
        let mut output = String::from("source-binding-context-debug-v1\n");
        output.push_str("module: ");
        output.push_str(self.module_id.path().as_str());
        output.push('\n');
        for (id, item) in self.items.iter() {
            let _ = writeln!(
                output,
                "item#{} shell={} ordinal={} role={} range={}..{} parent={} context={} local_context={} predecessor={}",
                id.index(),
                item.shell.index(),
                item.shell_ordinal,
                item_role_key(item.role),
                item.source_range.start,
                item.source_range.end,
                item.parent
                    .map_or_else(|| "none".to_owned(), |value| value.index().to_string()),
                item.binding_context.index(),
                item.local_context.index(),
                item.predecessor
                    .map_or_else(|| "none".to_owned(), |value| value.index().to_string()),
            );
        }
        for (id, declaration) in self.declarations.iter() {
            let _ = writeln!(
                output,
                "declaration#{} item={} binding={} ordinal={} role={} range={}..{} type_range={}..{} context={} local_context={} shadowed={} predecessor={}",
                id.index(),
                declaration.item.index(),
                declaration.binding.index(),
                declaration.source_ordinal,
                binding_role_key(&declaration.role),
                declaration.declaration_range.start,
                declaration.declaration_range.end,
                declaration.written_type_range.start,
                declaration.written_type_range.end,
                declaration.binding_context.index(),
                declaration.local_context.index(),
                declaration
                    .shadowed_binding
                    .map_or_else(|| "none".to_owned(), |value| value.index().to_string()),
                declaration
                    .predecessor
                    .map_or_else(|| "none".to_owned(), |value| value.index().to_string()),
            );
        }
        for (id, link) in self.context_links.iter() {
            let _ = writeln!(
                output,
                "context-link#{} binding_context={} local_context={} item={}",
                id,
                link.binding_context.index(),
                link.local_context.index(),
                link.item
                    .map_or_else(|| "module".to_owned(), |value| value.index().to_string()),
            );
        }
        output
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SourceItemTable {
    entries: Arc<Vec<SourceItem>>,
}

impl SourceItemTable {
    pub fn get(&self, id: SourceItemId) -> Option<&SourceItem> {
        self.entries.get(id.index())
    }

    pub fn iter(&self) -> impl Iterator<Item = (SourceItemId, &SourceItem)> {
        self.entries.iter().map(|entry| (entry.id, entry))
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceItem {
    pub id: SourceItemId,
    pub shell: DeclarationShellId,
    pub shell_ordinal: usize,
    pub role: SourceItemRole,
    pub source_range: SourceRange,
    pub parent: Option<DeclarationShellId>,
    pub visibility: SourceItemVisibility,
    pub site: TypedSiteRef,
    pub local_scope: Option<LocalTermScope>,
    pub recovery: SourceItemRecovery,
    pub binding_context: BindingContextId,
    pub local_context: LocalTypeContextId,
    pub predecessor: Option<SourceItemId>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SourceDeclarationTable {
    entries: Arc<Vec<SourceDeclaration>>,
}

impl SourceDeclarationTable {
    pub fn get(&self, id: SourceDeclarationId) -> Option<&SourceDeclaration> {
        self.entries.get(id.index())
    }

    pub fn iter(&self) -> impl Iterator<Item = (SourceDeclarationId, &SourceDeclaration)> {
        self.entries.iter().map(|entry| (entry.id, entry))
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceDeclaration {
    pub id: SourceDeclarationId,
    pub item: SourceItemId,
    pub binding: BindingId,
    pub source_ordinal: usize,
    pub spelling: String,
    pub declaration_range: SourceRange,
    pub written_type_range: SourceRange,
    pub site: TypedSiteRef,
    pub role: SourceBindingSiteRole,
    pub binding_context: BindingContextId,
    pub local_context: LocalTypeContextId,
    pub shadowed_binding: Option<BindingId>,
    pub predecessor: Option<SourceDeclarationId>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SourceContextLinkTable {
    entries: Arc<Vec<SourceContextLink>>,
}

impl SourceContextLinkTable {
    pub fn get(&self, binding_context: BindingContextId) -> Option<&SourceContextLink> {
        self.entries.get(binding_context.index())
    }

    pub fn iter(&self) -> impl Iterator<Item = (usize, &SourceContextLink)> {
        self.entries.iter().enumerate()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceContextLink {
    pub binding_context: BindingContextId,
    pub local_context: LocalTypeContextId,
    pub item: Option<SourceItemId>,
}

/// Builds and validates Task-248 source/binding-context projections.
pub struct SourceBindingContextProducer;

impl SourceBindingContextProducer {
    pub fn build(
        input: SourceBindingContextInput,
    ) -> Result<SourceBindingContextBuild, SourceContextError> {
        let validated = validate_input(&input)?;
        build_projection(input, validated)
    }

    /// Installs source context from an admitted original-source theorem check.
    pub fn build_source_theorem_equalities(
        source: &SurfaceResolvedArena,
        symbols: &SymbolEnv,
        scope: &ResolvedVariableScope,
    ) -> Result<
        (
            BindingEnv,
            crate::type_checker::TermFormulaInferenceOutput,
            crate::typed_ast::TypedAst,
            Vec<crate::resolved_typed_ast::ExpressionMetadataInput>,
        ),
        String,
    > {
        use crate::typed_ast::{TypedAst, TypedAstParts};
        let (bindings, inference, typed, expressions) =
            TermFormulaChecker::check_source_theorem_equalities_with_scoped_inference(
                source, symbols, scope,
            )?;
        let invalid = || "theorems.equality.invalid_source_context_association".to_owned();
        let shells = source_declaration_shells(source, symbols)?;
        if shells.declarations().is_empty() || !shells.exports().is_empty() {
            return Err(invalid());
        }
        let typed_for = typed
            .nodes()
            .iter()
            .map(|(id, node)| {
                node.resolved_node
                    .map(|resolved| (resolved, id))
                    .ok_or_else(invalid)
            })
            .collect::<Result<BTreeMap<_, _>, _>>()?;
        if typed_for.len() != typed.nodes().len() {
            return Err(invalid());
        }
        let mut local_for_binding = BTreeMap::new();
        let mut used_local = BTreeSet::new();
        for (binding_id, context) in bindings.contexts().iter() {
            let mut matches = typed.contexts().iter().filter(|(_, local)| {
                if local.parent
                    != context
                        .parent
                        .and_then(|id| local_for_binding.get(&id).copied())
                {
                    return false;
                }
                let Some(node) = typed.nodes().node(local.owner.node()) else {
                    return false;
                };
                let Some(resolved) = node.resolved_node else {
                    return false;
                };
                let Some(actual) = source.arena().node(resolved) else {
                    return false;
                };
                let kind = node.kind.as_str();
                let expected = match (&context.owner, context.layer, local.layer) {
                    (
                        BindingContextOwner::Module,
                        BindingContextLayer::Module,
                        TypeContextLayer::Module,
                    ) if kind == "Root" && resolved == source.arena().root() => return true,
                    (
                        BindingContextOwner::SourceFormula { source_range },
                        BindingContextLayer::Expression,
                        TypeContextLayer::Expression,
                    ) if matches!(
                        kind,
                        "QuantifiedFormula(Universal)" | "QuantifiedFormula(Existential)"
                    ) && kind == format!("{:?}", actual.kind()) =>
                    {
                        source_range
                    }
                    (
                        BindingContextOwner::SourceStatement { source_range },
                        BindingContextLayer::Proof,
                        TypeContextLayer::Proof,
                    ) if kind == "ProofBlock" => source_range,
                    _ => return false,
                };
                actual.origin().anchor() == &SourceAnchor::Range(*expected)
            });
            let (local_id, _) = matches.next().ok_or_else(invalid)?;
            if matches.next().is_some() || !used_local.insert(local_id) {
                return Err(invalid());
            }
            local_for_binding.insert(binding_id, local_id);
        }
        if used_local.len() != typed.contexts().len() {
            return Err(invalid());
        }
        let root = bindings
            .contexts()
            .get(BindingContextId::new(0))
            .ok_or_else(invalid)?;
        if root.parent.is_some() || root.owner != BindingContextOwner::Module {
            return Err(invalid());
        }
        let mut items = SourceItemTable::default();
        for shell in shells.declarations() {
            let role = match shell.kind() {
                DeclarationShellKind::Reserve => SourceItemRole::Reserve,
                DeclarationShellKind::Theorem => SourceItemRole::Theorem,
                DeclarationShellKind::Lemma => SourceItemRole::Lemma,
                _ => return Err(invalid()),
            };
            let visibility = match shell.visibility().state() {
                DeclarationShellVisibilityState::Unspecified => SourceItemVisibility::Unspecified,
                DeclarationShellVisibilityState::Public => SourceItemVisibility::Public,
                DeclarationShellVisibilityState::Private => SourceItemVisibility::Private,
                _ => return Err(invalid()),
            };
            if shell.parent().is_some()
                || shell.recovered()
                || shell.module() != source.module()
                || shell.range().source_id != source.source_id()
            {
                return Err(invalid());
            }
            let resolved = source
                .resolved_node_for(shell.node_id())
                .ok_or_else(invalid)?;
            let site = TypedSiteRef::Node(*typed_for.get(&resolved).ok_or_else(invalid)?);
            let node = typed.nodes().node(site.node()).ok_or_else(invalid)?;
            let local_context = node.links.context.ok_or_else(invalid)?;
            let binding_context = local_for_binding
                .iter()
                .find_map(|(binding, local)| (*local == local_context).then_some(*binding))
                .ok_or_else(invalid)?;
            if node.anchor != SourceAnchor::Range(shell.range())
                || node.kind.as_str()
                    != match role {
                        SourceItemRole::Reserve => "ReserveItem",
                        SourceItemRole::Theorem => "TheoremItem",
                        SourceItemRole::Lemma => "LemmaItem",
                        _ => return Err(invalid()),
                    }
                || items
                    .iter()
                    .any(|(_, item)| item.site == site || item.shell == shell.id())
            {
                return Err(invalid());
            }
            let id = SourceItemId::new(items.len());
            Arc::make_mut(&mut items.entries).push(SourceItem {
                id,
                shell: shell.id(),
                shell_ordinal: shell.ordinal(),
                role,
                source_range: shell.range(),
                parent: shell.parent(),
                visibility,
                site,
                local_scope: None,
                recovery: SourceItemRecovery::Normal,
                binding_context,
                local_context,
                predecessor: id.index().checked_sub(1).map(SourceItemId::new),
            });
        }
        let mut context_links = SourceContextLinkTable::default();
        for (binding_context, context) in bindings.contexts().iter() {
            let local_context = *local_for_binding
                .get(&binding_context)
                .ok_or_else(invalid)?;
            let item = if binding_context.index() == 0 {
                None
            } else {
                let range = match context.owner {
                    BindingContextOwner::SourceFormula { source_range }
                    | BindingContextOwner::SourceStatement { source_range } => source_range,
                    _ => return Err(invalid()),
                };
                let mut matching = items
                    .iter()
                    .filter(|(_, row)| range_contains(row.source_range, range));
                let (id, _) = matching.next().ok_or_else(invalid)?;
                if matching.next().is_some() {
                    return Err(invalid());
                }
                Some(id)
            };
            if context_links.len() != binding_context.index() {
                return Err(invalid());
            }
            Arc::make_mut(&mut context_links.entries).push(SourceContextLink {
                binding_context,
                local_context,
                item,
            });
        }
        let mut declarations = SourceDeclarationTable::default();
        let mut seen_bindings = BTreeSet::new();
        for original in scope.bindings() {
            let role = match original.kind() {
                SourceVariableBindingKind::Reserve => SourceBindingSiteRole::ReserveDefault,
                SourceVariableBindingKind::Quantifier => SourceBindingSiteRole::QuantifierBinder,
                SourceVariableBindingKind::Let => SourceBindingSiteRole::ProofLet,
                _ => return Err(invalid()),
            };
            let mut matching = bindings.bindings().iter().filter(|(_, entry)| {
                entry.kind == match role {
                    SourceBindingSiteRole::ReserveDefault => BindingKind::ReservedVariable,
                    SourceBindingSiteRole::QuantifierBinder => BindingKind::QuantifierBinder,
                    _ => BindingKind::LetBinding,
                } && entry.spelling == original.spelling()
                    && entry.declaration_range == original.range()
                    && entry.visible_after_ordinal == original.ordinal()
                    && (matches!(&entry.identity, BinderIdentity::ResolverLocal { scope, ordinal, declaration_range }
                        if scope == original.scope() && *ordinal == original.ordinal() && *declaration_range == original.range()) || matches!(&entry.identity, BinderIdentity::ReservedVariable { spelling, declaration_range } if role == SourceBindingSiteRole::ReserveDefault && spelling == original.spelling() && *declaration_range == original.range()))
            });
            let (binding, entry) = matching.next().ok_or_else(invalid)?;
            if matching.next().is_some() || !seen_bindings.insert(binding) {
                return Err(invalid());
            }
            let mut owners = items
                .iter()
                .filter(|(_, row)| range_contains(row.source_range, original.range()));
            let (item, _) = owners.next().ok_or_else(invalid)?;
            if owners.next().is_some() {
                return Err(invalid());
            }
            let resolved = source
                .resolved_node_for(original.node())
                .ok_or_else(invalid)?;
            let site = TypedSiteRef::Node(*typed_for.get(&resolved).ok_or_else(invalid)?);
            let node = typed.nodes().node(site.node()).ok_or_else(invalid)?;
            let local_context = *local_for_binding
                .get(&entry.owner_context)
                .ok_or_else(invalid)?;
            if node.anchor != SourceAnchor::Range(original.range())
                || node.links.context != Some(local_context)
                || context_links
                    .get(entry.owner_context)
                    .and_then(|link| link.item)
                    != (role != SourceBindingSiteRole::ReserveDefault).then_some(item)
            {
                return Err(invalid());
            }
            let mut segments = source.arena().iter().filter(|(id, row)| {
                let kind = typed_for
                    .get(id)
                    .and_then(|id| typed.nodes().node(*id))
                    .map(|row| row.kind.as_str());
                matches!(
                    kind,
                    Some(
                        "ReserveSegment" | "QuantifierVariableSegment" | "QualifiedVariableSegment"
                    )
                ) && row.children().contains(&resolved)
            });
            let (_, segment) = segments.next().ok_or_else(invalid)?;
            if segments.next().is_some() {
                return Err(invalid());
            }
            let type_node = if let BindingTypeSite::Source(range) = entry.type_site {
                let mut matching = source.arena().iter().filter(|(id, row)| {
                    row.origin().anchor() == &SourceAnchor::Range(range)
                        && typed_for
                            .get(id)
                            .and_then(|id| typed.nodes().node(*id))
                            .is_some_and(|node| node.kind.as_str() == "TypeExpression")
                });
                let (id, _) = matching.next().ok_or_else(invalid)?;
                if matching.next().is_some() {
                    return Err(invalid());
                }
                id
            } else {
                *segment.children().last().ok_or_else(invalid)?
            };
            let type_row = source.arena().node(type_node).ok_or_else(invalid)?;
            if typed_for
                .get(&type_node)
                .and_then(|id| typed.nodes().node(*id))
                .map(|row| row.kind.as_str())
                != Some("TypeExpression")
            {
                return Err(invalid());
            }
            let SourceAnchor::Range(written_type_range) = type_row.origin().anchor() else {
                return Err(invalid());
            };
            let mut parent = bindings
                .contexts()
                .get(entry.owner_context)
                .ok_or_else(invalid)?
                .parent;
            let mut shadowed_binding = None;
            while let Some(id) = parent {
                if let Some(prior) = declarations.entries.iter().rev().find(|prior| {
                    prior.binding_context == id
                        && prior.spelling == original.spelling()
                        && prior.source_ordinal < original.ordinal()
                }) {
                    shadowed_binding = Some(prior.binding);
                    break;
                }
                parent = bindings.contexts().get(id).ok_or_else(invalid)?.parent;
            }
            let id = SourceDeclarationId::new(declarations.len());
            Arc::make_mut(&mut declarations.entries).push(SourceDeclaration {
                id,
                item,
                binding,
                source_ordinal: original.ordinal(),
                spelling: original.spelling().to_owned(),
                declaration_range: original.range(),
                written_type_range: *written_type_range,
                site,
                role,
                binding_context: entry.owner_context,
                local_context,
                shadowed_binding,
                predecessor: id.index().checked_sub(1).map(SourceDeclarationId::new),
            });
        }
        if seen_bindings.len() != bindings.bindings().len() {
            return Err(invalid());
        }
        let handoff = SourceBindingContextHandoff {
            source_id: source.source_id(),
            module_id: source.module().clone(),
            binding_env: bindings.clone(),
            local_contexts: typed.contexts().clone(),
            items,
            declarations,
            context_links,
        };
        let primary = typed.source_term().cloned().ok_or_else(invalid)?;
        let atomic = typed.source_atomic_formula().cloned().ok_or_else(invalid)?;
        let rebuilt = TypedAst::try_new(TypedAstParts {
            source_id: typed.source_id(),
            module_id: typed.module_id().clone(),
            resolved_root: typed.resolved_root(),
            source_context: Some(handoff),
            source_type: typed.source_type().cloned(),
            source_attribute: typed.source_attribute().cloned(),
            nodes: typed.nodes().clone(),
            contexts: typed.contexts().clone(),
            types: typed.types().clone(),
            facts: typed.facts().clone(),
            coercions: typed.coercions().clone(),
            initial_obligations: typed.initial_obligations().clone(),
            diagnostics: typed.diagnostics().clone(),
        })
        .and_then(|ast| ast.with_source_term(primary))
        .and_then(|ast| ast.with_source_atomic_formula(atomic))
        .map_err(|_| invalid())?;
        Ok((bindings, inference, rebuilt, expressions))
    }
}

#[derive(Debug)]
struct ValidatedInput {
    item_by_shell: BTreeMap<DeclarationShellId, usize>,
    context_ids: Vec<BindingContextId>,
    local_context_ids: Vec<LocalTypeContextId>,
}

fn validate_input(input: &SourceBindingContextInput) -> Result<ValidatedInput, SourceContextError> {
    if input.items.is_empty() {
        return Err(SourceContextError::MissingItems);
    }
    if input
        .items
        .iter()
        .any(|item| matches!(item.role, SourceItemRole::Theorem | SourceItemRole::Lemma))
        || input.bindings.iter().any(|binding| {
            matches!(
                binding.role,
                SourceBindingSiteRole::QuantifierBinder | SourceBindingSiteRole::ProofLet
            )
        })
    {
        return Err(SourceContextError::UnsupportedTaskShape);
    }
    let mut item_by_shell = BTreeMap::new();
    let mut sites = BTreeSet::from([input.module_site.clone()]);
    let mut context_ids = Vec::with_capacity(input.items.len());
    let mut local_context_ids = Vec::with_capacity(input.items.len());
    let mut next_context = 1;
    let mut recovered_item = None;
    let mut previous_start = None;

    for (index, item) in input.items.iter().enumerate() {
        let has_stale_ordinal = match item.role {
            SourceItemRole::PropertyImplementation => item.shell.index() != item.shell_ordinal,
            SourceItemRole::Reserve | SourceItemRole::DefinitionBlock => {
                item.shell_ordinal != index
            }
            SourceItemRole::Theorem | SourceItemRole::Lemma => unreachable!(),
        };
        if has_stale_ordinal {
            return Err(SourceContextError::StaleShellOrdinal { index });
        }
        if item.module_id != input.module_id {
            return Err(SourceContextError::ModuleMismatch { index });
        }
        if item.source_range.source_id != input.source_id {
            return Err(SourceContextError::ItemSourceMismatch { index });
        }
        if previous_start.is_some_and(|start| item.source_range.start < start) {
            return Err(SourceContextError::ReorderedItems { index });
        }
        previous_start = Some(item.source_range.start);
        if item_by_shell.insert(item.shell, index).is_some() {
            return Err(SourceContextError::DuplicateShell { index });
        }
        if !sites.insert(item.site.clone()) {
            return Err(SourceContextError::DuplicateTypedSite);
        }
        if item.visibility != SourceItemVisibility::Unspecified {
            return Err(SourceContextError::UnsupportedVisibility { index });
        }
        match item.role {
            SourceItemRole::Reserve => {
                if item.local_scope.is_some() || item.parent.is_some() {
                    return Err(SourceContextError::InvalidItemContext { index });
                }
                context_ids.push(BindingContextId::new(0));
                local_context_ids.push(LocalTypeContextId::new(0));
            }
            SourceItemRole::DefinitionBlock => {
                if item.parent.is_some() {
                    return Err(SourceContextError::InvalidParent { index });
                }
                if item.local_scope.is_none() {
                    return Err(SourceContextError::InvalidItemContext { index });
                }
                context_ids.push(BindingContextId::new(next_context));
                local_context_ids.push(LocalTypeContextId::new(next_context));
                next_context += 1;
            }
            SourceItemRole::PropertyImplementation => {
                if item.parent.is_some() {
                    return Err(SourceContextError::InvalidParent { index });
                }
                if item
                    .local_scope
                    .as_ref()
                    .is_none_or(|scope| scope.path().is_empty())
                {
                    return Err(SourceContextError::InvalidItemContext { index });
                }
                context_ids.push(BindingContextId::new(next_context));
                local_context_ids.push(LocalTypeContextId::new(next_context));
                next_context += 1;
            }
            SourceItemRole::Theorem | SourceItemRole::Lemma => unreachable!(),
        }
        if item.recovery == SourceItemRecovery::Recovered
            && (!matches!(
                item.role,
                SourceItemRole::DefinitionBlock | SourceItemRole::PropertyImplementation
            ) || recovered_item.replace(index).is_some())
        {
            return Err(SourceContextError::UnsupportedRecovery { index });
        }
    }

    for (index, item) in input.items.iter().enumerate() {
        if let Some(parent) = &item.parent {
            let Some(parent_index) = item_by_shell.get(parent).copied() else {
                return Err(SourceContextError::InvalidParent { index });
            };
            if parent_index >= index
                || !range_contains(input.items[parent_index].source_range, item.source_range)
            {
                return Err(SourceContextError::InvalidParent { index });
            }
        }
    }

    let mut binding_sites = BTreeSet::new();
    let mut binding_names = BTreeSet::new();
    let mut counts = vec![0usize; input.items.len()];
    let mut previous_item = 0;
    let mut previous_start = None;
    for (index, binding) in input.bindings.iter().enumerate() {
        if binding.source_ordinal != index {
            return Err(SourceContextError::StaleBindingOrdinal { index });
        }
        if binding.recovery != BindingRecoveryState::Normal {
            return Err(SourceContextError::RecoveredBinding { index });
        }
        if binding.spelling.is_empty() {
            return Err(SourceContextError::EmptyBindingSpelling { index });
        }
        if binding.declaration_range.source_id != input.source_id
            || binding.written_type_range.source_id != input.source_id
        {
            return Err(SourceContextError::BindingSourceMismatch { index });
        }
        if previous_start.is_some_and(|start| binding.declaration_range.start < start) {
            return Err(SourceContextError::ReorderedBindings { index });
        }
        previous_start = Some(binding.declaration_range.start);
        if !binding_sites.insert(binding.site.clone()) || !sites.insert(binding.site.clone()) {
            return Err(SourceContextError::DuplicateTypedSite);
        }
        let Some(item_index) = item_by_shell.get(&binding.shell).copied() else {
            return Err(SourceContextError::UnknownBindingShell { index });
        };
        if index != 0 && item_index < previous_item {
            return Err(SourceContextError::ReorderedBindings { index });
        }
        previous_item = item_index;
        let item = &input.items[item_index];
        if item.recovery == SourceItemRecovery::Recovered {
            return Err(SourceContextError::RecoveredItemClaimsBinding { index });
        }
        if !range_contains(item.source_range, binding.declaration_range)
            || !range_contains(item.source_range, binding.written_type_range)
        {
            return Err(SourceContextError::BindingRangeMismatch { index });
        }
        match (&item.role, &binding.context_owner, &binding.role) {
            (
                SourceItemRole::Reserve,
                SourceBindingContextOwner::Module,
                SourceBindingSiteRole::ReserveDefault,
            ) => {}
            (
                SourceItemRole::DefinitionBlock | SourceItemRole::PropertyImplementation,
                SourceBindingContextOwner::Shell(owner),
                SourceBindingSiteRole::DefinitionParameter { local },
            ) if owner == &item.shell => {
                if local.spelling() != binding.spelling
                    || local.declaration_range() != binding.declaration_range
                    || local.visible_after_ordinal() != binding.source_ordinal
                    || Some(local.scope()) != item.local_scope.as_ref()
                {
                    return Err(SourceContextError::StaleLocalIdentity { index });
                }
            }
            _ => return Err(SourceContextError::RoleMismatch { index }),
        }
        if matches!(
            &binding.role,
            SourceBindingSiteRole::DefinitionParameter { .. }
        ) && !binding_names.insert((context_ids[item_index], binding.spelling.clone()))
        {
            return Err(SourceContextError::DuplicateSameScopeBinding { index });
        }
        counts[item_index] += 1;
    }
    for (index, item) in input.items.iter().enumerate() {
        if item.recovery == SourceItemRecovery::Normal && counts[index] == 0 {
            return Err(SourceContextError::PartialItem { index });
        }
    }
    let is_profile_a = input.items.len() == 2
        && input.items[0].role == SourceItemRole::Reserve
        && input.items[1].role == SourceItemRole::DefinitionBlock
        && counts[0] == 1
        && (input.items[1].recovery != SourceItemRecovery::Normal || counts[1] == 1);
    let is_profile_b = input.items.len() == 1
        && input.items[0].role == SourceItemRole::DefinitionBlock
        && input.items[0].recovery == SourceItemRecovery::Normal
        && counts[0] == 2
        && input.bindings[0].declaration_range != input.bindings[1].declaration_range
        && input.bindings[0].written_type_range != input.bindings[1].written_type_range;
    let is_profile_c = input.items.len() == 1
        && input.items[0].role == SourceItemRole::PropertyImplementation
        && (input.items[0].recovery == SourceItemRecovery::Recovered || counts[0] == 1);
    if !is_profile_a && !is_profile_b && !is_profile_c {
        return Err(SourceContextError::UnsupportedTaskShape);
    }
    if is_profile_a
        && input.items[1].recovery == SourceItemRecovery::Normal
        && input.bindings[0].spelling != input.bindings[1].spelling
    {
        return Err(SourceContextError::MissingRequiredShadow);
    }

    Ok(ValidatedInput {
        item_by_shell,
        context_ids,
        local_context_ids,
    })
}

fn build_projection(
    input: SourceBindingContextInput,
    validated: ValidatedInput,
) -> Result<SourceBindingContextBuild, SourceContextError> {
    let mut binding_tables = BindingTable::new();
    let mut binding_ids_by_item = vec![Vec::new(); input.items.len()];
    let mut declaration_rows = Vec::with_capacity(input.bindings.len());
    let mut visible_by_context: BTreeMap<BindingContextId, Vec<BindingId>> = BTreeMap::new();
    visible_by_context.insert(BindingContextId::new(0), Vec::new());

    for (index, binding) in input.bindings.iter().enumerate() {
        let item_index = validated.item_by_shell[&binding.shell];
        let owner_context = validated.context_ids[item_index];
        let shadowed_binding =
            visible_for_item(item_index, &input, &validated, &visible_by_context)
                .into_iter()
                .rev()
                .find(|binding_id| {
                    binding_tables
                        .get(*binding_id)
                        .is_some_and(|entry| entry.spelling == binding.spelling)
                });
        let (kind, identity, status) = match &binding.role {
            SourceBindingSiteRole::ReserveDefault => (
                BindingKind::ReservedVariable,
                BinderIdentity::ReservedVariable {
                    spelling: binding.spelling.clone(),
                    declaration_range: binding.declaration_range,
                },
                BindingStatus::Reserved,
            ),
            SourceBindingSiteRole::DefinitionParameter { local } => (
                BindingKind::DefinitionParameter,
                BinderIdentity::ResolverLocal {
                    scope: local.scope().clone(),
                    ordinal: local.visible_after_ordinal(),
                    declaration_range: local.declaration_range(),
                },
                BindingStatus::Active,
            ),
            SourceBindingSiteRole::QuantifierBinder | SourceBindingSiteRole::ProofLet => {
                unreachable!()
            }
        };
        let binding_id = binding_tables.insert(BindingDraft {
            spelling: binding.spelling.clone(),
            kind,
            identity,
            owner_context,
            declaration_range: binding.declaration_range,
            visible_after_ordinal: binding.source_ordinal,
            type_site: BindingTypeSite::Source(binding.written_type_range),
            status,
            captured: CapturedFreeVariables::default(),
            diagnostics: Vec::new(),
            recovery: BindingRecoveryState::Normal,
        });
        binding_ids_by_item[item_index].push(binding_id);
        visible_by_context
            .entry(owner_context)
            .or_default()
            .push(binding_id);
        declaration_rows.push(SourceDeclaration {
            id: SourceDeclarationId::new(index),
            item: SourceItemId::new(item_index),
            binding: binding_id,
            source_ordinal: binding.source_ordinal,
            spelling: binding.spelling.clone(),
            declaration_range: binding.declaration_range,
            written_type_range: binding.written_type_range,
            site: binding.site.clone(),
            role: binding.role.clone(),
            binding_context: owner_context,
            local_context: validated.local_context_ids[item_index],
            shadowed_binding,
            predecessor: index.checked_sub(1).map(SourceDeclarationId::new),
        });
    }

    let module_bindings = input
        .items
        .iter()
        .enumerate()
        .filter(|(_, item)| item.role == SourceItemRole::Reserve)
        .flat_map(|(index, _)| binding_ids_by_item[index].iter().copied())
        .collect::<Vec<_>>();
    let mut contexts = BindingContextTable::new();
    contexts.insert(BindingContextDraft {
        owner: BindingContextOwner::Module,
        parent: None,
        layer: BindingContextLayer::Module,
        lexical_scope: None,
        bindings: module_bindings.clone(),
        visible_bindings: module_bindings.clone(),
        recovery: BindingContextRecovery::Normal,
    });

    let mut local_contexts = LocalTypeContextTable::new();
    local_contexts.insert(LocalTypeContextDraft {
        owner: input.module_site.clone(),
        parent: None,
        layer: TypeContextLayer::Module,
        bindings: binding_sites(&module_bindings, &declaration_rows),
        introduced_assumptions: Vec::new(),
        visible_facts: Vec::new(),
        recovery: ContextRecoveryState::Normal,
    });
    let mut context_links = vec![SourceContextLink {
        binding_context: BindingContextId::new(0),
        local_context: LocalTypeContextId::new(0),
        item: None,
    }];
    let mut diagnostics = BindingDiagnosticTable::new();
    let mut recovered_result = None;

    for (item_index, item) in input.items.iter().enumerate() {
        if !matches!(
            item.role,
            SourceItemRole::DefinitionBlock | SourceItemRole::PropertyImplementation
        ) {
            continue;
        }
        let binding_context = validated.context_ids[item_index];
        let local_context = validated.local_context_ids[item_index];
        let parent_item = item
            .parent
            .as_ref()
            .and_then(|parent| validated.item_by_shell.get(parent).copied());
        let parent_binding_context = parent_item
            .map(|index| validated.context_ids[index])
            .unwrap_or(BindingContextId::new(0));
        let parent_local_context = parent_item
            .map(|index| validated.local_context_ids[index])
            .unwrap_or(LocalTypeContextId::new(0));
        let mut visible =
            visible_context_bindings(parent_binding_context, &contexts, &module_bindings);
        visible.extend(binding_ids_by_item[item_index].iter().copied());
        let recovery = if item.recovery == SourceItemRecovery::Recovered {
            BindingContextRecovery::Recovered
        } else {
            BindingContextRecovery::Normal
        };
        contexts.insert(BindingContextDraft {
            owner: BindingContextOwner::DeclarationShell(item.shell),
            parent: Some(parent_binding_context),
            layer: BindingContextLayer::Declaration,
            lexical_scope: item.local_scope.clone(),
            bindings: binding_ids_by_item[item_index].clone(),
            visible_bindings: visible,
            recovery,
        });
        if item.recovery == SourceItemRecovery::Recovered {
            let diagnostic = diagnostics.insert(BindingDiagnosticDraft {
                source_range: Some(item.source_range),
                class: BindingDiagnosticClass::RecoveredContextBoundary,
                severity: BindingDiagnosticSeverity::Error,
                message_key: "checker.binding.source_context.recovered".to_owned(),
                recovery: BindingDiagnosticRecovery::Recovery,
            });
            recovered_result = Some((item.shell, binding_context, diagnostic));
        } else {
            local_contexts.insert(LocalTypeContextDraft {
                owner: item.site.clone(),
                parent: Some(parent_local_context),
                layer: TypeContextLayer::Declaration,
                bindings: binding_sites(&binding_ids_by_item[item_index], &declaration_rows),
                introduced_assumptions: Vec::new(),
                visible_facts: Vec::new(),
                recovery: ContextRecoveryState::Normal,
            });
            context_links.push(SourceContextLink {
                binding_context,
                local_context,
                item: Some(SourceItemId::new(item_index)),
            });
        }
    }

    let binding_env = BindingEnv::try_new(BindingEnvParts {
        source_id: input.source_id,
        module_id: input.module_id.clone(),
        contexts,
        bindings: binding_tables,
        diagnostics,
    })
    .map_err(|error| SourceContextError::BindingEnv(error.to_string()))?;

    if let Some((recovered_shell, recovered_context, diagnostic)) = recovered_result {
        return Ok(SourceBindingContextBuild::Incomplete(
            SourceBindingContextIncomplete {
                binding_env,
                recovered_shell,
                recovered_context,
                diagnostic,
            },
        ));
    }

    let items = input
        .items
        .into_iter()
        .enumerate()
        .map(|(index, item)| SourceItem {
            id: SourceItemId::new(index),
            shell: item.shell,
            shell_ordinal: item.shell_ordinal,
            role: item.role,
            source_range: item.source_range,
            parent: item.parent,
            visibility: item.visibility,
            site: item.site,
            local_scope: item.local_scope,
            recovery: item.recovery,
            binding_context: validated.context_ids[index],
            local_context: validated.local_context_ids[index],
            predecessor: index.checked_sub(1).map(SourceItemId::new),
        })
        .collect();
    let handoff = SourceBindingContextHandoff {
        source_id: input.source_id,
        module_id: input.module_id,
        binding_env,
        local_contexts,
        items: SourceItemTable {
            entries: Arc::new(items),
        },
        declarations: SourceDeclarationTable {
            entries: Arc::new(declaration_rows),
        },
        context_links: SourceContextLinkTable {
            entries: Arc::new(context_links),
        },
    };
    Ok(SourceBindingContextBuild::Complete(
        SourceBindingContextProjection { handoff },
    ))
}

fn visible_for_item(
    item_index: usize,
    input: &SourceBindingContextInput,
    validated: &ValidatedInput,
    visible_by_context: &BTreeMap<BindingContextId, Vec<BindingId>>,
) -> Vec<BindingId> {
    let item = &input.items[item_index];
    let parent_context = item
        .parent
        .as_ref()
        .and_then(|parent| validated.item_by_shell.get(parent).copied())
        .map(|index| validated.context_ids[index])
        .unwrap_or(BindingContextId::new(0));
    visible_by_context
        .get(&parent_context)
        .cloned()
        .unwrap_or_default()
}

fn visible_context_bindings(
    context: BindingContextId,
    contexts: &BindingContextTable,
    module_bindings: &[BindingId],
) -> Vec<BindingId> {
    contexts
        .get(context)
        .map(|entry| entry.visible_bindings.clone())
        .unwrap_or_else(|| module_bindings.to_vec())
}

fn binding_sites(
    bindings: &[BindingId],
    declarations: &[SourceDeclaration],
) -> Vec<BindingTypeRef> {
    bindings
        .iter()
        .filter_map(|binding| {
            declarations
                .iter()
                .find(|declaration| declaration.binding == *binding)
                .map(|declaration| BindingTypeRef::Site(declaration.site.clone()))
        })
        .collect()
}

fn range_contains(outer: SourceRange, inner: SourceRange) -> bool {
    outer.source_id == inner.source_id && outer.start <= inner.start && inner.end <= outer.end
}

fn item_role_key(role: SourceItemRole) -> &'static str {
    match role {
        SourceItemRole::Reserve => "reserve",
        SourceItemRole::DefinitionBlock => "definition-block",
        SourceItemRole::PropertyImplementation => "property-implementation",
        SourceItemRole::Theorem => "theorem",
        SourceItemRole::Lemma => "lemma",
    }
}

fn binding_role_key(role: &SourceBindingSiteRole) -> &'static str {
    match role {
        SourceBindingSiteRole::ReserveDefault => "reserve-default",
        SourceBindingSiteRole::DefinitionParameter { .. } => "definition-parameter",
        SourceBindingSiteRole::QuantifierBinder => "quantifier-binder",
        SourceBindingSiteRole::ProofLet => "proof-let",
    }
}

/// Validation failure for a source/binding-context transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourceContextError {
    MissingItems,
    UnsupportedTaskShape,
    DuplicateShell { index: usize },
    StaleShellOrdinal { index: usize },
    ReorderedItems { index: usize },
    ModuleMismatch { index: usize },
    ItemSourceMismatch { index: usize },
    InvalidParent { index: usize },
    UnsupportedVisibility { index: usize },
    InvalidItemContext { index: usize },
    UnsupportedRecovery { index: usize },
    DuplicateTypedSite,
    StaleBindingOrdinal { index: usize },
    ReorderedBindings { index: usize },
    EmptyBindingSpelling { index: usize },
    BindingSourceMismatch { index: usize },
    UnknownBindingShell { index: usize },
    BindingRangeMismatch { index: usize },
    RoleMismatch { index: usize },
    StaleLocalIdentity { index: usize },
    DuplicateSameScopeBinding { index: usize },
    RecoveredBinding { index: usize },
    RecoveredItemClaimsBinding { index: usize },
    PartialItem { index: usize },
    MissingRequiredShadow,
    BindingEnv(String),
    IncompleteRecovery,
}

impl fmt::Display for SourceContextError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingItems => formatter.write_str("source context requires source items"),
            Self::UnsupportedTaskShape => {
                formatter.write_str("source context is outside the Task 248 shape")
            }
            Self::DuplicateShell { index } => {
                write!(formatter, "source item {index} duplicates a shell")
            }
            Self::StaleShellOrdinal { index } => {
                write!(formatter, "source item {index} has a stale shell ordinal")
            }
            Self::ReorderedItems { index } => write!(formatter, "source item {index} is reordered"),
            Self::ModuleMismatch { index } => {
                write!(formatter, "source item {index} uses another module")
            }
            Self::ItemSourceMismatch { index } => {
                write!(formatter, "source item {index} uses another source")
            }
            Self::InvalidParent { index } => {
                write!(formatter, "source item {index} has an invalid parent")
            }
            Self::UnsupportedVisibility { index } => {
                write!(formatter, "source item {index} has unsupported visibility")
            }
            Self::InvalidItemContext { index } => write!(
                formatter,
                "source item {index} has an invalid context payload"
            ),
            Self::UnsupportedRecovery { index } => {
                write!(formatter, "source item {index} has unsupported recovery")
            }
            Self::DuplicateTypedSite => {
                formatter.write_str("source context contains a duplicate typed site")
            }
            Self::StaleBindingOrdinal { index } => {
                write!(formatter, "source binding {index} has a stale ordinal")
            }
            Self::ReorderedBindings { index } => {
                write!(formatter, "source binding {index} is reordered")
            }
            Self::EmptyBindingSpelling { index } => {
                write!(formatter, "source binding {index} has empty spelling")
            }
            Self::BindingSourceMismatch { index } => {
                write!(formatter, "source binding {index} uses another source")
            }
            Self::UnknownBindingShell { index } => {
                write!(formatter, "source binding {index} has an unknown shell")
            }
            Self::BindingRangeMismatch { index } => write!(
                formatter,
                "source binding {index} is outside its shell range"
            ),
            Self::RoleMismatch { index } => write!(
                formatter,
                "source binding {index} has a wrong role or context"
            ),
            Self::StaleLocalIdentity { index } => {
                write!(formatter, "source binding {index} has stale local identity")
            }
            Self::DuplicateSameScopeBinding { index } => write!(
                formatter,
                "source binding {index} duplicates a same-scope binding"
            ),
            Self::RecoveredBinding { index } => {
                write!(formatter, "source binding {index} is recovered")
            }
            Self::RecoveredItemClaimsBinding { index } => write!(
                formatter,
                "source binding {index} belongs to a recovered item"
            ),
            Self::PartialItem { index } => {
                write!(formatter, "source item {index} has no binding payload")
            }
            Self::MissingRequiredShadow => {
                formatter.write_str("source context is missing the required binding shadow")
            }
            Self::BindingEnv(error) => write!(formatter, "invalid binding environment: {error}"),
            Self::IncompleteRecovery => {
                formatter.write_str("recovered source context is incomplete")
            }
        }
    }
}

impl Error for SourceContextError {}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::typed_ast::{
        CoercionTable, InitialObligationTable, TypeDiagnosticTable, TypeFactTable, TypeTable,
        TypedArena, TypedAst, TypedAstParts, TypedNode, TypedNodeId, TypedNodeLinks,
    };
    use mizar_resolve::declarations::{DeclarationShellCollector, DeclarationShellKind};
    use mizar_syntax as syntax;

    #[derive(Debug, Clone)]
    struct Task248PFixture {
        source: SourceId,
        module: ModuleId,
        shell: DeclarationShellId,
        input: SourceBindingContextInput,
    }

    fn task_248p_range(source: SourceId, start: usize, end: usize) -> SourceRange {
        SourceRange {
            source_id: source,
            start,
            end,
        }
    }

    fn task_248p_fixture() -> Task248PFixture {
        use mizar_session::SessionIdAllocator as _;

        let snapshot = mizar_session::BuildSnapshotId::from_published_schema_str(&format!(
            "mizar-session-build-snapshot-v1:{}",
            "44".repeat(32)
        ))
        .expect("Task 248P snapshot");
        let source = mizar_session::InMemorySessionIdAllocator::new()
            .next_source_id(snapshot)
            .expect("Task 248P source id");
        let module = ModuleId::new(
            mizar_session::PackageId::new("pkg"),
            mizar_session::ModulePath::new("task248p.property_context"),
        );

        let mut builder = syntax::SurfaceAstBuilder::new(source);
        let mode = builder.add_node(
            syntax::SurfaceNodeKind::ModeDefinition,
            task_248p_range(source, 2, 10),
            Vec::new(),
        );
        let definition = builder.add_node(
            syntax::SurfaceNodeKind::DefinitionBlockItem,
            task_248p_range(source, 0, 20),
            vec![mode],
        );
        let parameter = builder.add_node(
            syntax::SurfaceNodeKind::DefinitionParameter,
            task_248p_range(source, 22, 36),
            Vec::new(),
        );
        let property = builder.add_node(
            syntax::SurfaceNodeKind::PropertyImplementation,
            task_248p_range(source, 20, 80),
            vec![parameter],
        );
        let root = builder.add_node(
            syntax::SurfaceNodeKind::Root,
            task_248p_range(source, 0, 80),
            vec![definition, property],
        );
        let ast = builder.finish(Some(root), None);
        let shells = DeclarationShellCollector::new(&ast, &module).collect();
        assert_eq!(
            shells
                .declarations()
                .iter()
                .map(|shell| shell.kind())
                .collect::<Vec<_>>(),
            vec![
                DeclarationShellKind::DefinitionBlock,
                DeclarationShellKind::ModeDefinition,
                DeclarationShellKind::PropertyImplementation,
            ]
        );
        let shell = shells.declarations()[2].id();
        assert_eq!(shell.index(), 2);
        assert_eq!(shells.declarations()[2].ordinal(), 2);
        assert_eq!(
            shells.declarations()[2].range(),
            task_248p_range(source, 20, 80)
        );
        assert_eq!(shells.declarations()[2].parent(), None);

        let scope = LocalTermScope::new(vec![2]);
        let declaration_range = task_248p_range(source, 24, 25);
        let input = SourceBindingContextInput {
            source_id: source,
            module_id: module.clone(),
            module_site: TypedSiteRef::Node(TypedNodeId::new(0)),
            items: vec![SourceItemInput {
                shell,
                shell_ordinal: 2,
                role: SourceItemRole::PropertyImplementation,
                module_id: module.clone(),
                source_range: task_248p_range(source, 20, 80),
                parent: None,
                visibility: SourceItemVisibility::Unspecified,
                site: TypedSiteRef::Node(TypedNodeId::new(1)),
                local_scope: Some(scope.clone()),
                recovery: SourceItemRecovery::Normal,
            }],
            bindings: vec![SourceBindingSiteInput {
                shell,
                context_owner: SourceBindingContextOwner::Shell(shell),
                source_ordinal: 0,
                spelling: "M".to_owned(),
                declaration_range,
                written_type_range: task_248p_range(source, 29, 35),
                site: TypedSiteRef::Node(TypedNodeId::new(2)),
                role: SourceBindingSiteRole::DefinitionParameter {
                    local: LocalTermBinding::new("M", scope, declaration_range, 0),
                },
                recovery: BindingRecoveryState::Normal,
            }],
        };
        Task248PFixture {
            source,
            module,
            shell,
            input,
        }
    }

    fn task_248p_typed_parts(
        fixture: &Task248PFixture,
        handoff: SourceBindingContextHandoff,
    ) -> TypedAstParts {
        let nodes = TypedArena::try_new(
            Some(TypedNodeId::new(0)),
            vec![
                TypedNode::new(
                    "source.module",
                    mizar_session::SourceAnchor::Range(task_248p_range(fixture.source, 0, 80)),
                )
                .with_children(vec![TypedNodeId::new(1)])
                .with_links(TypedNodeLinks {
                    context: Some(LocalTypeContextId::new(0)),
                    ..TypedNodeLinks::default()
                }),
                TypedNode::new(
                    "source.property-implementation",
                    mizar_session::SourceAnchor::Range(task_248p_range(fixture.source, 20, 80)),
                )
                .with_children(vec![TypedNodeId::new(2)])
                .with_links(TypedNodeLinks {
                    context: Some(LocalTypeContextId::new(1)),
                    ..TypedNodeLinks::default()
                }),
                TypedNode::new(
                    "source.definition-parameter",
                    mizar_session::SourceAnchor::Range(task_248p_range(fixture.source, 24, 25)),
                )
                .with_links(TypedNodeLinks {
                    context: Some(LocalTypeContextId::new(1)),
                    ..TypedNodeLinks::default()
                }),
            ],
        )
        .expect("Task 248P typed arena");
        TypedAstParts {
            source_id: fixture.source,
            module_id: fixture.module.clone(),
            resolved_root: None,
            source_context: Some(handoff.clone()),
            source_type: None,
            source_attribute: None,
            nodes,
            contexts: handoff.local_contexts().clone(),
            types: TypeTable::new(),
            facts: TypeFactTable::new(),
            coercions: CoercionTable::new(),
            initial_obligations: InitialObligationTable::new(),
            diagnostics: TypeDiagnosticTable::new(),
        }
    }

    #[test]
    fn task257b5_native_coherent_local_context_permutation_is_replayed() {
        use crate::typed_ast::tests::*;
        task257b5_native_case(
            TASK257B5_NATIVE_TEXT,
            |installed, mut parts, primary, mut expressions, _| {
                let installed = installed.unwrap();
                let old = parts
                    .contexts
                    .iter()
                    .map(|(_, context)| context.clone())
                    .collect::<Vec<_>>();
                assert_eq!(old[1].parent, old[2].parent);
                let mut contexts = LocalTypeContextTable::new();
                let mut ids = BTreeMap::new();
                for index in [0, 2, 1, 3, 4] {
                    let context = &old[index];
                    let id = contexts.insert(LocalTypeContextDraft {
                        owner: context.owner.clone(),
                        parent: context.parent,
                        layer: context.layer,
                        bindings: context.bindings.clone(),
                        introduced_assumptions: context.introduced_assumptions.clone(),
                        visible_facts: context.visible_facts.clone(),
                        recovery: context.recovery,
                    });
                    ids.insert(context.id, id);
                }
                let mut nodes = parts
                    .nodes
                    .iter()
                    .map(|(_, node)| node.clone())
                    .collect::<Vec<_>>();
                for node in &mut nodes {
                    node.links.context = node.links.context.map(|id| ids[&id]);
                }
                parts.nodes = TypedArena::try_new(parts.nodes.root(), nodes).unwrap();
                parts.contexts = contexts;
                let context = parts.source_context.as_mut().unwrap();
                context.local_contexts = parts.contexts.clone();
                for link in Arc::make_mut(&mut context.context_links.entries) {
                    link.local_context = ids[&link.local_context];
                }
                for declaration in Arc::make_mut(&mut context.declarations.entries) {
                    declaration.local_context = ids[&declaration.local_context];
                }
                for item in Arc::make_mut(&mut context.items.entries) {
                    item.local_context = ids[&item.local_context];
                }
                for expression in &mut expressions {
                    expression.local_context = expression.local_context.map(|id| ids[&id]);
                }
                let (lower, final_result) =
                    task257b5_native_forged_replay(installed, parts, primary, expressions);
                lower.unwrap();
                assert!(final_result.is_err());
            },
        );
    }

    #[test]
    fn property_implementation_profile_builds_exact_context() {
        let fixture = task_248p_fixture();
        let projection = SourceBindingContextProducer::build(fixture.input.clone())
            .expect("Task 248P context build")
            .into_complete()
            .expect("Task 248P complete context");
        let handoff = projection.handoff();
        assert_eq!(handoff.items().len(), 1);
        assert_eq!(handoff.declarations().len(), 1);
        assert_eq!(handoff.binding_env().bindings().len(), 1);
        assert_eq!(handoff.binding_env().contexts().len(), 2);
        assert_eq!(handoff.local_contexts().len(), 2);
        assert_eq!(handoff.context_links().len(), 2);
        assert_eq!(handoff.binding_env().diagnostics().len(), 0);

        let item = handoff.items().get(SourceItemId::new(0)).expect("item 0");
        assert_eq!(item.id, SourceItemId::new(0));
        assert_eq!(item.shell, fixture.shell);
        assert_eq!(item.shell_ordinal, 2);
        assert_eq!(item.role, SourceItemRole::PropertyImplementation);
        assert_eq!(item.source_range, task_248p_range(fixture.source, 20, 80));
        assert_eq!(item.parent, None);
        assert_eq!(item.visibility, SourceItemVisibility::Unspecified);
        assert_eq!(item.site, TypedSiteRef::Node(TypedNodeId::new(1)));
        assert_eq!(item.local_scope, Some(LocalTermScope::new(vec![2])));
        assert_eq!(item.recovery, SourceItemRecovery::Normal);
        assert_eq!(item.binding_context, BindingContextId::new(1));
        assert_eq!(item.local_context, LocalTypeContextId::new(1));
        assert_eq!(item.predecessor, None);

        let declaration = handoff
            .declarations()
            .get(SourceDeclarationId::new(0))
            .expect("declaration 0");
        assert_eq!(declaration.id, SourceDeclarationId::new(0));
        assert_eq!(declaration.item, SourceItemId::new(0));
        assert_eq!(declaration.binding, BindingId::new(0));
        assert_eq!(declaration.source_ordinal, 0);
        assert_eq!(declaration.spelling, "M");
        assert_eq!(
            declaration.declaration_range,
            task_248p_range(fixture.source, 24, 25)
        );
        assert_eq!(
            declaration.written_type_range,
            task_248p_range(fixture.source, 29, 35)
        );
        assert_eq!(declaration.site, TypedSiteRef::Node(TypedNodeId::new(2)));
        assert_eq!(
            declaration.role,
            SourceBindingSiteRole::DefinitionParameter {
                local: LocalTermBinding::new(
                    "M",
                    LocalTermScope::new(vec![2]),
                    task_248p_range(fixture.source, 24, 25),
                    0,
                ),
            }
        );
        assert_eq!(declaration.binding_context, BindingContextId::new(1));
        assert_eq!(declaration.local_context, LocalTypeContextId::new(1));
        assert_eq!(declaration.shadowed_binding, None);
        assert_eq!(declaration.predecessor, None);
        let binding = handoff
            .binding_env()
            .bindings()
            .get(declaration.binding)
            .expect("binding 0");
        assert_eq!(binding.id, BindingId::new(0));
        assert_eq!(binding.spelling, "M");
        assert_eq!(binding.kind, BindingKind::DefinitionParameter);
        assert_eq!(
            binding.identity,
            BinderIdentity::ResolverLocal {
                scope: LocalTermScope::new(vec![2]),
                ordinal: 0,
                declaration_range: task_248p_range(fixture.source, 24, 25),
            }
        );
        assert_eq!(binding.owner_context, BindingContextId::new(1));
        assert_eq!(
            binding.declaration_range,
            task_248p_range(fixture.source, 24, 25)
        );
        assert_eq!(binding.visible_after_ordinal, 0);
        assert_eq!(
            binding.type_site,
            BindingTypeSite::Source(task_248p_range(fixture.source, 29, 35))
        );
        assert_eq!(binding.status, BindingStatus::Active);
        assert!(binding.captured.identities().is_empty());
        assert!(binding.diagnostics.is_empty());
        assert_eq!(binding.recovery, BindingRecoveryState::Normal);

        let module_context = handoff
            .binding_env()
            .contexts()
            .get(BindingContextId::new(0))
            .expect("binding context 0");
        assert_eq!(module_context.id, BindingContextId::new(0));
        assert_eq!(module_context.owner, BindingContextOwner::Module);
        assert_eq!(module_context.parent, None);
        assert_eq!(module_context.layer, BindingContextLayer::Module);
        assert_eq!(module_context.lexical_scope, None);
        assert!(module_context.bindings.is_empty());
        assert!(module_context.visible_bindings.is_empty());
        assert_eq!(module_context.recovery, BindingContextRecovery::Normal);

        let context = handoff
            .binding_env()
            .contexts()
            .get(BindingContextId::new(1))
            .expect("binding context 1");
        assert_eq!(context.id, BindingContextId::new(1));
        assert_eq!(
            context.owner,
            BindingContextOwner::DeclarationShell(fixture.shell)
        );
        assert_eq!(context.parent, Some(BindingContextId::new(0)));
        assert_eq!(context.layer, BindingContextLayer::Declaration);
        assert_eq!(context.lexical_scope, Some(LocalTermScope::new(vec![2])));
        assert_eq!(context.bindings, vec![declaration.binding]);
        assert_eq!(context.visible_bindings, vec![declaration.binding]);
        assert_eq!(context.recovery, BindingContextRecovery::Normal);

        let module_local_context = handoff
            .local_contexts()
            .get(LocalTypeContextId::new(0))
            .expect("local context 0");
        assert_eq!(module_local_context.id, LocalTypeContextId::new(0));
        assert_eq!(
            module_local_context.owner,
            TypedSiteRef::Node(TypedNodeId::new(0))
        );
        assert_eq!(module_local_context.parent, None);
        assert_eq!(module_local_context.layer, TypeContextLayer::Module);
        assert!(module_local_context.bindings.is_empty());
        assert!(module_local_context.introduced_assumptions.is_empty());
        assert!(module_local_context.visible_facts.is_empty());
        assert_eq!(module_local_context.recovery, ContextRecoveryState::Normal);

        let local_context = handoff
            .local_contexts()
            .get(LocalTypeContextId::new(1))
            .expect("local context 1");
        assert_eq!(local_context.id, LocalTypeContextId::new(1));
        assert_eq!(local_context.owner, TypedSiteRef::Node(TypedNodeId::new(1)));
        assert_eq!(local_context.parent, Some(LocalTypeContextId::new(0)));
        assert_eq!(local_context.layer, TypeContextLayer::Declaration);
        assert_eq!(
            local_context.bindings,
            vec![BindingTypeRef::Site(TypedSiteRef::Node(TypedNodeId::new(
                2
            )))]
        );
        assert!(local_context.introduced_assumptions.is_empty());
        assert!(local_context.visible_facts.is_empty());
        assert_eq!(local_context.recovery, ContextRecoveryState::Normal);

        let module_link = handoff
            .context_links()
            .get(BindingContextId::new(0))
            .expect("context link 0");
        assert_eq!(module_link.binding_context, BindingContextId::new(0));
        assert_eq!(module_link.local_context, LocalTypeContextId::new(0));
        assert_eq!(module_link.item, None);
        let property_link = handoff
            .context_links()
            .get(BindingContextId::new(1))
            .expect("context link 1");
        assert_eq!(property_link.binding_context, BindingContextId::new(1));
        assert_eq!(property_link.local_context, LocalTypeContextId::new(1));
        assert_eq!(property_link.item, Some(SourceItemId::new(0)));

        let expected_debug = concat!(
            "source-binding-context-debug-v1\n",
            "module: task248p.property_context\n",
            "item#0 shell=2 ordinal=2 role=property-implementation range=20..80 parent=none context=1 local_context=1 predecessor=none\n",
            "declaration#0 item=0 binding=0 ordinal=0 role=definition-parameter range=24..25 type_range=29..35 context=1 local_context=1 shadowed=none predecessor=none\n",
            "context-link#0 binding_context=0 local_context=0 item=module\n",
            "context-link#1 binding_context=1 local_context=1 item=0\n",
        );
        assert_eq!(handoff.debug_text(), expected_debug);

        let typed_parts = task_248p_typed_parts(&fixture, handoff.clone());
        let typed = TypedAst::try_new(typed_parts.clone()).expect("Task 248P typed install");
        let replay = TypedAst::try_new(typed_parts).expect("Task 248P typed replay");
        assert_eq!(typed.source_context(), Some(handoff));
        assert_eq!(typed.debug_text(), replay.debug_text());
        assert_eq!(typed.debug_text().matches(expected_debug).count(), 1);
        assert!(typed.types().is_empty());
        assert!(typed.facts().is_empty());
        assert!(typed.initial_obligations().is_empty());
        assert!(typed.diagnostics().is_empty());

        let snapshots = [handoff.clone(), handoff.clone()];
        for snapshot in &snapshots {
            assert!(Arc::ptr_eq(&snapshot.items.entries, &handoff.items.entries));
            assert!(Arc::ptr_eq(
                &snapshot.declarations.entries,
                &handoff.declarations.entries,
            ));
            assert!(Arc::ptr_eq(
                &snapshot.context_links.entries,
                &handoff.context_links.entries,
            ));
            assert_eq!(snapshot.debug_text(), expected_debug);
        }
        let mut changed = handoff.clone();
        Arc::make_mut(&mut changed.items.entries)[0].shell_ordinal += 1;
        Arc::make_mut(&mut changed.declarations.entries)[0].source_ordinal += 1;
        Arc::make_mut(&mut changed.context_links.entries)[1].item = None;
        assert_ne!(&changed, handoff);
        assert!(snapshots.iter().all(|snapshot| snapshot == handoff));
        assert_eq!(typed.source_context(), Some(handoff));
    }

    #[test]
    fn property_implementation_profile_recovery_and_corruption_fail_closed() {
        let fixture = task_248p_fixture();

        let mut input = fixture.input.clone();
        input.items[0].shell_ordinal = 1;
        assert_eq!(
            SourceBindingContextProducer::build(input),
            Err(SourceContextError::StaleShellOrdinal { index: 0 })
        );

        let mut input = fixture.input.clone();
        input.items[0].role = SourceItemRole::DefinitionBlock;
        assert_eq!(
            SourceBindingContextProducer::build(input),
            Err(SourceContextError::StaleShellOrdinal { index: 0 })
        );

        let mut input = fixture.input.clone();
        input.bindings.clear();
        assert_eq!(
            SourceBindingContextProducer::build(input),
            Err(SourceContextError::PartialItem { index: 0 })
        );

        let mut input = fixture.input.clone();
        let second_range = task_248p_range(fixture.source, 40, 41);
        input.bindings.push(SourceBindingSiteInput {
            shell: fixture.shell,
            context_owner: SourceBindingContextOwner::Shell(fixture.shell),
            source_ordinal: 1,
            spelling: "N".to_owned(),
            declaration_range: second_range,
            written_type_range: task_248p_range(fixture.source, 45, 50),
            site: TypedSiteRef::Node(TypedNodeId::new(3)),
            role: SourceBindingSiteRole::DefinitionParameter {
                local: LocalTermBinding::new("N", LocalTermScope::new(vec![2]), second_range, 1),
            },
            recovery: BindingRecoveryState::Normal,
        });
        assert_eq!(
            SourceBindingContextProducer::build(input),
            Err(SourceContextError::UnsupportedTaskShape)
        );

        let mut input = fixture.input.clone();
        input.items[0].recovery = SourceItemRecovery::Recovered;
        assert_eq!(
            SourceBindingContextProducer::build(input),
            Err(SourceContextError::RecoveredItemClaimsBinding { index: 0 })
        );

        let mut input = fixture.input.clone();
        input.bindings[0].context_owner = SourceBindingContextOwner::Module;
        assert_eq!(
            SourceBindingContextProducer::build(input),
            Err(SourceContextError::RoleMismatch { index: 0 })
        );

        let mut input = fixture.input.clone();
        input.bindings[0].role = SourceBindingSiteRole::ReserveDefault;
        assert_eq!(
            SourceBindingContextProducer::build(input),
            Err(SourceContextError::RoleMismatch { index: 0 })
        );

        let mut input = fixture.input.clone();
        input.bindings[0].role = SourceBindingSiteRole::DefinitionParameter {
            local: LocalTermBinding::new(
                "M",
                LocalTermScope::new(vec![9]),
                task_248p_range(fixture.source, 24, 25),
                0,
            ),
        };
        assert_eq!(
            SourceBindingContextProducer::build(input),
            Err(SourceContextError::StaleLocalIdentity { index: 0 })
        );

        let mut input = fixture.input.clone();
        input.items[0].local_scope = Some(LocalTermScope::default());
        input.bindings[0].role = SourceBindingSiteRole::DefinitionParameter {
            local: LocalTermBinding::new(
                "M",
                LocalTermScope::default(),
                task_248p_range(fixture.source, 24, 25),
                0,
            ),
        };
        assert_eq!(
            SourceBindingContextProducer::build(input),
            Err(SourceContextError::InvalidItemContext { index: 0 })
        );

        let mut input = fixture.input.clone();
        input.items[0].parent = Some(fixture.shell);
        assert_eq!(
            SourceBindingContextProducer::build(input),
            Err(SourceContextError::InvalidParent { index: 0 })
        );

        let mut recovered = fixture.input.clone();
        recovered.items[0].recovery = SourceItemRecovery::Recovered;
        recovered.bindings.clear();
        let incomplete =
            SourceBindingContextProducer::build(recovered).expect("Task 248P recovered context");
        let SourceBindingContextBuild::Incomplete(recovered) = &incomplete else {
            panic!("Task 248P recovered context must remain incomplete");
        };
        assert_eq!(recovered.recovered_shell(), fixture.shell);
        assert_eq!(recovered.recovered_context(), BindingContextId::new(1));
        assert_eq!(recovered.binding_env().contexts().len(), 2);
        assert_eq!(recovered.binding_env().bindings().len(), 0);
        assert_eq!(recovered.binding_env().diagnostics().len(), 1);
        let recovered_context = recovered
            .binding_env()
            .contexts()
            .get(BindingContextId::new(1))
            .expect("recovered binding context 1");
        assert_eq!(recovered_context.id, BindingContextId::new(1));
        assert_eq!(
            recovered_context.owner,
            BindingContextOwner::DeclarationShell(fixture.shell)
        );
        assert_eq!(recovered_context.parent, Some(BindingContextId::new(0)));
        assert_eq!(recovered_context.layer, BindingContextLayer::Declaration);
        assert_eq!(
            recovered_context.lexical_scope,
            Some(LocalTermScope::new(vec![2]))
        );
        assert!(recovered_context.bindings.is_empty());
        assert!(recovered_context.visible_bindings.is_empty());
        assert_eq!(
            recovered_context.recovery,
            BindingContextRecovery::Recovered
        );
        let diagnostic = recovered
            .binding_env()
            .diagnostics()
            .get(recovered.diagnostic())
            .expect("recovered diagnostic");
        assert_eq!(diagnostic.id, recovered.diagnostic());
        assert_eq!(
            diagnostic.source_range,
            Some(task_248p_range(fixture.source, 20, 80))
        );
        assert_eq!(
            diagnostic.class,
            BindingDiagnosticClass::RecoveredContextBoundary
        );
        assert_eq!(diagnostic.severity, BindingDiagnosticSeverity::Error);
        assert_eq!(
            diagnostic.message_key,
            "checker.binding.source_context.recovered"
        );
        assert_eq!(diagnostic.recovery, BindingDiagnosticRecovery::Recovery);
        assert_eq!(
            incomplete.into_complete(),
            Err(SourceContextError::IncompleteRecovery)
        );
    }

    pub(crate) fn task_248_occupied_typed_ast(source: SourceId, module: ModuleId) -> TypedAst {
        let root = TypedNodeId::new(0);
        let root_site = TypedSiteRef::Node(root);
        let root_range = SourceRange {
            source_id: source,
            start: 0,
            end: 1,
        };
        let mut binding_contexts = BindingContextTable::new();
        binding_contexts.insert(BindingContextDraft {
            owner: BindingContextOwner::Module,
            parent: None,
            layer: BindingContextLayer::Module,
            lexical_scope: None,
            bindings: Vec::new(),
            visible_bindings: Vec::new(),
            recovery: BindingContextRecovery::Normal,
        });
        let binding_env = BindingEnv::try_new(BindingEnvParts {
            source_id: source,
            module_id: module.clone(),
            contexts: binding_contexts,
            bindings: BindingTable::new(),
            diagnostics: BindingDiagnosticTable::new(),
        })
        .expect("Task 248 occupancy binding environment");
        let mut local_contexts = LocalTypeContextTable::new();
        local_contexts.insert(LocalTypeContextDraft {
            owner: root_site,
            parent: None,
            layer: TypeContextLayer::Module,
            bindings: Vec::new(),
            introduced_assumptions: Vec::new(),
            visible_facts: Vec::new(),
            recovery: ContextRecoveryState::Normal,
        });
        let source_context = SourceBindingContextHandoff {
            source_id: source,
            module_id: module.clone(),
            binding_env,
            local_contexts: local_contexts.clone(),
            items: SourceItemTable::default(),
            declarations: SourceDeclarationTable::default(),
            context_links: SourceContextLinkTable {
                entries: Arc::new(vec![SourceContextLink {
                    binding_context: BindingContextId::new(0),
                    local_context: LocalTypeContextId::new(0),
                    item: None,
                }]),
            },
        };
        let nodes = TypedArena::try_new(
            Some(root),
            vec![
                TypedNode::new(
                    "source.module",
                    mizar_session::SourceAnchor::Range(root_range),
                )
                .with_links(TypedNodeLinks {
                    context: Some(LocalTypeContextId::new(0)),
                    ..TypedNodeLinks::default()
                }),
            ],
        )
        .expect("Task 248 occupancy arena");
        TypedAst::try_new(TypedAstParts {
            source_id: source,
            module_id: module,
            resolved_root: None,
            source_context: Some(source_context),
            source_type: None,
            source_attribute: None,
            nodes,
            contexts: local_contexts,
            types: TypeTable::new(),
            facts: TypeFactTable::new(),
            coercions: CoercionTable::new(),
            initial_obligations: InitialObligationTable::new(),
            diagnostics: TypeDiagnosticTable::new(),
        })
        .expect("Task 248 occupied typed AST")
    }

    #[test]
    fn empty_input_is_rejected_without_syntax_or_shell_fabrication() {
        let source = {
            use mizar_session::SessionIdAllocator as _;
            let snapshot = mizar_session::BuildSnapshotId::from_published_schema_str(&format!(
                "mizar-session-build-snapshot-v1:{}",
                "11".repeat(32)
            ))
            .expect("valid snapshot");
            mizar_session::InMemorySessionIdAllocator::new()
                .next_source_id(snapshot)
                .expect("source id")
        };
        assert_eq!(
            SourceBindingContextProducer::build(SourceBindingContextInput {
                source_id: source,
                module_id: ModuleId::new(
                    mizar_session::PackageId::new("pkg"),
                    mizar_session::ModulePath::new("module"),
                ),
                module_site: TypedSiteRef::Node(crate::typed_ast::TypedNodeId::new(0)),
                items: Vec::new(),
                bindings: Vec::new(),
            }),
            Err(SourceContextError::MissingItems)
        );
    }

    #[test]
    fn native_implicit_quantifier_default_declarations_require_replay() {
        use crate::typed_ast::tests::{
            task257b5_native_case, task257b5_native_forged_replay, task257b5_native_replay,
        };
        let fixture = include_str!("../tests/testdata/native_implicit_quantifier_statement.miz");
        for (text, declarations) in [
            (fixture.to_owned(), 3),
            (
                format!(
                    "{fixture} reserve y for set; theorem Later: for y holds y = y proof let y be set; thus y = y; end;"
                ),
                6,
            ),
        ] {
            task257b5_native_case(&text, |installed, parts, primary, expressions, _| {
                let baseline = installed.unwrap();
                let pristine = task257b5_native_replay(&baseline, expressions.clone()).unwrap();
                for fault in 0..if declarations == 6 { 5 } else { 4 } {
                    let mut changed = parts.clone();
                    let context = changed.source_context.as_mut().unwrap();
                    assert_eq!(context.declarations.entries.len(), declarations);
                    let entries = Arc::make_mut(&mut context.declarations.entries);
                    match fault {
                        0 => entries[1].written_type_range = entries[2].written_type_range,
                        1 => entries[1].shadowed_binding = Some(entries[2].binding),
                        2 => entries.swap(0, 1),
                        3 => entries[1].source_ordinal = 0,
                        _ => {
                            let future = entries
                                .iter()
                                .find(|row| {
                                    row.role == SourceBindingSiteRole::ReserveDefault
                                        && row.spelling == "y"
                                })
                                .unwrap()
                                .written_type_range;
                            let earlier = entries
                                .iter_mut()
                                .find(|row| {
                                    row.role == SourceBindingSiteRole::QuantifierBinder
                                        && row.spelling == "x"
                                })
                                .unwrap();
                            assert!(earlier.declaration_range.end < future.start);
                            earlier.written_type_range = future;
                        }
                    }
                    let (_, result) = task257b5_native_forged_replay(
                        baseline.clone(),
                        changed,
                        primary.clone(),
                        expressions.clone(),
                    );
                    assert!(result.is_err(), "declaration fault {fault}");
                    assert_eq!(
                        task257b5_native_replay(&baseline, expressions.clone()).unwrap(),
                        pristine
                    );
                }
            });
        }
    }

    #[test]
    fn production_boundary_stays_syntax_free_and_does_not_claim_later_payloads() {
        let source = include_str!("source_context.rs");
        let production = source
            .split_once("#[cfg(test)]")
            .map_or(source, |(production, _)| production);
        for forbidden in [
            concat!("mizar", "_syntax"),
            concat!("Surface", "NodeId"),
            concat!("Normalized", "Type"),
            concat!("Proof", "Context"),
            concat!("Accepted", "Fact"),
        ] {
            assert!(
                !production.contains(forbidden),
                "source context exposes {forbidden}"
            );
        }
    }
}
