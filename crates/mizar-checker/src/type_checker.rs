//! Type-expression normalization and declaration checking for checker phase 6.

use crate::{
    binding_env::{
        BinderIdentity, BindingContextDraft, BindingContextId, BindingContextLayer,
        BindingContextOwner, BindingContextRecovery, BindingContextTable, BindingDiagnosticTable,
        BindingDraft, BindingEnv, BindingEnvParts, BindingId, BindingKind, BindingRecoveryState,
        BindingStatus, BindingTable, BindingTypeSite, CapturedFreeVariables,
    },
    typed_ast::{
        BindingTypeRef, BuiltinRuleId, CoercionDraft, CoercionKind, CoercionProvenance,
        CoercionStatus, CoercionTable, ContextRecoveryState, DiagnosticRecoveryState,
        FactProvenance, FactStatus, InitialObligationDraft, InitialObligationGoal,
        InitialObligationId, InitialObligationKind, InitialObligationProvenance,
        InitialObligationStatus, InitialObligationTable, LocalTypeContextDraft, LocalTypeContextId,
        LocalTypeContextTable, NodeRecoveryState, NormalizedTypeId, OpenCandidateSetId, Polarity,
        SourceRangeKey as TypedSourceRangeKey, TypeAssumptionId, TypeContextLayer, TypeDiagnostic,
        TypeDiagnosticClass, TypeDiagnosticDraft, TypeDiagnosticId, TypeDiagnosticSeverity,
        TypeDiagnosticTable, TypeEntryActual, TypeEntryDraft, TypeEntryId, TypeFactDraft,
        TypeFactId, TypeFactTable, TypePredicateRef, TypeProvenance, TypeRuleId, TypeStatus,
        TypeTable, TypedNodeId, TypedSiteRef, TypedSubjectRef,
    },
};
pub(crate) use mizar_resolve::env::{ExportStatus, Visibility};
use mizar_resolve::{
    env::{ContributionKind, DefinitionKind, SymbolEnv, SymbolKind},
    names::{
        LocalTermBinding, LocalTermScope, NameReferenceCandidate, NameSymbolProjection,
        ResolvedVariableScope, SourceVariableBindingId, SourceVariableBindingKind,
        SourceVariableFormula, SourceVariableStatement, SourceVariableTerm, SourceVariableType,
        SourceVariableTypeRadix, SymbolNameResolver, resolve_template_formal,
    },
    resolved_ast::{
        ModuleId, NameResolution, ReferenceSite, ResolvedNodeId, SemanticOrigin,
        SurfaceResolvedArena, SymbolId,
    },
};
use mizar_session::{SourceAnchor, SourceId, SourceRange};
use mizar_syntax::ast::{
    SurfaceAstBuilder, SurfaceFormulaConnective, SurfaceFormulaPrefixOperator, SurfaceNodeId,
    SurfaceNodeKind as K, SurfaceOperatorAssociativity, SurfaceQuantifierKind, SurfaceTokenKind,
};
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt::{self, Write as _},
    rc::Rc,
};

fn predicate_segment_parts(
    source: &SurfaceResolvedArena,
    segment: ResolvedNodeId,
) -> Option<Vec<ResolvedNodeId>> {
    let node = |id| source.arena().node(id);
    let token = |id, spelling: &str| {
        matches!(node(id)?.kind(), K::Token(token)
            if token.kind == SurfaceTokenKind::ReservedSymbol && token.text.as_ref() == spelling)
        .then_some(())
    };
    let segment = node(segment)?;
    if segment.kind() != &K::PredicateSegment {
        return None;
    }
    let mut parts = Vec::new();
    let mut cursor = 0;
    while let Some(&child) = segment.children().get(cursor) {
        let mut term = child;
        if token(child, "(").is_some() {
            let &[_, argument, close] = segment.children().get(cursor..cursor + 3)? else {
                return None;
            };
            token(close, ")")?;
            if cursor != 0 && node(segment.children()[cursor - 1])?.kind() != &K::PredicateHead {
                return None;
            }
            term = argument;
            cursor += 2;
        } else if token(child, ")").is_some() {
            return None;
        }
        // A unary side also has the legacy individual-term representation.
        while node(term)?.kind() == &K::TermExpression {
            let &[inner] = node(term)?.children() else {
                break;
            };
            if node(inner)?.kind() != &K::ParenthesizedTerm {
                break;
            }
            let &[open, argument, close] = node(inner)?.children() else {
                return None;
            };
            token(open, "(")?;
            token(close, ")")?;
            if node(argument)?.kind() != &K::TermExpression {
                return None;
            }
            term = argument;
        }
        parts.push(term);
        cursor += 1;
    }
    Some(parts)
}

/// Carries syntax identity without admitting any node's semantic role.
pub(crate) fn source_nodes(
    source: &SurfaceResolvedArena,
    typed: &crate::typed_ast::TypedAst,
) -> Result<Vec<crate::typed_ast::SourceNode>, String> {
    use crate::typed_ast::SourceNode;
    use mizar_resolve::resolved_ast::RecoveryState;

    let invalid = || "source_nodes.invalid_source_association".to_owned();
    let arena = source.arena();
    let root = arena.root();
    let node = |id| arena.node(id).ok_or_else(invalid);
    let range = |id| match node(id)?.origin().anchor() {
        SourceAnchor::Range(range) => Ok(*range),
        _ => Err(invalid()),
    };
    if typed.source_id() != source.source_id()
        || typed.module_id() != source.module()
        || typed.resolved_root() != Some(root)
        || typed.nodes().root() != Some(TypedNodeId::new(root.index()))
        || typed.nodes().len() != arena.len()
    {
        return Err(invalid());
    }
    let mut tokens = Vec::new();
    let mut recovery_only = BTreeSet::new();
    for (id, current) in arena.iter() {
        let span = range(id)?;
        let recovered = current.recovery() == RecoveryState::Recovered;
        let expected_recovery = if recovered {
            NodeRecoveryState::Recovered
        } else {
            NodeRecoveryState::Normal
        };
        let target = typed
            .nodes()
            .node(TypedNodeId::new(id.index()))
            .ok_or_else(invalid)?;
        if current.origin().source_id() != source.source_id()
            || current.origin().module_id() != source.module()
            || current.origin().import_edge().is_some()
            || current.origin().is_recovered() != recovered
            || span.source_id != source.source_id()
            || span.start > span.end
            || matches!(current.kind(), K::Root) != (id == root)
            || target.resolved_node != Some(id)
            || target.anchor != *current.origin().anchor()
            || target.recovery != expected_recovery
            || current
                .children()
                .iter()
                .map(|child| child.index())
                .ne(target.children.iter().map(|child| child.index()))
        {
            return Err(invalid());
        }
        if let K::Token(token) = current.kind() {
            if !current.children().is_empty() || span.start == span.end {
                return Err(invalid());
            }
            tokens.push((id, span, token.text.as_ref()));
        }
        // Lowering is child-first, so only actual insertion-marker subtrees qualify.
        if span.start == span.end
            && if current.children().is_empty() {
                recovered && matches!(current.kind(), K::ErrorRecovery(_))
            } else {
                current.children().iter().all(|child| {
                    recovery_only.contains(child) && range(*child).is_ok_and(|child| child == span)
                })
            }
        {
            recovery_only.insert(id);
        }
    }
    tokens.sort_by_key(|(id, span, _)| (span.start, span.end, id.index()));
    if tokens
        .windows(2)
        .any(|pair| pair[0].1.end > pair[1].1.start)
    {
        return Err(invalid());
    }
    let mut reachable = BTreeSet::new();
    let mut pending = vec![root];
    while let Some(id) = pending.pop() {
        if reachable.insert(id) {
            pending.extend(node(id)?.children());
        }
    }
    let root_span = range(root)?;
    let mut owners = BTreeMap::new();
    for (id, current) in arena.iter().filter(|(id, _)| reachable.contains(id)) {
        let span = range(id)?;
        let mut children = BTreeSet::new();
        let mut end = span.start;
        for child in current.children() {
            let child_span = range(*child)?;
            let insertion = recovery_only.contains(child)
                && child_span.start >= root_span.start
                && child_span.end <= root_span.end
                && Some(child_span.start)
                    == tokens
                        .get(tokens.partition_point(|(_, token, _)| token.start < span.end))
                        .map(|(_, token, _)| token.start)
                        .or_else(|| tokens.last().map(|(_, token, _)| token.end));
            if !children.insert(*child)
                || child_span.start < span.start
                || (child_span.end > span.end && !insertion)
                || (id != root && child_span.start < end)
                || (id != root && owners.insert(*child, id).is_some())
            {
                return Err(invalid());
            }
            end = child_span.end;
        }
    }
    let mut rows = Vec::with_capacity(arena.len());
    let mut seen = BTreeSet::new();
    let mut pending = vec![(root, None, 0)];
    while let Some((id, parent, child_ordinal)) = pending.pop() {
        if !seen.insert(id) {
            return Err(invalid());
        }
        let current = node(id)?;
        let span = range(id)?;
        rows.push(SourceNode {
            site: id,
            kind: current.kind().clone(),
            range: span,
            parent,
            child_ordinal,
            preorder_ordinal: rows.len(),
            recovery: if current.recovery() == RecoveryState::Recovered {
                NodeRecoveryState::Recovered
            } else {
                NodeRecoveryState::Normal
            },
            spelling: tokens
                .iter()
                .filter(|(_, token_span, _)| {
                    token_span.start >= span.start && token_span.end <= span.end
                })
                .map(|(_, _, text)| *text)
                .collect::<Vec<_>>()
                .join(" "),
        });
        for (ordinal, child) in current.children().iter().enumerate().rev() {
            if id == root && owners.contains_key(child) {
                if !matches!(node(*child)?.kind(), K::Token(_) | K::ErrorRecovery(_)) {
                    return Err(invalid());
                }
                continue;
            }
            pending.push((*child, Some(id), ordinal));
        }
    }
    if seen.len() != reachable.len()
        || rows
            .iter()
            .filter(|row| matches!(row.kind, K::Token(_)))
            .count()
            != tokens.len()
    {
        return Err(invalid());
    }
    Ok(rows)
}

/// Selects bounded direct-call identities without granting algorithm acceptance.
// reason: Preserve the three existing Resolver maps without a single-use public type.
#[allow(clippy::type_complexity)]
pub fn check_source_algorithm_call_targets(
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
    typed: &crate::typed_ast::TypedAst,
) -> Result<
    (
        BTreeMap<SurfaceNodeId, mizar_resolve::resolved_ast::SymbolRef>,
        BTreeMap<SurfaceNodeId, mizar_resolve::resolved_ast::SymbolRef>,
        BTreeMap<SurfaceNodeId, mizar_resolve::resolved_ast::SymbolRef>,
    ),
    String,
> {
    let (mut definiens, mut body, mut originals) = Default::default();
    crate::source_overload::select_algorithm_calls(
        source,
        symbols,
        typed,
        &mut definiens,
        &mut body,
        &mut originals,
    )?;
    Ok((definiens, body, originals))
}

pub(crate) fn source_ground_numeral(source: &SurfaceResolvedArena, mut id: ResolvedNodeId) -> bool {
    for kind in [K::TermExpression, K::NumeralTerm] {
        let Some(node) = source.arena().node(id) else {
            return false;
        };
        if node.kind() != &kind {
            return false;
        }
        let [child] = node.children() else {
            return false;
        };
        id = *child;
    }
    source.arena().node(id).is_some_and(|node| {
        matches!(node.kind(), K::Token(token) if token.kind == SurfaceTokenKind::Numeral
            && !token.text.is_empty() && token.text.bytes().all(|byte| byte.is_ascii_digit()))
    })
}

/// Authenticated numeral calls and their original provenance, without execution credit.
#[derive(Debug)]
pub struct SourceGroundInvocationCheck<'a> {
    source: &'a SurfaceResolvedArena,
    typed: &'a crate::typed_ast::TypedAst,
    inventory: Vec<mizar_resolve::symbols::SourceAlgorithmInventory<'a>>,
    invocations: BTreeMap<SurfaceNodeId, mizar_resolve::resolved_ast::SymbolRef>,
    bindings: BindingEnv,
    inference: TermFormulaInferenceOutput,
}

impl SourceGroundInvocationCheck<'_> {
    pub const fn source(&self) -> &SurfaceResolvedArena {
        self.source
    }

    pub const fn typed(&self) -> &crate::typed_ast::TypedAst {
        self.typed
    }

    /// Only these applications have checked ground-call evidence.
    pub const fn invocations(
        &self,
    ) -> &BTreeMap<SurfaceNodeId, mizar_resolve::resolved_ast::SymbolRef> {
        &self.invocations
    }

    /// Full source inventory, including calls without ground-call evidence.
    pub fn inventory(&self) -> &[mizar_resolve::symbols::SourceAlgorithmInventory<'_>] {
        &self.inventory
    }

    pub const fn bindings(&self) -> &BindingEnv {
        &self.bindings
    }

    pub const fn inference(&self) -> &TermFormulaInferenceOutput {
        &self.inference
    }
}

/// Checks the bounded direct numeral profile through the existing selection engines.
pub fn check_source_ground_invocations<'a>(
    source: &'a SurfaceResolvedArena,
    symbols: &'a SymbolEnv,
    typed: &'a crate::typed_ast::TypedAst,
) -> Result<SourceGroundInvocationCheck<'a>, String> {
    let (_, mut invocations, _) = check_source_algorithm_call_targets(source, symbols, typed)?;
    let inventory = mizar_resolve::symbols::source_algorithm_call_inventory(source, symbols)?;
    let mut contexts = BindingContextTable::new();
    let module = contexts.insert(BindingContextDraft {
        owner: BindingContextOwner::Module,
        parent: None,
        layer: BindingContextLayer::Module,
        lexical_scope: None,
        bindings: Vec::new(),
        visible_bindings: Vec::new(),
        recovery: BindingContextRecovery::Normal,
    });
    let mut terms = Vec::new();
    let mut ground = BTreeSet::new();
    for owner in &inventory {
        let mut context = None;
        for call in owner.calls() {
            if call.region() != owner.body()
                || !invocations.contains_key(&call.application())
                || call.arguments().is_empty()
                || !call.arguments().iter().all(|argument| {
                    source
                        .resolved_node_for(*argument)
                        .is_some_and(|id| source_ground_numeral(source, id))
                })
            {
                continue;
            }
            let context = *context.get_or_insert_with(|| {
                let body = source
                    .resolved_node_for(owner.body())
                    .expect("authenticated body");
                let SourceAnchor::Range(source_range) = source
                    .arena()
                    .node(body)
                    .expect("authenticated body")
                    .origin()
                    .anchor()
                else {
                    unreachable!("authenticated body range")
                };
                contexts.insert(BindingContextDraft {
                    owner: BindingContextOwner::SourceStatement {
                        source_range: *source_range,
                    },
                    parent: Some(module),
                    layer: BindingContextLayer::Block,
                    lexical_scope: None,
                    bindings: Vec::new(),
                    visible_bindings: Vec::new(),
                    recovery: BindingContextRecovery::Normal,
                })
            });
            ground.insert(call.application());
            for argument in call.arguments() {
                let id = source
                    .resolved_node_for(*argument)
                    .expect("authenticated actual");
                let SourceAnchor::Range(range) = source
                    .arena()
                    .node(id)
                    .expect("authenticated actual")
                    .origin()
                    .anchor()
                else {
                    unreachable!("authenticated actual range")
                };
                let site = TypedSiteRef::Node(TypedNodeId::new(id.index()));
                terms.push(
                    TermInput::new(site.clone(), context, *range, TermKind::Numeral)
                        .with_result_type(TypeExpressionInput::new(
                            site,
                            *range,
                            "object",
                            TypeHeadInput::BuiltinObject,
                        )),
                );
            }
        }
    }
    invocations.retain(|id, _| ground.contains(id));
    let bindings = BindingEnv::try_new(BindingEnvParts {
        source_id: source.source_id(),
        module_id: source.module().clone(),
        contexts,
        bindings: BindingTable::new(),
        diagnostics: BindingDiagnosticTable::new(),
    })
    .map_err(|error| error.to_string())?;
    let inference = TermFormulaChecker::default().infer(symbols, &bindings, terms, []);
    Ok(SourceGroundInvocationCheck {
        source,
        typed,
        inventory,
        invocations,
        bindings,
        inference,
    })
}

/// Rejects cycles in explicitly selected func definiens dependencies.
///
/// Resolver authenticates all associations before graph inspection. Callers own
/// selection correctness/currentness; success grants no completeness or acceptance.
pub fn check_source_functor_definition_cycles(
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
    selected: &BTreeMap<SurfaceNodeId, mizar_resolve::resolved_ast::SymbolRef>,
    originals: &BTreeMap<SurfaceNodeId, mizar_resolve::resolved_ast::SymbolRef>,
) -> Result<(), String> {
    use mizar_resolve::env::DependencyEndpoint;

    let dependencies = mizar_resolve::symbols::source_definiens_dependencies(
        source, symbols, selected, originals,
    )?;
    let mut graph: BTreeMap<_, BTreeSet<_>> = BTreeMap::new();
    for edge in dependencies.iter() {
        let (DependencyEndpoint::Symbol(from), DependencyEndpoint::Symbol(to)) =
            (edge.source(), edge.target())
        else {
            continue;
        };
        if [from, to].iter().all(|symbol| {
            symbols
                .symbols()
                .get(symbol)
                .is_some_and(|entry| entry.kind() == SymbolKind::Functor)
        }) {
            graph.entry(from).or_default().insert(to);
        }
    }
    for &root in graph.keys() {
        let mut visited = BTreeSet::new();
        let mut pending = vec![root];
        while let Some(current) = pending.pop() {
            if !visited.insert(current) {
                continue;
            }
            for &target in graph.get(current).into_iter().flatten() {
                if target == root {
                    return Err("logic.circular_definition".to_owned());
                }
                pending.push(target);
            }
        }
    }
    Ok(())
}

/// Returns the real registration closure for authenticated original theorem typing.
pub fn check_source_theorem_registration_closure(
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
    scope: &ResolvedVariableScope,
    typed: &crate::typed_ast::TypedAst,
) -> Result<crate::cluster_trace::ClusterClosureOutput, String> {
    use crate::cluster_trace::{ClusterClosureStatus, ClusterTraceBuilder};
    use crate::registration_resolution::RegistrationDatabase;

    let (_, inference, actual, _) =
        DeclarationChecker::check_source_theorem_equalities_with_typed_declarations(
            source, symbols, scope,
        )?;
    if &actual != typed {
        return Err("theorems.equality.invalid_registration_closure_association".to_owned());
    }
    let database = RegistrationDatabase::from_symbol_env(symbols, []);
    if !actual.facts().is_empty()
        || !actual.coercions().is_empty()
        || !actual.initial_obligations().is_empty()
        || !inference.facts().is_empty()
        || !inference.candidate_sets().is_empty()
        || !database.pending().is_empty()
        || !database.activated().is_empty()
        || !database.rejected().is_empty()
        || !database.diagnostics().is_empty()
        || !database.initial_obligations().is_empty()
    {
        return Err("theorems.equality.unsupported_registration_closure_inputs".to_owned());
    }
    let closure = ClusterTraceBuilder::default().close(
        &database,
        actual.source_id(),
        actual.module_id().clone(),
        [],
        [],
    );
    if closure.status() != ClusterClosureStatus::Complete {
        return Err("theorems.equality.incomplete_metadata_closure".to_owned());
    }
    Ok(closure)
}

/// Assembles native metadata for the admitted original-source theorem profile.
pub fn check_source_theorem_metadata(
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
    scope: &ResolvedVariableScope,
) -> Result<
    (
        BindingEnv,
        TermFormulaInferenceOutput,
        crate::typed_ast::TypedAst,
        crate::resolved_typed_ast::ResolvedTypedAst,
    ),
    String,
> {
    use crate::cluster_trace::{ClusterClosureStatus, ClusterTraceBuilder};
    use crate::overload_resolution::{
        CandidateViabilityOutput, OverloadCollectionOutput, OverloadSelectionOutput,
        SpecificityGraphOutput, TemplateExpansionOutput,
    };
    use crate::registration_resolution::RegistrationDatabase;
    use crate::resolved_typed_ast::{ResolvedTypedAst, ResolvedTypedAstInputs};

    let (bindings, inference, typed, expressions) =
        DeclarationChecker::check_source_theorem_equalities_with_typed_declarations(
            source, symbols, scope,
        )?;
    // The authenticated lower profile admits no registrations, facts or ordinary
    // overload requests. Atomic operand requests remain unresolved source intent.
    let database = RegistrationDatabase::from_symbol_env(symbols, []);
    let closure = ClusterTraceBuilder::default().close(
        &database,
        typed.source_id(),
        typed.module_id().clone(),
        [],
        [],
    );
    if closure.status() != ClusterClosureStatus::Complete {
        return Err("theorems.equality.incomplete_metadata_closure".to_owned());
    }
    let collection = OverloadCollectionOutput::collect([], []);
    let expansion = TemplateExpansionOutput::expand(&collection);
    let viability = CandidateViabilityOutput::filter(&expansion, []);
    let specificity = SpecificityGraphOutput::build(&viability, []);
    let selection = OverloadSelectionOutput::resolve(&specificity, []);
    let metadata = ResolvedTypedAst::assemble(ResolvedTypedAstInputs {
        typed_ast: &typed,
        cluster_facts: closure.closure_facts(),
        overload_collection: &collection,
        template_expansion: &expansion,
        viability: &viability,
        specificity: &specificity,
        overload_selection: &selection,
        expressions,
        node_hints: Vec::new(),
        statement_semantics: None,
        statement_proofs: None,
    })
    .map_err(|error| error.to_string())?;
    Ok((bindings, inference, typed, metadata))
}

/// Authenticated, immutable source algorithm input for Core lowering.
#[derive(Debug)]
pub struct SourceAlgorithmCheck<'a> {
    typed: &'a crate::typed_ast::TypedArena,
    bindings: BindingEnv,
    inference: TermFormulaInferenceOutput,
    algorithm: (TypedNodeId, SymbolId),
    declared_terminating: bool,
    snapshots: BTreeMap<TypedNodeId, (String, Vec<BindingId>)>,
}

/// Checked unary call inputs; this seal requests later reasoning without admitting it.
#[derive(Debug)]
pub struct SourceUnaryChildCallCheck<'a> {
    algorithms: [SourceAlgorithmCheck<'a>; 2],
    application: TypedNodeId,
    returns: [TypedNodeId; 2],
    arguments: [TypedNodeId; 2],
}

impl SourceUnaryChildCallCheck<'_> {
    pub const fn algorithms(&self) -> &[SourceAlgorithmCheck<'_>; 2] {
        &self.algorithms
    }
    pub const fn application(&self) -> TypedNodeId {
        self.application
    }
    pub const fn returns(&self) -> &[TypedNodeId; 2] {
        &self.returns
    }
    pub const fn arguments(&self) -> &[TypedNodeId; 2] {
        &self.arguments
    }
}

/// Authenticates exactly a direct object-valued unary callee/caller pair.
pub fn check_source_unary_child_call<'a>(
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
    typed: &'a crate::typed_ast::TypedAst,
) -> Result<SourceUnaryChildCallCheck<'a>, String> {
    use crate::binding_env::{BindingLookupResult, BindingLookupSite};
    let invalid = || "algorithms.unsupported_unary_child_call".to_owned();
    let (definiens, selected, originals) =
        check_source_algorithm_call_targets(source, symbols, typed)?;
    let node = |id| source.arena().node(id).ok_or_else(invalid);
    let range = |id| match node(id)?.origin().anchor() {
        SourceAnchor::Range(r) => Ok(*r),
        _ => Err(invalid()),
    };
    let parts = |id, kind: &K| {
        let n = node(id)?;
        if n.kind() != kind {
            return Err(invalid());
        }
        Ok(n.children())
    };
    let only = |id, kind: &K| {
        let [child] = parts(id, kind)? else {
            return Err(invalid());
        };
        Ok(*child)
    };
    let text = |id| match node(id)?.kind() {
        K::Token(t) => Ok(t.text.as_ref()),
        _ => Err(invalid()),
    };
    let tokens = |pairs: &[(ResolvedNodeId, &str)]| {
        for (id, expected) in pairs {
            if text(*id)? != *expected {
                return Err(invalid());
            }
        }
        Ok(())
    };
    let identifier = |id| match node(id)?.kind() {
        K::Token(t) if t.kind == SurfaceTokenKind::Identifier => Ok(t.text.as_ref()),
        _ => Err(invalid()),
    };
    let direct = |mut id| {
        loop {
            match node(id)?.kind() {
                K::Token(_) => {
                    identifier(id)?;
                    return Ok(id);
                }
                K::TermExpression
                | K::TermReference
                | K::QualifiedSymbol
                | K::PathSegment
                | K::TermList => {
                    let [child] = node(id)?.children() else {
                        return Err(invalid());
                    };
                    id = *child;
                }
                _ => return Err(invalid()),
            }
        }
    };
    let structural: Vec<_> = node(source.arena().root())?
        .children()
        .iter()
        .copied()
        .filter(|id| {
            !matches!(
                source.arena().node(*id).map(|n| n.kind()),
                Some(K::Token(_))
            )
        })
        .collect();
    let [unit] = structural.as_slice() else {
        return Err(invalid());
    };
    let [callee_block, caller_block] = parts(only(*unit, &K::CompilationUnit)?, &K::ItemList)?
    else {
        return Err(invalid());
    };
    let mut contexts = BindingContextTable::new();
    let module_context = contexts.insert(BindingContextDraft {
        owner: BindingContextOwner::Module,
        parent: None,
        layer: BindingContextLayer::Module,
        lexical_scope: Some(LocalTermScope::default()),
        bindings: Vec::new(),
        visible_bindings: Vec::new(),
        recovery: BindingContextRecovery::Normal,
    });
    let mut bindings = BindingTable::new();
    let mut profiles = Vec::new();
    let mut application = None;
    for (ordinal, block) in [*callee_block, *caller_block].into_iter().enumerate() {
        let [definition, parameter, algorithm, end, semi] = parts(block, &K::DefinitionBlockItem)?
        else {
            return Err(invalid());
        };
        tokens(&[(*definition, "definition"), (*end, "end"), (*semi, ";")])?;
        let [let_kw, segment, semi] = parts(*parameter, &K::DefinitionParameter)? else {
            return Err(invalid());
        };
        tokens(&[(*let_kw, "let"), (*semi, ";")])?;
        let [binder, be, ty] = parts(*segment, &K::QualifiedVariableSegment)? else {
            return Err(invalid());
        };
        tokens(&[
            (*be, "be"),
            (
                only(only(*ty, &K::TypeExpression)?, &K::TypeHead)?,
                "object",
            ),
        ])?;
        let raw = parts(*algorithm, &K::AlgorithmDefinition)?;
        let (terminating, raw) = if let [flag, rest @ ..] = raw
            && node(*flag)?.kind() == &K::AlgorithmTerminationClause
        {
            tokens(&[(only(*flag, &K::AlgorithmTerminationClause)?, "terminating")])?;
            (true, rest)
        } else {
            (false, raw)
        };
        let [
            keyword,
            name,
            parameters,
            arrow,
            result,
            clauses @ ..,
            body,
            semi,
        ] = raw
        else {
            return Err(invalid());
        };
        let ensures = match clauses {
            [] => None,
            [clause] if ordinal == 1 && node(*clause)?.kind() == &K::AlgorithmEnsuresClause => {
                let [keyword, expression] = parts(*clause, &K::AlgorithmEnsuresClause)? else {
                    return Err(invalid());
                };
                tokens(&[(*keyword, "ensures")])?;
                let equality = only(*expression, &K::FormulaExpression)?;
                let [left, equals, right] = parts(equality, &K::BuiltinPredicateApplication)?
                else {
                    return Err(invalid());
                };
                tokens(&[(*equals, "=")])?;
                let operands = [
                    only(only(*left, &K::TermExpression)?, &K::TermReference)?,
                    only(only(*right, &K::TermExpression)?, &K::TermReference)?,
                ];
                if identifier(operands[0])? != "result" || identifier(*binder)? == "result" {
                    return Err(invalid());
                }
                Some((equality, operands))
            }
            _ => return Err(invalid()),
        };
        tokens(&[
            (*keyword, "algorithm"),
            (*arrow, "->"),
            (*semi, ";"),
            (
                only(only(*result, &K::TypeExpression)?, &K::TypeHead)?,
                "object",
            ),
        ])?;
        let [open, header, close] = parts(*parameters, &K::AlgorithmParameters)? else {
            return Err(invalid());
        };
        tokens(&[(*open, "("), (*close, ")")])?;
        identifier(*header)?;
        let [do_kw, statements, end] = parts(*body, &K::AlgorithmBody)? else {
            return Err(invalid());
        };
        tokens(&[(*do_kw, "do"), (*end, "end")])?;
        let statement = only(*statements, &K::AlgorithmStatementList)?;
        let [return_kw, expression, semi] = parts(statement, &K::ReturnStatement)? else {
            return Err(invalid());
        };
        tokens(&[(*return_kw, "return"), (*semi, ";")])?;
        let term = only(*expression, &K::TermExpression)?;
        let argument = if ordinal == 0 {
            direct(term)?
        } else {
            let [target, open, args, close] = parts(term, &K::ApplicationTerm)? else {
                return Err(invalid());
            };
            direct(*target)?;
            tokens(&[(*open, "("), (*close, ")")])?;
            application = Some(term);
            direct(*args)?
        };
        let algorithm_anchor = node(*algorithm)?.origin().anchor();
        let owners: Vec<_> = symbols
            .symbols()
            .iter()
            .filter(|e| {
                e.kind() == SymbolKind::Algorithm && e.origin().anchor() == algorithm_anchor
            })
            .collect();
        let [owner] = owners.as_slice() else {
            return Err(invalid());
        };
        if owner.visibility() != Visibility::Public
            || owner.primary_spelling() != identifier(*name)?
            || !symbols.definitions().iter().any(|d| {
                d.symbol() == owner.symbol()
                    && d.kind() == DefinitionKind::Algorithm
                    && d.origin() == owner.origin()
                    && d.visibility() == Visibility::Public
                    && d.conflict().is_none()
            })
        {
            return Err(invalid());
        }
        let scope = LocalTermScope::new(vec![u32::try_from(block.index()).map_err(|_| invalid())?]);
        let context = BindingContextId::new(contexts.len());
        let local = LocalTermBinding::new(
            identifier(*binder)?,
            scope.clone(),
            range(*binder)?,
            range(*parameter)?.end,
        );
        let mut draft =
            BindingDraft::from_local_term(context, BindingKind::DefinitionParameter, &local);
        draft.type_site = BindingTypeSite::Source(range(*ty)?);
        let binding = bindings.insert(draft);
        let result_range = range(*result)?;
        let result_binding = ensures.map(|_| {
            bindings.insert(BindingDraft {
                spelling: "result".into(),
                kind: BindingKind::Generated,
                identity: BinderIdentity::Generated {
                    context,
                    counter: 0,
                },
                owner_context: context,
                declaration_range: result_range,
                visible_after_ordinal: result_range.end,
                type_site: BindingTypeSite::Source(result_range),
                status: BindingStatus::Active,
                captured: CapturedFreeVariables::default(),
                diagnostics: Vec::new(),
                recovery: BindingRecoveryState::Normal,
            })
        });
        let owned = std::iter::once(binding)
            .chain(result_binding)
            .collect::<Vec<_>>();
        contexts.insert(BindingContextDraft {
            owner: BindingContextOwner::SourceStatement {
                source_range: range(block)?,
            },
            parent: Some(module_context),
            layer: BindingContextLayer::Block,
            lexical_scope: Some(scope.clone()),
            bindings: owned.clone(),
            visible_bindings: owned,
            recovery: BindingContextRecovery::Normal,
        });
        profiles.push((
            *algorithm,
            owner.symbol().clone(),
            terminating,
            *header,
            argument,
            *ty,
            *result,
            statement,
            context,
            scope,
            binding,
            ensures,
            result_binding,
        ));
    }
    let application = application.ok_or_else(invalid)?;
    if !definiens.is_empty()
        || !originals.is_empty()
        || selected.len() != 1
        || selected.iter().next().is_none_or(|(site, s)| {
            source.resolved_node_for(*site) != Some(application) || s.symbol() != &profiles[0].1
        })
    {
        return Err(invalid());
    }
    let bindings = BindingEnv::try_new(BindingEnvParts {
        source_id: source.source_id(),
        module_id: source.module().clone(),
        contexts,
        bindings,
        diagnostics: BindingDiagnosticTable::new(),
    })
    .map_err(|_| invalid())?;
    let mut algorithms = Vec::new();
    let mut returns = Vec::new();
    let mut arguments = Vec::new();
    for (
        algorithm,
        symbol,
        terminating,
        header,
        argument,
        ty,
        result,
        statement,
        context,
        scope,
        binding,
        ensures,
        result_binding,
    ) in profiles
    {
        let mut terms = Vec::new();
        for use_site in [header, argument]
            .into_iter()
            .chain(ensures.into_iter().flat_map(|(_, operands)| operands))
        {
            let target = if ensures.is_some_and(|(_, operands)| operands[0] == use_site) {
                result_binding.ok_or_else(invalid)?
            } else {
                binding
            };
            let actual_type = if target == binding { ty } else { result };
            if bindings
                .lookup(&BindingLookupSite::new(
                    identifier(use_site)?,
                    context,
                    Some(scope.clone()),
                    range(use_site)?.start,
                ))
                .map_err(|_| invalid())?
                != BindingLookupResult::Local(target)
            {
                return Err(invalid());
            }
            terms.push(
                TermInput::new(
                    TypedSiteRef::Node(TypedNodeId::new(use_site.index())),
                    context,
                    range(use_site)?,
                    TermKind::Variable,
                )
                .with_reference(TermReference::Binding(target))
                .with_result_type(TypeExpressionInput::new(
                    TypedSiteRef::Role {
                        node: TypedNodeId::new(use_site.index()),
                        role: "algorithm.actual".into(),
                    },
                    range(actual_type)?,
                    "object",
                    TypeHeadInput::BuiltinObject,
                ))
                .with_expected_type(TypeExpressionInput::new(
                    TypedSiteRef::Role {
                        node: TypedNodeId::new(use_site.index()),
                        role: "algorithm.return".into(),
                    },
                    range(result)?,
                    "object",
                    TypeHeadInput::BuiltinObject,
                )),
            );
        }
        let formulas = ensures
            .map(|(equality, operands)| {
                Ok::<_, String>(
                    FormulaInput::new(
                        TypedSiteRef::Node(TypedNodeId::new(equality.index())),
                        context,
                        range(equality)?,
                        FormulaKind::Equality,
                    )
                    .with_terms(
                        operands
                            .map(|id| TypedSiteRef::Node(TypedNodeId::new(id.index())))
                            .to_vec(),
                    ),
                )
            })
            .transpose()?;
        let inference = TermFormulaChecker::default().infer(symbols, &bindings, terms, formulas);
        if !inference.diagnostics().is_empty()
            || inference.terms().len() != if ensures.is_some() { 4 } else { 2 }
            || inference.terms().iter().any(|(_, t)| {
                t.status != TermStatus::Inferred
                    || !t.deferred.is_empty()
                    || t.candidate_set.is_some()
            })
            || inference.formulas().iter().any(|(_, f)| {
                f.status != FormulaStatus::Checked
                    || !f.deferred.is_empty()
                    || f.candidate_set.is_some()
                    || !f.facts.is_empty()
            })
        {
            return Err(invalid());
        }
        algorithms.push(SourceAlgorithmCheck {
            typed: typed.nodes(),
            bindings: bindings.clone(),
            inference,
            algorithm: (TypedNodeId::new(algorithm.index()), symbol),
            declared_terminating: terminating,
            snapshots: BTreeMap::new(),
        });
        returns.push(TypedNodeId::new(statement.index()));
        arguments.push(TypedNodeId::new(argument.index()));
    }
    Ok(SourceUnaryChildCallCheck {
        algorithms: algorithms.try_into().map_err(|_| invalid())?,
        application: TypedNodeId::new(application.index()),
        returns: returns.try_into().map_err(|_| invalid())?,
        arguments: arguments.try_into().map_err(|_| invalid())?,
    })
}

impl SourceAlgorithmCheck<'_> {
    /// Returns the authenticated neutral source projection.
    pub const fn typed(&self) -> &crate::typed_ast::TypedArena {
        self.typed
    }

    /// Returns source-local binding identities and scopes.
    pub const fn bindings(&self) -> &BindingEnv {
        &self.bindings
    }

    /// Returns checked variable uses and their inferred types.
    pub const fn inference(&self) -> &TermFormulaInferenceOutput {
        &self.inference
    }

    /// Returns authenticated header intent, without asserting verified normal return.
    pub const fn declared_terminating(&self) -> bool {
        self.declared_terminating
    }

    /// Returns source-ordered visible binding identities at each flat snapshot.
    pub const fn snapshots(&self) -> &BTreeMap<TypedNodeId, (String, Vec<BindingId>)> {
        &self.snapshots
    }

    /// Returns the actual algorithm source node and resolver identity.
    pub const fn algorithm(&self) -> &(TypedNodeId, SymbolId) {
        &self.algorithm
    }
}

/// Checks bounded object-result algorithms, including bare set return choices, without proof credit.
pub fn check_source_algorithm_types<'a>(
    source: &SurfaceResolvedArena,
    typed: &'a crate::typed_ast::TypedArena,
    symbols: &SymbolEnv,
) -> Result<SourceAlgorithmCheck<'a>, String> {
    use crate::binding_env::{BindingLookupResult, BindingLookupSite};
    use mizar_resolve::names::{SourceVariableReferenceKind as R, SourceVariableScopeResolver};
    let invalid = || "algorithms.unsupported_source_types".to_owned();
    mizar_resolve::symbols::validate_source_symbol_env(source, symbols)?;
    if !SourceVariableSemanticsChecker::source_pattern_binding_env(source, symbols)
        .map_err(|_| invalid())?
        .bindings()
        .is_empty()
    {
        return Err(invalid());
    }
    let node = |id| source.arena().node(id).ok_or_else(invalid);
    let range = |id| match node(id)?.origin().anchor() {
        SourceAnchor::Range(range) => Ok(*range),
        _ => Err(invalid()),
    };
    let root = source.arena().root();
    if typed.len() != source.arena().len() || typed.root() != Some(TypedNodeId::new(root.index())) {
        return Err(invalid());
    }
    let mut parents = BTreeMap::new();
    for (id, current) in source.arena().iter() {
        let span = range(id)?;
        if current.origin().source_id() != source.source_id()
            || current.origin().module_id() != source.module()
            || current.origin().is_recovered()
            || matches!(current.kind(), K::ErrorRecovery(_))
            || span.source_id != source.source_id()
            || span.start > span.end
            || matches!(current.kind(), K::Root) != (id == root)
        {
            return Err(invalid());
        }
        let expected = crate::typed_ast::TypedNode::new(
            format!("{:?}", current.kind()),
            current.origin().anchor().clone(),
        )
        .with_resolved_node(id)
        .with_children(
            current
                .children()
                .iter()
                .map(|child| TypedNodeId::new(child.index()))
                .collect(),
        );
        if typed.node(TypedNodeId::new(id.index())) != Some(&expected) {
            return Err(invalid());
        }
        let mut end = span.start;
        for child in current.children() {
            let child_span = range(*child)?;
            if child_span.start < span.start
                || child_span.end > span.end
                || (id != root && child_span.start < end)
            {
                return Err(invalid());
            }
            end = child_span.end;
            if !(id == root && matches!(node(*child)?.kind(), K::Token(_)))
                && parents.insert(*child, id).is_some()
            {
                return Err(invalid());
            }
        }
    }
    if source
        .arena()
        .iter()
        .any(|(id, _)| id != root && !parents.contains_key(&id))
    {
        return Err(invalid());
    }
    let parts = |id, kind: &K| {
        let current = node(id)?;
        if current.kind() != kind {
            return Err(invalid());
        }
        Ok(current.children())
    };
    let only = |id, kind: &K| {
        let [child] = parts(id, kind)? else {
            return Err(invalid());
        };
        Ok(*child)
    };
    let identifier = |id| match node(id)?.kind() {
        K::Token(token) if token.kind == SurfaceTokenKind::Identifier => Ok(token.text.as_ref()),
        _ => Err(invalid()),
    };
    let tokens = |pairs: &[(ResolvedNodeId, &str)]| {
        for (id, expected) in pairs {
            let kind = if expected.chars().all(char::is_alphabetic) {
                SurfaceTokenKind::ReservedWord
            } else {
                SurfaceTokenKind::ReservedSymbol
            };
            if !matches!(node(*id)?.kind(), K::Token(token) if token.kind == kind && token.text.as_ref() == *expected)
            {
                return Err(invalid());
            }
        }
        Ok(())
    };
    let structural = node(root)?
        .children()
        .iter()
        .copied()
        .filter(|id| {
            !matches!(
                source.arena().node(*id).map(|n| n.kind()),
                Some(K::Token(_))
            )
        })
        .collect::<Vec<_>>();
    let [unit] = structural.as_slice() else {
        return Err(invalid());
    };
    let items = parts(only(*unit, &K::CompilationUnit)?, &K::ItemList)?;
    if let [block, claim] = items {
        let [definition, algorithm, end, semi] = parts(*block, &K::DefinitionBlockItem)? else {
            return Err(invalid());
        };
        tokens(&[(*definition, "definition"), (*end, "end"), (*semi, ";")])?;
        let [keyword, name, parameters, body, semi] = parts(*algorithm, &K::AlgorithmDefinition)?
        else {
            return Err(invalid());
        };
        tokens(&[(*keyword, "algorithm"), (*semi, ";")])?;
        let [open, close] = parts(*parameters, &K::AlgorithmParameters)? else {
            return Err(invalid());
        };
        tokens(&[(*open, "("), (*close, ")")])?;
        let [do_kw, statements, end] = parts(*body, &K::AlgorithmBody)? else {
            return Err(invalid());
        };
        tokens(&[(*do_kw, "do"), (*end, "end")])?;
        let statement = only(*statements, &K::AlgorithmStatementList)?;
        let [return_kw, semi] = parts(statement, &K::ReturnStatement)? else {
            return Err(invalid());
        };
        tokens(&[(*return_kw, "return"), (*semi, ";")])?;
        let [claim_kw, target, do_kw, theorem, end, semi] = parts(*claim, &K::ClaimBlockItem)?
        else {
            return Err(invalid());
        };
        tokens(&[
            (*claim_kw, "claim"),
            (*do_kw, "do"),
            (*end, "end"),
            (*semi, ";"),
        ])?;
        if node(*theorem)?.kind() != &K::TheoremItem {
            return Err(invalid());
        }
        let algorithm_anchor = node(*algorithm)?.origin().anchor();
        let mut owners = symbols.symbols().iter().filter(|entry| {
            entry.kind() == SymbolKind::Algorithm && entry.origin().anchor() == algorithm_anchor
        });
        let owner = owners.next().ok_or_else(invalid)?;
        let declaration = symbols
            .definitions()
            .by_symbol(owner.symbol())
            .ok_or_else(invalid)?;
        if owners.next().is_some() || owner.visibility() != Visibility::Public
            || owner.primary_spelling() != identifier(*name)?
            || declaration.kind() != DefinitionKind::Algorithm || declaration.conflict().is_some()
            || declaration.origin() != owner.origin() || declaration.contribution() != owner.contribution()
            || declaration.visibility() != owner.visibility()
            || !symbols.contributions().get(owner.contribution()).is_some_and(|entry| entry.module() == source.module() && matches!(entry.kind(), ContributionKind::LocalSource { source_id } if *source_id == source.source_id()))
        { return Err(invalid()); }
        let projection = NameSymbolProjection::current_module(
            owner.symbol().clone(),
            owner.namespace().clone(),
            identifier(*name)?,
            owner.kind(),
            owner.visibility(),
            range(*algorithm)?,
            range(*block)?.end,
        );
        let resolution = SymbolNameResolver::new(&[projection], &[]).resolve(
            source.module(),
            owner.namespace(),
            &[NameReferenceCandidate::unqualified(
                ReferenceSite::new(*target, range(*target)?, identifier(*target)?),
                node(*target)?.origin().clone(),
                range(*target)?.start,
            )],
        );
        if resolution.ids().len() != 1
            || !matches!(resolution.table().iter().next().map(|(_, entry)| entry.resolution()), Some(NameResolution::Resolved(reference)) if reference.symbol() == owner.symbol())
        {
            return Err(invalid());
        }
        let mut contexts = BindingContextTable::new();
        contexts.insert(BindingContextDraft {
            owner: BindingContextOwner::Module,
            parent: None,
            layer: BindingContextLayer::Module,
            lexical_scope: None,
            bindings: Vec::new(),
            visible_bindings: Vec::new(),
            recovery: BindingContextRecovery::Normal,
        });
        let bindings = BindingEnv::try_new(BindingEnvParts {
            source_id: source.source_id(),
            module_id: source.module().clone(),
            contexts,
            bindings: BindingTable::new(),
            diagnostics: BindingDiagnosticTable::new(),
        })
        .map_err(|_| invalid())?;
        let inference = TermFormulaChecker::default().infer(symbols, &bindings, [], []);
        return Ok(SourceAlgorithmCheck {
            typed,
            bindings,
            inference,
            algorithm: (TypedNodeId::new(algorithm.index()), owner.symbol().clone()),
            declared_terminating: false,
            snapshots: BTreeMap::new(),
        });
    }
    let [block] = items else {
        return Err(invalid());
    };
    let block = *block;
    let [definition, parameter, algorithm, end, semi] = parts(block, &K::DefinitionBlockItem)?
    else {
        return Err(invalid());
    };
    tokens(&[(*definition, "definition"), (*end, "end"), (*semi, ";")])?;
    let [let_kw, segment, semi] = parts(*parameter, &K::DefinitionParameter)? else {
        return Err(invalid());
    };
    tokens(&[(*let_kw, "let"), (*semi, ";")])?;
    let [binder, be, parameter_type] = parts(*segment, &K::QualifiedVariableSegment)? else {
        return Err(invalid());
    };
    tokens(&[
        (*be, "be"),
        (
            only(only(*parameter_type, &K::TypeExpression)?, &K::TypeHead)?,
            "object",
        ),
    ])?;
    let algorithm_parts = parts(*algorithm, &K::AlgorithmDefinition)?;
    let (declared_terminating, algorithm_parts) = if let [termination, rest @ ..] = algorithm_parts
        && node(*termination)?.kind() == &K::AlgorithmTerminationClause
    {
        tokens(&[(
            only(*termination, &K::AlgorithmTerminationClause)?,
            "terminating",
        )])?;
        (true, rest)
    } else {
        (false, algorithm_parts)
    };
    let [
        algorithm_kw,
        name,
        parameters,
        arrow,
        return_type,
        clauses @ ..,
        body,
        semi,
    ] = algorithm_parts
    else {
        return Err(invalid());
    };
    tokens(&[
        (*algorithm_kw, "algorithm"),
        (*arrow, "->"),
        (*semi, ";"),
        (
            only(only(*return_type, &K::TypeExpression)?, &K::TypeHead)?,
            "object",
        ),
    ])?;
    let [open, header_parameter, close] = parts(*parameters, &K::AlgorithmParameters)? else {
        return Err(invalid());
    };
    tokens(&[(*open, "("), (*close, ")")])?;
    let [do_kw, statements, end] = parts(*body, &K::AlgorithmBody)? else {
        return Err(invalid());
    };
    tokens(&[(*do_kw, "do"), (*end, "end")])?;
    let ensures = match clauses {
        [] => None,
        [ensures] if node(*ensures)?.kind() == &K::AlgorithmEnsuresClause => Some(*ensures),
        _ => return Err(invalid()),
    };
    let occurrences = SourceVariableScopeResolver::resolve_algorithm_occurrences(source, symbols)
        .map_err(|_| invalid())?;
    let body_statements = parts(*statements, &K::AlgorithmStatementList)?;
    let contract_profile = ensures.is_some()
        || body_statements.iter().any(|statement| {
            node(*statement)
                .is_ok_and(|node| matches!(node.kind(), K::AssertStatement | K::SnapshotStatement))
        });
    if ensures.is_some() && identifier(*binder)? == "result" {
        return Err(invalid());
    }
    let if_fail_profile = body_statements.iter().any(|statement| {
        node(*statement).is_ok_and(|node| matches!(node.kind(), K::IfStatement | K::FailStatement))
    });
    if contract_profile && !if_fail_profile {
        let Some((last, preceding)) = body_statements.split_last() else {
            return Err(invalid());
        };
        if node(*last)?.kind() != &K::ReturnStatement
            || preceding.iter().any(|statement| {
                node(*statement)
                    .is_ok_and(|node| matches!(node.kind(), K::ReturnStatement | K::BreakStatement))
            })
        {
            return Err(invalid());
        }
    }
    let algorithm_anchor = node(*algorithm)?.origin().anchor();
    let mut owners = symbols.symbols().iter().filter(|entry| {
        entry.kind() == SymbolKind::Algorithm && entry.origin().anchor() == algorithm_anchor
    });
    let owner = owners.next().ok_or_else(invalid)?;
    if owners.next().is_some()
        || owner.visibility() != Visibility::Public
        || owner.primary_spelling() != identifier(*name)?
        || !symbols.definitions().iter().any(|entry| {
            entry.symbol() == owner.symbol()
                && entry.kind() == DefinitionKind::Algorithm
                && entry.origin() == owner.origin()
                && entry.visibility() == owner.visibility()
                && entry.conflict().is_none()
        })
    {
        return Err(invalid());
    }
    let definition_context = BindingContextId::new(1);
    let body_context = BindingContextId::new(2);
    let ensures_context = BindingContextId::new(3);
    let definition_scope =
        LocalTermScope::new(vec![u32::try_from(block.index()).map_err(|_| invalid())?]);
    let body_scope = LocalTermScope::new(vec![
        u32::try_from(block.index()).map_err(|_| invalid())?,
        u32::try_from(body.index()).map_err(|_| invalid())?,
    ]);
    let mut bindings = BindingTable::new();
    let local = LocalTermBinding::new(
        identifier(*binder)?,
        definition_scope.clone(),
        range(*binder)?,
        range(*parameter)?.end,
    );
    let mut draft =
        BindingDraft::from_local_term(definition_context, BindingKind::DefinitionParameter, &local);
    draft.type_site = BindingTypeSite::Source(range(*parameter_type)?);
    let parameter_binding = bindings.insert(draft);
    let mut source_binding_sites = vec![(
        *binder,
        parameter_binding,
        SourceVariableBindingKind::DefinitionParameter,
        definition_scope.clone(),
    )];
    let mut uses = vec![(
        *header_parameter,
        *header_parameter,
        definition_context,
        None,
        false,
    )];
    let mut formulas = Vec::new();
    let mut equality_sites = Vec::new();
    let mut assignment_targets = BTreeMap::new();
    let result_binding = if let Some(ensures) = ensures {
        let [ensures_kw, expression] = parts(ensures, &K::AlgorithmEnsuresClause)? else {
            return Err(invalid());
        };
        tokens(&[(*ensures_kw, "ensures")])?;
        equality_sites.push((*expression, ensures_context));
        Some(bindings.insert(BindingDraft {
            spelling: "result".into(),
            kind: BindingKind::Generated,
            identity: BinderIdentity::Generated {
                context: ensures_context,
                counter: 0,
            },
            owner_context: ensures_context,
            declaration_range: range(*return_type)?,
            visible_after_ordinal: range(*return_type)?.end,
            type_site: BindingTypeSite::Source(range(*return_type)?),
            status: BindingStatus::Active,
            captured: CapturedFreeVariables::default(),
            diagnostics: Vec::new(),
            recovery: BindingRecoveryState::Normal,
        }))
    } else {
        None
    };
    let mut runtime_choice = None;
    let mut local_names = BTreeSet::new();
    let mut snapshots = BTreeMap::new();
    let mut snapshot_names = BTreeSet::new();
    let mut statement_order = body_statements.to_vec();
    let loop_context = BindingContextId::new(if ensures.is_some() { 4 } else { 3 });
    let mut loop_binding = None;
    if body_statements.iter().any(|id| {
        node(*id)
            .is_ok_and(|n| matches!(n.kind(), K::ForRangeStatement | K::ForCollectionStatement))
    }) {
        let [loop_site, returned] = body_statements else {
            return Err(invalid());
        };
        let current = node(*loop_site)?;
        let p = current.children();
        let do_index = if current.kind() == &K::ForRangeStatement {
            let explicit_step =
                matches!(node(p[6])?.kind(), K::Token(t) if t.text.as_ref() == "step");
            for expression in [p[3], p[5]]
                .into_iter()
                .chain(explicit_step.then_some(p[7]))
            {
                let term = only(expression, &K::TermExpression)?;
                uses.push((
                    term,
                    only(term, &K::TermReference)?,
                    body_context,
                    None,
                    false,
                ));
            }
            if explicit_step { 8 } else { 6 }
        } else {
            let term = only(p[3], &K::TermExpression)?;
            uses.push((
                term,
                only(term, &K::TermReference)?,
                body_context,
                None,
                false,
            ));
            4
        };
        let scope = LocalTermScope::new(vec![
            body_scope.path()[0],
            body_scope.path()[1],
            u32::try_from(loop_site.index()).map_err(|_| invalid())?,
        ]);
        let local = LocalTermBinding::new(
            identifier(p[1])?,
            scope.clone(),
            range(p[1])?,
            range(p[do_index])?.end,
        );
        let binding = bindings.insert(BindingDraft::from_local_term(
            loop_context,
            BindingKind::LetBinding,
            &local,
        ));
        source_binding_sites.push((
            p[1],
            binding,
            SourceVariableBindingKind::AlgorithmLocal,
            scope.clone(),
        ));
        for annotation in &p[do_index + 1..p.len() - 3] {
            let [_, formula, _] = parts(*annotation, &K::LoopInvariantClause)? else {
                return Err(invalid());
            };
            equality_sites.push((*formula, loop_context));
        }
        let nested = parts(p[p.len() - 3], &K::AlgorithmStatementList)?;
        loop_binding = Some((*loop_site, binding, scope));
        statement_order = nested.iter().copied().chain([*returned]).collect();
    }
    if body_statements
        .iter()
        .any(|id| node(*id).is_ok_and(|node| node.kind() == &K::WhileStatement))
    {
        let [initial, loop_site, returned] = body_statements else {
            return Err(invalid());
        };
        if node(*initial)?.kind() != &K::VariableDeclaration
            || node(*returned)?.kind() != &K::ReturnStatement
            || ensures.is_none()
        {
            return Err(invalid());
        }
        let [var, _, _] = node(*initial)?.children() else {
            return Err(invalid());
        };
        tokens(&[(*var, "var")])?;
        let [while_kw, condition, do_kw, invariant, nested, end, semi] =
            parts(*loop_site, &K::WhileStatement)?
        else {
            return Err(invalid());
        };
        tokens(&[
            (*while_kw, "while"),
            (*do_kw, "do"),
            (*end, "end"),
            (*semi, ";"),
        ])?;
        if !matches!(
            node(only(*condition, &K::FormulaExpression)?)?.kind(),
            K::PrefixFormula(_)
        ) {
            return Err(invalid());
        }
        let [invariant_kw, formula, semi] = parts(*invariant, &K::LoopInvariantClause)? else {
            return Err(invalid());
        };
        tokens(&[(*invariant_kw, "invariant"), (*semi, ";")])?;
        if node(only(*formula, &K::FormulaExpression)?)?.kind() != &K::BuiltinPredicateApplication {
            return Err(invalid());
        }
        let [assignment] = parts(*nested, &K::AlgorithmStatementList)? else {
            return Err(invalid());
        };
        if node(*assignment)?.kind() != &K::AssignmentStatement {
            return Err(invalid());
        }
        equality_sites.extend([(*condition, body_context), (*formula, body_context)]);
        statement_order = vec![*initial, *assignment, *returned];
    }
    let mut pending = statement_order.into_iter().rev().collect::<Vec<_>>();
    let mut statement_order = Vec::new();
    while let Some(statement) = pending.pop() {
        statement_order.push(statement);
        if node(statement)?.kind() != &K::IfStatement {
            continue;
        }
        let [if_kw, condition, do_kw, then_body, tail @ ..] = parts(statement, &K::IfStatement)?
        else {
            return Err(invalid());
        };
        tokens(&[(*if_kw, "if"), (*do_kw, "do")])?;
        equality_sites.push((*condition, body_context));
        let then_body = parts(*then_body, &K::AlgorithmStatementList)?;
        let else_body = match tail {
            [else_kw, nested] if node(*nested)?.kind() == &K::IfStatement => {
                tokens(&[(*else_kw, "else")])?;
                std::slice::from_ref(nested)
            }
            [end, semi] => {
                tokens(&[(*end, "end"), (*semi, ";")])?;
                &[][..]
            }
            [else_kw, nested, end, semi] => {
                tokens(&[(*else_kw, "else"), (*end, "end"), (*semi, ";")])?;
                parts(*nested, &K::AlgorithmStatementList)?
            }
            _ => return Err(invalid()),
        };
        for child in then_body.iter().chain(else_body) {
            if !matches!(
                node(*child)?.kind(),
                K::IfStatement | K::ReturnStatement | K::FailStatement
            ) {
                return Err(invalid());
            }
        }
        pending.extend(else_body.iter().rev().copied());
        pending.extend(then_body.iter().rev().copied());
    }
    for statement in &statement_order {
        match node(*statement)?.kind() {
            K::IfStatement => {}
            K::FailStatement => {
                let [fail_kw, semi] = node(*statement)?.children() else {
                    return Err(invalid());
                };
                tokens(&[(*fail_kw, "fail"), (*semi, ";")])?;
                if declared_terminating {
                    return Err(invalid());
                }
            }
            K::VariableDeclaration => {
                let declaration = node(*statement)?.children();
                let declaration = if let [ghost, rest @ ..] = declaration
                    && matches!(node(*ghost)?.kind(), K::Token(token) if token.text.as_ref() == "ghost")
                {
                    tokens(&[(*ghost, "ghost")])?;
                    rest
                } else {
                    declaration
                };
                let [var, binding, semi] = declaration else {
                    return Err(invalid());
                };
                let keyword = match node(*var)?.kind() {
                    K::Token(token) if matches!(token.text.as_ref(), "var" | "const") => {
                        token.text.as_ref()
                    }
                    _ => return Err(invalid()),
                };
                tokens(&[(*var, keyword), (*semi, ";")])?;
                let [binder, assign, initializer] = parts(*binding, &K::VariableBinding)? else {
                    return Err(invalid());
                };
                tokens(&[(*assign, ":=")])?;
                if !local_names.insert(identifier(*binder)?) {
                    return Err(invalid());
                }
                let local = LocalTermBinding::new(
                    identifier(*binder)?,
                    body_scope.clone(),
                    range(*binder)?,
                    range(*binding)?.end,
                );
                let binding = bindings.insert(BindingDraft::from_local_term(
                    body_context,
                    BindingKind::LetBinding,
                    &local,
                ));
                source_binding_sites.push((
                    *binder,
                    binding,
                    SourceVariableBindingKind::AlgorithmLocal,
                    body_scope.clone(),
                ));
                let term = only(*initializer, &K::TermExpression)?;
                uses.push((
                    term,
                    only(term, &K::TermReference)?,
                    body_context,
                    Some(binding),
                    false,
                ));
            }
            K::SnapshotStatement => {
                let [keyword, name, semi] = node(*statement)?.children() else {
                    return Err(invalid());
                };
                tokens(&[(*keyword, "snapshot"), (*semi, ";")])?;
                let name = identifier(*name)?.to_owned();
                if !snapshot_names.insert(name.clone()) {
                    return Err(invalid());
                }
                snapshots.insert(TypedNodeId::new(statement.index()), (name, Vec::new()));
            }
            K::AssignmentStatement => {
                let [target, assign, value, semi] = node(*statement)?.children() else {
                    return Err(invalid());
                };
                tokens(&[(*assign, ":="), (*semi, ";")])?;
                let target_token = only(*target, &K::Lvalue)?;
                let term = only(*value, &K::TermExpression)?;
                uses.push((*target, target_token, body_context, None, false));
                uses.push((
                    term,
                    only(term, &K::TermReference)?,
                    body_context,
                    None,
                    false,
                ));
                assignment_targets.insert(term, *target);
            }
            K::AssertStatement => {
                let [assert, expression, semi] = node(*statement)?.children() else {
                    return Err(invalid());
                };
                tokens(&[(*assert, "assert"), (*semi, ";")])?;
                let context = if let Some((loop_site, ..)) = loop_binding
                    && range(*statement)?.end <= range(loop_site)?.end
                {
                    loop_context
                } else {
                    body_context
                };
                equality_sites.push((*expression, context));
            }
            K::ReturnStatement => {
                let [return_kw, value, semi] = node(*statement)?.children() else {
                    return Err(invalid());
                };
                tokens(&[(*return_kw, "return"), (*semi, ";")])?;
                let term = only(*value, &K::TermExpression)?;
                if node(term)?.kind() == &K::ChoiceTerm {
                    let [the, target] = parts(term, &K::ChoiceTerm)? else {
                        return Err(invalid());
                    };
                    tokens(&[
                        (*the, "the"),
                        (
                            only(only(*target, &K::TypeExpression)?, &K::TypeHead)?,
                            "set",
                        ),
                    ])?;
                    if body_statements.len() != 1
                        || if_fail_profile
                        || ensures.is_none()
                        || runtime_choice.replace((term, *target)).is_some()
                    {
                        return Err(invalid());
                    }
                } else {
                    uses.push((
                        term,
                        only(term, &K::TermReference)?,
                        body_context,
                        None,
                        true,
                    ));
                }
            }
            K::BreakStatement => {
                let [break_kw, semi] = node(*statement)?.children() else {
                    return Err(invalid());
                };
                tokens(&[(*break_kw, "break"), (*semi, ";")])?;
            }
            _ => return Err(invalid()),
        }
    }
    for (expression, context) in equality_sites {
        let outer = only(expression, &K::FormulaExpression)?;
        let equality = if typed
            .node(TypedNodeId::new(outer.index()))
            .is_some_and(|node| node.kind.as_str() == "PrefixFormula(Not)")
            && context == body_context
        {
            let [not, child] = node(outer)?.children() else {
                return Err(invalid());
            };
            tokens(&[(*not, "not")])?;
            formulas.push(FormulaInput::new(
                TypedSiteRef::Node(TypedNodeId::new(outer.index())),
                context,
                range(outer)?,
                FormulaKind::Negation,
            ));
            *child
        } else {
            outer
        };
        let [left, equals, right] = parts(equality, &K::BuiltinPredicateApplication)? else {
            return Err(invalid());
        };
        tokens(&[(*equals, "=")])?;
        let operands = [
            only(*left, &K::TermExpression)?,
            only(*right, &K::TermExpression)?,
        ];
        for term in operands {
            uses.push((term, only(term, &K::TermReference)?, context, None, false));
        }
        formulas.push(
            FormulaInput::new(
                TypedSiteRef::Node(TypedNodeId::new(equality.index())),
                context,
                range(equality)?,
                FormulaKind::Equality,
            )
            .with_terms(
                operands
                    .map(|id| TypedSiteRef::Node(TypedNodeId::new(id.index())))
                    .to_vec(),
            ),
        );
    }
    let mut uses = uses
        .into_iter()
        .map(|usage| Ok((range(usage.1)?.start, usage)))
        .collect::<Result<Vec<_>, String>>()?;
    uses.sort_by_key(|(ordinal, _)| *ordinal);
    let mut declarations = occurrences
        .bindings()
        .iter()
        .map(|entry| {
            Ok((
                source.resolved_node_for(entry.node()).ok_or_else(invalid)?,
                entry,
            ))
        })
        .collect::<Result<BTreeMap<_, _>, String>>()?;
    if declarations.len() != occurrences.bindings().len() {
        return Err(invalid());
    }
    let mut source_binding_targets = BTreeMap::new();
    for (binder, actual, kind, scope) in source_binding_sites {
        let declaration = declarations.remove(&binder).ok_or_else(invalid)?;
        if declaration.kind() != kind
            || declaration.range() != range(binder)?
            || declaration.scope() != &scope
            || declaration.spelling() != identifier(binder)?
        {
            return Err(invalid());
        }
        source_binding_targets.insert(declaration.id(), actual);
    }
    if !declarations.is_empty() {
        return Err(invalid());
    }
    let mut ordinary_uses = occurrences
        .references()
        .iter()
        .map(|entry| {
            Ok((
                source.resolved_node_for(entry.node()).ok_or_else(invalid)?,
                entry,
            ))
        })
        .collect::<Result<BTreeMap<_, _>, String>>()?;
    if ordinary_uses.len() != occurrences.references().len() {
        return Err(invalid());
    }
    let all_bindings = bindings
        .iter()
        .filter_map(|(id, entry)| {
            (entry.kind != BindingKind::Generated
                && loop_binding
                    .as_ref()
                    .is_none_or(|(_, binding, _)| id != *binding))
            .then_some(id)
        })
        .collect::<Vec<_>>();
    let mut contexts = BindingContextTable::new();
    for (index, source_owner, scope, owned, visible) in [
        (0, None, None, Vec::new(), Vec::new()),
        (
            1,
            Some(block),
            Some(definition_scope.clone()),
            vec![parameter_binding],
            vec![parameter_binding],
        ),
        (
            2,
            Some(*body),
            Some(body_scope.clone()),
            all_bindings[1..].to_vec(),
            all_bindings,
        ),
    ] {
        contexts.insert(BindingContextDraft {
            owner: if let Some(owner) = source_owner {
                BindingContextOwner::SourceStatement {
                    source_range: range(owner)?,
                }
            } else {
                BindingContextOwner::Module
            },
            parent: if index == 0 {
                None
            } else {
                Some(BindingContextId::new(index - 1))
            },
            layer: if index == 0 {
                BindingContextLayer::Module
            } else {
                BindingContextLayer::Block
            },
            lexical_scope: scope,
            bindings: owned,
            visible_bindings: visible,
            recovery: BindingContextRecovery::Normal,
        });
    }
    if let (Some(ensures), Some(result)) = (ensures, result_binding) {
        contexts.insert(BindingContextDraft {
            owner: BindingContextOwner::SourceFormula {
                source_range: range(ensures)?,
            },
            parent: Some(definition_context),
            layer: BindingContextLayer::Expression,
            lexical_scope: Some(definition_scope.clone()),
            bindings: vec![result],
            visible_bindings: vec![parameter_binding, result],
            recovery: BindingContextRecovery::Normal,
        });
    }
    if let Some((loop_site, binding, scope)) = &loop_binding {
        contexts.insert(BindingContextDraft {
            owner: BindingContextOwner::SourceStatement {
                source_range: range(*loop_site)?,
            },
            parent: Some(body_context),
            layer: BindingContextLayer::Block,
            lexical_scope: Some(scope.clone()),
            bindings: vec![*binding],
            visible_bindings: vec![parameter_binding, *binding],
            recovery: BindingContextRecovery::Normal,
        });
    }
    let bindings = BindingEnv::try_new(BindingEnvParts {
        source_id: source.source_id(),
        module_id: source.module().clone(),
        contexts,
        bindings,
        diagnostics: BindingDiagnosticTable::new(),
    })
    .map_err(|_| invalid())?;
    for (site, (_, captures)) in &mut snapshots {
        let SourceAnchor::Range(snapshot_range) = typed.node(*site).ok_or_else(invalid)?.anchor
        else {
            return Err(invalid());
        };
        let ordinal = snapshot_range.start;
        for (id, entry) in bindings.bindings().iter() {
            if entry.kind == BindingKind::Generated {
                continue;
            }
            let lookup = BindingLookupSite::new(
                &entry.spelling,
                body_context,
                Some(body_scope.clone()),
                ordinal,
            );
            if matches!(bindings.lookup(&lookup).map_err(|_| invalid())?, BindingLookupResult::Local(found) if found == id)
            {
                captures.push(id);
            }
        }
    }
    let mut binding_types = BTreeMap::from([(parameter_binding, *parameter_type)]);
    if let Some((_, binding, _)) = &loop_binding {
        // Only the universal object top type is inferred; the loop has no written guard.
        binding_types.insert(*binding, *parameter_type);
    }
    if let Some(result) = result_binding {
        binding_types.insert(result, *return_type);
    }
    let mut terms = Vec::new();
    let mut lvalue_types = BTreeMap::new();
    for (_, (term, token, context, initialized_binding, is_return)) in uses {
        let scope = if context == loop_context {
            &loop_binding.as_ref().ok_or_else(invalid)?.2
        } else if context != body_context {
            &definition_scope
        } else {
            &body_scope
        };
        let binding = if context == ensures_context && identifier(token)? == "result" {
            result_binding.ok_or_else(invalid)?
        } else {
            let reference = ordinary_uses.remove(&term).ok_or_else(invalid)?;
            let kind = if term == *header_parameter {
                R::AlgorithmParameter
            } else if node(term)?.kind() == &K::Lvalue {
                R::AlgorithmAssignmentTarget
            } else {
                R::Term
            };
            if reference.kind() != kind
                || reference.range() != range(token)?
                || reference.scope() != scope
                || reference.spelling() != identifier(token)?
            {
                return Err(invalid());
            }
            *source_binding_targets
                .get(&reference.binding())
                .ok_or_else(invalid)?
        };
        let ty = *binding_types.get(&binding).ok_or_else(invalid)?;
        let typed_node = TypedNodeId::new(term.index());
        let type_input = |ty, role: &str| {
            Ok::<_, String>(TypeExpressionInput::new(
                TypedSiteRef::Role {
                    node: typed_node,
                    role: role.into(),
                },
                range(ty)?,
                "object",
                TypeHeadInput::BuiltinObject,
            ))
        };
        let mut input = TermInput::new(
            TypedSiteRef::Node(typed_node),
            context,
            range(term)?,
            TermKind::Variable,
        )
        .with_reference(TermReference::Binding(binding))
        .with_result_type(type_input(ty, "algorithm.actual")?);
        if is_return {
            input = input.with_expected_type(type_input(*return_type, "algorithm.return")?);
        } else if let Some(target) = assignment_targets.get(&term) {
            let expected = *lvalue_types.get(target).ok_or_else(invalid)?;
            input = input.with_expected_type(type_input(expected, "algorithm.assignment")?);
        }
        if node(term)?.kind() == &K::Lvalue {
            lvalue_types.insert(term, ty);
        }
        terms.push(input);
        if let Some(local) = initialized_binding {
            binding_types.insert(local, ty);
        }
    }
    if !ordinary_uses.is_empty() {
        return Err(invalid());
    }
    if let Some((choice, target)) = runtime_choice {
        use crate::registration_resolution::{
            ExistentialGateBaseEvidence, ExistentialGateBaseEvidenceCoverage,
            ExistentialGateBaseEvidenceKind, ExistentialGateInput, ExistentialGateOutput,
            ExistentialGateStatus,
        };
        let site = TypedSiteRef::Node(TypedNodeId::new(choice.index()));
        let actual = TypeExpressionInput::new(
            TypedSiteRef::Role {
                node: site.node(),
                role: "algorithm.actual".into(),
            },
            range(target)?,
            "set",
            TypeHeadInput::BuiltinSet,
        );
        let expected = TypeExpressionInput::new(
            TypedSiteRef::Role {
                node: site.node(),
                role: "algorithm.return".into(),
            },
            range(*return_type)?,
            "object",
            TypeHeadInput::BuiltinObject,
        );
        let database =
            crate::registration_resolution::RegistrationDatabase::from_symbol_env(symbols, []);
        let gates = ExistentialGateOutput::evaluate(
            &database,
            [ExistentialGateInput::new(
                site.clone(),
                range(choice)?,
                "builtin.set",
                "builtin.set",
                [],
            )
            .with_base_evidence(ExistentialGateBaseEvidence::new(
                ExistentialGateBaseEvidenceKind::BuiltinSet,
                "builtin.set",
                ExistentialGateBaseEvidenceCoverage::Builtin,
            ))],
        );
        if gates.len() != 1
            || !gates.diagnostics().is_empty()
            || gates.iter().any(|gate| {
                gate.status() != ExistentialGateStatus::Satisfied
                    || gate.registration().is_some()
                    || !gate.facts().is_empty()
            })
        {
            return Err(invalid());
        }
        let coercion = CoercionObligationChecker::default().check(
            symbols,
            &TypeFactTable::new(),
            [CoercionInput::new(
                site.clone(),
                range(choice)?,
                CoercionRequestKind::Widening,
                expected.clone(),
            )
            .with_from_type(actual.clone())
            .with_evidence(CoercionEvidence::BuiltinRadix)],
            [],
        );
        if !coercion.diagnostics().is_empty()
            || !coercion.initial_obligations().is_empty()
            || coercion.coercions().len() != 1
            || coercion.coercions().iter().any(|(_, row)| {
                row.site != site
                    || row.kind != CoercionKind::Widening
                    || row.status != CoercionStatus::Candidate
                    || row.obligation.is_some()
                    || row
                        .from
                        .and_then(|id| coercion.normalized_types().get(id))
                        .is_none_or(|ty| ty.head != TypeHeadRef::BuiltinSet)
                    || coercion
                        .normalized_types()
                        .get(row.to)
                        .is_none_or(|ty| ty.head != TypeHeadRef::BuiltinObject)
                    || row.supporting_facts.len() != 1
                    || row.supporting_facts.iter().any(|id| {
                        coercion.facts().get(*id).is_none_or(|fact| {
                            fact.status != FactStatus::Known
                                || !matches!(fact.provenance, FactProvenance::Builtin(_))
                        })
                    })
            })
        {
            return Err(invalid());
        }
        terms.push(
            TermInput::new(site, body_context, range(choice)?, TermKind::Choice)
                .with_result_type(actual)
                .with_expected_type(expected),
        );
    }
    let inference = TermFormulaChecker::default().infer(symbols, &bindings, terms, formulas);
    if !inference.diagnostics().is_empty()
        || !inference.facts().is_empty()
        || !inference.candidate_sets().is_empty()
    {
        return Err(invalid());
    }
    for (_, term) in inference.terms().iter() {
        let entry = inference
            .type_entries()
            .get(term.type_entry)
            .ok_or_else(invalid)?;
        let TypeEntryActual::Known(actual) = entry.actual else {
            return Err(invalid());
        };
        if term.status != TermStatus::Inferred
            || !term.deferred.is_empty()
            || term.candidate_set.is_some()
            || if term.kind == TermKind::Choice {
                runtime_choice
                    .is_none_or(|(site, _)| term.site.node() != TypedNodeId::new(site.index()))
                    || term.reference.is_some()
                    || inference.normalized_types().get(actual).is_none_or(|ty| {
                        ty.head != TypeHeadRef::BuiltinSet
                            || !ty.args.is_empty()
                            || !ty.attributes.is_empty()
                    })
                    || entry
                        .expected
                        .and_then(|id| inference.normalized_types().get(id))
                        .is_none_or(|ty| ty.head != TypeHeadRef::BuiltinObject)
            } else {
                entry.expected.is_some_and(|expected| expected != actual)
                    || inference
                        .normalized_types()
                        .get(actual)
                        .is_none_or(|ty| ty.head != TypeHeadRef::BuiltinObject)
            }
        {
            return Err(invalid());
        }
    }
    if inference.formulas().iter().any(|(_, formula)| {
        !matches!(
            (formula.kind, formula.terms.len()),
            (FormulaKind::Equality, 2) | (FormulaKind::Negation, 0)
        ) || formula.status != FormulaStatus::Checked
            || !formula.deferred.is_empty()
            || formula.candidate_set.is_some()
            || !formula.facts.is_empty()
    }) {
        return Err(invalid());
    }
    Ok(SourceAlgorithmCheck {
        typed,
        bindings,
        inference,
        algorithm: (TypedNodeId::new(algorithm.index()), owner.symbol().clone()),
        declared_terminating,
        snapshots,
    })
}

/// Checks one source-dependent mode with a constant builtin-set RHS, without proof credit.
pub fn check_source_dependent_mode_types(
    source: &SurfaceResolvedArena,
    typed: &crate::typed_ast::TypedArena,
    symbols: &SymbolEnv,
) -> Result<
    (
        BindingEnv,
        DeclarationCheckingOutput,
        TermFormulaInferenceOutput,
    ),
    String,
> {
    use crate::binding_env::{BindingLookupResult, BindingLookupSite};
    let invalid = || "modes.unsupported_dependent_source_types".to_owned();
    mizar_resolve::symbols::validate_source_symbol_env(source, symbols)?;
    let node = |id| source.arena().node(id).ok_or_else(invalid);
    let range = |id| match node(id)?.origin().anchor() {
        SourceAnchor::Range(range) => Ok(*range),
        _ => Err(invalid()),
    };
    let root = source.arena().root();
    if typed.len() != source.arena().len() || typed.root() != Some(TypedNodeId::new(root.index())) {
        return Err(invalid());
    }
    let mut parents = BTreeMap::new();
    for (id, current) in source.arena().iter() {
        let span = range(id)?;
        let expected = crate::typed_ast::TypedNode::new(
            format!("{:?}", current.kind()),
            current.origin().anchor().clone(),
        )
        .with_resolved_node(id)
        .with_children(
            current
                .children()
                .iter()
                .map(|child| TypedNodeId::new(child.index()))
                .collect(),
        );
        if typed.node(TypedNodeId::new(id.index())) != Some(&expected)
            || current.origin().source_id() != source.source_id()
            || current.origin().module_id() != source.module()
            || current.origin().is_recovered()
            || matches!(current.kind(), K::ErrorRecovery(_))
            || span.source_id != source.source_id()
            || span.start > span.end
            || matches!(current.kind(), K::Root) != (id == root)
        {
            return Err(invalid());
        }
        let mut end = span.start;
        for child in current.children() {
            let child_span = range(*child)?;
            if child_span.start < span.start
                || child_span.end > span.end
                || (id != root && child_span.start < end)
            {
                return Err(invalid());
            }
            end = child_span.end;
            if !(id == root && matches!(node(*child)?.kind(), K::Token(_)))
                && parents.insert(*child, id).is_some()
            {
                return Err(invalid());
            }
        }
    }
    if source
        .arena()
        .iter()
        .any(|(id, _)| id != root && !parents.contains_key(&id))
    {
        return Err(invalid());
    }
    let parts = |id, kind: &K| {
        let current = node(id)?;
        if current.kind() != kind {
            return Err(invalid());
        }
        Ok(current.children())
    };
    let only = |id, kind: &K| {
        let [child] = parts(id, kind)? else {
            return Err(invalid());
        };
        Ok(*child)
    };
    let identifier = |id| match node(id)?.kind() {
        K::Token(token) if token.kind == SurfaceTokenKind::Identifier => Ok(token.text.as_ref()),
        _ => Err(invalid()),
    };
    let tokens = |pairs: &[(ResolvedNodeId, &str)]| {
        for (id, expected) in pairs {
            let kind = if expected.chars().all(char::is_alphabetic) {
                SurfaceTokenKind::ReservedWord
            } else {
                SurfaceTokenKind::ReservedSymbol
            };
            if !matches!(node(*id)?.kind(), K::Token(token) if token.kind == kind && token.text.as_ref() == *expected)
            {
                return Err(invalid());
            }
        }
        Ok(())
    };
    let site = |id: ResolvedNodeId| TypedSiteRef::Node(TypedNodeId::new(id.index()));
    let role = |id: ResolvedNodeId, name: &str| TypedSiteRef::Role {
        node: TypedNodeId::new(id.index()),
        role: name.into(),
    };
    let builtin = |id, owner| {
        let token = only(only(id, &K::TypeExpression)?, &K::TypeHead)?;
        let head = match node(token)?.kind() {
            K::Token(token) if token.kind == SurfaceTokenKind::ReservedWord => {
                match token.text.as_ref() {
                    "set" => TypeHeadInput::BuiltinSet,
                    "object" => TypeHeadInput::BuiltinObject,
                    _ => return Err(invalid()),
                }
            }
            _ => return Err(invalid()),
        };
        Ok(TypeExpressionInput::new(
            owner,
            range(id)?,
            if head == TypeHeadInput::BuiltinSet {
                "set"
            } else {
                "object"
            },
            head,
        ))
    };
    let structural = node(root)?
        .children()
        .iter()
        .copied()
        .filter(|id| {
            !matches!(
                source.arena().node(*id).map(|n| n.kind()),
                Some(K::Token(_))
            )
        })
        .collect::<Vec<_>>();
    let [unit] = structural.as_slice() else {
        return Err(invalid());
    };
    let [block, reserve, theorem] = parts(only(*unit, &K::CompilationUnit)?, &K::ItemList)? else {
        return Err(invalid());
    };
    let [definition_kw, parameter, definition, end, semi] = parts(*block, &K::DefinitionBlockItem)?
    else {
        return Err(invalid());
    };
    tokens(&[(*definition_kw, "definition"), (*end, "end"), (*semi, ";")])?;
    let [let_kw, segment, semi] = parts(*parameter, &K::DefinitionParameter)? else {
        return Err(invalid());
    };
    let [formal, be, formal_type] = parts(*segment, &K::QualifiedVariableSegment)? else {
        return Err(invalid());
    };
    tokens(&[(*let_kw, "let"), (*be, "be"), (*semi, ";")])?;
    let [mode_kw, label, colon, pattern, is_kw, rhs, semi] =
        parts(*definition, &K::ModeDefinition)?
    else {
        return Err(invalid());
    };
    identifier(*label)?;
    tokens(&[
        (*mode_kw, "mode"),
        (*colon, ":"),
        (*is_kw, "is"),
        (*semi, ";"),
    ])?;
    let [mode_name, of_kw, formal_reference] = parts(*pattern, &K::ModePattern)? else {
        return Err(invalid());
    };
    tokens(&[(*of_kw, "of")])?;
    if builtin(*formal_type, site(*formal_type))?.head != TypeHeadInput::BuiltinSet
        || builtin(*rhs, site(*rhs))?.head != TypeHeadInput::BuiltinSet
    {
        return Err(invalid());
    }
    let [reserve_kw, segment, semi] = parts(*reserve, &K::ReserveItem)? else {
        return Err(invalid());
    };
    let [reserved, for_kw, default_type] = parts(*segment, &K::ReserveSegment)? else {
        return Err(invalid());
    };
    tokens(&[(*reserve_kw, "reserve"), (*for_kw, "for"), (*semi, ";")])?;
    builtin(*default_type, site(*default_type))?;
    let [theorem_kw, label, colon, expression, proof, semi] = parts(*theorem, &K::TheoremItem)?
    else {
        return Err(invalid());
    };
    identifier(*label)?;
    tokens(&[(*theorem_kw, "theorem"), (*colon, ":"), (*semi, ";")])?;
    let outer = only(*expression, &K::FormulaExpression)?;
    let universal = node(outer)?.kind();
    if format!("{universal:?}") != "QuantifiedFormula(Universal)" {
        return Err(invalid());
    }
    let [for_kw, outer_segment, inner] = parts(outer, universal)? else {
        return Err(invalid());
    };
    tokens(&[(*for_kw, "for")])?;
    let [for_kw, inner_segment, holds, header_equality] = parts(*inner, universal)? else {
        return Err(invalid());
    };
    tokens(&[(*for_kw, "for"), (*holds, "holds")])?;
    let [header_m, being, header_type] = parts(*inner_segment, &K::QuantifierVariableSegment)?
    else {
        return Err(invalid());
    };
    tokens(&[(*being, "being")])?;
    let [proof_kw, first_let, second_let, conclusion, end] = parts(*proof, &K::ProofBlock)? else {
        return Err(invalid());
    };
    tokens(&[(*proof_kw, "proof"), (*end, "end")])?;
    let [let_kw, local_segment, semi] = parts(*first_let, &K::LetStatement)? else {
        return Err(invalid());
    };
    tokens(&[(*let_kw, "let"), (*semi, ";")])?;
    let [let_kw, segment, semi] = parts(*second_let, &K::LetStatement)? else {
        return Err(invalid());
    };
    tokens(&[(*let_kw, "let"), (*semi, ";")])?;
    let [local_m, be, local_type] = parts(*segment, &K::QualifiedVariableSegment)? else {
        return Err(invalid());
    };
    tokens(&[(*be, "be")])?;
    let [thus, proposition, semi] = parts(*conclusion, &K::ConclusionStatement)? else {
        return Err(invalid());
    };
    tokens(&[(*thus, "thus"), (*semi, ";")])?;
    let proof_equality = only(only(*proposition, &K::Proposition)?, &K::FormulaExpression)?;
    let definition_anchor = node(*definition)?.origin().anchor();
    let owner = symbols
        .symbols()
        .iter()
        .find(|entry| {
            entry.kind() == SymbolKind::Mode && entry.origin().anchor() == definition_anchor
        })
        .ok_or_else(invalid)?;
    let defined = symbols
        .definitions()
        .by_symbol(owner.symbol())
        .ok_or_else(invalid)?;
    if defined.kind() != DefinitionKind::Mode || defined.conflict().is_some()
        || defined.origin() != owner.origin() || defined.contribution() != owner.contribution()
        || !symbols.contributions().get(owner.contribution()).is_some_and(|entry| entry.module() == source.module() && matches!(entry.kind(), ContributionKind::LocalSource { source_id } if *source_id == source.source_id()))
    { return Err(invalid()); }
    let name = match node(*mode_name)?.kind() {
        K::Token(token)
            if matches!(
                token.kind,
                SurfaceTokenKind::Identifier | SurfaceTokenKind::UserSymbol
            ) =>
        {
            token.text.as_ref()
        }
        _ => return Err(invalid()),
    };
    let projection = NameSymbolProjection::current_module(
        owner.symbol().clone(),
        owner.namespace().clone(),
        name,
        owner.kind(),
        owner.visibility(),
        range(*definition)?,
        range(*block)?.end,
    );
    let owners = [root, *block, outer, *inner, *proof];
    let context = |index| BindingContextId::new(index);
    let scope = |index: usize| {
        LocalTermScope::new(if index == 3 {
            vec![outer.index() as u32, inner.index() as u32]
        } else if index == 0 {
            vec![]
        } else {
            vec![owners[index].index() as u32]
        })
    };
    let mut first_binders = Vec::new();
    for (segment, kind, keyword) in [
        (*outer_segment, K::QuantifierVariableSegment, "being"),
        (*local_segment, K::QualifiedVariableSegment, "be"),
    ] {
        let (binder, ty) = match parts(segment, &kind)? {
            [binder] if identifier(*binder)? == identifier(*reserved)? => (*binder, *default_type),
            [binder, separator, ty] => {
                tokens(&[(*separator, keyword)])?;
                builtin(*ty, site(*ty))?;
                (*binder, *ty)
            }
            _ => return Err(invalid()),
        };
        first_binders.push((binder, ty));
    }
    let rows = [
        (*formal, *formal_type, *parameter, 1),
        (*reserved, *default_type, *reserve, 0),
        (first_binders[0].0, first_binders[0].1, *outer_segment, 2),
        (*header_m, *header_type, *inner_segment, 3),
        (first_binders[1].0, first_binders[1].1, *first_let, 4),
        (*local_m, *local_type, *second_let, 4),
    ];
    let mut table = BindingTable::new();
    let mut declarations = Vec::new();
    let mut binding_types = BTreeMap::new();
    let mut owned = vec![Vec::new(); 5];
    for (binder, ty, declaration, index) in &rows {
        let (kind, declaration_kind) = match index {
            0 => (
                BindingKind::ReservedVariable,
                DeclarationKind::ReservedVariable,
            ),
            1 => (
                BindingKind::DefinitionParameter,
                DeclarationKind::DefinitionParameter,
            ),
            2 | 3 => (
                BindingKind::QuantifierBinder,
                DeclarationKind::QuantifiedVariable,
            ),
            _ => (BindingKind::LetBinding, DeclarationKind::Let),
        };
        let visible = range(*declaration)?.end;
        let local = LocalTermBinding::new(
            identifier(*binder)?,
            scope(*index),
            range(*binder)?,
            visible,
        );
        let mut draft = BindingDraft::from_local_term(context(*index), kind, &local);
        draft.type_site = BindingTypeSite::Source(range(*ty)?);
        if kind == BindingKind::ReservedVariable {
            draft.identity = BinderIdentity::ReservedVariable {
                spelling: identifier(*binder)?.to_owned(),
                declaration_range: range(*binder)?,
            };
            draft.status = BindingStatus::Reserved;
        } else if kind == BindingKind::QuantifierBinder {
            draft.identity = BinderIdentity::SourceBound {
                context: context(*index),
                ordinal: u32::try_from(visible).map_err(|_| invalid())?,
            };
        }
        let binding = table.insert(draft);
        owned[*index].push(binding);
        binding_types.insert(binding, *ty);
        declarations.push(DeclarationInput::new(
            binding,
            context(*index),
            site(*binder),
            range(*binder)?,
            declaration_kind,
        ));
    }
    let formal_binding = owned[1][0];
    let mut contexts = BindingContextTable::new();
    let mut context_inputs = Vec::new();
    for index in 0..5 {
        let mut visible = owned[0].clone();
        if index != 0 {
            visible.extend(&owned[index]);
        }
        if index == 3 {
            visible.extend(&owned[2]);
        }
        contexts.insert(BindingContextDraft {
            owner: if index == 0 {
                BindingContextOwner::Module
            } else if index == 2 || index == 3 {
                BindingContextOwner::SourceFormula {
                    source_range: range(owners[index])?,
                }
            } else {
                BindingContextOwner::SourceStatement {
                    source_range: range(owners[index])?,
                }
            },
            parent: if index == 0 {
                None
            } else {
                Some(context(if index == 3 { 2 } else { 0 }))
            },
            layer: if index == 0 {
                BindingContextLayer::Module
            } else if index == 2 || index == 3 {
                BindingContextLayer::Expression
            } else if index == 4 {
                BindingContextLayer::Proof
            } else {
                BindingContextLayer::Declaration
            },
            lexical_scope: Some(scope(index)),
            bindings: owned[index].clone(),
            visible_bindings: visible,
            recovery: BindingContextRecovery::Normal,
        });
        context_inputs.push(DeclarationContextInput::new(
            context(index),
            site(owners[index]),
            range(owners[index])?,
        ));
    }
    let bindings = BindingEnv::try_new(BindingEnvParts {
        source_id: source.source_id(),
        module_id: source.module().clone(),
        contexts,
        bindings: table,
        diagnostics: BindingDiagnosticTable::new(),
    })
    .map_err(|_| invalid())?;
    let lookup = |token, index| {
        let BindingLookupResult::Local(binding) = bindings
            .lookup(&BindingLookupSite::new(
                identifier(token)?,
                context(index),
                Some(scope(index)),
                range(token)?.start,
            ))
            .map_err(|_| invalid())?
        else {
            return Err(invalid());
        };
        Ok(binding)
    };
    if lookup(*formal_reference, 1)? != formal_binding {
        return Err(invalid());
    }
    let mut terms = Vec::new();
    let mut applications = Vec::new();
    for (application, index) in [(*header_type, 3), (*local_type, 4)] {
        let [head, arguments] = parts(only(application, &K::TypeExpression)?, &K::TypeHead)? else {
            return Err(invalid());
        };
        let head = only(only(*head, &K::QualifiedSymbol)?, &K::PathSegment)?;
        let spelling = match node(head)?.kind() {
            K::Token(token) => token.text.as_ref(),
            _ => return Err(invalid()),
        };
        let resolution = SymbolNameResolver::new(std::slice::from_ref(&projection), &[]).resolve(
            source.module(),
            owner.namespace(),
            &[NameReferenceCandidate::unqualified(
                ReferenceSite::new(head, range(head)?, spelling),
                node(head)?.origin().clone(),
                range(head)?.start,
            )],
        );
        if !matches!(resolution.table().iter().next().map(|(_, entry)| entry.resolution()), Some(NameResolution::Resolved(reference)) if reference.symbol() == owner.symbol())
        {
            return Err(invalid());
        }
        let [of_kw, argument] = parts(*arguments, &K::TypeArguments)? else {
            return Err(invalid());
        };
        tokens(&[(*of_kw, "of")])?;
        let term = only(*argument, &K::TermExpression)?;
        let actual = lookup(only(term, &K::TermReference)?, index)?;
        if !matches!(
            bindings.bindings().get(actual).map(|entry| entry.kind),
            Some(BindingKind::QuantifierBinder | BindingKind::LetBinding)
        ) {
            return Err(invalid());
        }
        let actual_type = *binding_types.get(&actual).ok_or_else(invalid)?;
        terms.push(
            TermInput::new(site(term), context(index), range(term)?, TermKind::Variable)
                .with_reference(TermReference::Binding(actual))
                .with_result_type(builtin(actual_type, role(term, "dependent-mode.actual"))?)
                .with_expected_type(builtin(
                    *formal_type,
                    role(term, "dependent-mode.formal-guard"),
                )?),
        );
        applications.push(application);
    }
    let arguments = TermFormulaChecker::default().infer(symbols, &bindings, terms.clone(), []);
    if !arguments.diagnostics().is_empty() || arguments.terms().iter().count() != 2 {
        return Err(invalid());
    }
    for (_, term) in arguments.terms().iter() {
        let entry = arguments
            .type_entries()
            .get(term.type_entry)
            .ok_or_else(invalid)?;
        let TypeEntryActual::Known(actual) = entry.actual else {
            return Err(invalid());
        };
        if entry.status != TypeStatus::Known
            || term.status != TermStatus::Inferred
            || !term.deferred.is_empty()
            || entry.expected != Some(actual)
            || arguments
                .normalized_types()
                .get(actual)
                .is_none_or(|ty| ty.head != TypeHeadRef::BuiltinSet)
        {
            return Err(invalid());
        }
    }
    let mut instantiated = BTreeMap::new();
    for application in applications {
        // Substitution leaves the authenticated formal-free RHS unchanged.
        instantiated.insert(application, builtin(*rhs, site(application))?);
    }
    for input in &mut declarations {
        let ty = binding_types[&input.binding];
        let expression = if let Some(rhs) = instantiated.get(&ty) {
            rhs.clone()
        } else {
            builtin(
                ty,
                TypedSiteRef::Role {
                    node: match input.site {
                        TypedSiteRef::Node(id) => id,
                        _ => return Err(invalid()),
                    },
                    role: "dependent-mode.declared-type".into(),
                },
            )?
        };
        if input.kind == DeclarationKind::ReservedVariable {
            input.reserved_default =
                Some(ReservedDefaultPayload::new(expression.site.clone(), false));
        }
        input.type_expression = Some(expression);
    }
    let checked =
        DeclarationChecker::default().check(symbols, &bindings, context_inputs, declarations);
    if !checked.diagnostics().is_empty()
        || checked.declarations().iter().count() != rows.len()
        || checked.declarations().iter().any(|(_, declaration)| {
            declaration.status != DeclarationStatus::Checked
                || !declaration.deferred.is_empty()
                || declaration
                    .type_entry
                    .and_then(|id| checked.type_entries().get(id))
                    .is_none_or(|entry| {
                        entry.status != TypeStatus::Known
                            || !matches!(entry.actual, TypeEntryActual::Known(_))
                    })
        })
    {
        return Err(invalid());
    }
    // Spec 17.3.4 supplies inhabitation of the plain set RHS under the checked formal guard.
    for (_, declaration) in checked.declarations().iter().filter(|(_, entry)| {
        entry.type_site.as_ref().is_some_and(|site| {
            instantiated
                .keys()
                .any(|id| *site == TypedSiteRef::Node(TypedNodeId::new(id.index())))
        })
    }) {
        let entry = checked
            .type_entries()
            .get(declaration.type_entry.ok_or_else(invalid)?)
            .ok_or_else(invalid)?;
        let TypeEntryActual::Known(id) = entry.actual else {
            return Err(invalid());
        };
        let ty = checked.normalized_types().get(id).ok_or_else(invalid)?;
        if ty.status != NormalizedTypeStatus::Known
            || ty.head != TypeHeadRef::BuiltinSet
            || !ty.args.is_empty()
            || ty.attributes != AttributeSet::empty()
        {
            return Err(invalid());
        }
    }
    let mut formulas = Vec::new();
    for (equality, index) in [(*header_equality, 3), (proof_equality, 4)] {
        let [left, equals, right] = parts(equality, &K::BuiltinPredicateApplication)? else {
            return Err(invalid());
        };
        tokens(&[(*equals, "=")])?;
        let mut operands = Vec::new();
        for expression in [left, right] {
            let term = only(*expression, &K::TermExpression)?;
            let binding = lookup(only(term, &K::TermReference)?, index)?;
            let ty = binding_types[&binding];
            let mut actual = if let Some(rhs) = instantiated.get(&ty) {
                rhs.clone()
            } else {
                builtin(ty, site(ty))?
            };
            actual.site = role(term, "dependent-mode.actual");
            terms.push(
                TermInput::new(site(term), context(index), range(term)?, TermKind::Variable)
                    .with_reference(TermReference::Binding(binding))
                    .with_result_type(actual),
            );
            operands.push(site(term));
        }
        formulas.push(
            FormulaInput::new(
                site(equality),
                context(index),
                range(equality)?,
                FormulaKind::Equality,
            )
            .with_terms(operands),
        );
    }
    let inference = TermFormulaChecker::default().infer(symbols, &bindings, terms, formulas);
    if !inference.diagnostics().is_empty()
        || !inference.candidate_sets().is_empty()
        || inference.terms().iter().count() != 6
        || inference.formulas().iter().count() != 2
        || inference.terms().iter().any(|(_, term)| {
            term.status != TermStatus::Inferred
                || !term.deferred.is_empty()
                || inference
                    .type_entries()
                    .get(term.type_entry)
                    .is_none_or(|entry| {
                        entry.status != TypeStatus::Known
                            || !matches!(entry.actual, TypeEntryActual::Known(_))
                    })
        })
        || inference.formulas().iter().any(|(_, formula)| {
            formula.status != FormulaStatus::Checked
                || !formula.deferred.is_empty()
                || !formula.facts.is_empty()
        })
    {
        return Err(invalid());
    }
    Ok((bindings, checked, inference))
}

/// Checks bounded binary set-functor synonyms and predicate antonyms using actual locus identities.
/// Returns original-root applications and argument viability, without unfolding or proof credit.
pub fn check_source_functor_synonym_types(
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
    typed: &crate::typed_ast::TypedArena,
    profile: mizar_resolve::env::RelationKind,
) -> Result<
    (
        TypeNormalizationOutput,
        crate::overload_resolution::OverloadCollectionOutput,
        crate::overload_resolution::CandidateViabilityOutput,
    ),
    String,
> {
    use crate::overload_resolution::*;
    use mizar_resolve::env::RelationKind;
    let invalid = || "notation.synonym.unsupported_source_types".to_owned();
    let antonym = match profile {
        RelationKind::Synonym => false,
        RelationKind::Antonym => true,
        _ => return Err(invalid()),
    };
    mizar_resolve::symbols::validate_source_symbol_env(source, symbols)?;
    if typed.len() != source.arena().len()
        || typed.root() != Some(TypedNodeId::new(source.arena().root().index()))
    {
        return Err(invalid());
    }
    for (id, node) in source.arena().iter() {
        let expected = crate::typed_ast::TypedNode::new(
            format!("{:?}", node.kind()),
            node.origin().anchor().clone(),
        )
        .with_resolved_node(id)
        .with_children(
            node.children()
                .iter()
                .map(|id| TypedNodeId::new(id.index()))
                .collect(),
        );
        if typed.node(TypedNodeId::new(id.index())) != Some(&expected) {
            return Err(invalid());
        }
    }
    let node = |id| source.arena().node(id).ok_or_else(invalid);
    let parts = |id, kind: &K| {
        let current = node(id)?;
        if current.kind() != kind {
            return Err(invalid());
        }
        Ok(current.children())
    };
    let only = |id, kind: &K| {
        let [child] = parts(id, kind)? else {
            return Err(invalid());
        };
        Ok(*child)
    };
    let text = |id| match node(id)?.kind() {
        K::Token(token) => Ok(token.text.as_ref()),
        _ => Err(invalid()),
    };
    let tokens = |pairs: &[(ResolvedNodeId, &str)]| {
        for (id, expected) in pairs {
            let kind = if expected.chars().all(char::is_alphabetic) {
                SurfaceTokenKind::ReservedWord
            } else {
                SurfaceTokenKind::ReservedSymbol
            };
            if !matches!(node(*id)?.kind(), K::Token(token) if token.kind == kind && token.text.as_ref() == *expected)
            {
                return Err(invalid());
            }
        }
        Ok(())
    };
    let range = |id| match node(id)?.origin().anchor() {
        SourceAnchor::Range(range) => Ok(*range),
        _ => Err(invalid()),
    };
    let site = |id: ResolvedNodeId| TypedSiteRef::Node(TypedNodeId::new(id.index()));
    let formal = |id| resolve_template_formal(source, id).map_err(|_| invalid());
    let symbol = |id, kind| {
        let anchor = node(id)?.origin().anchor();
        let mut entries = symbols
            .symbols()
            .iter()
            .filter(|entry| entry.kind() == kind && entry.origin().anchor() == anchor);
        let entry = entries.next().ok_or_else(invalid)?;
        if entries.next().is_some() {
            return Err(invalid());
        }
        Ok(entry)
    };
    let grouped = |id, kind: &K, keyword| {
        let (binders, be, ty) = match parts(id, kind)? {
            [left, comma, right, be, ty] => {
                tokens(&[(*comma, ",")])?;
                if text(*left)? == text(*right)? {
                    return Err(invalid());
                }
                (vec![*left, *right], *be, *ty)
            }
            [binder, be, ty] if antonym => (vec![*binder], *be, *ty),
            _ => return Err(invalid()),
        };
        tokens(&[(be, keyword)])?;
        for binder in &binders {
            if !matches!(node(*binder)?.kind(), K::Token(token) if token.kind == SurfaceTokenKind::Identifier)
            {
                return Err(invalid());
            }
        }
        Ok((binders, ty))
    };
    let structural = node(source.arena().root())?
        .children()
        .iter()
        .copied()
        .filter(|id| {
            !matches!(
                source.arena().node(*id).map(|node| node.kind()),
                Some(K::Token(_))
            )
        })
        .collect::<Vec<_>>();
    let [unit] = structural.as_slice() else {
        return Err(invalid());
    };
    let [definition_block, alias_block, theorem] =
        parts(only(*unit, &K::CompilationUnit)?, &K::ItemList)?
    else {
        return Err(invalid());
    };
    let (definition_kw, parameter, definition, coherence, end, semi) =
        match parts(*definition_block, &K::DefinitionBlockItem)? {
            [kw, parameter, definition, coherence, end, semi] if !antonym => {
                (kw, parameter, definition, Some(coherence), end, semi)
            }
            [kw, parameter, definition, end, semi] if antonym => {
                (kw, parameter, definition, None, end, semi)
            }
            _ => return Err(invalid()),
        };
    tokens(&[(*definition_kw, "definition"), (*end, "end"), (*semi, ";")])?;
    let [let_kw, segment, semi] = parts(*parameter, &K::DefinitionParameter)? else {
        return Err(invalid());
    };
    tokens(&[(*let_kw, "let"), (*semi, ";")])?;
    let (definition_binders, parameter_type) =
        grouped(*segment, &K::QualifiedVariableSegment, "be")?;
    let (label, pattern, result_type, body) = if antonym {
        let [pred, label, colon, pattern, means, body, semi] =
            parts(*definition, &K::PredicateDefinition)?
        else {
            return Err(invalid());
        };
        tokens(&[
            (*pred, "pred"),
            (*colon, ":"),
            (*means, "means"),
            (*semi, ";"),
        ])?;
        (label, pattern, None, body)
    } else {
        let [
            func,
            label,
            colon,
            pattern,
            arrow,
            result_type,
            equals,
            body,
            semi,
        ] = parts(*definition, &K::FunctorDefinition)?
        else {
            return Err(invalid());
        };
        tokens(&[
            (*func, "func"),
            (*colon, ":"),
            (*arrow, "->"),
            (*equals, "equals"),
            (*semi, ";"),
        ])?;
        (label, pattern, Some(result_type), body)
    };
    let [left, original_name, right] = parts(
        *pattern,
        if antonym {
            &K::PredicatePattern
        } else {
            &K::FunctorPattern
        },
    )?
    else {
        return Err(invalid());
    };
    let original_formals = [formal(*left)?, formal(*right)?];
    if original_formals[0] == original_formals[1]
        || original_formals
            .iter()
            .any(|id| !definition_binders.contains(id))
    {
        return Err(invalid());
    }
    if let Some(coherence) = coherence {
        let [coherence_kw, semi] = parts(*coherence, &K::CorrectnessCondition)? else {
            return Err(invalid());
        };
        tokens(&[(*coherence_kw, "coherence"), (*semi, ";")])?;
    }
    let original = symbol(
        *definition,
        if antonym {
            SymbolKind::Predicate
        } else {
            SymbolKind::Functor
        },
    )?;
    let [definition_kw, alias_parameter, alias, end, semi] =
        parts(*alias_block, &K::DefinitionBlockItem)?
    else {
        return Err(invalid());
    };
    tokens(&[(*definition_kw, "definition"), (*end, "end"), (*semi, ";")])?;
    let [let_kw, segment, semi] = parts(*alias_parameter, &K::DefinitionParameter)? else {
        return Err(invalid());
    };
    tokens(&[(*let_kw, "let"), (*semi, ";")])?;
    let (alias_binders, _) = grouped(*segment, &K::QualifiedVariableSegment, "be")?;
    let [synonym_kw, alternate, for_kw, target, semi] = parts(*alias, &K::NotationAlias)? else {
        return Err(invalid());
    };
    tokens(&[
        (*synonym_kw, if antonym { "antonym" } else { "synonym" }),
        (*for_kw, "for"),
        (*semi, ";"),
    ])?;
    let [alt_left, alias_name, alt_right] = parts(*alternate, &K::NotationPattern)? else {
        return Err(invalid());
    };
    let [target_left, target_name, target_right] = parts(*target, &K::NotationPattern)? else {
        return Err(invalid());
    };
    let alternate_formals = [formal(*alt_left)?, formal(*alt_right)?];
    let target_formals = [formal(*target_left)?, formal(*target_right)?];
    if alternate_formals[0] == alternate_formals[1]
        || target_formals[0] == target_formals[1]
        || alternate_formals
            .iter()
            .chain(&target_formals)
            .any(|id| !alias_binders.contains(id))
        || text(*original_name)? != text(*target_name)?
        || range(*definition_block)?.end > range(*alias_block)?.start
    {
        return Err(invalid());
    }
    let alias_symbol = symbol(
        *alias,
        if antonym {
            SymbolKind::Antonym
        } else {
            SymbolKind::Synonym
        },
    )?;
    let [relation] = alias_symbol.relations() else {
        return Err(invalid());
    };
    if relation.kind() != profile || relation.target() != original.symbol() {
        return Err(invalid());
    }
    let permutation = if target_formals == alternate_formals {
        [0, 1]
    } else {
        [1, 0]
    };
    let mut type_inputs = Vec::new();
    for (id, current) in source
        .arena()
        .iter()
        .filter(|(_, node)| node.kind() == &K::TypeExpression)
    {
        tokens(&[(only(only(id, &K::TypeExpression)?, &K::TypeHead)?, "set")])?;
        let SourceAnchor::Range(span) = current.origin().anchor() else {
            return Err(invalid());
        };
        type_inputs.push(TypeExpressionInput::new(
            site(id),
            *span,
            "set",
            TypeHeadInput::BuiltinSet,
        ));
    }
    let normalization = TypeNormalizer::default().normalize(symbols, type_inputs);
    if !normalization.diagnostics().is_empty()
        || normalization
            .normalized_types()
            .iter()
            .any(|(_, ty)| ty.status != NormalizedTypeStatus::Known)
    {
        return Err(invalid());
    }
    let normalized = |id| {
        normalization
            .type_entries()
            .iter()
            .find_map(|(_, entry)| match entry.actual {
                TypeEntryActual::Known(ty) if entry.owner == site(id) => Some(ty),
                _ => None,
            })
            .ok_or_else(invalid)
    };
    let result = result_type.map(|id| normalized(*id)).transpose()?;
    let mut bindings = BTreeMap::new();
    for binder in &definition_binders {
        bindings.insert(*binder, normalized(parameter_type)?);
    }
    if antonym {
        let negation = only(only(*body, &K::FormulaDefiniens)?, &K::FormulaExpression)?;
        if format!("{:?}", node(negation)?.kind()) != "PrefixFormula(Not)" {
            return Err(invalid());
        }
        let [not, equality] = node(negation)?.children() else {
            return Err(invalid());
        };
        tokens(&[(*not, "not")])?;
        let [left, equals, right] = parts(*equality, &K::BuiltinPredicateApplication)? else {
            return Err(invalid());
        };
        tokens(&[(*equals, "=")])?;
        for operand in [*left, *right] {
            let binder = formal(only(only(operand, &K::TermExpression)?, &K::TermReference)?)?;
            if !definition_binders.contains(&binder) {
                return Err(invalid());
            }
        }
    } else {
        let body = only(
            only(only(*body, &K::TermDefiniens)?, &K::TermExpression)?,
            &K::TermReference,
        )?;
        let body_binder = formal(body)?;
        if !definition_binders.contains(&body_binder)
            || bindings.get(&body_binder).copied() != result
        {
            return Err(invalid());
        }
    }
    let [theorem_kw, _, colon, formula, proof, semi] = parts(*theorem, &K::TheoremItem)? else {
        return Err(invalid());
    };
    tokens(&[(*theorem_kw, "theorem"), (*colon, ":"), (*semi, ";")])?;
    symbol(*theorem, SymbolKind::Theorem)?;
    let quantified = only(*formula, &K::FormulaExpression)?;
    let universal = node(quantified)?.kind();
    if format!("{universal:?}") != "QuantifiedFormula(Universal)" {
        return Err(invalid());
    }
    let [for_kw, quantified_segment, holds, equality] = parts(quantified, universal)? else {
        return Err(invalid());
    };
    tokens(&[(*for_kw, "for"), (*holds, "holds")])?;
    let [proof_kw, local, conclusion, end] = parts(*proof, &K::ProofBlock)? else {
        return Err(invalid());
    };
    tokens(&[(*proof_kw, "proof"), (*end, "end")])?;
    let [let_kw, local_segment, semi] = parts(*local, &K::LetStatement)? else {
        return Err(invalid());
    };
    tokens(&[(*let_kw, "let"), (*semi, ";")])?;
    let (thus, proposition, justification, semi) =
        match parts(*conclusion, &K::ConclusionStatement)? {
            [thus, proposition, justification, semi] if !antonym => {
                (thus, proposition, Some(justification), semi)
            }
            [thus, proposition, semi] if antonym => (thus, proposition, None, semi),
            _ => return Err(invalid()),
        };
    tokens(&[(*thus, "thus"), (*semi, ";")])?;
    if let Some(justification) = justification {
        let [by, references] = parts(*justification, &K::JustificationClause)? else {
            return Err(invalid());
        };
        tokens(&[(*by, "by")])?;
        if text(only(only(*references, &K::ReferenceList)?, &K::Reference)?)? != text(*label)? {
            return Err(invalid());
        }
    }
    let proof_equality = only(only(*proposition, &K::Proposition)?, &K::FormulaExpression)?;
    let mut sites = Vec::new();
    let mut candidates = Vec::new();
    let mut actuals = Vec::new();
    for (segment, kind, keyword, equality) in [
        (
            *quantified_segment,
            K::QuantifierVariableSegment,
            "being",
            *equality,
        ),
        (
            *local_segment,
            K::QualifiedVariableSegment,
            "be",
            proof_equality,
        ),
    ] {
        let (local_binders, ty) = grouped(segment, &kind, keyword)?;
        for binder in &local_binders {
            bindings.insert(*binder, normalized(ty)?);
        }
        let (application, arguments) = if antonym {
            let segment = only(equality, &K::PredicateApplication)?;
            let segment_parts = predicate_segment_parts(source, segment).ok_or_else(invalid)?;
            let [left, head, right] = segment_parts.as_slice() else {
                return Err(invalid());
            };
            let head = only(
                only(only(*head, &K::PredicateHead)?, &K::QualifiedSymbol)?,
                &K::PathSegment,
            )?;
            if text(head)? != text(*alias_name)? {
                return Err(invalid());
            }
            (
                equality,
                [
                    only(*left, &K::TermExpression)?,
                    only(*right, &K::TermExpression)?,
                ],
            )
        } else {
            let [left, equals, right] = parts(equality, &K::BuiltinPredicateApplication)? else {
                return Err(invalid());
            };
            tokens(&[(*equals, "=")])?;
            let application = only(*left, &K::TermExpression)?;
            let [left, head, right_argument] = node(application)?.children() else {
                return Err(invalid());
            };
            if !matches!(node(application)?.kind(), K::InfixExpression(operator) if operator.spelling.as_ref() == text(*head)?)
                || text(*head)? != text(*alias_name)?
            {
                return Err(invalid());
            }
            let rhs = formal(only(only(*right, &K::TermExpression)?, &K::TermReference)?)?;
            if !local_binders.contains(&rhs) || bindings.get(&rhs).copied() != result {
                return Err(invalid());
            }
            (application, [*left, *right_argument])
        };
        if range(*alias_block)?.end > range(application)?.start {
            return Err(invalid());
        }
        let mut argument_types = Vec::new();
        for argument in arguments {
            let binder = formal(only(argument, &K::TermReference)?)?;
            if !local_binders.contains(&binder) {
                return Err(invalid());
            }
            argument_types.push(*bindings.get(&binder).ok_or_else(invalid)?);
        }
        let key = OverloadSiteKey::new(format!("source-synonym:{}", application.index()));
        sites.push(OverloadSiteInput {
            key: key.clone(),
            owner: site(application),
            source_range: range(application)?,
            kind: if antonym {
                OverloadSiteKind::PredicateApplication
            } else {
                OverloadSiteKind::FunctorApplication
            },
            name: OverloadNameKey::new(text(*alias_name)?),
            arguments: permutation.map(|index| site(arguments[index])).to_vec(),
            expected: None,
            source_qua: Vec::new(),
            recovery: OverloadSiteRecovery::Normal,
        });
        candidates.push(OverloadCandidateInput {
            site: key,
            symbol: original.symbol().clone(),
            ordinary_root: original.symbol().clone(),
            declaration_kind: if antonym {
                CandidateDeclarationKind::Predicate
            } else {
                CandidateDeclarationKind::Functor
            },
            parameters: original_formals.iter().map(|id| bindings[id]).collect(),
            result,
            origin: CandidateOrigin::Ordinary,
            template: None,
            coherence: None,
            provenance: CandidateProvenance {
                stable_key: CandidateProvenanceKey::new(format!(
                    "source-declaration:{}",
                    range(*definition)?.start
                )),
                source_range: Some(range(*definition)?),
                scope: CandidateScope::Local,
                declaration_order: 0,
            },
        });
        actuals.push((
            site(application),
            permutation.map(|index| argument_types[index]),
        ));
    }
    let collection = OverloadCollectionOutput::collect(sites, candidates);
    let expansion = TemplateExpansionOutput::expand(&collection);
    let mut evidence = Vec::new();
    for (candidate, entry) in expansion.candidates().iter() {
        let owner = &collection
            .sites()
            .get(entry.site)
            .ok_or_else(invalid)?
            .owner;
        let (_, actuals) = actuals
            .iter()
            .find(|(site, _)| site == owner)
            .ok_or_else(invalid)?;
        evidence.push(CandidateViabilityInput {
            candidate,
            arguments: actuals
                .iter()
                .map(|actual| ArgumentViabilityEvidence::Exact { actual: *actual })
                .collect(),
        });
    }
    let viability = CandidateViabilityOutput::filter(&expansion, evidence);
    if !collection.diagnostics().is_empty() || !expansion.diagnostics().is_empty() || !viability.diagnostics().is_empty()
        || collection.sites().len() != 2 || collection.candidates().len() != 2 || expansion.candidates().len() != 2 || viability.decisions().len() != 2
        || viability.decisions().iter().any(|(_, decision)| !matches!(&decision.status, CandidateViabilityStatus::Viable { views } if views.len() == 2)) { return Err(invalid()); }
    Ok((normalization, collection, viability))
}

/// Checks a narrower predicate declaration against a freshly matched local registration.
/// The database is correspondence data; its producer must establish proof acceptance.
pub fn check_source_predicate_redefinition_types(
    source: &SurfaceResolvedArena,
    typed: &crate::typed_ast::TypedArena,
    symbols: &SymbolEnv,
    database: &crate::registration_resolution::RegistrationDatabase,
) -> Result<
    (
        BindingEnv,
        TermFormulaInferenceOutput,
        crate::registration_resolution::ExistentialGateOutput,
        crate::typed_ast::TypedAst,
    ),
    String,
> {
    use crate::typed_ast::{TypedArena, TypedAst, TypedAstParts};
    use crate::{registration_resolution::*, source_atomic_formula::*, source_term::*};
    let invalid = || "predicates.redefinition.unsupported_source_types".to_owned();
    // The fresh seal authenticates the entire source, including later declarations
    // and the coherence proof shape; those declarations are not proof premises.
    let checked = check_source_existential_registration_proof(source, typed, symbols)?;
    let [validation] = checked.validations() else {
        return Err(invalid());
    };
    let active = database.activated().iter().next().ok_or_else(invalid)?;
    let pending = checked
        .database()
        .pending()
        .iter()
        .next()
        .ok_or_else(invalid)?;
    if database.module_id() != source.module()
        || database.activated().len() != 1
        || !database.pending().is_empty()
        || !database.rejected().is_empty()
        || !database.diagnostics().is_empty()
        || active.source() != pending.source()
        || active.resolver_registration() != validation.resolver_registration()
        || active.validation_kind() != Some(RegistrationValidationKind::Existential)
        || active.pattern().as_str() != format!("{:?}", validation.pattern())
        || active.trigger().as_str() != format!("{:?}", validation.pattern())
        || active.correctness().as_str() != validation.correctness_provenance().as_str()
        || active.fingerprint().is_none()
        || !active.parameters().is_empty()
    {
        return Err(invalid());
    }
    let node = |id| source.arena().node(id).ok_or_else(invalid);
    let parts = |id, kind: &K| {
        let current = node(id)?;
        if current.kind() != kind {
            return Err(invalid());
        }
        Ok(current.children())
    };
    let only = |id, kind: &K| {
        let [child] = parts(id, kind)? else {
            return Err(invalid());
        };
        Ok(*child)
    };
    let range = |id| match node(id)?.origin().anchor() {
        SourceAnchor::Range(range) => Ok(*range),
        _ => Err(invalid()),
    };
    let text = |id| match node(id)?.kind() {
        K::Token(token) => Ok(token.text.as_ref()),
        _ => Err(invalid()),
    };
    let site = |id: ResolvedNodeId| TypedSiteRef::Node(TypedNodeId::new(id.index()));
    let formal = |id| resolve_template_formal(source, id).map_err(|_| invalid());
    let attributes = symbols
        .symbols()
        .iter()
        .filter(|entry| entry.kind() == SymbolKind::Attribute)
        .collect::<Vec<_>>();
    let [attribute] = attributes.as_slice() else {
        return Err(invalid());
    };
    let attribute_key = RegistrationAttributeKey::new(format!("{:?}", attribute.symbol()));
    if validation.pattern()
        != &(RegistrationValidationPattern::Existential {
            type_head: "builtin.set".into(),
            attributes: vec![attribute_key.clone()],
        })
    {
        return Err(invalid());
    }
    let registration_end = source
        .arena()
        .iter()
        .filter(|(_, n)| n.kind() == &K::RegistrationBlockItem)
        .map(|(id, _)| range(id).map(|span| span.end))
        .collect::<Result<Vec<_>, _>>()?;
    let [registration_end] = registration_end.as_slice() else {
        return Err(invalid());
    };
    let mut declarations = Vec::new();
    let mut type_inputs = Vec::new();
    for (definition, current) in source
        .arena()
        .iter()
        .filter(|(_, n)| matches!(n.kind(), K::PredicateDefinition | K::PredicateRedefinition))
    {
        let redefined = current.kind() == &K::PredicateRedefinition;
        let (pattern, body, coherence) = match current.children() {
            [_, _, _, pattern, _, body, _] if !redefined => (*pattern, *body, None),
            [_, _, _, _, pattern, _, body, _, coherence] if redefined => {
                (*pattern, *body, Some(*coherence))
            }
            _ => return Err(invalid()),
        };
        let owners = source
            .arena()
            .iter()
            .filter(|(_, n)| {
                n.kind() == &K::DefinitionBlockItem && n.children().contains(&definition)
            })
            .map(|(id, _)| id)
            .collect::<Vec<_>>();
        let [owner] = owners.as_slice() else {
            return Err(invalid());
        };
        let [_, parameter, _, _, _] = parts(*owner, &K::DefinitionBlockItem)? else {
            return Err(invalid());
        };
        let [_, segment, _] = parts(*parameter, &K::DefinitionParameter)? else {
            return Err(invalid());
        };
        let [first, _, second, _, ty] = parts(*segment, &K::QualifiedVariableSegment)? else {
            return Err(invalid());
        };
        if first == second || text(*first)? == text(*second)? {
            return Err(invalid());
        }
        let [left, head, right] = parts(pattern, &K::PredicatePattern)? else {
            return Err(invalid());
        };
        let formals = [formal(*left)?, formal(*right)?];
        if formals[0] == formals[1] || formals.iter().any(|id| ![*first, *second].contains(id)) {
            return Err(invalid());
        }
        let entries = symbols
            .symbols()
            .iter()
            .filter(|entry| {
                entry.origin().anchor() == current.origin().anchor()
                    && entry.kind()
                        == if redefined {
                            SymbolKind::Redefinition
                        } else {
                            SymbolKind::Predicate
                        }
            })
            .collect::<Vec<_>>();
        let [entry] = entries.as_slice() else {
            return Err(invalid());
        };
        let (head_type, attribute_ref) = match parts(*ty, &K::TypeExpression)? {
            [head] => (*head, None),
            [chain, head] => (*head, Some(only(*chain, &K::AttributeChain)?)),
            _ => return Err(invalid()),
        };
        if text(only(head_type, &K::TypeHead)?)? != "set" {
            return Err(invalid());
        }
        let mut input =
            TypeExpressionInput::new(site(*ty), range(*ty)?, "set", TypeHeadInput::BuiltinSet);
        if let Some(reference) = attribute_ref {
            let token = only(
                only(only(reference, &K::AttributeRef)?, &K::QualifiedSymbol)?,
                &K::PathSegment,
            )?;
            if text(token)? != attribute.primary_spelling()
                || range(*ty)?.start <= *registration_end
            {
                return Err(invalid());
            }
            input = input.with_attributes(vec![AttributeInput::new(
                attribute.symbol().clone(),
                AttributePolarity::Positive,
                range(reference)?,
                text(token)?,
            )]);
        }
        type_inputs.push(input);
        let equality = only(only(body, &K::FormulaDefiniens)?, &K::FormulaExpression)?;
        let [left, equals, right] = parts(equality, &K::BuiltinPredicateApplication)? else {
            return Err(invalid());
        };
        if text(*equals)? != "=" {
            return Err(invalid());
        }
        let operands = [
            only(*left, &K::TermExpression)?,
            only(*right, &K::TermExpression)?,
        ];
        for operand in operands {
            if !formals.contains(&formal(only(operand, &K::TermReference)?)?) {
                return Err(invalid());
            }
        }
        declarations.push((
            definition,
            *owner,
            [*first, *second],
            formals,
            *ty,
            text(*head)?.to_owned(),
            *entry,
            equality,
            operands,
            coherence,
        ));
    }
    declarations.sort_by_key(|row| range(row.0).map(|span| span.start).unwrap_or_default());
    let redefinitions = declarations
        .iter()
        .filter(|row| row.9.is_some())
        .collect::<Vec<_>>();
    let [new] = redefinitions.as_slice() else {
        return Err(invalid());
    };
    let normalization = TypeNormalizer::default().normalize(symbols, type_inputs.clone());
    if !normalization.diagnostics().is_empty() {
        return Err(invalid());
    }
    let normalized = |id| {
        normalization
            .type_entries()
            .iter()
            .find_map(|(_, entry)| match entry.actual {
                TypeEntryActual::Known(ty) if entry.owner == site(id) => {
                    normalization.normalized_types().get(ty)
                }
                _ => None,
            })
            .ok_or_else(invalid)
    };
    // No conditional clusters occur in the sealed profile: closure is precisely
    // the normalized positive attribute set, not consequences of the definition.
    let closure = |id| {
        let ty = normalized(id)?;
        if ty.status != NormalizedTypeStatus::Known
            || ty.head != TypeHeadRef::BuiltinSet
            || !ty.args.is_empty()
            || !ty.attributes.negative().is_empty()
            || ty.attributes.positive().iter().any(|a| !a.args.is_empty())
        {
            return Err(invalid());
        }
        Ok(ty
            .attributes
            .positive()
            .iter()
            .map(|a| a.symbol.clone())
            .collect::<BTreeSet<_>>())
    };
    let new_closure = closure(new.4)?;
    if new_closure != BTreeSet::from([attribute.symbol().clone()]) {
        return Err(invalid());
    }
    let binder_types = declarations
        .iter()
        .flat_map(|row| row.2.map(|binder| (binder, row.4)))
        .collect::<BTreeMap<_, _>>();
    let mut roots = Vec::new();
    for root in &declarations {
        if root.9.is_some() || root.5 != new.5 || range(root.0)?.end >= range(new.0)?.start {
            continue;
        }
        let mut strict = false;
        let mut compatible = true;
        for (old, narrower) in root.3.iter().zip(new.3) {
            let original = closure(binder_types[old])?;
            let actual = closure(binder_types[&narrower])?;
            compatible &= original.is_subset(&actual);
            strict |= original != actual;
        }
        if compatible && strict {
            roots.push(root);
        }
    }
    let [original] = roots.as_slice() else {
        return Err(invalid());
    };
    let gates = ExistentialGateOutput::evaluate(
        database,
        [ExistentialGateInput::new(
            site(new.4),
            range(new.4)?,
            active.pattern().clone(),
            active.trigger().clone(),
            [attribute_key.clone()],
        )
        .with_candidates([ExistentialGateCandidate::new(
            active.id(),
            active.pattern().clone(),
            active.correctness().clone(),
            active.evidence().clone(),
            active.trigger().clone(),
            [attribute_key],
        )
        .with_fingerprint(active.fingerprint().ok_or_else(invalid)?.clone())])],
    );
    if !gates.diagnostics().is_empty()
        || gates.iter().any(|gate| {
            gate.status() != ExistentialGateStatus::Satisfied
                || gate.registration() != Some(active.id())
                || gate.base_evidence_kind().is_some()
        })
    {
        return Err(invalid());
    }
    let mut table = BindingTable::new();
    let mut contexts = BindingContextTable::new();
    contexts.insert(BindingContextDraft {
        owner: BindingContextOwner::Module,
        parent: None,
        layer: BindingContextLayer::Module,
        lexical_scope: None,
        bindings: Vec::new(),
        visible_bindings: Vec::new(),
        recovery: BindingContextRecovery::Normal,
    });
    let mut identities = BTreeMap::new();
    for (index, declaration) in declarations.iter().enumerate() {
        let context = BindingContextId::new(index + 1);
        let scope = LocalTermScope::new(vec![
            u32::try_from(declaration.1.index()).map_err(|_| invalid())?,
        ]);
        let mut owned = Vec::new();
        for binder in declaration.2 {
            let local =
                LocalTermBinding::new(text(binder)?, scope.clone(), range(binder)?, table.len());
            let mut draft =
                BindingDraft::from_local_term(context, BindingKind::DefinitionParameter, &local);
            draft.type_site = BindingTypeSite::Source(range(declaration.4)?);
            let binding = table.insert(draft);
            owned.push(binding);
            identities.insert(binder, (binding, context));
        }
        contexts.insert(BindingContextDraft {
            owner: BindingContextOwner::SourceStatement {
                source_range: range(declaration.1)?,
            },
            parent: Some(BindingContextId::new(0)),
            layer: BindingContextLayer::Declaration,
            lexical_scope: Some(scope),
            bindings: owned.clone(),
            visible_bindings: owned,
            recovery: BindingContextRecovery::Normal,
        });
    }
    let bindings = BindingEnv::try_new(BindingEnvParts {
        source_id: source.source_id(),
        module_id: source.module().clone(),
        contexts,
        bindings: table,
        diagnostics: BindingDiagnosticTable::new(),
    })
    .map_err(|_| invalid())?;
    let mut primary = SourcePrimaryTermHandoffInput {
        source_id: source.source_id(),
        module_id: source.module().clone(),
        terms: Vec::new(),
        references: Vec::new(),
        numeric_type_requests: Vec::new(),
    };
    let mut atomic = SourceAtomicFormulaHandoffInput {
        source_id: source.source_id(),
        module_id: source.module().clone(),
        formulas: Vec::new(),
        wrappers: Vec::new(),
        predicate_segments: Vec::new(),
        predicate_heads: Vec::new(),
        candidates: Vec::new(),
        type_sites: Vec::new(),
        attributes: Vec::new(),
        edges: Vec::new(),
        requests: Vec::new(),
    };
    let mut arena = typed
        .iter()
        .map(|(_, node)| node.clone())
        .collect::<Vec<_>>();
    let mut term_inputs = Vec::new();
    let mut formula_inputs = Vec::new();
    let mut formula_ids = BTreeMap::new();
    for declaration in &declarations {
        let context = identities[&declaration.2[0]].1;
        let formula = SourceAtomicFormulaId::new(atomic.formulas.len());
        formula_ids.insert(declaration.0, formula);
        let mut operand_sites = Vec::new();
        let mut spellings = Vec::new();
        for (ordinal, term) in declaration.8.into_iter().enumerate() {
            let token = only(term, &K::TermReference)?;
            let binder = formal(token)?;
            let (binding, binding_context) = identities[&binder];
            if context != binding_context {
                return Err(invalid());
            }
            let source_ordinal = primary.terms.len();
            let term_id = SourcePrimaryTermId::new(source_ordinal);
            primary.terms.push(SourcePrimaryTermInput {
                site: site(term),
                source_range: range(term)?,
                source_ordinal,
                context,
                recovery: SourcePrimaryTermRecovery::Normal,
                spelling: text(token)?.into(),
                kind: SourcePrimaryTermKind::VariableReference,
                role: SourcePrimaryTermRole::Value,
                parent: None,
            });
            primary.references.push(SourcePrimaryTermReferenceInput {
                term: term_id,
                binding,
                role: SourcePrimaryTermReferenceRole::Variable,
            });
            let mut result_type = type_inputs
                .iter()
                .find(|input| input.site == site(declaration.4))
                .ok_or_else(invalid)?
                .clone();
            result_type.site = site(term);
            result_type.source_range = range(term)?;
            term_inputs.push(
                TermInput::new(site(term), context, range(term)?, TermKind::Variable)
                    .with_reference(TermReference::Binding(binding))
                    .with_result_type(result_type),
            );
            arena[term.index()].kind = "source.term.variable-reference".into();
            let edge = SourceAtomicEdgeId::new(atomic.edges.len());
            atomic.edges.push(SourceAtomicEdgeInput {
                formula,
                ordinal,
                role: if ordinal == 0 {
                    SourceAtomicEdgeRole::BuiltinLeftOperand
                } else {
                    SourceAtomicEdgeRole::BuiltinRightOperand
                },
                target: SourceAtomicTermTarget::Primary(term_id),
            });
            atomic.requests.push(SourceAtomicRequestInput {
                formula,
                ordinal,
                kind: SourceAtomicRequestKind::OperandExpectedType,
                edge: Some(edge),
                candidate: None,
                type_site: None,
                attribute: None,
            });
            operand_sites.push(site(term));
            spellings.push(text(token)?);
        }
        formula_inputs.push(
            FormulaInput::new(
                site(declaration.7),
                context,
                range(declaration.7)?,
                FormulaKind::Equality,
            )
            .with_terms(operand_sites),
        );
        atomic.formulas.push(SourceAtomicFormulaInput {
            site: site(declaration.7),
            source_range: range(declaration.7)?,
            source_ordinal: formula.index(),
            context,
            recovery: SourceAtomicFormulaRecovery::Normal,
            spelling: format!("{} = {}", spellings[0], spellings[1]),
            kind: SourceAtomicFormulaKind::Equality,
        });
        arena[declaration.7.index()].kind = "source.formula.atomic.equality".into();
    }
    let inference =
        TermFormulaChecker::default().infer(symbols, &bindings, term_inputs, formula_inputs);
    if !inference.diagnostics().is_empty()
        || !inference.facts().is_empty()
        || !inference.candidate_sets().is_empty()
        || inference
            .terms()
            .iter()
            .any(|(_, term)| term.status != TermStatus::Inferred || !term.deferred.is_empty())
        || inference
            .formulas()
            .iter()
            .any(|(_, formula)| formula.status != FormulaStatus::Checked)
    {
        return Err(invalid());
    }
    let arena = TypedArena::try_new(typed.root(), arena).map_err(|_| invalid())?;
    let primary = SourcePrimaryTermProducer::build(primary, &bindings, &arena)
        .map_err(|error| format!("{error:?}"))?;
    let atomic = SourceAtomicFormulaProducer::build(
        atomic, &bindings, symbols, &primary, None, None, None, &arena,
    )
    .map_err(|error| format!("{error:?}"))?;
    let clause = new.9.ok_or_else(invalid)?;
    let substitution = original
        .3
        .iter()
        .zip(new.3)
        .map(|(old, new)| (identities[old].0, identities[&new].0))
        .collect::<Vec<_>>();
    let old_operands = original
        .8
        .map(|term| formal(only(term, &K::TermReference)?).map(|binder| identities[&binder].0))
        .into_iter()
        .collect::<Result<Vec<_>, _>>()?;
    let new_operands = new
        .8
        .map(|term| formal(only(term, &K::TermReference)?).map(|binder| identities[&binder].0))
        .into_iter()
        .collect::<Result<Vec<_>, _>>()?;
    let guard_type = normalized(new.4)?;
    let mut obligations = InitialObligationTable::new();
    obligations.insert(InitialObligationDraft { kind: InitialObligationKind::PredicateRedefinitionCoherence,
        owner: site(clause), source_range: range(clause)?, assumptions: Vec::new(),
        goal: InitialObligationGoal::new(format!("source.predicate.redefinition.request:root={}:new={}:original-body={}:{old_operands:?}:new-body={}:{new_operands:?}:substitution={substitution:?}:guards={:?}",
            original.6.symbol().fqn().as_str(), new.6.symbol().fqn().as_str(), formula_ids[&original.0].index(), formula_ids[&new.0].index(),
            new.3.map(|binder| (identities[&binder].0, &guard_type.head, &new_closure)))),
        provenance: InitialObligationProvenance::new(format!("source.predicate.redefinition:root-node={}:new-node={}:coherence={}", original.0.index(), new.0.index(), clause.index())),
        status: InitialObligationStatus::Pending });
    let ast = TypedAst::try_new(TypedAstParts {
        source_id: source.source_id(),
        module_id: source.module().clone(),
        resolved_root: Some(source.arena().root()),
        source_context: None,
        source_type: None,
        source_attribute: None,
        nodes: arena,
        contexts: LocalTypeContextTable::new(),
        types: TypeTable::new(),
        facts: TypeFactTable::new(),
        coercions: CoercionTable::new(),
        initial_obligations: obligations,
        diagnostics: TypeDiagnosticTable::new(),
    })
    .and_then(|ast| ast.with_source_term(primary))
    .and_then(|ast| ast.with_source_atomic_formula(atomic))
    .map_err(|error| format!("{error:?}"))?;
    Ok((bindings, inference, gates, ast))
}

/// Checks the two attributed-set arguments using an established local registration database.
pub fn check_source_attribute_widening_types(
    source: &SurfaceResolvedArena,
    nodes: &crate::typed_ast::TypedArena,
    symbols: &SymbolEnv,
    database: &crate::registration_resolution::RegistrationDatabase,
) -> Result<
    (
        crate::registration_resolution::ExistentialGateOutput,
        CoercionCheckingOutput,
        crate::overload_resolution::OverloadCollectionOutput,
        crate::overload_resolution::CandidateViabilityOutput,
    ),
    String,
> {
    use crate::{overload_resolution::*, registration_resolution::*};
    let invalid = || "types.attribute_widening.unsupported_source".to_owned();
    // This checks source correspondence, not the authenticity of a public database.
    let registration = check_source_existential_registration_proof(source, nodes, symbols)?;
    let [validation] = registration.validations() else {
        return Err(invalid());
    };
    let active = database.activated().iter().next().ok_or_else(invalid)?;
    let pending = registration
        .database()
        .pending()
        .iter()
        .next()
        .ok_or_else(invalid)?;
    if database.module_id() != source.module()
        || database.activated().len() != 1
        || !database.pending().is_empty()
        || !database.rejected().is_empty()
        || !database.diagnostics().is_empty()
        || active.source() != pending.source()
        || active.resolver_registration() != validation.resolver_registration()
        || active.validation_kind() != Some(RegistrationValidationKind::Existential)
        || active.pattern().as_str() != format!("{:?}", validation.pattern())
        || active.correctness().as_str() != validation.correctness_provenance().as_str()
        || active.fingerprint().is_none()
        || !active.parameters().is_empty()
    {
        return Err(invalid());
    }
    let node = |id| source.arena().node(id).ok_or_else(invalid);
    let parts = |id, kind: &K| {
        let current = node(id)?;
        if current.kind() != kind {
            return Err(invalid());
        }
        Ok(current.children())
    };
    let only = |id, kind: &K| {
        let [child] = parts(id, kind)? else {
            return Err(invalid());
        };
        Ok(*child)
    };
    let text = |id| match node(id)?.kind() {
        K::Token(token) => Ok(token.text.as_ref()),
        _ => Err(invalid()),
    };
    let tokens = |pairs: &[(ResolvedNodeId, &str)]| {
        for (id, expected) in pairs {
            let kind = if expected.chars().all(char::is_alphabetic) {
                SurfaceTokenKind::ReservedWord
            } else {
                SurfaceTokenKind::ReservedSymbol
            };
            if !matches!(node(*id)?.kind(), K::Token(token) if token.kind == kind && token.text.as_ref() == *expected)
            {
                return Err(invalid());
            }
        }
        Ok(())
    };
    let range = |id| match node(id)?.origin().anchor() {
        SourceAnchor::Range(range) => Ok(*range),
        _ => Err(invalid()),
    };
    let site = |id: ResolvedNodeId| TypedSiteRef::Node(TypedNodeId::new(id.index()));
    let formal = |id| resolve_template_formal(source, id).map_err(|_| invalid());
    let root_children = node(source.arena().root())?
        .children()
        .iter()
        .copied()
        .filter(|id| {
            !matches!(
                source.arena().node(*id).map(|n| n.kind()),
                Some(K::Token(_))
            )
        })
        .collect::<Vec<_>>();
    let [unit] = root_children.as_slice() else {
        return Err(invalid());
    };
    let items = parts(only(*unit, &K::CompilationUnit)?, &K::ItemList)?;
    let [attribute_block, registration_block, functor_block, theorem] = items else {
        return Err(invalid());
    };
    if node(*attribute_block)?.kind() != &K::DefinitionBlockItem
        || node(*registration_block)?.kind() != &K::RegistrationBlockItem
        || range(*attribute_block)?.end >= range(*registration_block)?.start
        || range(*registration_block)?.end >= range(*functor_block)?.start
        || range(*functor_block)?.end >= range(*theorem)?.start
    {
        return Err(invalid());
    }
    let attribute = symbols
        .symbols()
        .iter()
        .filter(|entry| entry.kind() == SymbolKind::Attribute)
        .collect::<Vec<_>>();
    let [attribute] = attribute.as_slice() else {
        return Err(invalid());
    };
    let attribute_key = RegistrationAttributeKey::new(format!("{:?}", attribute.symbol()));
    let pattern = RegistrationValidationPattern::Existential {
        type_head: "builtin.set".into(),
        attributes: vec![attribute_key.clone()],
    };
    if validation.pattern() != &pattern {
        return Err(invalid());
    }
    let [definition_kw, parameter, definition, coherence, end, semi] =
        parts(*functor_block, &K::DefinitionBlockItem)?
    else {
        return Err(invalid());
    };
    tokens(&[(*definition_kw, "definition"), (*end, "end"), (*semi, ";")])?;
    let [let_kw, segment, semi] = parts(*parameter, &K::DefinitionParameter)? else {
        return Err(invalid());
    };
    tokens(&[(*let_kw, "let"), (*semi, ";")])?;
    let [locus, be, parameter_type] = parts(*segment, &K::QualifiedVariableSegment)? else {
        return Err(invalid());
    };
    tokens(&[(*be, "be")])?;
    let [
        func,
        label,
        colon,
        functor_pattern,
        arrow,
        result_type,
        equals,
        body,
        semi,
    ] = parts(*definition, &K::FunctorDefinition)?
    else {
        return Err(invalid());
    };
    tokens(&[
        (*func, "func"),
        (*colon, ":"),
        (*arrow, "->"),
        (*equals, "equals"),
        (*semi, ";"),
    ])?;
    let [name, argument] = parts(*functor_pattern, &K::FunctorPattern)? else {
        return Err(invalid());
    };
    if formal(*argument)? != *locus {
        return Err(invalid());
    }
    let body = only(only(*body, &K::TermDefiniens)?, &K::TermExpression)?;
    if formal(only(body, &K::TermReference)?)? != *locus {
        return Err(invalid());
    }
    let [keyword, semi] = parts(*coherence, &K::CorrectnessCondition)? else {
        return Err(invalid());
    };
    tokens(&[(*keyword, "coherence"), (*semi, ";")])?;
    let functors = symbols
        .symbols()
        .iter()
        .filter(|entry| entry.kind() == SymbolKind::Functor)
        .collect::<Vec<_>>();
    let [functor] = functors.as_slice() else {
        return Err(invalid());
    };
    if functor.origin().anchor() != node(*definition)?.origin().anchor() {
        return Err(invalid());
    }
    let bare_type = |id| -> Result<TypeExpressionInput, String> {
        tokens(&[(only(only(id, &K::TypeExpression)?, &K::TypeHead)?, "set")])?;
        Ok(TypeExpressionInput::new(
            site(id),
            range(id)?,
            "set",
            TypeHeadInput::BuiltinSet,
        ))
    };
    let parameter_type = bare_type(*parameter_type)?;
    let result_type = bare_type(*result_type)?;
    let [theorem_kw, _, colon, formula, proof, semi] = parts(*theorem, &K::TheoremItem)? else {
        return Err(invalid());
    };
    tokens(&[(*theorem_kw, "theorem"), (*colon, ":"), (*semi, ";")])?;
    let quantified = only(*formula, &K::FormulaExpression)?;
    if format!("{:?}", node(quantified)?.kind()) != "QuantifiedFormula(Universal)" {
        return Err(invalid());
    }
    let [for_kw, segment, holds, equality] = node(quantified)?.children() else {
        return Err(invalid());
    };
    tokens(&[(*for_kw, "for"), (*holds, "holds")])?;
    let [proof_kw, local, conclusion, end] = parts(*proof, &K::ProofBlock)? else {
        return Err(invalid());
    };
    tokens(&[(*proof_kw, "proof"), (*end, "end")])?;
    let [let_kw, local_segment, semi] = parts(*local, &K::LetStatement)? else {
        return Err(invalid());
    };
    tokens(&[(*let_kw, "let"), (*semi, ";")])?;
    let [thus, proposition, justification, semi] = parts(*conclusion, &K::ConclusionStatement)?
    else {
        return Err(invalid());
    };
    tokens(&[(*thus, "thus"), (*semi, ";")])?;
    let [by, references] = parts(*justification, &K::JustificationClause)? else {
        return Err(invalid());
    };
    tokens(&[(*by, "by")])?;
    if text(only(only(*references, &K::ReferenceList)?, &K::Reference)?)? != text(*label)? {
        return Err(invalid());
    }
    let proof_equality = only(only(*proposition, &K::Proposition)?, &K::FormulaExpression)?;
    let mut calls = Vec::new();
    let mut gates = Vec::new();
    for (segment, kind, keyword, equality, owner) in [
        (
            *segment,
            K::QuantifierVariableSegment,
            "being",
            *equality,
            quantified,
        ),
        (
            *local_segment,
            K::QualifiedVariableSegment,
            "be",
            proof_equality,
            *proof,
        ),
    ] {
        let [binder, be, ty] = parts(segment, &kind)? else {
            return Err(invalid());
        };
        tokens(&[(*be, keyword)])?;
        let [attribute_chain, head] = parts(*ty, &K::TypeExpression)? else {
            return Err(invalid());
        };
        tokens(&[(only(*head, &K::TypeHead)?, "set")])?;
        let attribute_ref = only(*attribute_chain, &K::AttributeChain)?;
        let attr_name = only(
            only(only(attribute_ref, &K::AttributeRef)?, &K::QualifiedSymbol)?,
            &K::PathSegment,
        )?;
        if text(attr_name)? != attribute.primary_spelling()
            || range(*ty)?.start <= range(*registration_block)?.end
        {
            return Err(invalid());
        }
        let actual = TypeExpressionInput::new(
            site(*ty),
            range(*ty)?,
            format!("{} set", text(attr_name)?),
            TypeHeadInput::BuiltinSet,
        )
        .with_attributes(vec![AttributeInput::new(
            attribute.symbol().clone(),
            AttributePolarity::Positive,
            range(attribute_ref)?,
            text(attr_name)?,
        )]);
        let [left, equal, right] = parts(equality, &K::BuiltinPredicateApplication)? else {
            return Err(invalid());
        };
        tokens(&[(*equal, "=")])?;
        let call = only(*left, &K::TermExpression)?;
        let [callee, argument] = node(call)?.children() else {
            return Err(invalid());
        };
        let right = only(*right, &K::TermExpression)?;
        if !matches!(node(call)?.kind(), K::PrefixExpression(operator) if operator.spelling.as_ref() == text(*callee)?)
            || text(*callee)? != text(*name)?
            || formal(only(*argument, &K::TermReference)?)? != *binder
            || formal(only(right, &K::TermReference)?)? != *binder
            || *binder == *locus
        {
            return Err(invalid());
        }
        let candidate = ExistentialGateCandidate::new(
            active.id(),
            active.pattern().clone(),
            active.correctness().clone(),
            active.evidence().clone(),
            active.trigger().clone(),
            [attribute_key.clone()],
        )
        .with_fingerprint(active.fingerprint().ok_or_else(invalid)?.clone());
        gates.push(
            ExistentialGateInput::new(
                site(*ty),
                range(*ty)?,
                format!("{pattern:?}"),
                active.trigger().clone(),
                [attribute_key.clone()],
            )
            .with_candidates([candidate]),
        );
        calls.push((call, *argument, right, equality, *binder, actual, owner));
    }
    if calls[0].4 == calls[1].4 {
        return Err(invalid());
    }
    let gates = ExistentialGateOutput::evaluate(database, gates);
    if gates
        .iter()
        .any(|gate| gate.status() != ExistentialGateStatus::Satisfied)
    {
        return Err(invalid());
    }
    let mut contexts = BindingContextTable::new();
    contexts.insert(BindingContextDraft {
        owner: BindingContextOwner::Module,
        parent: None,
        layer: BindingContextLayer::Module,
        lexical_scope: None,
        bindings: Vec::new(),
        visible_bindings: Vec::new(),
        recovery: BindingContextRecovery::Normal,
    });
    let mut bindings = BindingTable::new();
    let mut terms = Vec::new();
    let mut formulas = Vec::new();
    for (ordinal, (binder, actual, owner, occurrences)) in
        std::iter::once((*locus, &parameter_type, *functor_block, vec![body]))
            .chain(
                calls
                    .iter()
                    .map(|call| (call.4, &call.5, call.6, vec![call.1, call.2])),
            )
            .enumerate()
    {
        let context = BindingContextId::new(contexts.len());
        let local = LocalTermBinding::new(
            text(binder)?,
            LocalTermScope::new(vec![u32::try_from(owner.index()).map_err(|_| invalid())?]),
            range(binder)?,
            ordinal,
        );
        let kind = match ordinal {
            0 => BindingKind::DefinitionParameter,
            1 => BindingKind::QuantifierBinder,
            _ => BindingKind::LetBinding,
        };
        let mut draft = BindingDraft::from_local_term(context, kind, &local);
        draft.type_site = BindingTypeSite::Source(actual.source_range);
        let binding = bindings.insert(draft);
        contexts.insert(BindingContextDraft {
            owner: BindingContextOwner::SourceStatement {
                source_range: range(owner)?,
            },
            parent: Some(BindingContextId::new(0)),
            layer: BindingContextLayer::Block,
            lexical_scope: Some(local.scope().clone()),
            bindings: vec![binding],
            visible_bindings: vec![binding],
            recovery: BindingContextRecovery::Normal,
        });
        for occurrence in occurrences {
            let mut ty = actual.clone();
            ty.site = TypedSiteRef::Role {
                node: site(occurrence).node(),
                role: "attribute-widening.actual".into(),
            };
            terms.push(
                TermInput::new(
                    site(occurrence),
                    context,
                    range(occurrence)?,
                    TermKind::Variable,
                )
                .with_reference(TermReference::Binding(binding))
                .with_result_type(ty),
            );
        }
        if ordinal > 0 {
            let call = &calls[ordinal - 1];
            let mut result = result_type.clone();
            result.site = TypedSiteRef::Role {
                node: site(call.0).node(),
                role: "attribute-widening.result".into(),
            };
            terms.push(
                TermInput::new(
                    site(call.0),
                    context,
                    range(call.0)?,
                    TermKind::FunctorApplication,
                )
                .with_reference(TermReference::Symbol(functor.symbol().clone()))
                .with_result_type(result),
            );
            formulas.push(
                FormulaInput::new(site(call.3), context, range(call.3)?, FormulaKind::Equality)
                    .with_terms(vec![site(call.0), site(call.2)]),
            );
        }
    }
    let bindings = BindingEnv::try_new(BindingEnvParts {
        source_id: source.source_id(),
        module_id: source.module().clone(),
        contexts,
        bindings,
        diagnostics: BindingDiagnosticTable::new(),
    })
    .map_err(|_| invalid())?;
    let inference = TermFormulaChecker::default().infer(symbols, &bindings, terms, formulas);
    if !inference.diagnostics().is_empty()
        || inference
            .terms()
            .iter()
            .any(|(_, term)| term.status != TermStatus::Inferred)
        || inference
            .formulas()
            .iter()
            .any(|(_, formula)| formula.status != FormulaStatus::Checked)
    {
        return Err(invalid());
    }
    let coercions = CoercionObligationChecker::default().check(
        symbols,
        &TypeFactTable::new(),
        calls.iter().map(|call| {
            let mut target = parameter_type.clone();
            target.site = TypedSiteRef::Role {
                node: target.site.node(),
                role: format!("attribute-widening.parameter:{}", call.1.index()).into(),
            };
            CoercionInput::new(
                site(call.1),
                range(call.1).expect("authenticated argument"),
                CoercionRequestKind::Widening,
                target,
            )
            .with_from_type(call.5.clone())
            .with_evidence(CoercionEvidence::BuiltinRadix)
        }),
        [],
    );
    if !coercions.diagnostics().is_empty()
        || !coercions.initial_obligations().is_empty()
        || coercions.coercions().len() != 2
    {
        return Err(invalid());
    }
    let mut sites = Vec::new();
    let mut candidates = Vec::new();
    let mut support = BTreeMap::new();
    for call in &calls {
        let coercion = coercions
            .coercions()
            .iter()
            .find_map(|(_, row)| (row.site == site(call.1)).then_some(row))
            .ok_or_else(invalid)?;
        let from = coercion.from.ok_or_else(invalid)?;
        let actual = coercions.normalized_types().get(from).ok_or_else(invalid)?;
        let target = coercions
            .normalized_types()
            .get(coercion.to)
            .ok_or_else(invalid)?;
        let [attr] = actual.attributes.positive() else {
            return Err(invalid());
        };
        if from == coercion.to
            || actual.head != TypeHeadRef::BuiltinSet
            || target.head != actual.head
            || !actual.args.is_empty()
            || !target.args.is_empty()
            || !target.attributes.is_empty()
            || !actual.attributes.negative().is_empty()
            || attr.symbol != *attribute.symbol()
            || !attr.args.is_empty()
            || actual.status != NormalizedTypeStatus::Known
            || target.status != NormalizedTypeStatus::Known
            || coercion.status != CoercionStatus::Candidate
            || coercion.obligation.is_some()
            || coercion.supporting_facts.len() != 1
            || coercion.supporting_facts.iter().any(|id| {
                coercions.facts().get(*id).is_none_or(|fact| {
                    fact.status != FactStatus::Known
                        || fact.subject != site(call.1)
                        || !matches!(fact.provenance, FactProvenance::Builtin(_))
                })
            })
        {
            return Err(invalid());
        }
        let key = OverloadSiteKey::new(format!("source-widening:{}", call.0.index()));
        sites.push(OverloadSiteInput {
            key: key.clone(),
            owner: site(call.0),
            source_range: range(call.0)?,
            kind: OverloadSiteKind::FunctorApplication,
            name: OverloadNameKey::new(text(*name)?),
            arguments: vec![site(call.1)],
            expected: None,
            source_qua: Vec::new(),
            recovery: OverloadSiteRecovery::Normal,
        });
        candidates.push(OverloadCandidateInput {
            site: key,
            symbol: functor.symbol().clone(),
            ordinary_root: functor.symbol().clone(),
            declaration_kind: CandidateDeclarationKind::Functor,
            parameters: vec![coercion.to],
            result: Some(coercion.to),
            origin: CandidateOrigin::Ordinary,
            template: None,
            coherence: None,
            provenance: CandidateProvenance {
                stable_key: CandidateProvenanceKey::new(format!(
                    "source-declaration:{}",
                    range(*definition)?.start
                )),
                source_range: Some(range(*definition)?),
                scope: CandidateScope::Local,
                declaration_order: 0,
            },
        });
        support.insert(
            site(call.0),
            (from, coercion.to, coercion.supporting_facts.clone()),
        );
    }
    let collection = OverloadCollectionOutput::collect(sites, candidates);
    let expansion = TemplateExpansionOutput::expand(&collection);
    let mut inputs = Vec::new();
    for (id, candidate) in expansion.candidates().iter() {
        let owner = &collection
            .sites()
            .get(candidate.site)
            .ok_or_else(invalid)?
            .owner;
        let (actual, target, facts) = support.get(owner).ok_or_else(invalid)?;
        inputs.push(CandidateViabilityInput {
            candidate: id,
            arguments: vec![ArgumentViabilityEvidence::FactWidening {
                actual: *actual,
                target: *target,
                facts: facts.clone(),
                status: ViabilityFactStatus::Consumable,
            }],
        });
    }
    let viability = CandidateViabilityOutput::filter(&expansion, inputs);
    if !collection.diagnostics().is_empty() || !expansion.diagnostics().is_empty() || !viability.diagnostics().is_empty()
        || viability.decisions().len() != 2 || viability.decisions().iter().any(|(_, candidate)| !matches!(&candidate.status, CandidateViabilityStatus::Viable { views } if views.len() == 1 && views[0].kind == ArgumentViewKind::FactWidening))
    { return Err(invalid()); }
    Ok((gates, coercions, collection, viability))
}

/// Checks source-derived signatures and actuals in the bounded ordinary overload profiles.
/// The single-structure profile also returns genuine no-match results; the two-root profile requires selection.
// reason: Keep the existing pipeline tuple instead of a single-use public result wrapper.
#[allow(clippy::type_complexity)]
pub fn check_source_distinct_loci_overloads(
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
    typed: &crate::typed_ast::TypedArena,
    single_structure_candidate: bool,
    registrations: Option<&crate::registration_resolution::RegistrationDatabase>,
) -> Result<
    (
        TypeNormalizationOutput,
        crate::overload_resolution::OverloadCollectionOutput,
        crate::overload_resolution::TemplateExpansionOutput,
        crate::overload_resolution::CandidateViabilityOutput,
        crate::overload_resolution::SpecificityGraphOutput,
        crate::overload_resolution::OverloadSelectionOutput,
        Option<(
            crate::registration_resolution::ExistentialGateOutput,
            CoercionCheckingOutput,
        )>,
    ),
    String,
> {
    use crate::source_structure_semantics::{
        SourceStructureDefinitionInput, SourceStructureMemberInput, SourceStructureMemberKind,
        SourceStructureProgramInput, SourceStructureSemanticsChecker, SourceStructureType,
    };
    use crate::{overload_resolution::*, registration_resolution::*};
    let invalid = || "overload.unsupported_distinct_loci_source".to_owned();
    if single_structure_candidate && registrations.is_some() {
        return Err(invalid());
    }
    let registration_check = registrations
        .map(|_| check_source_existential_registration_proof(source, typed, symbols))
        .transpose()?;
    if let (Some(database), Some(checked)) = (registrations, registration_check.as_ref()) {
        if checked.validations().len() != 3
            || database.module_id() != source.module()
            || database.activated().len() != 3
            || !database.pending().is_empty()
            || !database.rejected().is_empty()
            || !database.diagnostics().is_empty()
        {
            return Err(invalid());
        }
        for validation in checked.validations() {
            let active = database
                .activated()
                .iter()
                .find(|active| active.resolver_registration() == validation.resolver_registration())
                .ok_or_else(invalid)?;
            let pending = checked
                .database()
                .pending()
                .iter()
                .find(|pending| {
                    pending.resolver_registration() == validation.resolver_registration()
                })
                .ok_or_else(invalid)?;
            if active.source() != pending.source()
                || active.pattern().as_str() != format!("{:?}", validation.pattern())
                || active.trigger().as_str() != format!("{:?}", validation.pattern())
                || active.correctness().as_str() != validation.correctness_provenance().as_str()
                || active.validation_kind() != Some(RegistrationValidationKind::Existential)
                || active.fingerprint().is_none()
                || !active.parameters().is_empty()
            {
                return Err(invalid());
            }
        }
    }
    mizar_resolve::symbols::validate_source_symbol_env(source, symbols)?;
    if typed.len() != source.arena().len()
        || typed.root() != Some(TypedNodeId::new(source.arena().root().index()))
    {
        return Err(invalid());
    }
    for (id, node) in source.arena().iter() {
        let expected = crate::typed_ast::TypedNode::new(
            format!("{:?}", node.kind()),
            node.origin().anchor().clone(),
        )
        .with_resolved_node(id)
        .with_children(
            node.children()
                .iter()
                .map(|child| TypedNodeId::new(child.index()))
                .collect(),
        );
        if typed.node(TypedNodeId::new(id.index())) != Some(&expected) {
            return Err(invalid());
        }
    }
    let node = |id| source.arena().node(id).ok_or_else(invalid);
    let parts = |id, kind: &K| {
        let current = node(id)?;
        if current.kind() != kind {
            return Err(invalid());
        }
        Ok(current.children())
    };
    let only = |id, kind: &K| {
        let [child] = parts(id, kind)? else {
            return Err(invalid());
        };
        Ok(*child)
    };
    let text = |id| match node(id)?.kind() {
        K::Token(token) => Ok(token.text.as_ref()),
        _ => Err(invalid()),
    };
    let tokens = |pairs: &[(ResolvedNodeId, &str)]| {
        for (id, expected) in pairs {
            let kind = if expected.chars().all(char::is_alphabetic) {
                SurfaceTokenKind::ReservedWord
            } else {
                SurfaceTokenKind::ReservedSymbol
            };
            if !matches!(node(*id)?.kind(), K::Token(token) if token.kind == kind && token.text.as_ref() == *expected)
            {
                return Err(invalid());
            }
        }
        Ok(())
    };
    let range = |id| match node(id)?.origin().anchor() {
        SourceAnchor::Range(range) => Ok(*range),
        _ => Err(invalid()),
    };
    let site = |id: ResolvedNodeId| TypedSiteRef::Node(TypedNodeId::new(id.index()));
    let formal = |id| resolve_template_formal(source, id).map_err(|_| invalid());
    let symbol = |id, kind| {
        let anchor = node(id)?.origin().anchor();
        let mut entries = symbols
            .symbols()
            .iter()
            .filter(|entry| entry.kind() == kind && entry.origin().anchor() == anchor);
        let entry = entries.next().ok_or_else(invalid)?;
        if entries.next().is_some() {
            return Err(invalid());
        }
        Ok(entry)
    };
    let structural = node(source.arena().root())?
        .children()
        .iter()
        .copied()
        .filter(|id| {
            !matches!(
                source.arena().node(*id).map(|n| n.kind()),
                Some(K::Token(_))
            )
        })
        .collect::<Vec<_>>();
    let [unit] = structural.as_slice() else {
        return Err(invalid());
    };
    let items = parts(only(*unit, &K::CompilationUnit)?, &K::ItemList)?;
    let mut registration_end = None;
    let (set_block, box_block, theorem, structure_details) = if registrations.is_some() {
        let [attributes, registration, left, right, theorem] = items else {
            return Err(invalid());
        };
        if node(*attributes)?.kind() != &K::DefinitionBlockItem
            || node(*registration)?.kind() != &K::RegistrationBlockItem
            || range(*attributes)?.end > range(*registration)?.start
            || range(*registration)?.end > range(*left)?.start
            || range(*left)?.end > range(*right)?.start
            || range(*right)?.end > range(*theorem)?.start
        {
            return Err(invalid());
        }
        registration_end = Some(range(*registration)?.end);
        (Some(*left), right, theorem, None)
    } else {
        let (set_block, structure_block, box_block, theorem) =
            match (single_structure_candidate, items) {
                (false, [set_block, structure_block, box_block, theorem]) => {
                    (Some(*set_block), structure_block, box_block, theorem)
                }
                (true, [structure_block, box_block, theorem]) => {
                    (None, structure_block, box_block, theorem)
                }
                _ => return Err(invalid()),
            };
        let [definition_kw, structure, end, semi] =
            parts(*structure_block, &K::DefinitionBlockItem)?
        else {
            return Err(invalid());
        };
        tokens(&[(*definition_kw, "definition"), (*end, "end"), (*semi, ";")])?;
        let [struct_kw, pattern, where_kw, field, end, semi] =
            parts(*structure, &K::StructureDefinition)?
        else {
            return Err(invalid());
        };
        tokens(&[
            (*struct_kw, "struct"),
            (*where_kw, "where"),
            (*end, "end"),
            (*semi, ";"),
        ])?;
        let structure_name = only(*pattern, &K::StructurePattern)?;
        let [field_kw, field_name, arrow, field_type, semi] = parts(*field, &K::StructureField)?
        else {
            return Err(invalid());
        };
        tokens(&[(*field_kw, "field"), (*arrow, "->"), (*semi, ";")])?;
        // The required builtin-set field supplies a constructor witness (spec17 §17.3.4).
        tokens(&[(
            only(only(*field_type, &K::TypeExpression)?, &K::TypeHead)?,
            "set",
        )])?;
        let structure_symbol = symbol(*structure, SymbolKind::Structure)?;
        let field_symbol = symbol(*field, SymbolKind::Selector)?;
        let structure_output = SourceStructureSemanticsChecker::check(
            SourceStructureProgramInput::new(
                source.source_id(),
                source.module().clone(),
                vec![SourceStructureDefinitionInput::new(
                    structure_symbol.symbol().clone(),
                    text(structure_name)?,
                    Vec::new(),
                    vec![SourceStructureMemberInput::new(
                        field_symbol.symbol().clone(),
                        text(*field_name)?,
                        field_symbol.primary_spelling(),
                        SourceStructureMemberKind::Field,
                        SourceStructureType::Set,
                        range(*field)?,
                        0,
                        false,
                    )],
                    range(*structure)?,
                    0,
                    false,
                )],
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
            ),
            symbols,
        )
        .map_err(|_| invalid())?;
        if !structure_output.diagnostics().is_empty() {
            return Err(invalid());
        }
        let [checked_structure] = structure_output.structures() else {
            return Err(invalid());
        };
        let checked_field = checked_structure
            .member(field_symbol.symbol())
            .ok_or_else(invalid)?;
        (
            set_block,
            box_block,
            theorem,
            Some((
                structure_name,
                *structure_block,
                structure_symbol,
                field_symbol,
                checked_field.clone(),
            )),
        )
    };
    let mut type_inputs = Vec::new();
    for (id, _) in source
        .arena()
        .iter()
        .filter(|(_, node)| node.kind() == &K::TypeExpression)
    {
        // The authenticated prerequisite owns the attribute-test type wrappers
        // inside registration proofs; normalize only this consumer's later types.
        if let Some(end) = registration_end
            && range(id)?.start < end
        {
            continue;
        }
        let mut attributes = Vec::new();
        let head = if registrations.is_some() {
            match parts(id, &K::TypeExpression)? {
                [head] => *head,
                [chain, head] => {
                    for attribute_ref in parts(*chain, &K::AttributeChain)? {
                        let token = only(
                            only(only(*attribute_ref, &K::AttributeRef)?, &K::QualifiedSymbol)?,
                            &K::PathSegment,
                        )?;
                        let matching = symbols
                            .symbols()
                            .iter()
                            .filter(|entry| {
                                entry.kind() == SymbolKind::Attribute
                                    && entry.primary_spelling() == text(token).unwrap_or_default()
                            })
                            .collect::<Vec<_>>();
                        let [attribute] = matching.as_slice() else {
                            return Err(invalid());
                        };
                        attributes.push(AttributeInput::new(
                            attribute.symbol().clone(),
                            AttributePolarity::Positive,
                            range(*attribute_ref)?,
                            text(token)?,
                        ));
                    }
                    if attributes.is_empty() || attributes.len() > 2 {
                        return Err(invalid());
                    }
                    *head
                }
                _ => return Err(invalid()),
            }
        } else {
            only(id, &K::TypeExpression)?
        };
        let head = only(head, &K::TypeHead)?;
        let (spelling, head) = if matches!(node(head)?.kind(),K::Token(token) if token.kind==SurfaceTokenKind::ReservedWord && token.text.as_ref()=="set")
        {
            ("set", TypeHeadInput::BuiltinSet)
        } else {
            let (structure_name, structure_block, structure_symbol, _, _) =
                structure_details.as_ref().ok_or_else(invalid)?;
            let name = only(only(head, &K::QualifiedSymbol)?, &K::PathSegment)?;
            if text(name)? != text(*structure_name)?
                || range(id)?.start < range(*structure_block)?.end
            {
                return Err(invalid());
            }
            (
                text(name)?,
                TypeHeadInput::Symbol(structure_symbol.symbol().clone()),
            )
        };
        type_inputs.push(
            TypeExpressionInput::new(site(id), range(id)?, spelling, head)
                .with_attributes(attributes),
        );
    }
    let normalization = TypeNormalizer::default().normalize(symbols, type_inputs.clone());
    if !normalization.diagnostics().is_empty() {
        return Err(invalid());
    }
    let normalized = |id| {
        normalization
            .type_entries()
            .iter()
            .find_map(|(_, entry)| {
                if entry.owner == site(id)
                    && let TypeEntryActual::Known(ty) = entry.actual
                {
                    return Some(ty);
                }
                None
            })
            .ok_or_else(invalid)
    };
    let set_type = normalization
        .normalized_types()
        .iter()
        .find_map(|(id, ty)| {
            (ty.head == TypeHeadRef::BuiltinSet && ty.args.is_empty() && ty.attributes.is_empty())
                .then_some(id)
        })
        .ok_or_else(invalid)?;
    let mut binder_types = BTreeMap::new();
    let mut signature_sites = Vec::new();
    let mut signatures = Vec::new();
    let mut bindings = BTreeMap::new();
    let mut body_checks = Vec::new();
    let mut labels = Vec::new();
    let mut overload_name = None;
    let predicate = single_structure_candidate
        && node(*box_block)?.children().iter().any(|id| {
            source
                .arena()
                .node(*id)
                .is_some_and(|node| node.kind() == &K::PredicateDefinition)
        });
    for block in set_block.into_iter().chain(std::iter::once(*box_block)) {
        let (definition_kw, parameter, definition, coherence, end, semi) =
            match (predicate, parts(block, &K::DefinitionBlockItem)?) {
                (false, [keyword, parameter, definition, coherence, end, semi]) => {
                    (keyword, parameter, definition, Some(*coherence), end, semi)
                }
                (true, [keyword, parameter, definition, end, semi]) => {
                    (keyword, parameter, definition, None, end, semi)
                }
                _ => return Err(invalid()),
            };
        tokens(&[(*definition_kw, "definition"), (*end, "end"), (*semi, ";")])?;
        let [let_kw, segment, semi] = parts(*parameter, &K::DefinitionParameter)? else {
            return Err(invalid());
        };
        tokens(&[(*let_kw, "let"), (*semi, ";")])?;
        let parameters = parts(*segment, &K::QualifiedVariableSegment)?;
        if predicate {
            let [left_binder, comma, right_binder, be, parameter_type] = parameters else {
                return Err(invalid());
            };
            tokens(&[(*comma, ","), (*be, "be")])?;
            let [pred, label, colon, pattern, means, body, semi] =
                parts(*definition, &K::PredicateDefinition)?
            else {
                return Err(invalid());
            };
            tokens(&[
                (*pred, "pred"),
                (*colon, ":"),
                (*means, "means"),
                (*semi, ";"),
            ])?;
            text(*label)?;
            let [left, name, right] = parts(*pattern, &K::PredicatePattern)? else {
                return Err(invalid());
            };
            if formal(*left)? != *left_binder || formal(*right)? != *right_binder {
                return Err(invalid());
            }
            overload_name = Some(text(*name)?);
            let parameter_type = normalized(*parameter_type)?;
            signatures.push((
                symbol(*definition, SymbolKind::Predicate)?,
                vec![parameter_type; 2],
                None,
                range(block)?.end,
            ));
            bindings.insert(*left_binder, parameter_type);
            bindings.insert(*right_binder, parameter_type);
            let equality = only(only(*body, &K::FormulaDefiniens)?, &K::FormulaExpression)?;
            let [left, equals, right] = parts(equality, &K::BuiltinPredicateApplication)? else {
                return Err(invalid());
            };
            tokens(&[(*equals, "=")])?;
            for operand in [left, right] {
                let term = only(*operand, &K::TermExpression)?;
                let [base, _, _] = parts(term, &K::SelectorAccess)? else {
                    return Err(invalid());
                };
                let binder = formal(only(*base, &K::TermReference)?)?;
                if ![*left_binder, *right_binder].contains(&binder) {
                    return Err(invalid());
                }
                body_checks.push((term, binder, set_type));
            }
            continue;
        }
        let [binder, be, parameter_type] = parameters else {
            return Err(invalid());
        };
        tokens(&[(*be, "be")])?;
        let [
            func,
            label,
            colon,
            pattern,
            arrow,
            result_type,
            equals,
            body,
            semi,
        ] = parts(*definition, &K::FunctorDefinition)?
        else {
            return Err(invalid());
        };
        tokens(&[
            (*func, "func"),
            (*colon, ":"),
            (*arrow, "->"),
            (*equals, "equals"),
            (*semi, ";"),
        ])?;
        let [name, argument] = parts(*pattern, &K::FunctorPattern)? else {
            return Err(invalid());
        };
        if formal(*argument)? != *binder
            || overload_name.is_some_and(|previous| previous != text(*name).unwrap_or_default())
        {
            return Err(invalid());
        }
        overload_name = Some(text(*name)?);
        let [coherence_kw, semi] = parts(coherence.ok_or_else(invalid)?, &K::CorrectnessCondition)?
        else {
            return Err(invalid());
        };
        tokens(&[(*coherence_kw, "coherence"), (*semi, ";")])?;
        let declaration = symbol(*definition, SymbolKind::Functor)?;
        signatures.push((
            declaration,
            vec![normalized(*parameter_type)?],
            Some(normalized(*result_type)?),
            range(block)?.end,
        ));
        if registrations.is_some() && labels.contains(&text(*label)?) {
            return Err(invalid());
        }
        labels.push(text(*label)?);
        bindings.insert(*binder, normalized(*parameter_type)?);
        binder_types.insert(*binder, *parameter_type);
        signature_sites.push((*parameter_type, *result_type));
        body_checks.push((
            only(only(*body, &K::TermDefiniens)?, &K::TermExpression)?,
            *binder,
            normalized(*result_type)?,
        ));
    }
    let box_type = signatures.last().ok_or_else(invalid)?.1[0];
    if (registrations.is_none() && !single_structure_candidate && signatures[0].1 != [set_type])
        || box_type == set_type
        || (!predicate
            && signatures
                .iter()
                .any(|signature| signature.2 != Some(set_type)))
    {
        return Err(invalid());
    }
    let [theorem_kw, _, colon, formula, proof, semi] = parts(*theorem, &K::TheoremItem)? else {
        return Err(invalid());
    };
    tokens(&[(*theorem_kw, "theorem"), (*colon, ":"), (*semi, ";")])?;
    symbol(*theorem, SymbolKind::Theorem)?;
    let quantified = only(*formula, &K::FormulaExpression)?;
    if !matches!(node(quantified)?.kind(), K::QuantifiedFormula(_)) {
        return Err(invalid());
    }
    let [for_kw, segment, holds, equality] = node(quantified)?.children() else {
        return Err(invalid());
    };
    tokens(&[(*for_kw, "for"), (*holds, "holds")])?;
    let [proof_kw, local, conclusion, end] = parts(*proof, &K::ProofBlock)? else {
        return Err(invalid());
    };
    tokens(&[(*proof_kw, "proof"), (*end, "end")])?;
    let [let_kw, local_segment, semi] = parts(*local, &K::LetStatement)? else {
        return Err(invalid());
    };
    tokens(&[(*let_kw, "let"), (*semi, ";")])?;
    let (thus, proposition, justification, semi) = match (
        single_structure_candidate,
        parts(*conclusion, &K::ConclusionStatement)?,
    ) {
        (false, [thus, proposition, justification, semi]) => {
            (thus, proposition, Some(*justification), semi)
        }
        (_, [thus, proposition, semi]) if single_structure_candidate || registrations.is_some() => {
            (thus, proposition, None, semi)
        }
        _ => return Err(invalid()),
    };
    tokens(&[(*thus, "thus"), (*semi, ";")])?;
    if let Some(justification) = justification {
        let [by, references] = parts(justification, &K::JustificationClause)? else {
            return Err(invalid());
        };
        tokens(&[(*by, "by")])?;
        let citation = only(only(*references, &K::ReferenceList)?, &K::Reference)?;
        if !labels.contains(&text(citation)?) {
            return Err(invalid());
        }
    }
    let proof_equality = only(only(*proposition, &K::Proposition)?, &K::FormulaExpression)?;
    let mut calls = Vec::new();
    for (segment, kind, keyword, equality) in [
        (*segment, K::QuantifierVariableSegment, "being", *equality),
        (
            *local_segment,
            K::QualifiedVariableSegment,
            "be",
            proof_equality,
        ),
    ] {
        let [binder, be, ty] = parts(segment, &kind)? else {
            return Err(invalid());
        };
        tokens(&[(*be, keyword)])?;
        let actual_type = normalized(*ty)?;
        bindings.insert(*binder, actual_type);
        binder_types.insert(*binder, *ty);
        if predicate {
            let segment = only(equality, &K::PredicateApplication)?;
            let segment_parts = predicate_segment_parts(source, segment).ok_or_else(invalid)?;
            let (left, head, right) = match segment_parts.as_slice() {
                [left, head, right] => (left, head, right),
                [left, auxiliary, not, head, right] => {
                    tokens(&[(*auxiliary, "does"), (*not, "not")])?;
                    (left, head, right)
                }
                _ => return Err(invalid()),
            };
            let head = only(
                only(only(*head, &K::PredicateHead)?, &K::QualifiedSymbol)?,
                &K::PathSegment,
            )?;
            if Some(text(head)?) != overload_name || signatures[0].3 > range(equality)?.start {
                return Err(invalid());
            }
            calls.push((
                equality,
                vec![
                    only(*left, &K::TermExpression)?,
                    only(*right, &K::TermExpression)?,
                ],
                None,
                *binder,
            ));
            continue;
        }
        let [left, equals, right] = parts(equality, &K::BuiltinPredicateApplication)? else {
            return Err(invalid());
        };
        tokens(&[(*equals, "=")])?;
        let application = only(*left, &K::TermExpression)?;
        let [callee, argument] = node(application)?.children() else {
            return Err(invalid());
        };
        if !matches!(node(application)?.kind(), K::PrefixExpression(operator) if operator.spelling.as_ref() == text(*callee)?)
            || Some(text(*callee)?) != overload_name
            || formal(only(*argument, &K::TermReference)?)? != *binder
            || signatures
                .iter()
                .any(|signature| signature.3 > range(application).map_or(0, |r| r.start))
        {
            return Err(invalid());
        }
        calls.push((
            application,
            vec![*argument],
            Some(only(*right, &K::TermExpression)?),
            *binder,
        ));
    }
    // Variable identity comes from lexical resolution; selector identity comes from
    // the authenticated structure member, never an invented variable SymbolId.
    let term_type = |id, binder| {
        let (base, member) = if node(id)?.kind() == &K::SelectorAccess {
            let [base, dot, name] = parts(id, &K::SelectorAccess)? else {
                return Err(invalid());
            };
            tokens(&[(*dot, ".")])?;
            (*base, Some(*name))
        } else {
            (id, None)
        };
        if formal(only(base, &K::TermReference)?)? != binder {
            return Err(invalid());
        }
        let ty = *bindings.get(&binder).ok_or_else(invalid)?;
        if let Some(member) = member {
            let (_, _, _, field_symbol, checked_field) =
                structure_details.as_ref().ok_or_else(invalid)?;
            if ty != box_type
                || text(member)? != checked_field.spelling()
                || checked_field.symbol() != field_symbol.symbol()
                || checked_field.ty() != &SourceStructureType::Set
            {
                return Err(invalid());
            }
            Ok(set_type)
        } else {
            Ok(ty)
        }
    };
    let mut gates = None;
    if let (Some(database), Some(checked)) = (registrations, registration_check.as_ref()) {
        if binder_types.len() != 4
            || signatures.len() != 2
            || calls.len() != 2
            || calls[0].3 == calls[1].3
        {
            return Err(invalid());
        }
        let mut parameter_attributes = Vec::new();
        for signature in &signatures {
            let ty = normalization
                .normalized_types()
                .get(signature.1[0])
                .ok_or_else(invalid)?;
            let [attribute] = ty.attributes.positive() else {
                return Err(invalid());
            };
            parameter_attributes.push((&attribute.symbol, &attribute.args));
        }
        if parameter_attributes[0] == parameter_attributes[1] {
            return Err(invalid());
        }
        let mut inputs = Vec::new();
        for ty in binder_types.values() {
            let normalized_type = normalization
                .normalized_types()
                .get(normalized(*ty)?)
                .ok_or_else(invalid)?;
            if normalized_type.status != NormalizedTypeStatus::Known
                || normalized_type.head != TypeHeadRef::BuiltinSet
                || !normalized_type.args.is_empty()
                || !normalized_type.attributes.negative().is_empty()
                || normalized_type.attributes.positive().is_empty()
                || range(*ty)?.start < registration_end.ok_or_else(invalid)?
            {
                return Err(invalid());
            }
            let mut keys = normalized_type
                .attributes
                .positive()
                .iter()
                .map(|attribute| RegistrationAttributeKey::new(format!("{:?}", attribute.symbol)))
                .collect::<Vec<_>>();
            keys.sort();
            let validation=checked.validations().iter().find(|validation|matches!(validation.pattern(),RegistrationValidationPattern::Existential{type_head,attributes} if type_head.as_str()=="builtin.set" && {let mut actual=attributes.clone();actual.sort();actual==keys})).ok_or_else(invalid)?;
            let active = database
                .activated()
                .iter()
                .find(|active| active.resolver_registration() == validation.resolver_registration())
                .ok_or_else(invalid)?;
            inputs.push(
                ExistentialGateInput::new(
                    site(*ty),
                    range(*ty)?,
                    active.pattern().clone(),
                    active.trigger().clone(),
                    keys.clone(),
                )
                .with_candidates([ExistentialGateCandidate::new(
                    active.id(),
                    active.pattern().clone(),
                    active.correctness().clone(),
                    active.evidence().clone(),
                    active.trigger().clone(),
                    keys,
                )
                .with_fingerprint(active.fingerprint().ok_or_else(invalid)?.clone())]),
            );
        }
        let output = ExistentialGateOutput::evaluate(database, inputs);
        if !output.diagnostics().is_empty()
            || output.iter().any(|gate| {
                gate.status() != ExistentialGateStatus::Satisfied
                    || gate.registration().is_none()
                    || gate.base_evidence_kind().is_some()
            })
        {
            return Err(invalid());
        }
        gates = Some(output);
    }
    let compute_can_widen = |actual, target| -> Result<bool, String> {
        let actual = normalization
            .normalized_types()
            .get(actual)
            .ok_or_else(invalid)?;
        let target = normalization
            .normalized_types()
            .get(target)
            .ok_or_else(invalid)?;
        if actual.status != NormalizedTypeStatus::Known
            || target.status != NormalizedTypeStatus::Known
            || actual.head != TypeHeadRef::BuiltinSet
            || target.head != TypeHeadRef::BuiltinSet
            || actual.args != target.args
            || !actual.attributes.negative().is_empty()
            || !target.attributes.negative().is_empty()
        {
            return Ok(false);
        }
        let actual = actual
            .attributes
            .positive()
            .iter()
            .map(|attribute| (&attribute.symbol, &attribute.args))
            .collect::<BTreeSet<_>>();
        Ok(target
            .attributes
            .positive()
            .iter()
            .all(|attribute| actual.contains(&(&attribute.symbol, &attribute.args))))
    };
    let widening = std::cell::RefCell::new(BTreeMap::new());
    let can_widen = |actual, target| -> Result<bool, String> {
        if let Some(result) = widening.borrow().get(&(actual, target)) {
            return Ok(*result);
        }
        let result = compute_can_widen(actual, target)?;
        widening.borrow_mut().insert((actual, target), result);
        Ok(result)
    };
    let input_facts = TypeFactTable::new();
    let mut coercions = CoercionCheckingState {
        input_facts: &input_facts,
        normalized_types: normalization.normalized_types().clone(),
        type_entries: normalization.type_entries().clone(),
        coercions: CoercionTable::new(),
        initial_obligations: InitialObligationTable::new(),
        facts: TypeFactTable::new(),
        diagnostics: TypeDiagnosticTable::new(),
    };
    let entries = type_entries_by_site(normalization.type_entries());
    let mut widen = |owner, from_node, to_node| {
        let actual = normalized(from_node)?;
        let target = normalized(to_node)?;
        if actual == target || !can_widen(actual, target)? {
            return Err(invalid());
        }
        let from = type_inputs
            .iter()
            .find(|input| input.site == site(from_node))
            .ok_or_else(invalid)?
            .clone();
        let to = type_inputs
            .iter()
            .find(|input| input.site == site(to_node))
            .ok_or_else(invalid)?
            .clone();
        let before = coercions.coercions.len();
        coercions.check_coercion(
            CoercionInput::new(
                site(owner),
                range(owner)?,
                CoercionRequestKind::Widening,
                to,
            )
            .with_from_type(from)
            .with_evidence(CoercionEvidence::BuiltinRadix),
            &entries,
        );
        let row = coercions
            .coercions
            .iter()
            .last()
            .map(|(_, row)| row)
            .ok_or_else(invalid)?;
        if coercions.coercions.len() != before + 1
            || !coercions.diagnostics.is_empty()
            || !coercions.initial_obligations.is_empty()
            || row.status != CoercionStatus::Candidate
            || row.from != Some(actual)
            || row.to != target
            || row.site != site(owner)
            || row.obligation.is_some()
            || row.supporting_facts.len() != 1
            || row.supporting_facts.iter().any(|id| {
                coercions.facts.get(*id).is_none_or(|fact| {
                    fact.subject != site(owner)
                        || fact.status != FactStatus::Known
                        || !matches!(fact.provenance, FactProvenance::Builtin(_))
                })
            })
        {
            return Err(invalid());
        }
        Ok(row.clone())
    };
    for (index, (body, binder, result)) in body_checks.iter().enumerate() {
        let actual = term_type(*body, *binder)?;
        if registrations.is_some() {
            if actual != *result {
                widen(*body, signature_sites[index].0, signature_sites[index].1)?;
            } else if !can_widen(actual, *result)? {
                return Err(invalid());
            }
        } else if actual != *result {
            return Err(invalid());
        }
    }
    if registrations.is_some() {
        for call in &calls {
            term_type(call.2.ok_or_else(invalid)?, call.3)?;
        }
    }
    if single_structure_candidate && !predicate {
        for call in &calls {
            if term_type(call.2.ok_or_else(invalid)?, call.3)? != set_type {
                return Err(invalid());
            }
        }
    }
    let mut sites = Vec::new();
    let mut candidates = Vec::new();
    for (application, arguments, _, _) in &calls {
        let key = OverloadSiteKey::new(format!("source-overload:{}", application.index()));
        sites.push(OverloadSiteInput {
            key: key.clone(),
            owner: site(*application),
            source_range: range(*application)?,
            kind: if predicate {
                OverloadSiteKind::PredicateApplication
            } else {
                OverloadSiteKind::FunctorApplication
            },
            name: OverloadNameKey::new(overload_name.ok_or_else(invalid)?),
            arguments: arguments.iter().map(|argument| site(*argument)).collect(),
            expected: None,
            source_qua: Vec::new(),
            recovery: OverloadSiteRecovery::Normal,
        });
        for (order, (declaration, parameter, result, _)) in signatures.iter().enumerate() {
            let SourceAnchor::Range(span) = declaration.origin().anchor() else {
                return Err(invalid());
            };
            candidates.push(OverloadCandidateInput {
                site: key.clone(),
                symbol: declaration.symbol().clone(),
                ordinary_root: declaration.symbol().clone(),
                declaration_kind: if predicate {
                    CandidateDeclarationKind::Predicate
                } else {
                    CandidateDeclarationKind::Functor
                },
                parameters: parameter.clone(),
                result: *result,
                origin: CandidateOrigin::Ordinary,
                template: None,
                coherence: None,
                provenance: CandidateProvenance {
                    stable_key: CandidateProvenanceKey::new(format!(
                        "source-declaration:{}",
                        span.start
                    )),
                    source_range: Some(*span),
                    scope: CandidateScope::Local,
                    declaration_order: order,
                },
            });
        }
    }
    let collection = OverloadCollectionOutput::collect(sites, candidates);
    let expansion = TemplateExpansionOutput::expand(&collection);
    let mut evidence = Vec::new();
    for (candidate, entry) in expansion.candidates().iter() {
        let owner = &collection
            .sites()
            .get(entry.site)
            .ok_or_else(invalid)?
            .owner;
        let call = calls
            .iter()
            .find(|call| site(call.0) == *owner)
            .ok_or_else(invalid)?;
        let mut arguments = Vec::new();
        for (argument, target) in call.1.iter().zip(&entry.parameters) {
            let actual = term_type(*argument, call.3)?;
            arguments.push(if registrations.is_none() || actual == *target {
                ArgumentViabilityEvidence::Exact { actual }
            } else if can_widen(actual, *target)? {
                let declaration = signatures
                    .iter()
                    .position(|signature| signature.0.symbol() == &entry.symbol)
                    .ok_or_else(invalid)?;
                let row = widen(
                    *argument,
                    *binder_types.get(&call.3).ok_or_else(invalid)?,
                    signature_sites[declaration].0,
                )?;
                ArgumentViabilityEvidence::Coercion {
                    actual,
                    target: *target,
                    coercion: row.id,
                    kind: ViabilityCoercionKind::Widening,
                    status: ViabilityCoercionStatus::Accepted,
                    facts: row.supporting_facts,
                    path: None,
                }
            } else {
                ArgumentViabilityEvidence::FactWidening {
                    actual,
                    target: *target,
                    facts: Vec::new(),
                    status: ViabilityFactStatus::Rejected,
                }
            });
        }
        evidence.push(CandidateViabilityInput {
            candidate,
            arguments,
        });
    }
    let viability = CandidateViabilityOutput::filter(&expansion, evidence);
    let mut comparisons = Vec::new();
    if registrations.is_some() {
        let mut sites = BTreeMap::<_, Vec<_>>::new();
        for (_, decision) in viability.decisions().iter() {
            if let Some(candidate) = decision.output_candidate {
                sites.entry(decision.site).or_default().push(candidate);
            }
        }
        for viable in sites.values() {
            for (index, left) in viable.iter().enumerate() {
                for right in &viable[index + 1..] {
                    let lhs = viability.candidates().get(*left).ok_or_else(invalid)?;
                    let rhs = viability.candidates().get(*right).ok_or_else(invalid)?;
                    let status = match (
                        can_widen(lhs.parameters[0], rhs.parameters[0])?,
                        can_widen(rhs.parameters[0], lhs.parameters[0])?,
                    ) {
                        (true, true) => SpecificityComparisonStatus::Equivalent,
                        (true, false) => SpecificityComparisonStatus::LeftAtLeastRight,
                        (false, true) => SpecificityComparisonStatus::RightAtLeastLeft,
                        (false, false) => SpecificityComparisonStatus::Incomparable,
                    };
                    comparisons.push(SpecificityComparisonInput {
                        left: *left,
                        right: *right,
                        status,
                        reasons: vec![SpecificityReasonKey::new(
                            "source.builtin-set.attribute-inclusion",
                        )],
                    });
                }
            }
        }
    }
    let graphs = SpecificityGraphOutput::build(&viability, comparisons);
    let mut resolution = Vec::new();
    for (_, graph) in graphs.graphs().iter() {
        if !graph.diagnostics.is_empty() {
            return Err(invalid());
        }
        if single_structure_candidate && graph.nodes.is_empty() {
            continue;
        }
        if registrations.is_some() && graph.nodes.len() > 1 {
            continue;
        }
        let [root] = graph.nodes.as_slice() else {
            return Err(invalid());
        };
        let selected = graphs
            .candidates()
            .get(root.candidate)
            .ok_or_else(invalid)?;
        resolution.push(OverloadSiteResolutionInput {
            site: graph.site,
            refinements: Vec::new(),
            inserted_views: Vec::new(),
            refinement_join: RefinementJoinPayload {
                status: RefinementJoinStatus::Compatible,
                exposed_result: selected.result.map(|result| ExposedResultPayload {
                    result: Some(result),
                    source: ExposedResultSource::SelectedRoot,
                    evidence: Vec::new(),
                }),
            },
        });
    }
    let selection = OverloadSelectionOutput::resolve(&graphs, resolution);
    if !collection.diagnostics().is_empty()
        || !expansion.diagnostics().is_empty()
        || selection.results().len() != calls.len()
    {
        return Err(invalid());
    }
    for (_, result) in selection.results().iter() {
        if registrations.is_some()
            && let OverloadResultStatus::Ambiguous { candidates } = &result.status
        {
            if candidates.len() != 2
                || result.diagnostics.len() != 1
                || result.diagnostics.iter().any(|id| {
                    selection.diagnostics().get(*id).is_none_or(|diagnostic| {
                        diagnostic.message_key.as_str() != "overload.selection.ambiguous_selection"
                    })
                })
            {
                return Err(invalid());
            }
            continue;
        }
        if !result.diagnostics.is_empty() {
            return Err(invalid());
        }
        if single_structure_candidate
            && matches!(result.status, OverloadResultStatus::NoMatch { .. })
        {
            continue;
        }
        let OverloadResultStatus::Resolved {
            root,
            exposed_result,
            ..
        } = &result.status
        else {
            return Err(invalid());
        };
        let selected = graphs.candidates().get(*root).ok_or_else(invalid)?;
        if predicate {
            if selected.result.is_some() || exposed_result.is_some() {
                return Err(invalid());
            }
            continue;
        }
        let exposed = exposed_result.as_ref().ok_or_else(invalid)?;
        let owner = &collection
            .sites()
            .get(result.site)
            .ok_or_else(invalid)?
            .owner;
        let call = calls
            .iter()
            .find(|call| site(call.0) == *owner)
            .ok_or_else(invalid)?;
        if selected.result != exposed.result
            || (registrations.is_none()
                && exposed.result != Some(term_type(call.2.ok_or_else(invalid)?, call.3)?))
        {
            return Err(invalid());
        }
    }
    let attributed = gates.map(|gates| {
        (
            gates,
            CoercionCheckingOutput {
                normalized_types: coercions.normalized_types,
                type_entries: coercions.type_entries,
                coercions: coercions.coercions,
                initial_obligations: coercions.initial_obligations,
                facts: coercions.facts,
                diagnostics: coercions.diagnostics,
            },
        )
    });
    Ok((
        normalization,
        collection,
        expansion,
        viability,
        graphs,
        selection,
        attributed,
    ))
}

/// Checks the bounded template profiles without accepting proof results.
pub fn check_source_unbounded_template_types(
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
) -> Result<(), String> {
    use crate::source_structure_semantics::{
        SourceStructureDefinitionInput, SourceStructureMemberInput, SourceStructureMemberKind,
        SourceStructureProgramInput, SourceStructureSemanticsChecker, SourceStructureType,
    };
    let invalid = || "templates.unsupported_source_types".to_owned();
    mizar_resolve::symbols::validate_source_symbol_env(source, symbols)?;
    let node = |id| source.arena().node(id).ok_or_else(invalid);
    let parts = |id, kind: &K| {
        let current = node(id)?;
        if current.kind() != kind {
            return Err(invalid());
        }
        Ok(current.children())
    };
    let only = |id, kind: &K| {
        let [child] = parts(id, kind)? else {
            return Err(invalid());
        };
        Ok(*child)
    };
    let text = |id| match node(id)?.kind() {
        K::Token(token) => Ok(token.text.as_ref()),
        _ => Err(invalid()),
    };
    let tokens = |pairs: &[(ResolvedNodeId, &str)]| {
        for (id, expected) in pairs {
            let kind = if expected.chars().all(char::is_alphabetic) {
                SurfaceTokenKind::ReservedWord
            } else {
                SurfaceTokenKind::ReservedSymbol
            };
            if !matches!(node(*id)?.kind(), K::Token(token) if token.kind == kind && token.text.as_ref() == *expected)
            {
                return Err(invalid());
            }
        }
        Ok(())
    };
    let range = |id| match node(id)?.origin().anchor() {
        SourceAnchor::Range(range) => Ok(*range),
        _ => Err(invalid()),
    };
    let symbol = |id, kind| {
        let anchor = node(id)?.origin().anchor();
        let mut entries = symbols
            .symbols()
            .iter()
            .filter(|entry| entry.kind() == kind && entry.origin().anchor() == anchor);
        let entry = entries.next().ok_or_else(invalid)?;
        if entries.next().is_some() {
            return Err(invalid());
        }
        Ok(entry)
    };
    let type_token = |id| only(only(id, &K::TypeExpression)?, &K::TypeHead);
    let term_token = |id| only(only(id, &K::TermExpression)?, &K::TermReference);
    let formal = |id| resolve_template_formal(source, id).map_err(|_| invalid());
    let site = |id: ResolvedNodeId| TypedSiteRef::Node(TypedNodeId::new(id.index()));
    let mut structural = source
        .arena()
        .node(source.arena().root())
        .ok_or_else(invalid)?
        .children()
        .iter()
        .copied()
        .filter(|id| {
            !matches!(
                source.arena().node(*id).map(|n| n.kind()),
                Some(K::Token(_))
            )
        });
    let unit = structural.next().ok_or_else(invalid)?;
    if structural.next().is_some() {
        return Err(invalid());
    }
    let items = parts(only(unit, &K::CompilationUnit)?, &K::ItemList)?;
    let (structure_block, items) = if items.first().is_some_and(|id| {
        node(*id).is_ok_and(|block| {
            block
                .children()
                .iter()
                .any(|child| node(*child).is_ok_and(|node| node.kind() == &K::StructureDefinition))
        })
    }) {
        (Some(items[0]), &items[1..])
    } else {
        (None, items)
    };
    let block = *items.first().ok_or_else(invalid)?;
    let block_parts = parts(block, &K::DefinitionBlockItem)?;
    let [start, type_parameter, parameter, rest @ .., end, semi] = block_parts else {
        return Err(invalid());
    };
    tokens(&[(*start, "definition"), (*end, "end"), (*semi, ";")])?;
    let (let_kw, abstract_type, be, type_kw, bound, semi) =
        match parts(*type_parameter, &K::TemplateParameter)? {
            [let_kw, binder, be, type_kw, semi] if structure_block.is_none() => {
                (let_kw, binder, be, type_kw, None, semi)
            }
            [let_kw, binder, be, type_kw, extends, bound, semi] if structure_block.is_some() => {
                tokens(&[(*extends, "extends")])?;
                (let_kw, binder, be, type_kw, Some(*bound), semi)
            }
            _ => return Err(invalid()),
        };
    tokens(&[
        (*let_kw, "let"),
        (*be, "be"),
        (*type_kw, "type"),
        (*semi, ";"),
    ])?;
    let abstract_type = *abstract_type;
    let parameter_parts = parts(*parameter, &K::TemplateParameter)?;
    let predicate_profile =
        matches!(rest, [theorem] if node(*theorem).is_ok_and(|n| n.kind() == &K::TheoremItem));
    let theorem_owner = if predicate_profile {
        Some(rest[0])
    } else {
        items.get(1).copied()
    };
    if let Some(theorem) = theorem_owner {
        let theorem_anchor = node(theorem)?.origin().anchor();
        if !symbols.symbols().iter().any(|entry| {
            entry.kind() == SymbolKind::Theorem && entry.origin().anchor() == theorem_anchor
        }) {
            return Err(invalid());
        }
    } else if bound.is_none() {
        return Err(invalid());
    }
    if predicate_profile {
        if items != [block] || bound.is_some() {
            return Err(invalid());
        }
        let [let_kw, predicate, be, pred, open, domain, close, semi] = parameter_parts else {
            return Err(invalid());
        };
        tokens(&[
            (*let_kw, "let"),
            (*be, "be"),
            (*pred, "pred"),
            (*open, "("),
            (*close, ")"),
            (*semi, ";"),
        ])?;
        let domain = formal(type_token(*domain)?)?;
        let [theorem_kw, _, colon, formula, semi] = parts(rest[0], &K::TheoremItem)? else {
            return Err(invalid());
        };
        tokens(&[(*theorem_kw, "theorem"), (*colon, ":"), (*semi, ";")])?;
        let quantified = only(*formula, &K::FormulaExpression)?;
        if !matches!(node(quantified)?.kind(), K::QuantifiedFormula(_)) {
            return Err(invalid());
        }
        let [for_kw, segment, holds, body] = node(quantified)?.children() else {
            return Err(invalid());
        };
        tokens(&[(*for_kw, "for"), (*holds, "holds")])?;
        let [binder, being, binder_type] = parts(*segment, &K::QuantifierVariableSegment)? else {
            return Err(invalid());
        };
        tokens(&[(*being, "being")])?;
        let binder_type = formal(type_token(*binder_type)?)?;
        if domain != abstract_type || binder_type != domain {
            return Err(invalid());
        }
        let [open, body, close] = parts(*body, &K::ParenthesizedFormula)? else {
            return Err(invalid());
        };
        tokens(&[(*open, "("), (*close, ")")])?;
        let implication = only(*body, &K::FormulaExpression)?;
        if !matches!(node(implication)?.kind(), K::BinaryFormula(operator) if !operator.repeated && format!("{:?}", operator.connective) == "Implies")
        {
            return Err(invalid());
        }
        let [left, implies, right] = node(implication)?.children() else {
            return Err(invalid());
        };
        tokens(&[(*implies, "implies")])?;
        // Both operands must be formulas from the declared predicate's actual domain.
        for call in [*left, *right] {
            let [callee, open, argument, close] = parts(call, &K::InlinePredicateApplication)?
            else {
                return Err(invalid());
            };
            tokens(&[(*open, "("), (*close, ")")])?;
            if formal(*callee)? != *predicate || formal(term_token(*argument)?)? != *binder {
                return Err(invalid());
            }
        }
        return Ok(());
    }
    let [definition, coherence] = rest else {
        return Err(invalid());
    };
    let [let_kw, value_parameter, be, parameter_type, semi] = parameter_parts else {
        return Err(invalid());
    };
    tokens(&[(*let_kw, "let"), (*be, "be"), (*semi, ";")])?;
    let parameter_type = formal(type_token(*parameter_type)?)?;
    let [
        func,
        label,
        colon,
        pattern,
        arrow,
        result_type,
        equals,
        body,
        semi,
    ] = parts(*definition, &K::FunctorDefinition)?
    else {
        return Err(invalid());
    };
    tokens(&[
        (*func, "func"),
        (*colon, ":"),
        (*arrow, "->"),
        (*equals, "equals"),
        (*semi, ";"),
    ])?;
    let [name, loci, argument] = parts(*pattern, &K::FunctorPattern)? else {
        return Err(invalid());
    };
    let [open, locus, close] = parts(*loci, &K::TemplateLoci)? else {
        return Err(invalid());
    };
    tokens(&[(*open, "["), (*close, "]")])?;
    let locus = formal(only(*locus, &K::TemplateLocus)?)?;
    let symbolic_result = if bound.is_none() {
        let result = formal(type_token(*result_type)?)?;
        if result != abstract_type
            || formal(term_token(only(*body, &K::TermDefiniens)?)?)? != *value_parameter
        {
            return Err(invalid());
        }
        Some(result)
    } else {
        None
    };
    if parameter_type != abstract_type
        || locus != abstract_type
        || formal(*argument)? != *value_parameter
    {
        return Err(invalid());
    }
    let [coherence_kw, semi] = parts(*coherence, &K::CorrectnessCondition)? else {
        return Err(invalid());
    };
    tokens(&[(*coherence_kw, "coherence"), (*semi, ";")])?;
    let declaration = symbol(*definition, SymbolKind::Functor)?;
    let projection = NameSymbolProjection::current_module(
        declaration.symbol().clone(),
        declaration.namespace().clone(),
        text(*name)?,
        declaration.kind(),
        declaration.visibility(),
        range(*definition)?,
        range(block)?.end,
    );
    let bounded_type = if let (Some(structure_block), Some(bound)) = (structure_block, bound) {
        let [definition_kw, structure, end, semi] =
            parts(structure_block, &K::DefinitionBlockItem)?
        else {
            return Err(invalid());
        };
        tokens(&[(*definition_kw, "definition"), (*end, "end"), (*semi, ";")])?;
        let [struct_kw, pattern, where_kw, field, end, semi] =
            parts(*structure, &K::StructureDefinition)?
        else {
            return Err(invalid());
        };
        tokens(&[
            (*struct_kw, "struct"),
            (*where_kw, "where"),
            (*end, "end"),
            (*semi, ";"),
        ])?;
        let structure_name = only(*pattern, &K::StructurePattern)?;
        let [field_kw, field_name, arrow, field_type, semi] = parts(*field, &K::StructureField)?
        else {
            return Err(invalid());
        };
        tokens(&[
            (*field_kw, "field"),
            (*arrow, "->"),
            (*semi, ";"),
            (type_token(*field_type)?, "set"),
            (type_token(*result_type)?, "set"),
        ])?;
        let structure_symbol = symbol(*structure, SymbolKind::Structure)?;
        let field_symbol = symbol(*field, SymbolKind::Selector)?;
        let bound_name = only(
            only(type_token(bound)?, &K::QualifiedSymbol)?,
            &K::PathSegment,
        )?;
        if text(bound_name)? != text(structure_name)?
            || range(bound)?.start < range(structure_block)?.end
            || structure_symbol.namespace() != declaration.namespace()
        {
            return Err(invalid());
        }
        // The actual required set field supplies the bare constructor witness.
        let structures = SourceStructureSemanticsChecker::check(
            SourceStructureProgramInput::new(
                source.source_id(),
                source.module().clone(),
                vec![SourceStructureDefinitionInput::new(
                    structure_symbol.symbol().clone(),
                    text(structure_name)?,
                    Vec::new(),
                    vec![SourceStructureMemberInput::new(
                        field_symbol.symbol().clone(),
                        text(*field_name)?,
                        field_symbol.primary_spelling(),
                        SourceStructureMemberKind::Field,
                        SourceStructureType::Set,
                        range(*field)?,
                        0,
                        false,
                    )],
                    range(*structure)?,
                    0,
                    false,
                )],
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
            ),
            symbols,
        )
        .map_err(|_| invalid())?;
        let [structure] = structures.structures() else {
            return Err(invalid());
        };
        let member = structure
            .member(field_symbol.symbol())
            .ok_or_else(invalid)?;
        if !structures.diagnostics().is_empty() || member.ty() != &SourceStructureType::Set {
            return Err(invalid());
        }
        let selector = only(only(*body, &K::TermDefiniens)?, &K::TermExpression)?;
        let [base, dot, selected] = parts(selector, &K::SelectorAccess)? else {
            return Err(invalid());
        };
        tokens(&[(*dot, ".")])?;
        if formal(only(*base, &K::TermReference)?)? != abstract_type
            || text(*selected)? != member.spelling()
        {
            return Err(invalid());
        }
        let bound_type = TypeExpressionInput::new(
            site(bound),
            range(bound)?,
            text(bound_name)?,
            TypeHeadInput::Symbol(structure_symbol.symbol().clone()),
        );
        // T is the schema structure object here. x:T retains only its symbolic
        // element-type identity above and never becomes a concrete structure value.
        let context = BindingContextId::new(1);
        let local = LocalTermBinding::new(
            text(abstract_type)?,
            LocalTermScope::new(vec![block.index() as u32]),
            range(abstract_type)?,
            abstract_type.index(),
        );
        let mut bindings = BindingTable::new();
        let mut draft =
            BindingDraft::from_local_term(context, BindingKind::DefinitionParameter, &local);
        draft.type_site = BindingTypeSite::Source(range(bound)?);
        let binding = bindings.insert(draft);
        let mut contexts = BindingContextTable::new();
        contexts.insert(BindingContextDraft {
            owner: BindingContextOwner::Module,
            parent: None,
            layer: BindingContextLayer::Module,
            lexical_scope: None,
            bindings: Vec::new(),
            visible_bindings: Vec::new(),
            recovery: BindingContextRecovery::Normal,
        });
        contexts.insert(BindingContextDraft {
            owner: BindingContextOwner::SourceStatement {
                source_range: range(block)?,
            },
            parent: Some(BindingContextId::new(0)),
            layer: BindingContextLayer::Block,
            lexical_scope: Some(local.scope().clone()),
            bindings: vec![binding],
            visible_bindings: vec![binding],
            recovery: BindingContextRecovery::Normal,
        });
        let bindings = BindingEnv::try_new(BindingEnvParts {
            source_id: source.source_id(),
            module_id: source.module().clone(),
            contexts,
            bindings,
            diagnostics: BindingDiagnosticTable::new(),
        })
        .map_err(|_| invalid())?;
        let output = TermFormulaChecker::default().infer(
            symbols,
            &bindings,
            [
                TermInput::new(site(*base), context, range(*base)?, TermKind::Variable)
                    .with_reference(TermReference::Binding(binding))
                    .with_result_type(bound_type.clone()),
                TermInput::new(
                    site(selector),
                    context,
                    range(selector)?,
                    TermKind::SelectorAccess,
                )
                .with_reference(TermReference::Symbol(member.symbol().clone()))
                .with_result_type(TypeExpressionInput::new(
                    site(*field_type),
                    range(*field_type)?,
                    "set",
                    TypeHeadInput::BuiltinSet,
                ))
                .with_expected_type(TypeExpressionInput::new(
                    site(*result_type),
                    range(*result_type)?,
                    "set",
                    TypeHeadInput::BuiltinSet,
                )),
            ],
            [],
        );
        if !output.diagnostics().is_empty()
            || !output.candidate_sets().is_empty()
            || !output.facts().is_empty()
        {
            return Err(invalid());
        }
        for (_, term) in output.terms().iter() {
            let entry = output
                .type_entries()
                .get(term.type_entry)
                .ok_or_else(invalid)?;
            let TypeEntryActual::Known(actual) = entry.actual else {
                return Err(invalid());
            };
            let ty = output.normalized_types().get(actual).ok_or_else(invalid)?;
            let expected = if term.site == site(*base) {
                TypeHeadRef::Structure(structure_symbol.symbol().clone())
            } else if term.site == site(selector) {
                TypeHeadRef::BuiltinSet
            } else {
                return Err(invalid());
            };
            if term.status != TermStatus::Inferred
                || !term.deferred.is_empty()
                || term.candidate_set.is_some()
                || entry.expected.is_some_and(|expected| expected != actual)
                || ty.head != expected
                || ty.status != NormalizedTypeStatus::Known
                || !ty.args.is_empty()
                || !ty.attributes.is_empty()
            {
                return Err(invalid());
            }
        }
        Some(bound_type)
    } else {
        None
    };
    if bounded_type.is_some() && items == [block] {
        return Ok(());
    }
    let [_, theorem] = items else {
        return Err(invalid());
    };
    let [theorem_kw, _, colon, formula, proof, semi] = parts(*theorem, &K::TheoremItem)? else {
        return Err(invalid());
    };
    tokens(&[(*theorem_kw, "theorem"), (*colon, ":"), (*semi, ";")])?;
    let quantified = only(*formula, &K::FormulaExpression)?;
    let universal = node(quantified)?.kind();
    if bounded_type.is_some() && format!("{universal:?}") != "QuantifiedFormula(Universal)" {
        return Err(invalid());
    }
    if !matches!(node(quantified)?.kind(), K::QuantifiedFormula(_)) {
        return Err(invalid());
    }
    let [for_kw, segment, holds, equality] = node(quantified)?.children() else {
        return Err(invalid());
    };
    tokens(&[(*for_kw, "for"), (*holds, "holds")])?;
    let [proof_kw, local, conclusion, end] = parts(*proof, &K::ProofBlock)? else {
        return Err(invalid());
    };
    tokens(&[(*proof_kw, "proof"), (*end, "end")])?;
    let [let_kw, local_segment, semi] = parts(*local, &K::LetStatement)? else {
        return Err(invalid());
    };
    tokens(&[(*let_kw, "let"), (*semi, ";")])?;
    let [thus, proposition, justification, semi] = parts(*conclusion, &K::ConclusionStatement)?
    else {
        return Err(invalid());
    };
    tokens(&[(*thus, "thus"), (*semi, ";")])?;
    let [by, references] = parts(*justification, &K::JustificationClause)? else {
        return Err(invalid());
    };
    tokens(&[(*by, "by")])?;
    let reference = only(only(*references, &K::ReferenceList)?, &K::Reference)?;
    if text(reference)? != text(*label)? {
        return Err(invalid());
    }
    let proof_equality = only(only(*proposition, &K::Proposition)?, &K::FormulaExpression)?;
    let mut arity_mismatch = false;
    let mut bound_pairs = Vec::new();
    for (segment, segment_kind, binder_keyword, equality, owner, binding_kind) in [
        (
            *segment,
            K::QuantifierVariableSegment,
            "being",
            *equality,
            quantified,
            BindingKind::QuantifierBinder,
        ),
        (
            *local_segment,
            K::QualifiedVariableSegment,
            "be",
            proof_equality,
            *proof,
            BindingKind::LetBinding,
        ),
    ] {
        let [binder, keyword, binder_type] = parts(segment, &segment_kind)? else {
            return Err(invalid());
        };
        tokens(&[(*keyword, binder_keyword)])?;
        let binder_spelling = text(type_token(*binder_type)?)?;
        let binder_head = match binder_spelling {
            "set" => TypeHeadInput::BuiltinSet,
            "object" if bounded_type.is_some() => TypeHeadInput::BuiltinObject,
            _ => return Err(invalid()),
        };
        tokens(&[(type_token(*binder_type)?, binder_spelling)])?;
        let [left, equals, right] = parts(equality, &K::BuiltinPredicateApplication)? else {
            return Err(invalid());
        };
        tokens(&[(*equals, "=")])?;
        let application = only(*left, &K::TermExpression)?;
        let prefix = node(application)?;
        let [callee, actuals, argument] = prefix.children() else {
            return Err(invalid());
        };
        if !matches!(prefix.kind(), K::PrefixExpression(operator) if operator.spelling.as_ref() == text(*callee)?)
        {
            return Err(invalid());
        }
        let candidate = NameReferenceCandidate::unqualified(
            ReferenceSite::new(*callee, range(*callee)?, text(*callee)?),
            node(*callee)?.origin().clone(),
            range(*callee)?.start,
        );
        let resolution = SymbolNameResolver::new(std::slice::from_ref(&projection), &[]).resolve(
            source.module(),
            declaration.namespace(),
            &[candidate],
        );
        if !matches!(resolution.table().iter().next().map(|(_, entry)| entry.resolution()), Some(NameResolution::Resolved(reference)) if reference.symbol() == declaration.symbol())
        {
            return Err(invalid());
        }
        let [open, actuals @ .., close] = parts(*actuals, &K::TemplateArguments)? else {
            return Err(invalid());
        };
        tokens(&[(*open, "["), (*close, "]")])?;
        if actuals.is_empty() || actuals.len() % 2 == 0 {
            return Err(invalid());
        }
        if bounded_type.is_some() && actuals.len() != 1 {
            return Err(invalid());
        }
        for (index, actual) in actuals.iter().enumerate() {
            if index % 2 == 1 {
                tokens(&[(*actual, ",")])?;
            } else {
                tokens(&[(
                    type_token(only(*actual, &K::TemplateArgument)?)?,
                    binder_spelling,
                )])?;
            }
        }
        arity_mismatch |= actuals.len().div_ceil(2) != 1;
        let argument_token = only(*argument, &K::TermReference)?;
        let right_token = term_token(*right)?;
        if formal(argument_token)? != *binder || formal(right_token)? != *binder {
            return Err(invalid());
        }
        // Bounded actuals are checked against the structure before any substitution.
        if let Some(bound) = &bounded_type {
            let actual = only(actuals[0], &K::TemplateArgument)?;
            let normalized = TypeNormalizer::default().normalize(
                symbols,
                [
                    bound.clone(),
                    TypeExpressionInput::new(
                        site(actual),
                        range(actual)?,
                        binder_spelling,
                        binder_head.clone(),
                    ),
                ],
            );
            let mut pair = Vec::new();
            for (_, entry) in normalized.type_entries().iter() {
                let TypeEntryActual::Known(id) = entry.actual else {
                    return Err(invalid());
                };
                let ty = normalized.normalized_types().get(id).ok_or_else(invalid)?;
                if ty.status != NormalizedTypeStatus::Known
                    || !ty.args.is_empty()
                    || !ty.attributes.is_empty()
                {
                    return Err(invalid());
                }
                pair.push((entry.owner.clone(), ty.head.clone()));
            }
            if !normalized.diagnostics().is_empty() || pair.len() != 2 {
                return Err(invalid());
            }
            let bound_head = pair
                .iter()
                .find(|(owner, _)| owner == &bound.site)
                .ok_or_else(invalid)?
                .1
                .clone();
            let actual_head = pair
                .iter()
                .find(|(owner, _)| owner == &site(actual))
                .ok_or_else(invalid)?
                .1
                .clone();
            bound_pairs.push((actual_head, bound_head));
        }
        let concrete_type = |id: ResolvedNodeId, role: &str, head: TypeHeadInput| {
            Ok::<_, String>(TypeExpressionInput::new(
                TypedSiteRef::Role {
                    node: TypedNodeId::new(id.index()),
                    role: role.into(),
                },
                range(id)?,
                binder_spelling,
                head,
            ))
        };
        let context = BindingContextId::new(1);
        let local = LocalTermBinding::new(
            text(*binder)?,
            LocalTermScope::new(vec![owner.index() as u32]),
            range(*binder)?,
            binder.index(),
        );
        let mut bindings = BindingTable::new();
        let mut draft = BindingDraft::from_local_term(context, binding_kind, &local);
        draft.type_site = BindingTypeSite::Source(range(*binder_type)?);
        let binding = bindings.insert(draft);
        let mut contexts = BindingContextTable::new();
        contexts.insert(BindingContextDraft {
            owner: BindingContextOwner::Module,
            parent: None,
            layer: BindingContextLayer::Module,
            lexical_scope: None,
            bindings: Vec::new(),
            visible_bindings: Vec::new(),
            recovery: BindingContextRecovery::Normal,
        });
        contexts.insert(BindingContextDraft {
            owner: BindingContextOwner::SourceStatement {
                source_range: range(owner)?,
            },
            parent: Some(BindingContextId::new(0)),
            layer: BindingContextLayer::Block,
            lexical_scope: Some(local.scope().clone()),
            bindings: vec![binding],
            visible_bindings: vec![binding],
            recovery: BindingContextRecovery::Normal,
        });
        let binding_env = BindingEnv::try_new(BindingEnvParts {
            source_id: source.source_id(),
            module_id: source.module().clone(),
            contexts,
            bindings,
            diagnostics: BindingDiagnosticTable::new(),
        })
        .map_err(|_| invalid())?;
        let mut terms = Vec::new();
        for token in [argument_token, right_token] {
            terms.push(
                TermInput::new(site(token), context, range(token)?, TermKind::Variable)
                    .with_reference(TermReference::Binding(binding))
                    .with_result_type(concrete_type(
                        token,
                        "template.actual",
                        binder_head.clone(),
                    )?),
            );
        }
        let mut formulas = Vec::new();
        if bounded_type.is_none() {
            let substitution = BTreeMap::from([(abstract_type, TypeHeadInput::BuiltinSet)]);
            terms[0].expected_type = Some(concrete_type(
                argument_token,
                "template.expected",
                substitution
                    .get(&parameter_type)
                    .ok_or_else(invalid)?
                    .clone(),
            )?);
            terms.push(
                TermInput::new(
                    site(application),
                    context,
                    range(application)?,
                    TermKind::FunctorApplication,
                )
                .with_reference(TermReference::Symbol(declaration.symbol().clone()))
                .with_result_type(concrete_type(
                    application,
                    "template.result",
                    substitution
                        .get(&symbolic_result.ok_or_else(invalid)?)
                        .ok_or_else(invalid)?
                        .clone(),
                )?),
            );
            let formula = FormulaInput::new(
                site(equality),
                context,
                range(equality)?,
                FormulaKind::Equality,
            )
            .with_terms(vec![site(application), site(right_token)]);
            formulas.push(formula);
        }
        let output = TermFormulaChecker::default().infer(symbols, &binding_env, terms, formulas);
        let mut concrete = None;
        for (_, term) in output.terms().iter() {
            let entry = output
                .type_entries()
                .get(term.type_entry)
                .ok_or_else(invalid)?;
            let TypeEntryActual::Known(actual) = entry.actual else {
                return Err(invalid());
            };
            if concrete.is_some_and(|ty| ty != actual)
                || entry.expected.is_some_and(|expected| expected != actual)
            {
                return Err(invalid());
            }
            concrete = Some(actual);
        }
        if !output.diagnostics().is_empty()
            || output
                .terms()
                .iter()
                .any(|(_, term)| term.status != TermStatus::Inferred)
            || output
                .formulas()
                .iter()
                .any(|(_, formula)| formula.status != FormulaStatus::Checked)
        {
            return Err(invalid());
        }
    }
    if bounded_type.is_some() {
        if bound_pairs.len() != 2
            || bound_pairs.iter().any(|(actual, bound)| {
                !matches!(
                    (actual, bound),
                    (
                        TypeHeadRef::BuiltinObject | TypeHeadRef::BuiltinSet,
                        TypeHeadRef::Structure(_)
                    )
                )
            })
        {
            return Err(invalid());
        }
        Err("templates.argument.bound_violation".to_owned())
    } else if arity_mismatch {
        Err("templates.argument.arity_mismatch".to_owned())
    } else {
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeNormalizationOutput {
    normalized_types: NormalizedTypeTable,
    type_entries: TypeTable,
    diagnostics: TypeDiagnosticTable,
}

impl TypeNormalizationOutput {
    pub const fn normalized_types(&self) -> &NormalizedTypeTable {
        &self.normalized_types
    }

    pub const fn type_entries(&self) -> &TypeTable {
        &self.type_entries
    }

    pub const fn diagnostics(&self) -> &TypeDiagnosticTable {
        &self.diagnostics
    }

    pub fn debug_text(&self) -> String {
        let mut output = String::from("type-normalization-debug-v1\n");
        write_normalized_types(&mut output, &self.normalized_types);
        write_type_entries(&mut output, &self.type_entries);
        write_diagnostics(&mut output, &self.diagnostics);
        output
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TypeNormalizer {
    mode_expansions: BTreeMap<SymbolId, ModeExpansion>,
}

impl TypeNormalizer {
    pub fn new(mode_expansions: impl IntoIterator<Item = (SymbolId, ModeExpansion)>) -> Self {
        let mode_expansions = mode_expansions.into_iter().collect();
        Self { mode_expansions }
    }

    pub fn normalize(
        &self,
        symbols: &SymbolEnv,
        inputs: impl IntoIterator<Item = TypeExpressionInput>,
    ) -> TypeNormalizationOutput {
        let mut state = NormalizationState {
            symbols,
            mode_expansions: &self.mode_expansions,
            normalized_types: NormalizedTypeTable::new(),
            type_entries: TypeTable::new(),
            diagnostics: TypeDiagnosticTable::new(),
        };
        let mut seen_sites = BTreeSet::new();

        for input in inputs {
            let site = input.site.clone();
            let range = input.source_range;
            if !seen_sites.insert(site.clone()) {
                state.diagnostic(
                    Some(site),
                    range,
                    TypeDiagnosticClass::TypeExpression,
                    TypeDiagnosticSeverity::Error,
                    "checker.type.duplicate_site",
                    DiagnosticRecoveryState::Degraded,
                );
                continue;
            }

            let id = state.normalize_input(input);
            let normalized_status = state
                .normalized_types
                .get(id)
                .map(|normalized| normalized.status)
                .unwrap_or(NormalizedTypeStatus::Error);
            let (status, provenance) = match normalized_status {
                NormalizedTypeStatus::Known => (
                    TypeStatus::Known,
                    TypeProvenance::Inferred(TypeRuleId::new("type-expression-normalization")),
                ),
                NormalizedTypeStatus::Degraded => (
                    TypeStatus::Unknown,
                    TypeProvenance::Recovery(state.recovery_diagnostic(
                        site.clone(),
                        range,
                        "checker.type.recovery",
                    )),
                ),
                NormalizedTypeStatus::Error => (
                    TypeStatus::Error,
                    TypeProvenance::Recovery(state.recovery_diagnostic(
                        site.clone(),
                        range,
                        "checker.type.recovery",
                    )),
                ),
            };
            state.type_entries.insert(TypeEntryDraft {
                owner: site,
                expected: None,
                actual: TypeEntryActual::Known(id),
                status,
                provenance,
            });
        }
        let (normalized_types, type_remap) = state.normalized_types.into_canonical();
        let type_entries = remap_type_table(state.type_entries, &type_remap);

        TypeNormalizationOutput {
            normalized_types,
            type_entries,
            diagnostics: state.diagnostics,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclarationCheckingOutput {
    normalized_types: NormalizedTypeTable,
    declarations: CheckedDeclarationTable,
    contexts: LocalTypeContextTable,
    type_entries: TypeTable,
    facts: TypeFactTable,
    diagnostics: TypeDiagnosticTable,
}

impl DeclarationCheckingOutput {
    pub const fn normalized_types(&self) -> &NormalizedTypeTable {
        &self.normalized_types
    }

    pub const fn declarations(&self) -> &CheckedDeclarationTable {
        &self.declarations
    }

    pub const fn contexts(&self) -> &LocalTypeContextTable {
        &self.contexts
    }

    pub const fn type_entries(&self) -> &TypeTable {
        &self.type_entries
    }

    pub const fn facts(&self) -> &TypeFactTable {
        &self.facts
    }

    pub const fn diagnostics(&self) -> &TypeDiagnosticTable {
        &self.diagnostics
    }

    pub fn debug_text(&self) -> String {
        let mut output = String::from("declaration-checking-debug-v1\n");
        write_normalized_types(&mut output, &self.normalized_types);
        write_checked_declarations(&mut output, &self.declarations);
        write_local_contexts(&mut output, &self.contexts);
        write_type_entries(&mut output, &self.type_entries);
        write_type_facts(&mut output, &self.facts);
        write_diagnostics(&mut output, &self.diagnostics);
        output
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeclarationChecker {
    normalizer: TypeNormalizer,
}

impl DeclarationChecker {
    /// Installs genuine declaration types in the original theorem typed AST.
    pub fn check_source_theorem_equalities_with_typed_declarations(
        source: &SurfaceResolvedArena,
        symbols: &SymbolEnv,
        scope: &ResolvedVariableScope,
    ) -> Result<
        (
            BindingEnv,
            TermFormulaInferenceOutput,
            crate::typed_ast::TypedAst,
            Vec<crate::resolved_typed_ast::ExpressionMetadataInput>,
        ),
        String,
    > {
        use crate::typed_ast::{TypedArena, TypedAst, TypedAstParts, TypingState};
        let ((bindings, mut inference, original, metadata), checked) =
            Self::check_source_theorem_equalities(source, symbols, scope)?;
        let invalid = || "theorems.equality.invalid_typed_declaration_association".to_owned();
        if !inference.candidate_sets.is_empty()
            || !inference.facts.is_empty()
            || !original.facts().is_empty()
        {
            return Err(invalid());
        }
        let mut normalized_types = inference.normalized_types.clone();
        let mut normalized_ids = BTreeMap::new();
        for (id, normalized) in checked.normalized_types().iter() {
            let target = {
                let mut matching = normalized_types.iter().filter(|(_, row)| {
                    row.status == NormalizedTypeStatus::Known
                        && row.head == normalized.head
                        && row.args.is_empty()
                        && row.attributes == AttributeSet::empty()
                });
                let target = matching.next().map(|(id, _)| id);
                if matching.next().is_some() {
                    return Err(invalid());
                }
                target
            };
            let target = target.unwrap_or_else(|| {
                normalized_types.intern(NormalizedTypeDraft {
                    head: normalized.head.clone(),
                    args: normalized.args.clone(),
                    attributes: normalized.attributes.clone(),
                    source: normalized.source.clone(),
                    status: normalized.status,
                })
            });
            normalized_ids.insert(id, target);
        }
        let (normalized_types, remap) = normalized_types.into_canonical();
        for target in normalized_ids.values_mut() {
            *target = *remap.get(target).ok_or_else(invalid)?;
        }
        inference.normalized_types = normalized_types;
        inference.type_entries = remap_type_table(inference.type_entries, &remap);
        for term in &mut inference.terms.entries {
            term.expected_type = term.expected_type.map(|id| remapped_type_id(id, &remap));
        }
        for formula in &mut inference.formulas.entries {
            formula.asserted_type = formula.asserted_type.map(|id| remapped_type_id(id, &remap));
            for constraint in &mut formula.expected_types {
                constraint.expected = remapped_type_id(constraint.expected, &remap);
            }
        }
        let mut types = remap_type_table(original.types().clone(), &remap);
        let mut entry_ids = BTreeMap::new();
        for (id, entry) in checked.type_entries().iter() {
            let TypeEntryActual::Known(actual) = entry.actual else {
                return Err(invalid());
            };
            let actual = *normalized_ids.get(&actual).ok_or_else(invalid)?;
            let expected = entry
                .expected
                .map(|id| normalized_ids.get(&id).copied().ok_or_else(invalid))
                .transpose()?;
            let inserted = types.insert(TypeEntryDraft {
                owner: entry.owner.clone(),
                expected,
                actual: TypeEntryActual::Known(actual),
                status: entry.status,
                provenance: entry.provenance.clone(),
            });
            entry_ids.insert(id, inserted);
        }
        let mut nodes = original
            .nodes()
            .iter()
            .map(|(_, node)| node.clone())
            .collect::<Vec<_>>();
        for (_, declaration) in checked.declarations().iter() {
            let entry = declaration.type_entry.ok_or_else(invalid)?;
            let inserted = *entry_ids.get(&entry).ok_or_else(invalid)?;
            let node = nodes
                .get_mut(declaration.site.node().index())
                .ok_or_else(invalid)?;
            node.typing = TypingState::Successful;
            node.links.type_entry = Some(inserted);
        }
        let primary = original.source_term().cloned().ok_or_else(invalid)?;
        let atomic = original
            .source_atomic_formula()
            .cloned()
            .ok_or_else(invalid)?;
        let typed = TypedAst::try_new(TypedAstParts {
            source_id: original.source_id(),
            module_id: original.module_id().clone(),
            resolved_root: original.resolved_root(),
            source_context: original.source_context().cloned(),
            source_type: original.source_type().cloned(),
            source_attribute: original.source_attribute().cloned(),
            nodes: TypedArena::try_new(original.nodes().root(), nodes).map_err(|_| invalid())?,
            contexts: original.contexts().clone(),
            types,
            facts: original.facts().clone(),
            coercions: original.coercions().clone(),
            initial_obligations: original.initial_obligations().clone(),
            diagnostics: original.diagnostics().clone(),
        })
        .and_then(|ast| ast.with_source_term(primary))
        .and_then(|ast| ast.with_source_atomic_formula(atomic))
        .map_err(|_| invalid())?;
        Ok((bindings, inference, typed, metadata))
    }

    // reason: Keep the existing pipeline tuple instead of a single-use result type.
    #[allow(clippy::type_complexity)]
    pub fn check_source_theorem_equalities(
        source: &SurfaceResolvedArena,
        symbols: &SymbolEnv,
        scope: &ResolvedVariableScope,
    ) -> Result<
        (
            (
                BindingEnv,
                TermFormulaInferenceOutput,
                crate::typed_ast::TypedAst,
                Vec<crate::resolved_typed_ast::ExpressionMetadataInput>,
            ),
            DeclarationCheckingOutput,
        ),
        String,
    > {
        use crate::source_context::SourceBindingSiteRole;
        use crate::source_type::SourceTypeProducer;
        let lower = SourceTypeProducer::build_source_theorem_equalities(source, symbols, scope)?;
        let (bindings, _, typed, _) = &lower;
        let invalid = || "theorems.equality.invalid_source_declaration_association".to_owned();
        let context = typed.source_context().ok_or_else(invalid)?;
        let types = typed.source_type().ok_or_else(invalid)?;
        let mut contexts = Vec::new();
        for (_, link) in context.context_links().iter() {
            let local = typed
                .contexts()
                .get(link.local_context)
                .ok_or_else(invalid)?;
            let owner = typed.nodes().node(local.owner.node()).ok_or_else(invalid)?;
            let SourceAnchor::Range(range) = owner.anchor else {
                return Err(invalid());
            };
            contexts.push(DeclarationContextInput::new(
                link.binding_context,
                local.owner.clone(),
                range,
            ));
        }
        let mut declarations = Vec::new();
        for (_, declaration) in context.declarations().iter() {
            let mut applications = types
                .applications()
                .iter()
                .filter(|(_, application)| application.binding() == declaration.binding);
            let (_, application) = applications.next().ok_or_else(invalid)?;
            let written = types
                .expressions()
                .get(application.root())
                .ok_or_else(invalid)?;
            let kind = match declaration.role {
                SourceBindingSiteRole::ReserveDefault => DeclarationKind::ReservedVariable,
                SourceBindingSiteRole::QuantifierBinder => DeclarationKind::QuantifiedVariable,
                SourceBindingSiteRole::ProofLet => DeclarationKind::Let,
                _ => return Err(invalid()),
            };
            let type_site = TypedSiteRef::Role {
                node: written.site().node(),
                role: format!("theorem.declaration.type:{}", declaration.binding.index()).into(),
            };
            let mut input = DeclarationInput::new(
                declaration.binding,
                declaration.binding_context,
                declaration.site.clone(),
                declaration.declaration_range,
                kind,
            )
            .with_type_expression(TypeExpressionInput::new(
                type_site.clone(),
                written.source_range(),
                written.spelling(),
                match written.head() {
                    crate::source_type::SourceTypeHead::BuiltinSet => TypeHeadInput::BuiltinSet,
                    crate::source_type::SourceTypeHead::BuiltinObject => {
                        TypeHeadInput::BuiltinObject
                    }
                    _ => return Err(invalid()),
                },
            ));
            if kind == DeclarationKind::ReservedVariable {
                input = input.with_reserved_default(ReservedDefaultPayload::new(type_site, false));
            }
            declarations.push(input);
        }
        let checked = Self::default().check(
            symbols,
            bindings,
            contexts.iter().cloned(),
            declarations.iter().cloned(),
        );
        if !checked.diagnostics().is_empty()
            || !checked.facts().is_empty()
            || checked.declarations().len() != declarations.len()
            || checked.contexts().len() != contexts.len()
        {
            return Err(invalid());
        }
        let mut checked_bindings = BTreeSet::new();
        for (_, declaration) in checked.declarations().iter() {
            let input = declarations
                .iter()
                .find(|input| input.binding == declaration.binding)
                .ok_or_else(invalid)?;
            let entry = checked
                .type_entries()
                .get(declaration.type_entry.ok_or_else(invalid)?)
                .ok_or_else(invalid)?;
            let TypeEntryActual::Known(id) = entry.actual else {
                return Err(invalid());
            };
            let normalized = checked.normalized_types().get(id).ok_or_else(invalid)?;
            if !checked_bindings.insert(declaration.binding)
                || declaration.site != input.site
                || declaration.context != input.context
                || declaration.kind != input.kind
                || declaration.type_site.as_ref()
                    != input.type_expression.as_ref().map(|ty| &ty.site)
                || declaration.status != DeclarationStatus::Checked
                || !declaration.deferred.is_empty()
                || !declaration.facts.is_empty()
                || entry.owner != declaration.site
                || entry.status != TypeStatus::Known
                || normalized.status != NormalizedTypeStatus::Known
                || !matches!(
                    (
                        &normalized.head,
                        input.type_expression.as_ref().map(|ty| &ty.head)
                    ),
                    (TypeHeadRef::BuiltinSet, Some(TypeHeadInput::BuiltinSet))
                        | (
                            TypeHeadRef::BuiltinObject,
                            Some(TypeHeadInput::BuiltinObject)
                        )
                )
                || !normalized.args.is_empty()
                || normalized.attributes != AttributeSet::empty()
            {
                return Err(invalid());
            }
        }
        let mut checked_contexts = BTreeMap::new();
        for input in &contexts {
            let mut matching = checked
                .contexts()
                .iter()
                .filter(|(_, local)| local.owner == input.site);
            let (id, local) = matching.next().ok_or_else(invalid)?;
            let binding = bindings
                .contexts()
                .get(input.binding_context)
                .ok_or_else(invalid)?;
            let expected_bindings = declarations
                .iter()
                .filter(|row| row.context == input.binding_context)
                .map(|row| BindingTypeRef::Site(row.site.clone()))
                .collect::<BTreeSet<_>>();
            if matching.next().is_some()
                || local.layer != type_context_layer(binding.layer)
                || local.bindings.iter().cloned().collect::<BTreeSet<_>>() != expected_bindings
                || !local.introduced_assumptions.is_empty()
                || !local.visible_facts.is_empty()
            {
                return Err(invalid());
            }
            checked_contexts.insert(input.binding_context, id);
        }
        for input in &contexts {
            let binding = bindings
                .contexts()
                .get(input.binding_context)
                .ok_or_else(invalid)?;
            let local = checked
                .contexts()
                .get(checked_contexts[&input.binding_context])
                .ok_or_else(invalid)?;
            if local.parent
                != binding
                    .parent
                    .and_then(|parent| checked_contexts.get(&parent).copied())
            {
                return Err(invalid());
            }
        }
        Ok((lower, checked))
    }

    pub fn new(normalizer: TypeNormalizer) -> Self {
        Self { normalizer }
    }

    pub fn check(
        &self,
        symbols: &SymbolEnv,
        binding_env: &BindingEnv,
        context_inputs: impl IntoIterator<Item = DeclarationContextInput>,
        declaration_inputs: impl IntoIterator<Item = DeclarationInput>,
    ) -> DeclarationCheckingOutput {
        let mut context_inputs = context_inputs.into_iter().collect::<Vec<_>>();
        context_inputs.sort_by_key(declaration_context_input_key);
        let mut declarations = declaration_inputs.into_iter().collect::<Vec<_>>();
        declarations.sort_by_key(declaration_input_key);

        let type_inputs = declarations
            .iter()
            .filter(|declaration| declaration.uses_explicit_type_payload())
            .filter_map(|declaration| declaration.type_expression.clone())
            .collect::<Vec<_>>();
        let normalized = self.normalizer.normalize(symbols, type_inputs);
        let type_entries_by_site = type_entries_by_site(normalized.type_entries());

        let mut state = DeclarationCheckingState {
            binding_env,
            normalized_types: normalized.normalized_types,
            declarations: CheckedDeclarationTable::new(),
            type_entries: normalized.type_entries,
            facts: TypeFactTable::new(),
            diagnostics: normalized.diagnostics,
            seen_sites: BTreeSet::new(),
            seen_bindings: BTreeSet::new(),
            context_bindings: BTreeMap::new(),
            context_facts: BTreeMap::new(),
        };

        for declaration in declarations {
            state.check_declaration(declaration, &type_entries_by_site);
        }

        let contexts = build_local_contexts(
            binding_env,
            &context_inputs,
            &state.context_bindings,
            &state.context_facts,
            &mut state.diagnostics,
        );

        DeclarationCheckingOutput {
            normalized_types: state.normalized_types,
            declarations: state.declarations,
            contexts,
            type_entries: state.type_entries,
            facts: state.facts,
            diagnostics: state.diagnostics,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermFormulaInferenceOutput {
    source_id: SourceId,
    module_id: ModuleId,
    normalized_types: NormalizedTypeTable,
    terms: CheckedTermTable,
    formulas: CheckedFormulaTable,
    candidate_sets: OpenCandidateSetTable,
    type_entries: TypeTable,
    facts: TypeFactTable,
    diagnostics: TypeDiagnosticTable,
}

#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StatementPayloadTableForTest {
    NormalizedTypes,
    Terms,
    CandidateSets,
    TypeEntries,
    Facts,
    Diagnostics,
}

impl TermFormulaInferenceOutput {
    pub const fn source_id(&self) -> SourceId {
        self.source_id
    }

    pub const fn module_id(&self) -> &ModuleId {
        &self.module_id
    }

    pub const fn normalized_types(&self) -> &NormalizedTypeTable {
        &self.normalized_types
    }

    pub const fn terms(&self) -> &CheckedTermTable {
        &self.terms
    }

    pub const fn formulas(&self) -> &CheckedFormulaTable {
        &self.formulas
    }

    pub const fn candidate_sets(&self) -> &OpenCandidateSetTable {
        &self.candidate_sets
    }

    pub const fn type_entries(&self) -> &TypeTable {
        &self.type_entries
    }

    pub const fn facts(&self) -> &TypeFactTable {
        &self.facts
    }

    pub const fn diagnostics(&self) -> &TypeDiagnosticTable {
        &self.diagnostics
    }

    /// Rechecks requested node candidates against this invocation's term/type facts.
    pub fn known_term_types(
        &self,
        nodes: &BTreeSet<TypedNodeId>,
    ) -> Option<BTreeMap<TypedNodeId, NormalizedTypeId>> {
        let mut types = BTreeMap::new();
        for (_, term) in self
            .terms
            .iter()
            .filter(|(_, term)| nodes.contains(&term.site.node()))
        {
            if term.status != TermStatus::Inferred {
                return None;
            }
            let entry = self.type_entries.get(term.type_entry)?;
            let TypeEntryActual::Known(ty) = entry.actual else {
                return None;
            };
            if entry.owner != term.site
                || entry.status != TypeStatus::Known
                || self.normalized_types.get(ty)?.status != NormalizedTypeStatus::Known
                || types.insert(term.site.node(), ty).is_some()
            {
                return None;
            }
        }
        (types.len() == nodes.len()).then_some(types)
    }

    pub fn debug_text(&self) -> String {
        let mut output = String::from("term-formula-inference-debug-v1\n");
        write_normalized_types(&mut output, &self.normalized_types);
        write_checked_terms(&mut output, &self.terms);
        write_checked_formulas(&mut output, &self.formulas);
        write_candidate_sets(&mut output, &self.candidate_sets);
        write_type_entries(&mut output, &self.type_entries);
        write_type_facts(&mut output, &self.facts);
        write_diagnostics(&mut output, &self.diagnostics);
        output
    }

    #[cfg(test)]
    pub(crate) fn duplicate_formula_for_statement_test(mut self) -> Self {
        if let Some(formula) = self.formulas.entries.first().cloned() {
            let mut duplicate = formula;
            duplicate.id = CheckedFormulaId::new(self.formulas.entries.len());
            self.formulas.entries.push(duplicate);
        }
        self
    }

    #[cfg(test)]
    pub(crate) fn clear_top_level_statement_payload_for_test(mut self) -> Self {
        self.normalized_types = NormalizedTypeTable::new();
        self.terms = CheckedTermTable::new();
        self.candidate_sets = OpenCandidateSetTable::new();
        self.type_entries = TypeTable::new();
        self.facts = TypeFactTable::new();
        self.diagnostics = TypeDiagnosticTable::new();
        if let Some(formula) = self.formulas.entries.first_mut() {
            formula.recovery = NodeRecoveryState::Normal;
            formula.kind = FormulaKind::Contradiction;
            formula.status = FormulaStatus::Checked;
        }
        self
    }

    #[cfg(test)]
    pub(crate) fn normalize_formula_row_for_statement_test(mut self) -> Self {
        if let Some(formula) = self.formulas.entries.first_mut() {
            formula.recovery = NodeRecoveryState::Normal;
            formula.kind = FormulaKind::Contradiction;
            formula.terms.clear();
            formula.asserted_type = None;
            formula.expected_types.clear();
            formula.candidate_set = None;
            formula.facts.clear();
            formula.status = FormulaStatus::Checked;
            formula.deferred.clear();
        }
        self
    }

    #[cfg(test)]
    pub(crate) fn retain_statement_payload_table_for_test(
        mut self,
        retained: StatementPayloadTableForTest,
    ) -> Self {
        if retained != StatementPayloadTableForTest::NormalizedTypes {
            self.normalized_types = NormalizedTypeTable::new();
        }
        if retained != StatementPayloadTableForTest::Terms {
            self.terms = CheckedTermTable::new();
        }
        if retained != StatementPayloadTableForTest::CandidateSets {
            self.candidate_sets = OpenCandidateSetTable::new();
        }
        if retained != StatementPayloadTableForTest::TypeEntries {
            self.type_entries = TypeTable::new();
        }
        if retained != StatementPayloadTableForTest::Facts {
            self.facts = TypeFactTable::new();
        }
        if retained != StatementPayloadTableForTest::Diagnostics {
            self.diagnostics = TypeDiagnosticTable::new();
        }
        self.normalize_formula_row_for_statement_test()
    }

    #[cfg(test)]
    pub(crate) fn set_formula_context_for_statement_test(
        mut self,
        context: BindingContextId,
    ) -> Self {
        if let Some(formula) = self.formulas.entries.first_mut() {
            formula.context = context;
        }
        self
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TermFormulaChecker {
    normalizer: TypeNormalizer,
}

impl TermFormulaChecker {
    // Original interpretation is shared by canonical installation and fresh final replay.
    pub(crate) fn source_universal_composition(
        typed: &crate::typed_ast::TypedAst,
    ) -> Result<
        (
            crate::source_composite_formula::SourceCompositeFormulaHandoff,
            crate::source_formula_composition::SourceFormulaCompositionHandoff,
        ),
        String,
    > {
        use crate::{
            source_atomic_formula::*,
            source_composite_formula::*,
            source_context::{
                SourceBindingSiteRole, SourceItemRecovery, SourceItemRole, SourceItemVisibility,
            },
            source_formula_composition::*,
            source_term::{
                SourcePrimaryTermKind, SourcePrimaryTermRecovery, SourcePrimaryTermReferenceRole,
                SourcePrimaryTermRole,
            },
            source_type::SourceTypeHead,
            typed_ast::{SourceNode, TypedAst, TypedAstParts, TypingState, source_children},
        };
        let invalid = || "theorems.equality.invalid_original_composition".to_owned();
        let rows = typed.source_nodes().ok_or_else(invalid)?;
        let context = typed.source_context().ok_or_else(invalid)?;
        let types = typed.source_type().ok_or_else(invalid)?;
        let primary = typed.source_term().ok_or_else(invalid)?;
        let atomic = typed.source_atomic_formula().ok_or_else(invalid)?;
        let env = context.binding_env();
        if typed.source_attribute().is_some()
            || typed.source_evidence().is_some()
            || typed.source_template().is_some()
            || typed.source_application().is_some()
            || typed.source_structure().is_some()
            || typed.source_set_term().is_some()
            || typed.source_attribute_definition().is_some()
            || typed.source_redefinition().is_some()
            || typed.source_predicate_definition().is_some()
            || typed.source_functor_definition().is_some()
            || typed.source_property_implementation().is_some()
            || typed.source_mode_definition().is_some()
            || typed.source_structure_definition().is_some()
            || typed.source_nested_fraenkel_capture_identity().is_some()
            || typed.source_condition_formula_composition().is_some()
            || typed.source_predicate_chain_composition().is_some()
            || typed.source_statement_references().is_some()
            || typed.source_statement_witnesses().is_some()
            || typed.source_proof_local_binding().is_some()
            || typed.source_proof_local_declaration().is_some()
            || typed.source_proof_local_let_binding().is_some()
            || typed.source_proof_local_let_type().is_some()
            || typed.source_proof_local_given_binding().is_some()
            || typed.source_proof_local_given_type().is_some()
            || typed.source_proof_local_given_use_type().is_some()
            || typed.source_proof_local_given_use_term().is_some()
            || typed.source_proof_local_given_condition_binding().is_some()
            || typed.source_proof_local_given_condition_type().is_some()
            || typed
                .source_proof_local_given_condition_use_term()
                .is_some()
            || typed
                .source_proof_local_given_descendant_binding()
                .is_some()
            || typed.source_proof_local_given_descendant_type().is_some()
            || typed
                .source_proof_local_given_descendant_use_term()
                .is_some()
            || !typed.facts().is_empty()
            || !typed.coercions().is_empty()
            || !typed.initial_obligations().is_empty()
            || !typed.diagnostics().is_empty()
            || !env.diagnostics().is_empty()
            || !primary.numeric_type_requests().is_empty()
            || !atomic.predicate_segments().is_empty()
            || !atomic.predicate_heads().is_empty()
            || !atomic.candidates().is_empty()
            || !atomic.type_sites().is_empty()
            || !atomic.attributes().is_empty()
        {
            return Err(invalid());
        }
        // Reuse the native context/type invariants instead of maintaining copies.
        TypedAst::try_new(TypedAstParts {
            source_id: typed.source_id(),
            module_id: typed.module_id().clone(),
            resolved_root: typed.resolved_root(),
            source_context: Some(context.clone()),
            source_type: Some(types.clone()),
            source_attribute: typed.source_attribute().cloned(),
            nodes: typed.nodes().clone(),
            contexts: typed.contexts().clone(),
            types: typed.types().clone(),
            facts: typed.facts().clone(),
            coercions: typed.coercions().clone(),
            initial_obligations: typed.initial_obligations().clone(),
            diagnostics: typed.diagnostics().clone(),
        })
        .map_err(|_| invalid())?;
        primary
            .validate_installation(typed.source_id(), typed.module_id(), typed.nodes())
            .map_err(|_| invalid())?;
        atomic
            .validate_installation(
                typed.source_id(),
                typed.module_id(),
                primary,
                None,
                None,
                None,
                typed.nodes(),
            )
            .map_err(|_| invalid())?;
        let by_site = rows
            .iter()
            .map(|row| (row.site, row))
            .collect::<BTreeMap<_, _>>();
        let row = |id| by_site.get(&id).copied().ok_or_else(invalid);
        let site = |row: &SourceNode| TypedSiteRef::Node(TypedNodeId::new(row.site.index()));
        let children = |parent: &SourceNode| source_children(rows, parent.site).collect::<Vec<_>>();
        let resolved = |id| {
            typed
                .nodes()
                .node(id)
                .and_then(|node| node.resolved_node)
                .ok_or_else(invalid)
        };
        let root = typed.resolved_root().ok_or_else(invalid)?;
        if by_site.len() != rows.len()
            || typed.nodes().root() != Some(TypedNodeId::new(root.index()))
        {
            return Err(invalid());
        }
        let implicit = rows.iter().any(|row| row.kind == K::ReserveItem);
        if implicit
            && !rows
                .iter()
                .any(|row| matches!(row.kind, K::QuantifiedFormula(_)))
        {
            return Err(invalid());
        }
        let mut headers = BTreeSet::new();
        for owner in rows
            .iter()
            .filter(|row| matches!(row.kind, K::TheoremItem | K::LemmaItem))
        {
            if let Some(header) = children(owner).get(3)
                && header.kind == K::FormulaExpression
            {
                headers.insert(header.site);
            }
        }
        let mut header_nodes = BTreeSet::new();
        for original in rows.iter() {
            if headers.contains(&original.site)
                || original
                    .parent
                    .is_some_and(|parent| header_nodes.contains(&parent))
            {
                header_nodes.insert(original.site);
            }
        }
        let mut effective_for = BTreeMap::new();
        let mut formula_sites = BTreeSet::new();
        for original in rows.iter().rev() {
            let parts = children(original);
            let child = match original.kind {
                K::FormulaExpression => parts.first(),
                K::ParenthesizedFormula => parts.get(1),
                _ => None,
            };
            effective_for.insert(
                original.site,
                if let Some(child) = child {
                    *effective_for.get(&child.site).ok_or_else(invalid)?
                } else {
                    original.site
                },
            );
            if matches!(
                original.kind,
                K::BuiltinPredicateApplication
                    | K::QuantifiedFormula(
                        SurfaceQuantifierKind::Universal | SurfaceQuantifierKind::Existential
                    )
                    | K::PrefixFormula(SurfaceFormulaPrefixOperator::Not)
            ) || matches!(original.kind, K::BinaryFormula(operator) if !operator.repeated)
            {
                formula_sites.insert(original.site);
            }
        }
        let headers = headers
            .into_iter()
            .map(|header| effective_for.get(&header).copied().ok_or_else(invalid))
            .collect::<Result<BTreeSet<_>, _>>()?;
        let mut reachable = BTreeSet::new();
        let mut parents = BTreeMap::new();
        let mut pending = vec![root];
        while let Some(id) = pending.pop() {
            if !reachable.insert(id) {
                continue;
            }
            let current = row(id)?;
            let node = typed
                .nodes()
                .node(site(current).node())
                .ok_or_else(invalid)?;
            for child in &node.children {
                let child = resolved(*child)?;
                if id != root && parents.insert(child, id).is_some() {
                    return Err(invalid());
                }
                pending.push(child);
            }
        }
        let mut expected = vec![(root, None, 0)];
        let mut visited = BTreeSet::new();
        for (index, current) in rows.iter().enumerate() {
            if expected.pop() != Some((current.site, current.parent, current.child_ordinal))
                || !visited.insert(current.site)
                || current.preorder_ordinal != index
                || current.range.source_id != typed.source_id()
                || current.range.start > current.range.end
                || current.recovery != NodeRecoveryState::Normal
                || (current.kind == K::Root) != (current.site == root)
            {
                return Err(invalid());
            }
            let node = typed
                .nodes()
                .node(site(current).node())
                .ok_or_else(invalid)?;
            let kind = match current.kind {
                K::TermReference => "source.term.variable-reference".to_owned(),
                K::BuiltinPredicateApplication => "source.formula.atomic.equality".to_owned(),
                K::ParenthesizedFormula
                    if row(*effective_for.get(&current.site).ok_or_else(invalid)?)?.kind
                        == K::BuiltinPredicateApplication =>
                {
                    "source.formula.atomic.parenthesized".to_owned()
                }
                _ => format!("{:?}", current.kind),
            };
            if node.resolved_node != Some(current.site)
                || node.anchor != SourceAnchor::Range(current.range)
                || node.recovery != NodeRecoveryState::Normal
                || node.kind.as_str() != kind
            {
                return Err(invalid());
            }
            let mut end = current.range.start;
            let mut child_sites = BTreeSet::new();
            for (ordinal, child) in node.children.iter().enumerate() {
                let child = row(resolved(*child)?)?;
                if child.site.index() >= current.site.index()
                    || !child_sites.insert(child.site)
                    || child.range.start < current.range.start
                    || child.range.end > current.range.end
                    || (current.site != root && child.range.start < end)
                {
                    return Err(invalid());
                }
                end = child.range.end;
                if current.site == root && parents.contains_key(&child.site) {
                    if !matches!(child.kind, K::Token(_)) {
                        return Err(invalid());
                    }
                    continue;
                }
                if child.parent != Some(current.site) || child.child_ordinal != ordinal {
                    return Err(invalid());
                }
            }
            for (ordinal, child) in node.children.iter().enumerate().rev() {
                let child = resolved(*child)?;
                if current.site != root || !parents.contains_key(&child) {
                    expected.push((child, Some(current.site), ordinal));
                }
            }
        }
        if !expected.is_empty() || visited != reachable || visited.len() != typed.nodes().len() {
            return Err(invalid());
        }
        let mut tokens = rows
            .iter()
            .filter(|row| matches!(row.kind, K::Token(_)))
            .collect::<Vec<_>>();
        tokens.sort_by_key(|row| (row.range.start, row.range.end, row.site));
        if tokens
            .windows(2)
            .any(|pair| pair[0].range.end > pair[1].range.start)
        {
            return Err(invalid());
        }
        for current in rows.iter() {
            let spelling = tokens
                .iter()
                .filter(|token| {
                    token.range.start >= current.range.start && token.range.end <= current.range.end
                })
                .map(|row| match &row.kind {
                    K::Token(token) => token.text.as_ref(),
                    _ => unreachable!(),
                })
                .collect::<Vec<_>>()
                .join(" ");
            if current.spelling != spelling {
                return Err(invalid());
            }
            let parts = children(current)
                .iter()
                .map(|row| match &row.kind {
                    K::Token(token)
                        if token.kind == SurfaceTokenKind::Identifier
                            && mizar_lexer::is_identifier(&token.text) =>
                    {
                        "identifier".to_owned()
                    }
                    K::Token(token) => token.text.to_string(),
                    kind => format!("{kind:?}"),
                })
                .collect::<Vec<_>>();
            let parts = parts.iter().map(String::as_str).collect::<Vec<_>>();
            let separated = |parts: &[&str], name| {
                !parts.is_empty()
                    && parts.len() % 2 == 1
                    && parts
                        .iter()
                        .enumerate()
                        .all(|(i, part)| *part == if i % 2 == 0 { name } else { "," })
            };
            let valid = match (&current.kind, parts.as_slice()) {
                (K::Token(token), []) => {
                    token.text.len() == current.range.end - current.range.start
                        && current.range.start < current.range.end
                        && match token.kind {
                            SurfaceTokenKind::Identifier => mizar_lexer::is_identifier(&token.text),
                            SurfaceTokenKind::ReservedWord => {
                                [
                                    "theorem", "lemma", "for", "be", "being", "set", "object",
                                    "holds", "proof", "let", "thus", "end", "by",
                                ]
                                .contains(&token.text.as_ref())
                                    || (implicit && token.text.as_ref() == "reserve")
                                    || (header_nodes.contains(&current.site)
                                        && ["ex", "st", "or", "implies", "iff", "not"]
                                            .contains(&token.text.as_ref()))
                            }
                            SurfaceTokenKind::ReservedSymbol => {
                                [":", ";", ",", "="].contains(&token.text.as_ref())
                                    || (header_nodes.contains(&current.site)
                                        && ["&", "(", ")"].contains(&token.text.as_ref()))
                            }
                            _ => false,
                        }
                }
                (K::Root, _) => children(current)
                    .iter()
                    .filter(|row| !matches!(row.kind, K::Token(_)))
                    .map(|row| &row.kind)
                    .eq([&K::CompilationUnit]),
                (K::CompilationUnit, ["ItemList"]) => true,
                (K::ItemList, owners) => {
                    !owners.is_empty()
                        && owners.iter().all(|kind| {
                            matches!(*kind, "TheoremItem" | "LemmaItem")
                                || (implicit && *kind == "ReserveItem")
                        })
                }
                (
                    K::TheoremItem,
                    [
                        "theorem",
                        "identifier",
                        ":",
                        "FormulaExpression",
                        "ProofBlock",
                        ";",
                    ],
                )
                | (
                    K::LemmaItem,
                    [
                        "lemma",
                        "identifier",
                        ":",
                        "FormulaExpression",
                        "ProofBlock",
                        ";",
                    ],
                )
                | (K::TypeExpression, ["TypeHead"])
                | (K::TypeHead, ["set" | "object"])
                | (K::TermExpression, ["TermReference"])
                | (K::TermReference, ["identifier"])
                | (K::Proposition, ["FormulaExpression"])
                | (K::ConclusionStatement, ["thus", "Proposition", ";"])
                | (K::ConclusionStatement, ["thus", "Proposition", "JustificationClause", ";"])
                | (K::JustificationClause, ["by", "ReferenceList"])
                | (K::ReferenceList, ["Reference"])
                | (K::Reference, ["identifier"])
                | (K::BuiltinPredicateApplication, ["TermExpression", "=", "TermExpression"]) => {
                    true
                }
                (K::ReserveItem, ["reserve", "ReserveSegment", ";"]) if implicit => true,
                (K::ReserveSegment, [names @ .., "for", "TypeExpression"]) if implicit => {
                    separated(names, "identifier")
                }
                (K::QuantifierVariableSegment | K::QualifiedVariableSegment, names)
                    if implicit && separated(names, "identifier") =>
                {
                    true
                }
                (K::ProofBlock, ["proof", statements @ .., "end"]) => {
                    statements.contains(&"LetStatement")
                        && statements.contains(&"ConclusionStatement")
                        && statements
                            .iter()
                            .all(|kind| matches!(*kind, "LetStatement" | "ConclusionStatement"))
                }
                (K::LetStatement, ["let", segments @ .., ";"]) => {
                    separated(segments, "QualifiedVariableSegment")
                }
                (
                    K::QuantifierVariableSegment | K::QualifiedVariableSegment,
                    [names @ .., "be" | "being", "TypeExpression"],
                ) => separated(names, "identifier"),
                (
                    K::FormulaExpression,
                    [
                        "BuiltinPredicateApplication"
                        | "QuantifiedFormula(Universal)"
                        | "QuantifiedFormula(Existential)",
                    ],
                ) => true,
                (K::QuantifiedFormula(kind), _) if header_nodes.contains(&current.site) => {
                    let (segments, restricted) = match (kind, parts.as_slice()) {
                        (
                            SurfaceQuantifierKind::Universal,
                            ["for", segments @ .., "st", _, "holds", _],
                        )
                        | (
                            SurfaceQuantifierKind::Universal,
                            [
                                "for",
                                segments @ ..,
                                "st",
                                _,
                                "QuantifiedFormula(Universal)" | "QuantifiedFormula(Existential)",
                            ],
                        ) => (segments, true),
                        (SurfaceQuantifierKind::Universal, ["for", segments @ .., "holds", _])
                        | (
                            SurfaceQuantifierKind::Universal,
                            [
                                "for",
                                segments @ ..,
                                "QuantifiedFormula(Universal)" | "QuantifiedFormula(Existential)",
                            ],
                        )
                        | (SurfaceQuantifierKind::Existential, ["ex", segments @ .., "st", _]) => {
                            (segments, false)
                        }
                        _ => return Err(invalid()),
                    };
                    let children = children(current);
                    separated(segments, "QuantifierVariableSegment")
                        && (!restricted
                            || effective_for
                                .get(&children[segments.len() + 2].site)
                                .is_some_and(|site| formula_sites.contains(site)))
                        && children.last().is_some_and(|body| {
                            effective_for
                                .get(&body.site)
                                .is_some_and(|site| formula_sites.contains(site))
                        })
                }
                (K::FormulaExpression, [_])
                | (K::ParenthesizedFormula, ["(", "FormulaExpression", ")"])
                | (K::PrefixFormula(SurfaceFormulaPrefixOperator::Not), ["not", _])
                    if header_nodes.contains(&current.site) =>
                {
                    let parts = children(current);
                    let child = parts[usize::from(current.kind != K::FormulaExpression)];
                    formula_sites.contains(effective_for.get(&child.site).ok_or_else(invalid)?)
                }
                (K::BinaryFormula(operator), [_, token, _])
                    if header_nodes.contains(&current.site) =>
                {
                    let parts = children(current);
                    !operator.repeated
                        && *token
                            == match operator.connective {
                                SurfaceFormulaConnective::And => "&",
                                SurfaceFormulaConnective::Or => "or",
                                SurfaceFormulaConnective::Implies => "implies",
                                SurfaceFormulaConnective::Iff => "iff",
                            }
                        && [0, 2].into_iter().all(|operand| {
                            effective_for
                                .get(&parts[operand].site)
                                .is_some_and(|site| formula_sites.contains(site))
                        })
                }
                _ => false,
            };
            if !valid {
                return Err(invalid());
            }
        }
        // Resolver scope boundaries share a collision set per incoming scope.
        let mut scopes = BTreeMap::new();
        let mut components: BTreeMap<LocalTermScope, BTreeSet<u32>> = BTreeMap::new();
        let mut boundaries = Vec::new();
        for current in rows.iter() {
            let mut scope = current
                .parent
                .map(|id| scopes.get(&id).cloned().ok_or_else(invalid))
                .transpose()?
                .unwrap_or_else(|| LocalTermScope::new(vec![]));
            if matches!(current.kind, K::QuantifiedFormula(_) | K::ProofBlock) {
                let used = components.entry(scope.clone()).or_default();
                let mut component = u32::try_from(current.child_ordinal).map_err(|_| invalid())?;
                if !used.insert(component) {
                    component = used
                        .last()
                        .and_then(|last| last.checked_add(1))
                        .ok_or_else(invalid)?;
                    used.insert(component);
                }
                let mut path = scope.path().to_vec();
                path.push(component);
                scope = LocalTermScope::new(path);
            }
            if matches!(
                current.kind,
                K::Root | K::QuantifiedFormula(_) | K::ProofBlock
            ) {
                boundaries.push((scope.clone(), current));
            }
            scopes.insert(current.site, scope);
        }
        boundaries.sort_by(|(left, _), (right, _)| {
            (left.path().len(), left.path()).cmp(&(right.path().len(), right.path()))
        });
        if env.contexts().len() != boundaries.len() {
            return Err(invalid());
        }
        let mut context_for = BTreeMap::new();
        for (((id, binding), (scope, original)), (local_id, local)) in env
            .contexts()
            .iter()
            .zip(&boundaries)
            .zip(typed.contexts().iter())
        {
            let link = context.context_links().get(id).ok_or_else(invalid)?;
            let (owner, layer, parent_scope) = match original.kind {
                K::Root => (
                    BindingContextOwner::Module,
                    BindingContextLayer::Module,
                    None,
                ),
                K::ProofBlock => (
                    BindingContextOwner::SourceStatement {
                        source_range: original.range,
                    },
                    BindingContextLayer::Proof,
                    original.parent.and_then(|id| scopes.get(&id)),
                ),
                _ => (
                    BindingContextOwner::SourceFormula {
                        source_range: original.range,
                    },
                    BindingContextLayer::Expression,
                    original.parent.and_then(|id| scopes.get(&id)),
                ),
            };
            let parent = parent_scope
                .map(|scope| {
                    boundaries
                        .iter()
                        .position(|(other, _)| other == scope)
                        .map(BindingContextId::new)
                        .ok_or_else(invalid)
                })
                .transpose()?;
            if link.binding_context != id
                || link.local_context != local_id
                || binding.owner != owner
                || binding.layer != layer
                || binding.parent != parent
                || binding.lexical_scope.as_ref() != parent.map(|_| scope)
                || binding.recovery != BindingContextRecovery::Normal
                || local.owner != site(original)
                || typed
                    .nodes()
                    .node(site(original).node())
                    .and_then(|node| node.links.context)
                    != Some(link.local_context)
            {
                return Err(invalid());
            }
            let own = env
                .bindings()
                .iter()
                .filter_map(|(binding, entry)| (entry.owner_context == id).then_some(binding))
                .collect::<Vec<_>>();
            let mut visible = own.clone();
            if let Some(parent) = parent {
                visible.extend_from_slice(
                    &env.contexts()
                        .get(parent)
                        .ok_or_else(invalid)?
                        .visible_bindings,
                );
            }
            visible.sort();
            visible.dedup();
            let own_sites = context
                .declarations()
                .iter()
                .filter(|(_, declaration)| declaration.binding_context == id)
                .map(|(_, declaration)| BindingTypeRef::Site(declaration.site.clone()))
                .collect::<Vec<_>>();
            if binding.bindings != own
                || binding.visible_bindings != visible
                || local.bindings != own_sites
                || local.recovery != ContextRecoveryState::Normal
                || !local.visible_facts.is_empty()
                || !local.introduced_assumptions.is_empty()
            {
                return Err(invalid());
            }
            context_for.insert(scope.clone(), id);
        }
        let binding_context = |original: &SourceNode| {
            scopes
                .get(&original.site)
                .and_then(|scope| context_for.get(scope))
                .copied()
                .ok_or_else(invalid)
        };
        for original in rows.iter() {
            let link = context
                .context_links()
                .get(binding_context(original)?)
                .ok_or_else(invalid)?;
            if typed
                .nodes()
                .node(site(original).node())
                .and_then(|node| node.links.context)
                != Some(link.local_context)
            {
                return Err(invalid());
            }
        }
        let mut owners = rows
            .iter()
            .filter(|row| matches!(row.kind, K::TheoremItem | K::LemmaItem))
            .collect::<Vec<_>>();
        owners.sort_by_key(|row| (row.range.start, row.range.end, row.site));
        let mut items = rows
            .iter()
            .filter(|row| matches!(row.kind, K::ReserveItem | K::TheoremItem | K::LemmaItem))
            .collect::<Vec<_>>();
        items.sort_by_key(|row| (row.range.start, row.range.end, row.site));
        if items.len() != context.items().len() || owners.is_empty() {
            return Err(invalid());
        }
        for ((ordinal, original), (id, item)) in
            items.iter().enumerate().zip(context.items().iter())
        {
            let parts = children(original);
            let header = if original.kind == K::ReserveItem {
                original
            } else {
                row(*effective_for.get(&parts[3].site).ok_or_else(invalid)?)?
            };
            if !(original.kind == K::ReserveItem
                || matches!(
                    header.kind,
                    K::QuantifiedFormula(
                        SurfaceQuantifierKind::Universal | SurfaceQuantifierKind::Existential
                    ) | K::PrefixFormula(SurfaceFormulaPrefixOperator::Not)
                )
                || matches!(header.kind, K::BinaryFormula(operator) if !operator.repeated))
                || item.site != site(original)
                || item.source_range != original.range
                || id.index() != ordinal
                || item.shell_ordinal != ordinal
                || item.shell.index() != ordinal
                || item.parent.is_some()
                || item.local_scope.is_some()
                || item.visibility != SourceItemVisibility::Unspecified
                || item.recovery != SourceItemRecovery::Normal
                || item.binding_context != binding_context(original)?
                || item.role
                    != if original.kind == K::ReserveItem {
                        SourceItemRole::Reserve
                    } else if original.kind == K::TheoremItem {
                        SourceItemRole::Theorem
                    } else {
                        SourceItemRole::Lemma
                    }
                || item.predecessor
                    != ordinal
                        .checked_sub(1)
                        .map(crate::source_context::SourceItemId::new)
            {
                return Err(invalid());
            }
        }
        let mut declarations = rows.iter().filter(|original| {
            matches!(&original.kind, K::Token(token) if token.kind == SurfaceTokenKind::Identifier)
                && original.parent.and_then(|id| by_site.get(&id)).is_some_and(|parent| matches!(parent.kind, K::ReserveSegment | K::QuantifierVariableSegment | K::QualifiedVariableSegment))
        }).collect::<Vec<_>>();
        declarations.sort_by_key(|row| (row.range.start, row.range.end, row.site));
        if declarations.len() != context.declarations().len()
            || declarations.len() != env.bindings().len()
        {
            return Err(invalid());
        }
        let mut hint_names = BTreeSet::new();
        let mut declaration_for = BTreeMap::new();
        for (((ordinal, original), (id, declaration)), (binding_id, binding)) in declarations
            .iter()
            .enumerate()
            .zip(context.declarations().iter())
            .zip(env.bindings().iter())
        {
            let segment = row(original.parent.ok_or_else(invalid)?)?;
            let last = *children(segment).last().ok_or_else(invalid)?;
            let default = last.kind != K::TypeExpression;
            let written = if default {
                let mut hints = declarations.iter().filter(|hint| {
                    hint.spelling == original.spelling
                        && hint.range.end < original.range.start
                        && hint
                            .parent
                            .and_then(|id| by_site.get(&id))
                            .is_some_and(|row| row.kind == K::ReserveSegment)
                });
                let hint = hints.next().ok_or_else(invalid)?;
                if hints.next().is_some()
                    || !matches!(
                        segment.kind,
                        K::QuantifierVariableSegment | K::QualifiedVariableSegment
                    )
                {
                    return Err(invalid());
                }
                *children(row(hint.parent.ok_or_else(invalid)?)?)
                    .last()
                    .ok_or_else(invalid)?
            } else {
                last
            };
            let scope = scopes.get(&original.site).ok_or_else(invalid)?;
            let (kind, role) = if segment.kind == K::ReserveSegment {
                if !hint_names.insert(original.spelling.as_str()) {
                    return Err(invalid());
                }
                (
                    BindingKind::ReservedVariable,
                    SourceBindingSiteRole::ReserveDefault,
                )
            } else if segment.kind == K::QuantifierVariableSegment {
                (
                    BindingKind::QuantifierBinder,
                    SourceBindingSiteRole::QuantifierBinder,
                )
            } else {
                (BindingKind::LetBinding, SourceBindingSiteRole::ProofLet)
            };
            let item = items
                .iter()
                .position(|owner| {
                    owner.range.start <= original.range.start
                        && original.range.end <= owner.range.end
                })
                .ok_or_else(invalid)?;
            let shadowed = declarations
                .iter()
                .filter(|prior| {
                    prior.range.end <= original.range.start
                        && prior.spelling == original.spelling
                        && scopes.get(&prior.site).is_some_and(|parent| {
                            parent != scope && scope.path().starts_with(parent.path())
                        })
                })
                .max_by_key(|prior| scopes.get(&prior.site).map(|scope| scope.path().len()))
                .and_then(|prior| {
                    context
                        .declarations()
                        .iter()
                        .find(|(_, row)| row.site == site(prior))
                })
                .map(|(_, row)| row.binding);
            let expected_identity = if kind == BindingKind::ReservedVariable {
                BinderIdentity::ReservedVariable {
                    spelling: original.spelling.clone(),
                    declaration_range: original.range,
                }
            } else {
                BinderIdentity::ResolverLocal {
                    scope: scope.clone(),
                    ordinal,
                    declaration_range: original.range,
                }
            };
            if id.index() != ordinal
                || declaration.binding != binding_id
                || declaration.site != site(original)
                || declaration.declaration_range != original.range
                || declaration.written_type_range != written.range
                || declaration.spelling != original.spelling
                || declaration.source_ordinal != ordinal
                || declaration.role != role
                || declaration.shadowed_binding != shadowed
                || declaration.binding_context != binding_context(original)?
                || declaration.item.index() != item
                || declaration.predecessor
                    != ordinal
                        .checked_sub(1)
                        .map(crate::source_context::SourceDeclarationId::new)
                || binding.identity != expected_identity
                || binding.kind != kind
                || binding.spelling != original.spelling
                || binding.declaration_range != original.range
                || binding.owner_context != declaration.binding_context
                || binding.visible_after_ordinal != ordinal
                || binding.type_site
                    != if kind == BindingKind::ReservedVariable || default {
                        BindingTypeSite::Source(written.range)
                    } else {
                        BindingTypeSite::Missing
                    }
                || binding.status != BindingStatus::Active
                || !binding.captured.identities().is_empty()
                || !binding.diagnostics.is_empty()
                || binding.recovery != BindingRecoveryState::Normal
                || declaration_for.insert(original.site, declaration).is_some()
            {
                return Err(invalid());
            }
        }
        // Bound uses select actual local winners; declaration and use clocks are independent inventories.
        let mut original_terms = rows
            .iter()
            .filter(|row| row.kind == K::TermReference)
            .collect::<Vec<_>>();
        original_terms.sort_by_key(|row| (row.range.start, row.range.end, row.site));
        if original_terms.len() != primary.terms().len()
            || original_terms.len() != primary.references().len()
        {
            return Err(invalid());
        }
        let mut term_for = BTreeMap::new();
        let mut type_owners = BTreeSet::new();
        for (((ordinal, original), (id, term)), (reference_id, reference)) in original_terms
            .iter()
            .enumerate()
            .zip(primary.terms().iter())
            .zip(primary.references().iter())
        {
            let scope = scopes.get(&original.site).ok_or_else(invalid)?;
            let winner = declarations
                .iter()
                .filter(|declaration| {
                    declaration.spelling == original.spelling
                        && declaration.range.end <= original.range.start
                        && scopes
                            .get(&declaration.site)
                            .is_some_and(|local| scope.path().starts_with(local.path()))
                })
                .max_by_key(|declaration| {
                    (
                        scopes
                            .get(&declaration.site)
                            .map(|scope| scope.path().len()),
                        declaration.range.start,
                    )
                })
                .ok_or_else(invalid)?;
            let declaration = declaration_for.get(&winner.site).ok_or_else(invalid)?;
            let (_, application) = types
                .applications()
                .iter()
                .find(|(_, application)| application.binding() == declaration.binding)
                .ok_or_else(invalid)?;
            let written = types
                .expressions()
                .get(application.root())
                .ok_or_else(invalid)?;
            let type_owner = TypedSiteRef::Role {
                node: written.site().node(),
                role: crate::typed_ast::TypeRole::new(format!("theorem.equality.use:{ordinal}")),
            };
            let type_entry = typed
                .types()
                .iter()
                .find(|(_, entry)| entry.owner == type_owner)
                .map(|(_, entry)| entry)
                .ok_or_else(invalid)?;
            type_owners.insert(type_owner);
            type_owners.insert(term.site().clone());
            let node = typed
                .nodes()
                .node(site(original).node())
                .ok_or_else(invalid)?;
            let entry = typed
                .types()
                .get(node.links.type_entry.ok_or_else(invalid)?)
                .ok_or_else(invalid)?;
            if term.site() != &site(original)
                || reference.term() != id
                || term.source_range() != original.range
                || term.spelling() != original.spelling
                || term.source_ordinal() != ordinal
                || term.context() != binding_context(original)?
                || term.parent().is_some()
                || term.kind() != SourcePrimaryTermKind::VariableReference
                || term.role() != SourcePrimaryTermRole::Value
                || term.recovery() != SourcePrimaryTermRecovery::Normal
                || reference.role() != SourcePrimaryTermReferenceRole::Variable
                || reference.binding() != declaration.binding
                || reference.use_ordinal() != ordinal
                || reference.lexical_scope() != Some(scope)
                || node.typing != TypingState::Successful
                || entry.owner != term.site().clone()
                || entry.status != TypeStatus::Known
                || !matches!(entry.actual, TypeEntryActual::Known(_))
                || entry.actual != type_entry.actual
            {
                return Err(invalid());
            }
            term_for.insert(original.site, (id, reference_id, reference.binding()));
        }
        for (_, entry) in typed.types().iter() {
            if !type_owners.remove(&entry.owner)
                || entry.status != TypeStatus::Known
                || entry.expected.is_some()
                || !matches!(entry.actual, TypeEntryActual::Known(_))
            {
                return Err(invalid());
            }
        }
        if !type_owners.is_empty() {
            return Err(invalid());
        }
        let mut original_atoms = rows
            .iter()
            .filter(|row| row.kind == K::BuiltinPredicateApplication)
            .collect::<Vec<_>>();
        original_atoms.sort_by_key(|row| (row.range.start, row.range.end, row.site));
        if original_atoms.len() != atomic.formulas().len()
            || atomic.edges().len() != 2 * original_atoms.len()
        {
            return Err(invalid());
        }
        let mut atom_for = BTreeMap::new();
        let mut wrapper_index = 0;
        for (ordinal, original) in original_atoms.iter().enumerate() {
            let mut matching = atomic
                .formulas()
                .iter()
                .filter(|(_, atom)| atom.site() == &site(original));
            let (id, atom) = matching.next().ok_or_else(invalid)?;
            if matching.next().is_some()
                || atom.kind() != SourceAtomicFormulaKind::Equality
                || atom.source_range() != original.range
                || atom.source_ordinal() != ordinal
                || atom.spelling() != original.spelling
                || atom.context() != binding_context(original)?
                || atom.recovery() != SourceAtomicFormulaRecovery::Normal
                || typed
                    .nodes()
                    .node(site(original).node())
                    .is_none_or(|node| node.typing != TypingState::Successful)
            {
                return Err(invalid());
            }
            let parts = children(original);
            for (operand, role) in [
                (0, SourceAtomicEdgeRole::BuiltinLeftOperand),
                (2, SourceAtomicEdgeRole::BuiltinRightOperand),
            ] {
                let term = *children(parts[operand]).first().ok_or_else(invalid)?;
                let target = term_for.get(&term.site).ok_or_else(invalid)?.0;
                let mut edges = atomic
                    .edges()
                    .iter()
                    .filter(|(_, edge)| edge.formula() == id && edge.ordinal() == operand / 2);
                let (_, edge) = edges.next().ok_or_else(invalid)?;
                if edges.next().is_some()
                    || edge.role() != role
                    || edge.target() != SourceAtomicTermTarget::Primary(target)
                {
                    return Err(invalid());
                }
            }
            let mut cursor = *original;
            let mut wrappers = Vec::new();
            while let Some(parent) = cursor.parent {
                let parent = row(parent)?;
                match parent.kind {
                    K::FormulaExpression => {}
                    K::ParenthesizedFormula => wrappers.push(parent),
                    _ => break,
                }
                cursor = parent;
            }
            for (ordinal, original) in wrappers.into_iter().rev().enumerate() {
                let wrapper = atomic
                    .wrappers()
                    .get(SourceAtomicWrapperId::new(wrapper_index))
                    .ok_or_else(invalid)?;
                if wrapper.formula() != id
                    || wrapper.ordinal() != ordinal
                    || wrapper.site() != &site(original)
                    || wrapper.source_range() != original.range
                    || wrapper.context() != binding_context(original)?
                    || wrapper.recovery() != SourceAtomicFormulaRecovery::Normal
                    || wrapper.spelling() != original.spelling
                {
                    return Err(invalid());
                }
                wrapper_index += 1;
            }
            atom_for.insert(original.site, id);
        }
        if wrapper_index != atomic.wrappers().len() {
            return Err(invalid());
        }
        let mut input = SourceCompositeFormulaHandoffInput {
            source_id: typed.source_id(),
            module_id: typed.module_id().clone(),
            formulas: vec![],
            wrappers: vec![],
            roots: vec![],
            binders: vec![],
            type_sites: vec![],
            edges: vec![],
            requests: vec![],
        };
        let mut composition = SourceFormulaCompositionHandoffInput {
            source_id: typed.source_id(),
            module_id: typed.module_id().clone(),
            atomic_edges: vec![],
            bound_uses: vec![],
        };
        let original_formulas = rows
            .iter()
            .filter(|row| formula_sites.contains(&row.site) && !atom_for.contains_key(&row.site))
            .collect::<Vec<_>>();
        let formula_for = original_formulas
            .iter()
            .enumerate()
            .map(|(index, row)| (row.site, SourceCompositeFormulaId::new(index)))
            .collect::<BTreeMap<_, _>>();
        let mut binder_for = BTreeMap::new();
        let mut edge_for = BTreeMap::new();
        for original in &original_formulas {
            let formula = *formula_for.get(&original.site).ok_or_else(invalid)?;
            let body_context = binding_context(original)?;
            let parts = children(original);
            let (kind, spelling, request_kind) = match original.kind {
                K::QuantifiedFormula(kind) => (
                    match kind {
                        SurfaceQuantifierKind::Universal => SourceCompositeFormulaKind::Universal,
                        SurfaceQuantifierKind::Existential => SourceCompositeFormulaKind::Existential,
                    },
                    parts.iter().filter(|row| matches!(&row.kind, K::Token(token) if matches!(token.text.as_ref(), "for" | "ex" | "st" | "holds")))
                        .map(|row| row.spelling.as_str()).collect::<Vec<_>>().join(" "),
                    SourceFormulaRequestKind::QuantifierSemantics,
                ),
                K::PrefixFormula(SurfaceFormulaPrefixOperator::Not) => (
                    SourceCompositeFormulaKind::Negation, parts[0].spelling.clone(),
                    SourceFormulaRequestKind::NegationSemantics,
                ),
                K::BinaryFormula(operator) => (
                    match operator.connective {
                        SurfaceFormulaConnective::And => SourceCompositeFormulaKind::Conjunction,
                        SurfaceFormulaConnective::Or => SourceCompositeFormulaKind::Disjunction,
                        SurfaceFormulaConnective::Implies => SourceCompositeFormulaKind::Implication,
                        SurfaceFormulaConnective::Iff => SourceCompositeFormulaKind::Biconditional,
                    }, parts[1].spelling.clone(), SourceFormulaRequestKind::ConnectiveSemantics,
                ),
                _ => return Err(invalid()),
            };
            let incoming = if matches!(
                kind,
                SourceCompositeFormulaKind::Universal | SourceCompositeFormulaKind::Existential
            ) {
                env.contexts()
                    .get(body_context)
                    .and_then(|context| context.parent)
                    .ok_or_else(invalid)?
            } else {
                body_context
            };
            input.formulas.push(SourceCompositeFormulaInput {
                site: site(original),
                source_range: original.range,
                source_ordinal: formula.index(),
                context: incoming,
                recovery: SourceCompositeFormulaRecovery::Normal,
                spelling: spelling.clone(),
                kind,
            });
            if headers.contains(&original.site) {
                input.roots.push(SourceFormulaRootInput {
                    formula,
                    ordinal: input.roots.len(),
                    ownership: SourceFormulaRootOwnership::UnassignedStatement,
                });
            }
            input.requests.push(SourceFormulaRequestInput {
                formula,
                ordinal: 0,
                kind: request_kind,
                binder: None,
                type_site: None,
            });
            let mut ordinal = 0;
            for segment in parts
                .iter()
                .filter(|row| row.kind == K::QuantifierVariableSegment)
            {
                let segment_parts = children(segment);
                let explicit = segment_parts
                    .last()
                    .is_some_and(|row| row.kind == K::TypeExpression);
                let descriptor = segment_parts[..segment_parts.len() - usize::from(explicit)]
                    .iter()
                    .map(|row| row.spelling.as_str())
                    .collect::<Vec<_>>()
                    .join(" ");
                for name in segment_parts.iter().filter(|row| matches!(&row.kind, K::Token(token) if token.kind == SurfaceTokenKind::Identifier)) {
                    let declaration = declaration_for.get(&name.site).ok_or_else(invalid)?;
                    let written = rows.iter().find(|row| row.kind == K::TypeExpression && row.range == declaration.written_type_range).ok_or_else(invalid)?;
                    let head = *children(written).first().ok_or_else(invalid)?;
                    let (_, application) = types.applications().iter()
                        .find(|(_, row)| row.binding() == declaration.binding).ok_or_else(invalid)?;
                    let written_type = types.expressions().get(application.root()).ok_or_else(invalid)?;
                    if written_type.site() != &site(written) || written_type.head_site() != &site(head) {
                        return Err(invalid());
                    }
                    let primitive = match (written_type.head(), head.spelling.as_str()) {
                        (SourceTypeHead::BuiltinSet, "set") => SourceBinderTypeHead::BuiltinSet,
                        (SourceTypeHead::BuiltinObject, "object") => SourceBinderTypeHead::BuiltinObject,
                        _ => return Err(invalid()),
                    };
                    let binder = SourceQuantifierBinderId::new(input.binders.len());
                    let type_site = SourceBinderTypeSiteId::new(input.type_sites.len());
                    input.binders.push(SourceQuantifierBinderInput { formula, ordinal, segment_site: site(segment), segment_range: segment.range, segment_spelling: descriptor.clone(),
                        identifier_site: site(name), identifier_range: name.range, identifier_spelling: name.spelling.clone(),
                        local: LocalTermBinding::new(&name.spelling, scopes.get(&name.site).cloned().ok_or_else(invalid)?, name.range, declaration.source_ordinal),
                        binding: declaration.binding, body_context, type_site, recovery: SourceCompositeFormulaRecovery::Normal });
                    input.type_sites.push(SourceBinderTypeSiteInput { binder, site: site(written), source_range: written.range, spelling: written.spelling.clone(), head_site: site(head), head_range: head.range,
                        head_spelling: head.spelling.clone(), context: if explicit { incoming } else { binding_context(written)? }, recovery: SourceCompositeFormulaRecovery::Normal, head: primitive });
                    input.requests.push(SourceFormulaRequestInput { formula, ordinal: 1 + ordinal, kind: SourceFormulaRequestKind::BinderType, binder: Some(binder), type_site: Some(type_site) });
                    binder_for.insert(declaration.binding, binder); ordinal += 1;
                }
            }
            let mut cursor = *original;
            let mut wrappers = Vec::new();
            let mut wrapper_spelling = spelling;
            while let Some(parent) = cursor.parent {
                let parent = row(parent)?;
                match parent.kind {
                    K::FormulaExpression => {}
                    K::ParenthesizedFormula => {
                        if binding_context(parent)? != incoming {
                            return Err(invalid());
                        }
                        wrapper_spelling = format!("( {wrapper_spelling} )");
                        wrappers.push((parent, wrapper_spelling.clone()));
                    }
                    _ => break,
                }
                cursor = parent;
            }
            for (ordinal, (wrapper, spelling)) in wrappers.into_iter().rev().enumerate() {
                input.wrappers.push(SourceFormulaWrapperInput {
                    formula,
                    ordinal,
                    site: site(wrapper),
                    source_range: wrapper.range,
                    context: incoming,
                    recovery: SourceCompositeFormulaRecovery::Normal,
                    spelling,
                });
            }
            let operands = match kind {
                SourceCompositeFormulaKind::Universal => {
                    let mut operands = Vec::new();
                    if let Some(restriction) = parts.iter().position(
                        |row| matches!(&row.kind, K::Token(token) if token.text.as_ref() == "st"),
                    ) {
                        operands.push((
                            restriction + 1,
                            SourceFormulaEdgeRole::UniversalRestriction,
                            SourceFormulaAtomicEdgeRole::UniversalRestriction,
                        ));
                    }
                    operands.push((
                        parts.len() - 1,
                        SourceFormulaEdgeRole::UniversalBody,
                        SourceFormulaAtomicEdgeRole::UniversalBody,
                    ));
                    operands
                }
                SourceCompositeFormulaKind::Existential => vec![(
                    parts.len() - 1,
                    SourceFormulaEdgeRole::ExistentialBody,
                    SourceFormulaAtomicEdgeRole::ExistentialBody,
                )],
                SourceCompositeFormulaKind::Negation => vec![(
                    1,
                    SourceFormulaEdgeRole::NegatedFormula,
                    SourceFormulaAtomicEdgeRole::NegatedFormula,
                )],
                SourceCompositeFormulaKind::Conjunction => vec![
                    (
                        0,
                        SourceFormulaEdgeRole::ConjunctionLeft,
                        SourceFormulaAtomicEdgeRole::ConjunctionLeft,
                    ),
                    (
                        2,
                        SourceFormulaEdgeRole::ConjunctionRight,
                        SourceFormulaAtomicEdgeRole::ConjunctionRight,
                    ),
                ],
                SourceCompositeFormulaKind::Disjunction => vec![
                    (
                        0,
                        SourceFormulaEdgeRole::DisjunctionLeft,
                        SourceFormulaAtomicEdgeRole::DisjunctionLeft,
                    ),
                    (
                        2,
                        SourceFormulaEdgeRole::DisjunctionRight,
                        SourceFormulaAtomicEdgeRole::DisjunctionRight,
                    ),
                ],
                SourceCompositeFormulaKind::Implication => vec![
                    (
                        0,
                        SourceFormulaEdgeRole::ImplicationLeft,
                        SourceFormulaAtomicEdgeRole::ImplicationLeft,
                    ),
                    (
                        2,
                        SourceFormulaEdgeRole::ImplicationRight,
                        SourceFormulaAtomicEdgeRole::ImplicationRight,
                    ),
                ],
                SourceCompositeFormulaKind::Biconditional => vec![
                    (
                        0,
                        SourceFormulaEdgeRole::BiconditionalLeft,
                        SourceFormulaAtomicEdgeRole::BiconditionalLeft,
                    ),
                    (
                        2,
                        SourceFormulaEdgeRole::BiconditionalRight,
                        SourceFormulaAtomicEdgeRole::BiconditionalRight,
                    ),
                ],
                _ => return Err(invalid()),
            };
            for (ordinal, (operand, role, atomic_role)) in operands.into_iter().enumerate() {
                let child = row(*effective_for
                    .get(&parts[operand].site)
                    .ok_or_else(invalid)?)?;
                let context = binding_context(child)?;
                let incoming = if matches!(child.kind, K::QuantifiedFormula(_)) {
                    env.contexts()
                        .get(context)
                        .and_then(|context| context.parent)
                        .ok_or_else(invalid)?
                } else {
                    context
                };
                if incoming != body_context {
                    return Err(invalid());
                }
                if let Some(child) = formula_for.get(&child.site) {
                    input.edges.push(SourceFormulaEdgeInput {
                        parent: formula,
                        ordinal,
                        role,
                        child: *child,
                    });
                } else {
                    let child = *atom_for.get(&child.site).ok_or_else(invalid)?;
                    if edge_for
                        .insert(
                            child,
                            SourceFormulaAtomicEdgeId::new(composition.atomic_edges.len()),
                        )
                        .is_some()
                    {
                        return Err(invalid());
                    }
                    composition.atomic_edges.push(SourceFormulaAtomicEdgeInput {
                        formula,
                        ordinal,
                        role: atomic_role,
                        child,
                    });
                }
            }
        }
        if input.roots.len() != owners.len()
            || input.binders.len()
                != declarations
                    .iter()
                    .filter(|row| {
                        row.parent
                            .and_then(|id| by_site.get(&id))
                            .is_some_and(|row| row.kind == K::QuantifierVariableSegment)
                    })
                    .count()
        {
            return Err(invalid());
        }
        let mut use_ordinals = BTreeMap::new();
        for original in &original_terms {
            if header_nodes.contains(&original.site) {
                let expression = row(original.parent.ok_or_else(invalid)?)?;
                let atom = atom_for
                    .get(&expression.parent.ok_or_else(invalid)?)
                    .ok_or_else(invalid)?;
                let (term, reference, binding) =
                    *term_for.get(&original.site).ok_or_else(invalid)?;
                let binder = *binder_for.get(&binding).ok_or_else(invalid)?;
                let ordinal = use_ordinals.entry(binder).or_insert(0);
                composition.bound_uses.push(SourceQuantifierBoundUseInput {
                    binder,
                    ordinal: *ordinal,
                    body_edge: *edge_for.get(atom).ok_or_else(invalid)?,
                    term,
                    reference,
                });
                *ordinal += 1;
            }
        }
        let composite = SourceCompositeFormulaHandoff::from_original_input(input, env);
        let composition = SourceFormulaCompositionHandoff::from_original_input(
            composition,
            primary,
            atomic,
            &composite,
        );
        if let Some(statement) = typed.source_statement() {
            statement
                .validate_native_installation(typed, &composite, &composition)
                .map_err(|_| invalid())?;
        }
        Ok((composite, composition))
    }

    /// Checks the bounded dependent-return declaration and retains pending correctness requests.
    pub fn check_source_dependent_functor_types(
        source: &SurfaceResolvedArena,
        symbols: &SymbolEnv,
        typed: &crate::typed_ast::TypedArena,
    ) -> Result<
        (
            BindingEnv,
            TermFormulaInferenceOutput,
            InitialObligationTable,
        ),
        String,
    > {
        use crate::binding_env::{BindingLookupResult, BindingLookupSite};
        let invalid = || "functors.dependent_return.unsupported_source_types".to_owned();
        mizar_resolve::symbols::validate_source_symbol_env(source, symbols)?;
        let node = |id| source.arena().node(id).ok_or_else(invalid);
        let range = |id| match node(id)?.origin().anchor() {
            SourceAnchor::Range(range) => Ok(*range),
            _ => Err(invalid()),
        };
        let root = source.arena().root();
        if typed.len() != source.arena().len()
            || typed.root() != Some(TypedNodeId::new(root.index()))
        {
            return Err(invalid());
        }
        let mut parents = BTreeMap::new();
        for (id, current) in source.arena().iter() {
            let span = range(id)?;
            let expected = crate::typed_ast::TypedNode::new(
                format!("{:?}", current.kind()),
                current.origin().anchor().clone(),
            )
            .with_resolved_node(id)
            .with_children(
                current
                    .children()
                    .iter()
                    .map(|child| TypedNodeId::new(child.index()))
                    .collect(),
            );
            if typed.node(TypedNodeId::new(id.index())) != Some(&expected)
                || current.origin().source_id() != source.source_id()
                || current.origin().module_id() != source.module()
                || current.origin().is_recovered()
                || matches!(current.kind(), K::ErrorRecovery(_))
                || span.source_id != source.source_id()
                || span.start > span.end
                || matches!(current.kind(), K::Root) != (id == root)
            {
                return Err(invalid());
            }
            let mut end = span.start;
            for child in current.children() {
                let child_span = range(*child)?;
                if child_span.start < span.start
                    || child_span.end > span.end
                    || (id != root && child_span.start < end)
                {
                    return Err(invalid());
                }
                end = child_span.end;
                if !(id == root && matches!(node(*child)?.kind(), K::Token(_)))
                    && parents.insert(*child, id).is_some()
                {
                    return Err(invalid());
                }
            }
        }
        if source
            .arena()
            .iter()
            .any(|(id, _)| id != root && !parents.contains_key(&id))
        {
            return Err(invalid());
        }
        let parts = |id, kind: &K| {
            let current = node(id)?;
            if current.kind() != kind {
                return Err(invalid());
            }
            Ok(current.children())
        };
        let only = |id, kind: &K| {
            let [child] = parts(id, kind)? else {
                return Err(invalid());
            };
            Ok(*child)
        };
        let identifier = |id| match node(id)?.kind() {
            K::Token(token) if token.kind == SurfaceTokenKind::Identifier => {
                Ok(token.text.as_ref())
            }
            _ => Err(invalid()),
        };
        let name = |id| match node(id)?.kind() {
            K::Token(token)
                if matches!(
                    token.kind,
                    SurfaceTokenKind::Identifier | SurfaceTokenKind::UserSymbol
                ) =>
            {
                Ok(token.text.as_ref())
            }
            _ => Err(invalid()),
        };
        let tokens = |pairs: &[(ResolvedNodeId, &str)]| {
            for (id, expected) in pairs {
                let kind = if expected.chars().all(char::is_alphabetic) {
                    SurfaceTokenKind::ReservedWord
                } else {
                    SurfaceTokenKind::ReservedSymbol
                };
                if !matches!(node(*id)?.kind(), K::Token(token) if token.kind == kind && token.text.as_ref() == *expected)
                {
                    return Err(invalid());
                }
            }
            Ok(())
        };
        let site = |id: ResolvedNodeId| TypedSiteRef::Node(TypedNodeId::new(id.index()));
        let role = |id: ResolvedNodeId, name: &str| TypedSiteRef::Role {
            node: TypedNodeId::new(id.index()),
            role: name.into(),
        };
        let builtin = |id, owner| -> Result<TypeExpressionInput, String> {
            let token = only(only(id, &K::TypeExpression)?, &K::TypeHead)?;
            let head = match node(token)?.kind() {
                K::Token(token) if token.kind == SurfaceTokenKind::ReservedWord => {
                    match token.text.as_ref() {
                        "set" => TypeHeadInput::BuiltinSet,
                        "object" => TypeHeadInput::BuiltinObject,
                        _ => return Err(invalid()),
                    }
                }
                _ => return Err(invalid()),
            };
            Ok(TypeExpressionInput::new(
                owner,
                range(id)?,
                if head == TypeHeadInput::BuiltinSet {
                    "set"
                } else {
                    "object"
                },
                head,
            ))
        };
        let structural = node(root)?
            .children()
            .iter()
            .copied()
            .filter(|id| {
                !matches!(
                    source.arena().node(*id).map(|n| n.kind()),
                    Some(K::Token(_))
                )
            })
            .collect::<Vec<_>>();
        let [unit] = structural.as_slice() else {
            return Err(invalid());
        };
        let [mode_block, functor_block] = parts(only(*unit, &K::CompilationUnit)?, &K::ItemList)?
        else {
            return Err(invalid());
        };
        if range(*mode_block)?.end > range(*functor_block)?.start {
            return Err(invalid());
        }
        let mut parameters = Vec::new();
        let mut definitions = Vec::new();
        let mut clauses = Vec::new();
        for (index, block) in [*mode_block, *functor_block].into_iter().enumerate() {
            let children = parts(block, &K::DefinitionBlockItem)?;
            let (definition_kw, parameter, definition, end, semi) = match (index, children) {
                (0, [keyword, parameter, definition, end, semi]) => {
                    (*keyword, *parameter, *definition, *end, *semi)
                }
                (
                    1,
                    [
                        keyword,
                        parameter,
                        definition,
                        existence,
                        uniqueness,
                        end,
                        semi,
                    ],
                ) => {
                    clauses.extend([
                        (
                            *existence,
                            "existence",
                            InitialObligationKind::FunctorExistence,
                        ),
                        (
                            *uniqueness,
                            "uniqueness",
                            InitialObligationKind::FunctorUniqueness,
                        ),
                    ]);
                    (*keyword, *parameter, *definition, *end, *semi)
                }
                _ => return Err(invalid()),
            };
            tokens(&[(definition_kw, "definition"), (end, "end"), (semi, ";")])?;
            let [let_kw, segment, semi] = parts(parameter, &K::DefinitionParameter)? else {
                return Err(invalid());
            };
            tokens(&[(*let_kw, "let"), (*semi, ";")])?;
            let [binder, be, ty] = parts(*segment, &K::QualifiedVariableSegment)? else {
                return Err(invalid());
            };
            tokens(&[(*be, "be")])?;
            parameters.push((*binder, *ty, parameter, block));
            definitions.push(definition);
        }
        let [mode_kw, mode_label, colon, pattern, is_kw, rhs, semi] =
            parts(definitions[0], &K::ModeDefinition)?
        else {
            return Err(invalid());
        };
        identifier(*mode_label)?;
        tokens(&[
            (*mode_kw, "mode"),
            (*colon, ":"),
            (*is_kw, "is"),
            (*semi, ";"),
        ])?;
        let [mode_name, of_kw, mode_formal] = parts(*pattern, &K::ModePattern)? else {
            return Err(invalid());
        };
        tokens(&[(*of_kw, "of")])?;
        if builtin(parameters[0].1, site(parameters[0].1))?.head != TypeHeadInput::BuiltinSet
            || builtin(*rhs, site(*rhs))?.head != TypeHeadInput::BuiltinSet
        {
            return Err(invalid());
        }
        let [
            func,
            label,
            colon,
            pattern,
            arrow,
            result_type,
            means,
            body,
            semi,
        ] = parts(definitions[1], &K::FunctorDefinition)?
        else {
            return Err(invalid());
        };
        identifier(*label)?;
        tokens(&[
            (*func, "func"),
            (*colon, ":"),
            (*arrow, "->"),
            (*means, "means"),
            (*semi, ";"),
        ])?;
        let [functor_name, functor_formal] = parts(*pattern, &K::FunctorPattern)? else {
            return Err(invalid());
        };
        name(*functor_name)?;
        if resolve_template_formal(source, *functor_formal).map_err(|_| invalid())?
            != parameters[1].0
        {
            return Err(invalid());
        }
        for (clause, spelling, _) in &clauses {
            let [keyword, semi] = parts(*clause, &K::CorrectnessCondition)? else {
                return Err(invalid());
            };
            tokens(&[(*keyword, spelling), (*semi, ";")])?;
        }
        let mut owners = Vec::new();
        for (definition, symbol_kind, definition_kind) in [
            (definitions[0], SymbolKind::Mode, DefinitionKind::Mode),
            (definitions[1], SymbolKind::Functor, DefinitionKind::Functor),
        ] {
            let entries = symbols
                .symbols()
                .iter()
                .filter(|entry| entry.kind() == symbol_kind)
                .collect::<Vec<_>>();
            let [owner] = entries.as_slice() else {
                return Err(invalid());
            };
            let defined = symbols
                .definitions()
                .by_symbol(owner.symbol())
                .ok_or_else(invalid)?;
            if owner.origin().anchor()!=node(definition)?.origin().anchor() || defined.kind()!=definition_kind
                || defined.conflict().is_some() || defined.origin()!=owner.origin() || defined.contribution()!=owner.contribution()
                || !symbols.contributions().get(owner.contribution()).is_some_and(|entry| entry.module()==source.module() && matches!(entry.kind(), ContributionKind::LocalSource{source_id} if *source_id==source.source_id())) { return Err(invalid()); }
            owners.push(*owner);
        }
        let [head, arguments] = parts(only(*result_type, &K::TypeExpression)?, &K::TypeHead)?
        else {
            return Err(invalid());
        };
        let head = only(only(*head, &K::QualifiedSymbol)?, &K::PathSegment)?;
        let projection = NameSymbolProjection::current_module(
            owners[0].symbol().clone(),
            owners[0].namespace().clone(),
            name(*mode_name)?,
            owners[0].kind(),
            owners[0].visibility(),
            range(definitions[0])?,
            range(*mode_block)?.end,
        );
        let resolved = SymbolNameResolver::new(&[projection], &[]).resolve(
            source.module(),
            owners[1].namespace(),
            &[NameReferenceCandidate::unqualified(
                ReferenceSite::new(head, range(head)?, name(head)?),
                node(head)?.origin().clone(),
                range(head)?.start,
            )],
        );
        if !matches!(resolved.table().iter().next().map(|(_,entry)|entry.resolution()),Some(NameResolution::Resolved(reference)) if reference.symbol()==owners[0].symbol())
        {
            return Err(invalid());
        }
        let [of_kw, argument] = parts(*arguments, &K::TypeArguments)? else {
            return Err(invalid());
        };
        tokens(&[(*of_kw, "of")])?;
        let argument = only(*argument, &K::TermExpression)?;
        let argument_token = only(argument, &K::TermReference)?;
        if resolve_template_formal(source, argument_token).map_err(|_| invalid())?
            != parameters[1].0
        {
            return Err(invalid());
        }
        let equality = only(only(*body, &K::FormulaDefiniens)?, &K::FormulaExpression)?;
        let [left, equals, right] = parts(equality, &K::BuiltinPredicateApplication)? else {
            return Err(invalid());
        };
        tokens(&[(*equals, "=")])?;
        let left = only(*left, &K::TermExpression)?;
        let right = only(*right, &K::TermExpression)?;
        tokens(&[(only(left, &K::ItTerm)?, "it")])?;
        let mut contexts = BindingContextTable::new();
        contexts.insert(BindingContextDraft {
            owner: BindingContextOwner::Module,
            parent: None,
            layer: BindingContextLayer::Module,
            lexical_scope: None,
            bindings: Vec::new(),
            visible_bindings: Vec::new(),
            recovery: BindingContextRecovery::Normal,
        });
        let mut table = BindingTable::new();
        let mut locals = Vec::new();
        for (index, (binder, ty, declaration, block)) in parameters.iter().enumerate() {
            let context = BindingContextId::new(index + 1);
            let scope =
                LocalTermScope::new(vec![u32::try_from(block.index()).map_err(|_| invalid())?]);
            let local = LocalTermBinding::new(
                identifier(*binder)?,
                scope.clone(),
                range(*binder)?,
                range(*declaration)?.end,
            );
            let mut draft =
                BindingDraft::from_local_term(context, BindingKind::DefinitionParameter, &local);
            draft.type_site = BindingTypeSite::Source(range(*ty)?);
            let binding = table.insert(draft);
            contexts.insert(BindingContextDraft {
                owner: BindingContextOwner::SourceStatement {
                    source_range: range(*block)?,
                },
                parent: Some(BindingContextId::new(0)),
                layer: BindingContextLayer::Declaration,
                lexical_scope: Some(scope),
                bindings: vec![binding],
                visible_bindings: vec![binding],
                recovery: BindingContextRecovery::Normal,
            });
            locals.push(binding);
        }
        let bindings = BindingEnv::try_new(BindingEnvParts {
            source_id: source.source_id(),
            module_id: source.module().clone(),
            contexts,
            bindings: table,
            diagnostics: BindingDiagnosticTable::new(),
        })
        .map_err(|_| invalid())?;
        let lookup = |token, index: usize| -> Result<BindingId, String> {
            let context = BindingContextId::new(index + 1);
            let scope = bindings
                .contexts()
                .get(context)
                .ok_or_else(invalid)?
                .lexical_scope
                .clone();
            let BindingLookupResult::Local(binding) = bindings
                .lookup(&BindingLookupSite::new(
                    identifier(token)?,
                    context,
                    scope,
                    range(token)?.start,
                ))
                .map_err(|_| invalid())?
            else {
                return Err(invalid());
            };
            Ok(binding)
        };
        let substitution = [(lookup(*mode_formal, 0)?, lookup(argument_token, 1)?)];
        if substitution != [(locals[0], locals[1])] || locals[0] == locals[1] {
            return Err(invalid());
        }
        let context = BindingContextId::new(2);
        let mut terms = vec![
            TermInput::new(
                site(argument),
                context,
                range(argument)?,
                TermKind::Variable,
            )
            .with_reference(TermReference::Binding(substitution[0].1))
            .with_result_type(builtin(
                parameters[1].1,
                role(argument, "dependent-return.actual"),
            )?)
            .with_expected_type(builtin(
                parameters[0].1,
                role(argument, "dependent-return.guard"),
            )?),
        ];
        // The authenticated RHS contains no formal occurrence; substitution preserves its full set type.
        for term in [left, right] {
            let (kind, reference) = match node(term)?.kind() {
                K::ItTerm => {
                    tokens(&[(only(term, &K::ItTerm)?, "it")])?;
                    (TermKind::It, None)
                }
                K::TermReference if term == right => {
                    let token = only(term, &K::TermReference)?;
                    if resolve_template_formal(source, token).map_err(|_| invalid())?
                        != parameters[1].0
                        || lookup(token, 1)? != substitution[0].1
                    {
                        return Err(invalid());
                    }
                    (
                        TermKind::Variable,
                        Some(TermReference::Binding(substitution[0].1)),
                    )
                }
                _ => return Err(invalid()),
            };
            let ty = if kind == TermKind::It {
                *rhs
            } else {
                parameters[1].1
            };
            let mut input = TermInput::new(site(term), context, range(term)?, kind)
                .with_result_type(builtin(ty, role(term, "dependent-return.result"))?);
            input.reference = reference;
            terms.push(input);
        }
        let inference = Self::default().infer(
            symbols,
            &bindings,
            terms,
            [FormulaInput::new(
                site(equality),
                context,
                range(equality)?,
                FormulaKind::Equality,
            )
            .with_terms(vec![site(left), site(right)])],
        );
        if !inference.diagnostics().is_empty()
            || !inference.facts().is_empty()
            || inference.terms().len() != 3
            || inference.formulas().len() != 1
        {
            return Err(invalid());
        }
        for (_, term) in inference.terms().iter() {
            let entry = inference
                .type_entries()
                .get(term.type_entry)
                .ok_or_else(invalid)?;
            let TypeEntryActual::Known(actual) = entry.actual else {
                return Err(invalid());
            };
            let ty = inference
                .normalized_types()
                .get(actual)
                .ok_or_else(invalid)?;
            // Spec17.3.4 supplies builtin inhabitation only for this fully normalized plain set RHS.
            if term.status != TermStatus::Inferred
                || !term.deferred.is_empty()
                || term.candidate_set.is_some()
                || entry.status != TypeStatus::Known
                || ty.status != NormalizedTypeStatus::Known
                || ty.head != TypeHeadRef::BuiltinSet
                || !ty.args.is_empty()
                || ty.attributes != AttributeSet::empty()
                || (term.site == site(argument) && entry.expected != Some(actual))
            {
                return Err(invalid());
            }
        }
        if inference.formulas().iter().any(|(_, formula)| {
            formula.status != FormulaStatus::Checked
                || formula.kind != FormulaKind::Equality
                || formula.terms != [site(left), site(right)]
                || !formula.deferred.is_empty()
                || !formula.facts.is_empty()
                || formula.candidate_set.is_some()
        }) {
            return Err(invalid());
        }
        let mut obligations = InitialObligationTable::new();
        for (clause, spelling, kind) in clauses {
            obligations.insert(InitialObligationDraft { kind, owner:site(clause),source_range:range(clause)?,assumptions:Vec::new(),
                goal:InitialObligationGoal::new(format!("source.functor.dependent-return.request:functor={}:guard={}:application={}:substitution={}->{}:rhs={}:body={}:clause={}",owners[1].symbol().fqn().as_str(),parameters[0].1.index(),result_type.index(),substitution[0].0.index(),substitution[0].1.index(),rhs.index(),equality.index(),clause.index())),
                provenance:InitialObligationProvenance::new(format!("source.functor.dependent-return:owner={}:kind={spelling}:node={}",owners[1].symbol().fqn().as_str(),clause.index())),status:InitialObligationStatus::Pending });
        }
        Ok((bindings, inference, obligations))
    }

    /// Interprets only the native statement family after complete B5 validation.
    /// This must not call composition replay or a final/constructor entrance.
    pub(crate) fn source_native_statement_inputs(
        typed: &crate::typed_ast::TypedAst,
        composite: &crate::source_composite_formula::SourceCompositeFormulaHandoff,
        composition: &crate::source_formula_composition::SourceFormulaCompositionHandoff,
        checked_owner: &CheckedStatementOwner,
    ) -> Result<
        crate::source_statement::SourceStatementHandoffInput,
        crate::source_statement::SourceStatementError,
    > {
        use crate::{
            source_atomic_formula::{SourceAtomicFormulaKind, SourceAtomicTermTarget},
            source_composite_formula::SourceFormulaRootOwnership,
            source_context::{SourceBindingSiteRole, SourceItemRole},
            source_statement::*,
            typed_ast::{NodeRecoveryState, SourceNode, source_children},
        };
        use mizar_resolve::{
            declarations::DeclarationShellCollector, env::NamespacePath,
            symbols::SignatureProjectionExtractor,
        };
        let invalid = || SourceStatementError::DependencyMismatch;
        let rows = typed.source_nodes().ok_or_else(invalid)?;
        let source_context = typed.source_context().ok_or_else(invalid)?;
        let types = typed.source_type().ok_or_else(invalid)?;
        let primary = typed.source_term().ok_or_else(invalid)?;
        let atomic = typed.source_atomic_formula().ok_or_else(invalid)?;
        let env = source_context.binding_env();
        let by_site = rows
            .iter()
            .map(|row| (row.site, row))
            .collect::<BTreeMap<_, _>>();
        let site = |row: &SourceNode| TypedSiteRef::Node(TypedNodeId::new(row.site.index()));
        let children = |row: &SourceNode| source_children(rows, row.site).collect::<Vec<_>>();
        let mut items = source_context.items().iter();
        let (item_id, item) = items.next().ok_or_else(invalid)?;
        if items.next().is_some() || item.role != SourceItemRole::Theorem {
            return Err(invalid());
        }
        let theorem = by_site
            .get(
                &typed
                    .nodes()
                    .node(item.site.node())
                    .and_then(|node| node.resolved_node)
                    .ok_or_else(invalid)?,
            )
            .copied()
            .ok_or_else(invalid)?;
        let parts = children(theorem);
        let [_, label, _, header, proof, _] = parts.as_slice() else {
            return Err(invalid());
        };
        if theorem.kind != K::TheoremItem || proof.kind != K::ProofBlock {
            return Err(invalid());
        }
        let proof_parts = children(proof);
        let [_, lets @ .., conclusion, _] = proof_parts.as_slice() else {
            return Err(invalid());
        };
        if lets.is_empty()
            || lets.iter().any(|row| row.kind != K::LetStatement)
            || conclusion.kind != K::ConclusionStatement
        {
            return Err(invalid());
        }
        let conclusion_parts = children(conclusion);
        let [_, proposition, _] = conclusion_parts.as_slice() else {
            return Err(invalid());
        };
        let conclusion_expression =
            crate::typed_ast::source_unique_child(rows, proposition, K::FormulaExpression)
                .ok_or_else(invalid)?;
        let conclusion_equality = crate::typed_ast::source_unique_child(
            rows,
            conclusion_expression,
            K::BuiltinPredicateApplication,
        )
        .ok_or_else(invalid)?;
        let header_root = crate::typed_ast::source_unique_child(
            rows,
            header,
            K::QuantifiedFormula(SurfaceQuantifierKind::Universal),
        )
        .ok_or_else(invalid)?;
        let (header_id, header_formula) = composite
            .formulas()
            .iter()
            .find(|(_, row)| row.site() == &site(header_root))
            .ok_or_else(invalid)?;
        let (conclusion_id, conclusion_formula) = atomic
            .formulas()
            .iter()
            .find(|(_, row)| row.site() == &site(conclusion_equality))
            .ok_or_else(invalid)?;
        if composite.roots().len() != 1
            || !composite.roots().iter().any(|(_, row)| {
                row.formula() == header_id
                    && row.ownership() == SourceFormulaRootOwnership::UnassignedStatement
            })
            || conclusion_formula.kind() != SourceAtomicFormulaKind::Equality
            || composition
                .atomic_edges()
                .iter()
                .any(|(_, edge)| edge.child() == conclusion_id)
            || env
                .contexts()
                .get(header_formula.context())
                .is_none_or(|row| row.owner != BindingContextOwner::Module)
            || env
                .contexts()
                .get(conclusion_formula.context())
                .is_none_or(|row| {
                    row.owner
                        != (BindingContextOwner::SourceStatement {
                            source_range: proof.range,
                        })
                })
        {
            return Err(invalid());
        }
        // Source rows are preorder; the authenticated TypedArena is child-first.
        // Use original kinds and guarded child IDs, never a parsed debug tag.
        let mut builder = SurfaceAstBuilder::new(typed.source_id());
        let mut rebuilt = Vec::with_capacity(typed.nodes().len());
        for (_, node) in typed.nodes().iter() {
            let original = by_site
                .get(&node.resolved_node.ok_or_else(invalid)?)
                .copied()
                .ok_or_else(invalid)?;
            if original.recovery != NodeRecoveryState::Normal
                || matches!(original.kind, K::ErrorRecovery(_))
            {
                return Err(invalid());
            }
            let children = node
                .children
                .iter()
                .map(|child| rebuilt.get(child.index()).copied().ok_or_else(invalid))
                .collect::<Result<Vec<_>, _>>()?;
            let id = match &original.kind {
                K::Token(token) if children.is_empty() => {
                    builder.add_token(token.kind, token.text.clone(), original.range)
                }
                K::Token(_) => return Err(invalid()),
                kind => builder.add_node(kind.clone(), original.range, children),
            };
            rebuilt.push(id);
        }
        let root = rebuilt
            .get(typed.nodes().root().ok_or_else(invalid)?.index())
            .copied()
            .ok_or_else(invalid)?;
        let ast = builder.finish(Some(root), None);
        let shells = DeclarationShellCollector::new(&ast, typed.module_id()).collect();
        let collected = SignatureProjectionExtractor::new(
            &ast,
            &shells,
            NamespacePath::new(typed.module_id().path().as_str()),
        )
        .collect(typed.module_id());
        if !collected.diagnostics().is_empty() {
            return Err(invalid());
        }
        let symbols = collected.env();
        let mut owners = symbols
            .symbols()
            .iter()
            .filter(|entry| entry.kind() == SymbolKind::Theorem);
        let owner = owners.next().ok_or_else(invalid)?;
        if owners.next().is_some()
            || owner.primary_spelling() != label.spelling
            || owner.origin().anchor() != &SourceAnchor::Range(theorem.range)
        {
            return Err(invalid());
        }
        let fresh_owner = CheckedStatementOwner::validate_exact_local_theorem(
            symbols,
            owner.symbol().clone(),
            typed.source_id(),
            typed.module_id(),
        )
        .map_err(|_| invalid())?;
        if &fresh_owner != checked_owner {
            return Err(invalid());
        }
        let mut input = SourceStatementHandoffInput {
            source_id: typed.source_id(),
            module_id: typed.module_id().clone(),
            owners: vec![SourceTheoremOwnerInput {
                symbol: owner.symbol().clone(),
                contribution: owner.contribution(),
                site: site(theorem),
                source_range: theorem.range,
                spelling: label.spelling.clone(),
                role: SourceTheoremRole::Theorem,
                status: SourceTheoremStatus::Unmodified,
                recovery: SourceStatementRecovery::Normal,
            }],
            statements: vec![],
            contexts: vec![],
            input_facts: vec![],
            candidate_facts: vec![],
        };
        for (index, (original, binding_context, formula, source_ordinal, kind)) in [
            (
                theorem,
                header_formula.context(),
                SourceStatementFormulaTarget::Composite(header_id),
                0,
                SourceStatementKind::TheoremProposition,
            ),
            (
                *conclusion,
                conclusion_formula.context(),
                SourceStatementFormulaTarget::Atomic(conclusion_id),
                lets.len() + 1,
                SourceStatementKind::Conclusion,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let statement = SourceStatementId::new(index);
            let context = SourceStatementContextId::new(index);
            input.statements.push(SourceStatementInput {
                owner: SourceTheoremOwnerId::new(0),
                context,
                formula,
                site: site(original),
                source_range: original.range,
                source_ordinal,
                spelling: original.spelling.clone(),
                kind,
                recovery: SourceStatementRecovery::Normal,
            });
            input.contexts.push(SourceStatementContextInput {
                statement,
                binding_context,
                source_range: original.range,
                visible_bindings: env
                    .contexts()
                    .get(binding_context)
                    .ok_or_else(invalid)?
                    .visible_bindings
                    .clone(),
            });
            input
                .candidate_facts
                .push(SourceStatementCandidateFactInput {
                    statement,
                    context,
                    ordinal: 0,
                    kind: SourceStatementCandidateFactKind::UnverifiedProposition,
                    formula,
                });
        }
        let operand_terms = atomic
            .edges()
            .iter()
            .filter(|(_, edge)| edge.formula() == conclusion_id)
            .map(|(_, edge)| match edge.target() {
                SourceAtomicTermTarget::Primary(id) => Ok(id),
                _ => Err(invalid()),
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut accounted = BTreeSet::new();
        for (_, declaration) in source_context
            .declarations()
            .iter()
            .filter(|(_, row)| row.role == SourceBindingSiteRole::ProofLet)
        {
            let binding = env
                .bindings()
                .get(declaration.binding)
                .ok_or_else(invalid)?;
            let mut applications = types
                .applications()
                .iter()
                .filter(|(_, application)| application.binding() == declaration.binding);
            let (_, application) = applications.next().ok_or_else(invalid)?;
            let written = types
                .expressions()
                .get(application.root())
                .ok_or_else(invalid)?;
            let identifier = by_site
                .get(
                    &typed
                        .nodes()
                        .node(declaration.site.node())
                        .and_then(|node| node.resolved_node)
                        .ok_or_else(invalid)?,
                )
                .copied()
                .ok_or_else(invalid)?;
            let segment = by_site
                .get(&identifier.parent.ok_or_else(invalid)?)
                .copied()
                .ok_or_else(invalid)?;
            if declaration.item != item_id
                || declaration.binding_context != conclusion_formula.context()
                || binding.kind != BindingKind::LetBinding
                || binding.status != BindingStatus::Active
                || !input.contexts[1]
                    .visible_bindings
                    .contains(&declaration.binding)
                || applications.next().is_some()
                || application.source_ordinal() != declaration.source_ordinal
                || written.source_range() != declaration.written_type_range
                || !lets.iter().any(|row| Some(row.site) == segment.parent)
            {
                return Err(invalid());
            }
            let uses = primary
                .references()
                .iter()
                .filter(|(_, reference)| reference.binding() == declaration.binding)
                .map(|(id, reference)| {
                    let term = primary.terms().get(reference.term()).ok_or_else(invalid)?;
                    if !operand_terms.contains(&reference.term())
                        || term.context() != conclusion_formula.context()
                        || !accounted.insert(reference.term())
                    {
                        return Err(invalid());
                    }
                    Ok(id)
                })
                .collect::<Result<Vec<_>, _>>()?;
            input.input_facts.push(SourceStatementInputFactInput {
                statement: SourceStatementId::new(1),
                context: SourceStatementContextId::new(1),
                ordinal: input.input_facts.len(),
                kind: SourceStatementInputFactKind::LetTypeGuard,
                binding: declaration.binding,
                uses,
            });
        }
        if input
            .input_facts
            .iter()
            .map(|row| row.binding)
            .collect::<Vec<_>>()
            != input.contexts[1].visible_bindings
            || accounted != operand_terms.into_iter().collect()
            || !input.contexts[0].visible_bindings.is_empty()
        {
            return Err(invalid());
        }
        Ok(input)
    }

    // reason: Keep the existing owning tuple instead of a single-use handoff type.
    #[allow(clippy::type_complexity)]
    pub(crate) fn check_source_reserved_statement_inputs(
        source: &SurfaceResolvedArena,
        symbols: &SymbolEnv,
        scope: &ResolvedVariableScope,
    ) -> Result<
        (
            crate::source_statement::SourceStatementHandoffInput,
            BindingEnv,
            crate::typed_ast::TypedAst,
            Option<(
                crate::source_statement::SourceStatementReferenceHandoffInput,
                mizar_resolve::resolved_ast::ResolvedAst,
                mizar_resolve::labels::ProofLabelSourceCollection,
                mizar_resolve::labels::LabelResolutionResult,
            )>,
            Option<crate::source_statement::SourceStatementWitnessHandoffInput>,
        ),
        crate::source_statement::SourceStatementError,
    > {
        use crate::source_statement::*;
        use mizar_resolve::{
            labels::{LabelProjectionSource, LabelReferenceScope},
            resolved_ast::{
                LabelKind, NameRefTable, NodeReferenceKey, NodeResolutionState, ResolvedArena,
                ResolvedAst, ResolvedImports,
            },
        };
        let invalid = || SourceStatementError::DependencyMismatch;
        if !source
            .arena()
            .iter()
            .any(|(_, node)| node.kind() == &K::ReserveItem)
        {
            // Keep native-only typed-base temporaries off the reserved path's stack.
            let native_inputs = || {
                let (bindings, _, typed, _) =
                    crate::source_type::SourceTypeProducer::build_source_theorem_equalities(
                        source, symbols, scope,
                    )
                    .map_err(|_| invalid())?;
                let typed = typed
                    .with_source_formula_composition_from_original(source, symbols, scope)
                    .map_err(|_| invalid())?;
                let owner = symbols
                    .symbols()
                    .iter()
                    .find(|entry| entry.kind() == SymbolKind::Theorem)
                    .ok_or_else(invalid)?;
                let checked_owner = CheckedStatementOwner::validate_exact_local_theorem(
                    symbols,
                    owner.symbol().clone(),
                    source.source_id(),
                    source.module(),
                )
                .map_err(|_| invalid())?;
                let input = Self::source_native_statement_inputs(
                    &typed,
                    typed.source_composite_formula().ok_or_else(invalid)?,
                    typed.source_formula_composition().ok_or_else(invalid)?,
                    &checked_owner,
                )?;
                Ok((input, bindings, typed, None, None))
            };
            return native_inputs();
        }
        let (bindings, _, mut typed) =
            Self::check_source_theorem_equalities(source, symbols, scope).map_err(|_| invalid())?;
        if !source
            .arena()
            .iter()
            .any(|(_, node)| node.kind() == &K::ReserveItem)
        {
            return Err(invalid());
        }
        typed.install_source_nodes(source).map_err(|_| invalid())?;
        let source_nodes = typed.source_nodes().ok_or_else(invalid)?;
        let sites = source_nodes
            .iter()
            .filter(|node| {
                matches!(
                    node.kind,
                    K::TheoremItem
                        | K::CompactStatement
                        | K::AssumptionStatement
                        | K::ConclusionStatement
                        | K::TakeStatement
                )
            })
            .collect::<Vec<_>>();
        let theorem_row = *sites.first().ok_or_else(invalid)?;
        let theorem = source.arena().node(theorem_row.site).ok_or_else(invalid)?;
        let label = source_nodes
            .iter()
            .find(|node| node.site == theorem.children()[1])
            .ok_or_else(invalid)?;
        let symbol = symbols
            .symbols()
            .iter()
            .find(|entry| entry.primary_spelling() == label.spelling)
            .ok_or_else(invalid)?;
        let mut input = SourceStatementHandoffInput {
            source_id: source.source_id(),
            module_id: source.module().clone(),
            owners: vec![SourceTheoremOwnerInput {
                symbol: symbol.symbol().clone(),
                contribution: symbol.contribution(),
                site: TypedSiteRef::Node(TypedNodeId::new(theorem_row.site.index())),
                source_range: theorem_row.range,
                spelling: label.spelling.clone(),
                role: SourceTheoremRole::Theorem,
                status: SourceTheoremStatus::Unmodified,
                recovery: SourceStatementRecovery::Normal,
            }],
            statements: Vec::new(),
            contexts: Vec::new(),
            input_facts: Vec::new(),
            candidate_facts: Vec::new(),
        };
        let atomic = typed.source_atomic_formula().ok_or_else(invalid)?;
        let primary = typed.source_term().ok_or_else(invalid)?;
        let mut witnesses = None;
        for (source_ordinal, row) in sites.into_iter().enumerate() {
            let range = row.range;
            if row.kind == K::TakeStatement {
                let node = source.arena().node(row.site).ok_or_else(invalid)?;
                if witnesses.is_some() {
                    return Err(invalid());
                }
                let mut rows = Vec::new();
                let mut names = Vec::new();
                for (ordinal, witness_id) in node.children()[1..node.children().len() - 1]
                    .iter()
                    .step_by(2)
                    .copied()
                    .enumerate()
                {
                    let witness_row = source_nodes
                        .iter()
                        .find(|node| node.site == witness_id)
                        .ok_or_else(invalid)?;
                    let witness = source.arena().node(witness_id).ok_or_else(invalid)?;
                    let (name, expression_id) = match witness.children() {
                        [expression] => (None, *expression),
                        [name, _, expression] => (Some(*name), *expression),
                        _ => return Err(invalid()),
                    };
                    let expression = source.arena().node(expression_id).ok_or_else(invalid)?;
                    let term_site = expression.children()[0];
                    let (target, context) = if let Some((term_id, term)) = primary
                        .terms()
                        .iter()
                        .find(|(_, term)| term.site().node().index() == term_site.index())
                    {
                        (
                            SourceStatementWitnessTermTarget::Primary(term_id),
                            term.context(),
                        )
                    } else {
                        let (term_id, term) = typed
                            .source_set_term()
                            .ok_or_else(invalid)?
                            .terms()
                            .iter()
                            .find(|(_, term)| term.site().node().index() == term_site.index())
                            .ok_or_else(invalid)?;
                        if name.is_some()
                            && !matches!(
                                term.kind(),
                                crate::source_set_term::SourceSetTermKind::Enumeration
                                    | crate::source_set_term::SourceSetTermKind::Choice
                            )
                        {
                            return Err(invalid());
                        }
                        (
                            SourceStatementWitnessTermTarget::SetTerm(term_id),
                            term.context(),
                        )
                    };
                    let item_names = match name {
                        Some(id) => {
                            let name = source_nodes
                                .iter()
                                .find(|node| node.site == id)
                                .ok_or_else(invalid)?;
                            vec![SourceStatementWitnessNameInput {
                                witness: SourceStatementWitnessId::new(ordinal),
                                site: TypedSiteRef::Node(TypedNodeId::new(name.site.index())),
                                source_range: name.range,
                                spelling: name.spelling.clone(),
                                recovery: SourceStatementRecovery::Normal,
                            }]
                        }
                        None => Vec::new(),
                    };
                    rows.push(SourceStatementWitnessInput {
                        owner: SourceTheoremOwnerId::new(0),
                        binding_context: context,
                        term: target,
                        take_site: TypedSiteRef::Node(TypedNodeId::new(row.site.index())),
                        take_range: range,
                        site: TypedSiteRef::Node(TypedNodeId::new(witness_row.site.index())),
                        source_range: witness_row.range,
                        source_ordinal,
                        ordinal,
                        spelling: witness_row.spelling.clone(),
                        kind: if name.is_some() {
                            SourceStatementWitnessKind::Named
                        } else {
                            SourceStatementWitnessKind::Unnamed
                        },
                        recovery: SourceStatementRecovery::Normal,
                        name: name.map(|_| SourceStatementWitnessNameId::new(0)),
                    });
                    names.extend(item_names);
                }
                witnesses = Some(SourceStatementWitnessHandoffInput {
                    source_id: source.source_id(),
                    module_id: source.module().clone(),
                    witnesses: rows,
                    names,
                });
                continue;
            }
            let ordinal = input.statements.len();
            let (formula_id, formula) = atomic
                .formulas()
                .iter()
                .find(|(_, formula)| {
                    formula.source_range().start >= range.start
                        && formula.source_range().end <= range.end
                })
                .ok_or_else(invalid)?;
            let statement = SourceStatementId::new(ordinal);
            let context = SourceStatementContextId::new(ordinal);
            let target = SourceStatementFormulaTarget::Atomic(formula_id);
            let uses = atomic
                .edges()
                .iter()
                .filter(|(_, edge)| edge.formula() == formula_id)
                .map(|(_, edge)| {
                    let crate::source_atomic_formula::SourceAtomicTermTarget::Primary(term) =
                        edge.target()
                    else {
                        return Err(invalid());
                    };
                    primary
                        .references()
                        .iter()
                        .find(|(_, reference)| reference.term() == term)
                        .map(|(id, _)| id)
                        .ok_or_else(invalid)
                })
                .collect::<Result<Vec<_>, _>>()?;
            let binding = primary
                .references()
                .get(*uses.first().ok_or_else(invalid)?)
                .ok_or_else(invalid)?
                .binding();
            input.statements.push(SourceStatementInput {
                owner: SourceTheoremOwnerId::new(0),
                context,
                formula: target,
                site: TypedSiteRef::Node(TypedNodeId::new(row.site.index())),
                source_range: range,
                source_ordinal,
                spelling: row.spelling.clone(),
                kind: match row.kind {
                    K::TheoremItem => SourceStatementKind::TheoremProposition,
                    K::CompactStatement => SourceStatementKind::ProofStepProposition,
                    K::AssumptionStatement => SourceStatementKind::Assumption,
                    _ => SourceStatementKind::Conclusion,
                },
                recovery: SourceStatementRecovery::Normal,
            });
            input.contexts.push(SourceStatementContextInput {
                statement,
                binding_context: formula.context(),
                source_range: range,
                visible_bindings: bindings
                    .contexts()
                    .get(formula.context())
                    .ok_or_else(invalid)?
                    .visible_bindings
                    .clone(),
            });
            input.input_facts.push(SourceStatementInputFactInput {
                statement,
                context,
                ordinal: 0,
                kind: SourceStatementInputFactKind::ReservedTypeGuard,
                binding,
                uses,
            });
            input
                .candidate_facts
                .push(SourceStatementCandidateFactInput {
                    statement,
                    context,
                    ordinal: 0,
                    kind: SourceStatementCandidateFactKind::UnverifiedProposition,
                    formula: target,
                });
        }
        let references = if source_nodes
            .iter()
            .any(|node| node.kind == K::CompactStatement)
        {
            let (_, labels, resolution) =
                mizar_resolve::symbols::source_proof_inputs(source, symbols)
                    .map_err(|_| invalid())?;
            let projection = labels
                .projections()
                .iter()
                .find(|projection| projection.kind() == LabelKind::ProofStep)
                .ok_or_else(invalid)?;
            let LabelProjectionSource::CurrentModule {
                visible_after_ordinal,
                proof_scope: Some(proof_scope),
            } = projection.source()
            else {
                return Err(invalid());
            };
            let candidate = labels.references().first().ok_or_else(invalid)?;
            let reference_id = *resolution.ids().first().ok_or_else(invalid)?;
            let LabelReferenceScope::Unqualified {
                proof_scope: Some(use_scope),
            } = candidate.scope()
            else {
                return Err(invalid());
            };
            let mut citing = input
                .statements
                .iter()
                .enumerate()
                .filter(|(_, statement)| {
                    let Some(node) = typed
                        .nodes()
                        .node(statement.site.node())
                        .and_then(|node| node.resolved_node)
                        .and_then(|node| source.arena().node(node))
                    else {
                        return false;
                    };
                    if node.kind() != &K::ConclusionStatement {
                        return false;
                    }
                    let Some(clause) = node
                        .children()
                        .get(2)
                        .and_then(|id| source.arena().node(*id))
                    else {
                        return false;
                    };
                    if clause.kind() != &K::JustificationClause {
                        return false;
                    }
                    clause
                        .children()
                        .get(1)
                        .and_then(|id| source.arena().node(*id))
                        .is_some_and(|list| list.children() == [candidate.site().node()])
                });
            let (citing_index, citing_statement) = citing.next().ok_or_else(invalid)?;
            if citing.next().is_some() {
                return Err(invalid());
            }
            let reference_input = SourceStatementReferenceHandoffInput {
                source_id: source.source_id(),
                module_id: source.module().clone(),
                labels: vec![SourceStatementLabelInput {
                    statement: SourceStatementId::new(1),
                    context: SourceStatementContextId::new(1),
                    candidate: SourceStatementCandidateFactId::new(1),
                    origin_path: projection.origin_path().clone(),
                    proof_scope: proof_scope.clone(),
                    source_range: projection.declaration_range(),
                    source_ordinal: 0,
                    visible_after_ordinal: *visible_after_ordinal,
                    spelling: projection.primary_spelling().to_owned(),
                    kind: SourceStatementLabelKind::ProofStep,
                    recovery: SourceStatementRecovery::Normal,
                }],
                citations: vec![SourceStatementCitationInput {
                    statement: SourceStatementId::new(citing_index),
                    context: citing_statement.context,
                    target: SourceStatementCitationTarget::Local(SourceStatementLabelId::new(0)),
                    label_ref: reference_id,
                    proof_scope: use_scope.clone(),
                    source_range: candidate.site().range(),
                    ordinal: 0,
                    kind: SourceStatementCitationKind::SimpleLocal,
                    recovery: SourceStatementRecovery::Normal,
                }],
            };
            let nodes = source
                .arena()
                .iter()
                .map(|(id, node)| {
                    if id == candidate.site().node() {
                        node.clone()
                            .with_reference_key(NodeReferenceKey::Label(reference_id))
                            .with_resolution(NodeResolutionState::Resolved)
                    } else {
                        node.clone()
                    }
                })
                .collect();
            let ast = ResolvedAst::try_new(
                source.source_id(),
                source.module().clone(),
                ResolvedArena::try_new(source.arena().root(), nodes).map_err(|_| invalid())?,
                NameRefTable::new(),
                resolution.table().clone(),
                ResolvedImports::new(),
            )
            .map_err(|_| invalid())?;
            Some((reference_input, ast, labels, resolution))
        } else {
            None
        };
        if references.is_some() && witnesses.is_some() {
            return Err(invalid());
        }
        Ok((input, bindings, typed, references, witnesses))
    }

    pub(crate) fn validate_reserved_statement_snapshot(
        ast: &mizar_resolve::resolved_ast::ResolvedAst,
        arena: &crate::typed_ast::TypedArena,
        statements: &crate::source_statement::SourceStatementHandoff,
        projections: &[mizar_resolve::labels::LabelProjection],
        reference: &mizar_resolve::labels::LabelReferenceCandidate,
    ) -> Result<
        crate::source_statement::SourceStatementId,
        crate::source_statement::SourceStatementReferenceError,
    > {
        use crate::source_statement::SourceStatementReferenceError;
        let invalid = || SourceStatementReferenceError::DependencyMismatch;
        if ast.nodes().len() != arena.len()
            || arena.root().map(|id| id.index()) != Some(ast.nodes().root().index())
        {
            return Err(invalid());
        }
        for (id, node) in ast.nodes().iter() {
            let typed = arena
                .node(TypedNodeId::new(id.index()))
                .ok_or_else(invalid)?;
            let kind = match node.kind() {
                K::TermReference => "source.term.variable-reference".to_owned(),
                K::BuiltinPredicateApplication => "source.formula.atomic.equality".to_owned(),
                kind => format!("{kind:?}"),
            };
            if typed.resolved_node != Some(id)
                || typed.kind.as_str() != kind
                || typed.anchor != *node.origin().anchor()
                || typed
                    .children
                    .iter()
                    .map(|child| child.index())
                    .ne(node.children().iter().map(|child| child.index()))
                || node.recovery() != mizar_resolve::resolved_ast::RecoveryState::Normal
                || typed.recovery != NodeRecoveryState::Normal
                || node.origin().is_recovered()
                || node.origin().import_edge().is_some()
            {
                return Err(invalid());
            }
        }
        let owner = statements.owners().iter().next().ok_or_else(invalid)?.1;
        for projection in projections {
            let statement = statements
                .statements()
                .get(crate::source_statement::SourceStatementId::new(
                    if projection.kind() == mizar_resolve::resolved_ast::LabelKind::Theorem {
                        0
                    } else {
                        1
                    },
                ))
                .ok_or_else(invalid)?;
            let node = ast
                .nodes()
                .node(
                    arena
                        .node(statement.site().node())
                        .and_then(|node| node.resolved_node)
                        .ok_or_else(invalid)?,
                )
                .ok_or_else(invalid)?;
            let token = if projection.kind() == mizar_resolve::resolved_ast::LabelKind::Theorem {
                if projection.primary_spelling() != owner.spelling() {
                    return Err(invalid());
                }
                *node.children().get(1).ok_or_else(invalid)?
            } else {
                let proposition = ast
                    .nodes()
                    .node(*node.children().first().ok_or_else(invalid)?)
                    .ok_or_else(invalid)?;
                *proposition.children().first().ok_or_else(invalid)?
            };
            let token = ast.nodes().node(token).ok_or_else(invalid)?;
            if token.origin().anchor() != &SourceAnchor::Range(projection.declaration_range())
                || !matches!(token.kind(), K::Token(token) if token.kind == SurfaceTokenKind::Identifier && token.text.as_ref() == projection.primary_spelling())
            {
                return Err(invalid());
            }
        }
        let mut citing = statements.statements().iter().filter(|(_, statement)| {
            let Some(node) = arena
                .node(statement.site().node())
                .and_then(|node| node.resolved_node)
                .and_then(|node| ast.nodes().node(node))
            else {
                return false;
            };
            if node.kind() != &K::ConclusionStatement {
                return false;
            }
            let Some(clause) = node.children().get(2).and_then(|id| ast.nodes().node(*id)) else {
                return false;
            };
            if clause.kind() != &K::JustificationClause {
                return false;
            }
            clause
                .children()
                .get(1)
                .and_then(|id| ast.nodes().node(*id))
                .is_some_and(|list| list.children() == [reference.site().node()])
        });
        let (citing_statement, _) = citing.next().ok_or_else(invalid)?;
        if citing.next().is_some() {
            return Err(invalid());
        }
        let citation = ast
            .nodes()
            .node(reference.site().node())
            .ok_or_else(invalid)?;
        let token = ast
            .nodes()
            .node(*citation.children().first().ok_or_else(invalid)?)
            .ok_or_else(invalid)?;
        if citation.kind() != &K::Reference
            || citation.origin().anchor() != &SourceAnchor::Range(reference.site().range())
            || !matches!(token.kind(), K::Token(token) if token.kind == SurfaceTokenKind::Identifier && token.text.as_ref() == reference.site().spelling())
        {
            return Err(invalid());
        }
        let mut sites = ast
            .nodes()
            .iter()
            .filter(|(_, node)| {
                matches!(
                    node.kind(),
                    K::TheoremItem | K::CompactStatement | K::ConclusionStatement
                )
            })
            .collect::<Vec<_>>();
        sites.sort_by_key(|(_, node)| match node.origin().anchor() {
            SourceAnchor::Range(range) => range.start,
            _ => usize::MAX,
        });
        if sites.len() != statements.statements().len() {
            return Err(invalid());
        }
        for ((_, statement), (id, node)) in statements.statements().iter().zip(sites) {
            let SourceAnchor::Range(range) = node.origin().anchor() else {
                return Err(invalid());
            };
            let mut tokens = ast
                .nodes()
                .iter()
                .filter_map(|(_, token_node)| {
                    let K::Token(token) = token_node.kind() else {
                        return None;
                    };
                    let SourceAnchor::Range(token_range) = token_node.origin().anchor() else {
                        return None;
                    };
                    (token_range.start >= range.start && token_range.end <= range.end)
                        .then_some((token_range.start, token.text.as_ref()))
                })
                .collect::<Vec<_>>();
            tokens.sort_by_key(|(start, _)| *start);
            if statement.site().node().index() != id.index()
                || statement.source_range() != *range
                || statement.spelling()
                    != tokens
                        .into_iter()
                        .map(|(_, text)| text)
                        .collect::<Vec<_>>()
                        .join(" ")
            {
                return Err(invalid());
            }
        }
        Ok(citing_statement)
    }

    /// Extracts and infers original-source variable equalities without proof credit.
    pub fn check_source_theorem_equalities(
        source: &SurfaceResolvedArena,
        symbols: &SymbolEnv,
        scope: &ResolvedVariableScope,
    ) -> Result<
        (
            BindingEnv,
            TermFormulaInferenceOutput,
            crate::typed_ast::TypedAst,
        ),
        String,
    > {
        use crate::source_atomic_formula::*;
        use crate::source_set_term::*;
        use crate::source_term::*;
        use crate::typed_ast::{TypedArena, TypedAst, TypedAstParts, TypedNode};
        mizar_resolve::symbols::validate_source_proof_occurrences(source, symbols, scope)?;
        let invalid = || "theorems.equality.unsupported_source_types".to_owned();
        let node = |id| source.arena().node(id).ok_or_else(invalid);
        let range = |id| match node(id)?.origin().anchor() {
            SourceAnchor::Range(range) => Ok(*range),
            _ => Err(invalid()),
        };
        let root = source.arena().root();
        if node(root)?.kind() != &K::Root {
            return Err(invalid());
        }
        let default_types = source_theorem_implicit_type_sites(source, scope)?;
        let implicit = !default_types.is_empty();
        let reserved = !implicit
            && source
                .arena()
                .iter()
                .any(|(_, current)| current.kind() == &K::ReserveItem);
        let nested_reserved = reserved
            && source
                .arena()
                .iter()
                .any(|(_, current)| current.kind() == &K::ProofBlock);
        let assumption_reserved = nested_reserved
            && source
                .arena()
                .iter()
                .any(|(_, current)| current.kind() == &K::AssumptionStatement);
        let witness_reserved = nested_reserved
            && source
                .arena()
                .iter()
                .any(|(_, current)| current.kind() == &K::TakeStatement);
        let witness_count = source
            .arena()
            .iter()
            .filter(|(_, current)| current.kind() == &K::TakeStatement)
            .map(|(_, current)| current.children().len() / 2)
            .sum::<usize>();
        let groups = source
            .arena()
            .iter()
            .filter(|(_, current)| current.kind() == &K::ParenthesizedTerm)
            .collect::<Vec<_>>();
        let enumerations = source
            .arena()
            .iter()
            .filter(|(_, current)| current.kind() == &K::SetEnumeration)
            .map(|(id, _)| id)
            .collect::<Vec<_>>();
        let witness_enumeration = match enumerations.as_slice() {
            [] => None,
            [enumeration] if witness_reserved && !assumption_reserved && groups.is_empty() => {
                let mut takes = source
                    .arena()
                    .iter()
                    .filter(|(_, current)| current.kind() == &K::TakeStatement);
                let (_, take) = takes.next().ok_or_else(invalid)?;
                let [_, witness, _] = take.children() else {
                    return Err(invalid());
                };
                let operand = match node(*witness)?.children() {
                    [operand] | [_, _, operand] => operand,
                    _ => return Err(invalid()),
                };
                let [term] = node(*operand)?.children() else {
                    return Err(invalid());
                };
                let [open, contents @ .., close] = node(*enumeration)?.children() else {
                    return Err(invalid());
                };
                let mut elements = Vec::new();
                for (index, child) in contents.iter().enumerate() {
                    if index % 2 == 0 {
                        elements.push(*child);
                    } else if !matches!(node(*child)?.kind(), K::Token(token) if token.kind == SurfaceTokenKind::ReservedSymbol && token.text.as_ref() == ",")
                    {
                        return Err(invalid());
                    }
                }
                if !contents.is_empty() && contents.len() % 2 == 0 {
                    return Err(invalid());
                }
                if takes.next().is_some()
                    || witness_count != 1
                    || node(*witness)?.kind() != &K::Witness
                    || node(*operand)?.kind() != &K::TermExpression
                    || term != enumeration
                    || !matches!(node(*open)?.kind(), K::Token(token) if token.kind == SurfaceTokenKind::ReservedSymbol && token.text.as_ref() == "{")
                    || !matches!(node(*close)?.kind(), K::Token(token) if token.kind == SurfaceTokenKind::ReservedSymbol && token.text.as_ref() == "}")
                {
                    return Err(invalid());
                }
                Some((*operand, *enumeration, elements))
            }
            _ => return Err(invalid()),
        };
        let choices = source
            .arena()
            .iter()
            .filter(|(_, current)| current.kind() == &K::ChoiceTerm)
            .map(|(id, _)| id)
            .collect::<Vec<_>>();
        let witness_choice = match choices.as_slice() {
            [] => None,
            [choice]
                if witness_reserved
                    && !assumption_reserved
                    && groups.is_empty()
                    && enumerations.is_empty() =>
            {
                let mut takes = source
                    .arena()
                    .iter()
                    .filter(|(_, current)| current.kind() == &K::TakeStatement);
                let (_, take) = takes.next().ok_or_else(invalid)?;
                let [_, witness, _] = take.children() else {
                    return Err(invalid());
                };
                let operand = match node(*witness)?.children() {
                    [operand] | [_, _, operand] => operand,
                    _ => return Err(invalid()),
                };
                let [term] = node(*operand)?.children() else {
                    return Err(invalid());
                };
                let [keyword, target] = node(*choice)?.children() else {
                    return Err(invalid());
                };
                let [head] = node(*target)?.children() else {
                    return Err(invalid());
                };
                let [token] = node(*head)?.children() else {
                    return Err(invalid());
                };
                if takes.next().is_some()
                    || witness_count != 1
                    || node(*witness)?.kind() != &K::Witness
                    || node(*operand)?.kind() != &K::TermExpression
                    || term != choice
                    || node(*target)?.kind() != &K::TypeExpression
                    || node(*head)?.kind() != &K::TypeHead
                    || !matches!(node(*keyword)?.kind(), K::Token(token) if token.kind == SurfaceTokenKind::ReservedWord && token.text.as_ref() == "the")
                    || !matches!(node(*token)?.kind(), K::Token(token) if token.kind == SurfaceTokenKind::ReservedWord && token.text.as_ref() == "set")
                {
                    return Err(invalid());
                }
                Some((*operand, *choice, *target, *head))
            }
            _ => return Err(invalid()),
        };
        let mut parenthesized_witness = Vec::new();
        if !groups.is_empty() {
            if !witness_reserved || witness_count != 1 {
                return Err(invalid());
            }
            let mut takes = source
                .arena()
                .iter()
                .filter(|(_, current)| current.kind() == &K::TakeStatement);
            let (_, take) = takes.next().ok_or_else(invalid)?;
            let [_, witness, _] = take.children() else {
                return Err(invalid());
            };
            let [operand] = node(*witness)?.children() else {
                return Err(invalid());
            };
            let [group] = node(*operand)?.children() else {
                return Err(invalid());
            };
            if takes.next().is_some()
                || node(*witness)?.kind() != &K::Witness
                || node(*operand)?.kind() != &K::TermExpression
            {
                return Err(invalid());
            }
            let mut group = *group;
            for index in 0..groups.len() {
                let current = node(group)?;
                let [open, expression, close] = current.children() else {
                    return Err(invalid());
                };
                let [child] = node(*expression)?.children() else {
                    return Err(invalid());
                };
                if current.kind() != &K::ParenthesizedTerm
                    || parenthesized_witness
                        .iter()
                        .any(|(seen, _, _)| *seen == group)
                    || node(*expression)?.kind() != &K::TermExpression
                    || node(*child)?.kind()
                        != if index + 1 == groups.len() {
                            &K::TermReference
                        } else {
                            &K::ParenthesizedTerm
                        }
                    || !matches!(node(*open)?.kind(), K::Token(token) if token.kind == SurfaceTokenKind::ReservedSymbol && token.text.as_ref() == "(")
                    || !matches!(node(*close)?.kind(), K::Token(token) if token.kind == SurfaceTokenKind::ReservedSymbol && token.text.as_ref() == ")")
                {
                    return Err(invalid());
                }
                parenthesized_witness.push((group, *expression, *child));
                group = *child;
            }
        }
        let descendant_reserved = nested_reserved
            && source.arena().iter().any(|(_, current)| {
                current.kind() == &K::ConclusionStatement
                    && current.children().iter().any(|child| {
                        source
                            .arena()
                            .node(*child)
                            .is_some_and(|child| child.kind() == &K::ProofBlock)
                    })
            });
        let mut parents = BTreeMap::new();
        let mut headers = BTreeSet::new();
        for (id, current) in source.arena().iter() {
            if id != root {
                for child in current.children() {
                    if parents.insert(*child, id).is_some() {
                        return Err(invalid());
                    }
                }
            }
            if !reserved && matches!(current.kind(), K::TheoremItem | K::LemmaItem) {
                let header = match current.children() {
                    [_, _, _, header, _, _] if node(*header)?.kind() == &K::FormulaExpression => {
                        *header
                    }
                    [status, _, _, _, header, _]
                        if current.kind() == &K::TheoremItem
                            && matches!(node(*status)?.kind(), K::Token(token) if token.kind == SurfaceTokenKind::ReservedWord && matches!(token.text.as_ref(), "open" | "assumed" | "draft"))
                            && node(*header)?.kind() == &K::FormulaExpression =>
                    {
                        *header
                    }
                    _ => continue,
                };
                let mut cursor = header;
                for _ in 0..source.arena().len() {
                    let current = node(cursor)?;
                    cursor = match (current.kind(), current.children()) {
                        (K::FormulaExpression, [child])
                        | (K::ParenthesizedFormula, [_, child, _]) => *child,
                        (kind, _)
                            if matches!(
                                kind,
                                K::QuantifiedFormula(
                                    SurfaceQuantifierKind::Universal
                                        | SurfaceQuantifierKind::Existential
                                ) | K::PrefixFormula(SurfaceFormulaPrefixOperator::Not)
                            ) || matches!(kind, K::BinaryFormula(operator) if !operator.repeated) =>
                        {
                            headers.insert(header);
                            break;
                        }
                        _ => return Err(invalid()),
                    };
                }
            }
        }
        let mut header_nodes = BTreeSet::new();
        for (id, _) in source.arena().iter() {
            let mut cursor = id;
            for _ in 0..source.arena().len() {
                if headers.contains(&cursor) {
                    header_nodes.insert(id);
                    break;
                }
                let Some(parent) = parents.get(&cursor) else {
                    break;
                };
                cursor = *parent;
            }
        }
        let part = |id| match node(id)?.kind() {
            K::Token(token) => match token.kind {
                SurfaceTokenKind::Identifier if mizar_lexer::is_identifier(&token.text) => {
                    Ok("identifier".to_owned())
                }
                SurfaceTokenKind::ReservedWord
                    if [
                        "theorem", "lemma", "for", "be", "being", "set", "holds", "proof", "let",
                        "thus", "end", "by", "public", "private", "open", "assumed", "draft",
                    ]
                    .contains(&token.text.as_ref())
                        || (!reserved && token.text.as_ref() == "object")
                        || ((reserved || implicit) && token.text.as_ref() == "reserve")
                        || (assumption_reserved && token.text.as_ref() == "assume")
                        || (witness_reserved && token.text.as_ref() == "take")
                        || (witness_choice.is_some() && token.text.as_ref() == "the")
                        || (header_nodes.contains(&id)
                            && ["ex", "st", "or", "implies", "iff", "not"]
                                .contains(&token.text.as_ref())) =>
                {
                    Ok(token.text.to_string())
                }
                SurfaceTokenKind::ReservedSymbol
                    if [":", ";", ",", "="].contains(&token.text.as_ref())
                        || (witness_enumeration.is_some()
                            && ["{", "}"].contains(&token.text.as_ref()))
                        || (!parenthesized_witness.is_empty()
                            && ["(", ")"].contains(&token.text.as_ref()))
                        || (header_nodes.contains(&id)
                            && ["&", "(", ")"].contains(&token.text.as_ref())) =>
                {
                    Ok(token.text.to_string())
                }
                _ => Err(invalid()),
            },
            kind => Ok(format!("{kind:?}")),
        };
        let separated = |parts: &[&str], kind| {
            !parts.is_empty()
                && parts.len() % 2 == 1
                && parts
                    .iter()
                    .enumerate()
                    .all(|(index, part)| *part == if index % 2 == 0 { kind } else { "," })
        };
        let mut arena = Vec::new();
        let mut equalities = Vec::new();
        let mut header_formulas = BTreeSet::new();
        let mut atomic_targets = BTreeMap::new();
        for (id, current) in source.arena().iter() {
            let parts = current
                .children()
                .iter()
                .map(|child| part(*child))
                .collect::<Result<Vec<_>, _>>()?;
            let parts = parts.iter().map(String::as_str).collect::<Vec<_>>();
            if reserved && current.kind() != &K::Root {
                for pair in current.children().windows(2) {
                    if range(pair[0])?.end > range(pair[1])?.start {
                        return Err(invalid());
                    }
                }
            }
            let valid = match (current.kind(), parts.as_slice()) {
                (K::Token(_), []) => part(id).is_ok(),
                (K::Root, _) => {
                    id == root
                        && current
                            .children()
                            .iter()
                            .filter_map(|child| source.arena().node(*child))
                            .filter(|child| child.kind().is_structural())
                            .map(|child| child.kind())
                            .eq([&K::CompilationUnit])
                }
                (K::CompilationUnit, ["ItemList"]) => true,
                (K::ItemList, items) if reserved => items == ["ReserveItem", "TheoremItem"],
                (K::ReserveItem, ["reserve", "ReserveSegment", ";"])
                | (K::ReserveSegment, ["identifier", "for", "TypeExpression"])
                    if reserved =>
                {
                    true
                }
                (K::TheoremItem, ["theorem", "identifier", ":", "FormulaExpression", ";"])
                    if reserved =>
                {
                    true
                }
                (
                    K::TheoremItem,
                    [
                        "theorem",
                        "identifier",
                        ":",
                        "FormulaExpression",
                        "ProofBlock",
                        ";",
                    ],
                )
                | (K::ProofBlock, ["proof", "CompactStatement", "ConclusionStatement", "end"])
                | (K::ProofBlock, ["proof", "ConclusionStatement", "end"])
                | (K::CompactStatement, ["Proposition", "ProofBlock", ";"])
                | (K::Proposition, ["identifier", ":", "FormulaExpression"])
                | (K::ConclusionStatement, ["thus", "Proposition", "ProofBlock", ";"])
                    if nested_reserved =>
                {
                    true
                }
                (K::ProofBlock, ["proof", "AssumptionStatement", "ConclusionStatement", "end"])
                | (K::AssumptionStatement, ["assume", "Proposition", ";"])
                    if assumption_reserved =>
                {
                    true
                }
                (K::ProofBlock, ["proof", "TakeStatement", "ConclusionStatement", "end"])
                | (K::TakeStatement, ["take", "Witness", ";"])
                | (K::TakeStatement, ["take", "Witness", ",", "Witness", ";"])
                | (K::Witness, ["TermExpression"])
                | (K::Witness, ["identifier", "=", "TermExpression"])
                    if witness_reserved =>
                {
                    true
                }
                (K::ReserveItem, ["reserve", "ReserveSegment", ";"]) if implicit => true,
                (K::ReserveSegment, [names @ .., "for", "TypeExpression"]) if implicit => {
                    separated(names, "identifier")
                }
                (K::ItemList, items) if implicit => items
                    .iter()
                    .all(|item| matches!(*item, "ReserveItem" | "TheoremItem" | "LemmaItem")),
                (K::ItemList, items) => {
                    !items.is_empty()
                        && items.iter().all(|item| {
                            matches!(*item, "TheoremItem" | "LemmaItem" | "VisibleItem")
                        })
                }
                (K::VisibleItem, ["VisibilityMarker", "TheoremItem" | "LemmaItem"])
                | (K::VisibilityMarker, ["public" | "private"]) => true,
                (
                    K::TheoremItem,
                    [
                        "open" | "assumed" | "draft",
                        "theorem",
                        "identifier",
                        ":",
                        "FormulaExpression",
                        ";",
                    ],
                ) => !reserved && headers.contains(&current.children()[4]),
                (K::TheoremItem | K::LemmaItem, [keyword, rest @ ..]) => {
                    !reserved
                        && *keyword
                            == if current.kind() == &K::TheoremItem {
                                "theorem"
                            } else {
                                "lemma"
                            }
                        && rest == ["identifier", ":", "FormulaExpression", "ProofBlock", ";"]
                        && headers.contains(&current.children()[3])
                }
                (K::ProofBlock, ["proof", statements @ .., "end"]) => statements
                    .iter()
                    .all(|statement| matches!(*statement, "LetStatement" | "ConclusionStatement")),
                (K::LetStatement, ["let", segments @ .., ";"]) => {
                    separated(segments, "QualifiedVariableSegment")
                }
                (
                    K::QuantifierVariableSegment | K::QualifiedVariableSegment,
                    [names @ .., "be" | "being", "TypeExpression"],
                ) => separated(names, "identifier"),
                (K::QuantifierVariableSegment | K::QualifiedVariableSegment, names)
                    if implicit && separated(names, "identifier") =>
                {
                    true
                }
                (K::TypeExpression, ["TypeHead"])
                | (K::TypeHead, ["set" | "object"])
                | (K::TermExpression, ["TermReference"])
                | (K::TermReference, ["identifier"])
                | (K::Proposition, ["FormulaExpression"])
                | (K::ConclusionStatement, ["thus", "Proposition", ";"])
                | (K::ConclusionStatement, ["thus", "Proposition", "JustificationClause", ";"])
                | (K::JustificationClause, ["by", "ReferenceList"])
                | (K::ReferenceList, ["Reference"])
                | (K::Reference, ["identifier"])
                | (K::BuiltinPredicateApplication, ["TermExpression", "=", "TermExpression"]) => {
                    true
                }
                (K::TermExpression, ["ParenthesizedTerm"])
                | (K::ParenthesizedTerm, ["(", "TermExpression", ")"])
                    if !parenthesized_witness.is_empty() =>
                {
                    true
                }
                (K::TermExpression, ["SetEnumeration"]) => witness_enumeration
                    .as_ref()
                    .is_some_and(|(operand, _, _)| id == *operand),
                (K::SetEnumeration, _) => witness_enumeration
                    .as_ref()
                    .is_some_and(|(_, enumeration, _)| id == *enumeration),
                (K::TermExpression, ["ChoiceTerm"]) => {
                    witness_choice.is_some_and(|(operand, _, _, _)| id == operand)
                }
                (K::ChoiceTerm, ["the", "TypeExpression"]) => {
                    witness_choice.is_some_and(|(_, choice, _, _)| id == choice)
                }
                (
                    K::FormulaExpression,
                    [
                        "BuiltinPredicateApplication"
                        | "QuantifiedFormula(Universal)"
                        | "QuantifiedFormula(Existential)",
                    ],
                ) => !reserved || parts == ["BuiltinPredicateApplication"],
                (
                    kind,
                    [
                        "for",
                        segments @ ..,
                        "holds",
                        "BuiltinPredicateApplication" | "QuantifiedFormula(Universal)",
                    ]
                    | ["for", segments @ .., "QuantifiedFormula(Universal)"],
                ) if !header_nodes.contains(&id)
                    && format!("{kind:?}") == "QuantifiedFormula(Universal)" =>
                {
                    separated(segments, "QuantifierVariableSegment")
                }
                (K::QuantifiedFormula(kind), _) if header_nodes.contains(&id) => {
                    let (segments, restricted) = match (kind, parts.as_slice()) {
                        (
                            SurfaceQuantifierKind::Universal,
                            ["for", segments @ .., "st", _, "holds", _],
                        )
                        | (
                            SurfaceQuantifierKind::Universal,
                            [
                                "for",
                                segments @ ..,
                                "st",
                                _,
                                "QuantifiedFormula(Universal)" | "QuantifiedFormula(Existential)",
                            ],
                        ) => (segments, true),
                        (SurfaceQuantifierKind::Universal, ["for", segments @ .., "holds", _])
                        | (
                            SurfaceQuantifierKind::Universal,
                            [
                                "for",
                                segments @ ..,
                                "QuantifiedFormula(Universal)" | "QuantifiedFormula(Existential)",
                            ],
                        )
                        | (SurfaceQuantifierKind::Existential, ["ex", segments @ .., "st", _]) => {
                            (segments, false)
                        }
                        _ => return Err(invalid()),
                    };
                    separated(segments, "QuantifierVariableSegment")
                        && (!restricted
                            || header_formulas.contains(&current.children()[segments.len() + 2]))
                        && current
                            .children()
                            .last()
                            .is_some_and(|body| header_formulas.contains(body))
                }
                (K::FormulaExpression, [_]) if header_nodes.contains(&id) => {
                    header_formulas.contains(&current.children()[0])
                }
                (K::ParenthesizedFormula, ["(", "FormulaExpression", ")"])
                    if header_nodes.contains(&id) =>
                {
                    header_formulas.contains(&current.children()[1])
                }
                (K::PrefixFormula(SurfaceFormulaPrefixOperator::Not), ["not", _])
                    if header_nodes.contains(&id) =>
                {
                    header_formulas.contains(&current.children()[1])
                }
                (K::BinaryFormula(operator), [_, token, _]) if header_nodes.contains(&id) => {
                    !operator.repeated
                        && *token
                            == match operator.connective {
                                SurfaceFormulaConnective::And => "&",
                                SurfaceFormulaConnective::Or => "or",
                                SurfaceFormulaConnective::Implies => "implies",
                                SurfaceFormulaConnective::Iff => "iff",
                            }
                        && header_formulas.contains(&current.children()[0])
                        && header_formulas.contains(&current.children()[2])
                }
                _ => false,
            };
            if !valid {
                return Err(invalid());
            }
            if header_nodes.contains(&id)
                && matches!(
                    current.kind(),
                    K::FormulaExpression
                        | K::BuiltinPredicateApplication
                        | K::QuantifiedFormula(
                            SurfaceQuantifierKind::Universal | SurfaceQuantifierKind::Existential
                        )
                        | K::BinaryFormula(_)
                        | K::PrefixFormula(_)
                        | K::ParenthesizedFormula
                )
            {
                header_formulas.insert(id);
            }
            let atomic_target = match current.kind() {
                K::BuiltinPredicateApplication => Some(id),
                K::FormulaExpression => atomic_targets.get(&current.children()[0]).copied(),
                K::ParenthesizedFormula => atomic_targets.get(&current.children()[1]).copied(),
                _ => None,
            };
            if let Some(target) = atomic_target {
                atomic_targets.insert(id, target);
            }
            let kind = match current.kind() {
                K::TermReference => "source.term.variable-reference".to_owned(),
                K::ParenthesizedTerm => "source.term.parenthesized".to_owned(),
                K::ParenthesizedFormula if atomic_target.is_some() => {
                    "source.formula.atomic.parenthesized".to_owned()
                }
                K::SetEnumeration => "source.term.set.enumeration".to_owned(),
                K::ChoiceTerm => "source.term.set.choice".to_owned(),
                K::TypeExpression
                    if witness_choice.is_some_and(|(_, _, target, _)| id == target) =>
                {
                    "source.term.set.target-type".to_owned()
                }
                K::TypeHead if witness_choice.is_some_and(|(_, _, _, head)| id == head) => {
                    "source.term.set.target-type-head".to_owned()
                }
                K::BuiltinPredicateApplication => {
                    equalities.push(id);
                    "source.formula.atomic.equality".to_owned()
                }
                kind => format!("{kind:?}"),
            };
            arena.push(
                TypedNode::new(kind, current.origin().anchor().clone())
                    .with_resolved_node(id)
                    .with_children(
                        current
                            .children()
                            .iter()
                            .map(|id| TypedNodeId::new(id.index()))
                            .collect(),
                    ),
            );
        }
        let arena = TypedArena::try_new(Some(TypedNodeId::new(root.index())), arena)
            .map_err(|_| invalid())?;
        if reserved {
            use mizar_resolve::names::{
                SourceVariableBindingKind, SourceVariableReferenceKind, SourceVariableTypeRadix,
            };
            let [binding] = scope.bindings() else {
                return Err(invalid());
            };
            equalities.sort_by_key(|id| range(*id).map(|range| range.start).unwrap_or(usize::MAX));
            if equalities.len()
                != if witness_reserved {
                    2
                } else if assumption_reserved {
                    3
                } else if descendant_reserved {
                    5
                } else if nested_reserved {
                    4
                } else {
                    1
                }
            {
                return Err(invalid());
            }
            let mut operands = Vec::new();
            for equality in &equalities {
                operands.extend([
                    node(*equality)?.children()[0],
                    node(*equality)?.children()[2],
                ]);
            }
            let mut witness_names = 0;
            if witness_reserved {
                for (_, witness) in source
                    .arena()
                    .iter()
                    .filter(|(_, current)| current.kind() == &K::Witness)
                {
                    let operand = match witness.children() {
                        [operand] => *operand,
                        [name, _, operand] => {
                            if !matches!(node(*name)?.kind(), K::Token(token) if token.text.as_ref() != binding.spelling())
                            {
                                return Err(invalid());
                            }
                            witness_names += 1;
                            *operand
                        }
                        _ => return Err(invalid()),
                    };
                    if let Some((enumeration_operand, _, elements)) = &witness_enumeration
                        && operand == *enumeration_operand
                    {
                        operands.extend(elements.iter().copied());
                        continue;
                    }
                    if witness_choice
                        .is_some_and(|(choice_operand, _, _, _)| operand == choice_operand)
                    {
                        continue;
                    }
                    operands.push(match parenthesized_witness.first() {
                        Some((group, _, _)) if node(operand)?.children() == [*group] => {
                            parenthesized_witness.last().ok_or_else(invalid)?.1
                        }
                        _ => operand,
                    });
                }
            }
            operands.sort_by_key(|id| range(*id).map(|range| range.start).unwrap_or(usize::MAX));
            if operands.len() != scope.references().len() {
                return Err(invalid());
            }
            let segment = source
                .arena()
                .iter()
                .find(|(_, current)| current.kind() == &K::ReserveSegment)
                .map(|(_, current)| current)
                .ok_or_else(invalid)?;
            let binder = segment.children()[0];
            if binding.kind() != SourceVariableBindingKind::Reserve
                || source.resolved_node_for(binding.node()) != Some(binder)
                || range(binder)? != binding.range()
                || !matches!(node(binder)?.kind(), K::Token(token) if token.text.as_ref() == binding.spelling())
                || !binding.declared_type().is_some_and(|ty| {
                    ty.radix() == SourceVariableTypeRadix::Set && ty.attributes().is_empty()
                })
                || source
                    .arena()
                    .iter()
                    .filter(|(_, current)| {
                        matches!(current.kind(), K::Token(token) if token.kind == SurfaceTokenKind::Identifier)
                    })
                    .count()
                    != operands.len()
                        + witness_names
                        + if nested_reserved && !assumption_reserved && !witness_reserved {
                            4
                        } else {
                            2
                        }
            {
                return Err(invalid());
            }
            let mut seen = BTreeSet::new();
            for (ordinal, (operand, reference)) in
                operands.into_iter().zip(scope.references()).enumerate()
            {
                let term = node(operand)?.children()[0];
                let token = node(term)?.children()[0];
                if !seen.insert(reference.node())
                    || reference.kind() != SourceVariableReferenceKind::Term
                    || reference.binding() != binding.id()
                    || reference.ordinal() != ordinal
                    || reference.spelling() != binding.spelling()
                    || source.resolved_node_for(reference.node()) != Some(term)
                    || range(token)? != reference.range()
                    || binding.range().end > reference.range().start
                    || !matches!(node(token)?.kind(), K::Token(token) if token.text.as_ref() == binding.spelling())
                {
                    return Err(invalid());
                }
            }
        }
        if assumption_reserved || witness_reserved {
            for (kind, count) in [
                (&K::TheoremItem, 1),
                (&K::ProofBlock, 1),
                (&K::AssumptionStatement, usize::from(!witness_reserved)),
                (&K::TakeStatement, usize::from(witness_reserved)),
                (&K::Witness, witness_count),
                (&K::ConclusionStatement, 1),
                (&K::CompactStatement, 0),
                (&K::Reference, 0),
            ] {
                if source
                    .arena()
                    .iter()
                    .filter(|(_, node)| node.kind() == kind)
                    .count()
                    != count
                {
                    return Err(invalid());
                }
            }
            let theorem = source
                .arena()
                .iter()
                .find(|(_, node)| node.kind() == &K::TheoremItem)
                .map(|(_, node)| node)
                .ok_or_else(invalid)?;
            let [_, _, _, theorem_formula, proof, _] = theorem.children() else {
                return Err(invalid());
            };
            let [_, item, conclusion, _] = node(*proof)?.children() else {
                return Err(invalid());
            };
            let body = match node(*item)?.children() {
                [_, body, _] => *body,
                [_, named, _, unnamed, _]
                    if witness_reserved
                        && node(*named)?.kind() == &K::Witness
                        && node(*named)?.children().len() == 3
                        && node(*unnamed)?.kind() == &K::Witness
                        && node(*unnamed)?.children().len() == 1 =>
                {
                    *named
                }
                _ => return Err(invalid()),
            };
            let [_, conclusion_proposition, _] = node(*conclusion)?.children() else {
                return Err(invalid());
            };
            let [conclusion_formula] = node(*conclusion_proposition)?.children() else {
                return Err(invalid());
            };
            if node(*proof)?.kind() != &K::ProofBlock
                || node(*item)?.kind()
                    != if witness_reserved {
                        &K::TakeStatement
                    } else {
                        &K::AssumptionStatement
                    }
                || node(*conclusion)?.kind() != &K::ConclusionStatement
            {
                return Err(invalid());
            }
            let mut formula_sites = vec![*theorem_formula];
            if witness_reserved {
                if assumption_reserved || node(body)?.kind() != &K::Witness {
                    return Err(invalid());
                }
            } else {
                let [formula] = node(body)?.children() else {
                    return Err(invalid());
                };
                formula_sites.push(*formula);
            }
            formula_sites.push(*conclusion_formula);
            for (formula, equality) in formula_sites.into_iter().zip(&equalities) {
                if node(formula)?.kind() != &K::FormulaExpression
                    || node(formula)?.children() != [*equality]
                {
                    return Err(invalid());
                }
            }
        } else if nested_reserved {
            use mizar_resolve::{
                labels::{LabelProjectionSource, LabelReferenceScope},
                resolved_ast::{LabelKind, LabelResolution},
            };
            let theorem = source
                .arena()
                .iter()
                .find(|(_, current)| current.kind() == &K::TheoremItem)
                .map(|(_, current)| current)
                .ok_or_else(invalid)?;
            let [_, _, _, _, outer, _] = theorem.children() else {
                return Err(invalid());
            };
            let [_, compact, conclusion, _] = node(*outer)?.children() else {
                return Err(invalid());
            };
            let [proposition, inner, _] = node(*compact)?.children() else {
                return Err(invalid());
            };
            let [label, _, _] = node(*proposition)?.children() else {
                return Err(invalid());
            };
            let [_, inner_conclusion, _] = node(*inner)?.children() else {
                return Err(invalid());
            };
            let [_, _, _] = node(*inner_conclusion)?.children() else {
                return Err(invalid());
            };
            let [_, _, tail, _] = node(*conclusion)?.children() else {
                return Err(invalid());
            };
            let justification = if descendant_reserved {
                if node(*tail)?.kind() != &K::ProofBlock {
                    return Err(invalid());
                }
                let [_, descendant, _] = node(*tail)?.children() else {
                    return Err(invalid());
                };
                if node(*descendant)?.kind() != &K::ConclusionStatement {
                    return Err(invalid());
                }
                let [_, _, justification, _] = node(*descendant)?.children() else {
                    return Err(invalid());
                };
                *justification
            } else {
                *tail
            };
            if node(justification)?.kind() != &K::JustificationClause {
                return Err(invalid());
            }
            let reference_list = node(justification)?.children()[1];
            let citation = node(reference_list)?.children()[0];
            if node(*outer)?.kind() != &K::ProofBlock
                || node(*compact)?.kind() != &K::CompactStatement
                || node(*proposition)?.kind() != &K::Proposition
                || node(*inner)?.kind() != &K::ProofBlock
                || node(*inner_conclusion)?.kind() != &K::ConclusionStatement
                || node(*conclusion)?.kind() != &K::ConclusionStatement
                || source
                    .arena()
                    .iter()
                    .filter(|(_, current)| current.kind() == &K::ProofBlock)
                    .count()
                    != if descendant_reserved { 3 } else { 2 }
                || source
                    .arena()
                    .iter()
                    .filter(|(_, current)| current.kind() == &K::CompactStatement)
                    .count()
                    != 1
            {
                return Err(invalid());
            }
            let (actual_scope, labels, resolution) =
                mizar_resolve::symbols::source_proof_inputs(source, symbols)
                    .map_err(|_| invalid())?;
            let [candidate] = labels.references() else {
                return Err(invalid());
            };
            let [reference] = resolution.ids() else {
                return Err(invalid());
            };
            let projection = labels
                .projections()
                .iter()
                .find(|projection| projection.kind() == LabelKind::ProofStep)
                .ok_or_else(invalid)?;
            let LabelProjectionSource::CurrentModule {
                proof_scope: Some(_),
                visible_after_ordinal,
            } = projection.source()
            else {
                return Err(invalid());
            };
            let LabelReferenceScope::Unqualified {
                proof_scope: Some(_),
            } = candidate.scope()
            else {
                return Err(invalid());
            };
            let entry = resolution.table().get(*reference).ok_or_else(invalid)?;
            if actual_scope != *scope
                || labels.projections().len() != 2
                || resolution.index().len() != 2
                || !resolution.diagnostics().is_empty()
                || resolution.has_unresolved()
                || projection.declaration_range() != range(*label)?
                || projection.module() != source.module()
                || projection.visibility() != Visibility::Private
                || projection.export_status() != ExportStatus::LocalOnly
                || projection.origin().source_id() != source.source_id()
                || projection.origin().import_edge().is_some()
                || projection.origin().is_recovered()
                || *visible_after_ordinal >= candidate.ordinal()
                || candidate.site().node() != citation
                || candidate.site().range() != range(citation)?
                || entry.site() != candidate.site()
                || !matches!(node(*label)?.kind(), K::Token(token) if token.text.as_ref() == projection.primary_spelling())
                || !matches!(entry.resolution(), LabelResolution::Resolved(target) if target.origin() == projection.origin_path() && target.kind() == LabelKind::ProofStep)
            {
                return Err(invalid());
            }
        }
        let (bindings, native_primary) = if nested_reserved {
            let (bindings, primary) =
                SourcePrimaryTermProducer::build_from_original_reserved_statement_occurrences(
                    source,
                    symbols,
                    scope,
                    &arena,
                    parenthesized_witness
                        .iter()
                        .map(|(group, _, child)| {
                            Ok::<_, String>((
                                TypedSiteRef::Node(TypedNodeId::new(group.index())),
                                range(*group)?,
                                TypedSiteRef::Node(TypedNodeId::new(child.index())),
                            ))
                        })
                        .collect::<Result<Vec<_>, _>>()?,
                )
                .map_err(|error| error.to_string())?;
            (bindings, Some(primary))
        } else {
            (
                SourceVariableSemanticsChecker::occurrence_binding_env(scope),
                None,
            )
        };
        let site = |id: ResolvedNodeId| TypedSiteRef::Node(TypedNodeId::new(id.index()));
        let mut primary = SourcePrimaryTermHandoffInput {
            source_id: source.source_id(),
            module_id: source.module().clone(),
            terms: Vec::new(),
            references: Vec::new(),
            numeric_type_requests: Vec::new(),
        };
        let mut terms = Vec::new();
        for reference in scope.references() {
            let id = source
                .resolved_node_for(reference.node())
                .ok_or_else(invalid)?;
            let declaration = source
                .resolved_node_for(scope.bindings()[reference.binding().index()].node())
                .ok_or_else(invalid)?;
            if implicit
                && header_nodes.contains(&id)
                && scope.bindings()[reference.binding().index()].kind()
                    != SourceVariableBindingKind::Quantifier
            {
                return Err(invalid());
            }
            let ty = if let Some(ty) = default_types.get(&declaration) {
                *ty
            } else {
                source
                    .arena()
                    .iter()
                    .find(|(_, current)| {
                        matches!(
                            current.kind(),
                            K::QuantifierVariableSegment
                                | K::QualifiedVariableSegment
                                | K::ReserveSegment
                        ) && current.children().contains(&declaration)
                    })
                    .and_then(|(_, current)| current.children().last())
                    .copied()
                    .ok_or_else(invalid)?
            };
            let head = *node(ty)?.children().first().ok_or_else(invalid)?;
            let token = *node(head)?.children().first().ok_or_else(invalid)?;
            let spelling = part(token)?;
            let head = match spelling.as_str() {
                "set" => TypeHeadInput::BuiltinSet,
                "object" => TypeHeadInput::BuiltinObject,
                _ => return Err(invalid()),
            };
            let ordinal = terms.len();
            let context = match &native_primary {
                Some(primary) => primary
                    .terms()
                    .iter()
                    .find(|(_, term)| term.site() == &site(id))
                    .ok_or_else(invalid)?
                    .1
                    .context(),
                None => BindingContextId::new(0),
            };
            if native_primary.is_none() {
                primary.terms.push(SourcePrimaryTermInput {
                    site: site(id),
                    source_range: reference.range(),
                    source_ordinal: ordinal,
                    context,
                    recovery: SourcePrimaryTermRecovery::Normal,
                    spelling: reference.spelling().into(),
                    kind: SourcePrimaryTermKind::VariableReference,
                    role: SourcePrimaryTermRole::Value,
                    parent: None,
                });
            }
            let binding = BindingId::new(reference.binding().index());
            if native_primary.is_none() {
                primary.references.push(SourcePrimaryTermReferenceInput {
                    term: SourcePrimaryTermId::new(ordinal),
                    binding,
                    role: SourcePrimaryTermReferenceRole::Variable,
                });
            }
            terms.push(
                TermInput::new(site(id), context, reference.range(), TermKind::Variable)
                    .with_reference(TermReference::Binding(binding))
                    .with_result_type(TypeExpressionInput::new(
                        TypedSiteRef::Role {
                            node: TypedNodeId::new(ty.index()),
                            role: crate::typed_ast::TypeRole::new(format!(
                                "theorem.equality.use:{ordinal}"
                            )),
                        },
                        range(ty)?,
                        spelling,
                        head,
                    )),
            );
        }
        for (index, (group, _, child)) in parenthesized_witness.iter().rev().enumerate() {
            let child = terms
                .iter()
                .find(|term| term.site == site(*child))
                .ok_or_else(invalid)?;
            let mut result_type = child.result_type.clone().ok_or_else(invalid)?;
            result_type.site = TypedSiteRef::Role {
                node: result_type.site.node(),
                role: crate::typed_ast::TypeRole::new(if index == 0 {
                    "theorem.equality.parenthesized".to_owned()
                } else {
                    format!("theorem.equality.parenthesized:{index}")
                }),
            };
            terms.push(
                TermInput::new(
                    site(*group),
                    child.context,
                    range(*group)?,
                    TermKind::Parenthesized,
                )
                .with_result_type(result_type),
            );
        }
        let primary = match native_primary {
            Some(primary) => primary,
            None => {
                SourcePrimaryTermProducer::build_from_occurrences(primary, &bindings, &arena, scope)
                    .map_err(|error| error.to_string())?
            }
        };
        let set = if let Some(set_term) = witness_enumeration
            .as_ref()
            .map(|(_, term, _)| *term)
            .or_else(|| witness_choice.map(|(_, term, _, _)| term))
        {
            use crate::registration_resolution::{
                ExistentialGateBaseEvidence, ExistentialGateBaseEvidenceCoverage,
                ExistentialGateBaseEvidenceKind, ExistentialGateInput, ExistentialGateOutput,
                ExistentialGateStatus, RegistrationDatabase,
            };
            let (scopes, _) =
                mizar_resolve::symbols::source_proof_scope_maps(source, symbols, scope)?;
            let local = scopes
                .iter()
                .find(|(node, _)| source.resolved_node_for(**node) == Some(set_term))
                .map(|(_, local)| local)
                .ok_or_else(invalid)?;
            let proof = source
                .arena()
                .iter()
                .find(|(_, current)| current.kind() == &K::ProofBlock)
                .map(|(id, _)| id)
                .ok_or_else(invalid)?;
            let proof_range = range(proof)?;
            let mut contexts = bindings.contexts().iter().filter(|(_, context)| {
                context.layer == BindingContextLayer::Proof
                    && context.lexical_scope.as_ref() == Some(local)
                    && matches!(context.owner, BindingContextOwner::SourceStatement { source_range } if source_range == proof_range)
            });
            let (context, _) = contexts.next().ok_or_else(invalid)?;
            if contexts.next().is_some() {
                return Err(invalid());
            }
            if let Some((_, choice, target, head)) = witness_choice {
                let database = RegistrationDatabase::from_symbol_env(symbols, []);
                let gates = ExistentialGateOutput::evaluate(
                    &database,
                    [ExistentialGateInput::new(
                        site(choice),
                        range(choice)?,
                        "builtin.set",
                        "builtin.set",
                        [],
                    )
                    .with_base_evidence(ExistentialGateBaseEvidence::new(
                        ExistentialGateBaseEvidenceKind::BuiltinSet,
                        "builtin.set",
                        ExistentialGateBaseEvidenceCoverage::Builtin,
                    ))],
                );
                if gates.len() != 1
                    || !gates.diagnostics().is_empty()
                    || gates.iter().any(|gate| {
                        gate.status() != ExistentialGateStatus::Satisfied
                            || gate.registration().is_some()
                            || gate.base_evidence_kind()
                                != Some(ExistentialGateBaseEvidenceKind::BuiltinSet)
                            || gate.base_evidence_coverage()
                                != Some(ExistentialGateBaseEvidenceCoverage::Builtin)
                            || !gate.facts().is_empty()
                            || !gate.diagnostics().is_empty()
                    })
                {
                    return Err(invalid());
                }
                terms.push(
                    TermInput::new(site(choice), context, range(choice)?, TermKind::Choice)
                        .with_result_type(TypeExpressionInput::new(
                            site(target),
                            range(target)?,
                            "set",
                            TypeHeadInput::BuiltinSet,
                        )),
                );
                Some(
                    SourceSetTermProducer::build(
                        SourceSetTermHandoffInput {
                            source_id: source.source_id(),
                            module_id: source.module().clone(),
                            terms: vec![SourceSetTermInput {
                                site: site(choice),
                                source_range: range(choice)?,
                                source_ordinal: 0,
                                context,
                                recovery: SourceSetTermRecovery::Normal,
                                spelling: "the set".to_owned(),
                                kind: SourceSetTermKind::Choice,
                            }],
                            wrappers: Vec::new(),
                            generators: Vec::new(),
                            type_sites: vec![SourceSetTypeSiteInput {
                                owner: SourceSetTypeOwner::Term {
                                    term: SourceSetTermId::new(0),
                                    role: SourceSetTypeRole::ChoiceTarget,
                                },
                                site: site(target),
                                source_range: range(target)?,
                                spelling: "set".to_owned(),
                                head_site: site(head),
                                head_range: range(head)?,
                                head_spelling: "set".to_owned(),
                                context,
                                recovery: SourceSetTermRecovery::Normal,
                                head: SourceSetTypeHead::BuiltinSet,
                            }],
                            conditions: Vec::new(),
                            edges: Vec::new(),
                            requests: vec![
                                SourceSetRequestInput {
                                    term: SourceSetTermId::new(0),
                                    ordinal: 0,
                                    kind: SourceSetRequestKind::ChoiceNonempty,
                                    generator: None,
                                    type_site: Some(SourceSetTypeSiteId::new(0)),
                                },
                                SourceSetRequestInput {
                                    term: SourceSetTermId::new(0),
                                    ordinal: 1,
                                    kind: SourceSetRequestKind::ResultType,
                                    generator: None,
                                    type_site: None,
                                },
                            ],
                        },
                        &bindings,
                        &primary,
                        None,
                        None,
                        &arena,
                    )
                    .map_err(|error| error.to_string())?,
                )
            } else {
                let (_, enumeration, element) = witness_enumeration.ok_or_else(invalid)?;
                terms.push(
                    TermInput::new(
                        site(enumeration),
                        context,
                        range(enumeration)?,
                        TermKind::SetEnumeration,
                    )
                    .with_result_type(TypeExpressionInput::new(
                        site(enumeration),
                        range(enumeration)?,
                        "set",
                        TypeHeadInput::BuiltinSet,
                    )),
                );
                let mut spellings = Vec::new();
                let mut edges = Vec::new();
                for (ordinal, element) in element.into_iter().enumerate() {
                    let term = node(element)?.children()[0];
                    let (id, primary) = primary
                        .terms()
                        .iter()
                        .find(|(_, primary)| primary.site() == &site(term))
                        .ok_or_else(invalid)?;
                    spellings.push(primary.spelling());
                    edges.push(SourceSetEdgeInput {
                        term: SourceSetTermId::new(0),
                        ordinal,
                        role: SourceSetEdgeRole::EnumerationElement,
                        target: SourceSetTarget::Primary(id),
                    });
                }
                let spelling = if spellings.is_empty() {
                    "{ }".to_owned()
                } else {
                    format!("{{ {} }}", spellings.join(" , "))
                };
                Some(
                    SourceSetTermProducer::build(
                        SourceSetTermHandoffInput {
                            source_id: source.source_id(),
                            module_id: source.module().clone(),
                            terms: vec![SourceSetTermInput {
                                site: site(enumeration),
                                source_range: range(enumeration)?,
                                source_ordinal: 0,
                                context,
                                recovery: SourceSetTermRecovery::Normal,
                                spelling,
                                kind: SourceSetTermKind::Enumeration,
                            }],
                            wrappers: Vec::new(),
                            generators: Vec::new(),
                            type_sites: Vec::new(),
                            conditions: Vec::new(),
                            edges,
                            requests: vec![SourceSetRequestInput {
                                term: SourceSetTermId::new(0),
                                ordinal: 0,
                                kind: SourceSetRequestKind::ResultType,
                                generator: None,
                                type_site: None,
                            }],
                        },
                        &bindings,
                        &primary,
                        None,
                        None,
                        &arena,
                    )
                    .map_err(|error| error.to_string())?,
                )
            }
        } else {
            None
        };
        let primary_sites = primary
            .terms()
            .iter()
            .map(|(id, term)| (term.site().node(), id))
            .collect::<BTreeMap<_, _>>();
        let mut atomic = SourceAtomicFormulaHandoffInput {
            source_id: source.source_id(),
            module_id: source.module().clone(),
            formulas: Vec::new(),
            wrappers: Vec::new(),
            predicate_segments: Vec::new(),
            predicate_heads: Vec::new(),
            candidates: Vec::new(),
            type_sites: Vec::new(),
            attributes: Vec::new(),
            edges: Vec::new(),
            requests: Vec::new(),
        };
        equalities.sort_by_key(|id| range(*id).map(|range| range.start).unwrap_or(usize::MAX));
        let mut formulas = Vec::new();
        for id in equalities {
            let formula = SourceAtomicFormulaId::new(atomic.formulas.len());
            let left = node(node(id)?.children()[0])?.children()[0];
            let context = primary
                .terms()
                .get(*primary_sites.get(&site(left).node()).ok_or_else(invalid)?)
                .ok_or_else(invalid)?
                .context();
            let mut operands = Vec::new();
            let mut spellings = Vec::new();
            for (ordinal, child) in [node(id)?.children()[0], node(id)?.children()[2]]
                .into_iter()
                .enumerate()
            {
                let term = node(child)?.children()[0];
                let target = *primary_sites.get(&site(term).node()).ok_or_else(invalid)?;
                operands.push(site(term));
                spellings.push(primary.terms().get(target).ok_or_else(invalid)?.spelling());
                let edge = SourceAtomicEdgeId::new(atomic.edges.len());
                atomic.edges.push(SourceAtomicEdgeInput {
                    formula,
                    ordinal,
                    role: if ordinal == 0 {
                        SourceAtomicEdgeRole::BuiltinLeftOperand
                    } else {
                        SourceAtomicEdgeRole::BuiltinRightOperand
                    },
                    target: SourceAtomicTermTarget::Primary(target),
                });
                atomic.requests.push(SourceAtomicRequestInput {
                    formula,
                    ordinal,
                    kind: SourceAtomicRequestKind::OperandExpectedType,
                    edge: Some(edge),
                    candidate: None,
                    type_site: None,
                    attribute: None,
                });
            }
            atomic.formulas.push(SourceAtomicFormulaInput {
                site: site(id),
                source_range: range(id)?,
                source_ordinal: formula.index(),
                context,
                recovery: SourceAtomicFormulaRecovery::Normal,
                spelling: format!("{} = {}", spellings[0], spellings[1]),
                kind: SourceAtomicFormulaKind::Equality,
            });
            let mut cursor = id;
            let mut wrapper_spelling = atomic.formulas[formula.index()].spelling.clone();
            let mut wrappers = Vec::new();
            while let Some(parent) = parents.get(&cursor) {
                match node(*parent)?.kind() {
                    K::FormulaExpression => {}
                    K::ParenthesizedFormula => {
                        wrapper_spelling = format!("( {wrapper_spelling} )");
                        wrappers.push((*parent, wrapper_spelling.clone()));
                    }
                    _ => break,
                }
                cursor = *parent;
            }
            for (ordinal, (wrapper, spelling)) in wrappers.into_iter().rev().enumerate() {
                atomic.wrappers.push(SourceAtomicWrapperInput {
                    formula,
                    ordinal,
                    site: site(wrapper),
                    source_range: range(wrapper)?,
                    context,
                    recovery: SourceAtomicFormulaRecovery::Normal,
                    spelling,
                });
            }
            formulas.push(
                FormulaInput::new(site(id), context, range(id)?, FormulaKind::Equality)
                    .with_terms(operands),
            );
        }
        let atomic = SourceAtomicFormulaProducer::build(
            atomic,
            &bindings,
            symbols,
            &primary,
            None,
            None,
            set.as_ref(),
            &arena,
        )
        .map_err(|error| error.to_string())?;
        let inference = Self::default().infer(symbols, &bindings, terms, formulas);
        if !inference.diagnostics().is_empty()
            || !inference.candidate_sets().is_empty()
            || !inference.facts().is_empty()
            || inference.terms().len()
                != primary.terms().len() + set.as_ref().map_or(0, |set| set.terms().len())
            || inference.formulas().len() != atomic.formulas().len()
            || inference
                .type_entries()
                .iter()
                .any(|(_, entry)| entry.status != TypeStatus::Known)
            || inference
                .terms()
                .iter()
                .any(|(_, term)| term.status != TermStatus::Inferred || !term.deferred.is_empty())
            || inference.formulas().iter().any(|(_, formula)| {
                formula.status != FormulaStatus::Checked || !formula.deferred.is_empty()
            })
        {
            return Err(invalid());
        }
        let typed = TypedAst::try_new(TypedAstParts {
            source_id: source.source_id(),
            module_id: source.module().clone(),
            resolved_root: Some(root),
            source_context: None,
            source_type: None,
            source_attribute: None,
            nodes: arena,
            contexts: LocalTypeContextTable::new(),
            types: TypeTable::new(),
            facts: TypeFactTable::new(),
            coercions: CoercionTable::new(),
            initial_obligations: InitialObligationTable::new(),
            diagnostics: TypeDiagnosticTable::new(),
        })
        .and_then(|ast| ast.with_source_term(primary))
        .and_then(|ast| match set {
            Some(set) => ast.with_source_set_term(set),
            None => Ok(ast),
        })
        .and_then(|ast| ast.with_source_atomic_formula(atomic))
        .map_err(|error| error.to_string())?;
        Ok((bindings, inference, typed))
    }

    /// Retains original-source equality inference in its actual typed tables.
    pub fn check_source_theorem_equalities_with_typed_tables(
        source: &SurfaceResolvedArena,
        symbols: &SymbolEnv,
        scope: &ResolvedVariableScope,
    ) -> Result<
        (
            BindingEnv,
            TermFormulaInferenceOutput,
            crate::typed_ast::TypedAst,
        ),
        String,
    > {
        use crate::typed_ast::{TypedArena, TypedAst, TypedAstParts, TypingState};
        let (bindings, inference, original) =
            Self::check_source_theorem_equalities(source, symbols, scope)?;
        if source_theorem_implicit_type_sites(source, scope)?.is_empty()
            && scope
                .bindings()
                .iter()
                .any(|binding| binding.kind() == SourceVariableBindingKind::Reserve)
            && source
                .arena()
                .iter()
                .any(|(_, node)| node.kind() == &K::ProofBlock)
        {
            return Err("theorems.equality.unsupported_source_types".to_owned());
        }
        let invalid = || "theorems.equality.invalid_typed_association".to_owned();
        let mut nodes = original
            .nodes()
            .iter()
            .map(|(_, node)| node.clone())
            .collect::<Vec<_>>();
        for (_, term) in inference.terms().iter() {
            if term.status == TermStatus::Inferred {
                let entry = inference
                    .type_entries()
                    .get(term.type_entry)
                    .ok_or_else(invalid)?;
                if entry.owner != term.site {
                    return Err(invalid());
                }
                let node = nodes
                    .get_mut(term.site.node().index())
                    .ok_or_else(invalid)?;
                node.typing = TypingState::Successful;
                node.links.type_entry = Some(term.type_entry);
            }
        }
        for (_, formula) in inference.formulas().iter() {
            if formula.status == FormulaStatus::Checked {
                nodes
                    .get_mut(formula.site.node().index())
                    .ok_or_else(invalid)?
                    .typing = TypingState::Successful;
            }
        }
        let primary = original.source_term().cloned().ok_or_else(invalid)?;
        let atomic = original
            .source_atomic_formula()
            .cloned()
            .ok_or_else(invalid)?;
        let typed = TypedAst::try_new(TypedAstParts {
            source_id: original.source_id(),
            module_id: original.module_id().clone(),
            resolved_root: original.resolved_root(),
            source_context: original.source_context().cloned(),
            source_type: original.source_type().cloned(),
            source_attribute: original.source_attribute().cloned(),
            nodes: TypedArena::try_new(original.nodes().root(), nodes).map_err(|_| invalid())?,
            contexts: original.contexts().clone(),
            types: inference.type_entries().clone(),
            facts: inference.facts().clone(),
            coercions: original.coercions().clone(),
            initial_obligations: original.initial_obligations().clone(),
            diagnostics: inference.diagnostics().clone(),
        })
        .and_then(|ast| ast.with_source_term(primary))
        .and_then(|ast| ast.with_source_atomic_formula(atomic))
        .map_err(|error| error.to_string())?;
        Ok((bindings, inference, typed))
    }

    /// Retains genuine original-source variable and equality expression sites.
    pub fn check_source_theorem_equalities_with_expression_metadata(
        source: &SurfaceResolvedArena,
        symbols: &SymbolEnv,
        scope: &ResolvedVariableScope,
    ) -> Result<
        (
            BindingEnv,
            TermFormulaInferenceOutput,
            crate::typed_ast::TypedAst,
            Vec<crate::resolved_typed_ast::ExpressionMetadataInput>,
        ),
        String,
    > {
        use crate::resolved_typed_ast::{ExprId, ExpressionMetadataInput};
        let (bindings, inference, typed) =
            Self::check_source_theorem_equalities_with_typed_tables(source, symbols, scope)?;
        let invalid = || "theorems.equality.missing_expression_handoff".to_owned();
        let primary = typed.source_term().ok_or_else(invalid)?;
        let atomic = typed.source_atomic_formula().ok_or_else(invalid)?;
        let expressions = primary
            .terms()
            .iter()
            .map(|(_, term)| ExpressionMetadataInput {
                expr: ExprId::new(format!("source.theorem.term.{}", term.source_ordinal())),
                typed_site: term.site().clone(),
                local_context: None,
                cluster_facts: Vec::new(),
            })
            .chain(
                atomic
                    .formulas()
                    .iter()
                    .map(|(_, formula)| ExpressionMetadataInput {
                        expr: ExprId::new(format!(
                            "source.theorem.formula.{}",
                            formula.source_ordinal()
                        )),
                        typed_site: formula.site().clone(),
                        local_context: None,
                        cluster_facts: Vec::new(),
                    }),
            )
            .collect();
        Ok((bindings, inference, typed, expressions))
    }

    /// Links genuine lexical snapshots without changing flat inference or proof intake.
    pub fn check_source_theorem_equalities_with_local_contexts(
        source: &SurfaceResolvedArena,
        symbols: &SymbolEnv,
        scope: &ResolvedVariableScope,
    ) -> Result<
        (
            BindingEnv,
            TermFormulaInferenceOutput,
            crate::typed_ast::TypedAst,
            Vec<crate::resolved_typed_ast::ExpressionMetadataInput>,
        ),
        String,
    > {
        use crate::typed_ast::{TypedArena, TypedAst, TypedAstParts};
        let (bindings, inference, original, mut expressions) =
            Self::check_source_theorem_equalities_with_expression_metadata(source, symbols, scope)?;
        let lexical =
            SourceVariableSemanticsChecker::source_theorem_binding_env(source, symbols, scope)?;
        let (scopes, parents) =
            mizar_resolve::symbols::source_proof_scope_maps(source, symbols, scope)?;
        let invalid = || "theorems.equality.invalid_local_context_association".to_owned();
        let mut typed_for = BTreeMap::new();
        for (id, node) in original.nodes().iter() {
            if typed_for
                .insert(node.resolved_node.ok_or_else(invalid)?, id)
                .is_some()
            {
                return Err(invalid());
            }
        }
        let mut resolved_scopes = BTreeMap::new();
        for (node, local) in &scopes {
            let resolved = source.resolved_node_for(*node).ok_or_else(invalid)?;
            if !typed_for.contains_key(&resolved)
                || resolved_scopes.insert(resolved, local).is_some()
            {
                return Err(invalid());
            }
        }
        if resolved_scopes.len() != typed_for.len() {
            return Err(invalid());
        }
        let root = source.arena().root();
        let root_scope = *resolved_scopes.get(&root).ok_or_else(invalid)?;
        let mut contexts = LocalTypeContextTable::new();
        let mut local_ids = BTreeMap::new();
        let mut scope_ids = BTreeMap::new();
        for (binding_context, context) in lexical.contexts().iter() {
            let local = context.lexical_scope.as_ref().unwrap_or(root_scope);
            let parent = context
                .parent
                .map(|id| local_ids.get(&id).copied().ok_or_else(invalid))
                .transpose()?;
            let (owner, layer) = match (&context.owner, context.layer) {
                (BindingContextOwner::Module, BindingContextLayer::Module)
                    if context.parent.is_none() && context.lexical_scope.is_none() =>
                {
                    (
                        *typed_for.get(&root).ok_or_else(invalid)?,
                        TypeContextLayer::Module,
                    )
                }
                (owner, layer) => {
                    let (range, typed_layer) = match (owner, layer) {
                        (
                            BindingContextOwner::SourceFormula { source_range },
                            BindingContextLayer::Expression,
                        ) => (*source_range, TypeContextLayer::Expression),
                        (
                            BindingContextOwner::SourceStatement { source_range },
                            BindingContextLayer::Proof,
                        ) => (*source_range, TypeContextLayer::Proof),
                        _ => return Err(invalid()),
                    };
                    let mut matching = scopes.iter().filter_map(|(node, actual_scope)| {
                        let resolved = source.resolved_node_for(*node)?;
                        let actual = source.arena().node(resolved)?;
                        let kind_matches = matches!(
                            (actual.kind(), typed_layer),
                            (K::QuantifiedFormula(_), TypeContextLayer::Expression)
                                | (K::ProofBlock, TypeContextLayer::Proof)
                        );
                        (actual_scope == local
                            && kind_matches
                            && actual.origin().anchor() == &SourceAnchor::Range(range))
                            .then_some((*node, resolved))
                    });
                    let (node, resolved) = matching.next().ok_or_else(invalid)?;
                    if matching.next().is_some()
                        || parents
                            .get(&node)
                            .and_then(|node| scopes.get(node))
                            .and_then(|local| scope_ids.get(local))
                            .copied()
                            != parent
                    {
                        return Err(invalid());
                    }
                    (*typed_for.get(&resolved).ok_or_else(invalid)?, typed_layer)
                }
            };
            let mut own = Vec::new();
            for id in &context.bindings {
                let binding = lexical.bindings().get(*id).ok_or_else(invalid)?;
                let declaration_scope = match &binding.identity {
                    BinderIdentity::ResolverLocal { scope, .. } => scope,
                    BinderIdentity::ReservedVariable { .. } => root_scope,
                    _ => return Err(invalid()),
                };
                let ordinal = &binding.visible_after_ordinal;
                let declaration_range = &binding.declaration_range;
                let mut matching = scope.bindings().iter().filter(|declaration| {
                    declaration.scope() == declaration_scope
                        && declaration.range() == *declaration_range
                        && declaration.ordinal() == *ordinal
                });
                let declaration = matching.next().ok_or_else(invalid)?;
                if matching.next().is_some()
                    || binding.owner_context != binding_context
                    || declaration_scope != local
                    || scopes.get(&declaration.node()) != Some(declaration_scope)
                    || binding.declaration_range != declaration.range()
                {
                    return Err(invalid());
                }
                let resolved = source
                    .resolved_node_for(declaration.node())
                    .ok_or_else(invalid)?;
                own.push(BindingTypeRef::Site(TypedSiteRef::Node(
                    *typed_for.get(&resolved).ok_or_else(invalid)?,
                )));
            }
            let id = contexts.insert(LocalTypeContextDraft {
                owner: TypedSiteRef::Node(owner),
                parent,
                layer,
                bindings: own,
                introduced_assumptions: Vec::new(),
                visible_facts: Vec::new(),
                recovery: ContextRecoveryState::Normal,
            });
            local_ids.insert(binding_context, id);
            if scope_ids.insert(local.clone(), id).is_some() {
                return Err(invalid());
            }
        }
        let mut nodes = Vec::new();
        for (_, original_node) in original.nodes().iter() {
            let mut node = original_node.clone();
            let local = resolved_scopes
                .get(&node.resolved_node.ok_or_else(invalid)?)
                .ok_or_else(invalid)?;
            node.links.context = Some(*scope_ids.get(*local).ok_or_else(invalid)?);
            nodes.push(node);
        }
        let nodes = TypedArena::try_new(original.nodes().root(), nodes).map_err(|_| invalid())?;
        for expression in &mut expressions {
            expression.local_context = Some(
                nodes
                    .node(expression.typed_site.node())
                    .and_then(|node| node.links.context)
                    .ok_or_else(invalid)?,
            );
        }
        let primary = original.source_term().cloned().ok_or_else(invalid)?;
        let atomic = original
            .source_atomic_formula()
            .cloned()
            .ok_or_else(invalid)?;
        let typed = TypedAst::try_new(TypedAstParts {
            source_id: original.source_id(),
            module_id: original.module_id().clone(),
            resolved_root: original.resolved_root(),
            source_context: original.source_context().cloned(),
            source_type: original.source_type().cloned(),
            source_attribute: original.source_attribute().cloned(),
            nodes,
            contexts,
            types: original.types().clone(),
            facts: original.facts().clone(),
            coercions: original.coercions().clone(),
            initial_obligations: original.initial_obligations().clone(),
            diagnostics: original.diagnostics().clone(),
        })
        .and_then(|ast| ast.with_source_term(primary))
        .and_then(|ast| ast.with_source_atomic_formula(atomic))
        .map_err(|error| error.to_string())?;
        Ok((bindings, inference, typed, expressions))
    }

    /// Infers genuine original-source equalities under their lexical contexts.
    pub fn check_source_theorem_equalities_with_scoped_inference(
        source: &SurfaceResolvedArena,
        symbols: &SymbolEnv,
        scope: &ResolvedVariableScope,
    ) -> Result<
        (
            BindingEnv,
            TermFormulaInferenceOutput,
            crate::typed_ast::TypedAst,
            Vec<crate::resolved_typed_ast::ExpressionMetadataInput>,
        ),
        String,
    > {
        use crate::source_atomic_formula::*;
        use crate::source_term::*;
        use crate::typed_ast::{TypeRole, TypedArena, TypedAst, TypedAstParts, TypingState};
        let (_, original_inference, original, expressions) =
            Self::check_source_theorem_equalities_with_local_contexts(source, symbols, scope)?;
        let bindings =
            SourceVariableSemanticsChecker::source_theorem_binding_env(source, symbols, scope)?;
        let (scopes, _) = mizar_resolve::symbols::source_proof_scope_maps(source, symbols, scope)?;
        let invalid = || "theorems.equality.invalid_scoped_inference_association".to_owned();
        let context_for = |site: &TypedSiteRef| {
            let resolved = original
                .nodes()
                .node(site.node())
                .and_then(|node| node.resolved_node)
                .ok_or_else(invalid)?;
            let local = scopes
                .iter()
                .find(|(node, _)| source.resolved_node_for(**node) == Some(resolved))
                .map(|(_, local)| local)
                .ok_or_else(invalid)?;
            bindings
                .contexts()
                .iter()
                .find(|(_, row)| row.lexical_scope.as_ref() == Some(local))
                .map(|(id, _)| id)
                .ok_or_else(invalid)
        };
        let old_primary = original.source_term().ok_or_else(invalid)?;
        let primary_input = SourcePrimaryTermHandoffInput {
            source_id: old_primary.source_id(),
            module_id: old_primary.module_id().clone(),
            terms: old_primary
                .terms()
                .iter()
                .map(|(_, term)| {
                    Ok(SourcePrimaryTermInput {
                        site: term.site().clone(),
                        source_range: term.source_range(),
                        source_ordinal: term.source_ordinal(),
                        context: context_for(term.site())?,
                        recovery: term.recovery(),
                        spelling: term.spelling().into(),
                        kind: term.kind(),
                        role: term.role(),
                        parent: term.parent(),
                    })
                })
                .collect::<Result<Vec<_>, String>>()?,
            references: old_primary
                .references()
                .iter()
                .map(|(_, row)| SourcePrimaryTermReferenceInput {
                    term: row.term(),
                    binding: row.binding(),
                    role: row.role(),
                })
                .collect(),
            numeric_type_requests: old_primary
                .numeric_type_requests()
                .iter()
                .map(|(_, row)| SourceNumericTypeRequestInput {
                    term: row.term(),
                    owner: row.owner().clone(),
                    source_range: row.source_range(),
                    spelling: row.spelling().into(),
                    request_ordinal: row.request_ordinal(),
                })
                .collect(),
        };
        let primary = SourcePrimaryTermProducer::build_from_scoped_theorem_occurrences(
            primary_input,
            &bindings,
            original.nodes(),
            source,
            symbols,
            scope,
        )
        .map_err(|error| error.to_string())?;
        let default_types = source_theorem_implicit_type_sites(source, scope)?;
        let mut terms = Vec::new();
        for (_, reference) in primary.references().iter() {
            let term = primary.terms().get(reference.term()).ok_or_else(invalid)?;
            let resolved = original
                .nodes()
                .node(term.site().node())
                .and_then(|node| node.resolved_node)
                .ok_or_else(invalid)?;
            let actual = scope
                .references()
                .iter()
                .find(|actual| source.resolved_node_for(actual.node()) == Some(resolved))
                .ok_or_else(invalid)?;
            let declaration = scope
                .bindings()
                .get(actual.binding().index())
                .ok_or_else(invalid)?;
            let declaration_node = source
                .resolved_node_for(declaration.node())
                .ok_or_else(invalid)?;
            let ty = if let Some(ty) = default_types.get(&declaration_node) {
                *ty
            } else {
                source
                    .arena()
                    .iter()
                    .find(|(_, node)| {
                        matches!(
                            node.kind(),
                            K::QuantifierVariableSegment | K::QualifiedVariableSegment
                        ) && node.children().contains(&declaration_node)
                    })
                    .and_then(|(_, node)| node.children().last())
                    .copied()
                    .ok_or_else(invalid)?
            };
            let type_node = source.arena().node(ty).ok_or_else(invalid)?;
            let SourceAnchor::Range(type_range) = type_node.origin().anchor() else {
                return Err(invalid());
            };
            let head = source
                .arena()
                .node(*type_node.children().first().ok_or_else(invalid)?)
                .ok_or_else(invalid)?;
            let token = source
                .arena()
                .node(*head.children().first().ok_or_else(invalid)?)
                .ok_or_else(invalid)?;
            let K::Token(token) = token.kind() else {
                return Err(invalid());
            };
            let head = match token.text.as_ref() {
                "set" => TypeHeadInput::BuiltinSet,
                "object" => TypeHeadInput::BuiltinObject,
                _ => return Err(invalid()),
            };
            let type_site = TypedSiteRef::Role {
                node: original
                    .nodes()
                    .iter()
                    .find(|(_, node)| node.resolved_node == Some(ty))
                    .map(|(id, _)| id)
                    .ok_or_else(invalid)?,
                role: TypeRole::new(format!("theorem.equality.use:{}", term.source_ordinal())),
            };
            let (_, entry) = original_inference
                .type_entries()
                .iter()
                .find(|(_, entry)| entry.owner == type_site)
                .ok_or_else(invalid)?;
            terms.push(
                TermInput::new(
                    term.site().clone(),
                    term.context(),
                    term.source_range(),
                    TermKind::Variable,
                )
                .with_reference(TermReference::Binding(reference.binding()))
                .with_result_type(TypeExpressionInput::new(
                    entry.owner.clone(),
                    *type_range,
                    token.text.as_ref(),
                    head,
                )),
            );
        }
        let old_atomic = original.source_atomic_formula().ok_or_else(invalid)?;
        if !old_atomic.predicate_segments().is_empty()
            || !old_atomic.predicate_heads().is_empty()
            || !old_atomic.candidates().is_empty()
            || !old_atomic.type_sites().is_empty()
            || !old_atomic.attributes().is_empty()
        {
            return Err(invalid());
        }
        let mut atomic_input = SourceAtomicFormulaHandoffInput {
            source_id: old_atomic.source_id(),
            module_id: old_atomic.module_id().clone(),
            formulas: Vec::new(),
            wrappers: old_atomic
                .wrappers()
                .iter()
                .map(|(_, wrapper)| {
                    Ok(SourceAtomicWrapperInput {
                        formula: wrapper.formula(),
                        ordinal: wrapper.ordinal(),
                        site: wrapper.site().clone(),
                        source_range: wrapper.source_range(),
                        context: context_for(wrapper.site())?,
                        recovery: wrapper.recovery(),
                        spelling: wrapper.spelling().into(),
                    })
                })
                .collect::<Result<Vec<_>, String>>()?,
            predicate_segments: Vec::new(),
            predicate_heads: Vec::new(),
            candidates: Vec::new(),
            type_sites: Vec::new(),
            attributes: Vec::new(),
            edges: old_atomic
                .edges()
                .iter()
                .map(|(_, row)| SourceAtomicEdgeInput {
                    formula: row.formula(),
                    ordinal: row.ordinal(),
                    role: row.role(),
                    target: row.target(),
                })
                .collect(),
            requests: old_atomic
                .requests()
                .iter()
                .map(|(_, row)| SourceAtomicRequestInput {
                    formula: row.formula(),
                    ordinal: row.ordinal(),
                    kind: row.kind(),
                    edge: row.edge(),
                    candidate: row.candidate(),
                    type_site: row.type_site(),
                    attribute: row.attribute(),
                })
                .collect(),
        };
        let mut formulas = Vec::new();
        for (id, formula) in old_atomic.formulas().iter() {
            if formula.kind() != SourceAtomicFormulaKind::Equality {
                return Err(invalid());
            }
            let context = context_for(formula.site())?;
            atomic_input.formulas.push(SourceAtomicFormulaInput {
                site: formula.site().clone(),
                source_range: formula.source_range(),
                source_ordinal: formula.source_ordinal(),
                context,
                recovery: formula.recovery(),
                spelling: formula.spelling().into(),
                kind: formula.kind(),
            });
            let operands = old_atomic
                .edges()
                .iter()
                .filter(|(_, edge)| edge.formula() == id)
                .map(|(_, edge)| {
                    let SourceAtomicTermTarget::Primary(id) = edge.target() else {
                        return Err(invalid());
                    };
                    primary
                        .terms()
                        .get(id)
                        .map(|term| term.site().clone())
                        .ok_or_else(invalid)
                })
                .collect::<Result<Vec<_>, _>>()?;
            formulas.push(
                FormulaInput::new(
                    formula.site().clone(),
                    context,
                    formula.source_range(),
                    FormulaKind::Equality,
                )
                .with_terms(operands),
            );
        }
        let atomic = SourceAtomicFormulaProducer::build(
            atomic_input,
            &bindings,
            symbols,
            &primary,
            None,
            None,
            None,
            original.nodes(),
        )
        .map_err(|error| error.to_string())?;
        let inference = Self::default().infer(symbols, &bindings, terms, formulas);
        if inference.terms().len() != primary.terms().len()
            || inference.formulas().len() != atomic.formulas().len()
            || !inference.diagnostics().is_empty()
            || !inference.candidate_sets().is_empty()
            || !inference.facts().is_empty()
            || inference
                .type_entries()
                .iter()
                .any(|(_, row)| row.status != TypeStatus::Known)
            || inference
                .terms()
                .iter()
                .any(|(_, row)| row.status != TermStatus::Inferred || !row.deferred.is_empty())
            || inference
                .formulas()
                .iter()
                .any(|(_, row)| row.status != FormulaStatus::Checked || !row.deferred.is_empty())
        {
            return Err(invalid());
        }
        let mut nodes = original
            .nodes()
            .iter()
            .map(|(_, node)| node.clone())
            .collect::<Vec<_>>();
        for (_, term) in inference.terms().iter() {
            let entry = inference
                .type_entries()
                .get(term.type_entry)
                .ok_or_else(invalid)?;
            if entry.owner != term.site {
                return Err(invalid());
            }
            let node = nodes
                .get_mut(term.site.node().index())
                .ok_or_else(invalid)?;
            node.typing = TypingState::Successful;
            node.links.type_entry = Some(term.type_entry);
        }
        for (_, formula) in inference.formulas().iter() {
            nodes
                .get_mut(formula.site.node().index())
                .ok_or_else(invalid)?
                .typing = TypingState::Successful;
        }
        let typed = TypedAst::try_new(TypedAstParts {
            source_id: original.source_id(),
            module_id: original.module_id().clone(),
            resolved_root: original.resolved_root(),
            source_context: original.source_context().cloned(),
            source_type: original.source_type().cloned(),
            source_attribute: original.source_attribute().cloned(),
            nodes: TypedArena::try_new(original.nodes().root(), nodes).map_err(|_| invalid())?,
            contexts: original.contexts().clone(),
            types: inference.type_entries().clone(),
            facts: inference.facts().clone(),
            coercions: original.coercions().clone(),
            initial_obligations: original.initial_obligations().clone(),
            diagnostics: inference.diagnostics().clone(),
        })
        .and_then(|ast| ast.with_source_term(primary))
        .and_then(|ast| ast.with_source_atomic_formula(atomic))
        .map_err(|error| error.to_string())?;
        Ok((bindings, inference, typed, expressions))
    }

    /// Checks bounded predicate and means-functor statements without proof credit.
    pub fn check_source_predicate_statements(
        source: &SurfaceResolvedArena,
        symbols: &SymbolEnv,
        typed: &crate::typed_ast::TypedArena,
    ) -> Result<
        (
            BindingEnv,
            TermFormulaInferenceOutput,
            crate::typed_ast::TypedAst,
        ),
        String,
    > {
        use crate::source_application::*;
        use crate::source_atomic_formula::*;
        use crate::source_term::*;
        use crate::typed_ast::{TypedArena, TypedAst, TypedAstParts, TypedNode};
        let invalid = || "predicates.statement.unsupported_source_types".to_owned();
        mizar_resolve::symbols::validate_source_symbol_env(source, symbols)?;
        let node = |id| source.arena().node(id).ok_or_else(invalid);
        let range = |id| match node(id)?.origin().anchor() {
            SourceAnchor::Range(range) => Ok(*range),
            _ => Err(invalid()),
        };
        let root = source.arena().root();
        if typed.len() != source.arena().len()
            || typed.root() != Some(TypedNodeId::new(root.index()))
        {
            return Err(invalid());
        }
        for (id, current) in source.arena().iter() {
            let expected = TypedNode::new(
                format!("{:?}", current.kind()),
                current.origin().anchor().clone(),
            )
            .with_resolved_node(id)
            .with_children(
                current
                    .children()
                    .iter()
                    .map(|child| TypedNodeId::new(child.index()))
                    .collect(),
            );
            if typed.node(TypedNodeId::new(id.index())) != Some(&expected) {
                return Err(invalid());
            }
        }
        let parts = |id, kind: &K| {
            let current = node(id)?;
            if current.kind() != kind {
                return Err(invalid());
            }
            Ok(current.children())
        };
        let only = |id, kind: &K| {
            let [child] = parts(id, kind)? else {
                return Err(invalid());
            };
            Ok(*child)
        };
        let text = |id| match node(id)?.kind() {
            K::Token(token) => Ok(token.text.as_ref()),
            _ => Err(invalid()),
        };
        let identifier = |id| {
            if matches!(node(id)?.kind(), K::Token(token) if token.kind == SurfaceTokenKind::Identifier)
            {
                Ok(())
            } else {
                Err(invalid())
            }
        };
        let tokens = |pairs: &[(ResolvedNodeId, &str)]| {
            for (id, expected) in pairs {
                let kind = if expected.chars().all(|ch| ch.is_alphabetic() || ch == '_') {
                    SurfaceTokenKind::ReservedWord
                } else {
                    SurfaceTokenKind::ReservedSymbol
                };
                if !matches!(node(*id)?.kind(), K::Token(token) if token.kind == kind && token.text.as_ref() == *expected)
                {
                    return Err(invalid());
                }
            }
            Ok(())
        };
        let site = |id: ResolvedNodeId| TypedSiteRef::Node(TypedNodeId::new(id.index()));
        let formal = |id| resolve_template_formal(source, id).map_err(|_| invalid());
        let structural = node(root)?
            .children()
            .iter()
            .copied()
            .filter(|id| {
                !matches!(
                    source.arena().node(*id).map(|node| node.kind()),
                    Some(K::Token(_))
                )
            })
            .collect::<Vec<_>>();
        let [unit] = structural.as_slice() else {
            return Err(invalid());
        };
        let items = parts(only(*unit, &K::CompilationUnit)?, &K::ItemList)?;
        // The language prelude is selected by this distribution, never by an import
        // summary or Cargo package. Only fresh aliases of that one module are allowed
        // in this bounded source profile; all other import forms remain unsupported.
        let core_module = mizar_resolve::resolved_ast::ModuleId::language_core()?;
        if source.module().path().as_str() == "miz_core" {
            return Err(invalid());
        }
        let mut core_aliases = BTreeSet::from(["miz_core"]);
        let import_count = items
            .iter()
            .take_while(|id| node(**id).is_ok_and(|node| node.kind() == &K::ImportItem))
            .count();
        for import in &items[..import_count] {
            let [keyword, declaration, semi] = parts(*import, &K::ImportItem)? else {
                return Err(invalid());
            };
            tokens(&[(*keyword, "import"), (*semi, ";")])?;
            let [path, as_kw, alias] = parts(*declaration, &K::ImportAliasDecl)? else {
                return Err(invalid());
            };
            let target = only(only(*path, &K::ModulePath)?, &K::PathSegment)?;
            let alias = only(*alias, &K::PathSegment)?;
            identifier(target)?;
            identifier(alias)?;
            tokens(&[(*as_kw, "as")])?;
            if text(target)? != "miz_core" || !core_aliases.insert(text(alias)?) {
                return Err(invalid());
            }
        }
        let (block, operator, theorem) = match &items[import_count..] {
            [block, theorem] => (block, None, theorem),
            [block, operator, theorem] => (block, Some(*operator), theorem),
            _ => return Err(invalid()),
        };
        let equals_functor = operator.is_some();
        let functor = source
            .arena()
            .iter()
            .any(|(_, node)| matches!(node.kind(), K::FunctorDefinition));
        let means_functor = functor && !equals_functor;
        let (definition_kw, parameter, definition, end, semi, clauses) =
            match parts(*block, &K::DefinitionBlockItem)? {
                [kw, parameter, definition, end, semi] if !functor => {
                    (kw, parameter, definition, end, semi, Vec::new())
                }
                [kw, parameter, definition, existence, uniqueness, end, semi] if means_functor => (
                    kw,
                    parameter,
                    definition,
                    end,
                    semi,
                    vec![(*existence, "existence"), (*uniqueness, "uniqueness")],
                ),
                [kw, parameter, definition, coherence, end, semi] if equals_functor && functor => (
                    kw,
                    parameter,
                    definition,
                    end,
                    semi,
                    vec![(*coherence, "coherence")],
                ),
                _ => return Err(invalid()),
            };
        tokens(&[(*definition_kw, "definition"), (*end, "end"), (*semi, ";")])?;
        for (clause, spelling) in &clauses {
            let [keyword, semi] = parts(*clause, &K::CorrectnessCondition)? else {
                return Err(invalid());
            };
            tokens(&[(*keyword, spelling), (*semi, ";")])?;
        }
        let [let_kw, segment, semi] = parts(*parameter, &K::DefinitionParameter)? else {
            return Err(invalid());
        };
        tokens(&[(*let_kw, "let"), (*semi, ";")])?;
        let (parameters, parameter_type) = match parts(*segment, &K::QualifiedVariableSegment)? {
            [first, comma, second, be, ty] if !means_functor => {
                tokens(&[(*comma, ","), (*be, "be")])?;
                if text(*first)? == text(*second)? {
                    return Err(invalid());
                }
                (vec![*first, *second], ty)
            }
            [first, be, ty] if means_functor => {
                tokens(&[(*be, "be")])?;
                (vec![*first], ty)
            }
            _ => return Err(invalid()),
        };
        for binder in &parameters {
            identifier(*binder)?;
        }
        let (label, pattern, body, result_type) = if functor {
            let [
                func,
                label,
                colon,
                pattern,
                arrow,
                result,
                means,
                body,
                semi,
            ] = parts(*definition, &K::FunctorDefinition)?
            else {
                return Err(invalid());
            };
            tokens(&[
                (*func, "func"),
                (*colon, ":"),
                (*arrow, "->"),
                (*means, if equals_functor { "equals" } else { "means" }),
                (*semi, ";"),
            ])?;
            (*label, *pattern, body, Some(*result))
        } else {
            let [pred, label, colon, pattern, means, body, semi] =
                parts(*definition, &K::PredicateDefinition)?
            else {
                return Err(invalid());
            };
            tokens(&[
                (*pred, "pred"),
                (*colon, ":"),
                (*means, "means"),
                (*semi, ";"),
            ])?;
            (*label, *pattern, body, None)
        };
        identifier(label)?;
        let (head, loci, full_pattern) = if means_functor {
            let [head, arg] = parts(pattern, &K::FunctorPattern)? else {
                return Err(invalid());
            };
            if !matches!(node(*head)?.kind(), K::Token(token) if matches!(token.kind, SurfaceTokenKind::Identifier | SurfaceTokenKind::UserSymbol))
            {
                return Err(invalid());
            }
            (
                *head,
                vec![formal(*arg)?],
                format!("{} {}", text(*head)?, text(*arg)?),
            )
        } else {
            let [left, head, right] = parts(
                pattern,
                if equals_functor {
                    &K::FunctorPattern
                } else {
                    &K::PredicatePattern
                },
            )?
            else {
                return Err(invalid());
            };
            (
                *head,
                vec![formal(*left)?, formal(*right)?],
                format!("{} {} {}", text(*left)?, text(*head)?, text(*right)?),
            )
        };
        if let Some(operator) = operator {
            let [
                infix,
                open,
                spelling,
                comma,
                assoc,
                comma2,
                precedence,
                close,
                semi,
            ] = parts(operator, &K::OperatorDeclaration)?
            else {
                return Err(invalid());
            };
            tokens(&[
                (*infix, "infix_operator"),
                (*open, "("),
                (*comma, ","),
                (*assoc, "left"),
                (*comma2, ","),
                (*close, ")"),
                (*semi, ";"),
            ])?;
            let quoted = format!(
                "\"{}\"",
                text(head)?.replace('\\', "\\\\").replace('"', "\\\"")
            );
            if !matches!(node(head)?.kind(), K::Token(token) if token.kind == SurfaceTokenKind::UserSymbol)
                || !matches!(node(*spelling)?.kind(), K::Token(token) if token.kind == SurfaceTokenKind::StringLiteral && token.text.as_ref() == quoted)
                || !matches!(node(*precedence)?.kind(), K::Token(token) if token.kind == SurfaceTokenKind::Numeral && token.text.as_ref() == "80")
                || range(*block)?.end > range(operator)?.start
                || range(operator)?.end > range(*theorem)?.start
            {
                return Err(invalid());
            }
        }
        if (equals_functor && loci != parameters)
            || loci.iter().collect::<BTreeSet<_>>().len() != loci.len()
            || loci.iter().any(|locus| !parameters.contains(locus))
            || parameters
                .iter()
                .any(|binder| text(*binder).ok() == text(head).ok())
        {
            return Err(invalid());
        }
        let definition_anchor = node(*definition)?.origin().anchor();
        let predicate = symbols
            .symbols()
            .iter()
            .find(|entry| {
                entry.kind()
                    == if functor {
                        SymbolKind::Functor
                    } else {
                        SymbolKind::Predicate
                    }
                    && entry.origin().anchor() == definition_anchor
            })
            .ok_or_else(invalid)?;
        let declared = symbols
            .definitions()
            .by_symbol(predicate.symbol())
            .ok_or_else(invalid)?;
        if symbols.symbols().iter().count() != 2
            || symbols.definitions().iter().count() != 2
            || declared.kind()
                != if functor {
                    DefinitionKind::Functor
                } else {
                    DefinitionKind::Predicate
                }
            || declared.origin() != predicate.origin()
            || declared.contribution() != predicate.contribution()
            || declared.conflict().is_some()
            || predicate.primary_spelling() != full_pattern
            || predicate.notation_spelling() != Some(full_pattern.as_str())
            || declared.notation_shape() != Some(full_pattern.as_str())
            || !predicate.relations().is_empty()
        {
            return Err(invalid());
        }
        let body_root = only(
            only(
                *body,
                if equals_functor {
                    &K::TermDefiniens
                } else {
                    &K::FormulaDefiniens
                },
            )?,
            if equals_functor {
                &K::TermExpression
            } else {
                &K::FormulaExpression
            },
        )?;
        let (equality, negation) = if matches!(node(body_root)?.kind(), K::PrefixFormula(_)) {
            let [not, equality] = node(body_root)?.children() else {
                return Err(invalid());
            };
            tokens(&[(*not, "not")])?;
            (*equality, Some(body_root))
        } else {
            (body_root, None)
        };
        let nested = if format!("{:?}", node(body_root)?.kind()) == "QuantifiedFormula(Universal)" {
            let [for_kw, segment, st, premise, holds, conclusion] = node(body_root)?.children()
            else {
                return Err(invalid());
            };
            tokens(&[(*for_kw, "for"), (*st, "st"), (*holds, "holds")])?;
            let [binder, being, ty] = parts(*segment, &K::QuantifierVariableSegment)? else {
                return Err(invalid());
            };
            tokens(&[(*being, "being")])?;
            identifier(*binder)?;
            Some((*binder, *ty, *premise, *conclusion))
        } else {
            None
        };
        let [theorem_kw, theorem_label, colon, formula, proof, semi] =
            parts(*theorem, &K::TheoremItem)?
        else {
            return Err(invalid());
        };
        tokens(&[(*theorem_kw, "theorem"), (*colon, ":"), (*semi, ";")])?;
        identifier(*theorem_label)?;
        let theorem_anchor = node(*theorem)?.origin().anchor();
        if !symbols.symbols().iter().any(|entry| {
            entry.kind() == SymbolKind::Theorem && entry.origin().anchor() == theorem_anchor
        }) || range(*block)?.end > range(*theorem)?.start
        {
            return Err(invalid());
        }
        let quantified = only(*formula, &K::FormulaExpression)?;
        if format!("{:?}", node(quantified)?.kind()) != "QuantifiedFormula(Universal)" {
            return Err(invalid());
        }
        let [for_kw, quantifier_segment, holds, header_call] = node(quantified)?.children() else {
            return Err(invalid());
        };
        tokens(&[(*for_kw, "for"), (*holds, "holds")])?;
        let (header_binders, header_type) =
            match parts(*quantifier_segment, &K::QuantifierVariableSegment)? {
                [first, comma, second, being, ty] if equals_functor => {
                    tokens(&[(*comma, ","), (*being, "being")])?;
                    (vec![*first, *second], ty)
                }
                [binder, being, ty] if !equals_functor => {
                    tokens(&[(*being, "being")])?;
                    (vec![*binder], ty)
                }
                _ => return Err(invalid()),
            };
        for binder in &header_binders {
            identifier(*binder)?;
        }
        let [proof_kw, local, conclusion, end] = parts(*proof, &K::ProofBlock)? else {
            return Err(invalid());
        };
        tokens(&[(*proof_kw, "proof"), (*end, "end")])?;
        let [let_kw, local_segment, semi] = parts(*local, &K::LetStatement)? else {
            return Err(invalid());
        };
        tokens(&[(*let_kw, "let"), (*semi, ";")])?;
        let (proof_binders, proof_type) = match parts(*local_segment, &K::QualifiedVariableSegment)?
        {
            [first, comma, second, be, ty] if equals_functor => {
                tokens(&[(*comma, ","), (*be, "be")])?;
                (vec![*first, *second], ty)
            }
            [binder, be, ty] if !equals_functor => {
                tokens(&[(*be, "be")])?;
                (vec![*binder], ty)
            }
            _ => return Err(invalid()),
        };
        for binder in &proof_binders {
            identifier(*binder)?;
        }
        if equals_functor
            && (text(header_binders[0])? == text(header_binders[1])?
                || text(proof_binders[0])? == text(proof_binders[1])?)
        {
            return Err(invalid());
        }
        let [thus, proposition, semi] = parts(*conclusion, &K::ConclusionStatement)? else {
            return Err(invalid());
        };
        tokens(&[(*thus, "thus"), (*semi, ";")])?;
        let proof_call = only(only(*proposition, &K::Proposition)?, &K::FormulaExpression)?;
        let builtin = |id, owner| {
            let token = only(only(id, &K::TypeExpression)?, &K::TypeHead)?;
            let head = match text(token)? {
                "set" => TypeHeadInput::BuiltinSet,
                "object" => TypeHeadInput::BuiltinObject,
                _ => return Err(invalid()),
            };
            tokens(&[(token, text(token)?)])?;
            mizar_resolve::resolved_ast::BuiltinId::language_core(text(token)?)?;
            Ok(TypeExpressionInput::new(
                owner,
                range(id)?,
                text(token)?,
                head,
            ))
        };
        if builtin(*parameter_type, site(*parameter_type))?.head != TypeHeadInput::BuiltinSet {
            return Err(invalid());
        }
        if let Some((_, ty, _, _)) = nested
            && builtin(ty, site(ty))?.head != TypeHeadInput::BuiltinObject
        {
            return Err(invalid());
        }
        if functor
            && (nested.is_some()
                || negation.is_some()
                || builtin(
                    result_type.ok_or_else(invalid)?,
                    site(result_type.ok_or_else(invalid)?),
                )?
                .head
                    != TypeHeadInput::BuiltinSet
                || builtin(*header_type, site(*header_type))?.head != TypeHeadInput::BuiltinSet
                || builtin(*proof_type, site(*proof_type))?.head != TypeHeadInput::BuiltinSet)
        {
            return Err(invalid());
        }
        let mut table = BindingTable::new();
        let mut contexts = BindingContextTable::new();
        contexts.insert(BindingContextDraft {
            owner: BindingContextOwner::Module,
            parent: None,
            layer: BindingContextLayer::Module,
            lexical_scope: None,
            bindings: Vec::new(),
            visible_bindings: Vec::new(),
            recovery: BindingContextRecovery::Normal,
        });
        let mut identities = BTreeMap::new();
        for (index, (binders, ty, owner, kind, layer)) in [
            (
                parameters.clone(),
                *parameter_type,
                *block,
                BindingKind::DefinitionParameter,
                BindingContextLayer::Declaration,
            ),
            (
                header_binders,
                *header_type,
                quantified,
                BindingKind::QuantifierBinder,
                BindingContextLayer::Expression,
            ),
            (
                proof_binders,
                *proof_type,
                *proof,
                BindingKind::LetBinding,
                BindingContextLayer::Proof,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            // Primary-term binding events follow declaration order, independently
            // of the context table order used by the theorem and proof scopes.
            if index == 1
                && let Some((binder, ty, _, _)) = nested
            {
                let context = BindingContextId::new(4);
                let scope = LocalTermScope::new(vec![
                    u32::try_from(block.index()).map_err(|_| invalid())?,
                    u32::try_from(body_root.index()).map_err(|_| invalid())?,
                ]);
                let local =
                    LocalTermBinding::new(text(binder)?, scope, range(binder)?, table.len());
                let mut draft =
                    BindingDraft::from_local_term(context, BindingKind::QuantifierBinder, &local);
                draft.type_site = BindingTypeSite::Source(range(ty)?);
                let binding = table.insert(draft);
                identities.insert(binder, (binding, context, ty));
            }
            let context = BindingContextId::new(index + 1);
            let scope =
                LocalTermScope::new(vec![u32::try_from(owner.index()).map_err(|_| invalid())?]);
            let mut owned = Vec::new();
            for binder in binders {
                let local = LocalTermBinding::new(
                    text(binder)?,
                    scope.clone(),
                    range(binder)?,
                    table.len(),
                );
                let mut draft = BindingDraft::from_local_term(context, kind, &local);
                draft.type_site = BindingTypeSite::Source(range(ty)?);
                let binding = table.insert(draft);
                owned.push(binding);
                identities.insert(binder, (binding, context, ty));
            }
            contexts.insert(BindingContextDraft {
                owner: BindingContextOwner::SourceStatement {
                    source_range: range(owner)?,
                },
                parent: Some(BindingContextId::new(0)),
                layer,
                lexical_scope: Some(scope),
                bindings: owned.clone(),
                visible_bindings: owned,
                recovery: BindingContextRecovery::Normal,
            });
        }
        if let Some((binder, _, _, _)) = nested {
            let scope = LocalTermScope::new(vec![
                u32::try_from(block.index()).map_err(|_| invalid())?,
                u32::try_from(body_root.index()).map_err(|_| invalid())?,
            ]);
            let binding = identities[&binder].0;
            let mut visible = vec![identities[&parameters[0]].0, identities[&parameters[1]].0];
            visible.retain(|id| {
                table
                    .get(*id)
                    .is_some_and(|row| row.spelling != text(binder).unwrap_or_default())
            });
            visible.push(binding);
            contexts.insert(BindingContextDraft {
                owner: BindingContextOwner::SourceStatement {
                    source_range: range(body_root)?,
                },
                parent: Some(BindingContextId::new(1)),
                layer: BindingContextLayer::Expression,
                lexical_scope: Some(scope),
                bindings: vec![binding],
                visible_bindings: visible,
                recovery: BindingContextRecovery::Normal,
            });
        }
        let bindings = BindingEnv::try_new(BindingEnvParts {
            source_id: source.source_id(),
            module_id: source.module().clone(),
            contexts,
            bindings: table,
            diagnostics: BindingDiagnosticTable::new(),
        })
        .map_err(|_| invalid())?;
        let mut primary = SourcePrimaryTermHandoffInput {
            source_id: source.source_id(),
            module_id: source.module().clone(),
            terms: Vec::new(),
            references: Vec::new(),
            numeric_type_requests: Vec::new(),
        };
        let mut atomic = SourceAtomicFormulaHandoffInput {
            source_id: source.source_id(),
            module_id: source.module().clone(),
            formulas: Vec::new(),
            wrappers: Vec::new(),
            predicate_segments: Vec::new(),
            predicate_heads: Vec::new(),
            candidates: Vec::new(),
            type_sites: Vec::new(),
            attributes: Vec::new(),
            edges: Vec::new(),
            requests: Vec::new(),
        };
        let mut applications = SourceFunctorApplicationHandoffInput {
            source_id: source.source_id(),
            module_id: source.module().clone(),
            applications: Vec::new(),
            wrappers: Vec::new(),
            candidates: Vec::new(),
            arguments: Vec::new(),
            type_requests: Vec::new(),
        };
        let mut arena = typed
            .iter()
            .map(|(_, node)| node.clone())
            .collect::<Vec<_>>();
        let mut term_inputs = Vec::new();
        let mut formula_inputs = Vec::new();
        if equals_functor {
            let token = only(body_root, &K::TermReference)?;
            let declaration = formal(token)?;
            let (binding, context, ty) = *identities.get(&declaration).ok_or_else(invalid)?;
            if context != BindingContextId::new(1) {
                return Err(invalid());
            }
            primary.terms.push(SourcePrimaryTermInput {
                site: site(body_root),
                source_range: range(body_root)?,
                source_ordinal: 0,
                context,
                recovery: SourcePrimaryTermRecovery::Normal,
                spelling: text(token)?.into(),
                kind: SourcePrimaryTermKind::VariableReference,
                role: SourcePrimaryTermRole::Value,
                parent: None,
            });
            primary.references.push(SourcePrimaryTermReferenceInput {
                term: SourcePrimaryTermId::new(0),
                binding,
                role: SourcePrimaryTermReferenceRole::Variable,
            });
            arena[body_root.index()].kind = "source.term.variable-reference".into();
            term_inputs.push(
                TermInput::new(
                    site(body_root),
                    context,
                    range(body_root)?,
                    TermKind::Variable,
                )
                .with_reference(TermReference::Binding(binding))
                .with_result_type(builtin(ty, site(body_root))?),
            );
        }
        let mut formulas = if equals_functor {
            Vec::new()
        } else if let Some((_, _, premise, conclusion)) = nested {
            vec![
                (premise, BindingContextId::new(4)),
                (conclusion, BindingContextId::new(4)),
            ]
        } else {
            vec![(equality, BindingContextId::new(1))]
        };
        let body_count = formulas.len();
        formulas.extend([
            (*header_call, BindingContextId::new(2)),
            (proof_call, BindingContextId::new(3)),
        ]);
        for (ordinal, (formula, context)) in formulas.into_iter().enumerate() {
            let formula = if node(formula)?.kind() == &K::FormulaExpression {
                only(formula, &K::FormulaExpression)?
            } else {
                formula
            };
            let formula_id = SourceAtomicFormulaId::new(ordinal);
            let (operands, calls) = if ordinal < body_count || functor {
                let (left, operator, right, qualifier) = if nested.is_some()
                    && node(formula)?.kind() == &K::PredicateApplication
                {
                    let segment = only(formula, &K::PredicateApplication)?;
                    let [left, predicate_head, right] = parts(segment, &K::PredicateSegment)?
                    else {
                        return Err(invalid());
                    };
                    let [path, dot, operator] = parts(*predicate_head, &K::PredicateHead)? else {
                        return Err(invalid());
                    };
                    let qualifier = only(only(*path, &K::NamespacePath)?, &K::PathSegment)?;
                    identifier(qualifier)?;
                    tokens(&[(*dot, "."), (*operator, "in")])?;
                    (*left, *operator, *right, Some(text(qualifier)?))
                } else {
                    let [left, operator, right] = parts(formula, &K::BuiltinPredicateApplication)?
                    else {
                        return Err(invalid());
                    };
                    tokens(&[(*operator, if nested.is_some() { "in" } else { "=" })])?;
                    (*left, *operator, *right, None)
                };
                if nested.is_some() {
                    use mizar_resolve::{
                        names::{
                            BuiltinNameProjection, NameReferenceCandidate, SymbolNameResolver,
                        },
                        resolved_ast::{BuiltinId, NameResolution, ReferenceSite},
                    };
                    // This exact profile has one local predicate and one theorem.
                    // A same-spelling ordinary definition is outside it, not a
                    // second route to primitive membership.
                    if text(head)? == "in" {
                        return Err(invalid());
                    }
                    let key = BuiltinId::language_core("in")?;
                    let reference = ReferenceSite::new(operator, range(operator)?, "in");
                    let origin = node(operator)?.origin().clone();
                    let ordinal = range(operator)?.start;
                    let candidate = match qualifier {
                        None => NameReferenceCandidate::unqualified(reference, origin, ordinal),
                        Some(qualifier)
                            if core_aliases.contains(qualifier)
                                && !bindings
                                    .contexts()
                                    .get(context)
                                    .ok_or_else(invalid)?
                                    .visible_bindings
                                    .iter()
                                    .any(|id| {
                                        bindings
                                            .bindings()
                                            .get(*id)
                                            .is_some_and(|row| row.spelling == qualifier)
                                    }) =>
                        {
                            NameReferenceCandidate::qualified_module(
                                reference,
                                origin,
                                ordinal,
                                core_module.clone(),
                            )
                        }
                        Some(_) => {
                            NameReferenceCandidate::failed_namespace(reference, origin, ordinal)
                        }
                    };
                    let builtins = [BuiltinNameProjection::new(key.clone(), "in")];
                    let resolved = SymbolNameResolver::new(&[], &builtins).resolve(
                        source.module(),
                        &mizar_resolve::env::NamespacePath::new(source.module().path().as_str()),
                        &[candidate],
                    );
                    if !matches!(resolved.table().iter().next().map(|(_, row)| row.resolution()),
                        Some(NameResolution::ResolvedBuiltin(builtin)) if builtin.builtin() == &key)
                    {
                        return Err(invalid());
                    }
                }
                (vec![left, right], Vec::new())
            } else {
                let segments = parts(formula, &K::PredicateApplication)?;
                if segments.is_empty() {
                    return Err(invalid());
                }
                let mut operands = Vec::new();
                let mut calls = Vec::new();
                for (index, segment) in segments.iter().copied().enumerate() {
                    let segment_parts =
                        predicate_segment_parts(source, segment).ok_or_else(invalid)?;
                    let (left, call_head, right, negative) = match (index, segment_parts.as_slice())
                    {
                        (0, [left, head, right]) => (Some(*left), *head, *right, None),
                        (0, [left, verb, not, head, right]) => {
                            (Some(*left), *head, *right, Some((*verb, *not)))
                        }
                        (_, [head, right]) if index > 0 => (None, *head, *right, None),
                        (_, [verb, not, head, right]) if index > 0 => {
                            (None, *head, *right, Some((*verb, *not)))
                        }
                        _ => return Err(invalid()),
                    };
                    if let Some((verb, not)) = negative {
                        let spelling = text(verb)?;
                        if !matches!(spelling, "does" | "do") {
                            return Err(invalid());
                        }
                        tokens(&[(verb, spelling), (not, "not")])?;
                    }
                    let token = only(
                        only(only(call_head, &K::PredicateHead)?, &K::QualifiedSymbol)?,
                        &K::PathSegment,
                    )?;
                    if text(token)? != text(head)?
                        || range(*definition)?.end > range(formula)?.start
                    {
                        return Err(invalid());
                    }
                    if let Some(left) = left {
                        operands.push(left);
                    }
                    operands.push(right);
                    calls.push((segment, call_head, negative));
                }
                (operands, calls)
            };
            let operand_count = operands.len();
            let mut spellings = Vec::new();
            let mut operand_sites = Vec::new();
            let edge_start = atomic.edges.len();
            for (argument, expression) in operands.into_iter().enumerate() {
                let expression_term = only(expression, &K::TermExpression)?;
                let application = if functor && ordinal >= body_count {
                    match node(expression_term)?.kind() {
                        K::PrefixExpression(op)
                            if means_functor && op.spelling.as_ref() == text(head)? =>
                        {
                            let [callee, arg] = node(expression_term)?.children() else {
                                return Err(invalid());
                            };
                            Some((expression_term, *callee, vec![*arg]))
                        }
                        K::InfixExpression(op)
                            if equals_functor
                                && op.spelling.as_ref() == text(head)?
                                && op.precedence == 80
                                && op.associativity == SurfaceOperatorAssociativity::Left =>
                        {
                            let [left, callee, right] = node(expression_term)?.children() else {
                                return Err(invalid());
                            };
                            Some((expression_term, *callee, vec![*left, *right]))
                        }
                        _ => None,
                    }
                } else {
                    None
                };
                if let Some((_, callee, _)) = &application
                    && (text(*callee)? != text(head)?
                        || !matches!(node(*callee)?.kind(), K::Token(token) if matches!(token.kind, SurfaceTokenKind::Identifier | SurfaceTokenKind::UserSymbol)))
                {
                    return Err(invalid());
                }
                let terms = application
                    .as_ref()
                    .map_or_else(|| vec![expression_term], |(_, _, args)| args.clone());
                let mut argument_ids = Vec::new();
                let mut argument_spellings = Vec::new();
                for term in terms {
                    let is_it = means_functor
                        && ordinal < body_count
                        && matches!(node(term)?.kind(), K::ItTerm);
                    let token = only(term, if is_it { &K::ItTerm } else { &K::TermReference })?;
                    let (binding, binding_context, ty) = if is_it {
                        tokens(&[(token, "it")])?;
                        (None, context, result_type.ok_or_else(invalid)?)
                    } else {
                        let declaration = formal(token)?;
                        let (binding, binding_context, ty) =
                            identities.get(&declaration).ok_or_else(invalid)?;
                        (Some(*binding), *binding_context, *ty)
                    };
                    if binding_context != context
                        && !(context == BindingContextId::new(4)
                            && binding_context == BindingContextId::new(1))
                    {
                        return Err(invalid());
                    }
                    let source_ordinal = primary.terms.len();
                    let term_id = SourcePrimaryTermId::new(source_ordinal);
                    primary.terms.push(SourcePrimaryTermInput {
                        site: site(term),
                        source_range: range(term)?,
                        source_ordinal,
                        context,
                        recovery: SourcePrimaryTermRecovery::Normal,
                        spelling: text(token)?.into(),
                        kind: if is_it {
                            SourcePrimaryTermKind::It
                        } else {
                            SourcePrimaryTermKind::VariableReference
                        },
                        role: if is_it {
                            SourcePrimaryTermRole::CurrentDefinitionResult
                        } else {
                            SourcePrimaryTermRole::Value
                        },
                        parent: None,
                    });
                    if let Some(binding) = binding {
                        primary.references.push(SourcePrimaryTermReferenceInput {
                            term: term_id,
                            binding,
                            role: SourcePrimaryTermReferenceRole::Variable,
                        });
                    }
                    arena[term.index()].kind = if is_it {
                        "source.term.it"
                    } else {
                        "source.term.variable-reference"
                    }
                    .into();
                    let mut input = TermInput::new(
                        site(term),
                        context,
                        range(term)?,
                        if is_it {
                            TermKind::It
                        } else {
                            TermKind::Variable
                        },
                    )
                    .with_result_type(builtin(ty, site(term))?);
                    input.reference = binding.map(TermReference::Binding);
                    if ordinal >= body_count {
                        let expected = if functor {
                            *parameter_type
                        } else {
                            let expected = identities
                                .get(&loci[usize::from(argument != 0)])
                                .ok_or_else(invalid)?
                                .2;
                            if argument > 0
                                && argument + 1 < operand_count
                                && identities.get(&loci[0]).ok_or_else(invalid)?.2 != expected
                            {
                                return Err(invalid());
                            }
                            expected
                        };
                        let target = TypedSiteRef::Role {
                            node: TypedNodeId::new(term.index()),
                            role: if functor {
                                "functor.formal-type"
                            } else {
                                "predicate.formal-type"
                            }
                            .into(),
                        };
                        input = input.with_expected_type(builtin(expected, target)?);
                    }
                    if ordinal < body_count && nested.is_some() {
                        input = input.with_expected_type(TypeExpressionInput::new(
                            TypedSiteRef::Role {
                                node: TypedNodeId::new(term.index()),
                                role: "membership.operand-type".into(),
                            },
                            range(term)?,
                            if argument == 0 { "object" } else { "set" },
                            if argument == 0 {
                                TypeHeadInput::BuiltinObject
                            } else {
                                TypeHeadInput::BuiltinSet
                            },
                        ));
                    }
                    term_inputs.push(input);
                    argument_ids.push(term_id);
                    argument_spellings.push(text(token)?.to_owned());
                }
                let (target, spelling, operand_site) = if let Some((call, callee, _)) = application
                {
                    let id = SourceFunctorApplicationId::new(applications.applications.len());
                    let candidate = SourceFunctorCandidateId::new(applications.candidates.len());
                    let spelling = if equals_functor {
                        format!(
                            "{} {} {}",
                            argument_spellings[0],
                            text(head)?,
                            argument_spellings[1]
                        )
                    } else {
                        format!("{} {}", text(head)?, argument_spellings[0])
                    };
                    applications
                        .applications
                        .push(SourceFunctorApplicationInput {
                            site: site(call),
                            source_range: range(call)?,
                            source_ordinal: id.index(),
                            context,
                            recovery: SourceFunctorApplicationRecovery::Normal,
                            spelling: spelling.clone(),
                            kind: SourceFunctorApplicationKind::Symbolic,
                            form: if equals_functor {
                                SourceFunctorApplicationForm::Infix
                            } else {
                                SourceFunctorApplicationForm::Prefix
                            },
                            head_ordinal: usize::from(equals_functor),
                            head: SourceFunctorHeadSite::Single {
                                site: site(callee),
                                source_range: range(callee)?,
                                spelling: text(head)?.into(),
                            },
                        });
                    applications.candidates.push(SourceFunctorCandidateInput {
                        application: id,
                        ordinal: 0,
                        symbol: predicate.symbol().clone(),
                        contribution: predicate.contribution(),
                    });
                    for (ordinal, term_id) in argument_ids.iter().enumerate() {
                        applications.arguments.push(SourceFunctorArgumentInput {
                            application: id,
                            ordinal,
                            target: SourceFunctorArgumentTarget::Primary(*term_id),
                        });
                    }
                    for (request_ordinal, kind) in [
                        SourceFunctorTypeRequestKind::CandidateSignature,
                        SourceFunctorTypeRequestKind::ApplicationResultType,
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        applications
                            .type_requests
                            .push(SourceFunctorTypeRequestInput {
                                application: id,
                                candidate: (kind
                                    == SourceFunctorTypeRequestKind::CandidateSignature)
                                    .then_some(candidate),
                                request_ordinal,
                                kind,
                            });
                    }
                    arena[call.index()].kind = "source.term.functor-application.symbolic".into();
                    arena[callee.index()].kind = "source.term.functor-head.single".into();
                    term_inputs.push(
                        TermInput::new(
                            site(call),
                            context,
                            range(call)?,
                            TermKind::FunctorApplication,
                        )
                        .with_reference(TermReference::Symbol(predicate.symbol().clone()))
                        .with_result_type(builtin(result_type.ok_or_else(invalid)?, site(call))?),
                    );
                    (
                        SourceAtomicTermTarget::Application(id),
                        spelling,
                        site(call),
                    )
                } else {
                    (
                        SourceAtomicTermTarget::Primary(argument_ids[0]),
                        argument_spellings[0].clone(),
                        site(expression_term),
                    )
                };
                atomic.edges.push(SourceAtomicEdgeInput {
                    formula: formula_id,
                    ordinal: argument,
                    role: match (ordinal < body_count || functor, argument) {
                        (true, 0) => SourceAtomicEdgeRole::BuiltinLeftOperand,
                        (true, _) => SourceAtomicEdgeRole::BuiltinRightOperand,
                        (false, 0) => SourceAtomicEdgeRole::PredicateLeftArgument,
                        (false, _) if argument + 1 == operand_count => {
                            SourceAtomicEdgeRole::PredicateRightArgument
                        }
                        (false, _) => SourceAtomicEdgeRole::PredicateChainBoundary,
                    },
                    target,
                });
                spellings.push(spelling);
                operand_sites.push(operand_site);
            }
            if functor {
                let edges = &atomic.edges[edge_start..];
                if ordinal < body_count {
                    if edges.iter().filter(|edge| matches!(edge.target, SourceAtomicTermTarget::Primary(id) if primary.terms[id.index()].kind == SourcePrimaryTermKind::It)).count() != 1 { return Err(invalid()); }
                } else if edges
                    .iter()
                    .filter(|edge| matches!(edge.target, SourceAtomicTermTarget::Application(_)))
                    .count()
                    != 1
                {
                    return Err(invalid());
                }
            }
            let mut predicate_spellings = Vec::new();
            for (segment_ordinal, (segment, call_head, negative)) in calls.into_iter().enumerate() {
                let head_id = SourcePredicateHeadId::new(atomic.predicate_heads.len());
                let candidate = SourcePredicateCandidateId::new(atomic.candidates.len());
                let polarity = if let Some((does, not)) = negative {
                    arena[does.index()].kind =
                        "source.formula.atomic.predicate-negation-verb".into();
                    arena[not.index()].kind = "source.formula.atomic.predicate-negation-not".into();
                    SourcePredicateSegmentPolarityInput::Negative {
                        verb_site: site(does),
                        verb_range: range(does)?,
                        verb_spelling: text(does)?.into(),
                        verb_recovery: SourceAtomicFormulaRecovery::Normal,
                        not_site: site(not),
                        not_range: range(not)?,
                        not_spelling: text(not)?.into(),
                        not_recovery: SourceAtomicFormulaRecovery::Normal,
                    }
                } else {
                    SourcePredicateSegmentPolarityInput::Positive
                };
                let mut spelling = if segment_ordinal == 0 {
                    format!("{} ", spellings[0])
                } else {
                    String::new()
                };
                if let Some((verb, _)) = negative {
                    spelling.push_str(text(verb)?);
                    spelling.push_str(" not ");
                }
                spelling.push_str(text(head)?);
                spelling.push(' ');
                spelling.push_str(&spellings[segment_ordinal + 1]);
                atomic.predicate_segments.push(SourcePredicateSegmentInput {
                    formula: formula_id,
                    ordinal: segment_ordinal,
                    site: site(segment),
                    source_range: range(segment)?,
                    context,
                    recovery: SourceAtomicFormulaRecovery::Normal,
                    spelling: spelling.clone(),
                    head: head_id,
                    polarity,
                    left_edge: SourceAtomicEdgeId::new(edge_start + segment_ordinal),
                    right_edge: SourceAtomicEdgeId::new(edge_start + segment_ordinal + 1),
                });
                atomic.predicate_heads.push(SourcePredicateHeadInput {
                    formula: formula_id,
                    site: site(call_head),
                    source_range: range(call_head)?,
                    context,
                    recovery: SourceAtomicFormulaRecovery::Normal,
                    spelling: text(head)?.into(),
                    left_arity: 1,
                    right_arity: 1,
                });
                atomic.candidates.push(SourcePredicateCandidateInput {
                    head: head_id,
                    ordinal: 0,
                    symbol: predicate.symbol().clone(),
                    contribution: predicate.contribution(),
                });
                atomic.requests.push(SourceAtomicRequestInput {
                    formula: formula_id,
                    ordinal: segment_ordinal,
                    kind: SourceAtomicRequestKind::PredicateCandidateSignature,
                    edge: None,
                    candidate: Some(candidate),
                    type_site: None,
                    attribute: None,
                });
                arena[segment.index()].kind = "source.formula.atomic.predicate-segment".into();
                arena[call_head.index()].kind = "source.formula.atomic.predicate-head".into();
                arena[formula.index()].kind = "source.formula.atomic.predicate".into();
                predicate_spellings.push(spelling);
            }
            let spelling = if !predicate_spellings.is_empty() {
                predicate_spellings.join(" ")
            } else {
                for (request_ordinal, argument) in (usize::from(nested.is_some())..2).enumerate() {
                    atomic.requests.push(SourceAtomicRequestInput {
                        formula: formula_id,
                        ordinal: request_ordinal,
                        kind: SourceAtomicRequestKind::OperandExpectedType,
                        edge: Some(SourceAtomicEdgeId::new(edge_start + argument)),
                        candidate: None,
                        type_site: None,
                        attribute: None,
                    });
                }
                formula_inputs.push(
                    FormulaInput::new(
                        site(formula),
                        context,
                        range(formula)?,
                        if nested.is_some() {
                            FormulaKind::Membership
                        } else {
                            FormulaKind::Equality
                        },
                    )
                    .with_terms(operand_sites),
                );
                if let Some(negation) = negation {
                    formula_inputs.push(FormulaInput::new(
                        site(negation),
                        context,
                        range(negation)?,
                        FormulaKind::Negation,
                    ));
                }
                arena[formula.index()].kind = if nested.is_some() {
                    "source.formula.atomic.membership"
                } else {
                    "source.formula.atomic.equality"
                }
                .into();
                format!(
                    "{} {} {}",
                    spellings[0],
                    if nested.is_some() { "in" } else { "=" },
                    spellings[1]
                )
            };
            atomic.formulas.push(SourceAtomicFormulaInput {
                site: site(formula),
                source_range: range(formula)?,
                source_ordinal: ordinal,
                context,
                recovery: SourceAtomicFormulaRecovery::Normal,
                spelling,
                kind: if ordinal < body_count || functor {
                    if nested.is_some() {
                        SourceAtomicFormulaKind::Membership
                    } else {
                        SourceAtomicFormulaKind::Equality
                    }
                } else {
                    SourceAtomicFormulaKind::PredicateApplication
                },
            });
        }
        let inference = Self::default().infer(symbols, &bindings, term_inputs, formula_inputs);
        if !inference.diagnostics().is_empty()
            || !inference.facts().is_empty()
            || !inference.candidate_sets().is_empty()
            || inference.terms().iter().count() != if !functor {
                source.arena().iter().filter(|(_, node)| node.kind() == &K::TermReference).count()
            } else if equals_functor { 9 } else { 2 * (body_count + 2) + if means_functor { 2 } else { 0 } }
            || inference.terms().iter().any(|(_, term)| {
                term.status != TermStatus::Inferred
                    || !term.deferred.is_empty()
                    || inference
                        .type_entries()
                        .get(term.type_entry)
                        .is_none_or(|entry| {
                            entry.status != TypeStatus::Known
                                || !matches!(entry.actual, TypeEntryActual::Known(actual)
                                    if term.context == BindingContextId::new(1) || term.kind == TermKind::FunctorApplication
                                        || entry.expected == Some(actual)
                                        || term.context == BindingContextId::new(4)
                                            && inference.normalized_types().get(actual).is_some_and(|ty| ty.head == TypeHeadRef::BuiltinSet)
                                            && entry.expected.and_then(|expected| inference.normalized_types().get(expected)).is_some_and(|ty| ty.head == TypeHeadRef::BuiltinObject))
                        })
            })
            || inference
                .formulas()
                .iter()
                .any(|(_, formula)| formula.status != FormulaStatus::Checked)
        {
            return Err(invalid());
        }
        let arena = TypedArena::try_new(typed.root(), arena).map_err(|_| invalid())?;
        let primary = SourcePrimaryTermProducer::build(primary, &bindings, &arena)
            .map_err(|error| format!("{error:?}"))?;
        let applications = if functor {
            Some(
                SourceFunctorApplicationProducer::build(
                    applications,
                    symbols,
                    &bindings,
                    &primary,
                    &arena,
                )
                .map_err(|error| format!("{error:?}"))?,
            )
        } else {
            None
        };
        let atomic = SourceAtomicFormulaProducer::build(
            atomic,
            &bindings,
            symbols,
            &primary,
            applications.as_ref(),
            None,
            None,
            &arena,
        )
        .map_err(|error| format!("{error:?}"))?;
        let ast = TypedAst::try_new(TypedAstParts {
            source_id: source.source_id(),
            module_id: source.module().clone(),
            resolved_root: Some(root),
            source_context: None,
            source_type: None,
            source_attribute: None,
            nodes: arena,
            contexts: LocalTypeContextTable::new(),
            types: TypeTable::new(),
            facts: TypeFactTable::new(),
            coercions: CoercionTable::new(),
            initial_obligations: InitialObligationTable::new(),
            diagnostics: TypeDiagnosticTable::new(),
        })
        .and_then(|ast| ast.with_source_term(primary))
        .and_then(|ast| {
            if let Some(applications) = applications {
                ast.with_source_application(applications)
            } else {
                Ok(ast)
            }
        })
        .and_then(|ast| ast.with_source_atomic_formula(atomic))
        .map_err(|error| format!("{error:?}"))?;
        Ok((bindings, inference, ast))
    }

    /// Checks the bounded binary set-functor body and records its unproved property request.
    pub fn check_source_functor_property(
        source: &SurfaceResolvedArena,
        symbols: &SymbolEnv,
        typed: &crate::typed_ast::TypedArena,
    ) -> Result<
        (
            BindingEnv,
            TermFormulaInferenceOutput,
            InitialObligationTable,
        ),
        String,
    > {
        use crate::binding_env::{BindingLookupResult, BindingLookupSite};
        let invalid = || "functors.property.unsupported_source_types".to_owned();
        mizar_resolve::symbols::validate_source_symbol_env(source, symbols)?;
        let node = |id| source.arena().node(id).ok_or_else(invalid);
        let range = |id| match node(id)?.origin().anchor() {
            SourceAnchor::Range(range) => Ok(*range),
            _ => Err(invalid()),
        };
        let root = source.arena().root();
        if typed.len() != source.arena().len()
            || typed.root() != Some(TypedNodeId::new(root.index()))
        {
            return Err(invalid());
        }
        let mut parents = BTreeMap::new();
        for (id, current) in source.arena().iter() {
            let span = range(id)?;
            let expected = crate::typed_ast::TypedNode::new(
                format!("{:?}", current.kind()),
                current.origin().anchor().clone(),
            )
            .with_resolved_node(id)
            .with_children(
                current
                    .children()
                    .iter()
                    .map(|child| TypedNodeId::new(child.index()))
                    .collect(),
            );
            if typed.node(TypedNodeId::new(id.index())) != Some(&expected) {
                return Err(invalid());
            }
            let mut end = span.start;
            for child in current.children() {
                let child_span = range(*child)?;
                if child_span.start < span.start
                    || child_span.end > span.end
                    || (id != root && child_span.start < end)
                {
                    return Err(invalid());
                }
                end = child_span.end;
                if !(id == root && matches!(node(*child)?.kind(), K::Token(_)))
                    && parents.insert(*child, id).is_some()
                {
                    return Err(invalid());
                }
            }
        }
        if source
            .arena()
            .iter()
            .any(|(id, _)| id != root && !parents.contains_key(&id))
        {
            return Err(invalid());
        }
        let parts = |id, kind: &K| {
            let current = node(id)?;
            if current.kind() != kind {
                return Err(invalid());
            }
            Ok(current.children())
        };
        let only = |id, kind: &K| {
            let [child] = parts(id, kind)? else {
                return Err(invalid());
            };
            Ok(*child)
        };
        let text = |id| match node(id)?.kind() {
            K::Token(token) => Ok(token.text.as_ref()),
            _ => Err(invalid()),
        };
        let tokens = |pairs: &[(ResolvedNodeId, &str)]| {
            for (id, expected) in pairs {
                let kind = if expected.chars().all(|ch| ch.is_alphabetic() || ch == '_') {
                    SurfaceTokenKind::ReservedWord
                } else {
                    SurfaceTokenKind::ReservedSymbol
                };
                if !matches!(node(*id)?.kind(), K::Token(token) if token.kind == kind && token.text.as_ref() == *expected)
                {
                    return Err(invalid());
                }
            }
            Ok(())
        };
        let site = |id: ResolvedNodeId| TypedSiteRef::Node(TypedNodeId::new(id.index()));
        let formal = |id| resolve_template_formal(source, id).map_err(|_| invalid());
        let structural = node(root)?
            .children()
            .iter()
            .copied()
            .filter(|id| {
                !matches!(
                    source.arena().node(*id).map(|node| node.kind()),
                    Some(K::Token(_))
                )
            })
            .collect::<Vec<_>>();
        let [unit] = structural.as_slice() else {
            return Err(invalid());
        };
        let [block, operator] = parts(only(*unit, &K::CompilationUnit)?, &K::ItemList)? else {
            return Err(invalid());
        };
        let [
            definition_kw,
            parameter,
            definition,
            coherence,
            property,
            end,
            semi,
        ] = parts(*block, &K::DefinitionBlockItem)?
        else {
            return Err(invalid());
        };
        tokens(&[(*definition_kw, "definition"), (*end, "end"), (*semi, ";")])?;
        let [let_kw, segment, semi] = parts(*parameter, &K::DefinitionParameter)? else {
            return Err(invalid());
        };
        tokens(&[(*let_kw, "let"), (*semi, ";")])?;
        let [first, comma, second, be, parameter_type] =
            parts(*segment, &K::QualifiedVariableSegment)?
        else {
            return Err(invalid());
        };
        tokens(&[(*comma, ","), (*be, "be")])?;
        let binders = [*first, *second];
        if text(*first)? == text(*second)? || binders.iter().any(|id| !matches!(node(*id).map(|node| node.kind()), Ok(K::Token(token)) if token.kind == SurfaceTokenKind::Identifier)) {
            return Err(invalid());
        }
        let [
            func,
            label,
            colon,
            pattern,
            arrow,
            result_type,
            equals,
            body,
            semi,
        ] = parts(*definition, &K::FunctorDefinition)?
        else {
            return Err(invalid());
        };
        tokens(&[
            (*func, "func"),
            (*colon, ":"),
            (*arrow, "->"),
            (*equals, "equals"),
            (*semi, ";"),
        ])?;
        if !matches!(node(*label)?.kind(), K::Token(token) if token.kind == SurfaceTokenKind::Identifier)
        {
            return Err(invalid());
        }
        let [left, head, right] = parts(*pattern, &K::FunctorPattern)? else {
            return Err(invalid());
        };
        let loci = [formal(*left)?, formal(*right)?];
        if loci[0] == loci[1] || loci.iter().any(|id| !binders.contains(id)) {
            return Err(invalid());
        }
        let [coherence_kw, semi] = parts(*coherence, &K::CorrectnessCondition)? else {
            return Err(invalid());
        };
        tokens(&[(*coherence_kw, "coherence"), (*semi, ";")])?;
        let [commutativity, proof, semi] = parts(*property, &K::PropertyClause)? else {
            return Err(invalid());
        };
        tokens(&[(*commutativity, "commutativity"), (*semi, ";")])?;
        let [proof_kw, conclusion, end] = parts(*proof, &K::ProofBlock)? else {
            return Err(invalid());
        };
        tokens(&[(*proof_kw, "proof"), (*end, "end")])?;
        let [thus, proposition, semi] = parts(*conclusion, &K::ConclusionStatement)? else {
            return Err(invalid());
        };
        tokens(&[(*thus, "thus"), (*semi, ";")])?;
        let thesis = only(only(*proposition, &K::Proposition)?, &K::FormulaExpression)?;
        if format!("{:?}", node(thesis)?.kind()) != "FormulaConstant(Thesis)" {
            return Err(invalid());
        }
        tokens(&[(only(thesis, node(thesis)?.kind())?, "thesis")])?;
        let [
            infix,
            open,
            spelling,
            comma,
            assoc,
            comma2,
            precedence,
            close,
            semi,
        ] = parts(*operator, &K::OperatorDeclaration)?
        else {
            return Err(invalid());
        };
        tokens(&[
            (*infix, "infix_operator"),
            (*open, "("),
            (*comma, ","),
            (*assoc, "left"),
            (*comma2, ","),
            (*close, ")"),
            (*semi, ";"),
        ])?;
        let quoted_head = format!(
            "\"{}\"",
            text(*head)?.replace('\\', "\\\\").replace('"', "\\\"")
        );
        if !matches!(node(*spelling)?.kind(), K::Token(token) if token.kind == SurfaceTokenKind::StringLiteral && token.text.as_ref() == quoted_head)
            || !matches!(node(*precedence)?.kind(), K::Token(token) if token.kind == SurfaceTokenKind::Numeral && token.text.as_ref() == "90")
        {
            return Err(invalid());
        }
        let mut owners = Vec::new();
        for (id, kind, definition_kind) in [
            (*definition, SymbolKind::Functor, DefinitionKind::Functor),
            (*property, SymbolKind::Attribute, DefinitionKind::Attribute),
        ] {
            let anchor = node(id)?.origin().anchor();
            let mut entries = symbols
                .symbols()
                .iter()
                .filter(|entry| entry.kind() == kind && entry.origin().anchor() == anchor);
            let entry = entries.next().ok_or_else(invalid)?;
            let declared = symbols
                .definitions()
                .by_symbol(entry.symbol())
                .ok_or_else(invalid)?;
            if entries.next().is_some()
                || declared.kind() != definition_kind
                || declared.origin() != entry.origin()
                || declared.contribution() != entry.contribution()
                || declared.conflict().is_some()
            {
                return Err(invalid());
            }
            owners.push(entry.symbol());
        }
        let builtin = |id, owner| -> Result<TypeExpressionInput, String> {
            tokens(&[(only(only(id, &K::TypeExpression)?, &K::TypeHead)?, "set")])?;
            Ok(TypeExpressionInput::new(
                owner,
                range(id)?,
                "set",
                TypeHeadInput::BuiltinSet,
            ))
        };
        let context = BindingContextId::new(1);
        let scope = LocalTermScope::new(vec![u32::try_from(block.index()).map_err(|_| invalid())?]);
        let mut table = BindingTable::new();
        let mut identities = BTreeMap::new();
        for binder in binders {
            let local = LocalTermBinding::new(
                text(binder)?,
                scope.clone(),
                range(binder)?,
                range(*parameter)?.end,
            );
            let mut draft =
                BindingDraft::from_local_term(context, BindingKind::DefinitionParameter, &local);
            draft.type_site = BindingTypeSite::Source(range(*parameter_type)?);
            identities.insert(binder, table.insert(draft));
        }
        let mut contexts = BindingContextTable::new();
        contexts.insert(BindingContextDraft {
            owner: BindingContextOwner::Module,
            parent: None,
            layer: BindingContextLayer::Module,
            lexical_scope: None,
            bindings: Vec::new(),
            visible_bindings: Vec::new(),
            recovery: BindingContextRecovery::Normal,
        });
        let owned = identities.values().copied().collect::<Vec<_>>();
        contexts.insert(BindingContextDraft {
            owner: BindingContextOwner::SourceStatement {
                source_range: range(*block)?,
            },
            parent: Some(BindingContextId::new(0)),
            layer: BindingContextLayer::Declaration,
            lexical_scope: Some(scope.clone()),
            bindings: owned.clone(),
            visible_bindings: owned,
            recovery: BindingContextRecovery::Normal,
        });
        let bindings = BindingEnv::try_new(BindingEnvParts {
            source_id: source.source_id(),
            module_id: source.module().clone(),
            contexts,
            bindings: table,
            diagnostics: BindingDiagnosticTable::new(),
        })
        .map_err(|_| invalid())?;
        let enumeration = only(only(*body, &K::TermDefiniens)?, &K::TermExpression)?;
        let [open, first, comma, second, close] = parts(enumeration, &K::SetEnumeration)? else {
            return Err(invalid());
        };
        tokens(&[(*open, "{"), (*comma, ","), (*close, "}")])?;
        let mut terms = Vec::new();
        for expression in [*first, *second] {
            let term = only(expression, &K::TermExpression)?;
            let token = only(term, &K::TermReference)?;
            let binding = *identities.get(&formal(token)?).ok_or_else(invalid)?;
            if bindings
                .lookup(&BindingLookupSite::new(
                    text(token)?,
                    context,
                    Some(scope.clone()),
                    range(token)?.start,
                ))
                .map_err(|_| invalid())?
                != BindingLookupResult::Local(binding)
            {
                return Err(invalid());
            }
            terms.push(
                TermInput::new(site(term), context, range(term)?, TermKind::Variable)
                    .with_reference(TermReference::Binding(binding))
                    .with_result_type(builtin(*parameter_type, site(term))?),
            );
        }
        // Enumeration has its own builtin-set rule; the written return type is only an expectation.
        terms.push(
            TermInput::new(
                site(enumeration),
                context,
                range(enumeration)?,
                TermKind::SetEnumeration,
            )
            .with_result_type(TypeExpressionInput::new(
                site(enumeration),
                range(enumeration)?,
                "set",
                TypeHeadInput::BuiltinSet,
            ))
            .with_expected_type(builtin(*result_type, site(*result_type))?),
        );
        let inference = Self::default().infer(symbols, &bindings, terms, []);
        if !inference.diagnostics().is_empty()
            || !inference.candidate_sets().is_empty()
            || !inference.facts().is_empty()
            || inference.terms().iter().count() != 3
        {
            return Err(invalid());
        }
        for (_, term) in inference.terms().iter() {
            let entry = inference
                .type_entries()
                .get(term.type_entry)
                .ok_or_else(invalid)?;
            let TypeEntryActual::Known(actual) = entry.actual else {
                return Err(invalid());
            };
            let ty = inference
                .normalized_types()
                .get(actual)
                .ok_or_else(invalid)?;
            if term.status != TermStatus::Inferred
                || !term.deferred.is_empty()
                || entry.status != TypeStatus::Known
                || ty.status != NormalizedTypeStatus::Known
                || ty.head != TypeHeadRef::BuiltinSet
                || ty.attributes != AttributeSet::empty()
                || !ty.args.is_empty()
                || (term.site == site(enumeration) && entry.expected != Some(actual))
            {
                return Err(invalid());
            }
        }
        let mut obligations = InitialObligationTable::new();
        obligations.insert(InitialObligationDraft {
            kind: InitialObligationKind::FunctorPropertyCorrectness,
            owner: site(*property),
            source_range: range(*property)?,
            assumptions: Vec::new(),
            goal: InitialObligationGoal::new(format!(
                "source.functor.property.request:functor={}:property={}:loci={},{}:body={}:type={}",
                owners[0].fqn().as_str(),
                property.index(),
                loci[0].index(),
                loci[1].index(),
                enumeration.index(),
                result_type.index()
            )),
            provenance: InitialObligationProvenance::new(format!(
                "source.functor.property:owner={}:node={}",
                owners[1].fqn().as_str(),
                property.index()
            )),
            status: InitialObligationStatus::Pending,
        });
        Ok((bindings, inference, obligations))
    }

    pub fn new(normalizer: TypeNormalizer) -> Self {
        Self { normalizer }
    }

    pub fn infer(
        &self,
        symbols: &SymbolEnv,
        binding_env: &BindingEnv,
        term_inputs: impl IntoIterator<Item = TermInput>,
        formula_inputs: impl IntoIterator<Item = FormulaInput>,
    ) -> TermFormulaInferenceOutput {
        let mut terms = term_inputs.into_iter().collect::<Vec<_>>();
        terms.sort_by_key(term_input_key);
        let mut formulas = formula_inputs.into_iter().collect::<Vec<_>>();
        formulas.sort_by_key(formula_input_key);

        let mut type_inputs = Vec::new();
        for term in &terms {
            term.collect_type_inputs(&mut type_inputs);
        }
        for formula in &formulas {
            formula.collect_type_inputs(&mut type_inputs);
        }
        let normalized = self.normalizer.normalize(symbols, type_inputs);
        let type_entries_by_site = type_entries_by_site(normalized.type_entries());

        let mut state = TermFormulaCheckingState {
            symbols,
            binding_env,
            normalized_types: normalized.normalized_types,
            terms: CheckedTermTable::new(),
            formulas: CheckedFormulaTable::new(),
            candidate_sets: OpenCandidateSetTable::new(),
            type_entries: normalized.type_entries,
            facts: TypeFactTable::new(),
            diagnostics: normalized.diagnostics,
            seen_terms: BTreeSet::new(),
            seen_formulas: BTreeSet::new(),
        };

        for term in terms {
            state.check_term(term, &type_entries_by_site);
        }
        for formula in formulas {
            state.check_formula(formula, &type_entries_by_site);
        }

        TermFormulaInferenceOutput {
            source_id: binding_env.source_id(),
            module_id: binding_env.module_id().clone(),
            normalized_types: state.normalized_types,
            terms: state.terms,
            formulas: state.formulas,
            candidate_sets: state.candidate_sets,
            type_entries: state.type_entries,
            facts: state.facts,
            diagnostics: state.diagnostics,
        }
    }

    pub fn try_infer(
        &self,
        symbols: &SymbolEnv,
        binding_env: &BindingEnv,
        term_inputs: impl IntoIterator<Item = TermInput>,
        formula_inputs: impl IntoIterator<Item = FormulaInput>,
    ) -> Result<TermFormulaInferenceOutput, TermFormulaInferenceError> {
        if symbols.module_id() != binding_env.module_id() {
            return Err(TermFormulaInferenceError::ModuleMismatch {
                symbols: symbols.module_id().clone(),
                bindings: binding_env.module_id().clone(),
            });
        }
        Ok(self.infer(symbols, binding_env, term_inputs, formula_inputs))
    }

    /// Runs the bounded Step 5C.7 type slice over authenticated checker input.
    ///
    /// The runner authenticates source inputs; this owner classifies qua types
    /// and requires the coercion checker's exact rejection before reporting narrowing.
    pub fn step5c7_type_detail_keys(
        &self,
        symbols: &SymbolEnv,
        binding_env: &BindingEnv,
        term_inputs: impl IntoIterator<Item = TermInput>,
        formula_inputs: impl IntoIterator<Item = FormulaInput>,
        choice_inhabited: Option<bool>,
        qua_inputs: impl IntoIterator<Item = CoercionInput>,
    ) -> Vec<String> {
        let terms = term_inputs.into_iter().collect::<Vec<_>>();
        let mut qua_inputs = qua_inputs.into_iter().collect::<Vec<_>>();
        let output = self.infer(symbols, binding_env, terms.clone(), formula_inputs);
        let well_formed = !output.diagnostics().iter().any(|(_, diagnostic)| {
            diagnostic.severity == TypeDiagnosticSeverity::Error
                || diagnostic.recovery == DiagnosticRecoveryState::Degraded
        }) && output
            .terms()
            .iter()
            .all(|(_, term)| !matches!(term.status, TermStatus::Error | TermStatus::Skipped))
            && output.formulas().iter().all(|(_, formula)| {
                !matches!(
                    formula.status,
                    FormulaStatus::Error | FormulaStatus::Skipped
                )
            });
        if !well_formed {
            return vec!["type_elaboration.checker.typed_ast_invalid".to_owned()];
        }
        let qua_invalid = (|| {
            if qua_inputs.len()
                != terms
                    .iter()
                    .filter(|term| term.kind == TermKind::SourceQua)
                    .count()
            {
                return None;
            }
            if qua_inputs.is_empty() {
                return Some(false);
            }
            if symbols.module_id() != binding_env.module_id() {
                return None;
            }
            let heads = output
                .terms()
                .iter()
                .map(|(_, term)| {
                    let entry = output.type_entries().get(term.type_entry)?;
                    let TypeEntryActual::Known(id) = entry.actual else {
                        return None;
                    };
                    let ty = output.normalized_types().get(id)?;
                    (term.status == TermStatus::Inferred
                        && ty.status == NormalizedTypeStatus::Known
                        && ty.args.is_empty()
                        && ty.attributes.is_empty())
                    .then_some((term.site.clone(), &ty.head))
                })
                .collect::<Option<BTreeMap<_, _>>>()?;
            let mut seen = BTreeSet::new();
            let mut rejected = 0;
            for input in &mut qua_inputs {
                let qua = terms
                    .iter()
                    .find(|term| term.site == input.site && term.kind == TermKind::SourceQua)?;
                let base = terms.iter().find(|term| {
                    Some(&term.site) == input.from_type.as_ref().map(|ty| &ty.site)
                        && term.kind == TermKind::Variable
                })?;
                let expected = CoercionInput::new(
                    qua.site.clone(),
                    qua.source_range,
                    CoercionRequestKind::SourceQua,
                    qua.result_type.clone()?,
                )
                .with_from_type(base.result_type.clone()?);
                if *input != expected
                    || !seen.insert(input.site.clone())
                    || !matches!(base.reference, Some(TermReference::Binding(_)))
                    || base.context != qua.context
                    || base.source_range.source_id != binding_env.source_id()
                    || input.source_range.source_id != binding_env.source_id()
                    || base.source_range.start < qua.source_range.start
                    || base.source_range.end > input.to_type.source_range.start
                    || input.to_type.source_range.end > qua.source_range.end
                {
                    return None;
                }
                match (heads.get(&base.site)?, heads.get(&qua.site)?) {
                    (
                        TypeHeadRef::BuiltinSet,
                        TypeHeadRef::BuiltinSet | TypeHeadRef::BuiltinObject,
                    )
                    | (TypeHeadRef::BuiltinObject, TypeHeadRef::BuiltinObject) => {
                        input.evidence = CoercionEvidence::StaticUpcast
                    }
                    (TypeHeadRef::BuiltinSet, TypeHeadRef::Structure(_)) => rejected += 1,
                    _ => return None,
                }
            }
            let checked = CoercionObligationChecker::default().check(
                symbols,
                output.facts(),
                qua_inputs.clone(),
                [],
            );
            if checked.coercions().len() != qua_inputs.len()
                || checked.diagnostics().len() != rejected
            {
                return None;
            }
            for input in &qua_inputs {
                let row = checked
                    .coercions()
                    .iter()
                    .find(|(_, row)| row.site == input.site)?
                    .1;
                if row.kind != CoercionKind::SourceQua {
                    return None;
                }
                if input.evidence == CoercionEvidence::Missing {
                    let CoercionProvenance::Recovery(id) = row.provenance else {
                        return None;
                    };
                    let diagnostic = checked.diagnostics().get(id)?;
                    if row.status != CoercionStatus::Rejected
                        || diagnostic.owner.as_ref() != Some(&input.site)
                        || diagnostic.source_range != input.source_range
                        || diagnostic.message_key != "checker.coercion.invalid_source_qua_target"
                    {
                        return None;
                    }
                } else if row.status != CoercionStatus::Candidate {
                    return None;
                }
            }
            Some(rejected != 0)
        })();
        if choice_inhabited == Some(false) {
            return vec!["terms.choice.missing_inhabitation".to_owned()];
        }
        match qua_invalid {
            None => return vec!["type_elaboration.checker.typed_ast_invalid".to_owned()],
            Some(true) => return vec!["terms.qua.invalid_narrowing".to_owned()],
            Some(false) => {}
        }
        Vec::new()
    }

    #[cfg(test)]
    pub(crate) fn infer_without_symbols_for_test(
        &self,
        binding_env: &BindingEnv,
        formula_inputs: impl IntoIterator<Item = FormulaInput>,
    ) -> TermFormulaInferenceOutput {
        self.infer_inputs_without_symbols_for_test(binding_env, [], formula_inputs)
    }

    #[cfg(test)]
    pub(crate) fn infer_inputs_without_symbols_for_test(
        &self,
        binding_env: &BindingEnv,
        term_inputs: impl IntoIterator<Item = TermInput>,
        formula_inputs: impl IntoIterator<Item = FormulaInput>,
    ) -> TermFormulaInferenceOutput {
        let symbols = SymbolEnv::new(
            binding_env.module_id().clone(),
            mizar_resolve::env::SymbolEnvIndexes::default(),
        );
        self.infer(&symbols, binding_env, term_inputs, formula_inputs)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TermFormulaInferenceError {
    ModuleMismatch {
        symbols: ModuleId,
        bindings: ModuleId,
    },
}

impl fmt::Display for TermFormulaInferenceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ModuleMismatch { .. } => {
                formatter.write_str("term/formula symbol and binding modules do not match")
            }
        }
    }
}

impl Error for TermFormulaInferenceError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedStatementOwner {
    symbol: SymbolId,
    source_range: SourceRange,
    origin: SemanticOrigin,
    visibility: Visibility,
    export_status: ExportStatus,
}

impl CheckedStatementOwner {
    pub fn validate_exact_local_theorem(
        symbols: &SymbolEnv,
        symbol: SymbolId,
        source_id: SourceId,
        module_id: &ModuleId,
    ) -> Result<Self, StatementOwnerError> {
        if symbols.module_id() != module_id {
            return Err(StatementOwnerError::EnvironmentMismatch);
        }
        let local_theorems = symbols
            .symbols()
            .iter()
            .filter(|entry| {
                entry.kind() == SymbolKind::Theorem
                    && entry.symbol().module() == module_id
                    && entry.origin().source_id() == source_id
            })
            .collect::<Vec<_>>();
        if local_theorems.len() != 1 || local_theorems[0].symbol() != &symbol {
            return Err(StatementOwnerError::InvalidOwner { symbol });
        }
        let owner =
            symbols
                .symbols()
                .get(&symbol)
                .ok_or_else(|| StatementOwnerError::InvalidOwner {
                    symbol: symbol.clone(),
                })?;
        let definition = symbols.definitions().by_symbol(&symbol).ok_or_else(|| {
            StatementOwnerError::InvalidDefinition {
                symbol: symbol.clone(),
            }
        })?;
        if owner.kind() != SymbolKind::Theorem
            || owner.symbol().module() != module_id
            || owner.visibility() != Visibility::Public
            || owner.export_status() != ExportStatus::Exported
        {
            return Err(StatementOwnerError::InvalidOwner { symbol });
        }
        if definition.kind() != DefinitionKind::Theorem
            || definition.visibility() != owner.visibility()
            || definition.conflict().is_some()
            || definition.origin() != owner.origin()
            || definition.contribution() != owner.contribution()
        {
            return Err(StatementOwnerError::InvalidDefinition { symbol });
        }
        let contribution = symbols
            .contributions()
            .get(owner.contribution())
            .ok_or_else(|| StatementOwnerError::InvalidProvenance {
                symbol: symbol.clone(),
            })?;
        let source_range = exact_statement_owner_source_range(
            StatementOwnerProvenanceState {
                anchor: owner.origin().anchor(),
                owner_source: owner.origin().source_id(),
                owner_module: owner.origin().module_id(),
                has_import_edge: owner.origin().import_edge().is_some(),
                owner_recovered: owner.origin().is_recovered(),
                definition_recovered: definition.origin().is_recovered(),
                contribution_module: contribution.module(),
                contribution_kind: contribution.kind(),
            },
            source_id,
            module_id,
        )
        .ok_or_else(|| StatementOwnerError::InvalidProvenance {
            symbol: symbol.clone(),
        })?;
        Ok(Self {
            symbol,
            source_range,
            origin: owner.origin().clone(),
            visibility: owner.visibility(),
            export_status: owner.export_status(),
        })
    }

    pub const fn symbol(&self) -> &SymbolId {
        &self.symbol
    }

    pub const fn source_range(&self) -> SourceRange {
        self.source_range
    }

    pub const fn origin(&self) -> &SemanticOrigin {
        &self.origin
    }

    pub const fn visibility(&self) -> Visibility {
        self.visibility
    }

    pub const fn export_status(&self) -> ExportStatus {
        self.export_status
    }

    #[cfg(test)]
    pub(crate) fn from_validated_parts_for_test(
        symbol: SymbolId,
        source_range: SourceRange,
        origin: SemanticOrigin,
    ) -> Self {
        Self {
            symbol,
            source_range,
            origin,
            visibility: Visibility::Public,
            export_status: ExportStatus::Exported,
        }
    }

    #[cfg(test)]
    pub(crate) fn from_validated_parts_and_visibility_for_test(
        symbol: SymbolId,
        source_range: SourceRange,
        origin: SemanticOrigin,
        visibility: Visibility,
        export_status: ExportStatus,
    ) -> Self {
        Self {
            symbol,
            source_range,
            origin,
            visibility,
            export_status,
        }
    }
}

struct StatementOwnerProvenanceState<'a> {
    anchor: &'a SourceAnchor,
    owner_source: SourceId,
    owner_module: &'a ModuleId,
    has_import_edge: bool,
    owner_recovered: bool,
    definition_recovered: bool,
    contribution_module: &'a ModuleId,
    contribution_kind: &'a ContributionKind,
}

fn exact_statement_owner_source_range(
    state: StatementOwnerProvenanceState<'_>,
    source_id: SourceId,
    module_id: &ModuleId,
) -> Option<SourceRange> {
    let SourceAnchor::Range(source_range) = state.anchor else {
        return None;
    };
    (state.owner_source == source_id
        && state.owner_module == module_id
        && !state.has_import_edge
        && !state.owner_recovered
        && !state.definition_recovered
        && state.contribution_module == module_id
        && matches!(
            state.contribution_kind,
            ContributionKind::LocalSource { source_id: contribution_source }
                if *contribution_source == source_id
        ))
    .then_some(*source_range)
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum StatementOwnerError {
    EnvironmentMismatch,
    InvalidOwner { symbol: SymbolId },
    InvalidDefinition { symbol: SymbolId },
    InvalidProvenance { symbol: SymbolId },
}

impl fmt::Display for StatementOwnerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EnvironmentMismatch => {
                formatter.write_str("statement owner symbol environment does not match")
            }
            Self::InvalidOwner { symbol } => write!(
                formatter,
                "invalid local theorem owner `{}`",
                symbol.fqn().as_str()
            ),
            Self::InvalidDefinition { symbol } => write!(
                formatter,
                "invalid local theorem definition `{}`",
                symbol.fqn().as_str()
            ),
            Self::InvalidProvenance { symbol } => write!(
                formatter,
                "invalid local theorem provenance `{}`",
                symbol.fqn().as_str()
            ),
        }
    }
}

impl Error for StatementOwnerError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoercionCheckingOutput {
    normalized_types: NormalizedTypeTable,
    type_entries: TypeTable,
    coercions: CoercionTable,
    initial_obligations: InitialObligationTable,
    facts: TypeFactTable,
    diagnostics: TypeDiagnosticTable,
}

impl CoercionCheckingOutput {
    pub const fn normalized_types(&self) -> &NormalizedTypeTable {
        &self.normalized_types
    }

    pub const fn type_entries(&self) -> &TypeTable {
        &self.type_entries
    }

    pub const fn coercions(&self) -> &CoercionTable {
        &self.coercions
    }

    pub const fn initial_obligations(&self) -> &InitialObligationTable {
        &self.initial_obligations
    }

    pub const fn facts(&self) -> &TypeFactTable {
        &self.facts
    }

    pub const fn diagnostics(&self) -> &TypeDiagnosticTable {
        &self.diagnostics
    }

    pub fn debug_text(&self) -> String {
        let mut output = String::from("coercion-checking-debug-v1\n");
        write_normalized_types(&mut output, &self.normalized_types);
        write_type_entries(&mut output, &self.type_entries);
        write_coercions(&mut output, &self.coercions);
        write_initial_obligations(&mut output, &self.initial_obligations);
        write_type_facts(&mut output, &self.facts);
        write_diagnostics(&mut output, &self.diagnostics);
        output
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CoercionObligationChecker {
    normalizer: TypeNormalizer,
}

impl CoercionObligationChecker {
    pub fn new(normalizer: TypeNormalizer) -> Self {
        Self { normalizer }
    }

    pub fn check(
        &self,
        symbols: &SymbolEnv,
        input_facts: &TypeFactTable,
        coercion_inputs: impl IntoIterator<Item = CoercionInput>,
        obligation_inputs: impl IntoIterator<Item = InitialObligationInput>,
    ) -> CoercionCheckingOutput {
        let mut inputs = Vec::new();
        inputs.extend(
            obligation_inputs
                .into_iter()
                .map(|obligation| CoercionCheckingInput::Obligation(Box::new(obligation))),
        );
        inputs.extend(
            coercion_inputs
                .into_iter()
                .map(|coercion| CoercionCheckingInput::Coercion(Box::new(coercion))),
        );
        inputs.sort_by_key(coercion_checking_input_key);

        let mut type_inputs = Vec::new();
        for input in &inputs {
            input.collect_type_inputs(&mut type_inputs);
        }
        let normalized = self.normalizer.normalize(symbols, type_inputs);
        let type_entries_by_site = type_entries_by_site(normalized.type_entries());

        let mut state = CoercionCheckingState {
            input_facts,
            normalized_types: normalized.normalized_types,
            type_entries: normalized.type_entries,
            coercions: CoercionTable::new(),
            initial_obligations: InitialObligationTable::new(),
            facts: input_facts.clone(),
            diagnostics: normalized.diagnostics,
        };

        for input in inputs {
            match input {
                CoercionCheckingInput::Obligation(obligation) => {
                    state.check_initial_obligation(*obligation, &type_entries_by_site);
                }
                CoercionCheckingInput::Coercion(coercion) => {
                    state.check_coercion(*coercion, &type_entries_by_site);
                }
            }
        }

        CoercionCheckingOutput {
            normalized_types: state.normalized_types,
            type_entries: state.type_entries,
            coercions: state.coercions,
            initial_obligations: state.initial_obligations,
            facts: state.facts,
            diagnostics: state.diagnostics,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoercionInput {
    pub site: TypedSiteRef,
    pub source_range: SourceRange,
    pub kind: CoercionRequestKind,
    pub justification: CoercionJustification,
    pub evidence: CoercionEvidence,
    pub from_type: Option<TypeExpressionInput>,
    pub to_type: TypeExpressionInput,
    pub supporting_facts: Vec<TypeFactId>,
    pub obligation: Option<InitialObligationInput>,
    pub deferred: Vec<CoercionDeferredReason>,
}

impl CoercionInput {
    pub fn new(
        site: TypedSiteRef,
        source_range: SourceRange,
        kind: CoercionRequestKind,
        to_type: TypeExpressionInput,
    ) -> Self {
        Self {
            site,
            source_range,
            kind,
            justification: CoercionJustification::Explicit,
            evidence: CoercionEvidence::Missing,
            from_type: None,
            to_type,
            supporting_facts: Vec::new(),
            obligation: None,
            deferred: Vec::new(),
        }
    }

    pub fn with_from_type(mut self, from_type: TypeExpressionInput) -> Self {
        self.from_type = Some(from_type);
        self
    }

    pub const fn with_evidence(mut self, evidence: CoercionEvidence) -> Self {
        self.evidence = evidence;
        self
    }

    pub const fn with_justification(mut self, justification: CoercionJustification) -> Self {
        self.justification = justification;
        self
    }

    pub fn with_supporting_facts(mut self, supporting_facts: Vec<TypeFactId>) -> Self {
        self.supporting_facts = supporting_facts;
        self
    }

    pub fn with_obligation(mut self, obligation: InitialObligationInput) -> Self {
        self.obligation = Some(obligation);
        self
    }

    pub fn with_deferred(mut self, deferred: Vec<CoercionDeferredReason>) -> Self {
        self.deferred = deferred;
        self
    }

    fn collect_type_inputs(&self, output: &mut Vec<TypeExpressionInput>) {
        if let Some(from_type) = &self.from_type {
            output.push(from_type.clone());
        }
        output.push(self.to_type.clone());
        if let Some(obligation) = &self.obligation {
            obligation.collect_type_inputs(output);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CoercionRequestKind {
    Widening,
    Narrowing,
    SourceQua,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CoercionJustification {
    Explicit,
    Omitted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CoercionEvidence {
    KnownFacts,
    BuiltinRadix,
    StructureInheritance,
    ActivatedSummary,
    StaticUpcast,
    CompatibleView,
    Missing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CoercionDeferredReason {
    MissingWideningSupportPayload,
    MissingSourceQuaEvidencePayload,
    MissingInheritancePayload,
    MissingClusterEvidencePayload,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitialObligationInput {
    pub site: TypedSiteRef,
    pub source_range: SourceRange,
    pub kind: InitialRequirementKind,
    pub target_type: TypeExpressionInput,
    pub assumptions: Vec<TypeFactId>,
    pub goal: Option<InitialObligationGoal>,
    pub provenance: Option<InitialObligationProvenance>,
}

impl InitialObligationInput {
    pub fn new(
        site: TypedSiteRef,
        source_range: SourceRange,
        kind: InitialRequirementKind,
        target_type: TypeExpressionInput,
    ) -> Self {
        Self {
            site,
            source_range,
            kind,
            target_type,
            assumptions: Vec::new(),
            goal: None,
            provenance: None,
        }
    }

    pub fn with_assumptions(mut self, assumptions: Vec<TypeFactId>) -> Self {
        self.assumptions = assumptions;
        self
    }

    pub fn with_goal(mut self, goal: InitialObligationGoal) -> Self {
        self.goal = Some(goal);
        self
    }

    pub fn with_provenance(mut self, provenance: InitialObligationProvenance) -> Self {
        self.provenance = Some(provenance);
        self
    }

    fn collect_type_inputs(&self, output: &mut Vec<TypeExpressionInput>) {
        output.push(self.target_type.clone());
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum InitialRequirementKind {
    Sethood,
    NonEmptiness,
    Narrowing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeFactQueryEngine<'a> {
    facts: &'a TypeFactTable,
    contexts: Option<&'a LocalTypeContextTable>,
}

impl<'a> TypeFactQueryEngine<'a> {
    pub const fn new(facts: &'a TypeFactTable) -> Self {
        Self {
            facts,
            contexts: None,
        }
    }

    pub const fn with_contexts(
        facts: &'a TypeFactTable,
        contexts: &'a LocalTypeContextTable,
    ) -> Self {
        Self {
            facts,
            contexts: Some(contexts),
        }
    }

    pub fn query(&self, query: TypeFactQuery) -> TypeFactQueryOutput {
        let mut matched = Vec::new();
        let mut opposite = Vec::new();
        let mut active_same_predicate = Vec::new();
        let mut diagnostics = TypeDiagnosticTable::new();
        for (id, fact) in self.facts.matching_facts(&query.subject, &query.predicate) {
            if fact.subject != query.subject || fact.predicate != query.predicate {
                continue;
            }
            if !self.fact_is_active(id, fact, query.context) {
                continue;
            }
            active_same_predicate.push(id);
            if fact.polarity == query.polarity {
                matched.push(id);
            } else {
                opposite.push(id);
            }
        }

        let status = if !matched.is_empty() && opposite.is_empty() {
            TypeFactQueryStatus::Satisfied
        } else if matched.is_empty() && opposite.is_empty() {
            TypeFactQueryStatus::Missing
        } else {
            diagnostics.insert(TypeDiagnosticDraft {
                owner: Some(query.subject.clone()),
                source_range: query.source_range,
                class: TypeDiagnosticClass::TypeFact,
                severity: TypeDiagnosticSeverity::Error,
                message_key: "checker.fact.contradiction".to_owned(),
                recovery: DiagnosticRecoveryState::Degraded,
            });
            matched = active_same_predicate;
            TypeFactQueryStatus::Contradicted
        };

        TypeFactQueryOutput {
            query,
            status,
            matched_facts: matched,
            diagnostics,
        }
    }

    pub fn active_facts(&self, context: Option<LocalTypeContextId>) -> Vec<TypeFactId> {
        self.facts
            .canonical_iter()
            .filter_map(|(id, fact)| self.fact_is_active(id, fact, context).then_some(id))
            .collect()
    }

    fn fact_is_active(
        &self,
        id: TypeFactId,
        fact: &crate::typed_ast::TypeFact,
        context: Option<LocalTypeContextId>,
    ) -> bool {
        match fact.status {
            FactStatus::Known => true,
            FactStatus::Assumed => context.is_some_and(|context| {
                self.contexts.is_some_and(|contexts| {
                    context_can_consume_fact(context, id, contexts, self.facts)
                })
            }),
            FactStatus::PendingObligation | FactStatus::Degraded | FactStatus::Rejected => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeFactQuery {
    pub subject: TypedSubjectRef,
    pub predicate: TypePredicateRef,
    pub polarity: Polarity,
    pub context: Option<LocalTypeContextId>,
    pub source_range: SourceRange,
}

impl TypeFactQuery {
    pub const fn new(
        subject: TypedSubjectRef,
        predicate: TypePredicateRef,
        polarity: Polarity,
        source_range: SourceRange,
    ) -> Self {
        Self {
            subject,
            predicate,
            polarity,
            context: None,
            source_range,
        }
    }

    pub const fn with_context(mut self, context: LocalTypeContextId) -> Self {
        self.context = Some(context);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeFactQueryOutput {
    query: TypeFactQuery,
    status: TypeFactQueryStatus,
    matched_facts: Vec<TypeFactId>,
    diagnostics: TypeDiagnosticTable,
}

impl TypeFactQueryOutput {
    pub const fn query(&self) -> &TypeFactQuery {
        &self.query
    }

    pub const fn status(&self) -> TypeFactQueryStatus {
        self.status
    }

    pub fn matched_facts(&self) -> &[TypeFactId] {
        &self.matched_facts
    }

    pub const fn diagnostics(&self) -> &TypeDiagnosticTable {
        &self.diagnostics
    }

    pub fn debug_text(&self) -> String {
        let mut output = String::from("type-fact-query-debug-v1\n");
        write_type_fact_query(&mut output, &self.query);
        let _ = write!(
            output,
            "status={} matched=",
            type_fact_query_status_name(self.status)
        );
        write_fact_ids(&mut output, &self.matched_facts);
        output.push('\n');
        write_diagnostics(&mut output, &self.diagnostics);
        output
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum TypeFactQueryStatus {
    Satisfied,
    Missing,
    Contradicted,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum CoercionCheckingInput {
    Obligation(Box<InitialObligationInput>),
    Coercion(Box<CoercionInput>),
}

impl CoercionCheckingInput {
    fn collect_type_inputs(&self, output: &mut Vec<TypeExpressionInput>) {
        match self {
            Self::Obligation(obligation) => obligation.collect_type_inputs(output),
            Self::Coercion(coercion) => coercion.collect_type_inputs(output),
        }
    }
}

struct CoercionCheckingState<'a> {
    input_facts: &'a TypeFactTable,
    normalized_types: NormalizedTypeTable,
    type_entries: TypeTable,
    coercions: CoercionTable,
    initial_obligations: InitialObligationTable,
    facts: TypeFactTable,
    diagnostics: TypeDiagnosticTable,
}

impl CoercionCheckingState<'_> {
    fn check_coercion(
        &mut self,
        input: CoercionInput,
        type_entries_by_site: &BTreeMap<TypedSiteRef, (NormalizedTypeId, TypeStatus)>,
    ) {
        let mut recovery = None;
        let mut status = CoercionStatus::Candidate;

        let from = input.from_type.as_ref().and_then(|from_type| {
            self.normalized_type_for_site(
                &input.site,
                from_type,
                type_entries_by_site,
                "checker.coercion.missing_from_type",
                &mut status,
                &mut recovery,
            )
        });
        let to = self.normalized_type_for_site(
            &input.site,
            &input.to_type,
            type_entries_by_site,
            "checker.coercion.missing_to_type",
            &mut status,
            &mut recovery,
        );

        let deferred = input.deferred.iter().copied().collect::<BTreeSet<_>>();
        for reason in deferred.iter().copied() {
            recovery = Some(self.coercion_deferred_diagnostic(&input, reason));
            status = merge_coercion_status(status, CoercionStatus::Blocked);
        }

        let mut supporting_facts =
            self.consumable_supporting_facts(&input, &mut status, &mut recovery);
        if input.kind == CoercionRequestKind::Widening
            && input.evidence == CoercionEvidence::BuiltinRadix
        {
            let fact = self.insert_builtin_widening_fact(&input);
            let builtin_fact_is_consumable = self
                .facts
                .get(fact)
                .is_some_and(|entry| entry.status.is_unconditionally_consumable());
            if builtin_fact_is_consumable {
                if !supporting_facts.contains(&fact) {
                    supporting_facts.push(fact);
                }
            } else {
                recovery = Some(self.diagnostic(
                    Some(input.site.clone()),
                    input.source_range,
                    TypeDiagnosticClass::Coercion,
                    TypeDiagnosticSeverity::Error,
                    "checker.coercion.builtin_widening_fact_not_consumable",
                    DiagnosticRecoveryState::Degraded,
                ));
                status = merge_coercion_status(status, CoercionStatus::Blocked);
            }
        }
        let mut obligation = None;
        if to.is_some() {
            match input.kind {
                CoercionRequestKind::Widening => {
                    if !widening_evidence_is_available(input.evidence, !supporting_facts.is_empty())
                        && !deferred
                            .contains(&CoercionDeferredReason::MissingWideningSupportPayload)
                    {
                        recovery = Some(self.diagnostic(
                            Some(input.site.clone()),
                            input.source_range,
                            TypeDiagnosticClass::Coercion,
                            TypeDiagnosticSeverity::Note,
                            "checker.coercion.external.widening_support_payload",
                            DiagnosticRecoveryState::Degraded,
                        ));
                        status = merge_coercion_status(status, CoercionStatus::Blocked);
                    }
                }
                CoercionRequestKind::SourceQua => {
                    if !source_qua_evidence_is_available(input.evidence) {
                        if deferred
                            .contains(&CoercionDeferredReason::MissingSourceQuaEvidencePayload)
                        {
                            status = merge_coercion_status(status, CoercionStatus::Blocked);
                        } else {
                            recovery = Some(self.diagnostic(
                                Some(input.site.clone()),
                                input.source_range,
                                TypeDiagnosticClass::Coercion,
                                TypeDiagnosticSeverity::Error,
                                "checker.coercion.invalid_source_qua_target",
                                DiagnosticRecoveryState::Degraded,
                            ));
                            status = merge_coercion_status(status, CoercionStatus::Rejected);
                        }
                    }
                }
                CoercionRequestKind::Narrowing => match input.justification {
                    CoercionJustification::Explicit => {
                        if !explicit_narrowing_evidence_is_available(
                            input.evidence,
                            !supporting_facts.is_empty(),
                        ) {
                            let obligation_input = input.obligation.clone().unwrap_or_else(|| {
                                InitialObligationInput::new(
                                    input.site.clone(),
                                    input.source_range,
                                    InitialRequirementKind::Narrowing,
                                    input.to_type.clone(),
                                )
                                .with_assumptions(input.supporting_facts.clone())
                            });
                            let (obligation_id, obligation_status) = self
                                .insert_initial_obligation(obligation_input, type_entries_by_site);
                            obligation = Some(obligation_id);
                            let obligation_coercion_status =
                                if obligation_status == InitialObligationStatus::Pending {
                                    CoercionStatus::RequiresObligation
                                } else {
                                    CoercionStatus::Blocked
                                };
                            status = merge_coercion_status(status, obligation_coercion_status);
                        }
                    }
                    CoercionJustification::Omitted => {
                        if !proof_free_reconsider_evidence_is_available(
                            input.evidence,
                            !supporting_facts.is_empty(),
                        ) {
                            recovery = Some(self.diagnostic(
                                Some(input.site.clone()),
                                input.source_range,
                                TypeDiagnosticClass::Coercion,
                                TypeDiagnosticSeverity::Error,
                                "type.narrowing_requires_proof",
                                DiagnosticRecoveryState::Degraded,
                            ));
                            status = merge_coercion_status(status, CoercionStatus::Rejected);
                        }
                    }
                },
            }
        } else {
            status = merge_coercion_status(status, CoercionStatus::Blocked);
        }

        let Some(to) = to else {
            let recovery = recovery.expect("missing target type creates diagnostic");
            let to = self.recovery_normalized_type(input.source_range);
            self.insert_recovered_coercion(input, from, to, supporting_facts, recovery, status);
            return;
        };

        let provenance = match (input.kind, recovery) {
            (_, Some(diagnostic)) => CoercionProvenance::Recovery(diagnostic),
            (CoercionRequestKind::Widening, None) => {
                CoercionProvenance::WideningRule(TypeRuleId::new(format!(
                    "coercion-widening-{}",
                    coercion_evidence_name(input.evidence)
                )))
            }
            (CoercionRequestKind::Narrowing, None) => {
                CoercionProvenance::NarrowingClaim(TypedSourceRangeKey::from(input.source_range))
            }
            (CoercionRequestKind::SourceQua, None) => {
                CoercionProvenance::SourceQua(TypedSourceRangeKey::from(input.source_range))
            }
        };

        self.coercions.insert(CoercionDraft {
            site: input.site,
            from,
            to,
            kind: coercion_kind(input.kind),
            status,
            supporting_facts,
            obligation,
            provenance,
        });
    }

    fn check_initial_obligation(
        &mut self,
        input: InitialObligationInput,
        type_entries_by_site: &BTreeMap<TypedSiteRef, (NormalizedTypeId, TypeStatus)>,
    ) {
        let _ = self.insert_initial_obligation(input, type_entries_by_site);
    }

    fn insert_initial_obligation(
        &mut self,
        input: InitialObligationInput,
        type_entries_by_site: &BTreeMap<TypedSiteRef, (NormalizedTypeId, TypeStatus)>,
    ) -> (InitialObligationId, InitialObligationStatus) {
        let mut status = InitialObligationStatus::Pending;
        let mut recovery = None;
        let target = self.normalized_type_for_obligation(
            &input,
            type_entries_by_site,
            &mut status,
            &mut recovery,
        );
        let assumptions =
            self.consumable_obligation_assumptions(&input, &mut status, &mut recovery);
        let goal = input.goal.unwrap_or_else(|| {
            InitialObligationGoal::new(format!(
                "{}:{}",
                initial_requirement_kind_name(input.kind),
                target
                    .map(|id| id.index().to_string())
                    .unwrap_or_else(|| "error".to_owned())
            ))
        });
        let provenance = input.provenance.unwrap_or_else(|| {
            InitialObligationProvenance::new(format!(
                "checker.obligation.{}",
                initial_requirement_kind_name(input.kind)
            ))
        });
        if target.is_none() && status == InitialObligationStatus::Pending {
            status = merge_initial_obligation_status(status, InitialObligationStatus::Blocked);
        }
        let id = self.initial_obligations.insert(InitialObligationDraft {
            kind: initial_obligation_kind(input.kind),
            owner: input.site.clone(),
            source_range: input.source_range,
            assumptions,
            goal,
            provenance,
            status,
        });
        self.facts.insert(TypeFactDraft {
            subject: input.site,
            predicate: TypePredicateRef::new(format!(
                "obligation.{}",
                initial_requirement_kind_name(input.kind)
            )),
            polarity: Polarity::Positive,
            provenance: FactProvenance::Obligation(id),
            status: if status == InitialObligationStatus::Pending {
                FactStatus::PendingObligation
            } else {
                FactStatus::Degraded
            },
        });
        let _ = recovery;
        (id, status)
    }

    fn normalized_type_for_site(
        &mut self,
        owner: &TypedSiteRef,
        input: &TypeExpressionInput,
        type_entries_by_site: &BTreeMap<TypedSiteRef, (NormalizedTypeId, TypeStatus)>,
        message_key: &str,
        status: &mut CoercionStatus,
        recovery: &mut Option<TypeDiagnosticId>,
    ) -> Option<NormalizedTypeId> {
        match type_entries_by_site.get(&input.site) {
            Some((id, type_status)) => {
                if *type_status != TypeStatus::Known {
                    *status = merge_coercion_status(*status, CoercionStatus::Blocked);
                }
                Some(*id)
            }
            None => {
                *recovery = Some(self.diagnostic(
                    Some(owner.clone()),
                    input.source_range,
                    TypeDiagnosticClass::Coercion,
                    TypeDiagnosticSeverity::Error,
                    message_key,
                    DiagnosticRecoveryState::Degraded,
                ));
                *status = merge_coercion_status(*status, CoercionStatus::Blocked);
                None
            }
        }
    }

    fn normalized_type_for_obligation(
        &mut self,
        input: &InitialObligationInput,
        type_entries_by_site: &BTreeMap<TypedSiteRef, (NormalizedTypeId, TypeStatus)>,
        status: &mut InitialObligationStatus,
        recovery: &mut Option<TypeDiagnosticId>,
    ) -> Option<NormalizedTypeId> {
        match type_entries_by_site.get(&input.target_type.site) {
            Some((id, type_status)) => {
                if *type_status != TypeStatus::Known {
                    *status =
                        merge_initial_obligation_status(*status, InitialObligationStatus::Blocked);
                }
                Some(*id)
            }
            None => {
                *recovery = Some(self.diagnostic(
                    Some(input.site.clone()),
                    input.target_type.source_range,
                    TypeDiagnosticClass::InitialObligation,
                    TypeDiagnosticSeverity::Error,
                    "checker.obligation.missing_target_type",
                    DiagnosticRecoveryState::Degraded,
                ));
                *status =
                    merge_initial_obligation_status(*status, InitialObligationStatus::Blocked);
                None
            }
        }
    }

    fn consumable_supporting_facts(
        &mut self,
        input: &CoercionInput,
        status: &mut CoercionStatus,
        recovery: &mut Option<TypeDiagnosticId>,
    ) -> Vec<TypeFactId> {
        let mut facts = Vec::new();
        for fact in &input.supporting_facts {
            match self.input_facts.get(*fact) {
                Some(entry) if entry.status.is_unconditionally_consumable() => facts.push(*fact),
                Some(_) => {
                    *recovery = Some(self.diagnostic(
                        Some(input.site.clone()),
                        input.source_range,
                        TypeDiagnosticClass::Coercion,
                        TypeDiagnosticSeverity::Error,
                        "checker.coercion.supporting_fact_not_consumable",
                        DiagnosticRecoveryState::Degraded,
                    ));
                    *status = merge_coercion_status(*status, CoercionStatus::Blocked);
                }
                None => {
                    *recovery = Some(self.diagnostic(
                        Some(input.site.clone()),
                        input.source_range,
                        TypeDiagnosticClass::Coercion,
                        TypeDiagnosticSeverity::Error,
                        "checker.coercion.unknown_supporting_fact",
                        DiagnosticRecoveryState::Degraded,
                    ));
                    *status = merge_coercion_status(*status, CoercionStatus::Blocked);
                }
            }
        }
        facts
    }

    fn consumable_obligation_assumptions(
        &mut self,
        input: &InitialObligationInput,
        status: &mut InitialObligationStatus,
        recovery: &mut Option<TypeDiagnosticId>,
    ) -> Vec<TypeFactId> {
        let mut facts = Vec::new();
        for fact in &input.assumptions {
            match self.input_facts.get(*fact) {
                Some(entry) if entry.status.is_unconditionally_consumable() => facts.push(*fact),
                Some(_) => {
                    *recovery = Some(self.diagnostic(
                        Some(input.site.clone()),
                        input.source_range,
                        TypeDiagnosticClass::InitialObligation,
                        TypeDiagnosticSeverity::Error,
                        "checker.obligation.assumption_not_consumable",
                        DiagnosticRecoveryState::Degraded,
                    ));
                    *status =
                        merge_initial_obligation_status(*status, InitialObligationStatus::Blocked);
                }
                None => {
                    *recovery = Some(self.diagnostic(
                        Some(input.site.clone()),
                        input.source_range,
                        TypeDiagnosticClass::InitialObligation,
                        TypeDiagnosticSeverity::Error,
                        "checker.obligation.unknown_assumption",
                        DiagnosticRecoveryState::Degraded,
                    ));
                    *status =
                        merge_initial_obligation_status(*status, InitialObligationStatus::Blocked);
                }
            }
        }
        facts
    }

    fn insert_recovered_coercion(
        &mut self,
        input: CoercionInput,
        from: Option<NormalizedTypeId>,
        to: NormalizedTypeId,
        supporting_facts: Vec<TypeFactId>,
        recovery: TypeDiagnosticId,
        status: CoercionStatus,
    ) {
        self.coercions.insert(CoercionDraft {
            site: input.site,
            from,
            to,
            kind: coercion_kind(input.kind),
            status,
            supporting_facts,
            obligation: None,
            provenance: CoercionProvenance::Recovery(recovery),
        });
    }

    fn insert_builtin_widening_fact(&mut self, input: &CoercionInput) -> TypeFactId {
        self.facts.insert(TypeFactDraft {
            subject: input.site.clone(),
            predicate: TypePredicateRef::new("coercion.widening.builtin_radix"),
            polarity: Polarity::Positive,
            provenance: FactProvenance::Builtin(BuiltinRuleId::new(
                "coercion-widening-builtin-radix",
            )),
            status: FactStatus::Known,
        })
    }

    fn recovery_normalized_type(&mut self, source_range: SourceRange) -> NormalizedTypeId {
        finish_type(
            &mut self.normalized_types,
            NormalizedTypeDraft {
                head: TypeHeadRef::Error(TypeHeadErrorKind::Recovery),
                args: Vec::new(),
                attributes: AttributeSet::empty(),
                source: TypeSource::new("<recovery>", source_range),
                status: NormalizedTypeStatus::Error,
            },
        )
    }

    fn coercion_deferred_diagnostic(
        &mut self,
        input: &CoercionInput,
        reason: CoercionDeferredReason,
    ) -> TypeDiagnosticId {
        self.diagnostic(
            Some(input.site.clone()),
            input.source_range,
            TypeDiagnosticClass::Coercion,
            TypeDiagnosticSeverity::Note,
            coercion_deferred_message_key(reason),
            DiagnosticRecoveryState::Recovery,
        )
    }

    fn diagnostic(
        &mut self,
        owner: Option<TypedSiteRef>,
        source_range: SourceRange,
        class: TypeDiagnosticClass,
        severity: TypeDiagnosticSeverity,
        message_key: &str,
        recovery: DiagnosticRecoveryState,
    ) -> TypeDiagnosticId {
        self.diagnostics.insert(TypeDiagnosticDraft {
            owner,
            source_range,
            class,
            severity,
            message_key: message_key.to_owned(),
            recovery,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermInput {
    pub site: TypedSiteRef,
    pub context: BindingContextId,
    pub source_range: SourceRange,
    pub kind: TermKind,
    pub reference: Option<TermReference>,
    pub result_type: Option<TypeExpressionInput>,
    pub expected_type: Option<TypeExpressionInput>,
    pub candidates: Vec<OpenCandidateInput>,
    pub deferred: Vec<TermDeferredReason>,
}

impl TermInput {
    pub fn new(
        site: TypedSiteRef,
        context: BindingContextId,
        source_range: SourceRange,
        kind: TermKind,
    ) -> Self {
        Self {
            site,
            context,
            source_range,
            kind,
            reference: None,
            result_type: None,
            expected_type: None,
            candidates: Vec::new(),
            deferred: Vec::new(),
        }
    }

    pub fn with_reference(mut self, reference: TermReference) -> Self {
        self.reference = Some(reference);
        self
    }

    pub fn with_result_type(mut self, result_type: TypeExpressionInput) -> Self {
        self.result_type = Some(result_type);
        self
    }

    pub fn with_expected_type(mut self, expected_type: TypeExpressionInput) -> Self {
        self.expected_type = Some(expected_type);
        self
    }

    pub fn with_candidates(mut self, candidates: Vec<OpenCandidateInput>) -> Self {
        self.candidates = candidates;
        self
    }

    pub fn with_deferred(mut self, deferred: Vec<TermDeferredReason>) -> Self {
        self.deferred = deferred;
        self
    }

    fn collect_type_inputs(&self, output: &mut Vec<TypeExpressionInput>) {
        if let Some(result_type) = &self.result_type {
            output.push(result_type.clone());
        }
        if let Some(expected_type) = &self.expected_type {
            output.push(expected_type.clone());
        }
        for candidate in &self.candidates {
            candidate.collect_type_inputs(output);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum TermKind {
    Variable,
    It,
    Numeral,
    FunctorApplication,
    SelectorAccess,
    StructureConstructor,
    SetEnumeration,
    SetComprehension,
    Choice,
    SourceQua,
    Parenthesized,
    Unsupported,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum TermReference {
    Binding(BindingId),
    Symbol(SymbolId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum TermDeferredReason {
    MissingReferencePayload,
    MissingNumericTypePayload,
    MissingSignaturePayload,
    MissingSelectorPayload,
    MissingStructurePayload,
    MissingResultTypePayload,
    SethoodRequirement,
    NonEmptinessRequirement,
    SourceQuaRequirement,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormulaInput {
    pub site: TypedSiteRef,
    pub context: BindingContextId,
    pub source_range: SourceRange,
    pub recovery: NodeRecoveryState,
    pub kind: FormulaKind,
    pub terms: Vec<TypedSiteRef>,
    pub asserted_type: Option<TypeExpressionInput>,
    pub expected_types: Vec<ExpectedTypeInput>,
    pub candidates: Vec<OpenCandidateInput>,
    pub facts: Vec<FormulaFactInput>,
    pub deferred: Vec<FormulaDeferredReason>,
}

impl FormulaInput {
    pub fn new(
        site: TypedSiteRef,
        context: BindingContextId,
        source_range: SourceRange,
        kind: FormulaKind,
    ) -> Self {
        Self {
            site,
            context,
            source_range,
            recovery: NodeRecoveryState::Normal,
            kind,
            terms: Vec::new(),
            asserted_type: None,
            expected_types: Vec::new(),
            candidates: Vec::new(),
            facts: Vec::new(),
            deferred: Vec::new(),
        }
    }

    pub const fn with_recovery(mut self, recovery: NodeRecoveryState) -> Self {
        self.recovery = recovery;
        self
    }

    pub fn with_terms(mut self, terms: Vec<TypedSiteRef>) -> Self {
        self.terms = terms;
        self
    }

    pub fn with_asserted_type(mut self, asserted_type: TypeExpressionInput) -> Self {
        self.asserted_type = Some(asserted_type);
        self
    }

    pub fn with_expected_types(mut self, expected_types: Vec<ExpectedTypeInput>) -> Self {
        self.expected_types = expected_types;
        self
    }

    pub fn with_candidates(mut self, candidates: Vec<OpenCandidateInput>) -> Self {
        self.candidates = candidates;
        self
    }

    pub fn with_facts(mut self, facts: Vec<FormulaFactInput>) -> Self {
        self.facts = facts;
        self
    }

    pub fn with_deferred(mut self, deferred: Vec<FormulaDeferredReason>) -> Self {
        self.deferred = deferred;
        self
    }

    fn collect_type_inputs(&self, output: &mut Vec<TypeExpressionInput>) {
        if let Some(asserted_type) = &self.asserted_type {
            output.push(asserted_type.clone());
        }
        for expected_type in &self.expected_types {
            output.push(expected_type.expected.clone());
        }
        for candidate in &self.candidates {
            candidate.collect_type_inputs(output);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum FormulaKind {
    Thesis,
    Contradiction,
    PredicateApplication,
    Equality,
    Inequality,
    Membership,
    TypeAssertion,
    AttributeAssertion,
    Negation,
    Conjunction,
    Disjunction,
    Implication,
    Biconditional,
    Quantified,
    Unsupported,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum FormulaDeferredReason {
    MissingPredicateSignaturePayload,
    MissingExpectedTypePayload,
    MissingTypeAssertionReachabilityPayload,
    MissingQuantifierPayload,
    MissingFormulaPayload,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpectedTypeInput {
    pub term: TypedSiteRef,
    pub expected: TypeExpressionInput,
    pub source_range: SourceRange,
}

impl ExpectedTypeInput {
    pub fn new(
        term: TypedSiteRef,
        expected: TypeExpressionInput,
        source_range: SourceRange,
    ) -> Self {
        Self {
            term,
            expected,
            source_range,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormulaFactInput {
    pub subject: TypedSubjectRef,
    pub predicate: TypePredicateRef,
    pub polarity: Polarity,
    pub source_range: SourceRange,
}

impl FormulaFactInput {
    pub fn new(
        subject: TypedSubjectRef,
        predicate: TypePredicateRef,
        polarity: Polarity,
        source_range: SourceRange,
    ) -> Self {
        Self {
            subject,
            predicate,
            polarity,
            source_range,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenCandidateInput {
    pub identity: CandidateIdentity,
    pub source_range: SourceRange,
    pub result_type: Option<TypeExpressionInput>,
    pub required_types: Vec<TypeExpressionInput>,
}

impl OpenCandidateInput {
    pub fn new(identity: CandidateIdentity, source_range: SourceRange) -> Self {
        Self {
            identity,
            source_range,
            result_type: None,
            required_types: Vec::new(),
        }
    }

    pub fn with_result_type(mut self, result_type: TypeExpressionInput) -> Self {
        self.result_type = Some(result_type);
        self
    }

    pub fn with_required_types(mut self, required_types: Vec<TypeExpressionInput>) -> Self {
        self.required_types = required_types;
        self
    }

    fn collect_type_inputs(&self, output: &mut Vec<TypeExpressionInput>) {
        if let Some(result_type) = &self.result_type {
            output.push(result_type.clone());
        }
        output.extend(self.required_types.iter().cloned());
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CandidateIdentity {
    Symbol(SymbolId),
    Builtin(String),
    External(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OpenCandidateSetTable {
    entries: Vec<OpenCandidateSet>,
}

impl OpenCandidateSetTable {
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    fn insert(&mut self, draft: OpenCandidateSetDraft) -> OpenCandidateSetId {
        let id = OpenCandidateSetId::new(self.entries.len());
        let mut candidates = draft.candidates;
        candidates.sort_by_key(open_candidate_key);
        self.entries.push(OpenCandidateSet {
            id,
            owner: draft.owner,
            kind: draft.kind,
            candidates,
            status: draft.status,
            source_range: draft.source_range,
        });
        id
    }

    pub fn get(&self, id: OpenCandidateSetId) -> Option<&OpenCandidateSet> {
        self.entries.get(id.index())
    }

    pub fn iter(&self) -> impl Iterator<Item = (OpenCandidateSetId, &OpenCandidateSet)> {
        self.entries.iter().map(|entry| (entry.id, entry))
    }

    pub const fn len(&self) -> usize {
        self.entries.len()
    }

    pub const fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenCandidateSet {
    pub id: OpenCandidateSetId,
    pub owner: TypedSiteRef,
    pub kind: CandidateSetKind,
    pub candidates: Vec<OpenCandidate>,
    pub status: CandidateSetStatus,
    pub source_range: SourceRange,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct OpenCandidateSetDraft {
    owner: TypedSiteRef,
    kind: CandidateSetKind,
    candidates: Vec<OpenCandidate>,
    status: CandidateSetStatus,
    source_range: SourceRange,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenCandidate {
    pub identity: CandidateIdentity,
    pub result_type: Option<NormalizedTypeId>,
    pub required_types: Vec<NormalizedTypeId>,
    pub source_range: SourceRange,
    pub status: CandidateStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CandidateSetKind {
    Functor,
    Predicate,
    Selector,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CandidateSetStatus {
    Open,
    Degraded,
    Rejected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CandidateStatus {
    Viable,
    Degraded,
    Rejected,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CheckedTermTable {
    entries: Vec<CheckedTerm>,
}

impl CheckedTermTable {
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    fn insert(&mut self, draft: CheckedTermDraft) -> CheckedTermId {
        let id = CheckedTermId::new(self.entries.len());
        self.entries.push(CheckedTerm {
            id,
            site: draft.site,
            context: draft.context,
            kind: draft.kind,
            reference: draft.reference,
            type_entry: draft.type_entry,
            expected_type: draft.expected_type,
            candidate_set: draft.candidate_set,
            status: draft.status,
            deferred: draft.deferred,
        });
        id
    }

    pub fn get(&self, id: CheckedTermId) -> Option<&CheckedTerm> {
        self.entries.get(id.index())
    }

    pub fn iter(&self) -> impl Iterator<Item = (CheckedTermId, &CheckedTerm)> {
        self.entries.iter().map(|entry| (entry.id, entry))
    }

    pub const fn len(&self) -> usize {
        self.entries.len()
    }

    pub const fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CheckedTermId(usize);

impl CheckedTermId {
    pub const fn new(index: usize) -> Self {
        Self(index)
    }

    pub const fn index(self) -> usize {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedTerm {
    pub id: CheckedTermId,
    pub site: TypedSiteRef,
    pub context: BindingContextId,
    pub kind: TermKind,
    pub reference: Option<TermReference>,
    pub type_entry: TypeEntryId,
    pub expected_type: Option<NormalizedTypeId>,
    pub candidate_set: Option<OpenCandidateSetId>,
    pub status: TermStatus,
    pub deferred: Vec<TermDeferredReason>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CheckedTermDraft {
    site: TypedSiteRef,
    context: BindingContextId,
    kind: TermKind,
    reference: Option<TermReference>,
    type_entry: TypeEntryId,
    expected_type: Option<NormalizedTypeId>,
    candidate_set: Option<OpenCandidateSetId>,
    status: TermStatus,
    deferred: Vec<TermDeferredReason>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum TermStatus {
    Inferred,
    Partial,
    Error,
    Skipped,
}

impl TermStatus {
    const fn max_partial(self) -> Self {
        match self {
            Self::Inferred => Self::Partial,
            Self::Partial | Self::Error | Self::Skipped => self,
        }
    }

    const fn max_error(self) -> Self {
        match self {
            Self::Skipped => Self::Skipped,
            Self::Inferred | Self::Partial | Self::Error => Self::Error,
        }
    }

    const fn skip(self) -> Self {
        match self {
            Self::Error => Self::Error,
            Self::Inferred | Self::Partial | Self::Skipped => Self::Skipped,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CheckedFormulaTable {
    entries: Vec<CheckedFormula>,
}

impl CheckedFormulaTable {
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    fn insert(&mut self, draft: CheckedFormulaDraft) -> CheckedFormulaId {
        let id = CheckedFormulaId::new(self.entries.len());
        self.entries.push(CheckedFormula {
            id,
            site: draft.site,
            context: draft.context,
            source_range: draft.source_range,
            recovery: draft.recovery,
            kind: draft.kind,
            terms: draft.terms,
            asserted_type: draft.asserted_type,
            expected_types: draft.expected_types,
            candidate_set: draft.candidate_set,
            facts: draft.facts,
            status: draft.status,
            deferred: draft.deferred,
        });
        id
    }

    pub fn get(&self, id: CheckedFormulaId) -> Option<&CheckedFormula> {
        self.entries.get(id.index())
    }

    pub fn iter(&self) -> impl Iterator<Item = (CheckedFormulaId, &CheckedFormula)> {
        self.entries.iter().map(|entry| (entry.id, entry))
    }

    pub const fn len(&self) -> usize {
        self.entries.len()
    }

    pub const fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CheckedFormulaId(usize);

impl CheckedFormulaId {
    pub const fn new(index: usize) -> Self {
        Self(index)
    }

    pub const fn index(self) -> usize {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedFormula {
    pub id: CheckedFormulaId,
    pub site: TypedSiteRef,
    pub context: BindingContextId,
    pub source_range: SourceRange,
    pub recovery: NodeRecoveryState,
    pub kind: FormulaKind,
    pub terms: Vec<TypedSiteRef>,
    pub asserted_type: Option<NormalizedTypeId>,
    pub expected_types: Vec<ExpectedTypeConstraint>,
    pub candidate_set: Option<OpenCandidateSetId>,
    pub facts: Vec<TypeFactId>,
    pub status: FormulaStatus,
    pub deferred: Vec<FormulaDeferredReason>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CheckedFormulaDraft {
    site: TypedSiteRef,
    context: BindingContextId,
    source_range: SourceRange,
    recovery: NodeRecoveryState,
    kind: FormulaKind,
    terms: Vec<TypedSiteRef>,
    asserted_type: Option<NormalizedTypeId>,
    expected_types: Vec<ExpectedTypeConstraint>,
    candidate_set: Option<OpenCandidateSetId>,
    facts: Vec<TypeFactId>,
    status: FormulaStatus,
    deferred: Vec<FormulaDeferredReason>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum FormulaStatus {
    Checked,
    Partial,
    Error,
    Skipped,
}

impl FormulaStatus {
    const fn max_partial(self) -> Self {
        match self {
            Self::Checked => Self::Partial,
            Self::Partial | Self::Error | Self::Skipped => self,
        }
    }

    const fn max_error(self) -> Self {
        match self {
            Self::Skipped => Self::Skipped,
            Self::Checked | Self::Partial | Self::Error => Self::Error,
        }
    }

    const fn skip(self) -> Self {
        match self {
            Self::Error => Self::Error,
            Self::Checked | Self::Partial | Self::Skipped => Self::Skipped,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpectedTypeConstraint {
    pub term: TypedSiteRef,
    pub expected: NormalizedTypeId,
    pub status: TypeStatus,
    pub source_range: SourceRange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CheckedTermState {
    context: BindingContextId,
    readiness: CheckedTermReadiness,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CheckedTermReadiness {
    Ready,
    Partial,
    NotWellFormed,
}

struct TermFormulaCheckingState<'a> {
    symbols: &'a SymbolEnv,
    binding_env: &'a BindingEnv,
    normalized_types: NormalizedTypeTable,
    terms: CheckedTermTable,
    formulas: CheckedFormulaTable,
    candidate_sets: OpenCandidateSetTable,
    type_entries: TypeTable,
    facts: TypeFactTable,
    diagnostics: TypeDiagnosticTable,
    seen_terms: BTreeSet<TypedSiteRef>,
    seen_formulas: BTreeSet<TypedSiteRef>,
}

impl TermFormulaCheckingState<'_> {
    fn check_term(
        &mut self,
        input: TermInput,
        type_entries_by_site: &BTreeMap<TypedSiteRef, (NormalizedTypeId, TypeStatus)>,
    ) {
        let mut status = TermStatus::Inferred;
        let mut recovery = None;
        let mut deferred = BTreeSet::new();

        if !self.seen_terms.insert(input.site.clone()) {
            recovery = Some(self.diagnostic(
                Some(input.site.clone()),
                input.source_range,
                TypeDiagnosticClass::TypeEntry,
                TypeDiagnosticSeverity::Error,
                "checker.term.duplicate_site",
                DiagnosticRecoveryState::Degraded,
            ));
            status = status.max_partial();
        }

        if self.binding_env.contexts().get(input.context).is_none() {
            recovery = Some(self.diagnostic(
                Some(input.site.clone()),
                input.source_range,
                TypeDiagnosticClass::Context,
                TypeDiagnosticSeverity::Error,
                "checker.term.unknown_context",
                DiagnosticRecoveryState::Degraded,
            ));
            status = status.max_error();
        }

        self.check_term_kind(&input, &mut status, &mut recovery);

        for reason in input.deferred.iter().copied() {
            deferred.insert(reason);
            recovery = Some(self.term_deferred_diagnostic(&input, reason));
            status = status.max_partial();
        }

        if input.kind == TermKind::Unsupported {
            recovery = Some(self.diagnostic(
                Some(input.site.clone()),
                input.source_range,
                TypeDiagnosticClass::Recovery,
                TypeDiagnosticSeverity::Error,
                "checker.term.unsupported_payload",
                DiagnosticRecoveryState::Degraded,
            ));
            status = status.skip();
        }

        let expected_type = input.expected_type.as_ref().and_then(|expected| {
            self.normalized_type_for_site(
                &input.site,
                expected,
                type_entries_by_site,
                "checker.term.missing_expected_type",
                &mut status,
                &mut recovery,
            )
        });

        let candidate_set = if input.candidates.is_empty() {
            None
        } else {
            let (id, candidate_status) = self.build_candidate_set(
                input.site.clone(),
                candidate_kind_for_term(input.kind),
                input.source_range,
                input.candidates,
                type_entries_by_site,
            );
            if candidate_status != CandidateSetStatus::Open || status == TermStatus::Inferred {
                status = status.max_partial();
            }
            Some(id)
        };

        let (actual, normalized_status) = if let Some(candidate_set) = candidate_set {
            (
                TypeEntryActual::CandidateSet(candidate_set),
                TypeStatus::Unknown,
            )
        } else if let Some(result_type) = &input.result_type {
            match type_entries_by_site.get(&result_type.site) {
                Some((id, type_status)) => (TypeEntryActual::Known(*id), *type_status),
                None => {
                    recovery = Some(self.diagnostic(
                        Some(input.site.clone()),
                        input.source_range,
                        TypeDiagnosticClass::TypeEntry,
                        TypeDiagnosticSeverity::Error,
                        "checker.term.missing_normalized_result_type",
                        DiagnosticRecoveryState::Degraded,
                    ));
                    status = status.max_partial();
                    (TypeEntryActual::Absent, TypeStatus::Unknown)
                }
            }
        } else {
            (TypeEntryActual::Absent, TypeStatus::Unknown)
        };

        let type_status = term_type_status(status, normalized_status, &actual, &deferred);
        let type_entry = self.type_entries.insert(TypeEntryDraft {
            owner: input.site.clone(),
            expected: expected_type,
            actual,
            status: type_status,
            provenance: term_provenance(input.kind, recovery),
        });

        self.terms.insert(CheckedTermDraft {
            site: input.site,
            context: input.context,
            kind: input.kind,
            reference: input.reference,
            type_entry,
            expected_type,
            candidate_set,
            status,
            deferred: deferred.into_iter().collect(),
        });
    }

    fn check_formula(
        &mut self,
        input: FormulaInput,
        type_entries_by_site: &BTreeMap<TypedSiteRef, (NormalizedTypeId, TypeStatus)>,
    ) {
        let mut status = FormulaStatus::Checked;
        let mut recovery = None;
        let mut deferred = BTreeSet::new();

        if !self.seen_formulas.insert(input.site.clone()) {
            recovery = Some(self.diagnostic(
                Some(input.site.clone()),
                input.source_range,
                TypeDiagnosticClass::TypeEntry,
                TypeDiagnosticSeverity::Error,
                "checker.formula.duplicate_site",
                DiagnosticRecoveryState::Degraded,
            ));
            status = status.max_partial();
        }

        if self.binding_env.contexts().get(input.context).is_none() {
            recovery = Some(self.diagnostic(
                Some(input.site.clone()),
                input.source_range,
                TypeDiagnosticClass::Context,
                TypeDiagnosticSeverity::Error,
                "checker.formula.unknown_context",
                DiagnosticRecoveryState::Degraded,
            ));
            status = status.max_error();
        }

        if input.kind == FormulaKind::Unsupported {
            recovery = Some(self.diagnostic(
                Some(input.site.clone()),
                input.source_range,
                TypeDiagnosticClass::Recovery,
                TypeDiagnosticSeverity::Error,
                "checker.formula.unsupported_payload",
                DiagnosticRecoveryState::Degraded,
            ));
            status = status.skip();
        }

        self.check_formula_terms(&input, &mut status, &mut recovery);

        for reason in input.deferred.iter().copied() {
            deferred.insert(reason);
            recovery = Some(self.formula_deferred_diagnostic(&input, reason));
            status = status.max_partial();
        }

        let asserted_type = input.asserted_type.as_ref().and_then(|asserted| {
            self.normalized_type_for_formula(
                &input.site,
                asserted,
                type_entries_by_site,
                "checker.formula.missing_asserted_type",
                &mut status,
                &mut recovery,
            )
        });

        self.check_type_assertion_admissibility(
            &input,
            asserted_type,
            &mut status,
            &mut recovery,
            &mut deferred,
        );

        let expected_types = input
            .expected_types
            .iter()
            .filter_map(|expected| {
                self.expected_type_constraint(
                    &input.site,
                    expected,
                    type_entries_by_site,
                    &mut status,
                    &mut recovery,
                )
            })
            .collect::<Vec<_>>();

        if input.kind == FormulaKind::PredicateApplication
            && input.candidates.is_empty()
            && !input
                .deferred
                .contains(&FormulaDeferredReason::MissingPredicateSignaturePayload)
        {
            recovery = Some(self.diagnostic(
                Some(input.site.clone()),
                input.source_range,
                TypeDiagnosticClass::TypeEntry,
                TypeDiagnosticSeverity::Note,
                "checker.formula.external.predicate_signature_payload",
                DiagnosticRecoveryState::Degraded,
            ));
            status = status.max_partial();
        }

        let candidate_set = if input.candidates.is_empty() {
            None
        } else {
            let (id, candidate_status) = self.build_candidate_set(
                input.site.clone(),
                candidate_kind_for_formula(input.kind),
                input.source_range,
                input.candidates,
                type_entries_by_site,
            );
            if candidate_status != CandidateSetStatus::Open || status == FormulaStatus::Checked {
                status = status.max_partial();
            }
            Some(id)
        };

        let mut facts = Vec::new();
        let fact_status = if status == FormulaStatus::Checked {
            FactStatus::Known
        } else {
            FactStatus::Degraded
        };
        for fact in &input.facts {
            facts.push(self.facts.insert(TypeFactDraft {
                subject: fact.subject.clone(),
                predicate: fact.predicate.clone(),
                polarity: fact.polarity,
                provenance: FactProvenance::Inferred(TypeRuleId::new(format!(
                    "formula-{}",
                    formula_kind_name(input.kind)
                ))),
                status: fact_status,
            }));
        }

        self.formulas.insert(CheckedFormulaDraft {
            site: input.site,
            context: input.context,
            source_range: input.source_range,
            recovery: input.recovery,
            kind: input.kind,
            terms: input.terms,
            asserted_type,
            expected_types,
            candidate_set,
            facts,
            status,
            deferred: deferred.into_iter().collect(),
        });
        let _ = recovery;
    }

    fn check_type_assertion_admissibility(
        &mut self,
        input: &FormulaInput,
        asserted_type: Option<NormalizedTypeId>,
        status: &mut FormulaStatus,
        recovery: &mut Option<TypeDiagnosticId>,
        deferred: &mut BTreeSet<FormulaDeferredReason>,
    ) {
        if input.kind != FormulaKind::TypeAssertion {
            return;
        }
        let [subject] = input.terms.as_slice() else {
            *recovery = Some(self.diagnostic(
                Some(input.site.clone()),
                input.source_range,
                TypeDiagnosticClass::TypeEntry,
                TypeDiagnosticSeverity::Error,
                "checker.formula.type_assertion.subject_arity",
                DiagnosticRecoveryState::Degraded,
            ));
            *status = status.max_error();
            return;
        };
        if input.asserted_type.is_none() {
            *recovery = Some(self.diagnostic(
                Some(input.site.clone()),
                input.source_range,
                TypeDiagnosticClass::TypeEntry,
                TypeDiagnosticSeverity::Error,
                "checker.formula.missing_asserted_type",
                DiagnosticRecoveryState::Degraded,
            ));
            *status = status.max_partial();
            return;
        }
        if !matches!(
            self.checked_term_state(subject),
            Some(CheckedTermState {
                readiness: CheckedTermReadiness::Ready,
                ..
            })
        ) {
            return;
        }
        let Some(asserted_type) = asserted_type else {
            return;
        };
        if self
            .normalized_types
            .get(asserted_type)
            .is_none_or(|normalized| normalized.status != NormalizedTypeStatus::Known)
        {
            return;
        }
        let Some(actual_type) = self.checked_term_actual_type(subject) else {
            return;
        };
        if actual_type == asserted_type {
            return;
        }

        if let (Some(actual), Some(asserted)) = (
            self.normalized_types.get(actual_type),
            self.normalized_types.get(asserted_type),
        ) && actual.status == NormalizedTypeStatus::Known
            && asserted.status == NormalizedTypeStatus::Known
            && actual.head == TypeHeadRef::BuiltinSet
            && asserted.head == TypeHeadRef::BuiltinObject
            && actual.args.is_empty()
            && asserted.args.is_empty()
            && actual.attributes.is_empty()
            && asserted.attributes.is_empty()
        {
            return;
        }

        let reason = FormulaDeferredReason::MissingTypeAssertionReachabilityPayload;
        deferred.insert(reason);
        *recovery = Some(self.formula_deferred_diagnostic(input, reason));
        *status = status.max_partial();
    }

    fn check_formula_terms(
        &mut self,
        input: &FormulaInput,
        status: &mut FormulaStatus,
        recovery: &mut Option<TypeDiagnosticId>,
    ) {
        for term in &input.terms {
            match self.checked_term_state(term) {
                Some(term_state) => {
                    if !self.context_can_see_term(input.context, term_state.context) {
                        *recovery = Some(self.diagnostic(
                            Some(input.site.clone()),
                            input.source_range,
                            TypeDiagnosticClass::Context,
                            TypeDiagnosticSeverity::Error,
                            "checker.formula.term.context_not_visible",
                            DiagnosticRecoveryState::Degraded,
                        ));
                        *status = status.max_error();
                    }
                    match term_state.readiness {
                        CheckedTermReadiness::Ready => {}
                        CheckedTermReadiness::Partial => {
                            *recovery = Some(self.diagnostic(
                                Some(input.site.clone()),
                                input.source_range,
                                TypeDiagnosticClass::TypeEntry,
                                TypeDiagnosticSeverity::Note,
                                "checker.formula.term.partial",
                                DiagnosticRecoveryState::Degraded,
                            ));
                            *status = status.max_partial();
                        }
                        CheckedTermReadiness::NotWellFormed => {
                            *recovery = Some(self.diagnostic(
                                Some(input.site.clone()),
                                input.source_range,
                                TypeDiagnosticClass::TypeEntry,
                                TypeDiagnosticSeverity::Error,
                                "checker.formula.term.not_well_formed",
                                DiagnosticRecoveryState::Degraded,
                            ));
                            *status = status.max_error();
                        }
                    }
                }
                None => {
                    *recovery = Some(self.diagnostic(
                        Some(input.site.clone()),
                        input.source_range,
                        TypeDiagnosticClass::TypeEntry,
                        TypeDiagnosticSeverity::Error,
                        "checker.formula.term.missing",
                        DiagnosticRecoveryState::Degraded,
                    ));
                    *status = status.max_error();
                }
            }
        }
    }

    fn checked_term_state(&self, site: &TypedSiteRef) -> Option<CheckedTermState> {
        let term = self
            .terms
            .iter()
            .map(|(_, term)| term)
            .find(|term| &term.site == site)?;
        let type_entry = self.type_entries.get(term.type_entry);
        let readiness = match (term.status, type_entry.map(|entry| entry.status)) {
            (TermStatus::Inferred, Some(TypeStatus::Known | TypeStatus::Assumed)) => {
                CheckedTermReadiness::Ready
            }
            (TermStatus::Inferred | TermStatus::Partial, Some(TypeStatus::Unknown)) => {
                CheckedTermReadiness::Partial
            }
            (TermStatus::Inferred | TermStatus::Partial, Some(TypeStatus::Error)) => {
                CheckedTermReadiness::NotWellFormed
            }
            (TermStatus::Inferred | TermStatus::Partial, Some(TypeStatus::Skipped) | None) => {
                CheckedTermReadiness::NotWellFormed
            }
            (TermStatus::Partial, Some(TypeStatus::Known | TypeStatus::Assumed)) => {
                CheckedTermReadiness::Partial
            }
            (TermStatus::Error | TermStatus::Skipped, _) => CheckedTermReadiness::NotWellFormed,
        };
        Some(CheckedTermState {
            context: term.context,
            readiness,
        })
    }

    fn checked_term_actual_type(&self, site: &TypedSiteRef) -> Option<NormalizedTypeId> {
        let term = self
            .terms
            .iter()
            .map(|(_, term)| term)
            .find(|term| &term.site == site)?;
        let entry = self.type_entries.get(term.type_entry)?;
        match entry.actual {
            TypeEntryActual::Known(actual) => Some(actual),
            TypeEntryActual::CandidateSet(_) | TypeEntryActual::Absent => None,
        }
    }

    fn context_can_see_term(
        &self,
        formula_context: BindingContextId,
        term_context: BindingContextId,
    ) -> bool {
        let mut cursor = Some(formula_context);
        while let Some(context) = cursor {
            if context == term_context {
                return true;
            }
            cursor = self
                .binding_env
                .contexts()
                .get(context)
                .and_then(|context| context.parent);
        }
        false
    }

    fn check_term_kind(
        &mut self,
        input: &TermInput,
        status: &mut TermStatus,
        recovery: &mut Option<TypeDiagnosticId>,
    ) {
        match input.kind {
            TermKind::Variable => match &input.reference {
                Some(TermReference::Binding(binding)) => {
                    self.check_term_binding_reference(input, *binding, status, recovery);
                }
                Some(TermReference::Symbol(symbol)) => {
                    if self.symbols.symbols().get(symbol).is_none() {
                        *recovery = Some(self.diagnostic(
                            Some(input.site.clone()),
                            input.source_range,
                            TypeDiagnosticClass::TypeEntry,
                            TypeDiagnosticSeverity::Error,
                            "checker.term.reference.unknown_symbol",
                            DiagnosticRecoveryState::Degraded,
                        ));
                        *status = status.max_error();
                    }
                }
                None => {
                    *recovery = Some(self.diagnostic(
                        Some(input.site.clone()),
                        input.source_range,
                        TypeDiagnosticClass::TypeEntry,
                        TypeDiagnosticSeverity::Note,
                        "checker.term.external.reference_payload",
                        DiagnosticRecoveryState::Degraded,
                    ));
                    *status = status.max_partial();
                }
            },
            TermKind::It if input.result_type.is_none() => {
                *recovery = Some(self.diagnostic(
                    Some(input.site.clone()),
                    input.source_range,
                    TypeDiagnosticClass::TypeEntry,
                    TypeDiagnosticSeverity::Error,
                    "checker.term.it.missing_current_result_type",
                    DiagnosticRecoveryState::Degraded,
                ));
                *status = status.max_error();
            }
            TermKind::Numeral if input.result_type.is_none() => {
                *recovery = Some(self.diagnostic(
                    Some(input.site.clone()),
                    input.source_range,
                    TypeDiagnosticClass::TypeEntry,
                    TypeDiagnosticSeverity::Note,
                    "checker.term.external.numeric_type_payload",
                    DiagnosticRecoveryState::Degraded,
                ));
                *status = status.max_partial();
            }
            TermKind::FunctorApplication
            | TermKind::SelectorAccess
            | TermKind::StructureConstructor
                if input.result_type.is_none() && input.candidates.is_empty() =>
            {
                *recovery = Some(self.diagnostic(
                    Some(input.site.clone()),
                    input.source_range,
                    TypeDiagnosticClass::TypeEntry,
                    TypeDiagnosticSeverity::Note,
                    "checker.term.external.signature_payload",
                    DiagnosticRecoveryState::Degraded,
                ));
                *status = status.max_partial();
            }
            TermKind::Parenthesized
            | TermKind::SetEnumeration
            | TermKind::SetComprehension
            | TermKind::Choice
            | TermKind::SourceQua
                if input.result_type.is_none() && input.candidates.is_empty() =>
            {
                *recovery = Some(self.diagnostic(
                    Some(input.site.clone()),
                    input.source_range,
                    TypeDiagnosticClass::TypeEntry,
                    TypeDiagnosticSeverity::Note,
                    "checker.term.external.result_type_payload",
                    DiagnosticRecoveryState::Degraded,
                ));
                *status = status.max_partial();
            }
            _ => {}
        }
    }

    fn check_term_binding_reference(
        &mut self,
        input: &TermInput,
        binding: BindingId,
        status: &mut TermStatus,
        recovery: &mut Option<TypeDiagnosticId>,
    ) {
        if self.binding_env.bindings().get(binding).is_none() {
            *recovery = Some(self.diagnostic(
                Some(input.site.clone()),
                input.source_range,
                TypeDiagnosticClass::TypeEntry,
                TypeDiagnosticSeverity::Error,
                "checker.term.reference.unknown_binding",
                DiagnosticRecoveryState::Degraded,
            ));
            *status = status.max_error();
            return;
        }
        let is_visible = self
            .binding_env
            .contexts()
            .get(input.context)
            .is_some_and(|context| context.visible_bindings.contains(&binding));
        if !is_visible {
            *recovery = Some(self.diagnostic(
                Some(input.site.clone()),
                input.source_range,
                TypeDiagnosticClass::Context,
                TypeDiagnosticSeverity::Error,
                "checker.term.reference.binding_not_visible",
                DiagnosticRecoveryState::Degraded,
            ));
            *status = status.max_error();
        }
    }

    fn normalized_type_for_site(
        &mut self,
        owner: &TypedSiteRef,
        input: &TypeExpressionInput,
        type_entries_by_site: &BTreeMap<TypedSiteRef, (NormalizedTypeId, TypeStatus)>,
        message_key: &str,
        status: &mut TermStatus,
        recovery: &mut Option<TypeDiagnosticId>,
    ) -> Option<NormalizedTypeId> {
        match type_entries_by_site.get(&input.site) {
            Some((id, type_status)) => {
                if *type_status != TypeStatus::Known {
                    *status = status.max_partial();
                }
                Some(*id)
            }
            None => {
                *recovery = Some(self.diagnostic(
                    Some(owner.clone()),
                    input.source_range,
                    TypeDiagnosticClass::TypeEntry,
                    TypeDiagnosticSeverity::Error,
                    message_key,
                    DiagnosticRecoveryState::Degraded,
                ));
                *status = status.max_partial();
                None
            }
        }
    }

    fn normalized_type_for_formula(
        &mut self,
        owner: &TypedSiteRef,
        input: &TypeExpressionInput,
        type_entries_by_site: &BTreeMap<TypedSiteRef, (NormalizedTypeId, TypeStatus)>,
        message_key: &str,
        status: &mut FormulaStatus,
        recovery: &mut Option<TypeDiagnosticId>,
    ) -> Option<NormalizedTypeId> {
        match type_entries_by_site.get(&input.site) {
            Some((id, type_status)) => {
                if *type_status != TypeStatus::Known {
                    *status = status.max_partial();
                }
                Some(*id)
            }
            None => {
                *recovery = Some(self.diagnostic(
                    Some(owner.clone()),
                    input.source_range,
                    TypeDiagnosticClass::TypeEntry,
                    TypeDiagnosticSeverity::Error,
                    message_key,
                    DiagnosticRecoveryState::Degraded,
                ));
                *status = status.max_partial();
                None
            }
        }
    }

    fn expected_type_constraint(
        &mut self,
        owner: &TypedSiteRef,
        input: &ExpectedTypeInput,
        type_entries_by_site: &BTreeMap<TypedSiteRef, (NormalizedTypeId, TypeStatus)>,
        status: &mut FormulaStatus,
        recovery: &mut Option<TypeDiagnosticId>,
    ) -> Option<ExpectedTypeConstraint> {
        match type_entries_by_site.get(&input.expected.site) {
            Some((id, type_status)) => {
                if *type_status != TypeStatus::Known {
                    *status = status.max_partial();
                }
                Some(ExpectedTypeConstraint {
                    term: input.term.clone(),
                    expected: *id,
                    status: *type_status,
                    source_range: input.source_range,
                })
            }
            None => {
                *recovery = Some(self.diagnostic(
                    Some(owner.clone()),
                    input.source_range,
                    TypeDiagnosticClass::TypeEntry,
                    TypeDiagnosticSeverity::Error,
                    "checker.formula.missing_expected_type",
                    DiagnosticRecoveryState::Degraded,
                ));
                *status = status.max_partial();
                None
            }
        }
    }

    fn build_candidate_set(
        &mut self,
        owner: TypedSiteRef,
        kind: CandidateSetKind,
        source_range: SourceRange,
        candidates: Vec<OpenCandidateInput>,
        type_entries_by_site: &BTreeMap<TypedSiteRef, (NormalizedTypeId, TypeStatus)>,
    ) -> (OpenCandidateSetId, CandidateSetStatus) {
        let mut set_status = CandidateSetStatus::Open;
        let mut open_candidates = Vec::new();
        for candidate in candidates {
            let mut candidate_status = CandidateStatus::Viable;
            let result_type = candidate.result_type.as_ref().and_then(|result_type| {
                match type_entries_by_site.get(&result_type.site) {
                    Some((id, status)) => {
                        if *status != TypeStatus::Known {
                            candidate_status = CandidateStatus::Degraded;
                            set_status = CandidateSetStatus::Degraded;
                        }
                        Some(*id)
                    }
                    None => {
                        candidate_status = CandidateStatus::Degraded;
                        set_status = CandidateSetStatus::Degraded;
                        self.diagnostic(
                            Some(owner.clone()),
                            result_type.source_range,
                            TypeDiagnosticClass::TypeEntry,
                            TypeDiagnosticSeverity::Error,
                            "checker.candidate.missing_result_type",
                            DiagnosticRecoveryState::Degraded,
                        );
                        None
                    }
                }
            });
            let mut required_types = Vec::new();
            for required in &candidate.required_types {
                match type_entries_by_site.get(&required.site) {
                    Some((id, status)) => {
                        if *status != TypeStatus::Known {
                            candidate_status = CandidateStatus::Degraded;
                            set_status = CandidateSetStatus::Degraded;
                        }
                        required_types.push(*id);
                    }
                    None => {
                        candidate_status = CandidateStatus::Degraded;
                        set_status = CandidateSetStatus::Degraded;
                        self.diagnostic(
                            Some(owner.clone()),
                            required.source_range,
                            TypeDiagnosticClass::TypeEntry,
                            TypeDiagnosticSeverity::Error,
                            "checker.candidate.missing_required_type",
                            DiagnosticRecoveryState::Degraded,
                        );
                    }
                }
            }
            open_candidates.push(OpenCandidate {
                identity: candidate.identity,
                result_type,
                required_types,
                source_range: candidate.source_range,
                status: candidate_status,
            });
        }
        let id = self.candidate_sets.insert(OpenCandidateSetDraft {
            owner,
            kind,
            candidates: open_candidates,
            status: set_status,
            source_range,
        });
        (id, set_status)
    }

    fn term_deferred_diagnostic(
        &mut self,
        input: &TermInput,
        reason: TermDeferredReason,
    ) -> TypeDiagnosticId {
        self.diagnostic(
            Some(input.site.clone()),
            input.source_range,
            TypeDiagnosticClass::TypeEntry,
            TypeDiagnosticSeverity::Note,
            term_deferred_message_key(reason),
            DiagnosticRecoveryState::Recovery,
        )
    }

    fn formula_deferred_diagnostic(
        &mut self,
        input: &FormulaInput,
        reason: FormulaDeferredReason,
    ) -> TypeDiagnosticId {
        self.diagnostic(
            Some(input.site.clone()),
            input.source_range,
            TypeDiagnosticClass::TypeFact,
            TypeDiagnosticSeverity::Note,
            formula_deferred_message_key(reason),
            DiagnosticRecoveryState::Recovery,
        )
    }

    fn diagnostic(
        &mut self,
        owner: Option<TypedSiteRef>,
        source_range: SourceRange,
        class: TypeDiagnosticClass,
        severity: TypeDiagnosticSeverity,
        message_key: &str,
        recovery: DiagnosticRecoveryState,
    ) -> TypeDiagnosticId {
        self.diagnostics.insert(TypeDiagnosticDraft {
            owner,
            source_range,
            class,
            severity,
            message_key: message_key.to_owned(),
            recovery,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclarationContextInput {
    pub binding_context: BindingContextId,
    pub site: TypedSiteRef,
    pub source_range: SourceRange,
}

impl DeclarationContextInput {
    pub fn new(
        binding_context: BindingContextId,
        site: TypedSiteRef,
        source_range: SourceRange,
    ) -> Self {
        Self {
            binding_context,
            site,
            source_range,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceReserveDeclarationBridge {
    source_id: SourceId,
    module_id: ModuleId,
    source_range: SourceRange,
    bindings: Vec<SourceReserveBindingInput>,
}

impl SourceReserveDeclarationBridge {
    pub fn new(
        source_id: SourceId,
        module_id: ModuleId,
        source_range: SourceRange,
        bindings: Vec<SourceReserveBindingInput>,
    ) -> Result<Self, String> {
        if bindings.is_empty() {
            return Err("source reserve bridge requires at least one binding".to_owned());
        }
        if source_range.source_id != source_id {
            return Err("source reserve bridge range uses a different source id".to_owned());
        }
        for (index, binding) in bindings.iter().enumerate() {
            binding.validate(source_id, index)?;
        }
        Ok(Self {
            source_id,
            module_id,
            source_range,
            bindings,
        })
    }

    pub const fn source_id(&self) -> SourceId {
        self.source_id
    }

    pub const fn source_range(&self) -> SourceRange {
        self.source_range
    }

    pub const fn module_id(&self) -> &ModuleId {
        &self.module_id
    }

    pub fn bindings(&self) -> &[SourceReserveBindingInput] {
        &self.bindings
    }

    pub const fn module_context(&self) -> BindingContextId {
        BindingContextId::new(0)
    }

    pub fn root_node(&self) -> TypedNodeId {
        TypedNodeId::new(self.bindings.len() * 2)
    }

    pub const fn type_node(&self, index: usize) -> TypedNodeId {
        TypedNodeId::new(index * 2)
    }

    pub const fn declaration_node(&self, index: usize) -> TypedNodeId {
        TypedNodeId::new(index * 2 + 1)
    }

    pub fn check(&self, symbols: &SymbolEnv) -> Result<SourceReserveDeclarationHandoff, String> {
        self.check_with_type_normalizer(symbols, TypeNormalizer::default())
    }

    pub fn check_with_mode_expansions(
        &self,
        symbols: &SymbolEnv,
        mode_expansions: impl IntoIterator<Item = (SymbolId, ModeExpansion)>,
    ) -> Result<SourceReserveDeclarationHandoff, String> {
        self.check_with_type_normalizer(symbols, TypeNormalizer::new(mode_expansions))
    }

    /// Builds the real legacy reserve binding environment without invoking type
    /// normalization or declaration checking.
    pub fn prepare_binding_env(&self, symbols: &SymbolEnv) -> Result<BindingEnv, String> {
        if symbols.module_id() != &self.module_id {
            return Err("source reserve bridge symbol environment module mismatch".to_owned());
        }
        self.validate_symbol_heads(symbols)?;
        self.binding_env()
    }

    fn check_with_type_normalizer(
        &self,
        symbols: &SymbolEnv,
        normalizer: TypeNormalizer,
    ) -> Result<SourceReserveDeclarationHandoff, String> {
        if symbols.module_id() != &self.module_id {
            return Err("source reserve bridge symbol environment module mismatch".to_owned());
        }
        self.validate_symbol_heads(symbols)?;
        let binding_env = self.binding_env()?;
        let context_inputs = vec![DeclarationContextInput::new(
            self.module_context(),
            TypedSiteRef::Node(self.root_node()),
            self.source_range,
        )];
        let declaration_inputs = self
            .bindings
            .iter()
            .enumerate()
            .map(|(index, binding)| {
                let type_site = TypedSiteRef::Node(self.type_node(index));
                let mut declaration = DeclarationInput::new(
                    BindingId::new(index),
                    self.module_context(),
                    TypedSiteRef::Node(self.declaration_node(index)),
                    binding.binding_range,
                    DeclarationKind::ReservedVariable,
                )
                .with_type_expression(
                    TypeExpressionInput::new(
                        type_site.clone(),
                        binding.type_range,
                        binding.type_spelling.clone(),
                        binding.type_head.clone(),
                    )
                    .with_attributes(binding.type_attributes.clone()),
                )
                .with_reserved_default(ReservedDefaultPayload::new(type_site, false));
                let symbol_head_kind = match &binding.type_head {
                    TypeHeadInput::Symbol(symbol) => {
                        symbols.symbols().get(symbol).map(|entry| entry.kind())
                    }
                    _ => None,
                };
                let symbol_head_has_mode_expansion = match &binding.type_head {
                    TypeHeadInput::Symbol(symbol)
                        if matches!(symbol_head_kind, Some(SymbolKind::Mode)) =>
                    {
                        normalizer.mode_expansions.contains_key(symbol)
                    }
                    _ => false,
                };
                let mode_expansion_requires_evidence = match &binding.type_head {
                    TypeHeadInput::Symbol(symbol)
                        if matches!(symbol_head_kind, Some(SymbolKind::Mode)) =>
                    {
                        mode_expansion_requires_evidence_query(
                            symbols,
                            &normalizer.mode_expansions,
                            symbol,
                        )
                    }
                    _ => false,
                };
                if matches!(symbol_head_kind, Some(SymbolKind::Structure))
                    || mode_expansion_requires_evidence
                    || (!binding.type_attributes.is_empty()
                        && (!matches!(symbol_head_kind, Some(SymbolKind::Mode))
                            || symbol_head_has_mode_expansion))
                {
                    declaration = declaration
                        .with_deferred(vec![DeclarationDeferredReason::MissingEvidenceQuery]);
                }
                declaration
            })
            .collect::<Vec<_>>();
        let declarations = DeclarationChecker::new(normalizer).check(
            symbols,
            &binding_env,
            context_inputs,
            declaration_inputs,
        );

        Ok(SourceReserveDeclarationHandoff {
            binding_env,
            declarations,
        })
    }

    fn validate_symbol_heads(&self, symbols: &SymbolEnv) -> Result<(), String> {
        for (index, binding) in self.bindings.iter().enumerate() {
            for (attribute_index, attribute) in binding.type_attributes.iter().enumerate() {
                let entry = symbols.symbols().get(&attribute.symbol).ok_or_else(|| {
                    format!(
                        "source reserve binding {index} attribute {attribute_index} is missing from SymbolEnv"
                    )
                })?;
                if !matches!(entry.kind(), SymbolKind::Attribute) {
                    return Err(format!(
                        "source reserve binding {index} attribute {attribute_index} is not a supported local attribute"
                    ));
                }
                let contribution =
                    symbols
                        .contributions()
                        .get(entry.contribution())
                        .ok_or_else(|| {
                            format!(
                                "source reserve binding {index} attribute {attribute_index} contribution is missing from SymbolEnv"
                            )
                        })?;
                let local_source_attribute = attribute.symbol.module() == &self.module_id
                    && contribution.module() == &self.module_id
                    && matches!(contribution.kind(), ContributionKind::LocalSource { .. });
                let imported_fixture_attribute = attribute.symbol.module() != &self.module_id
                    && contribution.module() == attribute.symbol.module()
                    && matches!(contribution.kind(), ContributionKind::ImportedSource { .. })
                    && attribute.symbol.module().path().as_str() == "parser.type_fixtures"
                    && matches!(entry.primary_spelling(), "TypeCaseAttr" | "empty");
                if imported_fixture_attribute {
                    let supported_imported_fixture_attribute = match entry.primary_spelling() {
                        "TypeCaseAttr" => matches!(binding.type_head, TypeHeadInput::BuiltinSet),
                        "empty" => {
                            matches!(binding.type_head, TypeHeadInput::BuiltinSet)
                                || (matches!(binding.type_head, TypeHeadInput::BuiltinObject)
                                    && binding.type_attributes.len() == 1
                                    && matches!(attribute.polarity, AttributePolarity::Negative))
                        }
                        _ => false,
                    };
                    if !supported_imported_fixture_attribute {
                        return Err(format!(
                            "source reserve binding {index} imported fixture attribute {attribute_index} is not supported for this source type expression"
                        ));
                    }
                }
                if !local_source_attribute && !imported_fixture_attribute {
                    return Err(format!(
                        "source reserve binding {index} attribute {attribute_index} is not backed by supported source provenance"
                    ));
                }
            }
            let TypeHeadInput::Symbol(symbol) = &binding.type_head else {
                continue;
            };
            let entry = symbols.symbols().get(symbol).ok_or_else(|| {
                format!("source reserve binding {index} symbol head is missing from SymbolEnv")
            })?;
            if !matches!(entry.kind(), SymbolKind::Mode | SymbolKind::Structure) {
                return Err(format!(
                    "source reserve binding {index} symbol head is not a supported source type head"
                ));
            }
            let contribution = symbols
                .contributions()
                .get(entry.contribution())
                .ok_or_else(|| {
                    format!(
                        "source reserve binding {index} symbol head has an unknown source contribution"
                    )
                })?;
            let local_source_head = symbol.module() == &self.module_id
                && contribution.module() == &self.module_id
                && matches!(contribution.kind(), ContributionKind::LocalSource { .. });
            let imported_mode_head = symbol.module() != &self.module_id
                && matches!(entry.kind(), SymbolKind::Mode)
                && contribution.module() == symbol.module()
                && matches!(contribution.kind(), ContributionKind::ImportedSource { .. })
                && symbol.module().path().as_str() == "parser.type_fixtures"
                && entry.primary_spelling() == "TypeCaseMode";
            let imported_structure_head = symbol.module() != &self.module_id
                && matches!(entry.kind(), SymbolKind::Structure)
                && contribution.module() == symbol.module()
                && matches!(contribution.kind(), ContributionKind::ImportedSource { .. })
                && symbol.module().path().as_str() == "parser.type_fixtures"
                && matches!(entry.primary_spelling(), "R" | "TypeCaseStruct");
            if !local_source_head && !imported_mode_head && !imported_structure_head {
                return Err(format!(
                    "source reserve binding {index} symbol head is not backed by supported source provenance"
                ));
            }
        }
        Ok(())
    }

    fn binding_env(&self) -> Result<BindingEnv, String> {
        let binding_ids = (0..self.bindings.len())
            .map(BindingId::new)
            .collect::<Vec<_>>();
        let mut contexts = BindingContextTable::new();
        contexts.insert(BindingContextDraft {
            owner: crate::binding_env::BindingContextOwner::Module,
            parent: None,
            layer: BindingContextLayer::Module,
            lexical_scope: None,
            bindings: binding_ids.clone(),
            visible_bindings: binding_ids,
            recovery: BindingContextRecovery::Normal,
        });

        let mut bindings = BindingTable::new();
        for (index, binding) in self.bindings.iter().enumerate() {
            bindings.insert(BindingDraft {
                spelling: binding.spelling.clone(),
                kind: BindingKind::ReservedVariable,
                identity: BinderIdentity::ReservedVariable {
                    spelling: binding.spelling.clone(),
                    declaration_range: binding.binding_range,
                },
                owner_context: self.module_context(),
                declaration_range: binding.binding_range,
                visible_after_ordinal: index,
                type_site: BindingTypeSite::Source(binding.type_range),
                status: BindingStatus::Reserved,
                captured: CapturedFreeVariables::default(),
                diagnostics: Vec::new(),
                recovery: BindingRecoveryState::Normal,
            });
        }

        BindingEnv::try_new(BindingEnvParts {
            source_id: self.source_id,
            module_id: self.module_id.clone(),
            contexts,
            bindings,
            diagnostics: BindingDiagnosticTable::new(),
        })
        .map_err(|error| error.to_string())
    }
}

fn mode_expansion_requires_evidence_query(
    symbols: &SymbolEnv,
    mode_expansions: &BTreeMap<SymbolId, ModeExpansion>,
    symbol: &SymbolId,
) -> bool {
    let mut visiting = BTreeSet::new();
    let mut current = symbol;
    while visiting.insert(current.clone()) {
        let Some(expansion) = mode_expansions.get(current) else {
            return false;
        };
        if !expansion.attributes.is_empty() || !expansion.radix.attributes.is_empty() {
            return true;
        }
        let TypeHeadInput::Symbol(radix) = &expansion.radix.head else {
            return false;
        };
        match symbols.symbols().get(radix).map(|entry| entry.kind()) {
            Some(SymbolKind::Structure) => return true,
            Some(SymbolKind::Mode) => current = radix,
            _ => return false,
        }
    }
    false
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceReserveBindingInput {
    pub spelling: String,
    pub binding_range: SourceRange,
    pub type_range: SourceRange,
    pub type_spelling: String,
    pub type_head: TypeHeadInput,
    pub type_attributes: Vec<AttributeInput>,
}

impl SourceReserveBindingInput {
    pub fn new(
        spelling: impl Into<String>,
        binding_range: SourceRange,
        type_range: SourceRange,
        type_spelling: impl Into<String>,
        type_head: TypeHeadInput,
    ) -> Self {
        Self {
            spelling: spelling.into(),
            binding_range,
            type_range,
            type_spelling: type_spelling.into(),
            type_head,
            type_attributes: Vec::new(),
        }
    }

    pub fn with_type_attributes(mut self, type_attributes: Vec<AttributeInput>) -> Self {
        self.type_attributes = type_attributes;
        self
    }

    fn validate(&self, source_id: SourceId, index: usize) -> Result<(), String> {
        if self.spelling.is_empty() {
            return Err(format!("source reserve binding {index} has empty spelling"));
        }
        if self.type_spelling.is_empty() {
            return Err(format!(
                "source reserve binding {index} has empty type spelling"
            ));
        }
        if self.binding_range.source_id != source_id || self.type_range.source_id != source_id {
            return Err(format!(
                "source reserve binding {index} range uses a different source id"
            ));
        }
        if !matches!(
            &self.type_head,
            TypeHeadInput::BuiltinSet | TypeHeadInput::BuiltinObject | TypeHeadInput::Symbol(_)
        ) {
            return Err(format!(
                "source reserve binding {index} is not a supported reserve type head"
            ));
        }
        for (attribute_index, attribute) in self.type_attributes.iter().enumerate() {
            if attribute.source_range.source_id != source_id {
                return Err(format!(
                    "source reserve binding {index} attribute {attribute_index} range uses a different source id"
                ));
            }
            if !attribute.args.is_empty() {
                return Err(format!(
                    "source reserve binding {index} attribute {attribute_index} has unsupported arguments"
                ));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceReserveDeclarationHandoff {
    binding_env: BindingEnv,
    declarations: DeclarationCheckingOutput,
}

impl SourceReserveDeclarationHandoff {
    pub const fn binding_env(&self) -> &BindingEnv {
        &self.binding_env
    }

    pub const fn declarations(&self) -> &DeclarationCheckingOutput {
        &self.declarations
    }

    pub fn into_parts(self) -> (BindingEnv, DeclarationCheckingOutput) {
        (self.binding_env, self.declarations)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclarationInput {
    pub binding: BindingId,
    pub context: BindingContextId,
    pub site: TypedSiteRef,
    pub source_range: SourceRange,
    pub kind: DeclarationKind,
    pub type_expression: Option<TypeExpressionInput>,
    pub reserved_default: Option<ReservedDefaultPayload>,
    pub deferred: Vec<DeclarationDeferredReason>,
    pub assumptions: Vec<DeclarationAssumptionInput>,
}

impl DeclarationInput {
    pub fn new(
        binding: BindingId,
        context: BindingContextId,
        site: TypedSiteRef,
        source_range: SourceRange,
        kind: DeclarationKind,
    ) -> Self {
        Self {
            binding,
            context,
            site,
            source_range,
            kind,
            type_expression: None,
            reserved_default: None,
            deferred: Vec::new(),
            assumptions: Vec::new(),
        }
    }

    pub fn with_type_expression(mut self, type_expression: TypeExpressionInput) -> Self {
        self.type_expression = Some(type_expression);
        self
    }

    pub fn with_reserved_default(mut self, reserved_default: ReservedDefaultPayload) -> Self {
        self.reserved_default = Some(reserved_default);
        self
    }

    pub fn with_deferred(mut self, deferred: Vec<DeclarationDeferredReason>) -> Self {
        self.deferred = deferred;
        self
    }

    pub fn with_assumptions(mut self, assumptions: Vec<DeclarationAssumptionInput>) -> Self {
        self.assumptions = assumptions;
        self
    }

    fn uses_explicit_type_payload(&self) -> bool {
        if self.kind == DeclarationKind::ReservedVariable
            && self
                .reserved_default
                .as_ref()
                .is_some_and(|payload| payload.shadowed_by_local)
        {
            return false;
        }
        self.type_expression.is_some()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum DeclarationKind {
    Let,
    ReservedVariable,
    QuantifiedVariable,
    Given,
    Consider,
    Take,
    Set,
    DefinitionParameter,
    DefFuncFormal,
    DefPredFormal,
    ReconsiderExisting,
    ReconsiderNew,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReservedDefaultPayload {
    pub type_site: TypedSiteRef,
    pub shadowed_by_local: bool,
}

impl ReservedDefaultPayload {
    pub const fn new(type_site: TypedSiteRef, shadowed_by_local: bool) -> Self {
        Self {
            type_site,
            shadowed_by_local,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum DeclarationDeferredReason {
    MissingTypePayload,
    MissingReservedDefaultPayload,
    MissingRightHandSidePayload,
    MissingDefinitionBodyPayload,
    MissingEvidenceQuery,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclarationAssumptionInput {
    pub predicate: TypePredicateRef,
    pub source_range: SourceRange,
}

impl DeclarationAssumptionInput {
    pub fn new(predicate: TypePredicateRef, source_range: SourceRange) -> Self {
        Self {
            predicate,
            source_range,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CheckedDeclarationTable {
    entries: Vec<CheckedDeclaration>,
}

impl CheckedDeclarationTable {
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    fn insert(&mut self, draft: CheckedDeclarationDraft) -> CheckedDeclarationId {
        let id = CheckedDeclarationId::new(self.entries.len());
        self.entries.push(CheckedDeclaration {
            id,
            binding: draft.binding,
            context: draft.context,
            site: draft.site,
            kind: draft.kind,
            type_entry: draft.type_entry,
            type_site: draft.type_site,
            facts: draft.facts,
            status: draft.status,
            deferred: draft.deferred,
        });
        id
    }

    pub fn get(&self, id: CheckedDeclarationId) -> Option<&CheckedDeclaration> {
        self.entries.get(id.index())
    }

    pub fn iter(&self) -> impl Iterator<Item = (CheckedDeclarationId, &CheckedDeclaration)> {
        self.entries.iter().map(|entry| (entry.id, entry))
    }

    pub const fn len(&self) -> usize {
        self.entries.len()
    }

    pub const fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CheckedDeclarationId(usize);

impl CheckedDeclarationId {
    pub const fn new(index: usize) -> Self {
        Self(index)
    }

    pub const fn index(self) -> usize {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedDeclaration {
    pub id: CheckedDeclarationId,
    pub binding: BindingId,
    pub context: BindingContextId,
    pub site: TypedSiteRef,
    pub kind: DeclarationKind,
    pub type_entry: Option<TypeEntryId>,
    pub type_site: Option<TypedSiteRef>,
    pub facts: Vec<TypeFactId>,
    pub status: DeclarationStatus,
    pub deferred: Vec<DeclarationDeferredReason>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CheckedDeclarationDraft {
    binding: BindingId,
    context: BindingContextId,
    site: TypedSiteRef,
    kind: DeclarationKind,
    type_entry: Option<TypeEntryId>,
    type_site: Option<TypedSiteRef>,
    facts: Vec<TypeFactId>,
    status: DeclarationStatus,
    deferred: Vec<DeclarationDeferredReason>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum DeclarationStatus {
    Checked,
    Partial,
    Error,
}

struct DeclarationCheckingState<'a> {
    binding_env: &'a BindingEnv,
    normalized_types: NormalizedTypeTable,
    declarations: CheckedDeclarationTable,
    type_entries: TypeTable,
    facts: TypeFactTable,
    diagnostics: TypeDiagnosticTable,
    seen_sites: BTreeSet<TypedSiteRef>,
    seen_bindings: BTreeSet<BindingId>,
    context_bindings: BTreeMap<BindingContextId, BTreeSet<BindingTypeRef>>,
    context_facts: BTreeMap<BindingContextId, BTreeSet<TypeFactId>>,
}

impl DeclarationCheckingState<'_> {
    fn check_declaration(
        &mut self,
        input: DeclarationInput,
        type_entries_by_site: &BTreeMap<TypedSiteRef, (NormalizedTypeId, TypeStatus)>,
    ) {
        let mut status = DeclarationStatus::Checked;
        let mut recovery = None;
        let mut type_entry = None;
        let mut type_site = None;
        let mut deferred = BTreeSet::new();
        let mut facts = Vec::new();

        if !self.seen_sites.insert(input.site.clone()) {
            recovery = Some(self.diagnostic(
                Some(input.site.clone()),
                input.source_range,
                TypeDiagnosticClass::TypeEntry,
                TypeDiagnosticSeverity::Error,
                "checker.declaration.duplicate_site",
                DiagnosticRecoveryState::Degraded,
            ));
            status = DeclarationStatus::Partial;
        }

        if input.kind != DeclarationKind::ReconsiderExisting
            && !self.seen_bindings.insert(input.binding)
        {
            recovery = Some(self.diagnostic(
                Some(input.site.clone()),
                input.source_range,
                TypeDiagnosticClass::TypeEntry,
                TypeDiagnosticSeverity::Error,
                "checker.declaration.duplicate_binding",
                DiagnosticRecoveryState::Degraded,
            ));
            status = DeclarationStatus::Partial;
        }

        match self.binding_env.bindings().get(input.binding) {
            Some(binding) => {
                if !binding_context_matches_declaration(
                    self.binding_env,
                    input.binding,
                    binding.owner_context,
                    input.context,
                    input.kind,
                ) {
                    recovery = Some(self.diagnostic(
                        Some(input.site.clone()),
                        input.source_range,
                        TypeDiagnosticClass::Context,
                        TypeDiagnosticSeverity::Error,
                        "checker.declaration.binding_context_mismatch",
                        DiagnosticRecoveryState::Degraded,
                    ));
                    status = DeclarationStatus::Partial;
                }
                if !binding_kind_matches(input.kind, binding.kind) {
                    recovery = Some(self.diagnostic(
                        Some(input.site.clone()),
                        binding.declaration_range,
                        TypeDiagnosticClass::TypeEntry,
                        TypeDiagnosticSeverity::Error,
                        "checker.declaration.illegal_binding_kind",
                        DiagnosticRecoveryState::Degraded,
                    ));
                    status = DeclarationStatus::Partial;
                }
                if binding.status == BindingStatus::Omitted {
                    recovery = Some(self.diagnostic(
                        Some(input.site.clone()),
                        binding.declaration_range,
                        TypeDiagnosticClass::TypeEntry,
                        TypeDiagnosticSeverity::Error,
                        "checker.declaration.omitted_binding",
                        DiagnosticRecoveryState::Degraded,
                    ));
                    status = DeclarationStatus::Partial;
                }
            }
            None => {
                recovery = Some(self.diagnostic(
                    Some(input.site.clone()),
                    input.source_range,
                    TypeDiagnosticClass::TypeEntry,
                    TypeDiagnosticSeverity::Error,
                    "checker.declaration.unknown_binding",
                    DiagnosticRecoveryState::Degraded,
                ));
                status = DeclarationStatus::Error;
            }
        }

        if self.binding_env.contexts().get(input.context).is_none() {
            recovery = Some(self.diagnostic(
                Some(input.site.clone()),
                input.source_range,
                TypeDiagnosticClass::Context,
                TypeDiagnosticSeverity::Error,
                "checker.declaration.unknown_context",
                DiagnosticRecoveryState::Degraded,
            ));
            status = DeclarationStatus::Error;
        }

        for reason in input.deferred.iter().copied() {
            deferred.insert(reason);
            recovery = Some(self.deferred_diagnostic(&input, reason));
            status = status.max_partial();
        }

        let reserved_shadowed = input.kind == DeclarationKind::ReservedVariable
            && input
                .reserved_default
                .as_ref()
                .is_some_and(|payload| payload.shadowed_by_local);
        let reserved_default_type_site = input
            .reserved_default
            .as_ref()
            .filter(|_| input.kind == DeclarationKind::ReservedVariable)
            .filter(|payload| !payload.shadowed_by_local)
            .map(|payload| payload.type_site.clone());
        if input.kind == DeclarationKind::ReservedVariable {
            match &input.reserved_default {
                Some(payload) if payload.shadowed_by_local => {
                    deferred.insert(DeclarationDeferredReason::MissingReservedDefaultPayload);
                    recovery = Some(self.diagnostic(
                        Some(input.site.clone()),
                        input.source_range,
                        TypeDiagnosticClass::TypeEntry,
                        TypeDiagnosticSeverity::Note,
                        "checker.declaration.reserved_default_shadowed",
                        DiagnosticRecoveryState::Recovery,
                    ));
                    status = status.max_partial();
                }
                None => {
                    deferred.insert(DeclarationDeferredReason::MissingReservedDefaultPayload);
                    recovery = Some(self.deferred_diagnostic(
                        &input,
                        DeclarationDeferredReason::MissingReservedDefaultPayload,
                    ));
                    status = status.max_partial();
                }
                Some(_) => {}
            }
        }

        if let Some(type_expression) = &input.type_expression {
            if !reserved_shadowed {
                let has_reserved_default_mismatch = reserved_default_type_site
                    .as_ref()
                    .is_some_and(|reserved_site| reserved_site != &type_expression.site);
                if has_reserved_default_mismatch {
                    recovery = Some(self.diagnostic(
                        Some(input.site.clone()),
                        input.source_range,
                        TypeDiagnosticClass::TypeEntry,
                        TypeDiagnosticSeverity::Error,
                        "checker.declaration.reserved_default_type_site_mismatch",
                        DiagnosticRecoveryState::Degraded,
                    ));
                    status = status.max_partial();
                }
                let effective_type_site = if has_reserved_default_mismatch {
                    type_expression.site.clone()
                } else {
                    reserved_default_type_site
                        .clone()
                        .unwrap_or_else(|| type_expression.site.clone())
                };
                type_site = Some(effective_type_site.clone());
                match type_entries_by_site.get(&effective_type_site) {
                    Some((actual, type_status)) => {
                        let entry_status =
                            declaration_entry_status(status, *type_status, recovery, &deferred);
                        if entry_status != TypeStatus::Known {
                            status = status.max_partial();
                        }
                        type_entry = Some(self.type_entries.insert(TypeEntryDraft {
                            owner: input.site.clone(),
                            expected: None,
                            actual: TypeEntryActual::Known(*actual),
                            status: entry_status,
                            provenance: declaration_provenance(input.source_range, recovery),
                        }));
                    }
                    None => {
                        recovery = Some(self.diagnostic(
                            Some(input.site.clone()),
                            input.source_range,
                            TypeDiagnosticClass::TypeEntry,
                            TypeDiagnosticSeverity::Error,
                            "checker.declaration.missing_normalized_type",
                            DiagnosticRecoveryState::Degraded,
                        ));
                        status = DeclarationStatus::Partial;
                    }
                }
            }
        } else if should_defer_missing_type_payload(&input, reserved_shadowed) {
            deferred.insert(DeclarationDeferredReason::MissingTypePayload);
            recovery = Some(
                self.deferred_diagnostic(&input, DeclarationDeferredReason::MissingTypePayload),
            );
            status = status.max_partial();
        }

        if type_entry.is_none() {
            type_entry = Some(self.type_entries.insert(TypeEntryDraft {
                owner: input.site.clone(),
                expected: None,
                actual: TypeEntryActual::Absent,
                status: if status == DeclarationStatus::Error {
                    TypeStatus::Error
                } else {
                    TypeStatus::Unknown
                },
                provenance: declaration_provenance(input.source_range, recovery),
            }));
        }

        if status != DeclarationStatus::Checked && !input.assumptions.is_empty() {
            self.diagnostic(
                Some(input.site.clone()),
                input.source_range,
                TypeDiagnosticClass::TypeFact,
                TypeDiagnosticSeverity::Error,
                "checker.declaration.assumption_dropped_after_recovery",
                DiagnosticRecoveryState::Degraded,
            );
        } else {
            for assumption in &input.assumptions {
                let fact = self.facts.insert(TypeFactDraft {
                    subject: input.site.clone(),
                    predicate: assumption.predicate.clone(),
                    polarity: Polarity::Positive,
                    provenance: FactProvenance::Assumed(TypeAssumptionId::new(format!(
                        "declaration:{}",
                        declaration_kind_name(input.kind)
                    ))),
                    status: FactStatus::Assumed,
                });
                facts.push(fact);
                self.context_facts
                    .entry(input.context)
                    .or_default()
                    .insert(fact);
            }
        }

        if status != DeclarationStatus::Error {
            self.context_bindings
                .entry(input.context)
                .or_default()
                .insert(BindingTypeRef::Site(input.site.clone()));
        }

        self.declarations.insert(CheckedDeclarationDraft {
            binding: input.binding,
            context: input.context,
            site: input.site,
            kind: input.kind,
            type_entry,
            type_site,
            facts,
            status,
            deferred: deferred.into_iter().collect(),
        });
    }

    fn deferred_diagnostic(
        &mut self,
        input: &DeclarationInput,
        reason: DeclarationDeferredReason,
    ) -> TypeDiagnosticId {
        self.diagnostic(
            Some(input.site.clone()),
            input.source_range,
            TypeDiagnosticClass::TypeEntry,
            TypeDiagnosticSeverity::Note,
            deferred_message_key(reason),
            DiagnosticRecoveryState::Recovery,
        )
    }

    fn diagnostic(
        &mut self,
        owner: Option<TypedSiteRef>,
        source_range: SourceRange,
        class: TypeDiagnosticClass,
        severity: TypeDiagnosticSeverity,
        message_key: &str,
        recovery: DiagnosticRecoveryState,
    ) -> TypeDiagnosticId {
        self.diagnostics.insert(TypeDiagnosticDraft {
            owner,
            source_range,
            class,
            severity,
            message_key: message_key.to_owned(),
            recovery,
        })
    }
}

impl DeclarationStatus {
    fn max_partial(self) -> Self {
        match self {
            Self::Checked => Self::Partial,
            Self::Partial | Self::Error => self,
        }
    }
}

fn term_input_key(input: &TermInput) -> (String, TermKind) {
    (site_key(&input.site), input.kind)
}

fn formula_input_key(input: &FormulaInput) -> (String, FormulaKind) {
    (site_key(&input.site), input.kind)
}

fn declaration_context_input_key(input: &DeclarationContextInput) -> (usize, String) {
    (input.binding_context.index(), site_key(&input.site))
}

fn declaration_input_key(input: &DeclarationInput) -> (usize, String, DeclarationKind) {
    (input.binding.index(), site_key(&input.site), input.kind)
}

type CoercionCheckingInputKey = (
    SourceRangeKey,
    String,
    u8,
    Option<CoercionRequestKind>,
    Option<InitialRequirementKind>,
    String,
    String,
    Vec<usize>,
    Option<CoercionEvidence>,
    Option<CoercionJustification>,
);

fn coercion_checking_input_key(input: &CoercionCheckingInput) -> CoercionCheckingInputKey {
    match input {
        CoercionCheckingInput::Obligation(obligation) => (
            SourceRangeKey::from(obligation.source_range),
            site_key(&obligation.site),
            0,
            None,
            Some(obligation.kind),
            type_expression_input_key(&obligation.target_type),
            String::new(),
            fact_id_indexes(&obligation.assumptions),
            None,
            None,
        ),
        CoercionCheckingInput::Coercion(coercion) => (
            SourceRangeKey::from(coercion.source_range),
            site_key(&coercion.site),
            1,
            Some(coercion.kind),
            None,
            type_expression_input_key(&coercion.to_type),
            coercion
                .from_type
                .as_ref()
                .map(type_expression_input_key)
                .unwrap_or_default(),
            fact_id_indexes(&coercion.supporting_facts),
            Some(coercion.evidence),
            Some(coercion.justification),
        ),
    }
}

fn type_expression_input_key(input: &TypeExpressionInput) -> String {
    format!(
        "{}:{}..{}:{}",
        site_key(&input.site),
        input.source_range.start,
        input.source_range.end,
        input.spelling
    )
}

fn fact_id_indexes(facts: &[TypeFactId]) -> Vec<usize> {
    facts.iter().map(|fact| fact.index()).collect()
}

fn coercion_kind(kind: CoercionRequestKind) -> CoercionKind {
    match kind {
        CoercionRequestKind::Widening => CoercionKind::Widening,
        CoercionRequestKind::Narrowing => CoercionKind::Narrowing,
        CoercionRequestKind::SourceQua => CoercionKind::SourceQua,
    }
}

fn initial_obligation_kind(kind: InitialRequirementKind) -> InitialObligationKind {
    match kind {
        InitialRequirementKind::Sethood => InitialObligationKind::Sethood,
        InitialRequirementKind::NonEmptiness => InitialObligationKind::NonEmptiness,
        InitialRequirementKind::Narrowing => InitialObligationKind::Narrowing,
    }
}

fn widening_evidence_is_available(evidence: CoercionEvidence, has_known_facts: bool) -> bool {
    match evidence {
        CoercionEvidence::KnownFacts
        | CoercionEvidence::StructureInheritance
        | CoercionEvidence::ActivatedSummary => has_known_facts,
        CoercionEvidence::BuiltinRadix => true,
        CoercionEvidence::StaticUpcast
        | CoercionEvidence::CompatibleView
        | CoercionEvidence::Missing => false,
    }
}

fn source_qua_evidence_is_available(evidence: CoercionEvidence) -> bool {
    matches!(
        evidence,
        CoercionEvidence::StaticUpcast | CoercionEvidence::CompatibleView
    )
}

fn explicit_narrowing_evidence_is_available(
    evidence: CoercionEvidence,
    has_known_facts: bool,
) -> bool {
    evidence == CoercionEvidence::KnownFacts && has_known_facts
}

fn proof_free_reconsider_evidence_is_available(
    evidence: CoercionEvidence,
    has_known_facts: bool,
) -> bool {
    has_known_facts
        && matches!(
            evidence,
            CoercionEvidence::KnownFacts
                | CoercionEvidence::BuiltinRadix
                | CoercionEvidence::StructureInheritance
                | CoercionEvidence::ActivatedSummary
                | CoercionEvidence::StaticUpcast
                | CoercionEvidence::CompatibleView
        )
}

fn merge_coercion_status(current: CoercionStatus, next: CoercionStatus) -> CoercionStatus {
    if coercion_status_rank(next) > coercion_status_rank(current) {
        next
    } else {
        current
    }
}

fn coercion_status_rank(status: CoercionStatus) -> u8 {
    match status {
        CoercionStatus::Candidate => 0,
        CoercionStatus::RequiresObligation => 1,
        CoercionStatus::Blocked => 2,
        CoercionStatus::Rejected => 3,
    }
}

fn merge_initial_obligation_status(
    current: InitialObligationStatus,
    next: InitialObligationStatus,
) -> InitialObligationStatus {
    if initial_obligation_status_rank(next) > initial_obligation_status_rank(current) {
        next
    } else {
        current
    }
}

fn initial_obligation_status_rank(status: InitialObligationStatus) -> u8 {
    match status {
        InitialObligationStatus::Pending => 0,
        InitialObligationStatus::Blocked => 1,
        InitialObligationStatus::Invalidated => 2,
    }
}

fn context_can_consume_fact(
    context_id: LocalTypeContextId,
    fact_id: TypeFactId,
    contexts: &LocalTypeContextTable,
    facts: &TypeFactTable,
) -> bool {
    let Some(fact) = facts.get(fact_id) else {
        return false;
    };
    if fact.status.is_unconditionally_consumable() {
        return true;
    }
    if fact.status != FactStatus::Assumed {
        return false;
    }

    let Some(query_context) = contexts.get(context_id) else {
        return false;
    };
    if query_context.visible_facts.binary_search(&fact_id).is_err() {
        return false;
    }

    let mut active = Some(context_id);
    while let Some(id) = active {
        let Some(context) = contexts.get(id) else {
            return false;
        };
        if context
            .introduced_assumptions
            .binary_search(&fact_id)
            .is_ok()
        {
            return true;
        }
        active = context.parent;
    }
    false
}

fn type_entries_by_site(
    entries: &TypeTable,
) -> BTreeMap<TypedSiteRef, (NormalizedTypeId, TypeStatus)> {
    entries
        .iter()
        .filter_map(|(_, entry)| match entry.actual {
            TypeEntryActual::Known(id) => Some((entry.owner.clone(), (id, entry.status))),
            TypeEntryActual::CandidateSet(_) | TypeEntryActual::Absent => None,
        })
        .collect()
}

fn declaration_provenance(
    source_range: SourceRange,
    recovery: Option<TypeDiagnosticId>,
) -> TypeProvenance {
    match recovery {
        Some(diagnostic) => TypeProvenance::Recovery(diagnostic),
        None => TypeProvenance::Declared(TypedSourceRangeKey::from(source_range)),
    }
}

fn term_provenance(kind: TermKind, recovery: Option<TypeDiagnosticId>) -> TypeProvenance {
    match recovery {
        Some(diagnostic) => TypeProvenance::Recovery(diagnostic),
        None => TypeProvenance::Inferred(TypeRuleId::new(format!("term-{}", term_kind_name(kind)))),
    }
}

fn term_type_status(
    status: TermStatus,
    normalized_status: TypeStatus,
    actual: &TypeEntryActual,
    deferred: &BTreeSet<TermDeferredReason>,
) -> TypeStatus {
    match status {
        TermStatus::Error => TypeStatus::Error,
        TermStatus::Skipped => TypeStatus::Skipped,
        TermStatus::Partial => TypeStatus::Unknown,
        TermStatus::Inferred => {
            if normalized_status == TypeStatus::Error {
                TypeStatus::Error
            } else if !deferred.is_empty()
                || normalized_status != TypeStatus::Known
                || !matches!(actual, TypeEntryActual::Known(_))
            {
                TypeStatus::Unknown
            } else {
                TypeStatus::Known
            }
        }
    }
}

fn candidate_kind_for_term(kind: TermKind) -> CandidateSetKind {
    match kind {
        TermKind::SelectorAccess => CandidateSetKind::Selector,
        _ => CandidateSetKind::Functor,
    }
}

fn candidate_kind_for_formula(_kind: FormulaKind) -> CandidateSetKind {
    CandidateSetKind::Predicate
}

fn should_defer_missing_type_payload(input: &DeclarationInput, reserved_shadowed: bool) -> bool {
    !(reserved_shadowed
        || input.kind == DeclarationKind::ReservedVariable && input.reserved_default.is_none())
}

fn declaration_entry_status(
    declaration_status: DeclarationStatus,
    normalized_status: TypeStatus,
    recovery: Option<TypeDiagnosticId>,
    deferred: &BTreeSet<DeclarationDeferredReason>,
) -> TypeStatus {
    if declaration_status == DeclarationStatus::Error || normalized_status == TypeStatus::Error {
        TypeStatus::Error
    } else if recovery.is_some() || normalized_status != TypeStatus::Known || !deferred.is_empty() {
        TypeStatus::Unknown
    } else {
        TypeStatus::Known
    }
}

fn binding_kind_matches(kind: DeclarationKind, binding_kind: BindingKind) -> bool {
    match kind {
        DeclarationKind::Let => binding_kind == BindingKind::LetBinding,
        DeclarationKind::ReservedVariable => binding_kind == BindingKind::ReservedVariable,
        DeclarationKind::QuantifiedVariable
        | DeclarationKind::Given
        | DeclarationKind::Consider
        | DeclarationKind::Take => binding_kind == BindingKind::QuantifierBinder,
        DeclarationKind::Set => binding_kind == BindingKind::LocalAbbreviation,
        DeclarationKind::DefinitionParameter
        | DeclarationKind::DefFuncFormal
        | DeclarationKind::DefPredFormal => binding_kind == BindingKind::DefinitionParameter,
        DeclarationKind::ReconsiderExisting => {
            !matches!(binding_kind, BindingKind::ReservedVariable)
        }
        DeclarationKind::ReconsiderNew => {
            matches!(
                binding_kind,
                BindingKind::LetBinding | BindingKind::LocalAbbreviation | BindingKind::Generated
            )
        }
    }
}

fn binding_context_matches_declaration(
    binding_env: &BindingEnv,
    binding: BindingId,
    owner_context: BindingContextId,
    declaration_context: BindingContextId,
    kind: DeclarationKind,
) -> bool {
    owner_context == declaration_context
        || (kind == DeclarationKind::ReconsiderExisting
            && binding_env
                .contexts()
                .get(declaration_context)
                .is_some_and(|context| context.visible_bindings.contains(&binding)))
}

fn build_local_contexts(
    binding_env: &BindingEnv,
    inputs: &[DeclarationContextInput],
    context_bindings: &BTreeMap<BindingContextId, BTreeSet<BindingTypeRef>>,
    context_facts: &BTreeMap<BindingContextId, BTreeSet<TypeFactId>>,
    diagnostics: &mut TypeDiagnosticTable,
) -> LocalTypeContextTable {
    let mut local_contexts = LocalTypeContextTable::new();
    let mut remap = BTreeMap::<BindingContextId, LocalTypeContextId>::new();
    let input_by_context = inputs
        .iter()
        .map(|input| (input.binding_context, input))
        .collect::<BTreeMap<_, _>>();
    let mut remaining = input_by_context.keys().copied().collect::<BTreeSet<_>>();

    while !remaining.is_empty() {
        let mut inserted = Vec::new();
        for binding_context_id in remaining.iter().copied().collect::<Vec<_>>() {
            let Some(input) = input_by_context.get(&binding_context_id).copied() else {
                inserted.push(binding_context_id);
                continue;
            };
            let Some(binding_context) = binding_env.contexts().get(binding_context_id) else {
                diagnostics.insert(TypeDiagnosticDraft {
                    owner: Some(input.site.clone()),
                    source_range: input.source_range,
                    class: TypeDiagnosticClass::Context,
                    severity: TypeDiagnosticSeverity::Error,
                    message_key: "checker.declaration.unknown_context".to_owned(),
                    recovery: DiagnosticRecoveryState::Degraded,
                });
                inserted.push(binding_context_id);
                continue;
            };
            let parent_is_selected = binding_context
                .parent
                .is_some_and(|parent| input_by_context.contains_key(&parent));
            if parent_is_selected
                && !binding_context
                    .parent
                    .is_some_and(|parent| remap.contains_key(&parent))
            {
                continue;
            }

            insert_local_context(
                &mut local_contexts,
                &mut remap,
                binding_context_id,
                input,
                binding_context,
                context_bindings,
                context_facts,
            );
            inserted.push(binding_context_id);
        }

        if inserted.is_empty() {
            for binding_context_id in remaining.iter().copied().collect::<Vec<_>>() {
                let Some(input) = input_by_context.get(&binding_context_id).copied() else {
                    continue;
                };
                diagnostics.insert(TypeDiagnosticDraft {
                    owner: Some(input.site.clone()),
                    source_range: input.source_range,
                    class: TypeDiagnosticClass::Context,
                    severity: TypeDiagnosticSeverity::Error,
                    message_key: "checker.declaration.context_parent_cycle".to_owned(),
                    recovery: DiagnosticRecoveryState::Degraded,
                });
                inserted.push(binding_context_id);
            }
        }

        for binding_context_id in inserted {
            remaining.remove(&binding_context_id);
        }
    }

    local_contexts
}

fn insert_local_context(
    local_contexts: &mut LocalTypeContextTable,
    remap: &mut BTreeMap<BindingContextId, LocalTypeContextId>,
    binding_context_id: BindingContextId,
    input: &DeclarationContextInput,
    binding_context: &crate::binding_env::BindingContext,
    context_bindings: &BTreeMap<BindingContextId, BTreeSet<BindingTypeRef>>,
    context_facts: &BTreeMap<BindingContextId, BTreeSet<TypeFactId>>,
) {
    let parent = binding_context
        .parent
        .and_then(|parent| remap.get(&parent).copied());
    let introduced = context_facts
        .get(&binding_context_id)
        .map(|facts| facts.iter().copied().collect::<Vec<_>>())
        .unwrap_or_default();
    let mut visible = parent
        .and_then(|parent| local_contexts.get(parent))
        .map(|context| {
            context
                .visible_facts
                .iter()
                .copied()
                .collect::<BTreeSet<_>>()
        })
        .unwrap_or_default();
    visible.extend(introduced.iter().copied());
    let id = local_contexts.insert(LocalTypeContextDraft {
        owner: input.site.clone(),
        parent,
        layer: type_context_layer(binding_context.layer),
        bindings: context_bindings
            .get(&binding_context_id)
            .map(|bindings| bindings.iter().cloned().collect())
            .unwrap_or_default(),
        introduced_assumptions: introduced,
        visible_facts: visible.into_iter().collect(),
        recovery: context_recovery(binding_context.recovery),
    });
    remap.insert(binding_context_id, id);
}

fn type_context_layer(layer: BindingContextLayer) -> TypeContextLayer {
    match layer {
        BindingContextLayer::Module => TypeContextLayer::Module,
        BindingContextLayer::Declaration => TypeContextLayer::Declaration,
        BindingContextLayer::Proof => TypeContextLayer::Proof,
        BindingContextLayer::Block => TypeContextLayer::Block,
        BindingContextLayer::Expression => TypeContextLayer::Expression,
    }
}

fn context_recovery(recovery: BindingContextRecovery) -> ContextRecoveryState {
    match recovery {
        BindingContextRecovery::Normal => ContextRecoveryState::Normal,
        BindingContextRecovery::Recovered => ContextRecoveryState::Recovered,
        BindingContextRecovery::Degraded => ContextRecoveryState::Degraded,
    }
}

fn deferred_message_key(reason: DeclarationDeferredReason) -> &'static str {
    match reason {
        DeclarationDeferredReason::MissingTypePayload => {
            "checker.declaration.deferred.type_payload"
        }
        DeclarationDeferredReason::MissingReservedDefaultPayload => {
            "checker.declaration.deferred.reserved_default_payload"
        }
        DeclarationDeferredReason::MissingRightHandSidePayload => {
            "checker.declaration.deferred.rhs_payload"
        }
        DeclarationDeferredReason::MissingDefinitionBodyPayload => {
            "checker.declaration.deferred.definition_body_payload"
        }
        DeclarationDeferredReason::MissingEvidenceQuery => {
            "checker.declaration.deferred.evidence_query"
        }
    }
}

fn term_deferred_message_key(reason: TermDeferredReason) -> &'static str {
    match reason {
        TermDeferredReason::MissingReferencePayload => "checker.term.external.reference_payload",
        TermDeferredReason::MissingNumericTypePayload => {
            "checker.term.external.numeric_type_payload"
        }
        TermDeferredReason::MissingSignaturePayload => "checker.term.external.signature_payload",
        TermDeferredReason::MissingSelectorPayload => "checker.term.external.selector_payload",
        TermDeferredReason::MissingStructurePayload => "checker.term.external.structure_payload",
        TermDeferredReason::MissingResultTypePayload => "checker.term.external.result_type_payload",
        TermDeferredReason::SethoodRequirement => "checker.term.deferred.sethood_requirement",
        TermDeferredReason::NonEmptinessRequirement => {
            "checker.term.deferred.non_empty_requirement"
        }
        TermDeferredReason::SourceQuaRequirement => "checker.term.deferred.source_qua_requirement",
    }
}

fn formula_deferred_message_key(reason: FormulaDeferredReason) -> &'static str {
    match reason {
        FormulaDeferredReason::MissingPredicateSignaturePayload => {
            "checker.formula.external.predicate_signature_payload"
        }
        FormulaDeferredReason::MissingExpectedTypePayload => {
            "checker.formula.external.expected_type_payload"
        }
        FormulaDeferredReason::MissingTypeAssertionReachabilityPayload => {
            "checker.formula.external.type_assertion_reachability_payload"
        }
        FormulaDeferredReason::MissingQuantifierPayload => {
            "checker.formula.external.quantifier_payload"
        }
        FormulaDeferredReason::MissingFormulaPayload => "checker.formula.external.formula_payload",
    }
}

fn coercion_deferred_message_key(reason: CoercionDeferredReason) -> &'static str {
    match reason {
        CoercionDeferredReason::MissingWideningSupportPayload => {
            "checker.coercion.external.widening_support_payload"
        }
        CoercionDeferredReason::MissingSourceQuaEvidencePayload => {
            "checker.coercion.external.source_qua_evidence_payload"
        }
        CoercionDeferredReason::MissingInheritancePayload => {
            "checker.coercion.external.inheritance_payload"
        }
        CoercionDeferredReason::MissingClusterEvidencePayload => {
            "checker.coercion.external.cluster_evidence_payload"
        }
    }
}

fn term_kind_name(kind: TermKind) -> &'static str {
    match kind {
        TermKind::Variable => "variable",
        TermKind::It => "it",
        TermKind::Numeral => "numeral",
        TermKind::FunctorApplication => "functor_application",
        TermKind::SelectorAccess => "selector_access",
        TermKind::StructureConstructor => "structure_constructor",
        TermKind::SetEnumeration => "set_enumeration",
        TermKind::SetComprehension => "set_comprehension",
        TermKind::Choice => "choice",
        TermKind::SourceQua => "source_qua",
        TermKind::Parenthesized => "parenthesized",
        TermKind::Unsupported => "unsupported",
    }
}

fn formula_kind_name(kind: FormulaKind) -> &'static str {
    match kind {
        FormulaKind::Thesis => "thesis",
        FormulaKind::Contradiction => "contradiction",
        FormulaKind::PredicateApplication => "predicate_application",
        FormulaKind::Equality => "equality",
        FormulaKind::Inequality => "inequality",
        FormulaKind::Membership => "membership",
        FormulaKind::TypeAssertion => "type_assertion",
        FormulaKind::AttributeAssertion => "attribute_assertion",
        FormulaKind::Negation => "negation",
        FormulaKind::Conjunction => "conjunction",
        FormulaKind::Disjunction => "disjunction",
        FormulaKind::Implication => "implication",
        FormulaKind::Biconditional => "biconditional",
        FormulaKind::Quantified => "quantified",
        FormulaKind::Unsupported => "unsupported",
    }
}

fn coercion_evidence_name(evidence: CoercionEvidence) -> &'static str {
    match evidence {
        CoercionEvidence::KnownFacts => "known_facts",
        CoercionEvidence::BuiltinRadix => "builtin_radix",
        CoercionEvidence::StructureInheritance => "structure_inheritance",
        CoercionEvidence::ActivatedSummary => "activated_summary",
        CoercionEvidence::StaticUpcast => "static_upcast",
        CoercionEvidence::CompatibleView => "compatible_view",
        CoercionEvidence::Missing => "missing",
    }
}

fn initial_requirement_kind_name(kind: InitialRequirementKind) -> &'static str {
    match kind {
        InitialRequirementKind::Sethood => "sethood",
        InitialRequirementKind::NonEmptiness => "non_emptiness",
        InitialRequirementKind::Narrowing => "narrowing",
    }
}

fn term_status_name(status: TermStatus) -> &'static str {
    match status {
        TermStatus::Inferred => "inferred",
        TermStatus::Partial => "partial",
        TermStatus::Error => "error",
        TermStatus::Skipped => "skipped",
    }
}

fn formula_status_name(status: FormulaStatus) -> &'static str {
    match status {
        FormulaStatus::Checked => "checked",
        FormulaStatus::Partial => "partial",
        FormulaStatus::Error => "error",
        FormulaStatus::Skipped => "skipped",
    }
}

fn candidate_set_kind_name(kind: CandidateSetKind) -> &'static str {
    match kind {
        CandidateSetKind::Functor => "functor",
        CandidateSetKind::Predicate => "predicate",
        CandidateSetKind::Selector => "selector",
    }
}

fn candidate_set_status_name(status: CandidateSetStatus) -> &'static str {
    match status {
        CandidateSetStatus::Open => "open",
        CandidateSetStatus::Degraded => "degraded",
        CandidateSetStatus::Rejected => "rejected",
    }
}

fn candidate_status_name(status: CandidateStatus) -> &'static str {
    match status {
        CandidateStatus::Viable => "viable",
        CandidateStatus::Degraded => "degraded",
        CandidateStatus::Rejected => "rejected",
    }
}

fn declaration_kind_name(kind: DeclarationKind) -> &'static str {
    match kind {
        DeclarationKind::Let => "let",
        DeclarationKind::ReservedVariable => "reserved_variable",
        DeclarationKind::QuantifiedVariable => "quantified_variable",
        DeclarationKind::Given => "given",
        DeclarationKind::Consider => "consider",
        DeclarationKind::Take => "take",
        DeclarationKind::Set => "set",
        DeclarationKind::DefinitionParameter => "definition_parameter",
        DeclarationKind::DefFuncFormal => "deffunc_formal",
        DeclarationKind::DefPredFormal => "defpred_formal",
        DeclarationKind::ReconsiderExisting => "reconsider_existing",
        DeclarationKind::ReconsiderNew => "reconsider_new",
    }
}

fn declaration_status_name(status: DeclarationStatus) -> &'static str {
    match status {
        DeclarationStatus::Checked => "checked",
        DeclarationStatus::Partial => "partial",
        DeclarationStatus::Error => "error",
    }
}

fn deferred_reason_name(reason: DeclarationDeferredReason) -> &'static str {
    match reason {
        DeclarationDeferredReason::MissingTypePayload => "missing_type_payload",
        DeclarationDeferredReason::MissingReservedDefaultPayload => {
            "missing_reserved_default_payload"
        }
        DeclarationDeferredReason::MissingRightHandSidePayload => "missing_rhs_payload",
        DeclarationDeferredReason::MissingDefinitionBodyPayload => {
            "missing_definition_body_payload"
        }
        DeclarationDeferredReason::MissingEvidenceQuery => "missing_evidence_query",
    }
}

fn term_deferred_reason_name(reason: TermDeferredReason) -> &'static str {
    match reason {
        TermDeferredReason::MissingReferencePayload => "missing_reference_payload",
        TermDeferredReason::MissingNumericTypePayload => "missing_numeric_type_payload",
        TermDeferredReason::MissingSignaturePayload => "missing_signature_payload",
        TermDeferredReason::MissingSelectorPayload => "missing_selector_payload",
        TermDeferredReason::MissingStructurePayload => "missing_structure_payload",
        TermDeferredReason::MissingResultTypePayload => "missing_result_type_payload",
        TermDeferredReason::SethoodRequirement => "sethood_requirement",
        TermDeferredReason::NonEmptinessRequirement => "non_empty_requirement",
        TermDeferredReason::SourceQuaRequirement => "source_qua_requirement",
    }
}

fn formula_deferred_reason_name(reason: FormulaDeferredReason) -> &'static str {
    match reason {
        FormulaDeferredReason::MissingPredicateSignaturePayload => {
            "missing_predicate_signature_payload"
        }
        FormulaDeferredReason::MissingExpectedTypePayload => "missing_expected_type_payload",
        FormulaDeferredReason::MissingTypeAssertionReachabilityPayload => {
            "missing_type_assertion_reachability_payload"
        }
        FormulaDeferredReason::MissingQuantifierPayload => "missing_quantifier_payload",
        FormulaDeferredReason::MissingFormulaPayload => "missing_formula_payload",
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeExpressionInput {
    pub site: TypedSiteRef,
    pub source_range: SourceRange,
    pub spelling: String,
    pub head: TypeHeadInput,
    pub args: Vec<TypeExpressionInput>,
    pub attributes: Vec<AttributeInput>,
}

impl TypeExpressionInput {
    pub fn new(
        site: TypedSiteRef,
        source_range: SourceRange,
        spelling: impl Into<String>,
        head: TypeHeadInput,
    ) -> Self {
        Self {
            site,
            source_range,
            spelling: spelling.into(),
            head,
            args: Vec::new(),
            attributes: Vec::new(),
        }
    }

    pub fn with_args(mut self, args: Vec<TypeExpressionInput>) -> Self {
        self.args = args;
        self
    }

    pub fn with_attributes(mut self, attributes: Vec<AttributeInput>) -> Self {
        self.attributes = attributes;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum TypeHeadInput {
    BuiltinObject,
    BuiltinSet,
    Symbol(SymbolId),
    Unresolved(String),
    Ambiguous(Vec<SymbolId>),
    Unsupported(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeInput {
    pub symbol: SymbolId,
    pub polarity: AttributePolarity,
    pub args: Vec<TypeExpressionInput>,
    pub source_range: SourceRange,
    pub spelling: String,
}

impl AttributeInput {
    pub fn new(
        symbol: SymbolId,
        polarity: AttributePolarity,
        source_range: SourceRange,
        spelling: impl Into<String>,
    ) -> Self {
        Self {
            symbol,
            polarity,
            args: Vec::new(),
            source_range,
            spelling: spelling.into(),
        }
    }

    pub fn with_args(mut self, args: Vec<TypeExpressionInput>) -> Self {
        self.args = args;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum AttributePolarity {
    Positive,
    Negative,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModeExpansion {
    pub radix: TypeExpressionInput,
    pub attributes: Vec<AttributeInput>,
}

impl ModeExpansion {
    pub fn new(radix: TypeExpressionInput, attributes: Vec<AttributeInput>) -> Self {
        Self { radix, attributes }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NormalizedTypeTable {
    entries: Vec<NormalizedType>,
    ids_by_key: BTreeMap<NormalizedTypeKey, NormalizedTypeId>,
}

impl NormalizedTypeTable {
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
            ids_by_key: BTreeMap::new(),
        }
    }

    fn intern(&mut self, draft: NormalizedTypeDraft) -> NormalizedTypeId {
        let key = NormalizedTypeKey::from(&draft);
        if let Some(id) = self.ids_by_key.get(&key) {
            let entry = &mut self.entries[id.index()];
            entry.source = canonical_source(entry.source.clone(), draft.source);
            entry.status = merge_status(entry.status, draft.status);
            return *id;
        }

        let id = NormalizedTypeId::new(self.entries.len());
        self.entries.push(NormalizedType {
            id,
            head: draft.head,
            args: draft.args,
            attributes: draft.attributes,
            source: draft.source,
            status: draft.status,
        });
        self.ids_by_key.insert(key, id);
        id
    }

    pub fn get(&self, id: NormalizedTypeId) -> Option<&NormalizedType> {
        self.entries.get(id.index())
    }

    pub fn iter(&self) -> impl Iterator<Item = (NormalizedTypeId, &NormalizedType)> {
        self.entries.iter().map(|entry| (entry.id, entry))
    }

    pub fn canonical_iter(&self) -> impl Iterator<Item = (NormalizedTypeId, &NormalizedType)> {
        self.ids_by_key
            .values()
            .copied()
            .map(|id| (id, &self.entries[id.index()]))
    }

    pub const fn len(&self) -> usize {
        self.entries.len()
    }

    pub const fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalizedType {
    pub id: NormalizedTypeId,
    pub head: TypeHeadRef,
    pub args: Vec<NormalizedTypeId>,
    pub attributes: AttributeSet,
    pub source: TypeSource,
    pub status: NormalizedTypeStatus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct NormalizedTypeDraft {
    head: TypeHeadRef,
    args: Vec<NormalizedTypeId>,
    attributes: AttributeSet,
    source: TypeSource,
    status: NormalizedTypeStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum TypeHeadRef {
    BuiltinObject,
    BuiltinSet,
    Mode(SymbolId),
    Structure(SymbolId),
    Error(TypeHeadErrorKind),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum TypeHeadErrorKind {
    Unknown,
    WrongKind,
    Ambiguous,
    Unsupported,
    Recovery,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeSet {
    positive: Vec<AttributeInstance>,
    negative: Vec<AttributeInstance>,
}

impl AttributeSet {
    pub const fn empty() -> Self {
        Self {
            positive: Vec::new(),
            negative: Vec::new(),
        }
    }

    pub fn positive(&self) -> &[AttributeInstance] {
        &self.positive
    }

    pub fn negative(&self) -> &[AttributeInstance] {
        &self.negative
    }

    fn is_empty(&self) -> bool {
        self.positive.is_empty() && self.negative.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AttributeInstance {
    pub symbol: SymbolId,
    pub args: Vec<NormalizedTypeId>,
    pub source_range: SourceRangeKey,
    pub spelling: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeSource {
    pub spelling: String,
    pub range: SourceRange,
}

impl TypeSource {
    pub fn new(spelling: impl Into<String>, range: SourceRange) -> Self {
        Self {
            spelling: spelling.into(),
            range,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum NormalizedTypeStatus {
    Known,
    Degraded,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceRangeKey {
    pub start: usize,
    pub end: usize,
}

impl From<SourceRange> for SourceRangeKey {
    fn from(range: SourceRange) -> Self {
        Self {
            start: range.start,
            end: range.end,
        }
    }
}

struct NormalizationState<'a> {
    symbols: &'a SymbolEnv,
    mode_expansions: &'a BTreeMap<SymbolId, ModeExpansion>,
    normalized_types: NormalizedTypeTable,
    type_entries: TypeTable,
    diagnostics: TypeDiagnosticTable,
}

impl NormalizationState<'_> {
    fn normalize_input(&mut self, input: TypeExpressionInput) -> NormalizedTypeId {
        let TypeExpressionInput {
            site,
            source_range,
            spelling,
            head,
            args,
            attributes,
        } = input;

        let mut status = NormalizedTypeStatus::Known;
        let normalized_args = self.normalize_type_args(args, &site, source_range, &mut status);
        let (head, head_failed) = self.normalize_head(&site, source_range, head);
        if head_failed {
            status = degrade(status);
        }

        let mode_expansion = match &head {
            TypeHeadRef::Mode(symbol) => self.mode_expansions.get(symbol).cloned(),
            _ => None,
        };

        if matches!(head, TypeHeadRef::Mode(_)) && mode_expansion.is_none() {
            self.diagnostic(
                Some(site.clone()),
                source_range,
                TypeDiagnosticClass::TypeExpression,
                TypeDiagnosticSeverity::Note,
                "checker.type.external.mode_expansion_payload",
                DiagnosticRecoveryState::Degraded,
            );
            status = degrade(status);
        }

        let mut all_attributes = attributes;
        if let Some(expansion) = mode_expansion {
            let radix_id = self.normalize_input(expansion.radix);
            let (radix_head, radix_args, radix_attributes, radix_status) =
                match self.normalized_types.get(radix_id).cloned() {
                    Some(normalized) => (
                        normalized.head,
                        normalized.args,
                        normalized.attributes,
                        normalized.status,
                    ),
                    None => (
                        {
                            self.recovery_diagnostic(
                                site.clone(),
                                source_range,
                                "checker.type.recovery.mode_radix",
                            );
                            TypeHeadRef::Error(TypeHeadErrorKind::Recovery)
                        },
                        Vec::new(),
                        AttributeSet::empty(),
                        NormalizedTypeStatus::Error,
                    ),
                };
            if radix_status != NormalizedTypeStatus::Known {
                status = degrade(status);
            }
            if !normalized_args.is_empty() {
                self.diagnostic(
                    Some(site.clone()),
                    source_range,
                    TypeDiagnosticClass::TypeExpression,
                    TypeDiagnosticSeverity::Error,
                    "checker.type.wrong_mode_arity",
                    DiagnosticRecoveryState::Degraded,
                );
                status = degrade(status);
            };
            all_attributes.extend(expansion.attributes);
            let extra_attributes =
                self.normalize_attributes(all_attributes, &site, source_range, &mut status);
            let attribute_set = self.merge_attribute_sets(
                radix_attributes,
                extra_attributes,
                &site,
                source_range,
                &mut status,
            );
            return finish_type(
                &mut self.normalized_types,
                NormalizedTypeDraft {
                    head: radix_head,
                    args: radix_args,
                    attributes: attribute_set,
                    source: TypeSource::new(spelling, source_range),
                    status,
                },
            );
        }

        if !normalized_args.is_empty() {
            match head {
                TypeHeadRef::BuiltinObject | TypeHeadRef::BuiltinSet => {
                    self.diagnostic(
                        Some(site.clone()),
                        source_range,
                        TypeDiagnosticClass::TypeExpression,
                        TypeDiagnosticSeverity::Error,
                        "checker.type.wrong_builtin_arity",
                        DiagnosticRecoveryState::Degraded,
                    );
                    status = degrade(status);
                }
                TypeHeadRef::Structure(_) => {
                    self.diagnostic(
                        Some(site.clone()),
                        source_range,
                        TypeDiagnosticClass::TypeExpression,
                        TypeDiagnosticSeverity::Error,
                        "checker.type.wrong_structure_arity",
                        DiagnosticRecoveryState::Degraded,
                    );
                    status = degrade(status);
                }
                TypeHeadRef::Mode(_) | TypeHeadRef::Error(_) => {}
            }
        }

        let attribute_set =
            self.normalize_attributes(all_attributes, &site, source_range, &mut status);
        finish_type(
            &mut self.normalized_types,
            NormalizedTypeDraft {
                head,
                args: normalized_args,
                attributes: attribute_set,
                source: TypeSource::new(spelling, source_range),
                status,
            },
        )
    }

    fn normalize_type_args(
        &mut self,
        args: Vec<TypeExpressionInput>,
        site: &TypedSiteRef,
        source_range: SourceRange,
        status: &mut NormalizedTypeStatus,
    ) -> Vec<NormalizedTypeId> {
        args.into_iter()
            .map(|arg| {
                let id = self.normalize_input(arg);
                if self
                    .normalized_types
                    .get(id)
                    .is_some_and(|normalized| normalized.status != NormalizedTypeStatus::Known)
                {
                    *status = degrade(*status);
                    self.diagnostic(
                        Some(site.clone()),
                        source_range,
                        TypeDiagnosticClass::TypeExpression,
                        TypeDiagnosticSeverity::Error,
                        "checker.type.argument_degraded",
                        DiagnosticRecoveryState::Degraded,
                    );
                }
                id
            })
            .collect()
    }

    fn normalize_head(
        &mut self,
        site: &TypedSiteRef,
        source_range: SourceRange,
        head: TypeHeadInput,
    ) -> (TypeHeadRef, bool) {
        match head {
            TypeHeadInput::BuiltinObject => (TypeHeadRef::BuiltinObject, false),
            TypeHeadInput::BuiltinSet => (TypeHeadRef::BuiltinSet, false),
            TypeHeadInput::Symbol(symbol) => match self.symbols.symbols().get(&symbol) {
                Some(entry) => match entry.kind() {
                    SymbolKind::Mode => (TypeHeadRef::Mode(symbol), false),
                    SymbolKind::Structure => (TypeHeadRef::Structure(symbol), false),
                    _ => {
                        self.diagnostic(
                            Some(site.clone()),
                            source_range,
                            TypeDiagnosticClass::TypeExpression,
                            TypeDiagnosticSeverity::Error,
                            "checker.type.wrong_head_kind",
                            DiagnosticRecoveryState::Degraded,
                        );
                        (TypeHeadRef::Error(TypeHeadErrorKind::WrongKind), true)
                    }
                },
                None => {
                    self.diagnostic(
                        Some(site.clone()),
                        source_range,
                        TypeDiagnosticClass::TypeExpression,
                        TypeDiagnosticSeverity::Error,
                        "checker.type.unknown_head",
                        DiagnosticRecoveryState::Degraded,
                    );
                    (TypeHeadRef::Error(TypeHeadErrorKind::Unknown), true)
                }
            },
            TypeHeadInput::Unresolved(_) => {
                self.diagnostic(
                    Some(site.clone()),
                    source_range,
                    TypeDiagnosticClass::TypeExpression,
                    TypeDiagnosticSeverity::Error,
                    "checker.type.unknown_head",
                    DiagnosticRecoveryState::Degraded,
                );
                (TypeHeadRef::Error(TypeHeadErrorKind::Unknown), true)
            }
            TypeHeadInput::Ambiguous(_) => {
                self.diagnostic(
                    Some(site.clone()),
                    source_range,
                    TypeDiagnosticClass::TypeExpression,
                    TypeDiagnosticSeverity::Error,
                    "checker.type.ambiguous_head",
                    DiagnosticRecoveryState::Degraded,
                );
                (TypeHeadRef::Error(TypeHeadErrorKind::Ambiguous), true)
            }
            TypeHeadInput::Unsupported(_) => {
                self.diagnostic(
                    Some(site.clone()),
                    source_range,
                    TypeDiagnosticClass::TypeExpression,
                    TypeDiagnosticSeverity::Error,
                    "checker.type.unsupported_payload",
                    DiagnosticRecoveryState::Degraded,
                );
                (TypeHeadRef::Error(TypeHeadErrorKind::Unsupported), true)
            }
        }
    }

    fn normalize_attributes(
        &mut self,
        attributes: Vec<AttributeInput>,
        site: &TypedSiteRef,
        source_range: SourceRange,
        status: &mut NormalizedTypeStatus,
    ) -> AttributeSet {
        let mut positive = BTreeMap::<AttributeSemanticKey, AttributeInstance>::new();
        let mut negative = BTreeMap::<AttributeSemanticKey, AttributeInstance>::new();

        for attribute in attributes {
            let AttributeInput {
                symbol,
                polarity,
                args,
                source_range: attribute_range,
                spelling,
            } = attribute;

            if !matches!(
                self.symbols
                    .symbols()
                    .get(&symbol)
                    .map(|entry| entry.kind()),
                Some(SymbolKind::Attribute)
            ) {
                self.diagnostic(
                    Some(site.clone()),
                    attribute_range,
                    TypeDiagnosticClass::TypeExpression,
                    TypeDiagnosticSeverity::Error,
                    "checker.type.wrong_attribute_kind",
                    DiagnosticRecoveryState::Degraded,
                );
                *status = degrade(*status);
            }

            let args = self.normalize_type_args(args, site, source_range, status);
            let instance = AttributeInstance {
                symbol,
                args,
                source_range: attribute_range.into(),
                spelling,
            };
            let key = AttributeSemanticKey {
                symbol: instance.symbol.clone(),
                args: instance.args.clone(),
            };
            match polarity {
                AttributePolarity::Positive => {
                    insert_canonical_attribute(&mut positive, key, instance);
                }
                AttributePolarity::Negative => {
                    insert_canonical_attribute(&mut negative, key, instance);
                }
            }
        }

        let contradictions = positive
            .keys()
            .filter(|key| negative.contains_key(*key))
            .cloned()
            .collect::<Vec<_>>();
        for _ in contradictions {
            self.diagnostic(
                Some(site.clone()),
                source_range,
                TypeDiagnosticClass::TypeExpression,
                TypeDiagnosticSeverity::Error,
                "checker.type.contradictory_attribute",
                DiagnosticRecoveryState::Degraded,
            );
            *status = degrade(*status);
        }

        AttributeSet {
            positive: positive.into_values().collect(),
            negative: negative.into_values().collect(),
        }
    }

    fn merge_attribute_sets(
        &mut self,
        base: AttributeSet,
        extra: AttributeSet,
        site: &TypedSiteRef,
        source_range: SourceRange,
        status: &mut NormalizedTypeStatus,
    ) -> AttributeSet {
        let mut positive = BTreeMap::<AttributeSemanticKey, AttributeInstance>::new();
        let mut negative = BTreeMap::<AttributeSemanticKey, AttributeInstance>::new();
        for instance in base.positive.into_iter().chain(extra.positive) {
            insert_canonical_attribute(&mut positive, attribute_semantic_key(&instance), instance);
        }
        for instance in base.negative.into_iter().chain(extra.negative) {
            insert_canonical_attribute(&mut negative, attribute_semantic_key(&instance), instance);
        }
        let contradictions = positive
            .keys()
            .filter(|key| negative.contains_key(*key))
            .cloned()
            .collect::<Vec<_>>();
        for _ in contradictions {
            self.diagnostic(
                Some(site.clone()),
                source_range,
                TypeDiagnosticClass::TypeExpression,
                TypeDiagnosticSeverity::Error,
                "checker.type.contradictory_attribute",
                DiagnosticRecoveryState::Degraded,
            );
            *status = degrade(*status);
        }
        AttributeSet {
            positive: positive.into_values().collect(),
            negative: negative.into_values().collect(),
        }
    }

    fn recovery_diagnostic(
        &mut self,
        site: TypedSiteRef,
        source_range: SourceRange,
        message_key: &str,
    ) -> TypeDiagnosticId {
        self.diagnostic(
            Some(site),
            source_range,
            TypeDiagnosticClass::Recovery,
            TypeDiagnosticSeverity::Note,
            message_key,
            DiagnosticRecoveryState::Recovery,
        )
    }

    fn diagnostic(
        &mut self,
        owner: Option<TypedSiteRef>,
        source_range: SourceRange,
        class: TypeDiagnosticClass,
        severity: TypeDiagnosticSeverity,
        message_key: &str,
        recovery: DiagnosticRecoveryState,
    ) -> TypeDiagnosticId {
        self.diagnostics.insert(TypeDiagnosticDraft {
            owner,
            source_range,
            class,
            severity,
            message_key: message_key.to_owned(),
            recovery,
        })
    }
}

fn finish_type(
    normalized_types: &mut NormalizedTypeTable,
    draft: NormalizedTypeDraft,
) -> NormalizedTypeId {
    normalized_types.intern(draft)
}

fn degrade(status: NormalizedTypeStatus) -> NormalizedTypeStatus {
    match status {
        NormalizedTypeStatus::Known | NormalizedTypeStatus::Degraded => {
            NormalizedTypeStatus::Degraded
        }
        NormalizedTypeStatus::Error => NormalizedTypeStatus::Error,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct AttributeSemanticKey {
    symbol: SymbolId,
    args: Vec<NormalizedTypeId>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct NormalizedTypeKey {
    head: TypeHeadRef,
    args: Vec<NormalizedTypeId>,
    positive: Vec<AttributeSemanticKey>,
    negative: Vec<AttributeSemanticKey>,
}

impl From<&NormalizedTypeDraft> for NormalizedTypeKey {
    fn from(draft: &NormalizedTypeDraft) -> Self {
        Self {
            head: draft.head.clone(),
            args: draft.args.clone(),
            positive: draft
                .attributes
                .positive
                .iter()
                .map(attribute_semantic_key)
                .collect(),
            negative: draft
                .attributes
                .negative
                .iter()
                .map(attribute_semantic_key)
                .collect(),
        }
    }
}

impl From<&NormalizedType> for NormalizedTypeKey {
    fn from(normalized: &NormalizedType) -> Self {
        Self {
            head: normalized.head.clone(),
            args: normalized.args.clone(),
            positive: normalized
                .attributes
                .positive
                .iter()
                .map(attribute_semantic_key)
                .collect(),
            negative: normalized
                .attributes
                .negative
                .iter()
                .map(attribute_semantic_key)
                .collect(),
        }
    }
}

fn attribute_semantic_key(instance: &AttributeInstance) -> AttributeSemanticKey {
    AttributeSemanticKey {
        symbol: instance.symbol.clone(),
        args: instance.args.clone(),
    }
}

fn insert_canonical_attribute(
    attributes: &mut BTreeMap<AttributeSemanticKey, AttributeInstance>,
    key: AttributeSemanticKey,
    instance: AttributeInstance,
) {
    let should_insert = match attributes.get(&key) {
        Some(current) => {
            attribute_instance_order_key(&instance) < attribute_instance_order_key(current)
        }
        None => true,
    };
    if should_insert {
        attributes.insert(key, instance);
    }
}

fn attribute_instance_order_key(instance: &AttributeInstance) -> (SourceRangeKey, &str) {
    (instance.source_range, instance.spelling.as_str())
}

fn canonical_source(left: TypeSource, right: TypeSource) -> TypeSource {
    if type_source_order_key(&right) < type_source_order_key(&left) {
        right
    } else {
        left
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct TypeSourceOrderKey {
    source_id: String,
    range: SourceRangeKey,
    spelling: String,
}

fn type_source_order_key(source: &TypeSource) -> TypeSourceOrderKey {
    TypeSourceOrderKey {
        source_id: format!("{:?}", source.range.source_id),
        range: source.range.into(),
        spelling: source.spelling.clone(),
    }
}

fn merge_status(left: NormalizedTypeStatus, right: NormalizedTypeStatus) -> NormalizedTypeStatus {
    if status_rank(right) > status_rank(left) {
        right
    } else {
        left
    }
}

fn status_rank(status: NormalizedTypeStatus) -> u8 {
    match status {
        NormalizedTypeStatus::Known => 0,
        NormalizedTypeStatus::Degraded => 1,
        NormalizedTypeStatus::Error => 2,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct StructuralTypeKey(Rc<StructuralTypeNode>);

impl PartialOrd for StructuralTypeKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for StructuralTypeKey {
    fn cmp(&self, other: &Self) -> Ordering {
        // Interned equal children share identity. Never use addresses for order.
        if Rc::ptr_eq(&self.0, &other.0) {
            Ordering::Equal
        } else {
            self.0.cmp(&other.0)
        }
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct StructuralTypeNode {
    head: TypeHeadRef,
    args: Vec<StructuralTypeKey>,
    positive: Vec<StructuralAttributeKey>,
    negative: Vec<StructuralAttributeKey>,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct StructuralAttributeKey {
    symbol: SymbolId,
    args: Vec<StructuralTypeKey>,
}

impl NormalizedTypeTable {
    fn into_canonical(self) -> (Self, BTreeMap<NormalizedTypeId, NormalizedTypeId>) {
        let mut memo = BTreeMap::new();
        let mut interner = BTreeSet::new();
        let mut by_key = BTreeMap::<StructuralTypeKey, Vec<NormalizedTypeId>>::new();
        for (old_id, _) in self.iter() {
            by_key
                .entry(structural_type_key(
                    old_id,
                    &self.entries,
                    &mut memo,
                    &mut interner,
                ))
                .or_default()
                .push(old_id);
        }

        let mut remap = BTreeMap::new();
        let groups = by_key.values().cloned().collect::<Vec<_>>();
        for (new_index, old_ids) in groups.iter().enumerate() {
            let new_id = NormalizedTypeId::new(new_index);
            for old_id in old_ids {
                remap.insert(*old_id, new_id);
            }
        }

        let mut entries = Vec::new();
        let mut ids_by_key = BTreeMap::new();
        for (new_index, old_ids) in groups.into_iter().enumerate() {
            let representative = old_ids
                .iter()
                .copied()
                .min_by(|left, right| {
                    type_source_order_key(&self.entries[left.index()].source)
                        .cmp(&type_source_order_key(&self.entries[right.index()].source))
                })
                .expect("canonical groups are never empty");
            let mut entry = self.entries[representative.index()].clone();
            entry.id = NormalizedTypeId::new(new_index);
            entry.args = entry
                .args
                .into_iter()
                .map(|id| remapped_type_id(id, &remap))
                .collect();
            entry.attributes = canonical_attribute_set_for_group(&old_ids, &self.entries, &remap);
            entry.source = canonical_source_for_group(&old_ids, &self.entries);
            entry.status = merged_status_for_group(&old_ids, &self.entries);
            ids_by_key.insert(NormalizedTypeKey::from(&entry), entry.id);
            entries.push(entry);
        }

        (
            Self {
                entries,
                ids_by_key,
            },
            remap,
        )
    }
}

fn canonical_attribute_set_for_group(
    old_ids: &[NormalizedTypeId],
    entries: &[NormalizedType],
    remap: &BTreeMap<NormalizedTypeId, NormalizedTypeId>,
) -> AttributeSet {
    let mut positive = BTreeMap::<AttributeSemanticKey, AttributeInstance>::new();
    let mut negative = BTreeMap::<AttributeSemanticKey, AttributeInstance>::new();

    for old_id in old_ids {
        let entry = &entries[old_id.index()];
        for attribute in entry.attributes.positive.iter().cloned() {
            let attribute = remap_attribute_instance(attribute, remap);
            insert_canonical_attribute(
                &mut positive,
                attribute_semantic_key(&attribute),
                attribute,
            );
        }
        for attribute in entry.attributes.negative.iter().cloned() {
            let attribute = remap_attribute_instance(attribute, remap);
            insert_canonical_attribute(
                &mut negative,
                attribute_semantic_key(&attribute),
                attribute,
            );
        }
    }

    AttributeSet {
        positive: positive.into_values().collect(),
        negative: negative.into_values().collect(),
    }
}

fn canonical_source_for_group(
    old_ids: &[NormalizedTypeId],
    entries: &[NormalizedType],
) -> TypeSource {
    let mut sources = old_ids
        .iter()
        .map(|old_id| entries[old_id.index()].source.clone());
    let mut source = sources.next().expect("canonical groups are never empty");
    for candidate in sources {
        source = canonical_source(source, candidate);
    }
    source
}

fn merged_status_for_group(
    old_ids: &[NormalizedTypeId],
    entries: &[NormalizedType],
) -> NormalizedTypeStatus {
    old_ids
        .iter()
        .fold(NormalizedTypeStatus::Known, |status, old_id| {
            merge_status(status, entries[old_id.index()].status)
        })
}

fn structural_type_key(
    id: NormalizedTypeId,
    entries: &[NormalizedType],
    memo: &mut BTreeMap<NormalizedTypeId, StructuralTypeKey>,
    interner: &mut BTreeSet<StructuralTypeKey>,
) -> StructuralTypeKey {
    if let Some(key) = memo.get(&id) {
        return key.clone();
    }
    let entry = &entries[id.index()];
    let key = StructuralTypeKey(Rc::new(StructuralTypeNode {
        head: entry.head.clone(),
        args: entry
            .args
            .iter()
            .map(|arg| structural_type_key(*arg, entries, memo, interner))
            .collect(),
        positive: entry
            .attributes
            .positive
            .iter()
            .map(|attribute| structural_attribute_key(attribute, entries, memo, interner))
            .collect(),
        negative: entry
            .attributes
            .negative
            .iter()
            .map(|attribute| structural_attribute_key(attribute, entries, memo, interner))
            .collect(),
    }));
    let key = interner.get(&key).cloned().unwrap_or_else(|| {
        interner.insert(key.clone());
        key
    });
    memo.insert(id, key.clone());
    key
}

fn structural_attribute_key(
    attribute: &AttributeInstance,
    entries: &[NormalizedType],
    memo: &mut BTreeMap<NormalizedTypeId, StructuralTypeKey>,
    interner: &mut BTreeSet<StructuralTypeKey>,
) -> StructuralAttributeKey {
    StructuralAttributeKey {
        symbol: attribute.symbol.clone(),
        args: attribute
            .args
            .iter()
            .map(|arg| structural_type_key(*arg, entries, memo, interner))
            .collect(),
    }
}

fn remap_type_table(
    type_entries: TypeTable,
    remap: &BTreeMap<NormalizedTypeId, NormalizedTypeId>,
) -> TypeTable {
    let mut remapped = TypeTable::new();
    for (_, entry) in type_entries.iter() {
        remapped.insert(TypeEntryDraft {
            owner: entry.owner.clone(),
            expected: entry.expected.map(|id| remapped_type_id(id, remap)),
            actual: remap_type_actual(entry.actual, remap),
            status: entry.status,
            provenance: entry.provenance.clone(),
        });
    }
    remapped
}

fn remap_type_actual(
    actual: TypeEntryActual,
    remap: &BTreeMap<NormalizedTypeId, NormalizedTypeId>,
) -> TypeEntryActual {
    match actual {
        TypeEntryActual::Known(id) => TypeEntryActual::Known(remapped_type_id(id, remap)),
        TypeEntryActual::CandidateSet(id) => TypeEntryActual::CandidateSet(id),
        TypeEntryActual::Absent => TypeEntryActual::Absent,
    }
}

fn remap_attribute_instance(
    mut attribute: AttributeInstance,
    remap: &BTreeMap<NormalizedTypeId, NormalizedTypeId>,
) -> AttributeInstance {
    attribute.args = attribute
        .args
        .into_iter()
        .map(|id| remapped_type_id(id, remap))
        .collect();
    attribute
}

fn remapped_type_id(
    id: NormalizedTypeId,
    remap: &BTreeMap<NormalizedTypeId, NormalizedTypeId>,
) -> NormalizedTypeId {
    remap.get(&id).copied().unwrap_or(id)
}

fn open_candidate_key(
    candidate: &OpenCandidate,
) -> (
    CandidateIdentity,
    Vec<usize>,
    Option<usize>,
    SourceRangeKey,
    CandidateStatus,
) {
    (
        candidate.identity.clone(),
        candidate
            .required_types
            .iter()
            .map(|id| id.index())
            .collect(),
        candidate.result_type.map(|id| id.index()),
        candidate.source_range.into(),
        candidate.status,
    )
}

fn write_checked_terms(output: &mut String, terms: &CheckedTermTable) {
    output.push_str("terms:\n");
    if terms.is_empty() {
        output.push_str("  <none>\n");
        return;
    }
    let mut entries = terms.iter().map(|(_, term)| term).collect::<Vec<_>>();
    entries.sort_by_key(|term| (site_key(&term.site), term.kind));
    for (ordinal, term) in entries.into_iter().enumerate() {
        let _ = write!(
            output,
            "  term#{} context#{} kind={} site={} status={} reference=",
            ordinal,
            term.context.index(),
            term_kind_name(term.kind),
            site_key(&term.site),
            term_status_name(term.status)
        );
        write_term_reference(output, term.reference.as_ref());
        let _ = write!(
            output,
            " type_entry=type_entry_id#{}",
            term.type_entry.index()
        );
        output.push_str(" expected=");
        match term.expected_type {
            Some(id) => {
                let _ = write!(output, "normalized_type#{}", id.index());
            }
            None => output.push_str("<none>"),
        }
        output.push_str(" candidate_set=");
        match term.candidate_set {
            Some(id) => {
                let _ = write!(output, "candidate_set#{}", id.index());
            }
            None => output.push_str("<none>"),
        }
        output.push_str(" deferred=");
        write_term_deferred_reasons(output, &term.deferred);
        output.push('\n');
    }
}

fn write_checked_formulas(output: &mut String, formulas: &CheckedFormulaTable) {
    output.push_str("formulas:\n");
    if formulas.is_empty() {
        output.push_str("  <none>\n");
        return;
    }
    let mut entries = formulas
        .iter()
        .map(|(_, formula)| formula)
        .collect::<Vec<_>>();
    entries.sort_by_key(|formula| (site_key(&formula.site), formula.kind));
    for (ordinal, formula) in entries.into_iter().enumerate() {
        let _ = write!(
            output,
            "  formula#{} context#{} kind={} site={} status={} terms=",
            ordinal,
            formula.context.index(),
            formula_kind_name(formula.kind),
            site_key(&formula.site),
            formula_status_name(formula.status)
        );
        write_sites(output, &formula.terms);
        output.push_str(" asserted=");
        match formula.asserted_type {
            Some(id) => {
                let _ = write!(output, "normalized_type#{}", id.index());
            }
            None => output.push_str("<none>"),
        }
        output.push_str(" expected=");
        write_expected_type_constraints(output, &formula.expected_types);
        output.push_str(" candidate_set=");
        match formula.candidate_set {
            Some(id) => {
                let _ = write!(output, "candidate_set#{}", id.index());
            }
            None => output.push_str("<none>"),
        }
        output.push_str(" facts=");
        write_fact_ids(output, &formula.facts);
        output.push_str(" deferred=");
        write_formula_deferred_reasons(output, &formula.deferred);
        output.push('\n');
    }
}

fn write_candidate_sets(output: &mut String, candidate_sets: &OpenCandidateSetTable) {
    output.push_str("candidate_sets:\n");
    if candidate_sets.is_empty() {
        output.push_str("  <none>\n");
        return;
    }
    let mut entries = candidate_sets
        .iter()
        .map(|(_, candidate_set)| candidate_set)
        .collect::<Vec<_>>();
    entries.sort_by_key(|candidate_set| {
        (
            site_key(&candidate_set.owner),
            candidate_set.kind,
            candidate_set.status,
            SourceRangeKey::from(candidate_set.source_range),
        )
    });
    for candidate_set in entries {
        let _ = write!(
            output,
            "  candidate_set#{} owner={} kind={} status={} range={}..{} candidates=",
            candidate_set.id.index(),
            site_key(&candidate_set.owner),
            candidate_set_kind_name(candidate_set.kind),
            candidate_set_status_name(candidate_set.status),
            candidate_set.source_range.start,
            candidate_set.source_range.end
        );
        write_open_candidates(output, &candidate_set.candidates);
        output.push('\n');
    }
}

fn write_checked_declarations(output: &mut String, declarations: &CheckedDeclarationTable) {
    output.push_str("declarations:\n");
    if declarations.is_empty() {
        output.push_str("  <none>\n");
        return;
    }
    let mut entries = declarations
        .iter()
        .map(|(_, declaration)| declaration)
        .collect::<Vec<_>>();
    entries.sort_by_key(|declaration| {
        (
            declaration.binding.index(),
            site_key(&declaration.site),
            declaration.kind,
        )
    });
    for (ordinal, declaration) in entries.into_iter().enumerate() {
        let _ = write!(
            output,
            "  declaration#{} binding#{} context#{} kind={} site={} status={} type_entry=",
            ordinal,
            declaration.binding.index(),
            declaration.context.index(),
            declaration_kind_name(declaration.kind),
            site_key(&declaration.site),
            declaration_status_name(declaration.status)
        );
        match declaration.type_entry {
            Some(type_entry) => {
                let _ = write!(output, "type_entry_id#{}", type_entry.index());
            }
            None => output.push_str("<none>"),
        }
        output.push_str(" type_site=");
        match &declaration.type_site {
            Some(site) => output.push_str(&site_key(site)),
            None => output.push_str("<none>"),
        }
        output.push_str(" facts=");
        write_fact_ids(output, &declaration.facts);
        output.push_str(" deferred=");
        write_deferred_reasons(output, &declaration.deferred);
        output.push('\n');
    }
}

fn write_local_contexts(output: &mut String, contexts: &LocalTypeContextTable) {
    output.push_str("local_contexts:\n");
    if contexts.is_empty() {
        output.push_str("  <none>\n");
        return;
    }
    for (id, context) in contexts.iter() {
        let _ = write!(
            output,
            "  local_context#{} owner={} parent=",
            id.index(),
            site_key(&context.owner)
        );
        match context.parent {
            Some(parent) => {
                let _ = write!(output, "local_context#{}", parent.index());
            }
            None => output.push_str("<none>"),
        }
        let _ = write!(
            output,
            " layer={} recovery={} bindings=",
            type_context_layer_name(context.layer),
            context_recovery_name(context.recovery)
        );
        write_binding_refs(output, &context.bindings);
        output.push_str(" introduced=");
        write_fact_ids(output, &context.introduced_assumptions);
        output.push_str(" visible=");
        write_fact_ids(output, &context.visible_facts);
        output.push('\n');
    }
}

fn write_coercions(output: &mut String, coercions: &CoercionTable) {
    output.push_str("coercions:\n");
    if coercions.is_empty() {
        output.push_str("  <none>\n");
        return;
    }
    for (id, coercion) in coercions.canonical_iter() {
        let _ = write!(
            output,
            "  coercion#{} site={} kind={} status={} from=",
            id.index(),
            site_key(&coercion.site),
            coercion_kind_name(coercion.kind),
            coercion_status_name(coercion.status)
        );
        write_optional_type_id(output, coercion.from);
        output.push_str(" to=");
        write_type_id(output, coercion.to);
        output.push_str(" facts=");
        write_fact_ids(output, &coercion.supporting_facts);
        output.push_str(" obligation=");
        write_optional_obligation_id(output, coercion.obligation);
        output.push_str(" provenance=");
        write_coercion_provenance(output, &coercion.provenance);
        output.push('\n');
    }
}

fn write_initial_obligations(output: &mut String, obligations: &InitialObligationTable) {
    output.push_str("initial_obligations:\n");
    if obligations.is_empty() {
        output.push_str("  <none>\n");
        return;
    }
    let mut entries = obligations
        .iter()
        .map(|(_, obligation)| obligation)
        .collect::<Vec<_>>();
    entries.sort_by_key(|obligation| {
        (
            site_key(&obligation.owner),
            obligation.kind,
            SourceRangeKey::from(obligation.source_range),
            obligation.id.index(),
        )
    });
    for obligation in entries {
        let _ = write!(
            output,
            "  obligation#{} kind={} owner={} range={}..{} assumptions=",
            obligation.id.index(),
            initial_obligation_kind_name(obligation.kind),
            site_key(&obligation.owner),
            obligation.source_range.start,
            obligation.source_range.end
        );
        write_fact_ids(output, &obligation.assumptions);
        output.push_str(" goal=\"");
        write_escaped(output, obligation.goal.as_str());
        output.push_str("\" provenance=\"");
        write_escaped(output, obligation.provenance.as_str());
        let _ = writeln!(
            output,
            "\" status={}",
            initial_obligation_status_name(obligation.status)
        );
    }
}

fn write_type_facts(output: &mut String, facts: &TypeFactTable) {
    output.push_str("facts:\n");
    if facts.is_empty() {
        output.push_str("  <none>\n");
        return;
    }
    for (id, fact) in facts.canonical_iter() {
        let _ = write!(
            output,
            "  fact#{} subject={} predicate=\"",
            id.index(),
            site_key(&fact.subject)
        );
        write_escaped(output, fact.predicate.as_str());
        let _ = write!(
            output,
            "\" polarity={} status={} provenance=",
            polarity_name(fact.polarity),
            fact_status_name(fact.status)
        );
        write_fact_provenance(output, &fact.provenance);
        output.push('\n');
    }
}

fn write_type_id(output: &mut String, id: NormalizedTypeId) {
    let _ = write!(output, "normalized_type#{}", id.index());
}

fn write_optional_type_id(output: &mut String, id: Option<NormalizedTypeId>) {
    match id {
        Some(id) => write_type_id(output, id),
        None => output.push_str("<none>"),
    }
}

fn write_optional_obligation_id(output: &mut String, id: Option<InitialObligationId>) {
    match id {
        Some(id) => {
            let _ = write!(output, "obligation#{}", id.index());
        }
        None => output.push_str("<none>"),
    }
}

fn write_coercion_provenance(output: &mut String, provenance: &CoercionProvenance) {
    match provenance {
        CoercionProvenance::WideningRule(rule) => {
            output.push_str("widening_rule=\"");
            write_escaped(output, rule.as_str());
            output.push('"');
        }
        CoercionProvenance::NarrowingClaim(range) => {
            let _ = write!(output, "narrowing_claim:{}..{}", range.start, range.end);
        }
        CoercionProvenance::SourceQua(range) => {
            let _ = write!(output, "source_qua:{}..{}", range.start, range.end);
        }
        CoercionProvenance::Recovery(diagnostic) => {
            let _ = write!(output, "recovery=diagnostic#{}", diagnostic.index());
        }
    }
}

fn write_deferred_reasons(output: &mut String, deferred: &[DeclarationDeferredReason]) {
    output.push('[');
    for (index, reason) in deferred.iter().enumerate() {
        if index > 0 {
            output.push_str(", ");
        }
        output.push_str(deferred_reason_name(*reason));
    }
    output.push(']');
}

fn write_term_deferred_reasons(output: &mut String, deferred: &[TermDeferredReason]) {
    output.push('[');
    for (index, reason) in deferred.iter().enumerate() {
        if index > 0 {
            output.push_str(", ");
        }
        output.push_str(term_deferred_reason_name(*reason));
    }
    output.push(']');
}

fn write_formula_deferred_reasons(output: &mut String, deferred: &[FormulaDeferredReason]) {
    output.push('[');
    for (index, reason) in deferred.iter().enumerate() {
        if index > 0 {
            output.push_str(", ");
        }
        output.push_str(formula_deferred_reason_name(*reason));
    }
    output.push(']');
}

fn write_term_reference(output: &mut String, reference: Option<&TermReference>) {
    match reference {
        Some(TermReference::Binding(binding)) => {
            let _ = write!(output, "binding#{}", binding.index());
        }
        Some(TermReference::Symbol(symbol)) => {
            output.push_str("symbol=");
            write_symbol_id(output, symbol);
        }
        None => output.push_str("<none>"),
    }
}

fn write_sites(output: &mut String, sites: &[TypedSiteRef]) {
    output.push('[');
    for (index, site) in sites.iter().enumerate() {
        if index > 0 {
            output.push_str(", ");
        }
        output.push_str(&site_key(site));
    }
    output.push(']');
}

fn write_expected_type_constraints(output: &mut String, constraints: &[ExpectedTypeConstraint]) {
    output.push('[');
    for (index, constraint) in constraints.iter().enumerate() {
        if index > 0 {
            output.push_str(", ");
        }
        let _ = write!(
            output,
            "{}=>normalized_type#{}({:?}, range={}..{})",
            site_key(&constraint.term),
            constraint.expected.index(),
            constraint.status,
            constraint.source_range.start,
            constraint.source_range.end
        );
    }
    output.push(']');
}

fn write_open_candidates(output: &mut String, candidates: &[OpenCandidate]) {
    output.push('[');
    for (index, candidate) in candidates.iter().enumerate() {
        if index > 0 {
            output.push_str(", ");
        }
        write_candidate_identity(output, &candidate.identity);
        output.push_str(" result=");
        match candidate.result_type {
            Some(id) => {
                let _ = write!(output, "normalized_type#{}", id.index());
            }
            None => output.push_str("<none>"),
        }
        output.push_str(" required=");
        write_type_ids(output, &candidate.required_types);
        let _ = write!(
            output,
            " status={} range={}..{}",
            candidate_status_name(candidate.status),
            candidate.source_range.start,
            candidate.source_range.end
        );
    }
    output.push(']');
}

fn write_candidate_identity(output: &mut String, identity: &CandidateIdentity) {
    match identity {
        CandidateIdentity::Symbol(symbol) => {
            output.push_str("symbol=");
            write_symbol_id(output, symbol);
        }
        CandidateIdentity::Builtin(name) => {
            output.push_str("builtin=\"");
            write_escaped(output, name);
            output.push('"');
        }
        CandidateIdentity::External(name) => {
            output.push_str("external=\"");
            write_escaped(output, name);
            output.push('"');
        }
    }
}

fn write_binding_refs(output: &mut String, bindings: &[BindingTypeRef]) {
    output.push('[');
    for (index, binding) in bindings.iter().enumerate() {
        if index > 0 {
            output.push_str(", ");
        }
        match binding {
            BindingTypeRef::Symbol(symbol) => {
                output.push_str("symbol=");
                write_symbol_id(output, symbol);
            }
            BindingTypeRef::Site(site) => {
                output.push_str("site=");
                output.push_str(&site_key(site));
            }
        }
    }
    output.push(']');
}

fn write_fact_ids(output: &mut String, facts: &[TypeFactId]) {
    output.push('[');
    for (index, fact) in facts.iter().enumerate() {
        if index > 0 {
            output.push_str(", ");
        }
        let _ = write!(output, "fact#{}", fact.index());
    }
    output.push(']');
}

fn write_type_fact_query(output: &mut String, query: &TypeFactQuery) {
    output.push_str("query: subject=");
    output.push_str(&site_key(&query.subject));
    output.push_str(" predicate=\"");
    write_escaped(output, query.predicate.as_str());
    let _ = write!(
        output,
        "\" polarity={} context=",
        polarity_name(query.polarity)
    );
    match query.context {
        Some(context) => {
            let _ = write!(output, "local_context#{}", context.index());
        }
        None => output.push_str("<none>"),
    }
    let _ = writeln!(
        output,
        " range={}..{}",
        query.source_range.start, query.source_range.end
    );
}

fn type_context_layer_name(layer: TypeContextLayer) -> &'static str {
    match layer {
        TypeContextLayer::Module => "module",
        TypeContextLayer::Declaration => "declaration",
        TypeContextLayer::Proof => "proof",
        TypeContextLayer::Block => "block",
        TypeContextLayer::Expression => "expression",
    }
}

fn context_recovery_name(recovery: ContextRecoveryState) -> &'static str {
    match recovery {
        ContextRecoveryState::Normal => "normal",
        ContextRecoveryState::Recovered => "recovered",
        ContextRecoveryState::Degraded => "degraded",
    }
}

fn polarity_name(polarity: Polarity) -> &'static str {
    match polarity {
        Polarity::Positive => "positive",
        Polarity::Negative => "negative",
    }
}

fn fact_status_name(status: FactStatus) -> &'static str {
    match status {
        FactStatus::Known => "known",
        FactStatus::Assumed => "assumed",
        FactStatus::PendingObligation => "pending_obligation",
        FactStatus::Degraded => "degraded",
        FactStatus::Rejected => "rejected",
    }
}

fn type_fact_query_status_name(status: TypeFactQueryStatus) -> &'static str {
    match status {
        TypeFactQueryStatus::Satisfied => "satisfied",
        TypeFactQueryStatus::Missing => "missing",
        TypeFactQueryStatus::Contradicted => "contradicted",
    }
}

fn coercion_kind_name(kind: CoercionKind) -> &'static str {
    match kind {
        CoercionKind::Widening => "widening",
        CoercionKind::Narrowing => "narrowing",
        CoercionKind::SourceQua => "source_qua",
    }
}

fn coercion_status_name(status: CoercionStatus) -> &'static str {
    match status {
        CoercionStatus::Candidate => "candidate",
        CoercionStatus::RequiresObligation => "requires_obligation",
        CoercionStatus::Blocked => "blocked",
        CoercionStatus::Rejected => "rejected",
    }
}

fn initial_obligation_kind_name(kind: InitialObligationKind) -> &'static str {
    match kind {
        InitialObligationKind::Sethood => "sethood",
        InitialObligationKind::NonEmptiness => "non_emptiness",
        InitialObligationKind::Narrowing => "narrowing",
        InitialObligationKind::RegistrationCorrectness => "registration_correctness",
        InitialObligationKind::PredicatePropertyCorrectness => "predicate_property_correctness",
        InitialObligationKind::PredicateRedefinitionCoherence => "predicate_redefinition_coherence",
        InitialObligationKind::AttributeRedefinitionCoherence => "attribute_redefinition_coherence",
        InitialObligationKind::FunctorRedefinitionCoherence => "functor_redefinition_coherence",
        InitialObligationKind::FunctorPropertyCorrectness => "functor_property_correctness",
        InitialObligationKind::FunctorExistence => "functor_existence",
        InitialObligationKind::FunctorUniqueness => "functor_uniqueness",
        InitialObligationKind::FunctorConsistency => "functor_consistency",
        InitialObligationKind::PropertyImplementationExistence => {
            "property_implementation_existence"
        }
        InitialObligationKind::PropertyImplementationUniqueness => {
            "property_implementation_uniqueness"
        }
    }
}

fn initial_obligation_status_name(status: InitialObligationStatus) -> &'static str {
    match status {
        InitialObligationStatus::Pending => "pending",
        InitialObligationStatus::Blocked => "blocked",
        InitialObligationStatus::Invalidated => "invalidated",
    }
}

fn write_fact_provenance(output: &mut String, provenance: &FactProvenance) {
    match provenance {
        FactProvenance::Declared(range) => {
            let _ = write!(output, "declared:{}..{}", range.start, range.end);
        }
        FactProvenance::Assumed(assumption) => {
            output.push_str("assumed=\"");
            write_escaped(output, assumption.as_str());
            output.push('"');
        }
        FactProvenance::Inferred(rule) => {
            output.push_str("inferred=\"");
            write_escaped(output, rule.as_str());
            output.push('"');
        }
        FactProvenance::Obligation(obligation) => {
            let _ = write!(output, "obligation#{}", obligation.index());
        }
        FactProvenance::Builtin(rule) => {
            output.push_str("builtin=\"");
            write_escaped(output, rule.as_str());
            output.push('"');
        }
        FactProvenance::Registration(step) => {
            output.push_str("registration=\"");
            write_escaped(output, step.as_str());
            output.push('"');
        }
    }
}

fn write_normalized_types(output: &mut String, types: &NormalizedTypeTable) {
    output.push_str("normalized_types:\n");
    if types.is_empty() {
        output.push_str("  <none>\n");
        return;
    }
    for (id, ty) in types.canonical_iter() {
        let _ = write!(output, "  normalized_type#{} head=", id.index());
        write_head(output, &ty.head);
        output.push_str(" args=");
        write_type_ids(output, &ty.args);
        output.push_str(" attributes=");
        write_attributes(output, &ty.attributes);
        let _ = writeln!(
            output,
            " status={} source=\"{}\" range={}..{}",
            normalized_status_name(ty.status),
            escaped_display(&ty.source.spelling),
            ty.source.range.start,
            ty.source.range.end
        );
    }
}

fn write_type_entries(output: &mut String, types: &TypeTable) {
    output.push_str("type_entries:\n");
    if types.is_empty() {
        output.push_str("  <none>\n");
        return;
    }
    for (ordinal, (_, entry)) in types.canonical_iter().enumerate() {
        let _ = write!(
            output,
            "  type_entry#{} owner={} status={:?} actual=",
            ordinal,
            site_key(&entry.owner),
            entry.status
        );
        match entry.actual {
            TypeEntryActual::Known(id) => {
                let _ = write!(output, "normalized_type#{}", id.index());
            }
            TypeEntryActual::CandidateSet(id) => {
                let _ = write!(output, "candidate_set#{}", id.index());
            }
            TypeEntryActual::Absent => output.push_str("<absent>"),
        }
        output.push('\n');
    }
}

fn write_diagnostics(output: &mut String, diagnostics: &TypeDiagnosticTable) {
    output.push_str("diagnostics:\n");
    if diagnostics.is_empty() {
        output.push_str("  <none>\n");
        return;
    }
    let mut diagnostics = diagnostics
        .iter()
        .map(|(_, diagnostic)| diagnostic)
        .collect::<Vec<_>>();
    diagnostics.sort_by_key(|diagnostic| diagnostic_debug_key(diagnostic));
    for (ordinal, diagnostic) in diagnostics.into_iter().enumerate() {
        let _ = write!(output, "  diagnostic#{} owner=", ordinal);
        match &diagnostic.owner {
            Some(owner) => output.push_str(&site_key(owner)),
            None => output.push_str("<none>"),
        }
        let _ = writeln!(
            output,
            " range={}..{} class={:?} severity={:?} message_key=\"{}\" recovery={:?}",
            diagnostic.source_range.start,
            diagnostic.source_range.end,
            diagnostic.class,
            diagnostic.severity,
            escaped_display(&diagnostic.message_key),
            diagnostic.recovery
        );
    }
}

fn diagnostic_debug_key(
    diagnostic: &TypeDiagnostic,
) -> (
    String,
    usize,
    usize,
    TypeDiagnosticClass,
    TypeDiagnosticSeverity,
    String,
    DiagnosticRecoveryState,
) {
    (
        diagnostic
            .owner
            .as_ref()
            .map(site_key)
            .unwrap_or_else(|| "<none>".to_owned()),
        diagnostic.source_range.start,
        diagnostic.source_range.end,
        diagnostic.class,
        diagnostic.severity,
        diagnostic.message_key.clone(),
        diagnostic.recovery,
    )
}

fn write_head(output: &mut String, head: &TypeHeadRef) {
    match head {
        TypeHeadRef::BuiltinObject => output.push_str("builtin_object"),
        TypeHeadRef::BuiltinSet => output.push_str("builtin_set"),
        TypeHeadRef::Mode(symbol) => {
            output.push_str("mode=");
            write_symbol_id(output, symbol);
        }
        TypeHeadRef::Structure(symbol) => {
            output.push_str("structure=");
            write_symbol_id(output, symbol);
        }
        TypeHeadRef::Error(kind) => {
            let _ = write!(output, "error={}", type_head_error_kind_name(*kind));
        }
    }
}

fn type_head_error_kind_name(kind: TypeHeadErrorKind) -> &'static str {
    match kind {
        TypeHeadErrorKind::Unknown => "unknown",
        TypeHeadErrorKind::WrongKind => "wrong_kind",
        TypeHeadErrorKind::Ambiguous => "ambiguous",
        TypeHeadErrorKind::Unsupported => "unsupported",
        TypeHeadErrorKind::Recovery => "recovery",
    }
}

fn write_attributes(output: &mut String, attributes: &AttributeSet) {
    if attributes.is_empty() {
        output.push_str("[]");
        return;
    }
    output.push('[');
    let mut first = true;
    for (polarity, instances) in [
        ("positive", attributes.positive.as_slice()),
        ("negative", attributes.negative.as_slice()),
    ] {
        for instance in instances {
            if !first {
                output.push_str(", ");
            }
            first = false;
            let _ = write!(output, "{polarity}:");
            write_symbol_id(output, &instance.symbol);
            output.push('(');
            write_type_ids(output, &instance.args);
            let _ = write!(
                output,
                ", range={}..{}, spelling=\"{}\")",
                instance.source_range.start,
                instance.source_range.end,
                escaped_display(&instance.spelling)
            );
        }
    }
    output.push(']');
}

fn write_type_ids(output: &mut String, ids: &[NormalizedTypeId]) {
    output.push('[');
    for (index, id) in ids.iter().enumerate() {
        if index > 0 {
            output.push_str(", ");
        }
        let _ = write!(output, "normalized_type#{}", id.index());
    }
    output.push(']');
}

fn write_symbol_id(output: &mut String, symbol: &SymbolId) {
    output.push_str("{fqn=\"");
    write_escaped(output, symbol.fqn().as_str());
    output.push_str("\" local=\"");
    write_escaped(output, symbol.local().as_str());
    output.push_str("\"}");
}

fn site_key(site: &TypedSiteRef) -> String {
    match site {
        TypedSiteRef::Node(node) => format!("node#{}", node.index()),
        TypedSiteRef::Role { node, role } => format!("node#{}:{}", node.index(), role.as_str()),
    }
}

fn normalized_status_name(status: NormalizedTypeStatus) -> &'static str {
    match status {
        NormalizedTypeStatus::Known => "known",
        NormalizedTypeStatus::Degraded => "degraded",
        NormalizedTypeStatus::Error => "error",
    }
}

fn escaped_display(value: &str) -> String {
    let mut escaped = String::new();
    write_escaped(&mut escaped, value);
    escaped
}

fn write_escaped(output: &mut String, value: &str) {
    for character in value.chars() {
        match character {
            '\\' => output.push_str("\\\\"),
            '"' => output.push_str("\\\""),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if character.is_control() => {
                let _ = write!(output, "\\u{{{:x}}}", character as u32);
            }
            character => output.push(character),
        }
    }
}

// ---------------------------------------------------------------------------
// Step 5C.1: source-derived variable semantics
// ---------------------------------------------------------------------------

/// A syntax-free input for the source-variable semantic transaction.
///
/// `ResolvedVariableScope` is an authenticated resolver receipt.  The checker
/// deliberately accepts that receipt rather than a `SurfaceAst`, so it cannot
/// accidentally become a second name resolver.
pub struct SourceVariableSemanticsInput<'a> {
    scope: &'a ResolvedVariableScope,
}

impl<'a> SourceVariableSemanticsInput<'a> {
    /// Creates an input from an authenticated resolver scope.
    #[must_use]
    pub const fn new(scope: &'a ResolvedVariableScope) -> Self {
        Self { scope }
    }
}

/// One checker-owned diagnostic for the Step 5C.1 variable slice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceVariableSemanticsDiagnostic {
    source_range: SourceRange,
    detail_key: &'static str,
}

impl SourceVariableSemanticsDiagnostic {
    /// Returns the source range associated with the diagnostic.
    #[must_use]
    pub const fn source_range(&self) -> SourceRange {
        self.source_range
    }

    /// Returns the stable checker detail key.
    #[must_use]
    pub const fn detail_key(&self) -> &'static str {
        self.detail_key
    }
}

/// Immutable result of source-variable semantic checking.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceVariableSemanticsOutput {
    source_id: SourceId,
    module_id: ModuleId,
    binding_types: BTreeMap<SourceVariableBindingId, SourceVariableType>,
    assumptions: Vec<SourceVariableFormula>,
    thesis: Option<SourceVariableFormula>,
    diagnostics: Vec<SourceVariableSemanticsDiagnostic>,
}

impl SourceVariableSemanticsOutput {
    /// Returns the authenticated source id.
    #[must_use]
    pub const fn source_id(&self) -> SourceId {
        self.source_id
    }

    /// Returns the authenticated module id.
    #[must_use]
    pub const fn module_id(&self) -> &ModuleId {
        &self.module_id
    }

    /// Returns checker-projected types by resolver binding identity.
    #[must_use]
    pub const fn binding_types(&self) -> &BTreeMap<SourceVariableBindingId, SourceVariableType> {
        &self.binding_types
    }

    /// Returns facts introduced by source `let`/assertion statements.
    #[must_use]
    pub fn assumptions(&self) -> &[SourceVariableFormula] {
        &self.assumptions
    }

    /// Returns the remaining proof-skeleton thesis.
    #[must_use]
    pub fn thesis(&self) -> Option<&SourceVariableFormula> {
        self.thesis.as_ref()
    }

    /// Returns checker diagnostics in source statement order.
    #[must_use]
    pub fn diagnostics(&self) -> &[SourceVariableSemanticsDiagnostic] {
        &self.diagnostics
    }
}

/// Opaque borrowed result of bounded theorem-skeleton checking, not proof acceptance.
#[derive(Debug)]
pub struct SourceTheoremCheck<'a> {
    typed: &'a crate::typed_ast::TypedAst,
    scope: &'a ResolvedVariableScope,
    labels: &'a mizar_resolve::labels::ProofLabelSourceCollection,
    resolved: &'a mizar_resolve::labels::LabelResolutionResult,
    owners: Vec<(
        crate::source_statement::SourceTheoremOwnerInput,
        &'static str,
    )>,
}

impl SourceTheoremCheck<'_> {
    pub const fn typed_ast(&self) -> &crate::typed_ast::TypedAst {
        self.typed
    }

    pub const fn scope(&self) -> &ResolvedVariableScope {
        self.scope
    }

    pub const fn labels(&self) -> &mizar_resolve::labels::ProofLabelSourceCollection {
        self.labels
    }

    pub const fn resolved_labels(&self) -> &mizar_resolve::labels::LabelResolutionResult {
        self.resolved
    }

    pub fn owners(
        &self,
    ) -> &[(
        crate::source_statement::SourceTheoremOwnerInput,
        &'static str,
    )] {
        &self.owners
    }
}

/// Checker for the frozen Step 5C.1 source-variable slice.
///
/// This is intentionally a unit type: all input state is carried by the
/// authenticated resolver receipt and all output state is immutable.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SourceVariableSemanticsChecker;

impl SourceVariableSemanticsChecker {
    /// Checks the bounded theorem/lemma skeletons without accepting proofs.
    pub fn check_theorem_skeletons<'a>(
        source: &SurfaceResolvedArena,
        typed: &'a crate::typed_ast::TypedAst,
        scope: &'a ResolvedVariableScope,
        symbols: &SymbolEnv,
        labels: &'a mizar_resolve::labels::ProofLabelSourceCollection,
        resolved: &'a mizar_resolve::labels::LabelResolutionResult,
        algorithm: Option<&SourceAlgorithmCheck<'_>>,
    ) -> Result<SourceTheoremCheck<'a>, String> {
        use crate::source_statement::{
            SourceStatementRecovery, SourceTheoremOwnerInput, SourceTheoremRole,
            SourceTheoremStatus,
        };
        use mizar_resolve::resolved_ast::LabelResolution;
        let invalid = || "theorems.source.invalid".to_owned();
        mizar_resolve::symbols::validate_source_symbol_env(source, symbols)?;
        let computation = source
            .arena()
            .iter()
            .any(|(_, node)| matches!(node.kind(), K::ComputationJustification));
        let primary = typed.source_term().ok_or_else(invalid)?;
        let atomic = typed.source_atomic_formula().ok_or_else(invalid)?;
        if source.source_id() != typed.source_id()
            || source.module() != typed.module_id()
            || source.arena().len() != typed.nodes().len()
            || typed.nodes().root() != Some(TypedNodeId::new(source.arena().root().index()))
        {
            return Err(invalid());
        }
        let means_functor = source
            .arena()
            .iter()
            .any(|(_, node)| matches!(node.kind(), K::FunctorDefinition));
        let equals_functor = means_functor
            && source
                .arena()
                .iter()
                .any(|(_, node)| matches!(node.kind(), K::TermDefiniens));
        // Definition semantics are admitted only by replaying the existing source producer.
        let phrase = if source
            .arena()
            .iter()
            .any(|(_, node)| matches!(node.kind(), K::PredicateDefinition | K::FunctorDefinition))
        {
            use crate::typed_ast::{TypedArena, TypedNode};
            let neutral = TypedArena::try_new(
                Some(TypedNodeId::new(source.arena().root().index())),
                source
                    .arena()
                    .iter()
                    .map(|(id, node)| {
                        TypedNode::new(format!("{:?}", node.kind()), node.origin().anchor().clone())
                            .with_resolved_node(id)
                            .with_children(
                                node.children()
                                    .iter()
                                    .map(|id| TypedNodeId::new(id.index()))
                                    .collect(),
                            )
                    })
                    .collect(),
            )
            .map_err(|_| invalid())?;
            let (bindings, inference, replayed) =
                TermFormulaChecker::check_source_predicate_statements(source, symbols, &neutral)?;
            let symbolic = atomic.formulas().iter().any(|(_, row)| {
                row.kind() == crate::source_atomic_formula::SourceAtomicFormulaKind::Membership
            });
            if replayed != *typed
                || algorithm.is_some()
                || computation
                || bindings.bindings().len()
                    != if equals_functor {
                        6
                    } else if means_functor {
                        3
                    } else if symbolic {
                        5
                    } else {
                        4
                    }
                || inference.formulas().iter().count()
                    != if equals_functor {
                        2
                    } else if means_functor {
                        3
                    } else if symbolic {
                        2
                    } else {
                        1
                    }
                || source
                    .arena()
                    .iter()
                    .any(|(_, node)| matches!(node.kind(), K::PrefixFormula(_)))
                || atomic.predicate_segments().iter().any(|(_, segment)| {
                    !matches!(
                        segment.polarity(),
                        crate::source_atomic_formula::SourcePredicateSegmentPolarityInput::Positive
                    )
                })
                || scope.source_id() != source.source_id()
                || scope.module_id() != source.module()
                || scope.bindings().len() != if equals_functor { 4 } else { 2 }
                || scope.references().len() != if equals_functor { 6 } else { 4 }
                || !labels.references().is_empty()
                || !resolved.ids().is_empty()
            {
                return Err(invalid());
            }
            // Scope IDs and producer IDs belong to different tables. Join by declarations
            // and actual occurrence nodes; never compare their numeric indices.
            for binding in scope.bindings() {
                let expected_kind = match binding.kind() {
                    SourceVariableBindingKind::Quantifier => BindingKind::QuantifierBinder,
                    SourceVariableBindingKind::Let => BindingKind::LetBinding,
                    _ => return Err(invalid()),
                };
                let producer = bindings
                    .bindings()
                    .iter()
                    .find(|(_, row)| row.declaration_range == binding.range())
                    .ok_or_else(invalid)?
                    .1;
                if producer.kind != expected_kind
                    || producer.spelling != binding.spelling()
                    || step5c8_range(typed, TypedNodeId::new(binding.node().index()))
                        != Some(binding.range())
                    || binding.declared_type().is_none_or(|ty| {
                        ty.radix() != SourceVariableTypeRadix::Set || !ty.attributes().is_empty()
                    })
                {
                    return Err(invalid());
                }
            }
            for reference in scope.references() {
                let (term_id, term) = primary
                    .terms()
                    .iter()
                    .find(|(_, row)| row.site().node().index() == reference.node().index())
                    .ok_or_else(invalid)?;
                let binding = primary
                    .references()
                    .iter()
                    .find(|(_, row)| row.term() == term_id)
                    .ok_or_else(invalid)?
                    .1
                    .binding();
                let producer = bindings.bindings().get(binding).ok_or_else(invalid)?;
                let scoped = scope
                    .bindings()
                    .get(reference.binding().index())
                    .ok_or_else(invalid)?;
                if term.source_range() != reference.range()
                    || term.spelling() != reference.spelling()
                    || producer.declaration_range != scoped.range()
                    || producer.spelling != scoped.spelling()
                {
                    return Err(invalid());
                }
            }
            let formals = bindings
                .bindings()
                .iter()
                .filter(|(_, row)| row.kind == BindingKind::DefinitionParameter)
                .map(|(id, _)| id)
                .collect::<Vec<_>>();
            if !symbolic && !means_functor {
                let (body, _) = atomic
                    .formulas()
                    .iter()
                    .find(|(_, row)| {
                        row.kind()
                            == crate::source_atomic_formula::SourceAtomicFormulaKind::Equality
                    })
                    .ok_or_else(invalid)?;
                let operands = atomic
                    .edges()
                    .iter()
                    .filter(|(_, edge)| edge.formula() == body)
                    .map(|(_, edge)| {
                        let crate::source_atomic_formula::SourceAtomicTermTarget::Primary(term) =
                            edge.target()
                        else {
                            return Err(invalid());
                        };
                        primary
                            .references()
                            .iter()
                            .find(|(_, row)| row.term() == term)
                            .map(|(_, row)| row.binding())
                            .ok_or_else(invalid)
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                if operands != formals {
                    return Err(invalid());
                }
            }
            if !means_functor {
                let pattern = source
                    .arena()
                    .iter()
                    .find(|(_, node)| matches!(node.kind(), K::PredicatePattern))
                    .ok_or_else(invalid)?
                    .1;
                let [left, head, right] = pattern.children() else {
                    return Err(invalid());
                };
                if !matches!(source.arena().node(*head).map(|node| node.kind()), Some(K::Token(token)) if token.kind == if symbolic { SurfaceTokenKind::UserSymbol } else { SurfaceTokenKind::Identifier })
                {
                    return Err(invalid());
                }
                for (node, formal) in [left, right].into_iter().zip(formals) {
                    let declaration =
                        resolve_template_formal(source, *node).map_err(|_| invalid())?;
                    if source
                        .arena()
                        .node(declaration)
                        .map(|node| node.origin().anchor())
                        != Some(&SourceAnchor::Range(
                            bindings
                                .bindings()
                                .get(formal)
                                .ok_or_else(invalid)?
                                .declaration_range,
                        ))
                    {
                        return Err(invalid());
                    }
                }
            }
            true
        } else {
            false
        };
        let mut parents = BTreeMap::new();
        for (id, neutral) in source.arena().iter() {
            let node_id = TypedNodeId::new(id.index());
            let node = typed.nodes().node(node_id).ok_or_else(invalid)?;
            let SourceAnchor::Range(span) = neutral.origin().anchor() else {
                return Err(invalid());
            };
            let owned_kind = match (neutral.kind(), node.kind.as_str()) {
                (K::ItTerm, "source.term.it") | (K::PrefixExpression(_), "source.term.functor-application.symbolic") | (K::InfixExpression(_), "source.term.functor-application.symbolic") | (K::Token(_), "source.term.functor-head.single") if means_functor => true,
                (K::TermReference, "source.term.variable-reference") => primary.terms().iter().any(|(_, term)| term.site().node() == node_id),
                (K::NumeralTerm, "source.term.numeral") if computation => primary.terms().iter().any(|(_, term)| term.site().node() == node_id && term.spelling() == "0"),
                (K::BuiltinPredicateApplication, "source.formula.atomic.equality") => atomic.formulas().iter().any(|(_, atom)| atom.site().node() == node_id)
                    && neutral.children().get(1).and_then(|id| source.arena().node(*id)).is_some_and(|node| matches!(node.kind(), K::Token(token) if token.text.as_ref() == "=" && token.kind == SurfaceTokenKind::ReservedSymbol)),
                (K::BuiltinPredicateApplication, "source.formula.atomic.membership") if phrase => atomic.formulas().iter().any(|(_, atom)| atom.site().node() == node_id && atom.kind() == crate::source_atomic_formula::SourceAtomicFormulaKind::Membership),
                (K::PredicateApplication, "source.formula.atomic.predicate")
                | (K::PredicateSegment, "source.formula.atomic.predicate-segment")
                | (K::PredicateHead, "source.formula.atomic.predicate-head") if phrase => true,
                _ => node.kind.as_str() == format!("{:?}", neutral.kind()),
            };
            if !owned_kind
                || node.anchor != *neutral.origin().anchor()
                || node.resolved_node.is_some_and(|resolved| resolved != id)
                || node.children
                    != neutral
                        .children()
                        .iter()
                        .map(|id| TypedNodeId::new(id.index()))
                        .collect::<Vec<_>>()
                || node.recovery != NodeRecoveryState::Normal
                || neutral.origin().is_recovered()
                || neutral.origin().source_id() != typed.source_id()
                || neutral.origin().module_id() != typed.module_id()
                || span.source_id != typed.source_id()
                || span.start > span.end
                || matches!(neutral.kind(), K::ErrorRecovery(_))
            {
                return Err(invalid());
            }
            let mut end = span.start;
            for child in neutral.children() {
                let child_node = source.arena().node(*child).ok_or_else(invalid)?;
                let SourceAnchor::Range(child_span) = child_node.origin().anchor() else {
                    return Err(invalid());
                };
                if child_span.start < span.start
                    || child_span.end > span.end
                    || (id != source.arena().root() && child_span.start < end)
                    || (!(id == source.arena().root() && matches!(child_node.kind(), K::Token(_)))
                        && parents.insert(*child, id).is_some())
                {
                    return Err(invalid());
                }
                end = child_span.end;
            }
        }
        if source
            .arena()
            .iter()
            .any(|(id, _)| id != source.arena().root() && !parents.contains_key(&id))
        {
            return Err(invalid());
        }
        if computation {
            if algorithm.is_some()
                || !scope.bindings().is_empty()
                || !scope.references().is_empty()
                || primary.terms().len() != 2
                || !primary.references().is_empty()
                || primary.numeric_type_requests().len() != 2
                || atomic.formulas().len() != 1
                || primary.source_id() != typed.source_id()
                || primary.module_id() != typed.module_id()
                || atomic.source_id() != typed.source_id()
                || atomic.module_id() != typed.module_id()
                || scope.source_id() != typed.source_id()
                || scope.module_id() != typed.module_id()
                || !typed.diagnostics().is_empty()
                || !labels.references().is_empty()
            {
                return Err(invalid());
            }
            let mut terms = Vec::new();
            for (_, term) in primary.terms().iter() {
                let node = typed.nodes().node(term.site().node()).ok_or_else(invalid)?;
                if term.kind() != crate::source_term::SourcePrimaryTermKind::Numeral
                    || term.spelling() != "0"
                    || term.recovery() != crate::source_term::SourcePrimaryTermRecovery::Normal
                    || node.children.len() != 1
                    || step5c8_range(typed, term.site().node()) != Some(term.source_range())
                    || !step5c10_token(typed, node.children.first().copied(), "Numeral", "0")
                {
                    return Err(invalid());
                }
                terms.push(
                    TermInput::new(
                        term.site().clone(),
                        term.context(),
                        term.source_range(),
                        TermKind::Numeral,
                    )
                    .with_result_type(TypeExpressionInput::new(
                        term.site().clone(),
                        term.source_range(),
                        "object",
                        TypeHeadInput::BuiltinObject,
                    )),
                );
            }
            let (id, atom) = atomic.formulas().iter().next().ok_or_else(invalid)?;
            let operands = atomic
                .edges()
                .iter()
                .filter(|(_, edge)| edge.formula() == id)
                .map(|(_, edge)| {
                    let crate::source_atomic_formula::SourceAtomicTermTarget::Primary(term) =
                        edge.target()
                    else {
                        return Err(invalid());
                    };
                    Ok(primary
                        .terms()
                        .get(term)
                        .ok_or_else(invalid)?
                        .site()
                        .clone())
                })
                .collect::<Result<Vec<_>, String>>()?;
            if operands.len() != 2 || operands[0] == operands[1] {
                return Err(invalid());
            }
            let formula = FormulaInput::new(
                atom.site().clone(),
                atom.context(),
                atom.source_range(),
                FormulaKind::Equality,
            )
            .with_terms(operands);
            let inference = TermFormulaChecker::default().infer(
                symbols,
                &Self::occurrence_binding_env(scope),
                terms,
                vec![formula],
            );
            if !inference.diagnostics.is_empty()
                || inference
                    .terms
                    .iter()
                    .any(|(_, term)| term.status != TermStatus::Inferred)
                || inference
                    .formulas
                    .iter()
                    .any(|(_, formula)| formula.status != FormulaStatus::Checked)
            {
                return Err(invalid());
            }
        } else if !phrase {
            let binding_env = if typed.source_context().is_some() {
                let (bindings, _, replayed, _) =
                    crate::source_context::SourceBindingContextProducer::build_source_theorem_equalities(
                        source, symbols, scope,
                    )?;
                if replayed.source_context() != typed.source_context()
                    || replayed.source_term() != typed.source_term()
                    || replayed.source_atomic_formula() != typed.source_atomic_formula()
                {
                    return Err(invalid());
                }
                Some(bindings)
            } else {
                None
            };
            Self::check_formula_statements_mode(
                typed,
                scope,
                symbols,
                labels,
                resolved,
                true,
                binding_env.as_ref(),
            )?;
        }
        let primary = typed.source_term().ok_or_else(invalid)?;
        let atomic = typed.source_atomic_formula().ok_or_else(invalid)?;
        if typed.source_set_term().is_some()
            || atomic.formulas().iter().any(|(_, row)| {
                row.kind() != crate::source_atomic_formula::SourceAtomicFormulaKind::Equality
                    && !phrase
            })
            || *resolved
                != mizar_resolve::labels::LabelResolver::new(labels.projections()).resolve(
                    typed.module_id(),
                    &mizar_resolve::env::NamespacePath::new(typed.module_id().path().as_str()),
                    labels.references(),
                )
        {
            return Err(invalid());
        }
        for reference in labels.references() {
            if reference.origin().source_id() != typed.source_id()
                || reference.origin().module_id() != typed.module_id()
                || reference.origin().import_edge().is_some()
                || reference.origin().is_recovered()
                || reference.origin().anchor() != &SourceAnchor::Range(reference.site().range())
            {
                return Err(invalid());
            }
            let entry = resolved
                .ids()
                .iter()
                .find_map(|id| {
                    resolved.table().get(*id).filter(|entry| {
                        entry.site() == reference.site() && entry.origin() == reference.origin()
                    })
                })
                .ok_or_else(invalid)?;
            match entry.resolution() {
                LabelResolution::Resolved(_) => {}
                LabelResolution::Unresolved(_) => {
                    return Err("theorems.reference.unknown_label".into());
                }
                _ => return Err(invalid()),
            }
        }
        if !resolved.diagnostics().is_empty() {
            return Err(invalid());
        }
        let items = typed
            .nodes()
            .iter()
            .filter_map(|(id, _)| (step5c8_kind(typed, id) == Some("ItemList")).then_some(id))
            .collect::<Vec<_>>();
        let [items] = items.as_slice() else {
            return Err(invalid());
        };
        let mut items = step5c8_children(typed, *items).ok_or_else(invalid)?;
        if let Some(algorithm) = algorithm {
            if algorithm.bindings().source_id() != typed.source_id()
                || algorithm.bindings().module_id() != typed.module_id()
                || !algorithm.bindings().bindings().is_empty()
                || algorithm.typed().root() != typed.nodes().root()
                || algorithm.typed().len() != typed.nodes().len()
                || algorithm.typed().iter().any(|(id, source)| {
                    typed.nodes().node(id).is_none_or(|node| {
                        let owned_kind = match (source.kind.as_str(), node.kind.as_str()) {
                            ("TermReference", "source.term.variable-reference") => {
                                primary.terms().iter().any(|(term_id, term)| {
                                    term.site().node() == id
                                        && primary.references().iter().any(|(_, reference)| {
                                            reference.term() == term_id
                                        })
                                })
                            }
                            ("BuiltinPredicateApplication", "source.formula.atomic.equality") => {
                                let operator = match source.children.as_slice() {
                                    [_, operator, _] => algorithm.typed().node(*operator),
                                    _ => None,
                                };
                                atomic.formulas().iter().any(|(_, formula)| {
                                    formula.site().node() == id
                                        && formula.kind() == crate::source_atomic_formula::SourceAtomicFormulaKind::Equality
                                }) && operator.is_some_and(|token| {
                                    token.kind.as_str()
                                        == r#"Token(SurfaceToken { kind: ReservedSymbol, text: "=" })"#
                                })
                            }
                            _ => node.kind == source.kind,
                        };
                        !owned_kind
                            || node.resolved_node.is_some_and(|resolved| {
                                Some(resolved) != source.resolved_node
                            })
                            || node.anchor != source.anchor
                            || node.children != source.children
                            || node.recovery != source.recovery
                    })
                })
            {
                return Err(invalid());
            }
            let [block, claim] = items.as_slice() else {
                return Err(invalid());
            };
            if step5c8_kind(typed, *claim) != Some("ClaimBlockItem")
                || step5c8_children(typed, *block) != Some(vec![algorithm.algorithm().0])
            {
                return Err(invalid());
            }
            items = step5c8_children(typed, *claim).ok_or_else(invalid)?;
            if items.len() != 1
                || !labels.references().is_empty()
                || scope.bindings().len() != 2
                || scope.bindings().iter().any(|binding| {
                    !matches!(
                        binding.kind(),
                        SourceVariableBindingKind::Quantifier | SourceVariableBindingKind::Let
                    ) || binding.declared_type().is_none_or(|ty| {
                        !ty.attributes().is_empty() || ty.radix() != SourceVariableTypeRadix::Set
                    })
                })
            {
                return Err(invalid());
            }
        }

        if phrase {
            let (block, theorem) = match items.as_slice() {
                [block, theorem] if !equals_functor => (*block, *theorem),
                [block, operator, theorem]
                    if equals_functor
                        && step5c8_kind(typed, *operator) == Some("OperatorDeclaration") =>
                {
                    (*block, *theorem)
                }
                _ => return Err(invalid()),
            };
            if step5c8_kind(typed, block) != Some("DefinitionBlockItem")
                || step5c8_kind(typed, theorem) != Some("TheoremItem")
            {
                return Err(invalid());
            }
            items = vec![theorem];
        }

        if typed.source_context().is_some() && !phrase && !computation && algorithm.is_none() {
            for item in &mut items {
                if step5c8_kind(typed, *item) == Some("VisibleItem") {
                    let children = step5c8_children(typed, *item).ok_or_else(invalid)?;
                    let [marker, inner] = children.as_slice() else {
                        return Err(invalid());
                    };
                    if step5c8_kind(typed, *marker) != Some("VisibilityMarker") {
                        return Err(invalid());
                    }
                    *item = *inner;
                }
            }
        }
        if items.is_empty()
            || items
                .iter()
                .any(|id| !matches!(step5c8_kind(typed, *id), Some("TheoremItem" | "LemmaItem")))
        {
            return Err(invalid());
        }
        if computation && items.len() != 1 {
            return Err(invalid());
        }
        let mut owners = Vec::new();
        let mut facts = BTreeMap::new();
        for item in items {
            let range = step5c8_range(typed, item).ok_or_else(invalid)?;
            let raw = &typed.nodes().node(item).ok_or_else(invalid)?.children;
            let mut cursor = 0;
            let status = if step5c10_token(typed, raw.first().copied(), "ReservedWord", "open") {
                cursor += 1;
                SourceTheoremStatus::Open
            } else if step5c10_token(typed, raw.first().copied(), "ReservedWord", "assumed") {
                cursor += 1;
                SourceTheoremStatus::Assumed
            } else if step5c10_token(typed, raw.first().copied(), "ReservedWord", "draft") {
                cursor += 1;
                SourceTheoremStatus::Draft
            } else {
                SourceTheoremStatus::Unmodified
            };
            if algorithm.is_some()
                && (status != SourceTheoremStatus::Unmodified
                    || step5c8_kind(typed, item) != Some("TheoremItem"))
            {
                return Err(invalid());
            }
            let (role, symbol_kind, definition_kind, keyword) =
                if step5c8_kind(typed, item) == Some("LemmaItem") {
                    (
                        SourceTheoremRole::Lemma,
                        SymbolKind::Lemma,
                        DefinitionKind::Lemma,
                        "lemma",
                    )
                } else {
                    (
                        SourceTheoremRole::Theorem,
                        SymbolKind::Theorem,
                        DefinitionKind::Theorem,
                        "theorem",
                    )
                };
            let entries = symbols
                .symbols()
                .iter()
                .filter(|entry| {
                    entry.kind() == symbol_kind
                        && entry.origin().anchor() == &SourceAnchor::Range(range)
                })
                .collect::<Vec<_>>();
            let [entry] = entries.as_slice() else {
                return Err(invalid());
            };
            let definition = symbols
                .definitions()
                .by_symbol(entry.symbol())
                .ok_or_else(invalid)?;
            let contribution = symbols
                .contributions()
                .get(entry.contribution())
                .ok_or_else(invalid)?;
            if entry.symbol().module() != typed.module_id()
                || definition.kind() != definition_kind
                || definition.conflict().is_some()
                || definition.origin() != entry.origin()
                || definition.contribution() != entry.contribution()
                || definition.visibility() != entry.visibility()
                || !step5c10_token(typed, raw.get(cursor).copied(), "ReservedWord", keyword)
                || !step5c10_token(
                    typed,
                    raw.get(cursor + 1).copied(),
                    "Identifier",
                    entry.primary_spelling(),
                )
                || !step5c10_token(typed, raw.get(cursor + 2).copied(), "ReservedSymbol", ":")
                || !step5c10_token(typed, raw.last().copied(), "ReservedSymbol", ";")
                || exact_statement_owner_source_range(
                    StatementOwnerProvenanceState {
                        anchor: entry.origin().anchor(),
                        owner_source: entry.origin().source_id(),
                        owner_module: entry.origin().module_id(),
                        has_import_edge: entry.origin().import_edge().is_some(),
                        owner_recovered: entry.origin().is_recovered(),
                        definition_recovered: definition.origin().is_recovered(),
                        contribution_module: contribution.module(),
                        contribution_kind: contribution.kind(),
                    },
                    typed.source_id(),
                    typed.module_id(),
                ) != Some(range)
            {
                return Err(invalid());
            }
            let children = step5c8_children(typed, item).ok_or_else(invalid)?;
            if raw.len() != cursor + children.len() + 4
                || raw[cursor + 3..raw.len() - 1] != children
            {
                return Err(invalid());
            }
            let Some(written) = children.first().copied() else {
                return Err(invalid());
            };
            let formula = step5c8_unwrap(typed, written).ok_or_else(invalid)?;
            let visibility = match entry.visibility() {
                Visibility::Public => "public",
                Visibility::Private => "private",
                _ => return Err("theorems.source.invalid_visibility".to_owned()),
            };
            owners.push((
                SourceTheoremOwnerInput {
                    symbol: entry.symbol().clone(),
                    contribution: entry.contribution(),
                    site: TypedSiteRef::Node(item),
                    source_range: range,
                    spelling: entry.primary_spelling().to_owned(),
                    role,
                    status,
                    recovery: SourceStatementRecovery::Normal,
                },
                visibility,
            ));
            if phrase {
                if status != SourceTheoremStatus::Unmodified
                    || role != SourceTheoremRole::Theorem
                    || labels.projections().len() != 1
                    || labels.projections().iter().any(|projection| {
                        projection.module() != typed.module_id()
                            || projection.contribution() != entry.contribution()
                            || projection.primary_spelling() != entry.primary_spelling()
                            || !step5c8_contains(range, projection.declaration_range())
                            || projection.origin().source_id() != typed.source_id()
                            || projection.origin().import_edge().is_some()
                            || projection.origin().is_recovered()
                    })
                {
                    return Err(invalid());
                }
                continue;
            }
            if computation {
                if status != SourceTheoremStatus::Unmodified
                    || role != SourceTheoremRole::Theorem
                    || step5c8_kind(typed, formula) != Some("source.formula.atomic.equality")
                {
                    return Err(invalid());
                }
                let [_, justification] = children.as_slice() else {
                    return Err(invalid());
                };
                let clause = typed.nodes().node(*justification).ok_or_else(invalid)?;
                let [by, request] = clause.children.as_slice() else {
                    return Err(invalid());
                };
                let request_node = typed.nodes().node(*request).ok_or_else(invalid)?;
                let [keyword, open, option, close] = request_node.children.as_slice() else {
                    return Err(invalid());
                };
                let option_node = typed.nodes().node(*option).ok_or_else(invalid)?;
                let [steps, colon, digits] = option_node.children.as_slice() else {
                    return Err(invalid());
                };
                let digit_node = source
                    .arena()
                    .iter()
                    .find_map(|(id, node)| (id.index() == digits.index()).then_some(node))
                    .ok_or_else(invalid)?;
                if step5c8_kind(typed, *justification) != Some("JustificationClause")
                    || step5c8_kind(typed, *request) != Some("ComputationJustification")
                    || step5c8_kind(typed, *option) != Some("ComputationOption")
                    || !step5c10_token(typed, Some(*by), "ReservedWord", "by")
                    || !step5c10_token(typed, Some(*keyword), "ReservedWord", "computation")
                    || !step5c10_token(typed, Some(*open), "ReservedSymbol", "(")
                    || !step5c10_token(typed, Some(*close), "ReservedSymbol", ")")
                    || !(step5c10_token(typed, Some(*steps), "ReservedWord", "steps")
                        || step5c10_token(typed, Some(*steps), "Identifier", "steps"))
                    || !step5c10_token(typed, Some(*colon), "ReservedSymbol", ":")
                    || !matches!(digit_node.kind(), K::Token(token) if token.kind == SurfaceTokenKind::Numeral && !token.text.is_empty() && token.text.bytes().all(|byte| byte.is_ascii_digit()))
                {
                    return Err(invalid());
                }
                continue;
            }
            if step5c8_kind(typed, formula) != Some("QuantifiedFormula(Universal)") {
                return Err(invalid());
            }
            let (bound, guard, goal) = step5c8_quantifier(typed, scope, formula, false)?;
            if bound.len() != 1
                || guard.is_some()
                || !step5c9_reflexive(typed, scope, primary, atomic, goal)
            {
                return Err(invalid());
            }
            let atom = atomic
                .formulas()
                .iter()
                .find(|(_, row)| row.site().node() == goal)
                .map(|(id, _)| id)
                .ok_or_else(invalid)?;
            if atomic
                .edges()
                .iter()
                .filter(|(_, row)| row.formula() == atom)
                .any(|(_, row)| {
                    step5c8_primary_binding(scope, primary, row.target()) != Some(bound[0])
                })
            {
                return Err(invalid());
            }
            if status != SourceTheoremStatus::Unmodified {
                if children.len() != 1 {
                    return Err(invalid());
                }
            } else {
                let [_, proof] = children.as_slice() else {
                    return Err(invalid());
                };
                if step5c8_kind(typed, *proof) != Some("ProofBlock") {
                    return Err(invalid());
                }
                let statements = step5c8_children(typed, *proof).ok_or_else(invalid)?;
                let Some(generalization) = statements.first().copied() else {
                    return Err(invalid());
                };
                let (locals, restriction) = step5c8_let(typed, scope, generalization)?;
                if locals.len() != 1
                    || restriction.is_some()
                    || scope.bindings()[bound[0].index()].declared_type()
                        != scope.bindings()[locals[0].index()].declared_type()
                {
                    return Err(invalid());
                }
                let substitutions = BTreeMap::from([(bound[0], locals[0])]);
                let mut closed = false;
                for statement in &statements[1..] {
                    if closed {
                        return Err(invalid());
                    }
                    match step5c8_kind(typed, *statement) {
                        Some("AssumptionStatement") => {
                            let (_, assumption) =
                                step5c9_condition(typed, *statement).ok_or_else(invalid)?;
                            if !step5c10_token(
                                typed,
                                typed
                                    .nodes()
                                    .node(*statement)
                                    .and_then(|node| node.children.first().copied()),
                                "ReservedWord",
                                "assume",
                            ) || !step5c8_formula_equal(
                                typed,
                                scope,
                                primary,
                                atomic,
                                assumption,
                                assumption,
                                &BTreeMap::new(),
                            ) {
                                return Err(invalid());
                            }
                            return Err("theorems.skeleton.assumption_without_antecedent".into());
                        }
                        Some("ConclusionStatement") => {
                            let raw = &typed.nodes().node(*statement).ok_or_else(invalid)?.children;
                            if !step5c10_token(typed, raw.first().copied(), "ReservedWord", "thus")
                            {
                                return Err(invalid());
                            }
                            let children =
                                step5c8_children(typed, *statement).ok_or_else(invalid)?;
                            let Some(proposition) = children.first().copied() else {
                                return Err(invalid());
                            };
                            if children.len() > 2
                                || children.get(1).is_some_and(|id| {
                                    step5c8_kind(typed, *id) != Some("JustificationClause")
                                })
                            {
                                return Err(invalid());
                            }
                            let conclusion =
                                step5c8_unwrap(typed, proposition).ok_or_else(invalid)?;
                            if !step5c8_formula_equal(
                                typed,
                                scope,
                                primary,
                                atomic,
                                conclusion,
                                conclusion,
                                &BTreeMap::new(),
                            ) {
                                return Err(invalid());
                            }
                            if !step5c8_formula_equal(
                                typed,
                                scope,
                                primary,
                                atomic,
                                goal,
                                conclusion,
                                &substitutions,
                            ) {
                                return Err("theorems.skeleton.conclusion_mismatch".into());
                            }
                            if let Some(cited) =
                                step5c9_citation(typed, labels, resolved, *statement, &facts)?
                            {
                                let (cited_bound, cited_guard, cited_goal) =
                                    step5c8_quantifier(typed, scope, cited, false)?;
                                if cited_bound.len() != 1
                                    || cited_guard.is_some()
                                    || scope.bindings()[cited_bound[0].index()].declared_type()
                                        != scope.bindings()[locals[0].index()].declared_type()
                                    || !step5c8_formula_equal(
                                        typed,
                                        scope,
                                        primary,
                                        atomic,
                                        cited_goal,
                                        conclusion,
                                        &BTreeMap::from([(cited_bound[0], locals[0])]),
                                    )
                                {
                                    return Err(invalid());
                                }
                            }
                            closed = true;
                        }
                        _ => return Err(invalid()),
                    }
                }
                if !closed {
                    return Err("theorems.skeleton.incomplete_proof".into());
                }
                facts.insert(item, formula);
            }
        }
        Ok(SourceTheoremCheck {
            typed,
            scope,
            labels,
            resolved,
            owners,
        })
    }

    pub(crate) fn original_reserved_statement_binding_env(
        source: &SurfaceResolvedArena,
        symbols: &SymbolEnv,
        scope: &ResolvedVariableScope,
    ) -> Result<BindingEnv, String> {
        let (scopes, parents) =
            mizar_resolve::symbols::source_proof_scope_maps(source, symbols, scope)?;
        let invalid = || "theorems.bindings.invalid_lexical_association".to_owned();
        let node = |id| source.arena().node(id).ok_or_else(invalid);
        let range = |id| match node(id)?.origin().anchor() {
            SourceAnchor::Range(range) => Ok(*range),
            _ => Err(invalid()),
        };
        let [declaration] = scope.bindings() else {
            return Err(invalid());
        };
        let original = Self::occurrence_binding_env(scope);
        let root_scope = scopes
            .iter()
            .find(|(node, _)| source.resolved_node_for(**node) == Some(source.arena().root()))
            .map(|(_, local)| local)
            .ok_or_else(invalid)?;
        if declaration.kind() != SourceVariableBindingKind::Reserve
            || declaration.scope() != root_scope
            || scopes.get(&declaration.node()) != Some(root_scope)
            || original.bindings().len() != 1
            || original.contexts().len() != 1
        {
            return Err(invalid());
        }
        let mut equalities = source
            .arena()
            .iter()
            .filter(|(_, node)| node.kind() == &K::BuiltinPredicateApplication)
            .map(|(id, _)| id)
            .collect::<Vec<_>>();
        equalities.sort_by_key(|id| range(*id).map(|range| range.start).unwrap_or(usize::MAX));
        let takes = source
            .arena()
            .iter()
            .filter(|(_, node)| node.kind() == &K::TakeStatement)
            .collect::<Vec<_>>();
        if takes.len() > 1
            || source
                .arena()
                .iter()
                .filter(|(_, node)| node.kind() == &K::Witness)
                .count()
                != takes
                    .iter()
                    .map(|(_, take)| take.children().len() / 2)
                    .sum::<usize>()
            || (!takes.is_empty() && equalities.len() != 2)
        {
            return Err(invalid());
        }
        let mut operand_sites = Vec::new();
        for equality in equalities {
            let [left, equals, right] = node(equality)?.children() else {
                return Err(invalid());
            };
            if !matches!(node(*equals)?.kind(), K::Token(token) if token.text.as_ref() == "=") {
                return Err(invalid());
            }
            operand_sites.extend([*left, *right]);
        }
        let enumerations = source
            .arena()
            .iter()
            .filter(|(_, node)| node.kind() == &K::SetEnumeration)
            .map(|(id, _)| id)
            .collect::<Vec<_>>();
        let choices = source
            .arena()
            .iter()
            .filter(|(_, node)| node.kind() == &K::ChoiceTerm)
            .map(|(id, _)| id)
            .collect::<Vec<_>>();
        let mut witness_choice = false;
        let mut witness_enumeration = false;
        for (_, take) in &takes {
            let (keyword, witnesses, semicolon) = match take.children() {
                [keyword, witness, semicolon] => (*keyword, vec![*witness], *semicolon),
                [keyword, named, comma, unnamed, semicolon]
                    if node(*named)?.children().len() == 3
                        && node(*unnamed)?.children().len() == 1
                        && matches!(node(*comma)?.kind(), K::Token(token)
                            if token.kind == SurfaceTokenKind::ReservedSymbol && token.text.as_ref() == ",") =>
                {
                    (*keyword, vec![*named, *unnamed], *semicolon)
                }
                _ => return Err(invalid()),
            };
            if !matches!(node(keyword)?.kind(), K::Token(token) if token.kind == SurfaceTokenKind::ReservedWord && token.text.as_ref() == "take")
                || !matches!(node(semicolon)?.kind(), K::Token(token) if token.kind == SurfaceTokenKind::ReservedSymbol && token.text.as_ref() == ";")
            {
                return Err(invalid());
            }
            for witness in witnesses {
                if node(witness)?.kind() != &K::Witness {
                    return Err(invalid());
                }
                let operand = match node(witness)?.children() {
                    [operand] => *operand,
                    [name, equals, operand] => {
                        if !matches!(node(*name)?.kind(), K::Token(token)
                            if token.kind == SurfaceTokenKind::Identifier
                                && mizar_lexer::is_identifier(&token.text)
                                && token.text.as_ref() != declaration.spelling())
                            || !matches!(node(*equals)?.kind(), K::Token(token)
                                if token.kind == SurfaceTokenKind::ReservedSymbol && token.text.as_ref() == "=")
                        {
                            return Err(invalid());
                        }
                        *operand
                    }
                    _ => return Err(invalid()),
                };
                let [term] = node(operand)?.children() else {
                    return Err(invalid());
                };
                if node(*term)?.kind() == &K::ChoiceTerm {
                    let [the, target] = node(*term)?.children() else {
                        return Err(invalid());
                    };
                    let [head] = node(*target)?.children() else {
                        return Err(invalid());
                    };
                    let [set] = node(*head)?.children() else {
                        return Err(invalid());
                    };
                    if witness_choice
                        || choices != [*term]
                        || !enumerations.is_empty()
                        || takes.len() != 1
                        || take.children().len() != 3
                        || (node(witness)?.children().len() == 1
                            && node(witness)?.children() != [operand])
                        || node(operand)?.kind() != &K::TermExpression
                        || node(*target)?.kind() != &K::TypeExpression
                        || node(*head)?.kind() != &K::TypeHead
                        || source
                            .arena()
                            .iter()
                            .any(|(_, node)| node.kind() == &K::ParenthesizedTerm)
                        || !matches!(node(*the)?.kind(), K::Token(token) if token.kind == SurfaceTokenKind::ReservedWord && token.text.as_ref() == "the")
                        || !matches!(node(*set)?.kind(), K::Token(token) if token.kind == SurfaceTokenKind::ReservedWord && token.text.as_ref() == "set")
                        || range(keyword)?.end > range(witness)?.start
                        || range(witness)?.end > range(semicolon)?.start
                        || (node(witness)?.children().len() == 1
                            && range(witness)? != range(operand)?)
                        || range(operand)? != range(*term)?
                        || range(*term)?.start != range(*the)?.start
                        || range(*the)?.end > range(*target)?.start
                        || range(*term)?.end != range(*target)?.end
                        || range(*target)? != range(*head)?
                        || range(*head)? != range(*set)?
                    {
                        return Err(invalid());
                    }
                    witness_choice = true;
                    continue;
                }
                if node(*term)?.kind() == &K::SetEnumeration {
                    let [open, contents @ .., close] = node(*term)?.children() else {
                        return Err(invalid());
                    };
                    if !contents.is_empty() && contents.len() % 2 == 0 {
                        return Err(invalid());
                    }
                    for (index, child) in contents.iter().enumerate() {
                        if index % 2 == 0 {
                            operand_sites.push(*child);
                        } else if !matches!(node(*child)?.kind(), K::Token(token) if token.kind == SurfaceTokenKind::ReservedSymbol && token.text.as_ref() == ",")
                        {
                            return Err(invalid());
                        }
                    }
                    if witness_enumeration
                        || enumerations != [*term]
                        || takes.len() != 1
                        || take.children().len() != 3
                        || node(operand)?.kind() != &K::TermExpression
                        || source
                            .arena()
                            .iter()
                            .any(|(_, node)| node.kind() == &K::ParenthesizedTerm)
                        || !matches!(node(*open)?.kind(), K::Token(token) if token.kind == SurfaceTokenKind::ReservedSymbol && token.text.as_ref() == "{")
                        || !matches!(node(*close)?.kind(), K::Token(token) if token.kind == SurfaceTokenKind::ReservedSymbol && token.text.as_ref() == "}")
                    {
                        return Err(invalid());
                    }
                    witness_enumeration = true;
                    continue;
                }
                let mut operand = operand;
                for _ in 0..source.arena().len() {
                    let [group] = node(operand)?.children() else {
                        return Err(invalid());
                    };
                    if node(operand)?.kind() != &K::TermExpression {
                        return Err(invalid());
                    }
                    if node(*group)?.kind() != &K::ParenthesizedTerm {
                        break;
                    }
                    let [open, child, close] = node(*group)?.children() else {
                        return Err(invalid());
                    };
                    if node(witness)?.children().len() != 1
                        || take.children().len() != 3
                        || !matches!(node(*open)?.kind(), K::Token(token) if token.kind == SurfaceTokenKind::ReservedSymbol && token.text.as_ref() == "(")
                        || !matches!(node(*close)?.kind(), K::Token(token) if token.kind == SurfaceTokenKind::ReservedSymbol && token.text.as_ref() == ")")
                    {
                        return Err(invalid());
                    }
                    operand = *child;
                }
                operand_sites.push(operand);
            }
        }
        if enumerations.len() != usize::from(witness_enumeration)
            || choices.len() != usize::from(witness_choice)
        {
            return Err(invalid());
        }
        operand_sites.sort_by_key(|id| range(*id).map(|range| range.start).unwrap_or(usize::MAX));
        let mut operands = Vec::new();
        for operand in operand_sites {
            let [term] = node(operand)?.children() else {
                return Err(invalid());
            };
            let [token] = node(*term)?.children() else {
                return Err(invalid());
            };
            if node(operand)?.kind() != &K::TermExpression
                || node(*term)?.kind() != &K::TermReference
                || !matches!(node(*token)?.kind(), K::Token(token)
                    if token.kind == SurfaceTokenKind::Identifier && token.text.as_ref() == declaration.spelling())
            {
                return Err(invalid());
            }
            operands.push((*term, *token));
        }
        if operands.len() != scope.references().len() {
            return Err(invalid());
        }
        let mut seen = BTreeSet::new();
        for (ordinal, ((term, token), actual)) in
            operands.into_iter().zip(scope.references()).enumerate()
        {
            if !seen.insert(term)
                || source.resolved_node_for(actual.node()) != Some(term)
                || actual.range() != range(token)?
                || actual.ordinal() != ordinal
                || actual.kind() != mizar_resolve::names::SourceVariableReferenceKind::Term
                || actual.binding() != declaration.id()
                || actual.spelling() != declaration.spelling()
            {
                return Err(invalid());
            }
        }
        let mut proofs = source
            .arena()
            .iter()
            .filter(|(_, node)| node.kind() == &K::ProofBlock)
            .collect::<Vec<_>>();
        proofs.sort_by_key(|(_, node)| match node.origin().anchor() {
            SourceAnchor::Range(range) => range.start,
            _ => usize::MAX,
        });
        if !matches!(proofs.len(), 1..=3) || (!takes.is_empty() && proofs.len() != 1) {
            return Err(invalid());
        }
        let mut contexts = original.contexts().clone();
        let mut context_scopes = BTreeMap::from([(root_scope.clone(), BindingContextId::new(0))]);
        let mut outer_scope = None;
        for (index, (resolved, proof)) in proofs.into_iter().enumerate() {
            let SourceAnchor::Range(source_range) = proof.origin().anchor() else {
                return Err(invalid());
            };
            let (surface, local) = scopes
                .iter()
                .find(|(node, _)| source.resolved_node_for(**node) == Some(resolved))
                .ok_or_else(invalid)?;
            let parent = parents.get(surface).ok_or_else(invalid)?;
            let parent_scope = scopes.get(parent).ok_or_else(invalid)?;
            let parent_context = *context_scopes.get(parent_scope).ok_or_else(invalid)?;
            let parent_node = source
                .arena()
                .node(source.resolved_node_for(*parent).ok_or_else(invalid)?)
                .ok_or_else(invalid)?;
            if local == parent_scope
                || context_scopes.contains_key(local)
                || if index == 0 {
                    parent_scope != root_scope
                } else {
                    outer_scope.as_ref() != Some(parent_scope)
                }
                || parent_node.kind()
                    != match index {
                        0 => &K::TheoremItem,
                        1 => &K::CompactStatement,
                        _ => &K::ConclusionStatement,
                    }
            {
                return Err(invalid());
            }
            let id = contexts.insert(BindingContextDraft {
                owner: BindingContextOwner::SourceStatement {
                    source_range: *source_range,
                },
                parent: Some(parent_context),
                layer: BindingContextLayer::Proof,
                lexical_scope: Some(local.clone()),
                bindings: Vec::new(),
                visible_bindings: contexts
                    .get(parent_context)
                    .ok_or_else(invalid)?
                    .visible_bindings
                    .clone(),
                recovery: BindingContextRecovery::Normal,
            });
            if index == 0 {
                outer_scope = Some(local.clone());
            }
            context_scopes.insert(local.clone(), id);
        }
        if scopes
            .values()
            .any(|local| !context_scopes.contains_key(local))
        {
            return Err(invalid());
        }
        BindingEnv::try_new(BindingEnvParts {
            source_id: original.source_id(),
            module_id: original.module_id().clone(),
            contexts,
            bindings: original.bindings().clone(),
            diagnostics: original.diagnostics().clone(),
        })
        .map_err(|error| error.to_string())
    }

    /// Acquires immutable, untyped source pattern names without captured variable identities.
    pub fn source_pattern_binding_env(
        source: &SurfaceResolvedArena,
        symbols: &SymbolEnv,
    ) -> Result<BindingEnv, String> {
        use mizar_resolve::names::SourceFunctionBinderPosition;
        let invalid = || "algorithms.bindings.unsupported_pattern_intake".to_owned();
        let candidates =
            mizar_resolve::symbols::source_function_binder_candidates(source, symbols)?;
        let mut names_by_branch = BTreeMap::new();
        for candidate in &candidates {
            let SourceFunctionBinderPosition::Pattern { branch, names, .. } = candidate.position()
            else {
                return Err(invalid());
            };
            names_by_branch.insert(
                source.resolved_node_for(*branch).ok_or_else(invalid)?,
                names,
            );
        }
        let mut parents = BTreeMap::new();
        let mut cases = BTreeMap::new();
        for (id, node) in source.arena().iter() {
            for child in node.children() {
                if !(node.kind() == &K::Root
                    && source
                        .arena()
                        .node(*child)
                        .is_some_and(|node| matches!(node.kind(), K::Token(_))))
                    && parents.insert(*child, id).is_some()
                {
                    return Err(invalid());
                }
            }
            if node.kind() == &K::MatchCase {
                let branch = *node.children().get(3).ok_or_else(invalid)?;
                if source
                    .arena()
                    .node(branch)
                    .is_none_or(|node| node.kind() != &K::AlgorithmStatementList)
                {
                    return Err(invalid());
                }
                cases.insert(branch, id);
            }
        }
        let range = |id| match source
            .arena()
            .node(id)
            .ok_or_else(invalid)?
            .origin()
            .anchor()
        {
            SourceAnchor::Range(range) => Ok(*range),
            _ => Err(invalid()),
        };
        let mut branches = Vec::new();
        for (branch, case) in &cases {
            let mut path = vec![u32::try_from(branch.index()).map_err(|_| invalid())?];
            let mut current = *case;
            while let Some(parent) = parents.get(&current) {
                if cases.contains_key(parent) {
                    path.push(u32::try_from(parent.index()).map_err(|_| invalid())?);
                }
                current = *parent;
            }
            path.reverse();
            branches.push((LocalTermScope::new(path), *branch, *case));
        }
        branches.sort_by(|left, right| {
            (left.0.path().len(), left.0.path()).cmp(&(right.0.path().len(), right.0.path()))
        });
        let mut contexts = BindingContextTable::new();
        let root = contexts.insert(BindingContextDraft {
            owner: BindingContextOwner::Module,
            parent: None,
            layer: BindingContextLayer::Module,
            lexical_scope: Some(LocalTermScope::default()),
            bindings: Vec::new(),
            visible_bindings: Vec::new(),
            recovery: BindingContextRecovery::Normal,
        });
        let mut ids = BTreeMap::from([(LocalTermScope::default(), root)]);
        let mut bindings = BindingTable::new();
        for (local, branch, case) in branches {
            let parent_scope = LocalTermScope::new(local.path()[..local.path().len() - 1].to_vec());
            let parent = *ids.get(&parent_scope).ok_or_else(invalid)?;
            let owner = BindingContextId::new(contexts.len());
            let mut visible = contexts
                .get(parent)
                .ok_or_else(invalid)?
                .visible_bindings
                .clone();
            let mut own = Vec::new();
            let mut spellings = BTreeSet::new();
            for name in names_by_branch
                .get(&branch)
                .into_iter()
                .flat_map(|names| names.iter())
            {
                let id = source.resolved_node_for(*name).ok_or_else(invalid)?;
                let K::Token(token) = source.arena().node(id).ok_or_else(invalid)?.kind() else {
                    return Err(invalid());
                };
                if !spellings.insert(token.text.as_ref()) {
                    continue;
                }
                let declaration_range = range(id)?;
                let ordinal = declaration_range.start;
                own.push(bindings.insert(BindingDraft {
                    spelling: token.text.to_string(),
                    kind: BindingKind::PatternName,
                    identity: BinderIdentity::ResolverLocal {
                        scope: local.clone(),
                        ordinal,
                        declaration_range,
                    },
                    owner_context: owner,
                    declaration_range,
                    visible_after_ordinal: ordinal,
                    type_site: BindingTypeSite::Missing,
                    status: BindingStatus::Active,
                    captured: CapturedFreeVariables::default(),
                    diagnostics: Vec::new(),
                    recovery: BindingRecoveryState::Normal,
                }));
            }
            visible.extend(&own);
            let inserted = contexts.insert(BindingContextDraft {
                owner: BindingContextOwner::SourceStatement {
                    source_range: range(case)?,
                },
                parent: Some(parent),
                layer: BindingContextLayer::Block,
                lexical_scope: Some(local.clone()),
                bindings: own,
                visible_bindings: visible,
                recovery: BindingContextRecovery::Normal,
            });
            ids.insert(local, inserted);
        }
        BindingEnv::try_new(BindingEnvParts {
            source_id: source.source_id(),
            module_id: source.module().clone(),
            contexts,
            bindings,
            diagnostics: BindingDiagnosticTable::new(),
        })
        .map_err(|error| error.to_string())
    }

    /// Retains real theorem lexical contexts without changing existing inference handoffs.
    pub fn source_theorem_binding_env(
        source: &SurfaceResolvedArena,
        symbols: &SymbolEnv,
        scope: &ResolvedVariableScope,
    ) -> Result<BindingEnv, String> {
        let invalid = || "theorems.bindings.invalid_lexical_association".to_owned();
        if scope.function_binders().iter().any(|candidate| {
            !matches!(
                candidate.position(),
                mizar_resolve::names::SourceFunctionBinderPosition::Mathematical
            )
        }) {
            return Err(invalid());
        }
        let function_metadata = !scope.function_binders().is_empty();
        let comprehension_metadata = !function_metadata
            && scope
                .bindings()
                .iter()
                .any(|binding| binding.kind() == SourceVariableBindingKind::ComprehensionGenerator);
        let lexical_metadata = function_metadata || comprehension_metadata;
        let (original, default_types, (scopes, parents)) = if lexical_metadata {
            let maps = mizar_resolve::symbols::source_proof_scope_maps(source, symbols, scope)?;
            if comprehension_metadata {
                let node = |id| source.arena().node(id).ok_or_else(invalid);
                let parts = |id, kind: &K| {
                    let actual = node(id)?;
                    (actual.kind() == kind)
                        .then_some(actual.children())
                        .ok_or_else(invalid)
                };
                let only = |id, kind: &K| {
                    let [child] = parts(id, kind)? else {
                        return Err(invalid());
                    };
                    Ok(*child)
                };
                let identifier = |id| match node(id)?.kind() {
                    K::Token(token) if token.kind == SurfaceTokenKind::Identifier => {
                        Ok(token.text.as_ref())
                    }
                    _ => Err(invalid()),
                };
                let definitions = source
                    .arena()
                    .iter()
                    .filter(|(_, node)| node.kind() == &K::DefinitionBlockItem)
                    .map(|(id, _)| id)
                    .collect::<Vec<_>>();
                if !definitions.is_empty() {
                    let [block] = definitions.as_slice() else {
                        return Err(invalid());
                    };
                    let items = source
                        .arena()
                        .iter()
                        .find(|(_, node)| node.kind() == &K::ItemList)
                        .ok_or_else(invalid)?
                        .1
                        .children();
                    if items.first() != Some(block)
                        || items.len() < 2
                        || items[1..].iter().any(|id| {
                            !matches!(
                                node(*id).map(|node| node.kind()),
                                Ok(K::TheoremItem | K::LemmaItem)
                            )
                        })
                    {
                        return Err(invalid());
                    }
                    let [_, parameter, definition, _, _] = parts(*block, &K::DefinitionBlockItem)?
                    else {
                        return Err(invalid());
                    };
                    let [_, segment, _] = parts(*parameter, &K::DefinitionParameter)? else {
                        return Err(invalid());
                    };
                    let [first, _, second, _, ty] = parts(*segment, &K::QualifiedVariableSegment)?
                    else {
                        return Err(invalid());
                    };
                    let formals = [identifier(*first)?, identifier(*second)?];
                    let head = only(only(*ty, &K::TypeExpression)?, &K::TypeHead)?;
                    if formals[0] == formals[1]
                        || !matches!(node(head)?.kind(), K::Token(token) if token.kind == SurfaceTokenKind::ReservedWord && matches!(token.text.as_ref(), "set" | "object"))
                    {
                        return Err(invalid());
                    }
                    let [_, label, _, pattern, _, body, _] =
                        parts(*definition, &K::PredicateDefinition)?
                    else {
                        return Err(invalid());
                    };
                    identifier(*label)?;
                    let [left, head, right] = parts(*pattern, &K::PredicatePattern)? else {
                        return Err(invalid());
                    };
                    identifier(*head)?;
                    if [identifier(*left)?, identifier(*right)?] != formals {
                        return Err(invalid());
                    }
                    let equality = only(only(*body, &K::FormulaDefiniens)?, &K::FormulaExpression)?;
                    let [left, equals, right] = parts(equality, &K::BuiltinPredicateApplication)?
                    else {
                        return Err(invalid());
                    };
                    if !matches!(node(*equals)?.kind(), K::Token(token) if token.kind == SurfaceTokenKind::ReservedSymbol && token.text.as_ref() == "=")
                    {
                        return Err(invalid());
                    }
                    for (operand, formal) in [left, right].into_iter().zip(formals) {
                        let reference = only(*operand, &K::TermExpression)?;
                        if identifier(only(reference, &K::TermReference)?)? != formal {
                            return Err(invalid());
                        }
                    }
                }
            }
            let mut reserves = BTreeSet::new();
            if scope.bindings().iter().any(|binding| match binding.kind() {
                SourceVariableBindingKind::Reserve => {
                    comprehension_metadata || !reserves.insert(binding.spelling())
                }
                SourceVariableBindingKind::Quantifier | SourceVariableBindingKind::Let => {
                    comprehension_metadata && binding.declared_type().is_none()
                }
                SourceVariableBindingKind::FunctionBinder => !function_metadata,
                SourceVariableBindingKind::ComprehensionGenerator => !comprehension_metadata,
                _ => true,
            }) || source.arena().iter().any(|(_, node)| {
                node.kind() == &K::Witness
                    && (comprehension_metadata
                        || node.children().iter().any(|child| {
                            matches!(source.arena().node(*child).map(|node| node.kind()),
                                Some(K::Token(token)) if token.kind == SurfaceTokenKind::Identifier)
                        }))
            }) {
                return Err(invalid());
            }
            (project_binding_env(scope).0, BTreeMap::new(), maps)
        } else {
            let (original, _, _) =
                TermFormulaChecker::check_source_theorem_equalities(source, symbols, scope)?;
            let default_types = source_theorem_implicit_type_sites(source, scope)?;
            if default_types.is_empty()
                && scope
                    .bindings()
                    .iter()
                    .any(|binding| binding.kind() == SourceVariableBindingKind::Reserve)
            {
                return Err("theorems.equality.unsupported_source_types".to_owned());
            }
            let maps = mizar_resolve::symbols::source_proof_scope_maps(source, symbols, scope)?;
            (original, default_types, maps)
        };
        let root_scope = scopes
            .iter()
            .find(|(node, _)| source.resolved_node_for(**node) == Some(source.arena().root()))
            .map(|(_, local)| local)
            .ok_or_else(invalid)?;
        let mut boundaries = BTreeMap::from([(
            root_scope.clone(),
            (
                BindingContextOwner::Module,
                BindingContextLayer::Module,
                None,
            ),
        )]);
        let mut function_heads = BTreeSet::new();
        for (node, local) in &scopes {
            let Some(parent) = parents.get(node) else {
                continue;
            };
            let parent_scope = scopes.get(parent).ok_or_else(invalid)?;
            if local == parent_scope {
                continue;
            }
            let resolved = source.resolved_node_for(*node).ok_or_else(invalid)?;
            let actual = source.arena().node(resolved).ok_or_else(invalid)?;
            let SourceAnchor::Range(source_range) = actual.origin().anchor() else {
                return Err(invalid());
            };
            let (owner, layer) = match actual.kind() {
                K::QuantifiedFormula(_) => (
                    BindingContextOwner::SourceFormula {
                        source_range: *source_range,
                    },
                    BindingContextLayer::Expression,
                ),
                K::ProofBlock => (
                    BindingContextOwner::SourceStatement {
                        source_range: *source_range,
                    },
                    BindingContextLayer::Proof,
                ),
                K::DefinitionBlockItem if comprehension_metadata => (
                    BindingContextOwner::SourceStatement {
                        source_range: *source_range,
                    },
                    BindingContextLayer::Declaration,
                ),
                K::SetComprehension if comprehension_metadata => (
                    BindingContextOwner::SourceComprehension {
                        source_range: *source_range,
                    },
                    BindingContextLayer::Expression,
                ),
                K::TermExpression if function_metadata => {
                    let candidate = scope
                        .function_binders()
                        .iter()
                        .find(|candidate| candidate.body() == *node)
                        .ok_or_else(invalid)?;
                    if candidate.node() != *parent || candidate.incoming_scope() != parent_scope {
                        return Err(invalid());
                    }
                    let binder = source
                        .arena()
                        .node(
                            source
                                .resolved_node_for(candidate.node())
                                .ok_or_else(invalid)?,
                        )
                        .ok_or_else(invalid)?;
                    let declarations = scope
                        .bindings()
                        .iter()
                        .filter(|binding| {
                            binding.kind() == SourceVariableBindingKind::FunctionBinder
                                && binding.scope() == local
                        })
                        .collect::<Vec<_>>();
                    if candidate
                        .heads()
                        .iter()
                        .copied()
                        .ne(declarations.iter().map(|binding| binding.node()))
                    {
                        return Err(invalid());
                    }
                    for declaration in declarations {
                        let (outer, type_node) =
                            declaration.function_binder_source().ok_or_else(invalid)?;
                        scope.bindings().get(outer.index()).ok_or_else(invalid)?;
                        let physical_type = source
                            .arena()
                            .node(source.resolved_node_for(type_node).ok_or_else(invalid)?)
                            .ok_or_else(invalid)?;
                        if physical_type.kind() != &K::TypeExpression {
                            return Err(invalid());
                        }
                        function_heads.insert(declaration.node());
                    }
                    let SourceAnchor::Range(source_range) = binder.origin().anchor() else {
                        return Err(invalid());
                    };
                    (
                        BindingContextOwner::SourceFunctionBinder {
                            source_range: *source_range,
                        },
                        BindingContextLayer::Expression,
                    )
                }
                _ => return Err(invalid()),
            };
            if boundaries
                .insert(local.clone(), (owner, layer, Some(parent_scope.clone())))
                .is_some()
            {
                return Err(invalid());
            }
        }
        let mut ordered = boundaries.keys().cloned().collect::<Vec<_>>();
        ordered.sort_by(|left, right| {
            (left.path().len(), left.path()).cmp(&(right.path().len(), right.path()))
        });
        let ids = ordered
            .iter()
            .enumerate()
            .map(|(index, local)| (local.clone(), BindingContextId::new(index)))
            .collect::<BTreeMap<_, _>>();
        let mut bindings = BindingTable::new();
        for (id, entry) in original.bindings().iter() {
            let declaration = scope.bindings().get(id.index()).ok_or_else(invalid)?;
            let local = declaration.scope();
            if entry.declaration_range != declaration.range()
                || entry.visible_after_ordinal != declaration.ordinal()
            {
                return Err(invalid());
            }
            if !matches!(&entry.identity, BinderIdentity::ResolverLocal { scope, ordinal, declaration_range } if scope == local && *ordinal == declaration.ordinal() && *declaration_range == declaration.range())
                && !matches!(&entry.identity, BinderIdentity::ReservedVariable { spelling, declaration_range } if declaration.kind() == SourceVariableBindingKind::Reserve && spelling == declaration.spelling() && *declaration_range == declaration.range())
            {
                return Err(invalid());
            }
            if if declaration.kind() == SourceVariableBindingKind::FunctionBinder {
                !function_heads.contains(&declaration.node())
                    || scopes.get(&declaration.node())
                        != boundaries
                            .get(local)
                            .and_then(|(_, _, parent)| parent.as_ref())
            } else {
                scopes.get(&declaration.node()) != Some(local)
            } {
                return Err(invalid());
            }
            let owner_context = *ids.get(local).ok_or_else(invalid)?;
            let inserted = bindings.insert(BindingDraft {
                spelling: entry.spelling.clone(),
                kind: entry.kind,
                identity: entry.identity.clone(),
                owner_context,
                declaration_range: entry.declaration_range,
                visible_after_ordinal: entry.visible_after_ordinal,
                type_site: if let Some(ty) = default_types.get(
                    &source
                        .resolved_node_for(declaration.node())
                        .ok_or_else(invalid)?,
                ) {
                    let SourceAnchor::Range(range) = source
                        .arena()
                        .node(*ty)
                        .ok_or_else(invalid)?
                        .origin()
                        .anchor()
                    else {
                        return Err(invalid());
                    };
                    BindingTypeSite::Source(*range)
                } else {
                    entry.type_site.clone()
                },
                status: entry.status,
                captured: entry.captured.clone(),
                diagnostics: entry.diagnostics.clone(),
                recovery: entry.recovery,
            });
            if inserted != id {
                return Err(invalid());
            }
        }
        let mut contexts = BindingContextTable::new();
        for local in ordered {
            let id = *ids.get(&local).ok_or_else(invalid)?;
            let (owner, layer, parent_scope) = boundaries.remove(&local).ok_or_else(invalid)?;
            let parent = parent_scope
                .as_ref()
                .map(|local| ids.get(local).copied().ok_or_else(invalid))
                .transpose()?;
            let own = bindings
                .iter()
                .filter_map(|(binding, entry)| (entry.owner_context == id).then_some(binding))
                .collect::<Vec<_>>();
            let mut visible = own.clone();
            if let Some(parent) = parent {
                visible
                    .extend_from_slice(&contexts.get(parent).ok_or_else(invalid)?.visible_bindings);
            }
            contexts.insert(BindingContextDraft {
                owner,
                parent,
                layer,
                lexical_scope: parent.map(|_| local),
                bindings: own,
                visible_bindings: visible,
                recovery: BindingContextRecovery::Normal,
            });
        }
        BindingEnv::try_new(BindingEnvParts {
            source_id: original.source_id(),
            module_id: original.module_id().clone(),
            contexts,
            bindings,
            diagnostics: original.diagnostics().clone(),
        })
        .map_err(|error| error.to_string())
    }

    /// Projects an authenticated resolver scope into the checker binding
    /// environment used by term/formula inference.
    #[must_use]
    pub fn occurrence_binding_env(scope: &ResolvedVariableScope) -> BindingEnv {
        project_binding_env(scope).0
    }

    /// Checks the bounded Step 5C.8 formula/statement transport.
    ///
    /// The handoffs remain the source of identity and ordering.  This method
    /// only projects their existing rows into the ordinary term/formula
    /// checker and validates the small connective/quantifier slice selected by
    /// the activation map.
    pub fn check_formula_statements(
        typed: &crate::typed_ast::TypedAst,
        scope: &ResolvedVariableScope,
        symbols: &SymbolEnv,
        labels: &mizar_resolve::labels::ProofLabelSourceCollection,
        resolved_labels: &mizar_resolve::labels::LabelResolutionResult,
    ) -> Result<(), String> {
        Self::check_formula_statements_mode(
            typed,
            scope,
            symbols,
            labels,
            resolved_labels,
            false,
            None,
        )
    }

    fn check_formula_statements_mode(
        typed: &crate::typed_ast::TypedAst,
        scope: &ResolvedVariableScope,
        symbols: &SymbolEnv,
        labels: &mizar_resolve::labels::ProofLabelSourceCollection,
        resolved_labels: &mizar_resolve::labels::LabelResolutionResult,
        proof_organization: bool,
        binding_env: Option<&BindingEnv>,
    ) -> Result<(), String> {
        let invalid = || "formulas.typed_ast_invalid".to_owned();
        if typed.source_id() != scope.source_id()
            || typed.module_id() != scope.module_id()
            || symbols.module_id() != scope.module_id()
            || !typed.diagnostics().is_empty()
            || typed
                .nodes()
                .iter()
                .any(|(_, node)| node.recovery != NodeRecoveryState::Normal)
        {
            return Err(invalid());
        }
        let binding_env = binding_env
            .cloned()
            .unwrap_or_else(|| Self::occurrence_binding_env(scope));
        let primary = typed.source_term().ok_or_else(invalid)?;
        let atomic = typed.source_atomic_formula().ok_or_else(invalid)?;
        if primary.source_id() != typed.source_id()
            || primary.module_id() != typed.module_id()
            || atomic.source_id() != typed.source_id()
            || atomic.module_id() != typed.module_id()
        {
            return Err(invalid());
        }
        if primary.terms().len() != scope.references().len()
            || primary.references().len() != scope.references().len()
        {
            return Err(invalid());
        }
        for (id, term) in primary.terms().iter() {
            let Some(reference) = primary
                .references()
                .iter()
                .find(|(_, reference)| reference.term() == id)
                .map(|(_, reference)| reference)
            else {
                return Err(invalid());
            };
            let Some(source_reference) = scope.references().iter().find(|source_reference| {
                source_reference.node().index() == term.site().node().index()
            }) else {
                return Err(invalid());
            };
            if reference.binding().index() != source_reference.binding().index()
                || reference.lexical_scope() != Some(source_reference.scope())
                || reference.use_ordinal() != source_reference.ordinal()
                || term.source_range() != source_reference.range()
                || term.spelling() != source_reference.spelling()
            {
                return Err(invalid());
            }
        }
        if !proof_organization {
            step5c8_statement_shape(typed, scope, primary, atomic, labels, resolved_labels)?;
        }

        let mut terms = Vec::new();
        for (id, term) in primary.terms().iter() {
            if term.recovery() != crate::source_term::SourcePrimaryTermRecovery::Normal
                || term.kind() != crate::source_term::SourcePrimaryTermKind::VariableReference
            {
                return Err(invalid());
            }
            let reference = primary
                .references()
                .iter()
                .find(|(_, reference)| reference.term() == id)
                .map(|(_, reference)| reference.binding())
                .ok_or_else(invalid)?;
            let binding = scope
                .bindings()
                .get(reference.index())
                .ok_or_else(invalid)?;
            if binding
                .declared_type()
                .is_none_or(|ty| !ty.attributes().is_empty())
            {
                return Err(invalid());
            }
            let mut input = TermInput::new(
                term.site().clone(),
                term.context(),
                term.source_range(),
                TermKind::Variable,
            )
            .with_reference(TermReference::Binding(reference));
            let radix = binding.declared_type().map(|ty| ty.radix());
            let head = match radix {
                Some(SourceVariableTypeRadix::Set) => TypeHeadInput::BuiltinSet,
                Some(SourceVariableTypeRadix::Object) => TypeHeadInput::BuiltinObject,
                None => return Err(invalid()),
                Some(_) => return Err(invalid()),
            };
            input = input.with_result_type(TypeExpressionInput::new(
                term.site().clone(),
                term.source_range(),
                term.spelling(),
                head,
            ));
            terms.push(input);
        }
        let set_terms = if proof_organization {
            match typed.source_set_term() {
                Some(sets)
                    if sets.source_id() == typed.source_id()
                        && sets.module_id() == typed.module_id() =>
                {
                    for (_, set) in sets.terms().iter() {
                        if set.recovery() != crate::source_set_term::SourceSetTermRecovery::Normal
                            || set.kind() != crate::source_set_term::SourceSetTermKind::Enumeration
                        {
                            return Err(invalid());
                        }
                        terms.push(
                            TermInput::new(
                                set.site().clone(),
                                set.context(),
                                set.source_range(),
                                TermKind::SetEnumeration,
                            )
                            .with_result_type(
                                TypeExpressionInput::new(
                                    set.site().clone(),
                                    set.source_range(),
                                    set.spelling(),
                                    TypeHeadInput::BuiltinSet,
                                ),
                            ),
                        );
                    }
                    Some(sets)
                }
                Some(_) => return Err(invalid()),
                None => None,
            }
        } else {
            None
        };
        let mut formulas = Vec::new();
        for (id, formula) in atomic.formulas().iter() {
            if formula.recovery()
                != crate::source_atomic_formula::SourceAtomicFormulaRecovery::Normal
            {
                return Err(invalid());
            }
            let kind = match formula.kind() {
                crate::source_atomic_formula::SourceAtomicFormulaKind::Equality => {
                    FormulaKind::Equality
                }
                crate::source_atomic_formula::SourceAtomicFormulaKind::Membership => {
                    FormulaKind::Membership
                }
                crate::source_atomic_formula::SourceAtomicFormulaKind::TypeAssertion => {
                    FormulaKind::TypeAssertion
                }
                _ => return Err(invalid()),
            };
            let edges = atomic
                .edges()
                .iter()
                .filter(|(_, edge)| edge.formula() == id)
                .collect::<Vec<_>>();
            let mut input = FormulaInput::new(
                formula.site().clone(),
                formula.context(),
                formula.source_range(),
                kind,
            );
            let mut formula_terms = Vec::new();
            for (_, edge) in edges {
                match edge.target() {
                    crate::source_atomic_formula::SourceAtomicTermTarget::Primary(term) => {
                        let Some(term) = primary.terms().get(term) else {
                            return Err(invalid());
                        };
                        formula_terms.push(term.site().clone());
                    }
                    crate::source_atomic_formula::SourceAtomicTermTarget::SetTerm(term)
                        if let Some(sets) = set_terms =>
                    {
                        let Some(term) = sets.terms().get(term) else {
                            return Err(invalid());
                        };
                        formula_terms.push(term.site().clone());
                    }
                    _ => return Err(invalid()),
                }
            }
            input = input.with_terms(formula_terms);
            if matches!(kind, FormulaKind::TypeAssertion) {
                let Some((_, type_site)) = atomic
                    .type_sites()
                    .iter()
                    .find(|(_, site)| site.formula() == id)
                else {
                    return Err(invalid());
                };
                let head = match type_site.head() {
                    crate::source_atomic_formula::SourceAssertionTypeHead::BuiltinSet => {
                        TypeHeadInput::BuiltinSet
                    }
                    crate::source_atomic_formula::SourceAssertionTypeHead::BuiltinObject => {
                        TypeHeadInput::BuiltinObject
                    }
                };
                input = input.with_asserted_type(TypeExpressionInput::new(
                    type_site.site().clone(),
                    type_site.source_range(),
                    type_site.spelling(),
                    head,
                ));
            }
            formulas.push(input);
        }
        let output = TermFormulaChecker::default().infer(symbols, &binding_env, terms, formulas);
        if output.diagnostics().iter().any(|(_, diagnostic)| {
            diagnostic.severity == TypeDiagnosticSeverity::Error
                || diagnostic.recovery == DiagnosticRecoveryState::Degraded
        }) || output
            .terms()
            .iter()
            .any(|(_, term)| term.status != TermStatus::Inferred)
            || output
                .formulas()
                .iter()
                .any(|(_, formula)| formula.status != FormulaStatus::Checked)
        {
            return Err(invalid());
        }
        step5c8_atomic_restrictions(atomic, primary, scope, set_terms)
    }

    /// Checks the bounded Step 5C.9 organization slice after ordinary atom
    /// typing has succeeded.  The resolver and label collector remain the
    /// owners of binding/citation identity; this method only consumes their
    /// sealed receipts and evaluates the selected organization obligations.
    pub fn check_proof_organization(
        typed: &crate::typed_ast::TypedAst,
        scope: &ResolvedVariableScope,
        symbols: &SymbolEnv,
        labels: &mizar_resolve::labels::ProofLabelSourceCollection,
        resolved_labels: &mizar_resolve::labels::LabelResolutionResult,
    ) -> Result<bool, String> {
        Self::check_formula_statements_mode(
            typed,
            scope,
            symbols,
            labels,
            resolved_labels,
            true,
            None,
        )?;
        if resolved_labels.has_unresolved() || !resolved_labels.diagnostics().is_empty() {
            return Err("formulas.label_provenance_invalid".to_owned());
        }
        for reference in labels.references() {
            let Some(entry) = resolved_labels.ids().iter().find_map(|id| {
                resolved_labels.table().get(*id).filter(|entry| {
                    entry.site() == reference.site() && entry.origin() == reference.origin()
                })
            }) else {
                return Err("formulas.label_provenance_invalid".to_owned());
            };
            if !matches!(
                entry.resolution(),
                mizar_resolve::resolved_ast::LabelResolution::Resolved(_)
            ) {
                return Err("formulas.label_provenance_invalid".to_owned());
            }
        }
        step5c9_organization(
            typed,
            scope,
            typed
                .source_term()
                .ok_or_else(|| "formulas.typed_ast_invalid".to_owned())?,
            typed
                .source_atomic_formula()
                .ok_or_else(|| "formulas.typed_ast_invalid".to_owned())?,
            labels,
            resolved_labels,
        )
    }

    /// Checks one authenticated source-variable scope.
    #[must_use]
    pub fn check(input: SourceVariableSemanticsInput<'_>) -> SourceVariableSemanticsOutput {
        let scope = input.scope;
        let source_id = scope.source_id();
        let module_id = scope.module_id().clone();

        // Build the checker projection once, even though semantic identity is
        // represented by resolver ids in the public result.  The projection
        // authenticates the same spelling/scope/range/ordinal data through the
        // existing BindingEnv invariants without changing binding_env.rs.
        // `ResolvedVariableScope` has private fields and is only constructed
        // by the resolver after source/module/range/shape validation.  The
        // projection therefore preserves BindingEnv invariants by
        // construction; a failure here is an internal contract violation, not
        // a source semantic error and must not be mapped to a frozen key.
        let (_, binding_projection) = project_binding_env(scope);

        // Only declarations whose type is already semantically available at
        // the start of the source transaction are installed here.  Local
        // statements publish let/set/reconsider/definition types below, in
        // source order, so a later declaration cannot affect an earlier
        // statement after the first diagnostic.
        let mut binding_types = scope
            .bindings()
            .iter()
            .filter(|binding| {
                binding_projection.contains_key(&binding.id())
                    && matches!(
                        binding.kind(),
                        SourceVariableBindingKind::Reserve
                            | SourceVariableBindingKind::Quantifier
                            | SourceVariableBindingKind::InlineParameter
                    )
            })
            .filter_map(|binding| {
                binding
                    .declared_type()
                    .cloned()
                    .map(|ty| (binding.id(), ty))
            })
            .collect::<BTreeMap<_, _>>();
        let mut assumptions = Vec::new();
        let mut thesis = scope.thesis().cloned();
        let mut diagnostics = Vec::new();
        let mut seen_let_names = BTreeSet::new();
        let mut functor_definitions = BTreeMap::new();
        let mut predicate_definitions = BTreeMap::new();
        let mut local_aliases = BTreeMap::new();

        for statement in scope.statements() {
            if !diagnostics.is_empty() {
                break;
            }
            match statement {
                SourceVariableStatement::Let {
                    binding, condition, ..
                } => {
                    let Some(declaration) = scope_binding(scope, *binding) else {
                        continue;
                    };
                    let local_name = (
                        declaration.scope().clone(),
                        declaration.spelling().to_owned(),
                    );
                    if !seen_let_names.insert(local_name) {
                        diagnostics.push(variable_diagnostic(
                            statement_range(scope, statement),
                            "variables.let.duplicate_generalization",
                        ));
                        break;
                    }
                    if let Some(condition) = condition {
                        assumptions.push((**condition).clone());
                    }
                    if let Some(ty) = source_binding_type(scope, declaration) {
                        binding_types.insert(*binding, ty.clone());
                    }
                    if let Some(body) = thesis.as_ref().and_then(|current| match current {
                        // The theorem-level binder and its proof-local `let`
                        // have distinct resolver ids. Their correspondence is
                        // the authenticated, source-ordered proof-skeleton
                        // edge rather than a display-name lookup.
                        SourceVariableFormula::ForAll { body, .. } => Some((**body).clone()),
                        _ => None,
                    }) {
                        thesis = Some(body);
                    }
                }
                SourceVariableStatement::Set { binding, value, .. } => {
                    if let Some(ty) =
                        source_term_type(value, scope, &binding_types, &functor_definitions)
                    {
                        binding_types.insert(*binding, ty);
                    }
                    if let Some(alias) =
                        reduce_source_term(value, scope, &functor_definitions, &local_aliases)
                    {
                        local_aliases.insert(*binding, alias);
                    }
                }
                SourceVariableStatement::Reconsider {
                    binding,
                    value,
                    target,
                    justified,
                    ..
                } => {
                    let from_type =
                        source_term_type(value, scope, &binding_types, &functor_definitions);
                    if !*justified
                        && (from_type
                            .as_ref()
                            .is_none_or(|from| !source_type_can_widen(from, target))
                            && !source_type_fact_discharges(
                                &assumptions,
                                Some(value.as_ref()),
                                target,
                                scope,
                                &functor_definitions,
                                &local_aliases,
                            ))
                    {
                        diagnostics.push(variable_diagnostic(
                            statement_range(scope, statement),
                            "variables.reconsider.unjustified_narrowing",
                        ));
                        break;
                    }
                    binding_types.insert(*binding, target.clone());
                    if let Some(alias) =
                        reduce_source_term(value, scope, &functor_definitions, &local_aliases)
                    {
                        local_aliases.insert(*binding, alias);
                    }
                }
                SourceVariableStatement::DefineFunctor {
                    binding,
                    formals,
                    result,
                    body,
                    ..
                } => {
                    if let Some(definition) =
                        inline_functor_definition(scope, *binding, formals, result, body)
                    {
                        functor_definitions.insert(*binding, definition);
                    }
                    binding_types.insert(*binding, result.clone());
                }
                SourceVariableStatement::DefinePredicate {
                    binding,
                    formals,
                    body,
                    ..
                } => {
                    if let Some(definition) =
                        inline_predicate_definition(scope, *binding, formals, body)
                    {
                        predicate_definitions.insert(*binding, definition);
                    }
                }
                SourceVariableStatement::Assert {
                    formula,
                    conclusion,
                    ..
                } => {
                    // Assertions are facts for subsequent checker-local
                    // obligations.  No theorem/proof acceptance is attempted.
                    // Running the identity reducer here consumes inline
                    // predicate bodies/formals/captures even when the
                    // assertion is only an assumption.
                    let _ = formula_is_reflexive(
                        formula,
                        scope,
                        &functor_definitions,
                        &predicate_definitions,
                        &local_aliases,
                    );
                    if !*conclusion {
                        assumptions.push((**formula).clone());
                    }
                    if *conclusion
                        && thesis.as_ref().is_some_and(|current| {
                            formulas_equivalent(
                                formula,
                                current,
                                scope,
                                &functor_definitions,
                                &predicate_definitions,
                                &local_aliases,
                            )
                        })
                    {
                        // Keep the current thesis value stable; equivalence is
                        // recorded only as a local discharge, never as proof.
                    }
                }
                SourceVariableStatement::Take {
                    witness,
                    existential_binding,
                    ..
                } => {
                    let Some(body) = existential_binding
                        .as_ref()
                        .and_then(|binding| existential_body(thesis.as_ref(), *binding))
                    else {
                        diagnostics.push(variable_diagnostic(
                            statement_range(scope, statement),
                            "variables.take.non_existential_thesis",
                        ));
                        break;
                    };
                    // Resolve the witness term only through authenticated
                    // binding identities.  Unknown term payloads remain
                    // opaque and cannot mutate checker state.
                    let _ = source_term_type(witness, scope, &binding_types, &functor_definitions);
                    thesis = Some(body);
                }
                _ => {}
            }
        }

        SourceVariableSemanticsOutput {
            source_id,
            module_id,
            binding_types,
            assumptions,
            thesis,
            diagnostics,
        }
    }
}

fn step5c10_token(
    typed: &crate::typed_ast::TypedAst,
    id: Option<TypedNodeId>,
    kind: &str,
    text: &str,
) -> bool {
    id.and_then(|id| step5c8_kind(typed, id))
        .is_some_and(|actual| {
            actual == format!("Token(SurfaceToken {{ kind: {kind}, text: {text:?} }})")
        })
}

fn step5c9_organization(
    typed: &crate::typed_ast::TypedAst,
    scope: &ResolvedVariableScope,
    primary: &crate::source_term::SourcePrimaryTermHandoff,
    atomic: &crate::source_atomic_formula::SourceAtomicFormulaHandoff,
    labels: &mizar_resolve::labels::ProofLabelSourceCollection,
    resolved: &mizar_resolve::labels::LabelResolutionResult,
) -> Result<bool, String> {
    let invalid = || "formulas.typed_ast_invalid".to_owned();
    let [theorem] = typed
        .nodes()
        .iter()
        .filter_map(|(id, _)| (step5c8_kind(typed, id) == Some("TheoremItem")).then_some(id))
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| invalid())?;
    let children = step5c8_children(typed, theorem).ok_or_else(invalid)?;
    let [written, proof] = children.as_slice() else {
        return Err(invalid());
    };
    if step5c8_kind(typed, *proof) != Some("ProofBlock") {
        return Err(invalid());
    }
    let statements = step5c8_children(typed, *proof).ok_or_else(invalid)?;
    let mut thesis = step5c8_unwrap(typed, *written).ok_or_else(invalid)?;
    let mut substitutions = BTreeMap::new();
    // This is an index of checked source nodes, not another formula payload.
    let mut facts = BTreeMap::new();
    let mut predecessor = None;
    let mut cursor = 0;
    while step5c8_kind(typed, thesis) == Some("QuantifiedFormula(Universal)") {
        predecessor = None;
        let statement = *statements.get(cursor).ok_or_else(invalid)?;
        let (locals, local_guard) = step5c8_let(typed, scope, statement)?;
        if local_guard.is_some() {
            return Err(invalid());
        }
        let (guard, body) = step5c9_instantiate(
            typed,
            scope,
            thesis,
            &locals,
            &mut substitutions,
            false,
            false,
        )?;
        cursor += 1;
        if let Some(guard) = guard {
            let given = *statements.get(cursor).ok_or_else(invalid)?;
            let (proposition, condition) = step5c9_condition(typed, given).ok_or_else(invalid)?;
            let mut local = substitutions.clone();
            let antecedent = if step5c8_kind(typed, given) == Some("AssumptionStatement") {
                if !step5c10_token(
                    typed,
                    typed
                        .nodes()
                        .node(given)
                        .and_then(|node| node.children.first())
                        .copied(),
                    "ReservedWord",
                    "assume",
                ) || step5c8_children(typed, given).is_none_or(|children| children.len() != 1)
                {
                    return Err(invalid());
                }
                predecessor = Some((given, condition));
                guard
            } else {
                let witnesses = step5c9_witness_bindings(
                    typed,
                    scope,
                    given,
                    SourceVariableBindingKind::GivenWitness,
                )?;
                step5c9_instantiate(typed, scope, guard, &witnesses, &mut local, true, false)?.1
            };
            if !step5c8_formula_equal(typed, scope, primary, atomic, antecedent, condition, &local)
            {
                return Err(invalid());
            }
            facts.insert(proposition, condition);
            cursor += 1;
        }
        thesis = body;
    }
    let mut closed = false;
    let mut complete = true;
    for (index, statement) in statements.iter().copied().enumerate().skip(cursor) {
        if closed {
            return Err(invalid());
        }
        let previous = predecessor.take();
        let children = step5c8_children(typed, statement).ok_or_else(invalid)?;
        let kind = step5c8_kind(typed, statement);
        let first = typed
            .nodes()
            .node(statement)
            .and_then(|node| node.children.first())
            .copied();
        match kind {
            Some("ThenStatement" | "ConclusionStatement")
                if kind == Some("ThenStatement")
                    || step5c10_token(typed, first, "ReservedWord", "hence") =>
            {
                let (previous_statement, previous_formula) = previous.ok_or_else(invalid)?;
                if index.checked_sub(1).and_then(|index| statements.get(index))
                    != Some(&previous_statement)
                {
                    return Err(invalid());
                }
                let linked = kind == Some("ThenStatement");
                let proposition = if linked {
                    if !step5c10_token(typed, first, "ReservedWord", "then") {
                        return Err(invalid());
                    }
                    let [compact] = children.as_slice() else {
                        return Err(invalid());
                    };
                    if step5c8_kind(typed, *compact) != Some("CompactStatement") {
                        return Err(invalid());
                    }
                    let parts = step5c8_children(typed, *compact).ok_or_else(invalid)?;
                    let [proposition] = parts.as_slice() else {
                        return Err(invalid());
                    };
                    *proposition
                } else {
                    let [proposition] = children.as_slice() else {
                        return Err(invalid());
                    };
                    *proposition
                };
                if step5c8_kind(typed, proposition) != Some("Proposition") {
                    return Err(invalid());
                }
                let formula = step5c8_unwrap(typed, proposition).ok_or_else(invalid)?;
                if !step5c8_formula_equal(
                    typed,
                    scope,
                    primary,
                    atomic,
                    previous_formula,
                    formula,
                    &substitutions,
                ) || !linked
                    && !step5c8_formula_equal(
                        typed,
                        scope,
                        primary,
                        atomic,
                        thesis,
                        formula,
                        &substitutions,
                    )
                {
                    return Err(invalid());
                }
                if linked {
                    facts.insert(proposition, formula);
                    predecessor = Some((statement, formula));
                } else {
                    closed = true;
                }
            }
            Some("TakeStatement") => {
                let witnesses = step5c8_take(typed, scope, primary, statement)?;
                thesis = step5c9_instantiate(
                    typed,
                    scope,
                    thesis,
                    &witnesses,
                    &mut substitutions,
                    true,
                    true,
                )?
                .1;
            }
            Some("CompactStatement") => {
                let [proposition, proof] = children.as_slice() else {
                    return Err(invalid());
                };
                if step5c8_kind(typed, *proposition) != Some("Proposition")
                    || step5c8_kind(typed, *proof) != Some("ProofBlock")
                {
                    return Err(invalid());
                }
                let formula = step5c8_unwrap(typed, *proposition).ok_or_else(invalid)?;
                let nested = step5c8_children(typed, *proof).ok_or_else(invalid)?;
                let [take, conclusion] = nested.as_slice() else {
                    return Err(invalid());
                };
                let witnesses = step5c8_take(typed, scope, primary, *take)?;
                let mut local = substitutions.clone();
                let body =
                    step5c9_instantiate(typed, scope, formula, &witnesses, &mut local, true, true)?
                        .1;
                let citation = step5c9_citation(typed, labels, resolved, *conclusion, &facts)?;
                step5c9_conclusion(typed, scope, *conclusion, body, &local, citation)?;
                facts.insert(*proposition, formula);
            }
            Some("ConsiderStatement") => {
                let cited = step5c9_citation(typed, labels, resolved, statement, &facts)?
                    .ok_or_else(invalid)?;
                let witnesses = step5c9_witness_bindings(
                    typed,
                    scope,
                    statement,
                    SourceVariableBindingKind::ConsiderWitness,
                )?;
                let (proposition, condition) =
                    step5c9_condition(typed, statement).ok_or_else(invalid)?;
                let mut local = substitutions.clone();
                let body =
                    step5c9_instantiate(typed, scope, cited, &witnesses, &mut local, true, false)?
                        .1;
                if !step5c8_formula_equal(typed, scope, primary, atomic, body, condition, &local) {
                    return Err(invalid());
                }
                facts.insert(proposition, condition);
            }
            Some("NowStatement" | "HerebyStatement") => {
                let [conclusion] = children.as_slice() else {
                    return Err(invalid());
                };
                let citation = step5c9_citation(typed, labels, resolved, *conclusion, &facts)?;
                let formula = step5c9_conclusion(
                    typed,
                    scope,
                    *conclusion,
                    thesis,
                    &substitutions,
                    citation,
                )?;
                facts.insert(statement, formula);
                closed = step5c8_kind(typed, statement) == Some("HerebyStatement");
            }
            Some("IterativeEqualityStatement") => {
                let goal = atomic
                    .formulas()
                    .iter()
                    .find(|(_, formula)| formula.site().node() == thesis)
                    .filter(|(_, formula)| {
                        formula.kind()
                            == crate::source_atomic_formula::SourceAtomicFormulaKind::Equality
                    })
                    .map(|(id, _)| id)
                    .ok_or_else(invalid)?;
                let endpoints = atomic
                    .edges()
                    .iter()
                    .filter(|(_, edge)| edge.formula() == goal)
                    .map(|(_, edge)| edge.target())
                    .collect::<Vec<_>>();
                let [left, right] = endpoints.as_slice() else {
                    return Err(invalid());
                };
                let mut terms = Vec::new();
                let mut steps = 0;
                for child in children {
                    match step5c8_kind(typed, child) {
                        Some("TermExpression") if steps == 0 && terms.len() < 2 => {
                            terms.push(child)
                        }
                        Some("JustificationClause") if terms.len() == 2 && steps == 0 => {
                            step5c9_citation(typed, labels, resolved, child, &facts)?
                                .ok_or_else(invalid)?;
                        }
                        Some("IterativeEqualityStep") if terms.len() >= 2 => {
                            let step = step5c8_children(typed, child).ok_or_else(invalid)?;
                            if !matches!(step.as_slice(), [term] | [term, _] if step5c8_kind(typed, *term) == Some("TermExpression"))
                            {
                                return Err(invalid());
                            }
                            if step.len() == 2 {
                                if step5c8_kind(typed, step[1]) != Some("JustificationClause") {
                                    return Err(invalid());
                                }
                                step5c9_citation(typed, labels, resolved, step[1], &facts)?
                                    .ok_or_else(invalid)?;
                            }
                            terms.push(step[0]);
                            steps += 1;
                        }
                        _ => return Err(invalid()),
                    }
                }
                if steps == 0 {
                    return Err(invalid());
                }
                for (ordinal, term) in terms.into_iter().enumerate() {
                    let mut term = term;
                    while step5c8_kind(typed, term) == Some("TermExpression") {
                        let children = step5c8_children(typed, term).ok_or_else(invalid)?;
                        let [child] = children.as_slice() else {
                            return Err(invalid());
                        };
                        term = *child;
                    }
                    let target = primary
                        .terms()
                        .iter()
                        .find(|(_, value)| value.site().node() == term)
                        .map(|(id, _)| {
                            crate::source_atomic_formula::SourceAtomicTermTarget::Primary(id)
                        })
                        .or_else(|| {
                            typed
                                .source_set_term()?
                                .terms()
                                .iter()
                                .find(|(_, value)| value.site().node() == term)
                                .map(|(id, _)| {
                                    crate::source_atomic_formula::SourceAtomicTermTarget::SetTerm(
                                        id,
                                    )
                                })
                        })
                        .ok_or_else(invalid)?;
                    if !step5c8_atomic_target_equal(
                        typed,
                        scope,
                        primary,
                        if ordinal == 0 { *left } else { *right },
                        target,
                        &substitutions,
                    ) {
                        return Err(invalid());
                    }
                }
                if !step5c9_reflexive(typed, scope, primary, atomic, thesis) {
                    return Err(invalid());
                }
                facts.insert(statement, thesis);
            }
            Some("CaseReasoningStatement") => {
                if index + 1 != statements.len() || children.is_empty() {
                    return Err(invalid());
                }
                let mut conditions = Vec::new();
                for branch in children {
                    if step5c8_kind(typed, branch) != Some("SupposeItem") {
                        return Err(invalid());
                    }
                    let parts = step5c8_children(typed, branch).ok_or_else(invalid)?;
                    let [_, conclusion] = parts.as_slice() else {
                        return Err(invalid());
                    };
                    let (proposition, condition) =
                        step5c9_condition(typed, branch).ok_or_else(invalid)?;
                    if !step5c8_formula_equal(
                        typed,
                        scope,
                        primary,
                        atomic,
                        condition,
                        condition,
                        &BTreeMap::new(),
                    ) {
                        return Err(invalid());
                    }
                    let mut local = facts.clone();
                    local.insert(proposition, condition);
                    let citation = step5c9_citation(typed, labels, resolved, *conclusion, &local)?;
                    if citation.is_some_and(|cited| cited != condition) {
                        return Err(invalid());
                    }
                    step5c9_conclusion(typed, scope, *conclusion, thesis, &substitutions, None)?;
                    conditions.push(step5c9_unparenthesize(typed, condition).ok_or_else(invalid)?);
                }
                if conditions.iter().any(|id| step5c9_reflexive(typed, scope, primary, atomic, *id))
                    || conditions.len() == 2 && step5c9_complement(typed, scope, primary, atomic, conditions[0], conditions[1]) {
                    complete = true;
                } else if conditions.iter().all(|id| {
                    step5c8_kind(typed, *id) == Some("PrefixFormula(Not)")
                        && step5c8_children(typed, *id).is_some_and(|children| {
                            matches!(children.as_slice(), [child] if step5c9_unparenthesize(typed, *child)
                                .is_some_and(|child| step5c9_reflexive(typed, scope, primary, atomic, child)))
                        })
                }) {
                    complete = false;
                } else { return Err(invalid()); }
                closed = true;
            }
            Some("ConclusionStatement") => {
                let citation = step5c9_citation(typed, labels, resolved, statement, &facts)?;
                step5c9_conclusion(typed, scope, statement, thesis, &substitutions, citation)?;
                closed = true;
            }
            _ => return Err(invalid()),
        }
    }
    closed.then_some(complete).ok_or_else(invalid)
}

fn step5c9_instantiate(
    typed: &crate::typed_ast::TypedAst,
    scope: &ResolvedVariableScope,
    formula: TypedNodeId,
    witnesses: &[SourceVariableBindingId],
    substitutions: &mut BTreeMap<SourceVariableBindingId, SourceVariableBindingId>,
    existential: bool,
    widen: bool,
) -> Result<(Option<TypedNodeId>, TypedNodeId), String> {
    let invalid = || "formulas.typed_ast_invalid".to_owned();
    let formula = step5c9_unparenthesize(typed, formula).ok_or_else(invalid)?;
    let (bound, guard, body) = step5c8_quantifier(typed, scope, formula, existential)?;
    if bound.len() != witnesses.len() {
        return Err(invalid());
    }
    for (bound, witness) in bound.into_iter().zip(witnesses.iter().copied()) {
        let declared = |id: SourceVariableBindingId| {
            scope
                .bindings()
                .get(id.index())
                .and_then(|binding| binding.declared_type())
        };
        let (expected, actual) = declared(bound).zip(declared(witness)).ok_or_else(invalid)?;
        if !expected.attributes().is_empty()
            || !matches!(
                expected.radix(),
                SourceVariableTypeRadix::Object | SourceVariableTypeRadix::Set
            )
            || if widen {
                !source_type_can_widen(actual, expected)
            } else {
                actual != expected
            }
        {
            return Err(invalid());
        }
        substitutions.insert(bound, witness);
    }
    Ok((guard, body))
}

fn step5c9_conclusion(
    typed: &crate::typed_ast::TypedAst,
    scope: &ResolvedVariableScope,
    statement: TypedNodeId,
    goal: TypedNodeId,
    substitutions: &BTreeMap<SourceVariableBindingId, SourceVariableBindingId>,
    citation: Option<TypedNodeId>,
) -> Result<TypedNodeId, String> {
    let invalid = || "formulas.typed_ast_invalid".to_owned();
    if step5c8_kind(typed, statement) != Some("ConclusionStatement")
        || typed
            .nodes()
            .node(statement)
            .and_then(|node| node.children.first())
            .and_then(|id| step5c8_kind(typed, *id))
            != Some(r#"Token(SurfaceToken { kind: ReservedWord, text: "thus" })"#)
    {
        return Err(invalid());
    }
    let children = step5c8_children(typed, statement).ok_or_else(invalid)?;
    if !matches!(children.as_slice(), [proposition] | [proposition, _] if step5c8_kind(typed, *proposition) == Some("Proposition"))
        || children
            .get(1)
            .is_some_and(|id| step5c8_kind(typed, *id) != Some("JustificationClause"))
    {
        return Err(invalid());
    }
    let written = step5c8_unwrap(typed, children[0]).ok_or_else(invalid)?;
    let primary = typed.source_term().ok_or_else(invalid)?;
    let atomic = typed.source_atomic_formula().ok_or_else(invalid)?;
    if step5c8_kind(typed, written) == Some("FormulaConstant(Thesis)") {
        let cited = citation.ok_or_else(invalid)?;
        if cited == goal
            || step5c8_formula_equal(typed, scope, primary, atomic, goal, cited, substitutions)
        {
            return Ok(goal);
        }
    } else if step5c8_formula_equal(typed, scope, primary, atomic, goal, written, substitutions)
        && citation.is_none_or(|cited| {
            step5c8_formula_equal(typed, scope, primary, atomic, cited, written, substitutions)
        })
    {
        return Ok(written);
    }
    Err(invalid())
}

fn step5c9_condition(
    typed: &crate::typed_ast::TypedAst,
    statement: TypedNodeId,
) -> Option<(TypedNodeId, TypedNodeId)> {
    let conditions = step5c8_children(typed, statement)?
        .into_iter()
        .filter(|id| {
            matches!(
                step5c8_kind(typed, *id),
                Some("ConditionList" | "Proposition")
            )
        })
        .collect::<Vec<_>>();
    let [condition] = conditions.as_slice() else {
        return None;
    };
    let proposition = if step5c8_kind(typed, *condition) == Some("ConditionList") {
        let children = step5c8_children(typed, *condition)?;
        let [proposition] = children.as_slice() else {
            return None;
        };
        *proposition
    } else {
        *condition
    };
    Some((proposition, step5c8_unwrap(typed, proposition)?))
}

fn step5c9_unparenthesize(
    typed: &crate::typed_ast::TypedAst,
    mut id: TypedNodeId,
) -> Option<TypedNodeId> {
    id = step5c8_unwrap(typed, id)?;
    while step5c8_kind(typed, id) == Some("ParenthesizedFormula") {
        let children = step5c8_children(typed, id)?;
        let [child] = children.as_slice() else {
            return None;
        };
        id = step5c8_unwrap(typed, *child)?;
    }
    Some(id)
}

fn step5c9_witness_bindings(
    typed: &crate::typed_ast::TypedAst,
    scope: &ResolvedVariableScope,
    statement: TypedNodeId,
    kind: SourceVariableBindingKind,
) -> Result<Vec<SourceVariableBindingId>, String> {
    let invalid = || "formulas.typed_ast_invalid".to_owned();
    let expected = if kind == SourceVariableBindingKind::GivenWitness {
        "GivenStatement"
    } else {
        "ConsiderStatement"
    };
    if step5c8_kind(typed, statement) != Some(expected) {
        return Err(invalid());
    }
    let children = step5c8_children(typed, statement).ok_or_else(invalid)?;
    let split = children
        .iter()
        .take_while(|id| step5c8_kind(typed, **id) == Some("QualifiedVariableSegment"))
        .count();
    if !matches!(&children[split..], [condition] | [condition, _] if step5c8_kind(typed, *condition) == Some("ConditionList"))
        || children
            .get(split + 1)
            .is_some_and(|id| step5c8_kind(typed, *id) != Some("JustificationClause"))
    {
        return Err(invalid());
    }
    let mut result = Vec::new();
    for segment in &children[..split] {
        let range = step5c8_range(typed, *segment).ok_or_else(invalid)?;
        let mut bindings = scope
            .bindings()
            .iter()
            .filter(|binding| binding.kind() == kind && step5c8_contains(range, binding.range()))
            .collect::<Vec<_>>();
        bindings.sort_by_key(|binding| binding.ordinal());
        if bindings.is_empty() {
            return Err(invalid());
        }
        result.extend(bindings.into_iter().map(|binding| binding.id()));
    }
    (!result.is_empty()).then_some(result).ok_or_else(invalid)
}

fn step5c9_reflexive(
    typed: &crate::typed_ast::TypedAst,
    scope: &ResolvedVariableScope,
    primary: &crate::source_term::SourcePrimaryTermHandoff,
    atomic: &crate::source_atomic_formula::SourceAtomicFormulaHandoff,
    id: TypedNodeId,
) -> bool {
    let Some(formula_id) = atomic
        .formulas()
        .iter()
        .find(|(_, formula)| formula.site().node().index() == id.index())
        .map(|(id, _)| id)
    else {
        return false;
    };
    if atomic.formulas().get(formula_id).is_none_or(|formula| {
        formula.kind() != crate::source_atomic_formula::SourceAtomicFormulaKind::Equality
    }) {
        return false;
    }
    let mut edges = atomic
        .edges()
        .iter()
        .filter(|(_, edge)| edge.formula() == formula_id)
        .map(|(_, edge)| edge)
        .collect::<Vec<_>>();
    edges.sort_by_key(|edge| edge.ordinal());
    edges.len() == 2
        && step5c8_atomic_target_equal(
            typed,
            scope,
            primary,
            edges[0].target(),
            edges[1].target(),
            &BTreeMap::new(),
        )
}

fn step5c9_complement(
    typed: &crate::typed_ast::TypedAst,
    scope: &ResolvedVariableScope,
    primary: &crate::source_term::SourcePrimaryTermHandoff,
    atomic: &crate::source_atomic_formula::SourceAtomicFormulaHandoff,
    left: TypedNodeId,
    right: TypedNodeId,
) -> bool {
    let (positive, negated) = if step5c8_kind(typed, right) == Some("PrefixFormula(Not)") {
        (left, right)
    } else if step5c8_kind(typed, left) == Some("PrefixFormula(Not)") {
        (right, left)
    } else {
        return false;
    };
    let Some(children) = step5c8_children(typed, negated) else {
        return false;
    };
    let [child] = children.as_slice() else {
        return false;
    };
    step5c8_formula_equal(
        typed,
        scope,
        primary,
        atomic,
        positive,
        *child,
        &BTreeMap::new(),
    )
}

fn step5c8_atomic_target_equal(
    typed: &crate::typed_ast::TypedAst,
    scope: &ResolvedVariableScope,
    primary: &crate::source_term::SourcePrimaryTermHandoff,
    left: crate::source_atomic_formula::SourceAtomicTermTarget,
    right: crate::source_atomic_formula::SourceAtomicTermTarget,
    substitutions: &BTreeMap<SourceVariableBindingId, SourceVariableBindingId>,
) -> bool {
    use crate::source_atomic_formula::SourceAtomicTermTarget as Target;
    match (left, right) {
        (Target::Primary(_), Target::Primary(_)) => {
            match (
                step5c8_primary_binding(scope, primary, left),
                step5c8_primary_binding(scope, primary, right),
            ) {
                (Some(left), Some(right)) => {
                    substitutions.get(&left).copied().unwrap_or(left) == right
                }
                _ => false,
            }
        }
        (Target::SetTerm(left), Target::SetTerm(right)) => {
            let Some(sets) = typed.source_set_term() else {
                return false;
            };
            let mut left_edges = sets
                .edges()
                .iter()
                .filter(|(_, edge)| edge.term() == left)
                .map(|(_, edge)| edge)
                .collect::<Vec<_>>();
            let mut right_edges = sets
                .edges()
                .iter()
                .filter(|(_, edge)| edge.term() == right)
                .map(|(_, edge)| edge)
                .collect::<Vec<_>>();
            left_edges.sort_by_key(|edge| edge.ordinal());
            right_edges.sort_by_key(|edge| edge.ordinal());
            sets.terms().get(left).is_some()
                && sets.terms().get(right).is_some()
                && left_edges.len() == right_edges.len()
                && left_edges.iter().zip(right_edges).all(|(left, right)| {
                    left.role() == right.role()
                        && match (left.target(), right.target()) {
                            (
                                crate::source_set_term::SourceSetTarget::Primary(left),
                                crate::source_set_term::SourceSetTarget::Primary(right),
                            ) => step5c8_atomic_target_equal(
                                typed,
                                scope,
                                primary,
                                Target::Primary(left),
                                Target::Primary(right),
                                substitutions,
                            ),
                            _ => false,
                        }
                })
        }
        _ => false,
    }
}

fn step5c9_citation(
    typed: &crate::typed_ast::TypedAst,
    labels: &mizar_resolve::labels::ProofLabelSourceCollection,
    resolved: &mizar_resolve::labels::LabelResolutionResult,
    statement: TypedNodeId,
    facts: &BTreeMap<TypedNodeId, TypedNodeId>,
) -> Result<Option<TypedNodeId>, String> {
    let invalid = || "formulas.label_provenance_invalid".to_owned();
    let range = step5c8_range(typed, statement).ok_or_else(invalid)?;
    let clauses = if step5c8_kind(typed, statement) == Some("JustificationClause") {
        vec![statement]
    } else {
        step5c8_children(typed, statement)
            .ok_or_else(invalid)?
            .into_iter()
            .filter(|id| step5c8_kind(typed, *id) == Some("JustificationClause"))
            .collect()
    };
    let references = labels
        .references()
        .iter()
        .filter(|reference| step5c8_contains(range, reference.site().range()))
        .collect::<Vec<_>>();
    if clauses.is_empty() && references.is_empty() {
        return Ok(None);
    }
    let [clause] = clauses.as_slice() else {
        return Err(invalid());
    };
    let [reference] = references.as_slice() else {
        return Err(invalid());
    };
    let lists = step5c8_children(typed, *clause).ok_or_else(invalid)?;
    let [list] = lists.as_slice() else {
        return Err(invalid());
    };
    if step5c8_kind(typed, *list) != Some("ReferenceList")
        || step5c8_children(typed, *list).is_none_or(|refs| {
            refs.len() != 1 || step5c8_range(typed, refs[0]) != Some(reference.site().range())
        })
    {
        return Err(invalid());
    }
    let entry = resolved
        .ids()
        .iter()
        .find_map(|id| {
            resolved.table().get(*id).filter(|entry| {
                entry.site() == reference.site() && entry.origin() == reference.origin()
            })
        })
        .ok_or_else(invalid)?;
    let mizar_resolve::resolved_ast::LabelResolution::Resolved(label) = entry.resolution() else {
        return Err(invalid());
    };
    let projection = labels
        .projections()
        .iter()
        .find(|projection| {
            projection.origin_path() == label.origin() && projection.module() == typed.module_id()
        })
        .ok_or_else(invalid)?;
    facts
        .iter()
        .find_map(|(node, formula)| {
            step5c8_range(typed, *node)
                .is_some_and(|range| step5c8_contains(range, projection.declaration_range()))
                .then_some(Some(*formula))
        })
        .ok_or_else(invalid)
}

fn step5c8_statement_shape(
    typed: &crate::typed_ast::TypedAst,
    scope: &ResolvedVariableScope,
    primary: &crate::source_term::SourcePrimaryTermHandoff,
    atomic: &crate::source_atomic_formula::SourceAtomicFormulaHandoff,
    labels: &mizar_resolve::labels::ProofLabelSourceCollection,
    resolved: &mizar_resolve::labels::LabelResolutionResult,
) -> Result<(), String> {
    let invalid = || "formulas.typed_ast_invalid".to_owned();
    let one = |kind| {
        let nodes = typed
            .nodes()
            .iter()
            .filter_map(|(id, node)| (node.kind.as_str() == kind).then_some(id))
            .collect::<Vec<_>>();
        nodes.try_into().map_err(|_| invalid())
    };
    let [theorem] = one("TheoremItem")?;
    let [proof] = one("ProofBlock")?;
    let [conclusion] = one("ConclusionStatement")?;
    let theorem_range = step5c8_range(typed, theorem).ok_or_else(invalid)?;
    let proof_range = step5c8_range(typed, proof).ok_or_else(invalid)?;
    if !step5c8_contains(theorem_range, proof_range) {
        return Err(invalid());
    }
    let theorem_children = step5c8_children(typed, theorem).ok_or_else(invalid)?;
    let [written_thesis, written_proof] = theorem_children.as_slice() else {
        return Err(invalid());
    };
    if *written_proof != proof {
        return Err(invalid());
    }
    let proof_children = step5c8_children(typed, proof).ok_or_else(invalid)?;
    if proof_children.last() != Some(&conclusion) {
        return Err(invalid());
    }
    let mut thesis = step5c8_unwrap(typed, *written_thesis).ok_or_else(invalid)?;
    let mut substitutions = BTreeMap::new();
    let mut cursor = 0;
    let mut guarded_lets = Vec::new();
    while step5c8_kind(typed, thesis) == Some("QuantifiedFormula(Universal)") {
        let (bound, guard, body) = step5c8_quantifier(typed, scope, thesis, false)?;
        let Some(local_node) = proof_children.get(cursor).copied() else {
            return Err(invalid());
        };
        let (locals, local_guard) = step5c8_let(typed, scope, local_node)?;
        if bound.len() != locals.len()
            || bound.iter().zip(&locals).any(|(bound, local)| {
                scope
                    .bindings()
                    .get(bound.index())
                    .and_then(|binding| binding.declared_type())
                    != scope
                        .bindings()
                        .get(local.index())
                        .and_then(|binding| binding.declared_type())
            })
            || guard.is_some() != local_guard.is_some()
        {
            return Err(invalid());
        }
        substitutions.extend(bound.iter().copied().zip(locals.iter().copied()));
        if let (Some(guard), Some(local_guard)) = (guard, local_guard) {
            if !step5c8_formula_equal(
                typed,
                scope,
                primary,
                atomic,
                guard,
                local_guard,
                &substitutions,
            ) {
                return Err(invalid());
            }
            guarded_lets.push((local_node, local_guard));
        }
        cursor += 1;
        thesis = body;
    }
    let mut existential = Vec::new();
    while step5c8_kind(typed, thesis) == Some("QuantifiedFormula(Existential)") {
        let (bound, guard, body) = step5c8_quantifier(typed, scope, thesis, true)?;
        if guard.is_some() {
            return Err(invalid());
        }
        existential.extend(bound);
        thesis = body;
    }
    if existential.is_empty() {
        if cursor + 1 != proof_children.len() {
            return Err(invalid());
        }
    } else {
        let Some(take) = proof_children.get(cursor).copied() else {
            return Err(invalid());
        };
        let witnesses = step5c8_take(typed, scope, primary, take)?;
        if cursor + 2 != proof_children.len()
            || witnesses.len() != existential.len()
            || witnesses.iter().zip(&existential).any(|(witness, bound)| {
                let declared = |id: SourceVariableBindingId| {
                    scope
                        .bindings()
                        .get(id.index())
                        .and_then(|binding| binding.declared_type())
                };
                !declared(*witness)
                    .zip(declared(*bound))
                    .is_some_and(|(actual, expected)| source_type_can_widen(actual, expected))
            })
        {
            return Err(invalid());
        }
        substitutions.extend(existential.into_iter().zip(witnesses));
    }
    let conclusion_children = step5c8_children(typed, conclusion).ok_or_else(invalid)?;
    let Some(written_conclusion) = conclusion_children.first().copied() else {
        return Err(invalid());
    };
    let written_conclusion = step5c8_unwrap(typed, written_conclusion).ok_or_else(invalid)?;
    if !step5c8_formula_equal(
        typed,
        scope,
        primary,
        atomic,
        thesis,
        written_conclusion,
        &substitutions,
    ) {
        return Err(invalid());
    }
    let invalid = || "formulas.label_provenance_invalid".to_owned();
    if resolved.has_unresolved() || !resolved.diagnostics().is_empty() {
        return Err(invalid());
    }
    if guarded_lets.is_empty() {
        return (labels.projections().is_empty()
            && labels.references().is_empty()
            && resolved.ids().is_empty())
        .then_some(())
        .ok_or_else(invalid);
    }
    let mut projections = Vec::new();
    for (let_node, _) in &guarded_lets {
        let range = step5c8_range(typed, *let_node).ok_or_else(invalid)?;
        let matches = labels
            .projections()
            .iter()
            .filter(|projection| step5c8_contains(range, projection.declaration_range()))
            .collect::<Vec<_>>();
        let [projection] = matches.as_slice() else {
            return Err(invalid());
        };
        projections.push(*projection);
    }
    if labels.projections().len() != projections.len() {
        return Err(invalid());
    }
    let conclusion_range = step5c8_range(typed, conclusion).ok_or_else(invalid)?;
    let references = labels
        .references()
        .iter()
        .filter(|reference| step5c8_contains(conclusion_range, reference.site().range()))
        .collect::<Vec<_>>();
    let [reference] = references.as_slice() else {
        return Err(invalid());
    };
    let target = projections.last().ok_or_else(invalid)?;
    let (_, condition) = guarded_lets.last().ok_or_else(invalid)?;
    if !step5c8_formula_equal(
        typed,
        scope,
        primary,
        atomic,
        *condition,
        written_conclusion,
        &substitutions,
    ) {
        return Err(invalid());
    }
    let entry = resolved
        .ids()
        .iter()
        .find_map(|id| {
            resolved.table().get(*id).filter(|entry| {
                entry.site() == reference.site() && entry.origin() == reference.origin()
            })
        })
        .ok_or_else(invalid)?;
    if !matches!(entry.resolution(), mizar_resolve::resolved_ast::LabelResolution::Resolved(label) if label.origin() == target.origin_path())
    {
        return Err(invalid());
    }
    Ok(())
}

fn step5c8_kind(typed: &crate::typed_ast::TypedAst, id: TypedNodeId) -> Option<&str> {
    typed.nodes().node(id).map(|node| node.kind.as_str())
}

fn step5c8_range(typed: &crate::typed_ast::TypedAst, id: TypedNodeId) -> Option<SourceRange> {
    match typed.nodes().node(id)?.anchor {
        SourceAnchor::Range(range) => Some(range),
        _ => None,
    }
}

fn step5c8_contains(parent: SourceRange, child: SourceRange) -> bool {
    parent.source_id == child.source_id && parent.start <= child.start && parent.end >= child.end
}

fn step5c8_children(
    typed: &crate::typed_ast::TypedAst,
    id: TypedNodeId,
) -> Option<Vec<TypedNodeId>> {
    Some(
        typed
            .nodes()
            .node(id)?
            .children
            .iter()
            .copied()
            .filter(|child| {
                !step5c8_kind(typed, *child).is_some_and(|kind| kind.starts_with("Token("))
            })
            .collect(),
    )
}

fn step5c8_unwrap(typed: &crate::typed_ast::TypedAst, mut id: TypedNodeId) -> Option<TypedNodeId> {
    while matches!(
        step5c8_kind(typed, id),
        Some("Proposition" | "FormulaExpression")
    ) {
        let children = step5c8_children(typed, id)?;
        let [child] = children.as_slice() else {
            return None;
        };
        id = *child;
    }
    Some(id)
}

fn step5c8_quantifier(
    typed: &crate::typed_ast::TypedAst,
    scope: &ResolvedVariableScope,
    id: TypedNodeId,
    existential: bool,
) -> Result<
    (
        Vec<SourceVariableBindingId>,
        Option<TypedNodeId>,
        TypedNodeId,
    ),
    String,
> {
    let invalid = || "formulas.typed_ast_invalid".to_owned();
    let expected = if existential {
        "QuantifiedFormula(Existential)"
    } else {
        "QuantifiedFormula(Universal)"
    };
    if step5c8_kind(typed, id) != Some(expected) {
        return Err(invalid());
    }
    let children = step5c8_children(typed, id).ok_or_else(invalid)?;
    let split = children
        .iter()
        .take_while(|child| step5c8_kind(typed, **child) == Some("QuantifierVariableSegment"))
        .count();
    if split == 0 {
        return Err(invalid());
    }
    let mut bindings = Vec::new();
    for segment in &children[..split] {
        let range = step5c8_range(typed, *segment).ok_or_else(invalid)?;
        let mut segment_bindings = scope
            .bindings()
            .iter()
            .filter(|binding| {
                binding.kind() == SourceVariableBindingKind::Quantifier
                    && step5c8_contains(range, binding.range())
            })
            .collect::<Vec<_>>();
        segment_bindings.sort_by_key(|binding| binding.ordinal());
        if segment_bindings.is_empty()
            || segment_bindings.iter().any(|binding| {
                binding
                    .declared_type()
                    .is_none_or(|ty| !ty.attributes().is_empty())
            })
        {
            return Err(invalid());
        }
        bindings.extend(segment_bindings.into_iter().map(|binding| binding.id()));
    }
    let (guard, body) = match &children[split..] {
        [body] => (None, *body),
        [guard, body] if !existential => (Some(*guard), *body),
        _ => return Err(invalid()),
    };
    let guard = match guard {
        Some(guard) => Some(step5c8_unwrap(typed, guard).ok_or_else(invalid)?),
        None => None,
    };
    Ok((
        bindings,
        guard,
        step5c8_unwrap(typed, body).ok_or_else(invalid)?,
    ))
}

fn step5c8_let(
    typed: &crate::typed_ast::TypedAst,
    scope: &ResolvedVariableScope,
    id: TypedNodeId,
) -> Result<(Vec<SourceVariableBindingId>, Option<TypedNodeId>), String> {
    let invalid = || "formulas.typed_ast_invalid".to_owned();
    if step5c8_kind(typed, id) != Some("LetStatement") {
        return Err(invalid());
    }
    let children = step5c8_children(typed, id).ok_or_else(invalid)?;
    let split = children
        .iter()
        .take_while(|child| step5c8_kind(typed, **child) == Some("QualifiedVariableSegment"))
        .count();
    if split == 0
        || !(children[split..].is_empty()
            || (children[split..].len() == 1
                && step5c8_kind(typed, children[split]) == Some("ConditionList")))
    {
        return Err(invalid());
    }
    let mut bindings = Vec::new();
    for segment in &children[..split] {
        let range = step5c8_range(typed, *segment).ok_or_else(invalid)?;
        let mut locals = scope
            .bindings()
            .iter()
            .filter(|binding| {
                binding.kind() == SourceVariableBindingKind::Let
                    && step5c8_contains(range, binding.range())
            })
            .collect::<Vec<_>>();
        locals.sort_by_key(|binding| binding.ordinal());
        if locals.is_empty() {
            return Err(invalid());
        }
        bindings.extend(locals.into_iter().map(|binding| binding.id()));
    }
    let guard = match children.get(split) {
        Some(condition) => {
            let children = step5c8_children(typed, *condition).ok_or_else(invalid)?;
            let [proposition] = children.as_slice() else {
                return Err(invalid());
            };
            Some(step5c8_unwrap(typed, *proposition).ok_or_else(invalid)?)
        }
        None => None,
    };
    Ok((bindings, guard))
}

fn step5c8_take(
    typed: &crate::typed_ast::TypedAst,
    scope: &ResolvedVariableScope,
    primary: &crate::source_term::SourcePrimaryTermHandoff,
    id: TypedNodeId,
) -> Result<Vec<SourceVariableBindingId>, String> {
    let invalid = || "formulas.typed_ast_invalid".to_owned();
    if step5c8_kind(typed, id) != Some("TakeStatement") {
        return Err(invalid());
    }
    let witnesses = step5c8_children(typed, id).ok_or_else(invalid)?;
    if witnesses.is_empty()
        || witnesses
            .iter()
            .any(|witness| step5c8_kind(typed, *witness) != Some("Witness"))
    {
        return Err(invalid());
    }
    witnesses
        .into_iter()
        .map(|witness| {
            if typed
                .nodes()
                .node(witness)
                .ok_or_else(invalid)?
                .children
                .iter()
                .any(|child| {
                    step5c8_kind(typed, *child).is_some_and(|kind| kind.contains("text: \"=\""))
                })
            {
                return Err(invalid());
            }
            let terms = step5c8_children(typed, witness).ok_or_else(invalid)?;
            let [term] = terms.as_slice() else {
                return Err(invalid());
            };
            if step5c8_kind(typed, *term) != Some("TermExpression") {
                return Err(invalid());
            }
            step5c8_term_binding(typed, scope, primary, *term).ok_or_else(invalid)
        })
        .collect()
}

fn step5c8_term_binding(
    typed: &crate::typed_ast::TypedAst,
    scope: &ResolvedVariableScope,
    primary: &crate::source_term::SourcePrimaryTermHandoff,
    mut id: TypedNodeId,
) -> Option<SourceVariableBindingId> {
    while step5c8_kind(typed, id) == Some("TermExpression") {
        let children = step5c8_children(typed, id)?;
        let [child] = children.as_slice() else {
            return None;
        };
        id = *child;
    }
    primary
        .terms()
        .iter()
        .find(|(_, term)| term.site().node().index() == id.index())
        .and_then(|(term, _)| {
            primary.references().iter().find_map(|(_, reference)| {
                (reference.term() == term).then_some(reference.binding())
            })
        })
        .and_then(|binding| {
            scope
                .bindings()
                .get(binding.index())
                .map(|binding| binding.id())
        })
}

fn step5c8_formula_equal(
    typed: &crate::typed_ast::TypedAst,
    scope: &ResolvedVariableScope,
    primary: &crate::source_term::SourcePrimaryTermHandoff,
    atomic: &crate::source_atomic_formula::SourceAtomicFormulaHandoff,
    left: TypedNodeId,
    right: TypedNodeId,
    substitutions: &BTreeMap<SourceVariableBindingId, SourceVariableBindingId>,
) -> bool {
    let Some(left) = step5c8_unwrap(typed, left) else {
        return false;
    };
    let Some(right) = step5c8_unwrap(typed, right) else {
        return false;
    };
    if step5c8_kind(typed, left) != step5c8_kind(typed, right) {
        return false;
    }
    let left_atomic = atomic
        .formulas()
        .iter()
        .find(|(_, formula)| formula.site().node().index() == left.index());
    let right_atomic = atomic
        .formulas()
        .iter()
        .find(|(_, formula)| formula.site().node().index() == right.index());
    match (left_atomic, right_atomic) {
        (Some((left_id, left_formula)), Some((right_id, right_formula))) => {
            if left_formula.kind() != right_formula.kind() {
                return false;
            }
            let mut left_edges = atomic
                .edges()
                .iter()
                .filter(|(_, edge)| edge.formula() == left_id)
                .map(|(_, edge)| edge)
                .collect::<Vec<_>>();
            let mut right_edges = atomic
                .edges()
                .iter()
                .filter(|(_, edge)| edge.formula() == right_id)
                .map(|(_, edge)| edge)
                .collect::<Vec<_>>();
            left_edges.sort_by_key(|edge| edge.ordinal());
            right_edges.sort_by_key(|edge| edge.ordinal());
            if left_edges.len() != right_edges.len()
                || left_edges.iter().zip(&right_edges).any(|(left, right)| {
                    left.ordinal() != right.ordinal()
                        || left.role() != right.role()
                        || !step5c8_atomic_target_equal(
                            typed,
                            scope,
                            primary,
                            left.target(),
                            right.target(),
                            substitutions,
                        )
                })
            {
                return false;
            }
            let left_type = atomic
                .type_sites()
                .iter()
                .find(|(_, site)| site.formula() == left_id)
                .map(|(_, site)| site.head());
            let right_type = atomic
                .type_sites()
                .iter()
                .find(|(_, site)| site.formula() == right_id)
                .map(|(_, site)| site.head());
            left_type == right_type
        }
        (None, None) => {
            let kind = step5c8_kind(typed, left).unwrap_or("");
            let arity = match kind {
                "ParenthesizedFormula" | "PrefixFormula(Not)" => 1,
                "BinaryFormula(SurfaceFormulaBinaryOperator { connective: And, repeated: false })"
                | "BinaryFormula(SurfaceFormulaBinaryOperator { connective: Or, repeated: false })"
                | "BinaryFormula(SurfaceFormulaBinaryOperator { connective: Implies, repeated: false })"
                | "BinaryFormula(SurfaceFormulaBinaryOperator { connective: Iff, repeated: false })" => {
                    2
                }
                _ => return false,
            };
            let Some(left_children) = step5c8_children(typed, left) else {
                return false;
            };
            let Some(right_children) = step5c8_children(typed, right) else {
                return false;
            };
            left_children.len() == arity
                && right_children.len() == arity
                && (!kind.contains("connective: Iff")
                    || left_children.iter().chain(&right_children).all(|child| {
                        step5c8_unwrap(typed, *child)
                            .and_then(|id| step5c8_kind(typed, id))
                            .is_none_or(|kind| !kind.contains("connective: Iff"))
                    }))
                && left_children
                    .iter()
                    .zip(right_children)
                    .all(|(left, right)| {
                        step5c8_formula_equal(
                            typed,
                            scope,
                            primary,
                            atomic,
                            *left,
                            right,
                            substitutions,
                        )
                    })
        }
        _ => false,
    }
}

fn step5c8_primary_binding(
    scope: &ResolvedVariableScope,
    primary: &crate::source_term::SourcePrimaryTermHandoff,
    target: crate::source_atomic_formula::SourceAtomicTermTarget,
) -> Option<SourceVariableBindingId> {
    let crate::source_atomic_formula::SourceAtomicTermTarget::Primary(term) = target else {
        return None;
    };
    primary
        .references()
        .iter()
        .find_map(|(_, reference)| (reference.term() == term).then_some(reference.binding()))
        .and_then(|binding| {
            scope
                .bindings()
                .get(binding.index())
                .map(|binding| binding.id())
        })
}

fn step5c8_atomic_restrictions(
    atomic: &crate::source_atomic_formula::SourceAtomicFormulaHandoff,
    primary: &crate::source_term::SourcePrimaryTermHandoff,
    scope: &ResolvedVariableScope,
    set_terms: Option<&crate::source_set_term::SourceSetTermHandoff>,
) -> Result<(), String> {
    let invalid = || "formulas.typed_ast_invalid".to_owned();
    for (id, formula) in atomic.formulas().iter() {
        let edges = atomic
            .edges()
            .iter()
            .filter(|(_, edge)| edge.formula() == id)
            .collect::<Vec<_>>();
        match formula.kind() {
            crate::source_atomic_formula::SourceAtomicFormulaKind::Equality => {}
            crate::source_atomic_formula::SourceAtomicFormulaKind::Membership => {
                let (_, right) = edges
                    .iter()
                    .find(|(_, edge)| {
                        edge.role()
                            == crate::source_atomic_formula::SourceAtomicEdgeRole::BuiltinRightOperand
                    })
                    .ok_or_else(invalid)?;
                match right.target() {
                    crate::source_atomic_formula::SourceAtomicTermTarget::Primary(term) => {
                        let Some(reference) = primary
                            .references()
                            .iter()
                            .find(|(_, reference)| reference.term() == term)
                            .map(|(_, reference)| reference.binding())
                        else {
                            return Err(invalid());
                        };
                        if scope
                            .bindings()
                            .get(reference.index())
                            .and_then(|binding| binding.declared_type())
                            .is_none_or(|ty| ty.radix() != SourceVariableTypeRadix::Set)
                        {
                            return Err(invalid());
                        }
                    }
                    crate::source_atomic_formula::SourceAtomicTermTarget::SetTerm(term)
                        if let Some(sets) = set_terms =>
                    {
                        let Some(set) = sets.terms().get(term) else {
                            return Err(invalid());
                        };
                        if set.recovery() != crate::source_set_term::SourceSetTermRecovery::Normal
                            || set.kind() != crate::source_set_term::SourceSetTermKind::Enumeration
                        {
                            return Err(invalid());
                        }
                    }
                    _ => return Err(invalid()),
                }
            }
            crate::source_atomic_formula::SourceAtomicFormulaKind::TypeAssertion => {}
            _ => return Err(invalid()),
        }
    }
    Ok(())
}

const fn variable_diagnostic(
    source_range: SourceRange,
    detail_key: &'static str,
) -> SourceVariableSemanticsDiagnostic {
    SourceVariableSemanticsDiagnostic {
        source_range,
        detail_key,
    }
}

fn statement_range(
    scope: &ResolvedVariableScope,
    statement: &SourceVariableStatement,
) -> SourceRange {
    match statement {
        SourceVariableStatement::Let { range, .. }
        | SourceVariableStatement::Set { range, .. }
        | SourceVariableStatement::Reconsider { range, .. }
        | SourceVariableStatement::DefineFunctor { range, .. }
        | SourceVariableStatement::DefinePredicate { range, .. }
        | SourceVariableStatement::Assert { range, .. }
        | SourceVariableStatement::Take { range, .. } => *range,
        _ => SourceRange {
            source_id: scope.source_id(),
            start: 0,
            end: 0,
        },
    }
}

fn scope_binding(
    scope: &ResolvedVariableScope,
    id: SourceVariableBindingId,
) -> Option<&mizar_resolve::names::SourceVariableBinding> {
    scope.bindings().iter().find(|binding| binding.id() == id)
}

fn source_binding_type(
    scope: &ResolvedVariableScope,
    binding: &mizar_resolve::names::SourceVariableBinding,
) -> Option<SourceVariableType> {
    binding.declared_type().cloned().or_else(|| {
        if binding.kind() != SourceVariableBindingKind::Let {
            return None;
        }
        // The resolver authenticates declaration identity, lexical scope, and
        // source order.  An implicit let inherits only the active root
        // reservation with the same authenticated spelling; this is not a
        // fresh checker-side name lookup.
        scope
            .bindings()
            .iter()
            .filter(|candidate| {
                candidate.kind() == SourceVariableBindingKind::Reserve
                    && candidate.scope().path().is_empty()
                    && candidate.spelling() == binding.spelling()
                    && candidate.ordinal() < binding.ordinal()
                    && candidate.range().start <= binding.range().start
            })
            .max_by_key(|candidate| {
                (
                    candidate.range().start,
                    candidate.range().end,
                    candidate.ordinal(),
                )
            })
            .and_then(|reservation| reservation.declared_type().cloned())
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct InlineFunctorDefinition {
    formals: Vec<SourceVariableBindingId>,
    result: SourceVariableType,
    body: SourceVariableTerm,
    captures: Vec<SourceVariableBindingId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct InlinePredicateDefinition {
    formals: Vec<SourceVariableBindingId>,
    body: SourceVariableFormula,
    captures: Vec<SourceVariableBindingId>,
}

fn inline_functor_definition(
    scope: &ResolvedVariableScope,
    binding: SourceVariableBindingId,
    formals: &[SourceVariableBindingId],
    result: &SourceVariableType,
    body: &SourceVariableTerm,
) -> Option<InlineFunctorDefinition> {
    let declaration = scope_binding(scope, binding)?;
    if declaration.kind() != SourceVariableBindingKind::InlineFunctor
        || declaration.arity() != Some(formals.len())
        || !formals.iter().all(|formal| {
            scope_binding(scope, *formal)
                .is_some_and(|binding| binding.kind() == SourceVariableBindingKind::InlineParameter)
        })
        || !declaration
            .captures()
            .iter()
            .all(|capture| scope_binding(scope, *capture).is_some())
    {
        return None;
    }
    Some(InlineFunctorDefinition {
        formals: formals.to_vec(),
        result: result.clone(),
        body: body.clone(),
        captures: declaration.captures().to_vec(),
    })
}

fn inline_predicate_definition(
    scope: &ResolvedVariableScope,
    binding: SourceVariableBindingId,
    formals: &[SourceVariableBindingId],
    body: &SourceVariableFormula,
) -> Option<InlinePredicateDefinition> {
    let declaration = scope_binding(scope, binding)?;
    if declaration.kind() != SourceVariableBindingKind::InlinePredicate
        || declaration.arity() != Some(formals.len())
        || !formals.iter().all(|formal| {
            scope_binding(scope, *formal)
                .is_some_and(|binding| binding.kind() == SourceVariableBindingKind::InlineParameter)
        })
        || !declaration
            .captures()
            .iter()
            .all(|capture| scope_binding(scope, *capture).is_some())
    {
        return None;
    }
    Some(InlinePredicateDefinition {
        formals: formals.to_vec(),
        body: body.clone(),
        captures: declaration.captures().to_vec(),
    })
}

fn source_term_type(
    term: &SourceVariableTerm,
    scope: &ResolvedVariableScope,
    binding_types: &BTreeMap<SourceVariableBindingId, SourceVariableType>,
    functor_definitions: &BTreeMap<SourceVariableBindingId, InlineFunctorDefinition>,
) -> Option<SourceVariableType> {
    match term {
        SourceVariableTerm::Binding { reference, .. } => scope
            .references()
            .iter()
            .find(|candidate| candidate.id() == *reference)
            .and_then(|reference| binding_types.get(&reference.binding()).cloned()),
        SourceVariableTerm::InlineFunctor {
            definition_reference,
            ..
        } => scope
            .references()
            .iter()
            .find(|candidate| candidate.id() == *definition_reference)
            .and_then(|reference| {
                functor_definitions
                    .get(&reference.binding())
                    .map(|definition| definition.result.clone())
                    .or_else(|| binding_types.get(&reference.binding()).cloned())
            }),
        _ => None,
    }
}

fn source_type_can_widen(from: &SourceVariableType, to: &SourceVariableType) -> bool {
    source_types_equal(from, to)
        || (matches!(from.radix(), SourceVariableTypeRadix::Set)
            && matches!(to.radix(), SourceVariableTypeRadix::Object)
            && from.attributes().is_empty()
            && to.attributes().is_empty())
}

fn source_types_equal(left: &SourceVariableType, right: &SourceVariableType) -> bool {
    left.radix() == right.radix() && left.attributes() == right.attributes()
}

fn source_type_fact_discharges(
    assumptions: &[SourceVariableFormula],
    value: Option<&SourceVariableTerm>,
    target: &SourceVariableType,
    scope: &ResolvedVariableScope,
    functor_definitions: &BTreeMap<SourceVariableBindingId, InlineFunctorDefinition>,
    substitutions: &BTreeMap<SourceVariableBindingId, ReducedSourceTerm>,
) -> bool {
    let Some(value) = value else {
        return false;
    };
    assumptions.iter().any(|formula| match formula {
        SourceVariableFormula::TypeAssertion {
            term, target: fact, ..
        } => {
            source_types_equal(fact, target)
                && source_terms_equal(term, value, scope, functor_definitions, substitutions)
        }
        _ => false,
    })
}

fn source_terms_equal(
    left: &SourceVariableTerm,
    right: &SourceVariableTerm,
    scope: &ResolvedVariableScope,
    functor_definitions: &BTreeMap<SourceVariableBindingId, InlineFunctorDefinition>,
    substitutions: &BTreeMap<SourceVariableBindingId, ReducedSourceTerm>,
) -> bool {
    if let (Some(left), Some(right)) = (
        reduce_source_term(left, scope, functor_definitions, substitutions),
        reduce_source_term(right, scope, functor_definitions, substitutions),
    ) {
        return left == right;
    }
    match (left, right) {
        (
            SourceVariableTerm::Binding {
                reference: left, ..
            },
            SourceVariableTerm::Binding {
                reference: right, ..
            },
        ) => left == right,
        (
            SourceVariableTerm::InlineFunctor {
                definition_reference: left,
                arguments: left_args,
                ..
            },
            SourceVariableTerm::InlineFunctor {
                definition_reference: right,
                arguments: right_args,
                ..
            },
        ) => {
            left == right
                && left_args.len() == right_args.len()
                && left_args.iter().zip(right_args).all(|(left, right)| {
                    source_terms_equal(left, right, scope, functor_definitions, substitutions)
                })
        }
        // Unknown or unsupported term shapes are never equal by inference.
        // A type lookup is not an identity proof and must not discharge a
        // narrowing obligation.
        _ => false,
    }
}

fn formulas_equivalent(
    left: &SourceVariableFormula,
    right: &SourceVariableFormula,
    scope: &ResolvedVariableScope,
    functor_definitions: &BTreeMap<SourceVariableBindingId, InlineFunctorDefinition>,
    predicate_definitions: &BTreeMap<SourceVariableBindingId, InlinePredicateDefinition>,
    substitutions: &BTreeMap<SourceVariableBindingId, ReducedSourceTerm>,
) -> bool {
    if let (Some(left), Some(right)) = (
        reduced_formula_equality(
            left,
            scope,
            functor_definitions,
            predicate_definitions,
            substitutions,
        ),
        reduced_formula_equality(
            right,
            scope,
            functor_definitions,
            predicate_definitions,
            substitutions,
        ),
    ) {
        return left == right;
    }
    match (left, right) {
        (
            SourceVariableFormula::Equality {
                left: left_left,
                right: left_right,
                ..
            },
            SourceVariableFormula::Equality {
                left: right_left,
                right: right_right,
                ..
            },
        ) => {
            source_terms_equal(
                left_left,
                right_left,
                scope,
                functor_definitions,
                substitutions,
            ) && source_terms_equal(
                left_right,
                right_right,
                scope,
                functor_definitions,
                substitutions,
            )
        }
        (
            SourceVariableFormula::InlinePredicate {
                definition_reference: left_definition,
                arguments: left_arguments,
                ..
            },
            SourceVariableFormula::InlinePredicate {
                definition_reference: right_definition,
                arguments: right_arguments,
                ..
            },
        ) => {
            left_definition == right_definition
                && left_arguments.len() == right_arguments.len()
                && left_arguments
                    .iter()
                    .zip(right_arguments)
                    .all(|(left, right)| source_terms_shape_equal(left, right))
        }
        _ => false,
    }
}

fn source_terms_shape_equal(left: &SourceVariableTerm, right: &SourceVariableTerm) -> bool {
    match (left, right) {
        (
            SourceVariableTerm::Binding {
                reference: left, ..
            },
            SourceVariableTerm::Binding {
                reference: right, ..
            },
        ) => left == right,
        (
            SourceVariableTerm::InlineFunctor {
                definition_reference: left_definition,
                arguments: left_arguments,
                ..
            },
            SourceVariableTerm::InlineFunctor {
                definition_reference: right_definition,
                arguments: right_arguments,
                ..
            },
        ) => {
            left_definition == right_definition
                && left_arguments.len() == right_arguments.len()
                && left_arguments
                    .iter()
                    .zip(right_arguments)
                    .all(|(left, right)| source_terms_shape_equal(left, right))
        }
        _ => false,
    }
}

/// A reduced term retains resolver binding identity instead of display text.
/// The checker only needs this small normal form for the frozen reflexivity and
/// inline-definition fixture; unsupported shapes remain unreduced.
#[derive(Debug, Clone, PartialEq, Eq)]
enum ReducedSourceTerm {
    Binding(SourceVariableBindingId),
}

fn reduce_source_term(
    term: &SourceVariableTerm,
    scope: &ResolvedVariableScope,
    functor_definitions: &BTreeMap<SourceVariableBindingId, InlineFunctorDefinition>,
    substitutions: &BTreeMap<SourceVariableBindingId, ReducedSourceTerm>,
) -> Option<ReducedSourceTerm> {
    reduce_source_term_inner(
        term,
        scope,
        functor_definitions,
        substitutions,
        &mut BTreeSet::new(),
    )
}

fn reduce_source_term_inner(
    term: &SourceVariableTerm,
    scope: &ResolvedVariableScope,
    functor_definitions: &BTreeMap<SourceVariableBindingId, InlineFunctorDefinition>,
    substitutions: &BTreeMap<SourceVariableBindingId, ReducedSourceTerm>,
    active_definitions: &mut BTreeSet<SourceVariableBindingId>,
) -> Option<ReducedSourceTerm> {
    match term {
        SourceVariableTerm::Binding { reference, .. } => {
            let binding = scope
                .references()
                .iter()
                .find(|candidate| candidate.id() == *reference)
                .map(|reference| reference.binding())?;
            substitutions
                .get(&binding)
                .cloned()
                .or(Some(ReducedSourceTerm::Binding(binding)))
        }
        SourceVariableTerm::InlineFunctor {
            definition_reference,
            arguments,
            ..
        } => {
            let definition_binding = scope
                .references()
                .iter()
                .find(|candidate| candidate.id() == *definition_reference)
                .map(|reference| reference.binding())?;
            let definition = functor_definitions.get(&definition_binding)?;
            if definition.formals.len() != arguments.len()
                || !definition.captures.iter().all(|capture| {
                    scope
                        .bindings()
                        .iter()
                        .any(|binding| binding.id() == *capture)
                })
            {
                return None;
            }
            if !active_definitions.insert(definition_binding) {
                return None;
            }
            let arguments = arguments
                .iter()
                .map(|argument| {
                    reduce_source_term_inner(
                        argument,
                        scope,
                        functor_definitions,
                        substitutions,
                        active_definitions,
                    )
                })
                .collect::<Option<Vec<_>>>();
            let Some(arguments) = arguments else {
                active_definitions.remove(&definition_binding);
                return None;
            };
            let instantiated =
                instantiated_substitutions(substitutions, &definition.formals, arguments);
            let reduced = reduce_source_term_inner(
                &definition.body,
                scope,
                functor_definitions,
                &instantiated,
                active_definitions,
            );
            active_definitions.remove(&definition_binding);
            reduced
        }
        _ => None,
    }
}

fn instantiated_substitutions(
    substitutions: &BTreeMap<SourceVariableBindingId, ReducedSourceTerm>,
    formals: &[SourceVariableBindingId],
    arguments: Vec<ReducedSourceTerm>,
) -> BTreeMap<SourceVariableBindingId, ReducedSourceTerm> {
    let mut instantiated = substitutions.clone();
    for (formal, argument) in formals.iter().copied().zip(arguments) {
        instantiated.insert(formal, argument);
    }
    instantiated
}

fn reduced_formula_equality(
    formula: &SourceVariableFormula,
    scope: &ResolvedVariableScope,
    functor_definitions: &BTreeMap<SourceVariableBindingId, InlineFunctorDefinition>,
    predicate_definitions: &BTreeMap<SourceVariableBindingId, InlinePredicateDefinition>,
    substitutions: &BTreeMap<SourceVariableBindingId, ReducedSourceTerm>,
) -> Option<(ReducedSourceTerm, ReducedSourceTerm)> {
    reduced_formula_equality_inner(
        formula,
        scope,
        functor_definitions,
        predicate_definitions,
        substitutions,
        &mut BTreeSet::new(),
    )
}

fn reduced_formula_equality_inner(
    formula: &SourceVariableFormula,
    scope: &ResolvedVariableScope,
    functor_definitions: &BTreeMap<SourceVariableBindingId, InlineFunctorDefinition>,
    predicate_definitions: &BTreeMap<SourceVariableBindingId, InlinePredicateDefinition>,
    substitutions: &BTreeMap<SourceVariableBindingId, ReducedSourceTerm>,
    active_definitions: &mut BTreeSet<SourceVariableBindingId>,
) -> Option<(ReducedSourceTerm, ReducedSourceTerm)> {
    match formula {
        SourceVariableFormula::Equality { left, right, .. } => Some((
            reduce_source_term(left, scope, functor_definitions, substitutions)?,
            reduce_source_term(right, scope, functor_definitions, substitutions)?,
        )),
        SourceVariableFormula::InlinePredicate {
            definition_reference,
            arguments,
            ..
        } => {
            let definition_binding = scope
                .references()
                .iter()
                .find(|candidate| candidate.id() == *definition_reference)
                .map(|reference| reference.binding())?;
            let definition = predicate_definitions.get(&definition_binding)?;
            if definition.formals.len() != arguments.len()
                || !definition.captures.iter().all(|capture| {
                    scope
                        .bindings()
                        .iter()
                        .any(|binding| binding.id() == *capture)
                })
            {
                return None;
            }
            if !active_definitions.insert(definition_binding) {
                return None;
            }
            let arguments = arguments
                .iter()
                .map(|argument| {
                    reduce_source_term(argument, scope, functor_definitions, substitutions)
                })
                .collect::<Option<Vec<_>>>();
            let Some(arguments) = arguments else {
                active_definitions.remove(&definition_binding);
                return None;
            };
            let instantiated =
                instantiated_substitutions(substitutions, &definition.formals, arguments);
            let reduced = reduced_formula_equality_inner(
                &definition.body,
                scope,
                functor_definitions,
                predicate_definitions,
                &instantiated,
                active_definitions,
            );
            active_definitions.remove(&definition_binding);
            reduced
        }
        _ => None,
    }
}

fn formula_is_reflexive(
    formula: &SourceVariableFormula,
    scope: &ResolvedVariableScope,
    functor_definitions: &BTreeMap<SourceVariableBindingId, InlineFunctorDefinition>,
    predicate_definitions: &BTreeMap<SourceVariableBindingId, InlinePredicateDefinition>,
    substitutions: &BTreeMap<SourceVariableBindingId, ReducedSourceTerm>,
) -> bool {
    reduced_formula_equality(
        formula,
        scope,
        functor_definitions,
        predicate_definitions,
        substitutions,
    )
    .is_some_and(|(left, right)| left == right)
}

fn existential_body(
    thesis: Option<&SourceVariableFormula>,
    binding: SourceVariableBindingId,
) -> Option<SourceVariableFormula> {
    match thesis? {
        SourceVariableFormula::Exists {
            binding: thesis_binding,
            body,
            ..
        } if *thesis_binding == binding => Some((**body).clone()),
        _ => None,
    }
}

// A default is an original source type site, independently of lexical shadowing.
fn source_theorem_implicit_type_sites(
    source: &SurfaceResolvedArena,
    scope: &ResolvedVariableScope,
) -> Result<BTreeMap<ResolvedNodeId, ResolvedNodeId>, String> {
    let invalid = || "theorems.equality.unsupported_source_types".to_owned();
    if !scope
        .bindings()
        .iter()
        .any(|binding| binding.kind() == SourceVariableBindingKind::Quantifier)
    {
        return Ok(BTreeMap::new());
    }
    let hints = scope
        .bindings()
        .iter()
        .filter(|binding| binding.kind() == SourceVariableBindingKind::Reserve)
        .collect::<Vec<_>>();
    if hints.is_empty() {
        return Ok(BTreeMap::new());
    }
    let mut names = BTreeSet::new();
    let mut types = BTreeMap::new();
    for hint in &hints {
        if !names.insert(hint.spelling())
            || !hint.scope().path().is_empty()
            || !hint.declared_type().is_some_and(|ty| {
                matches!(
                    ty.radix(),
                    mizar_resolve::names::SourceVariableTypeRadix::Set
                        | mizar_resolve::names::SourceVariableTypeRadix::Object
                ) && ty.attributes().is_empty()
            })
        {
            return Err(invalid());
        }
        let name = source.resolved_node_for(hint.node()).ok_or_else(invalid)?;
        let mut segments = source
            .arena()
            .iter()
            .filter(|(_, row)| row.kind() == &K::ReserveSegment && row.children().contains(&name));
        let (_, segment) = segments.next().ok_or_else(invalid)?;
        if segments.next().is_some() {
            return Err(invalid());
        }
        let ty = *segment.children().last().ok_or_else(invalid)?;
        let row = source.arena().node(ty).ok_or_else(invalid)?;
        if row.kind() != &K::TypeExpression {
            return Err(invalid());
        }
        types.insert(name, ty);
    }
    for binder in scope.bindings().iter().filter(|binding| {
        matches!(
            binding.kind(),
            SourceVariableBindingKind::Quantifier | SourceVariableBindingKind::Let
        ) && binding.declared_type().is_none()
    }) {
        let mut matching = hints.iter().filter(|hint| {
            hint.spelling() == binder.spelling() && hint.range().end < binder.range().start
        });
        let hint = matching.next().ok_or_else(invalid)?;
        if matching.next().is_some() {
            return Err(invalid());
        }
        let ty = types[&source.resolved_node_for(hint.node()).ok_or_else(invalid)?];
        types.insert(
            source
                .resolved_node_for(binder.node())
                .ok_or_else(invalid)?,
            ty,
        );
    }
    Ok(types)
}

fn project_binding_env(
    scope: &ResolvedVariableScope,
) -> (BindingEnv, BTreeMap<SourceVariableBindingId, BindingId>) {
    let mut contexts = BindingContextTable::new();
    let mut bindings = BindingTable::new();
    let mut ids = Vec::new();
    let root = BindingContextId::new(0);

    for binding in scope.bindings() {
        let local = LocalTermBinding::new(
            binding.spelling(),
            binding.scope().clone(),
            binding.range(),
            binding.ordinal(),
        );
        let mut draft =
            BindingDraft::from_local_term(root, projected_binding_kind(binding.kind()), &local);
        if matches!(binding.kind(), SourceVariableBindingKind::Reserve) {
            draft.identity = BinderIdentity::ReservedVariable {
                spelling: binding.spelling().to_owned(),
                declaration_range: binding.range(),
            };
        }
        draft.captured = CapturedFreeVariables::new(
            binding
                .captures()
                .iter()
                .map(|capture| {
                    let captured = scope_binding(scope, *capture)
                        .expect("authenticated resolver capture must target a binding");
                    BinderIdentity::ResolverLocal {
                        scope: captured.scope().clone(),
                        ordinal: captured.ordinal(),
                        declaration_range: captured.range(),
                    }
                })
                .collect(),
        );
        let checker_id = bindings.insert(draft);
        ids.push((binding.id(), checker_id));
    }

    let visible = ids.iter().map(|(_, id)| *id).collect::<Vec<_>>();
    contexts.insert(BindingContextDraft {
        owner: BindingContextOwner::Module,
        parent: None,
        layer: BindingContextLayer::Module,
        lexical_scope: None,
        bindings: visible.clone(),
        visible_bindings: visible,
        recovery: BindingContextRecovery::Normal,
    });

    let binding_env = BindingEnv::try_new(BindingEnvParts {
        source_id: scope.source_id(),
        module_id: scope.module_id().clone(),
        contexts,
        bindings,
        diagnostics: BindingDiagnosticTable::new(),
    })
    .expect("authenticated resolver scope must project to a valid BindingEnv");
    (binding_env, ids.into_iter().collect())
}

fn projected_binding_kind(kind: SourceVariableBindingKind) -> BindingKind {
    match kind {
        SourceVariableBindingKind::Reserve => BindingKind::ReservedVariable,
        SourceVariableBindingKind::Quantifier => BindingKind::QuantifierBinder,
        SourceVariableBindingKind::Let => BindingKind::LetBinding,
        SourceVariableBindingKind::FunctionBinder => BindingKind::FunctionBinder,
        SourceVariableBindingKind::Set
        | SourceVariableBindingKind::Reconsider
        | SourceVariableBindingKind::NamedWitness => BindingKind::LocalAbbreviation,
        SourceVariableBindingKind::InlineFunctor | SourceVariableBindingKind::InlinePredicate => {
            BindingKind::LocalAbbreviation
        }
        SourceVariableBindingKind::InlineParameter => BindingKind::DefinitionParameter,
        SourceVariableBindingKind::ComprehensionGenerator => BindingKind::QuantifierBinder,
        SourceVariableBindingKind::GivenWitness | SourceVariableBindingKind::ConsiderWitness => {
            BindingKind::GivenWitness
        }
        _ => BindingKind::Generated,
    }
}

#[cfg(test)]
mod tests;
