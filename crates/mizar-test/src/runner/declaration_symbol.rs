use std::fs;
use std::path::Path;

use mizar_checker::{
    source_proof_local_declaration::{
        SourceProofLocalDeclarationError, SourceProofLocalDeclarationProducer,
    },
    typed_ast::{TypedArena, TypedAst, TypedAstParts},
};
use mizar_resolve::names::{
    SourceVariableBindingKind, SourceVariableScopeInput, SourceVariableScopeResolver,
};

#[cfg(test)]
use mizar_resolve::env::SourceContributionId;
use mizar_resolve::env::{
    ContributionKind, DefinitionKind, ExportStatus, NamespacePath, SymbolEnv, SymbolKind,
    Visibility,
};
use mizar_resolve::imports::{ImportPathCandidate, ImportPathFailureClass, ImportPathResolver};
#[cfg(test)]
use mizar_resolve::labels::{LabelProjection, LabelReferenceCandidate, LabelResolutionResult};
use mizar_resolve::labels::{
    LabelProjectionSource, LabelReferenceScope, LabelResolver, ProofLabelSourceCollector,
};
use mizar_resolve::module_index::{
    IndexedModuleId, ModuleIndexEntry, ModuleIndexInput, ModuleIndexLocation,
    WorkspaceStubModuleIndexProvider,
};
use mizar_resolve::resolved_ast::{
    LabelExpectation, LabelKind, LabelResolution, ModuleId, RecoveryState, SurfaceResolvedArena,
};
#[cfg(test)]
use mizar_resolve::resolved_ast::{LabelOriginPath, ReferenceSite, SemanticOrigin};
use mizar_session::{Edition, ModulePath, PackageId, SourceAnchor};
#[cfg(test)]
use mizar_session::{SourceId, SourceRange};
use mizar_syntax::{SurfaceAst, SurfaceNode, SurfaceNodeKind};

use crate::diagnostic::ValidationDiagnostic;
use crate::expectation::ExpectedOutcome;
use crate::harness::TestCase;

use super::shared::{FrontendRun, frontend_detail_keys, resolver_symbol_collection, run_frontend};
use super::type_elaboration::{
    assemble_empty_resolved_typed_ast, authenticated_local_declaration,
    source_proof_local_syntax_receiver, structural_child_ids,
    subtree_has_recovery_for_parse as subtree_has_recovery,
    surface_nodes_with_kind_for_parse as surface_nodes_with_kind,
};
use super::{DeclarationSymbolCaseResult, DeclarationSymbolCaseStatus};

pub(super) fn step5c6_synonym_detail_keys(
    ast: &SurfaceAst,
    module: &ModuleId,
    shells: &mizar_resolve::declarations::DeclarationShellSet,
    symbols: &SymbolEnv,
    resolver_keys: &[String],
) -> Option<Vec<String>> {
    use mizar_resolve::{
        declarations::{DeclarationShellCollector, DeclarationShellKind},
        symbols::{SignatureProjectionExtractor, SymbolDiagnosticClass},
    };
    if resolver_keys != ["declaration_symbol.notation.synonym_loci_mismatch"]
        || subtree_has_recovery(ast, ast.node(ast.root()?)?)
        || ast
            .nodes()
            .iter()
            .any(|node| node.range.source_id != ast.source_id)
    {
        return None;
    }
    let actual_shells = DeclarationShellCollector::new(ast, module).collect();
    let actual = SignatureProjectionExtractor::new(
        ast,
        &actual_shells,
        NamespacePath::new(module.path().as_str()),
    )
    .collect(module);
    let [diagnostic] = actual.diagnostics() else {
        return None;
    };
    if &actual_shells != shells
        || actual.env() != symbols
        || diagnostic.class() != SymbolDiagnosticClass::SynonymLociMismatch
    {
        return None;
    }
    let alias = shells.declaration(diagnostic.shell()?)?;
    let alias_node = ast.node(alias.node_id())?;
    let [original] = diagnostic.candidates() else {
        return None;
    };
    let target = symbols.definitions().by_symbol(original)?;
    let target_shell = shells
        .declarations()
        .iter()
        .find(|shell| target.origin().anchor() == &SourceAnchor::Range(shell.range()))?;
    let target_node = ast.node(target_shell.node_id())?;
    if alias.kind() != DeclarationShellKind::NotationAlias
        || diagnostic.range() != alias.range()
        || alias.range().start < target_shell.range().end
        || !authenticated_local_declaration(
            ast,
            module,
            shells,
            symbols,
            alias.node_id(),
            alias_node,
            DeclarationShellKind::NotationAlias,
            SymbolKind::Synonym,
            DefinitionKind::Synonym,
            true,
        )
        || !authenticated_local_declaration(
            ast,
            module,
            shells,
            symbols,
            target_shell.node_id(),
            target_node,
            DeclarationShellKind::FunctorDefinition,
            SymbolKind::Functor,
            DefinitionKind::Functor,
            true,
        )
    {
        return None;
    }
    let alias_entry = symbols.symbols().iter().find(|entry| {
        entry.kind() == SymbolKind::Synonym
            && entry.origin().anchor() == &SourceAnchor::Range(alias.range())
    })?;
    let contribution = symbols.contributions().get(target.contribution())?;
    let alias_definition = symbols.definitions().by_symbol(alias_entry.symbol())?;
    if contribution.module() != module
        || contribution.kind()
            != &(ContributionKind::LocalSource {
                source_id: ast.source_id,
            })
        || alias_entry.contribution() != target.contribution()
        || !contribution.effects().symbols().contains(original)
        || !contribution
            .effects()
            .symbols()
            .contains(alias_entry.symbol())
        || !contribution.effects().definitions().contains(&target.id())
        || !contribution
            .effects()
            .definitions()
            .contains(&alias_definition.id())
        || contribution.effects().diagnostics() != [diagnostic.id()]
    {
        return None;
    }
    Some(vec!["notation.synonym.loci_mismatch".to_owned()])
}

pub(super) fn run_declaration_symbol_case(
    workspace_root: &Path,
    case: &TestCase,
    ordinal: usize,
) -> DeclarationSymbolCaseResult {
    let output = run_frontend(workspace_root, case, ordinal);
    let actual = match output {
        Ok(output) => declaration_symbol_observation(workspace_root, case, output),
        Err(error) => DeclarationSymbolObservation {
            detail_keys: vec![format!("frontend_error:{error}")],
            payload_keys: Vec::new(),
        },
    };
    let expected_detail_keys = expected_declaration_symbol_detail_keys(case);
    let expected_payload_keys = expected_declaration_symbol_payload_keys(case);
    let status = if super::shared::detail_keys_match(
        case.expectation.expected_outcome,
        &actual.detail_keys,
        &expected_detail_keys,
    ) && (case.expectation.expected_outcome != ExpectedOutcome::Pass
        || case.expectation.declaration_symbol_payloads.is_empty()
        || actual.payload_keys == expected_payload_keys)
    {
        DeclarationSymbolCaseStatus::Passed
    } else {
        DeclarationSymbolCaseStatus::Failed
    };

    DeclarationSymbolCaseResult {
        id: case.id.clone(),
        expectation_path: case.expectation_path.clone(),
        status,
        actual_detail_keys: actual.detail_keys,
        actual_payload_keys: actual.payload_keys,
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct DeclarationSymbolObservation {
    detail_keys: Vec<String>,
    payload_keys: Vec<String>,
}

fn declaration_symbol_observation(
    workspace_root: &Path,
    case: &TestCase,
    output: FrontendRun,
) -> DeclarationSymbolObservation {
    let frontend_diagnostic_keys = frontend_detail_keys(case, &output.diagnostics);
    if !frontend_diagnostic_keys.is_empty() {
        return DeclarationSymbolObservation {
            detail_keys: frontend_diagnostic_keys,
            payload_keys: Vec::new(),
        };
    }

    let Some(ast) = output.ast else {
        return DeclarationSymbolObservation {
            detail_keys: vec!["declaration_symbol.no_ast".to_owned()],
            payload_keys: Vec::new(),
        };
    };
    let resolver = resolver_symbol_collection(workspace_root, case, &ast);
    if matches!(
        case.expectation.domain.as_str(),
        "modules.import" | "modules.visibility"
    ) {
        return module_semantics_observation(
            workspace_root,
            &case.expectation.domain,
            &ast,
            &resolver,
        );
    }
    if let Some(detail) = source_proof_label_confinement_detail(
        &output.source_text,
        &ast,
        &resolver.module,
        &resolver.env,
    ) {
        let detail_key =
            if resolver.detail_keys.is_empty() && case.expectation.diagnostic_codes.is_empty() {
                detail
            } else {
                PROOF_LABEL_SCOPE_INPUT_DETAIL
            };
        return DeclarationSymbolObservation {
            detail_keys: vec![detail_key.to_owned()],
            payload_keys: Vec::new(),
        };
    }
    if case.expectation.domain == "checker.proof_local_bindings" && resolver.detail_keys.is_empty()
    {
        let invalid = || SourceProofLocalDeclarationError::DependencyMismatch.to_string();
        let projection = (|| -> Result<Vec<String>, String> {
            let original =
                source_proof_local_syntax_receiver(&ast, &resolver.module, &output.source_text)
                    .ok_or_else(invalid)?;
            let native =
                SurfaceResolvedArena::lower(&ast, &resolver.module).map_err(|_| invalid())?;
            let scope = SourceVariableScopeResolver::resolve_proof_bindings(
                SourceVariableScopeInput::new(&ast, &resolver.module, &resolver.env),
            )
            .map_err(|error| {
                error
                    .detail_key()
                    .map(str::to_owned)
                    .unwrap_or_else(invalid)
            })?;
            let handoff = SourceProofLocalDeclarationProducer::build_bindings(
                &original,
                &native,
                &resolver.env,
                &scope,
            )
            .map_err(|_| invalid())?;
            let typed = TypedAst::try_new(TypedAstParts {
                source_id: ast.source_id,
                module_id: resolver.module.clone(),
                resolved_root: None,
                source_context: None,
                source_type: None,
                source_attribute: None,
                nodes: TypedArena::try_new(None, Vec::new()).map_err(|_| invalid())?,
                contexts: Default::default(),
                types: Default::default(),
                facts: Default::default(),
                coercions: Default::default(),
                initial_obligations: Default::default(),
                diagnostics: Default::default(),
            })
            .map_err(|_| invalid())?
            .with_source_proof_local_binding(handoff)
            .map_err(|_| invalid())?;
            let resolved =
                assemble_empty_resolved_typed_ast(&typed, Vec::new()).map_err(|_| invalid())?;
            let handoff = resolved.source_proof_local_binding().ok_or_else(invalid)?;
            let scope = handoff.scope();
            let rows = handoff
                .source()
                .source_node_entries()
                .ok_or_else(invalid)?
                .collect::<Vec<_>>();
            let mut payloads = Vec::new();
            for binding in scope.bindings() {
                let path = binding
                    .scope()
                    .path()
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(",");
                payloads.push(format!(
                    "declaration_symbol.proof_local.binding.{}.{:?}.{}.scope=[{}].ordinal={}",
                    binding.id().index(),
                    binding.kind(),
                    declaration_symbol_payload_component(binding.spelling()),
                    path,
                    binding.ordinal()
                ));
                let entry = handoff
                    .binding_env()
                    .bindings()
                    .iter()
                    .find(|(_, entry)| entry.declaration_range == binding.range())
                    .ok_or_else(invalid)?
                    .1;
                for captured in entry.captured.identities() {
                    let target = handoff
                        .binding_env()
                        .bindings()
                        .iter()
                        .find(|(_, candidate)| &candidate.identity == captured)
                        .ok_or_else(invalid)?
                        .1;
                    let target = scope
                        .bindings()
                        .iter()
                        .find(|candidate| candidate.range() == target.declaration_range)
                        .ok_or_else(invalid)?;
                    payloads.push(format!(
                        "declaration_symbol.proof_local.capture.{}.{}",
                        binding.id().index(),
                        target.id().index()
                    ));
                }
            }
            for reference in scope.references() {
                let site = native
                    .resolved_node_for(reference.node())
                    .ok_or_else(invalid)?;
                let mut node = rows
                    .iter()
                    .copied()
                    .find(|row| row.site() == site)
                    .ok_or_else(invalid)?;
                let mut owner = None;
                while let Some(parent) = node.parent() {
                    node = rows
                        .iter()
                        .copied()
                        .find(|row| row.site() == parent)
                        .ok_or_else(invalid)?;
                    if matches!(
                        node.kind(),
                        SurfaceNodeKind::Equating | SurfaceNodeKind::Witness
                    ) {
                        owner = scope
                            .bindings()
                            .iter()
                            .find(|binding| {
                                matches!(
                                    binding.kind(),
                                    SourceVariableBindingKind::Set
                                        | SourceVariableBindingKind::NamedWitness
                                ) && rows.iter().any(|row| {
                                    row.range() == binding.range()
                                        && row.parent() == Some(node.site())
                                })
                            })
                            .map(|binding| binding.id().index());
                        break;
                    }
                }
                let path = reference
                    .scope()
                    .path()
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(",");
                let owner = owner
                    .map(|id| id.to_string())
                    .unwrap_or_else(|| "none".to_owned());
                payloads.push(format!("declaration_symbol.proof_local.reference.{}.target={}.scope=[{}].ordinal={}.rhs={}",
                    reference.id().index(), reference.binding().index(), path, reference.ordinal(), owner));
            }
            payloads.sort();
            Ok(payloads)
        })();
        return match projection {
            Ok(payload_keys) => DeclarationSymbolObservation {
                detail_keys: Vec::new(),
                payload_keys,
            },
            Err(detail) => DeclarationSymbolObservation {
                detail_keys: vec![detail],
                payload_keys: Vec::new(),
            },
        };
    }
    let payload_keys = if resolver.detail_keys.is_empty() {
        declaration_symbol_payload_keys(&resolver.env)
    } else {
        Vec::new()
    };
    DeclarationSymbolObservation {
        detail_keys: resolver.detail_keys,
        payload_keys,
    }
}

const MODULE_SEMANTICS_INPUT_DETAIL: &str = "declaration_symbol.module_semantics.input";
const PRIVATE_THEOREM_INPUT_DETAIL: &str = "declaration_symbol.private_theorem.input";

fn module_semantics_observation(
    workspace_root: &Path,
    domain: &str,
    ast: &SurfaceAst,
    resolver: &super::shared::ResolverSymbolCollection,
) -> DeclarationSymbolObservation {
    if !resolver.detail_keys.is_empty() {
        return DeclarationSymbolObservation {
            detail_keys: resolver.detail_keys.clone(),
            payload_keys: Vec::new(),
        };
    }
    let input_detail = if domain == "modules.visibility" {
        PRIVATE_THEOREM_INPUT_DETAIL
    } else {
        MODULE_SEMANTICS_INPUT_DETAIL
    };
    let Some(candidates) = ImportPathCandidate::from_surface_ast(ast) else {
        return DeclarationSymbolObservation {
            detail_keys: vec![input_detail.to_owned()],
            payload_keys: Vec::new(),
        };
    };
    if domain == "modules.visibility" {
        if candidates.is_empty()
            && private_theorem_is_valid(ast, &resolver.module, &resolver.shells, &resolver.env)
        {
            return DeclarationSymbolObservation::default();
        }
        return DeclarationSymbolObservation {
            detail_keys: vec![PRIVATE_THEOREM_INPUT_DETAIL.to_owned()],
            payload_keys: Vec::new(),
        };
    }
    if candidates.is_empty() {
        return DeclarationSymbolObservation {
            detail_keys: vec![MODULE_SEMANTICS_INPUT_DETAIL.to_owned()],
            payload_keys: Vec::new(),
        };
    }
    let Some(provider) = fixture_module_index(workspace_root) else {
        return DeclarationSymbolObservation {
            detail_keys: vec![MODULE_SEMANTICS_INPUT_DETAIL.to_owned()],
            payload_keys: Vec::new(),
        };
    };
    let resolution = ImportPathResolver::new(ModuleIndexInput::new(&provider))
        .resolve(&resolver.module, &candidates);
    if let Some(unresolved) = resolution.unresolved().first() {
        let detail = match unresolved.class() {
            ImportPathFailureClass::DuplicateAlias => "modules.import.duplicate_alias",
            ImportPathFailureClass::UnknownModule => "modules.import.unknown_module",
            _ => MODULE_SEMANTICS_INPUT_DETAIL,
        };
        return DeclarationSymbolObservation {
            detail_keys: vec![detail.to_owned()],
            payload_keys: Vec::new(),
        };
    }
    if resolution.resolved().is_empty() {
        return DeclarationSymbolObservation {
            detail_keys: vec![MODULE_SEMANTICS_INPUT_DETAIL.to_owned()],
            payload_keys: Vec::new(),
        };
    }
    DeclarationSymbolObservation::default()
}

fn fixture_module_index(workspace_root: &Path) -> Option<WorkspaceStubModuleIndexProvider> {
    const FIXTURES: &[(&str, &str)] = &[
        ("parser.type_fixtures", "parser/type_fixtures.miz"),
        (
            "parser.nested_capture_fixtures",
            "parser/nested_capture_fixtures.miz",
        ),
    ];
    let package = PackageId::new("mizar-test-corpus");
    let mut modules = Vec::new();
    let source_root = workspace_root.join("crates/mizar-test/tests/testdata");
    for (module, relative_path) in FIXTURES {
        let path = source_root.join(relative_path);
        if !path.is_file() || fs::read_to_string(&path).is_err() {
            return None;
        }
        let module_path = ModulePath::new(*module);
        let normalized_path = path.to_string_lossy().into_owned();
        modules.push(ModuleIndexEntry {
            module: IndexedModuleId::new(package.clone(), module_path.clone()),
            package_id: package.clone(),
            module_path,
            location: ModuleIndexLocation::WorkspaceFile {
                source_root: source_root.to_string_lossy().into_owned(),
                normalized_path,
                source_relative_path: (*relative_path).to_owned(),
            },
            edition: Edition::new("2026"),
        });
    }
    Some(WorkspaceStubModuleIndexProvider::new(
        Vec::new(),
        Vec::new(),
        modules,
        Vec::new(),
    ))
}

fn direct_token_text(ast: &SurfaceAst, node: &SurfaceNode) -> Option<String> {
    node.children
        .iter()
        .find_map(|child_id| ast.node(*child_id).and_then(SurfaceNode::token_text))
        .map(str::to_owned)
}

pub(super) fn private_theorem_is_valid(
    ast: &SurfaceAst,
    module: &ModuleId,
    shells: &mizar_resolve::declarations::DeclarationShellSet,
    env: &SymbolEnv,
) -> bool {
    if env.module_id() != module || ast.node_views().any(|node| node.is_recovered()) {
        return false;
    }
    let private_theorems = surface_nodes_with_kind(ast, SurfaceNodeKind::VisibleItem)
        .into_iter()
        .filter_map(|(_, visible)| {
            let children = structural_child_ids(ast, visible);
            if children.len() != 2
                || !matches!(
                    ast.node(children[0])?.kind,
                    SurfaceNodeKind::VisibilityMarker
                )
            {
                return None;
            }
            let marker = ast.node(children[0])?;
            if direct_token_text(ast, marker)?.as_str() != "private" {
                return None;
            }
            let theorem_id = children[1];
            let theorem = ast.node(theorem_id)?;
            matches!(theorem.kind, SurfaceNodeKind::TheoremItem).then_some((theorem_id, theorem))
        })
        .collect::<Vec<_>>();
    let [(theorem_id, theorem)] = private_theorems.as_slice() else {
        return false;
    };
    if !authenticated_local_declaration(
        ast,
        module,
        shells,
        env,
        *theorem_id,
        theorem,
        mizar_resolve::declarations::DeclarationShellKind::Theorem,
        SymbolKind::Theorem,
        DefinitionKind::Theorem,
        true,
    ) {
        return false;
    }
    let Some(owner_name) = theorem
        .children
        .get(1)
        .and_then(|child_id| ast.node(*child_id))
        .and_then(SurfaceNode::token_text)
        .map(str::to_owned)
    else {
        return false;
    };
    let Some(symbol) = env.symbols().iter().find(|entry| {
        entry.kind() == SymbolKind::Theorem
            && entry.symbol().module() == module
            && entry.namespace() == &NamespacePath::new(module.path().as_str())
            && entry.primary_spelling() == owner_name
            && entry.origin().source_id() == ast.source_id
            && entry.origin().module_id() == module
            && entry.origin().anchor() == &SourceAnchor::Range(theorem.range)
    }) else {
        return false;
    };
    if symbol.visibility() != Visibility::Private
        || symbol.export_status() != ExportStatus::LocalOnly
    {
        return false;
    }
    let Some(contribution) = env.contributions().get(symbol.contribution()) else {
        return false;
    };
    if contribution.module() != module
        || !matches!(contribution.kind(), ContributionKind::LocalSource { source_id } if *source_id == ast.source_id)
    {
        return false;
    }
    let Ok(resolved) = SurfaceResolvedArena::lower(ast, module) else {
        return false;
    };
    let Ok(collection) = ProofLabelSourceCollector::new(
        ast,
        module,
        NamespacePath::new(module.path().as_str()),
        contribution.id(),
        &resolved,
    )
    .and_then(|collector| collector.collect_with_theorem_owners(env)) else {
        return false;
    };
    let [reference] = collection.references() else {
        return false;
    };
    if collection
        .projections()
        .iter()
        .any(|projection| projection.kind() != LabelKind::Theorem)
        || surface_nodes_with_kind(ast, SurfaceNodeKind::Reference).len() != 1
        || reference.site().spelling() != owner_name
        || theorem.range.end > reference.site().range().start
    {
        return false;
    }
    let mut owners = collection.projections().iter().filter(|projection| {
        projection.primary_spelling() == owner_name
            && theorem
                .children
                .get(1)
                .and_then(|id| ast.node(*id))
                .is_some_and(|name| projection.declaration_range() == name.range)
            && projection.visibility() == Visibility::Private
            && projection.export_status() == ExportStatus::LocalOnly
            && projection.contribution() == symbol.contribution()
            && projection.origin().source_id() == ast.source_id
            && projection.origin().module_id() == module
    });
    let Some(owner) = owners.next() else {
        return false;
    };
    if owners.next().is_some() {
        return false;
    }
    let resolution = LabelResolver::new(collection.projections()).resolve(
        module,
        &NamespacePath::new(module.path().as_str()),
        collection.references(),
    );
    let Some((_, entry)) = resolution.table().iter().next() else {
        return false;
    };
    matches!(
        entry.resolution(),
        LabelResolution::Resolved(resolved) if resolved.kind() == LabelKind::Theorem
            && resolved.origin() == owner.origin_path()
    )
}

const PROOF_LABEL_SCOPE_INPUT_DETAIL: &str = "declaration_symbol.label.proof_scope_input";
const PROOF_LABEL_SCOPE_CONFINEMENT_DETAIL: &str =
    "declaration_symbol.label.proof_scope_confinement";

pub(in crate::runner) fn source_proof_label_confinement_detail(
    source_text: &str,
    ast: &SurfaceAst,
    module: &ModuleId,
    env: &SymbolEnv,
) -> Option<&'static str> {
    use SurfaceNodeKind::{
        CompactStatement, CompilationUnit, ConclusionStatement, FormulaConstant, FormulaExpression,
        ItemList, JustificationClause, ProofBlock, Proposition, Reference, ReferenceList, Root,
        TheoremItem,
    };
    use mizar_resolve::declarations::DeclarationShellCollector;
    use mizar_resolve::symbols::SignatureProjectionExtractor;
    use mizar_syntax::SurfaceFormulaConstant::Thesis;
    let count =
        |kind: &SurfaceNodeKind| ast.nodes().iter().filter(|node| &node.kind == kind).count();
    if count(&TheoremItem) != 1
        || count(&CompactStatement) != 1
        || count(&Reference) != 1
        || count(&SurfaceNodeKind::ImportItem) != 0
    {
        return None;
    }
    let input = Some(PROOF_LABEL_SCOPE_INPUT_DETAIL);
    if ast.canonical_bytes().is_none()
        || ast.expression_root().is_some()
        || ast.node_views().any(|node| {
            node.is_recovered()
                || node.range().source_id != ast.source_id
                || source_text
                    .get(node.range().start..node.range().end)
                    .is_none()
                || ast.range_contains_child_ranges(node.id()) != Some(true)
        })
    {
        return input;
    }
    let preprocessed = mizar_lexer::preprocess_source_for_lexing(source_text);
    if !preprocessed.diagnostics.is_empty() {
        return input;
    }
    let Ok(raw) = mizar_lexer::scan_raw(&preprocessed.lexical_text) else {
        return input;
    };
    let Ok(lexical_env) = mizar_lexer::build_lexical_environment(&[], &[]) else {
        return input;
    };
    let scopes = mizar_lexer::build_scope_skeleton(&raw);
    let tokens = mizar_lexer::disambiguate(
        &raw,
        &lexical_env,
        &mizar_lexer::ParserLexContext::general(),
        &scopes,
    );
    if !tokens.diagnostics().is_empty() || tokens.tokens().len() != ast.token_nodes().len() {
        return input;
    }
    for (actual, supplied) in tokens.tokens().iter().zip(ast.token_views()) {
        let Some(supplied_token) = supplied.as_token() else {
            return input;
        };
        let kind = match actual.kind() {
            mizar_lexer::TokenKind::Identifier => mizar_syntax::SurfaceTokenKind::Identifier,
            mizar_lexer::TokenKind::ReservedWord => mizar_syntax::SurfaceTokenKind::ReservedWord,
            mizar_lexer::TokenKind::ReservedSymbol => {
                mizar_syntax::SurfaceTokenKind::ReservedSymbol
            }
            _ => return input,
        };
        let Some(ranges) = preprocessed
            .preprocess_map
            .source_ranges_for_lexical(actual.span())
        else {
            return input;
        };
        let [range] = ranges.as_slice() else {
            return input;
        };
        if supplied_token.kind != kind
            || supplied_token.text.as_ref() != actual.lexeme()
            || supplied.range().start != range.start
            || supplied.range().end != range.end
            || source_text.get(range.start..range.end) != Some(actual.lexeme())
        {
            return input;
        }
    }
    let prefix = [
        (Root, 1),
        (CompilationUnit, 1),
        (ItemList, 1),
        (TheoremItem, 2),
        (FormulaExpression, 1),
        (FormulaConstant(Thesis), 0),
        (ProofBlock, 2),
        (ConclusionStatement, 2),
        (Proposition, 1),
        (FormulaExpression, 1),
        (FormulaConstant(Thesis), 0),
        (ProofBlock, 2),
        (CompactStatement, 2),
        (Proposition, 1),
        (FormulaExpression, 1),
        (FormulaConstant(Thesis), 0),
        (ProofBlock, 1),
        (ConclusionStatement, 1),
        (Proposition, 1),
        (FormulaExpression, 1),
        (FormulaConstant(Thesis), 0),
        (ConclusionStatement, 1),
        (Proposition, 1),
        (FormulaExpression, 1),
        (FormulaConstant(Thesis), 0),
    ];
    let citation = [
        (ConclusionStatement, 2),
        (Proposition, 1),
        (FormulaExpression, 1),
        (FormulaConstant(Thesis), 0),
        (JustificationClause, 1),
        (ReferenceList, 1),
        (Reference, 0),
    ];
    let sibling = [
        (ConclusionStatement, 2),
        (Proposition, 1),
        (FormulaExpression, 1),
        (FormulaConstant(Thesis), 0),
        (ProofBlock, 1),
    ];
    let mut topology = Vec::new();
    let mut pending = vec![ast.root()?];
    while let Some(id) = pending.pop() {
        let node = ast.node(id)?;
        let children = structural_child_ids(ast, node);
        topology.push((node.kind.clone(), children.len()));
        pending.extend(children.into_iter().rev());
    }
    if !topology.starts_with(&prefix) {
        return None;
    }
    let tail = &topology[prefix.len()..];
    if tail != citation && !(tail.starts_with(&sibling) && tail[sibling.len()..] == citation) {
        return None;
    }
    use mizar_syntax::SurfaceTokenKind::{ReservedSymbol, ReservedWord};
    let mut owned_tokens = Vec::new();
    let mut labelled_propositions = 0;
    for node in ast
        .node_views()
        .filter(|node| !matches!(node.kind(), Root | SurfaceNodeKind::Token(_)))
    {
        let children = node.child_views().collect::<Vec<_>>();
        if children
            .windows(2)
            .any(|pair| pair[0].range().end > pair[1].range().start)
            || children
                .first()
                .zip(children.last())
                .is_none_or(|(first, last)| {
                    first.range().start != node.range().start
                        || last.range().end != node.range().end
                })
        {
            return input;
        }
        let tokens = children
            .iter()
            .filter_map(|child| child.as_token())
            .collect::<Vec<_>>();
        owned_tokens.extend(
            children
                .iter()
                .filter(|child| child.as_token().is_some())
                .map(|child| child.id()),
        );
        let token_is = |index: usize, kind, text: &str| {
            tokens
                .get(index)
                .is_some_and(|token| token.kind == kind && token.text.as_ref() == text)
        };
        // The collector authenticates owner/proof/label/by/reference markers;
        // these counts and the remaining leaf/statement roles close their membership.
        let normal = match node.kind() {
            FormulaConstant(Thesis) => tokens.len() == 1 && token_is(0, ReservedWord, "thesis"),
            ConclusionStatement => {
                tokens.len() == 2
                    && token_is(0, ReservedWord, "thus")
                    && token_is(1, ReservedSymbol, ";")
            }
            TheoremItem => tokens.len() == 4 && token_is(3, ReservedSymbol, ";"),
            CompactStatement => tokens.len() == 1 && token_is(0, ReservedSymbol, ";"),
            ProofBlock => tokens.len() == 2,
            Proposition => {
                labelled_propositions += usize::from(tokens.len() == 2);
                tokens.is_empty() || tokens.len() == 2
            }
            JustificationClause | Reference => tokens.len() == 1,
            CompilationUnit | ItemList | FormulaExpression | ReferenceList => tokens.is_empty(),
            _ => false,
        };
        if !normal {
            return input;
        }
    }
    owned_tokens.sort();
    if owned_tokens != ast.token_nodes() || labelled_propositions != 1 {
        return input;
    }
    let namespace = NamespacePath::new(module.path().as_str());
    let shells = DeclarationShellCollector::new(ast, module).collect();
    let replay = SignatureProjectionExtractor::new(ast, &shells, namespace.clone()).collect(module);
    if !replay.diagnostics().is_empty() || &replay.into_env() != env {
        return input;
    }
    let contributions = env.contributions().iter().collect::<Vec<_>>();
    let [contribution] = contributions.as_slice() else {
        return input;
    };
    if contribution.module() != module
        || !matches!(contribution.kind(), ContributionKind::LocalSource { source_id } if *source_id == ast.source_id)
    {
        return input;
    }
    let Ok(resolved) = SurfaceResolvedArena::lower(ast, module) else {
        return input;
    };
    let Ok(collector) = ProofLabelSourceCollector::new(
        ast,
        module,
        namespace.clone(),
        contribution.id(),
        &resolved,
    ) else {
        return input;
    };
    let Ok(collection) = collector.collect() else {
        return input;
    };
    let [projection] = collection.projections() else {
        return input;
    };
    let [reference] = collection.references() else {
        return input;
    };
    if projection.primary_spelling() != reference.site().spelling() {
        return None;
    }
    let LabelProjectionSource::CurrentModule {
        visible_after_ordinal,
        proof_scope: Some(_),
    } = projection.source()
    else {
        return input;
    };
    if *visible_after_ordinal >= reference.ordinal() {
        return None;
    }
    if projection.kind() != LabelKind::ProofStep
        || projection.visibility() != Visibility::Private
        || projection.export_status() != ExportStatus::LocalOnly
        || projection.module() != module
        || projection.namespace() != &namespace
        || projection.contribution() != contribution.id()
        || projection.origin().source_id() != ast.source_id
        || projection.origin().module_id() != module
        || projection.origin().anchor() != &SourceAnchor::Range(projection.declaration_range())
        || projection.origin().is_recovered()
        || reference.origin().is_recovered()
        || reference.origin().source_id() != ast.source_id
        || reference.origin().module_id() != module
        || reference.origin().anchor() != &SourceAnchor::Range(reference.site().range())
        || reference.expectation() != LabelExpectation::ProofOrTheorem
        || !matches!(
            reference.scope(),
            LabelReferenceScope::Unqualified {
                proof_scope: Some(_)
            }
        )
    {
        return input;
    }
    let result = LabelResolver::new(collection.projections()).resolve(
        module,
        &namespace,
        collection.references(),
    );
    let [id] = result.ids() else {
        return input;
    };
    let Some(entry) = result.table().get(*id) else {
        return input;
    };
    if result.index().len() != 1
        || result.table().len() != 1
        || !result.diagnostics().is_empty()
        || entry.site() != reference.site()
        || entry.origin() != reference.origin()
        || entry.recovery() != RecoveryState::Normal
    {
        return input;
    }
    match entry.resolution() {
        LabelResolution::Unresolved(unresolved)
            if unresolved.spelling() == reference.site().spelling()
                && unresolved.range() == reference.site().range()
                && unresolved.expectation() == reference.expectation() =>
        {
            Some(PROOF_LABEL_SCOPE_CONFINEMENT_DETAIL)
        }
        LabelResolution::Resolved(_) => None,
        _ => input,
    }
}

#[cfg(test)]
const PROOF_LABEL_INNER_TO_OUTER_SOURCE: &str = "theorem ProofLabelInnerToOuterConfinement: thesis proof\n  thus thesis proof\n    A: thesis proof\n      thus thesis;\n    end;\n    thus thesis;\n  end;\n  thus thesis by A;\nend;\n";
#[cfg(test)]
const PROOF_LABEL_SIBLING_SOURCE: &str = "theorem ProofLabelSiblingConfinement: thesis proof\n  thus thesis proof\n    A: thesis proof\n      thus thesis;\n    end;\n    thus thesis;\n  end;\n  thus thesis proof\n    thus thesis by A;\n  end;\nend;\n";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg(test)]
struct ProofLabelConfinementProfile {
    node_count: usize,
    root: usize,
    root_end: usize,
    dense_profile_hash: u64,
    owner: &'static str,
    declaration_start: usize,
    declaration_end: usize,
    projection_path: &'static [u32],
    reference_node: usize,
    reference_start: usize,
    reference_end: usize,
    reference_ordinal: usize,
    reference_scope: &'static [u32],
    reference_path: &'static [u32],
}

#[cfg(test)]
const PROOF_LABEL_INNER_TO_OUTER_PROFILE: ProofLabelConfinementProfile =
    ProofLabelConfinementProfile {
        node_count: 61,
        root: 60,
        root_end: 172,
        dense_profile_hash: 0x05f4_763c_ffe3_248b,
        owner: "ProofLabelInnerToOuterConfinement",
        declaration_start: 80,
        declaration_end: 81,
        projection_path: &[57, 42, 8],
        reference_node: 52,
        reference_start: 165,
        reference_end: 166,
        reference_ordinal: 5,
        reference_scope: &[0],
        reference_path: &[57, 55, 52],
    };

#[cfg(test)]
const PROOF_LABEL_SIBLING_PROFILE: ProofLabelConfinementProfile = ProofLabelConfinementProfile {
    node_count: 71,
    root: 70,
    root_end: 196,
    dense_profile_hash: 0x1226_7d7f_52fa_e5a8,
    owner: "ProofLabelSiblingConfinement",
    declaration_start: 75,
    declaration_end: 76,
    projection_path: &[67, 47, 8],
    reference_node: 60,
    reference_start: 182,
    reference_end: 183,
    reference_ordinal: 6,
    reference_scope: &[0, 1],
    reference_path: &[67, 63, 60],
};

#[cfg(test)]
fn proof_label_confinement_profile(
    source_text: &str,
    ast: &SurfaceAst,
) -> Option<&'static ProofLabelConfinementProfile> {
    let profile = match source_text {
        PROOF_LABEL_INNER_TO_OUTER_SOURCE => &PROOF_LABEL_INNER_TO_OUTER_PROFILE,
        PROOF_LABEL_SIBLING_SOURCE => &PROOF_LABEL_SIBLING_PROFILE,
        _ => return None,
    };
    let root = ast.root_view()?;
    if ast.nodes().len() != profile.node_count
        || root.id().index() != profile.root
        || root.range().source_id != ast.source_id
        || root.range().start != 0
        || root.range().end != profile.root_end
        || ast.node_views().any(|node| {
            node.is_recovered()
                || node.range().source_id != ast.source_id
                || node
                    .children()
                    .iter()
                    .any(|child| child.index() >= profile.node_count)
        })
        || proof_label_dense_profile_hash(ast) != profile.dense_profile_hash
    {
        return None;
    }
    Some(profile)
}

#[cfg(test)]
fn proof_label_dense_profile_hash(ast: &SurfaceAst) -> u64 {
    const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

    fn push_bytes(hash: &mut u64, bytes: &[u8]) {
        for byte in bytes {
            *hash ^= u64::from(*byte);
            *hash = hash.wrapping_mul(FNV_PRIME);
        }
    }

    fn push_usize(hash: &mut u64, value: usize) {
        push_bytes(hash, &(value as u64).to_le_bytes());
    }

    let mut hash = FNV_OFFSET;
    match ast.root() {
        Some(root) => {
            push_bytes(&mut hash, &[1]);
            push_usize(&mut hash, root.index());
        }
        None => push_bytes(&mut hash, &[0]),
    }
    match ast.expression_root() {
        Some(root) => {
            push_bytes(&mut hash, &[1]);
            push_usize(&mut hash, root.index());
        }
        None => push_bytes(&mut hash, &[0]),
    }
    for node in ast.node_views() {
        push_usize(&mut hash, node.id().index());
        push_bytes(&mut hash, format!("{:?}", node.kind()).as_bytes());
        push_bytes(&mut hash, &[0xff]);
        push_usize(&mut hash, node.range().start);
        push_usize(&mut hash, node.range().end);
        push_bytes(&mut hash, &[u8::from(node.is_recovered())]);
        push_usize(&mut hash, node.children().len());
        for child in node.children() {
            push_usize(&mut hash, child.index());
        }
    }
    push_usize(&mut hash, ast.token_nodes().len());
    for token in ast.token_nodes() {
        push_usize(&mut hash, token.index());
    }
    hash
}

#[cfg(test)]
pub(super) fn proof_label_dense_profile_hash_for_test(ast: &SurfaceAst) -> u64 {
    proof_label_dense_profile_hash(ast)
}

#[cfg(test)]
pub(super) fn proof_label_confinement_profile_for_test(
    source_text: &str,
    ast: &SurfaceAst,
) -> bool {
    proof_label_confinement_profile(source_text, ast).is_some()
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg(test)]
struct ProofLabelInputProfile {
    env_module: ModuleId,
    symbol_count: usize,
    label_count: usize,
    definition_count: usize,
    contribution_count: usize,
    import_count: usize,
    contributions: Vec<ProofLabelContributionProfile>,
}

#[cfg(test)]
impl ProofLabelInputProfile {
    fn from_env(env: &SymbolEnv) -> Self {
        Self {
            env_module: env.module_id().clone(),
            symbol_count: env.symbols().len(),
            label_count: env.labels().len(),
            definition_count: env.definitions().len(),
            contribution_count: env.contributions().len(),
            import_count: env.imports().len(),
            contributions: env
                .contributions()
                .iter()
                .map(|contribution| ProofLabelContributionProfile {
                    id: contribution.id().index(),
                    module: contribution.module().clone(),
                    kind: match contribution.kind() {
                        ContributionKind::LocalSource { source_id } => {
                            ProofLabelContributionKind::Local(*source_id)
                        }
                        ContributionKind::ImportedSource { source_id } => {
                            ProofLabelContributionKind::Imported(*source_id)
                        }
                        ContributionKind::Summary { .. } => ProofLabelContributionKind::Summary,
                        ContributionKind::Builtin { .. } => ProofLabelContributionKind::Builtin,
                        _ => ProofLabelContributionKind::Unknown,
                    },
                })
                .collect(),
        }
    }

    fn matches(&self, source_id: SourceId, module: &ModuleId) -> bool {
        let [contribution] = self.contributions.as_slice() else {
            return false;
        };
        self.env_module == *module
            && self.symbol_count == 1
            && self.label_count == 0
            && self.definition_count == 1
            && self.contribution_count == 1
            && self.import_count == 0
            && contribution.id == 0
            && contribution.module == *module
            && contribution.kind == ProofLabelContributionKind::Local(source_id)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg(test)]
struct ProofLabelContributionProfile {
    id: usize,
    module: ModuleId,
    kind: ProofLabelContributionKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg(test)]
enum ProofLabelContributionKind {
    Local(SourceId),
    Imported(SourceId),
    Summary,
    Builtin,
    Unknown,
}

#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ProofLabelConfinementMutation {
    None,
    EnvironmentModule,
    SymbolCount,
    LabelCount,
    DefinitionCount,
    NoContribution,
    MultipleContributions,
    ImportCount,
    ContributionId,
    ContributionImported,
    ContributionSummary,
    ContributionBuiltin,
    ContributionModule,
    ContributionSource,
    ProjectionExtra,
    ProjectionOriginPath,
    ProjectionModule,
    ProjectionNamespace,
    ProjectionSpelling,
    ProjectionKind,
    ProjectionVisibility,
    ProjectionExportStatus,
    ProjectionRange,
    ProjectionOriginSource,
    ProjectionOriginModule,
    ProjectionOriginAnchor,
    ProjectionOriginStructuralPath,
    ProjectionOriginRecovered,
    ProjectionContribution,
    ProjectionVisibleOrdinal,
    ProjectionScope,
    ProjectionImported,
    ReferenceExtra,
    ReferenceNode,
    ReferenceRange,
    ReferenceSpelling,
    ReferenceOriginSource,
    ReferenceOriginModule,
    ReferenceOriginAnchor,
    ReferenceOriginStructuralPath,
    ReferenceOriginRecovered,
    ReferenceOrdinal,
    ReferenceExpectation,
    ReferenceScope,
    ReferenceQualified,
    ReferenceFailedNamespace,
    ResultResolved,
    ResultAmbiguous,
    ResultExtraReference,
    ResultDiagnostic,
    ResultId,
    ResultIndexCount,
    ResultTableCount,
    ResultHasUnresolved,
    ResultIndexOriginPath,
    ResultIndexKind,
    ResultIndexVisibility,
    ResultIndexExportStatus,
    ResultIndexNamespace,
    ResultIndexSpelling,
    ResultIndexOrigin,
    ResultIndexContribution,
    ResultIndexRecovery,
    ResultTableSite,
    ResultTableOrigin,
    ResultTableRecovery,
    ResultUnresolvedSpelling,
    ResultUnresolvedRange,
    ResultUnresolvedExpectation,
}

#[cfg(test)]
pub(super) fn proof_label_confinement_detail_with_mutation_for_test(
    source_text: &str,
    ast: &SurfaceAst,
    module: &ModuleId,
    env: &SymbolEnv,
    foreign_source: SourceId,
    mutation: ProofLabelConfinementMutation,
) -> Option<&'static str> {
    let profile = proof_label_confinement_profile(source_text, ast)?;
    let foreign_module = ModuleId::new(
        mizar_session::PackageId::new("foreign-package"),
        mizar_session::ModulePath::new("foreign.module"),
    );
    let namespace = NamespacePath::new(module.path().as_str());
    let foreign_namespace = NamespacePath::new("foreign.module");
    let mut input = ProofLabelInputProfile::from_env(env);
    let input_mutation = match mutation {
        ProofLabelConfinementMutation::EnvironmentModule => {
            input.env_module = foreign_module.clone();
            true
        }
        ProofLabelConfinementMutation::SymbolCount => {
            input.symbol_count += 1;
            true
        }
        ProofLabelConfinementMutation::LabelCount => {
            input.label_count += 1;
            true
        }
        ProofLabelConfinementMutation::DefinitionCount => {
            input.definition_count += 1;
            true
        }
        ProofLabelConfinementMutation::NoContribution => {
            input.contribution_count = 0;
            input.contributions.clear();
            true
        }
        ProofLabelConfinementMutation::MultipleContributions => {
            input.contribution_count += 1;
            input.contributions.push(input.contributions[0].clone());
            true
        }
        ProofLabelConfinementMutation::ImportCount => {
            input.import_count += 1;
            true
        }
        ProofLabelConfinementMutation::ContributionId => {
            input.contributions[0].id = 1;
            true
        }
        ProofLabelConfinementMutation::ContributionImported => {
            input.contributions[0].kind = ProofLabelContributionKind::Imported(ast.source_id);
            true
        }
        ProofLabelConfinementMutation::ContributionSummary => {
            input.contributions[0].kind = ProofLabelContributionKind::Summary;
            true
        }
        ProofLabelConfinementMutation::ContributionBuiltin => {
            input.contributions[0].kind = ProofLabelContributionKind::Builtin;
            true
        }
        ProofLabelConfinementMutation::ContributionModule => {
            input.contributions[0].module = foreign_module.clone();
            true
        }
        ProofLabelConfinementMutation::ContributionSource => {
            input.contributions[0].kind = ProofLabelContributionKind::Local(foreign_source);
            true
        }
        _ => false,
    };
    if input_mutation {
        return Some(if input.matches(ast.source_id, module) {
            PROOF_LABEL_SCOPE_CONFINEMENT_DETAIL
        } else {
            PROOF_LABEL_SCOPE_INPUT_DETAIL
        });
    }
    if !input.matches(ast.source_id, module) {
        return Some(PROOF_LABEL_SCOPE_INPUT_DETAIL);
    }

    let contribution = env.contributions().iter().next()?;
    let resolved = SurfaceResolvedArena::lower(ast, module).ok()?;
    let collector = ProofLabelSourceCollector::new(
        ast,
        module,
        namespace.clone(),
        contribution.id(),
        &resolved,
    )
    .ok()?;
    let collection = collector.collect().ok()?;
    let [base_projection] = collection.projections() else {
        return Some(PROOF_LABEL_SCOPE_INPUT_DETAIL);
    };
    let [base_reference] = collection.references() else {
        return Some(PROOF_LABEL_SCOPE_INPUT_DETAIL);
    };
    let mutation_context = ProofLabelMutationContext {
        profile,
        ast,
        resolved: &resolved,
        module,
        namespace: &namespace,
        contribution: contribution.id(),
        foreign_module: &foreign_module,
        foreign_namespace: &foreign_namespace,
        foreign_source,
    };

    let mut projections = vec![base_projection.clone()];
    if mutation == ProofLabelConfinementMutation::ProjectionExtra {
        projections.push(base_projection.clone());
    } else if proof_label_projection_mutation(mutation) {
        projections[0] =
            mutated_proof_label_projection(base_projection, &mutation_context, mutation);
    }
    let [projection] = projections.as_slice() else {
        return Some(PROOF_LABEL_SCOPE_INPUT_DETAIL);
    };
    let projection = projection.clone();
    if !proof_label_projection_matches(
        profile,
        ast.source_id,
        module,
        &namespace,
        contribution.id(),
        &projection,
    ) {
        return Some(PROOF_LABEL_SCOPE_INPUT_DETAIL);
    }

    let mut references = vec![base_reference.clone()];
    if mutation == ProofLabelConfinementMutation::ReferenceExtra {
        references.push(base_reference.clone());
    } else if proof_label_reference_mutation(mutation) {
        references[0] = mutated_proof_label_reference(base_reference, &mutation_context, mutation)?;
    }
    let [reference] = references.as_slice() else {
        return Some(PROOF_LABEL_SCOPE_INPUT_DETAIL);
    };
    let reference = reference.clone();
    if !proof_label_reference_matches(profile, ast.source_id, module, &reference) {
        return Some(PROOF_LABEL_SCOPE_INPUT_DETAIL);
    }

    let mut result_projections = projections;
    let mut result_references = references;
    match mutation {
        ProofLabelConfinementMutation::ResultResolved => {
            result_projections[0] = mutated_proof_label_projection(
                base_projection,
                &mutation_context,
                ProofLabelConfinementMutation::ProjectionScope,
            );
        }
        ProofLabelConfinementMutation::ResultAmbiguous => {
            result_projections.push(mutated_proof_label_projection(
                base_projection,
                &mutation_context,
                ProofLabelConfinementMutation::ProjectionOriginPath,
            ));
        }
        ProofLabelConfinementMutation::ResultExtraReference => {
            result_references.push(base_reference.clone());
        }
        ProofLabelConfinementMutation::ResultDiagnostic => {
            result_projections.push(base_projection.clone());
        }
        _ => {}
    }
    let result =
        LabelResolver::new(&result_projections).resolve(module, &namespace, &result_references);
    let expectation = ProofLabelResolutionExpectation {
        profile,
        source_id: ast.source_id,
        module,
        namespace: &namespace,
        contribution: contribution.id(),
        projection: &projection,
        reference: &reference,
    };
    let matches = if proof_label_result_observation_mutation(mutation) {
        proof_label_resolution_matches_with_mutation_for_test(
            expectation,
            &result,
            &resolved,
            foreign_source,
            &foreign_module,
            mutation,
        )
    } else {
        proof_label_resolution_matches(expectation, &result)
    };
    Some(if matches {
        PROOF_LABEL_SCOPE_CONFINEMENT_DETAIL
    } else {
        PROOF_LABEL_SCOPE_INPUT_DETAIL
    })
}

#[cfg(test)]
const fn proof_label_projection_mutation(mutation: ProofLabelConfinementMutation) -> bool {
    matches!(
        mutation,
        ProofLabelConfinementMutation::ProjectionOriginPath
            | ProofLabelConfinementMutation::ProjectionModule
            | ProofLabelConfinementMutation::ProjectionNamespace
            | ProofLabelConfinementMutation::ProjectionSpelling
            | ProofLabelConfinementMutation::ProjectionKind
            | ProofLabelConfinementMutation::ProjectionVisibility
            | ProofLabelConfinementMutation::ProjectionExportStatus
            | ProofLabelConfinementMutation::ProjectionRange
            | ProofLabelConfinementMutation::ProjectionOriginSource
            | ProofLabelConfinementMutation::ProjectionOriginModule
            | ProofLabelConfinementMutation::ProjectionOriginAnchor
            | ProofLabelConfinementMutation::ProjectionOriginStructuralPath
            | ProofLabelConfinementMutation::ProjectionOriginRecovered
            | ProofLabelConfinementMutation::ProjectionContribution
            | ProofLabelConfinementMutation::ProjectionVisibleOrdinal
            | ProofLabelConfinementMutation::ProjectionScope
            | ProofLabelConfinementMutation::ProjectionImported
    )
}

#[cfg(test)]
const fn proof_label_reference_mutation(mutation: ProofLabelConfinementMutation) -> bool {
    matches!(
        mutation,
        ProofLabelConfinementMutation::ReferenceNode
            | ProofLabelConfinementMutation::ReferenceRange
            | ProofLabelConfinementMutation::ReferenceSpelling
            | ProofLabelConfinementMutation::ReferenceOriginSource
            | ProofLabelConfinementMutation::ReferenceOriginModule
            | ProofLabelConfinementMutation::ReferenceOriginAnchor
            | ProofLabelConfinementMutation::ReferenceOriginStructuralPath
            | ProofLabelConfinementMutation::ReferenceOriginRecovered
            | ProofLabelConfinementMutation::ReferenceOrdinal
            | ProofLabelConfinementMutation::ReferenceExpectation
            | ProofLabelConfinementMutation::ReferenceScope
            | ProofLabelConfinementMutation::ReferenceQualified
            | ProofLabelConfinementMutation::ReferenceFailedNamespace
    )
}
#[cfg(test)]
fn proof_label_projection_matches(
    profile: &ProofLabelConfinementProfile,
    source_id: SourceId,
    module: &ModuleId,
    namespace: &NamespacePath,
    contribution: SourceContributionId,
    projection: &LabelProjection,
) -> bool {
    let expected_range = source_range(
        source_id,
        profile.declaration_start,
        profile.declaration_end,
    );
    projection.origin_path().as_str() == proof_label_origin_path(profile, module, contribution)
        && projection.module() == module
        && projection.namespace() == namespace
        && projection.primary_spelling() == "A"
        && projection.kind() == LabelKind::ProofStep
        && projection.visibility() == Visibility::Private
        && projection.export_status() == ExportStatus::LocalOnly
        && projection.declaration_range() == expected_range
        && projection.contribution() == contribution
        && semantic_origin_matches(
            projection.origin(),
            source_id,
            module,
            expected_range,
            profile.projection_path,
        )
        && matches!(
            projection.source(),
            LabelProjectionSource::CurrentModule {
                visible_after_ordinal: 3,
                proof_scope: Some(scope),
            } if scope.path() == [0, 0]
        )
}

#[cfg(test)]
fn proof_label_reference_matches(
    profile: &ProofLabelConfinementProfile,
    source_id: SourceId,
    module: &ModuleId,
    reference: &LabelReferenceCandidate,
) -> bool {
    let expected_range = source_range(source_id, profile.reference_start, profile.reference_end);
    reference.site().node().index() == profile.reference_node
        && reference.site().range() == expected_range
        && reference.site().spelling() == "A"
        && reference.ordinal() == profile.reference_ordinal
        && reference.expectation() == LabelExpectation::ProofOrTheorem
        && semantic_origin_matches(
            reference.origin(),
            source_id,
            module,
            expected_range,
            profile.reference_path,
        )
        && matches!(
            reference.scope(),
            LabelReferenceScope::Unqualified {
                proof_scope: Some(scope),
            } if scope.path() == profile.reference_scope
        )
}

#[cfg(test)]
struct ProofLabelResolutionExpectation<'a> {
    profile: &'a ProofLabelConfinementProfile,
    source_id: SourceId,
    module: &'a ModuleId,
    namespace: &'a NamespacePath,
    contribution: SourceContributionId,
    projection: &'a LabelProjection,
    reference: &'a LabelReferenceCandidate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg(test)]
struct ProofLabelResolutionObservation {
    ids: Vec<usize>,
    index_len: usize,
    table_len: usize,
    diagnostic_len: usize,
    has_unresolved: bool,
    label: Option<ProofLabelIndexObservation>,
    entry: Option<ProofLabelTableObservation>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg(test)]
struct ProofLabelIndexObservation {
    origin_path: LabelOriginPath,
    kind: LabelKind,
    visibility: Visibility,
    export_status: ExportStatus,
    namespace: NamespacePath,
    spelling: String,
    origin: SemanticOrigin,
    contribution: SourceContributionId,
    recovery: RecoveryState,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg(test)]
struct ProofLabelTableObservation {
    site: ReferenceSite,
    origin: SemanticOrigin,
    recovery: RecoveryState,
    resolution: ProofLabelResolutionOutcome,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg(test)]
enum ProofLabelResolutionOutcome {
    Resolved,
    Ambiguous,
    Unresolved {
        spelling: String,
        range: SourceRange,
        expectation: LabelExpectation,
    },
    Unknown,
}

#[cfg(test)]
impl ProofLabelResolutionObservation {
    fn from_result(result: &LabelResolutionResult) -> Self {
        let ids = result.ids().iter().map(|id| id.index()).collect();
        let label = result
            .index()
            .iter()
            .next()
            .map(|label| ProofLabelIndexObservation {
                origin_path: label.origin_path().clone(),
                kind: label.kind(),
                visibility: label.visibility(),
                export_status: label.export_status(),
                namespace: label.namespace().clone(),
                spelling: label.primary_spelling().to_owned(),
                origin: label.origin().clone(),
                contribution: label.contribution(),
                recovery: label.recovery(),
            });
        let entry = result
            .ids()
            .first()
            .and_then(|id| result.table().get(*id))
            .map(|entry| ProofLabelTableObservation {
                site: entry.site().clone(),
                origin: entry.origin().clone(),
                recovery: entry.recovery(),
                resolution: match entry.resolution() {
                    LabelResolution::Resolved(_) => ProofLabelResolutionOutcome::Resolved,
                    LabelResolution::Ambiguous(_) => ProofLabelResolutionOutcome::Ambiguous,
                    LabelResolution::Unresolved(unresolved) => {
                        ProofLabelResolutionOutcome::Unresolved {
                            spelling: unresolved.spelling().to_owned(),
                            range: unresolved.range(),
                            expectation: unresolved.expectation(),
                        }
                    }
                    _ => ProofLabelResolutionOutcome::Unknown,
                },
            });
        Self {
            ids,
            index_len: result.index().len(),
            table_len: result.table().len(),
            diagnostic_len: result.diagnostics().len(),
            has_unresolved: result.has_unresolved(),
            label,
            entry,
        }
    }
}

#[cfg(test)]
fn proof_label_resolution_matches(
    expected: ProofLabelResolutionExpectation<'_>,
    result: &LabelResolutionResult,
) -> bool {
    let observation = ProofLabelResolutionObservation::from_result(result);
    proof_label_resolution_observation_matches(expected, &observation)
}

#[cfg(test)]
fn proof_label_resolution_observation_matches(
    expected: ProofLabelResolutionExpectation<'_>,
    observation: &ProofLabelResolutionObservation,
) -> bool {
    if observation.ids != [0]
        || observation.index_len != 1
        || observation.table_len != 1
        || observation.diagnostic_len != 0
        || !observation.has_unresolved
    {
        return false;
    }
    let Some(label) = observation.label.as_ref() else {
        return false;
    };
    if label.origin_path != *expected.projection.origin_path()
        || label.kind != LabelKind::ProofStep
        || label.visibility != Visibility::Private
        || label.export_status != ExportStatus::LocalOnly
        || label.namespace != *expected.namespace
        || label.spelling != "A"
        || label.origin != *expected.projection.origin()
        || label.contribution != expected.contribution
        || label.recovery != RecoveryState::Normal
    {
        return false;
    }
    let Some(entry) = observation.entry.as_ref() else {
        return false;
    };
    let expected_range = source_range(
        expected.source_id,
        expected.profile.reference_start,
        expected.profile.reference_end,
    );
    entry.site == *expected.reference.site()
        && entry.origin == *expected.reference.origin()
        && entry.recovery == RecoveryState::Normal
        && matches!(
            &entry.resolution,
            ProofLabelResolutionOutcome::Unresolved {
                spelling,
                range,
                expectation,
            } if spelling == "A"
                && *range == expected_range
                && *expectation == LabelExpectation::ProofOrTheorem
        )
        && semantic_origin_matches(
            &entry.origin,
            expected.source_id,
            expected.module,
            expected_range,
            expected.profile.reference_path,
        )
}

#[cfg(test)]
const fn proof_label_result_observation_mutation(mutation: ProofLabelConfinementMutation) -> bool {
    matches!(
        mutation,
        ProofLabelConfinementMutation::ResultId
            | ProofLabelConfinementMutation::ResultIndexCount
            | ProofLabelConfinementMutation::ResultTableCount
            | ProofLabelConfinementMutation::ResultHasUnresolved
            | ProofLabelConfinementMutation::ResultIndexOriginPath
            | ProofLabelConfinementMutation::ResultIndexKind
            | ProofLabelConfinementMutation::ResultIndexVisibility
            | ProofLabelConfinementMutation::ResultIndexExportStatus
            | ProofLabelConfinementMutation::ResultIndexNamespace
            | ProofLabelConfinementMutation::ResultIndexSpelling
            | ProofLabelConfinementMutation::ResultIndexOrigin
            | ProofLabelConfinementMutation::ResultIndexContribution
            | ProofLabelConfinementMutation::ResultIndexRecovery
            | ProofLabelConfinementMutation::ResultTableSite
            | ProofLabelConfinementMutation::ResultTableOrigin
            | ProofLabelConfinementMutation::ResultTableRecovery
            | ProofLabelConfinementMutation::ResultUnresolvedSpelling
            | ProofLabelConfinementMutation::ResultUnresolvedRange
            | ProofLabelConfinementMutation::ResultUnresolvedExpectation
    )
}

#[cfg(test)]
fn proof_label_resolution_matches_with_mutation_for_test(
    expected: ProofLabelResolutionExpectation<'_>,
    result: &LabelResolutionResult,
    resolved: &SurfaceResolvedArena,
    foreign_source: SourceId,
    foreign_module: &ModuleId,
    mutation: ProofLabelConfinementMutation,
) -> bool {
    let mut observation = ProofLabelResolutionObservation::from_result(result);
    let label = observation.label.as_mut();
    let entry = observation.entry.as_mut();
    match mutation {
        ProofLabelConfinementMutation::ResultId => observation.ids[0] = 1,
        ProofLabelConfinementMutation::ResultIndexCount => observation.index_len += 1,
        ProofLabelConfinementMutation::ResultTableCount => observation.table_len += 1,
        ProofLabelConfinementMutation::ResultHasUnresolved => observation.has_unresolved = false,
        ProofLabelConfinementMutation::ResultIndexOriginPath => {
            label.expect("exact result label").origin_path =
                LabelOriginPath::new("wrong-result-origin");
        }
        ProofLabelConfinementMutation::ResultIndexKind => {
            label.expect("exact result label").kind = LabelKind::Theorem;
        }
        ProofLabelConfinementMutation::ResultIndexVisibility => {
            label.expect("exact result label").visibility = Visibility::Public;
        }
        ProofLabelConfinementMutation::ResultIndexExportStatus => {
            label.expect("exact result label").export_status = ExportStatus::Exported;
        }
        ProofLabelConfinementMutation::ResultIndexNamespace => {
            label.expect("exact result label").namespace = NamespacePath::new("foreign.module");
        }
        ProofLabelConfinementMutation::ResultIndexSpelling => {
            label.expect("exact result label").spelling = "B".to_owned();
        }
        ProofLabelConfinementMutation::ResultIndexOrigin => {
            label.expect("exact result label").origin = SemanticOrigin::new(
                foreign_source,
                foreign_module.clone(),
                SourceAnchor::Point {
                    source_id: foreign_source,
                    offset: 0,
                },
                vec![99],
            );
        }
        ProofLabelConfinementMutation::ResultIndexContribution => {
            label.expect("exact result label").contribution = second_contribution_id(
                expected.module.clone(),
                expected.source_id,
                expected.projection.declaration_range(),
            );
        }
        ProofLabelConfinementMutation::ResultIndexRecovery => {
            label.expect("exact result label").recovery = RecoveryState::Recovered;
        }
        ProofLabelConfinementMutation::ResultTableSite => {
            let entry = entry.expect("exact result entry");
            entry.site = ReferenceSite::new(
                resolved.arena().root(),
                entry.site.range(),
                entry.site.spelling(),
            );
        }
        ProofLabelConfinementMutation::ResultTableOrigin => {
            entry.expect("exact result entry").origin = SemanticOrigin::new(
                foreign_source,
                foreign_module.clone(),
                SourceAnchor::Point {
                    source_id: foreign_source,
                    offset: 0,
                },
                vec![99],
            );
        }
        ProofLabelConfinementMutation::ResultTableRecovery => {
            entry.expect("exact result entry").recovery = RecoveryState::Recovered;
        }
        ProofLabelConfinementMutation::ResultUnresolvedSpelling => {
            let ProofLabelResolutionOutcome::Unresolved { spelling, .. } =
                &mut entry.expect("exact result entry").resolution
            else {
                return false;
            };
            *spelling = "B".to_owned();
        }
        ProofLabelConfinementMutation::ResultUnresolvedRange => {
            let ProofLabelResolutionOutcome::Unresolved { range, .. } =
                &mut entry.expect("exact result entry").resolution
            else {
                return false;
            };
            range.start += 1;
        }
        ProofLabelConfinementMutation::ResultUnresolvedExpectation => {
            let ProofLabelResolutionOutcome::Unresolved { expectation, .. } =
                &mut entry.expect("exact result entry").resolution
            else {
                return false;
            };
            *expectation = LabelExpectation::Theorem;
        }
        _ => return false,
    }
    proof_label_resolution_observation_matches(expected, &observation)
}

#[cfg(test)]
fn semantic_origin_matches(
    origin: &SemanticOrigin,
    source_id: SourceId,
    module: &ModuleId,
    range: SourceRange,
    structural_path: &[u32],
) -> bool {
    origin.source_id() == source_id
        && origin.module_id() == module
        && origin.anchor() == &SourceAnchor::Range(range)
        && origin.structural_path() == structural_path
        && origin.import_edge().is_none()
        && !origin.is_recovered()
}

#[cfg(test)]
struct ProofLabelMutationContext<'a> {
    profile: &'a ProofLabelConfinementProfile,
    ast: &'a SurfaceAst,
    resolved: &'a SurfaceResolvedArena,
    module: &'a ModuleId,
    namespace: &'a NamespacePath,
    contribution: SourceContributionId,
    foreign_module: &'a ModuleId,
    foreign_namespace: &'a NamespacePath,
    foreign_source: SourceId,
}

#[cfg(test)]
fn mutated_proof_label_projection(
    projection: &LabelProjection,
    context: &ProofLabelMutationContext<'_>,
    mutation: ProofLabelConfinementMutation,
) -> LabelProjection {
    let profile = context.profile;
    let source_id = context.ast.source_id;
    let module = context.module;
    let namespace = context.namespace;
    let contribution = context.contribution;
    let foreign_module = context.foreign_module;
    let foreign_namespace = context.foreign_namespace;
    let foreign_source = context.foreign_source;
    let mut origin_path = projection.origin_path().clone();
    let mut projected_module = module.clone();
    let mut projected_namespace = namespace.clone();
    let mut spelling = "A".to_owned();
    let mut declaration_range = source_range(
        source_id,
        profile.declaration_start,
        profile.declaration_end,
    );
    let mut origin_source = source_id;
    let mut origin_module = module.clone();
    let mut origin_anchor = SourceAnchor::Range(declaration_range);
    let mut structural_path = profile.projection_path.to_vec();
    let mut recovered = false;
    let mut projected_contribution = contribution;
    let mut visible_after_ordinal = 3;
    let mut proof_scope = mizar_resolve::labels::LabelScopePath::new(vec![0, 0]);
    let mut visibility = Visibility::Private;
    let mut export_status = ExportStatus::LocalOnly;

    match mutation {
        ProofLabelConfinementMutation::ProjectionOriginPath => {
            origin_path =
                mizar_resolve::resolved_ast::LabelOriginPath::new("wrong-proof-label-origin");
        }
        ProofLabelConfinementMutation::ProjectionModule => {
            projected_module = foreign_module.clone();
        }
        ProofLabelConfinementMutation::ProjectionNamespace => {
            projected_namespace = foreign_namespace.clone();
        }
        ProofLabelConfinementMutation::ProjectionSpelling => spelling = "B".to_owned(),
        ProofLabelConfinementMutation::ProjectionVisibility => visibility = Visibility::Public,
        ProofLabelConfinementMutation::ProjectionExportStatus => {
            export_status = ExportStatus::Exported;
        }
        ProofLabelConfinementMutation::ProjectionRange => declaration_range.start += 1,
        ProofLabelConfinementMutation::ProjectionOriginSource => origin_source = foreign_source,
        ProofLabelConfinementMutation::ProjectionOriginModule => {
            origin_module = foreign_module.clone();
        }
        ProofLabelConfinementMutation::ProjectionOriginAnchor => {
            origin_anchor = SourceAnchor::Point {
                source_id,
                offset: profile.declaration_start,
            };
        }
        ProofLabelConfinementMutation::ProjectionOriginStructuralPath => {
            structural_path.push(99);
        }
        ProofLabelConfinementMutation::ProjectionOriginRecovered => recovered = true,
        ProofLabelConfinementMutation::ProjectionContribution => {
            projected_contribution =
                second_contribution_id(module.clone(), source_id, declaration_range);
        }
        ProofLabelConfinementMutation::ProjectionVisibleOrdinal => visible_after_ordinal += 1,
        ProofLabelConfinementMutation::ProjectionScope
        | ProofLabelConfinementMutation::ResultResolved => {
            proof_scope =
                mizar_resolve::labels::LabelScopePath::new(profile.reference_scope.to_vec());
            visible_after_ordinal = 0;
        }
        _ => {}
    }

    let mut origin =
        SemanticOrigin::new(origin_source, origin_module, origin_anchor, structural_path);
    if recovered {
        origin = origin.recovered();
    }
    let data = mizar_resolve::labels::LabelProjectionData {
        origin_path,
        module: projected_module,
        namespace: projected_namespace,
        primary_spelling: spelling,
        kind: if mutation == ProofLabelConfinementMutation::ProjectionKind {
            LabelKind::Theorem
        } else {
            LabelKind::ProofStep
        },
        declaration_range,
        origin,
        contribution: projected_contribution,
    };
    let projection = if mutation == ProofLabelConfinementMutation::ProjectionImported {
        LabelProjection::imported(data)
    } else if mutation == ProofLabelConfinementMutation::ProjectionKind {
        LabelProjection::current_module(data, visible_after_ordinal)
    } else {
        LabelProjection::proof_step(data, visible_after_ordinal, proof_scope)
    };
    projection
        .with_visibility(visibility)
        .with_export_status(export_status)
}

#[cfg(test)]
fn mutated_proof_label_reference(
    reference: &LabelReferenceCandidate,
    context: &ProofLabelMutationContext<'_>,
    mutation: ProofLabelConfinementMutation,
) -> Option<LabelReferenceCandidate> {
    let resolved = context.resolved;
    let ast = context.ast;
    let module = context.module;
    let namespace = context.namespace;
    let foreign_module = context.foreign_module;
    let foreign_source = context.foreign_source;
    let mut node = reference.site().node();
    let mut range = reference.site().range();
    let mut spelling = reference.site().spelling().to_owned();
    let mut origin_source = reference.origin().source_id();
    let mut origin_module = reference.origin().module_id().clone();
    let mut origin_anchor = reference.origin().anchor().clone();
    let mut structural_path = reference.origin().structural_path().to_vec();
    let mut recovered = false;
    let mut ordinal = reference.ordinal();
    let mut expectation = reference.expectation();
    let mut scope = match reference.scope() {
        LabelReferenceScope::Unqualified {
            proof_scope: Some(scope),
        } => scope.clone(),
        _ => return None,
    };

    match mutation {
        ProofLabelConfinementMutation::ReferenceNode => {
            node = resolved.resolved_node_for(ast.root()?)?;
        }
        ProofLabelConfinementMutation::ReferenceRange => range.start += 1,
        ProofLabelConfinementMutation::ReferenceSpelling => spelling = "B".to_owned(),
        ProofLabelConfinementMutation::ReferenceOriginSource => origin_source = foreign_source,
        ProofLabelConfinementMutation::ReferenceOriginModule => {
            origin_module = foreign_module.clone();
        }
        ProofLabelConfinementMutation::ReferenceOriginAnchor => {
            origin_anchor = SourceAnchor::Point {
                source_id: ast.source_id,
                offset: range.start,
            };
        }
        ProofLabelConfinementMutation::ReferenceOriginStructuralPath => {
            structural_path.push(99);
        }
        ProofLabelConfinementMutation::ReferenceOriginRecovered => recovered = true,
        ProofLabelConfinementMutation::ReferenceOrdinal => ordinal += 1,
        ProofLabelConfinementMutation::ReferenceExpectation
        | ProofLabelConfinementMutation::ResultUnresolvedExpectation => {
            expectation = LabelExpectation::Theorem;
        }
        ProofLabelConfinementMutation::ReferenceScope => {
            scope = mizar_resolve::labels::LabelScopePath::new(vec![0, 0]);
        }
        _ => {}
    }

    let mut origin =
        SemanticOrigin::new(origin_source, origin_module, origin_anchor, structural_path);
    if recovered {
        origin = origin.recovered();
    }
    let site = mizar_resolve::resolved_ast::ReferenceSite::new(node, range, spelling);
    let candidate = match mutation {
        ProofLabelConfinementMutation::ReferenceQualified => {
            LabelReferenceCandidate::qualified_citation(
                site,
                origin,
                ordinal,
                module.clone(),
                namespace.clone(),
            )
        }
        ProofLabelConfinementMutation::ReferenceFailedNamespace => {
            LabelReferenceCandidate::failed_namespace(site, origin, ordinal, expectation)
        }
        _ => LabelReferenceCandidate::unqualified_citation(site, origin, ordinal, Some(scope))
            .with_expectation(expectation),
    };
    Some(candidate)
}

#[cfg(test)]
fn second_contribution_id(
    module: ModuleId,
    source_id: SourceId,
    range: SourceRange,
) -> SourceContributionId {
    let mut contributions = mizar_resolve::env::SourceContributionIndex::new();
    contributions.insert(
        module.clone(),
        ContributionKind::LocalSource { source_id },
        SourceAnchor::Range(range),
    );
    contributions.insert(
        module,
        ContributionKind::LocalSource { source_id },
        SourceAnchor::Range(range),
    )
}

#[cfg(test)]
fn proof_label_origin_path(
    profile: &ProofLabelConfinementProfile,
    module: &ModuleId,
    contribution: SourceContributionId,
) -> String {
    format!(
        "proof-step-v1|package={}:{}|module={}:{}|contribution={}|owner-kind=theorem|owner={}:{}|owner-occurrence=0|proof-path=1:0|label=1:A|label-occurrence=0",
        module.package().as_str().len(),
        module.package().as_str(),
        module.path().as_str().len(),
        module.path().as_str(),
        contribution.index(),
        profile.owner.len(),
        profile.owner,
    )
}

#[cfg(test)]
const fn source_range(source_id: SourceId, start: usize, end: usize) -> SourceRange {
    SourceRange {
        source_id,
        start,
        end,
    }
}

fn declaration_symbol_payload_keys(env: &SymbolEnv) -> Vec<String> {
    let mut payloads = Vec::new();
    for symbol in env.symbols().iter() {
        let spelling = declaration_symbol_payload_component(symbol.primary_spelling());
        payloads.push(format!(
            "declaration_symbol.symbol.kind.{spelling}.{}",
            symbol_kind_payload_key(symbol.kind())
        ));
        payloads.push(format!(
            "declaration_symbol.symbol.visibility.{spelling}.{}",
            visibility_payload_key(symbol.visibility())
        ));
        payloads.push(format!(
            "declaration_symbol.symbol.export.{spelling}.{}",
            export_status_payload_key(symbol.export_status())
        ));
        if let Some(definition) = env.definitions().by_symbol(symbol.symbol()) {
            payloads.push(format!(
                "declaration_symbol.definition.kind.{spelling}.{}",
                definition_kind_payload_key(definition.kind())
            ));
            payloads.push(format!(
                "declaration_symbol.definition.visibility.{spelling}.{}",
                visibility_payload_key(definition.visibility())
            ));
        }
    }
    payloads.sort();
    payloads
}

fn declaration_symbol_payload_component(value: &str) -> String {
    let mut escaped = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-') {
            escaped.push(byte as char);
        } else {
            escaped.push('%');
            escaped.push(hex_digit(byte >> 4));
            escaped.push(hex_digit(byte & 0x0f));
        }
    }
    escaped
}

const fn hex_digit(value: u8) -> char {
    match value {
        0..=9 => (b'0' + value) as char,
        10..=15 => (b'A' + (value - 10)) as char,
        _ => '?',
    }
}

const fn symbol_kind_payload_key(kind: SymbolKind) -> &'static str {
    match kind {
        SymbolKind::Predicate => "predicate",
        SymbolKind::Functor => "functor",
        SymbolKind::Mode => "mode",
        SymbolKind::Attribute => "attribute",
        SymbolKind::Structure => "structure",
        SymbolKind::Selector => "selector",
        SymbolKind::Registration => "registration",
        SymbolKind::Theorem => "theorem",
        SymbolKind::Lemma => "lemma",
        SymbolKind::Algorithm => "algorithm",
        SymbolKind::Scheme => "scheme",
        SymbolKind::Template => "template",
        SymbolKind::Synonym => "synonym",
        SymbolKind::Antonym => "antonym",
        SymbolKind::Redefinition => "redefinition",
        SymbolKind::Builtin => "builtin",
        _ => "unknown",
    }
}

const fn definition_kind_payload_key(kind: DefinitionKind) -> &'static str {
    match kind {
        DefinitionKind::Predicate => "predicate",
        DefinitionKind::Functor => "functor",
        DefinitionKind::Mode => "mode",
        DefinitionKind::Attribute => "attribute",
        DefinitionKind::Structure => "structure",
        DefinitionKind::Registration => "registration",
        DefinitionKind::Theorem => "theorem",
        DefinitionKind::Lemma => "lemma",
        DefinitionKind::Algorithm => "algorithm",
        DefinitionKind::Scheme => "scheme",
        DefinitionKind::Template => "template",
        DefinitionKind::Synonym => "synonym",
        DefinitionKind::Antonym => "antonym",
        DefinitionKind::Redefinition => "redefinition",
        DefinitionKind::Selector => "selector",
        _ => "unknown",
    }
}

const fn visibility_payload_key(visibility: Visibility) -> &'static str {
    match visibility {
        Visibility::Private => "private",
        Visibility::Public => "public",
        _ => "unknown",
    }
}

const fn export_status_payload_key(status: ExportStatus) -> &'static str {
    match status {
        ExportStatus::LocalOnly => "local_only",
        ExportStatus::Exported => "exported",
        ExportStatus::ReExported => "re_exported",
        _ => "unknown",
    }
}

fn expected_declaration_symbol_detail_keys(case: &TestCase) -> Vec<String> {
    if !case.expectation.diagnostic_payloads.is_empty() {
        return case.expectation.diagnostic_payloads.clone();
    }
    case.expectation.stable_detail_key.iter().cloned().collect()
}

fn expected_declaration_symbol_payload_keys(case: &TestCase) -> Vec<String> {
    let mut payloads = case.expectation.declaration_symbol_payloads.clone();
    payloads.sort();
    payloads
}

pub(super) fn declaration_symbol_failure_diagnostic(
    case: &TestCase,
    result: &DeclarationSymbolCaseResult,
) -> ValidationDiagnostic {
    ValidationDiagnostic::error(
        &case.expectation_path,
        "declaration_symbol",
        "E-DECLARATION-SYMBOL-ASSERT",
        format!("declaration_symbol.{}", case.id.0),
        format!(
            "declaration-symbol case `{}` expected detail keys {:?} but got {:?}; expected payload keys {:?} but got {:?}",
            case.id.0,
            expected_declaration_symbol_detail_keys(case),
            result.actual_detail_keys,
            expected_declaration_symbol_payload_keys(case),
            result.actual_payload_keys
        ),
    )
}
