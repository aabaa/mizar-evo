use super::{
    SourceStructureClaimInput, SourceStructureDefinitionInput, SourceStructureEqualityInput,
    SourceStructureFieldArgument, SourceStructureInheritanceInput,
    SourceStructureInheritanceMappingInput, SourceStructureInheritanceParent,
    SourceStructureMemberInput, SourceStructureMemberKind, SourceStructureProgramInput,
    SourceStructureTerm, SourceStructureType, SourceStructureVariableInput,
    SourceStructureViewOperation,
};
use crate::{
    type_checker::{NormalizedTypeArgument, NormalizedTypeTable, TypeHeadRef, TypeSource},
    typed_ast::NormalizedTypeId,
};
use mizar_resolve::names::LocalTermScope;
use mizar_resolve::{
    env::{DefinitionKind, SymbolEnv, SymbolKind},
    resolved_ast::{FullyQualifiedName, LocalSymbolId, ModuleId, SymbolId},
};
use mizar_session::{SourceAnchor, SourceRange};
use mizar_syntax::{SurfaceAst, SurfaceNode, SurfaceNodeId, SurfaceNodeKind};
use std::cell::RefCell;

struct ExtractedTypes<'a> {
    ast: &'a SurfaceAst,
    local_block: Option<SourceRange>,
    table: RefCell<NormalizedTypeTable>,
    actual_terms: RefCell<Vec<SourceStructureTerm>>,
}

impl ExtractedTypes<'_> {
    fn identifier(&self, spelling: &str) -> bool {
        // The local definition reader also admits primed identifiers.
        if self.local_block.is_some() {
            mizar_lexer::is_identifier(spelling)
        } else {
            is_identifier_spelling(spelling)
        }
    }
}

#[derive(Debug, Clone)]
struct ExtractedDefinition {
    base_spelling: String,
    symbol: SymbolId,
    members: Vec<ExtractedMember>,
    formals: Vec<(
        NormalizedTypeId,
        Option<NormalizedTypeId>,
        NormalizedTypeArgument,
    )>,
    parameter_bindings: Vec<ExtractedVariable>,
}

#[derive(Debug, Clone)]
struct ExtractedMember {
    spelling: String,
    resolver_spelling: String,
    symbol: SymbolId,
    kind: SourceStructureMemberKind,
    ty: SourceStructureType,
}

#[derive(Debug, Clone)]
struct ExtractedVariable {
    range: SourceRange,
    argument: NormalizedTypeArgument,
    spelling: String,
    symbol: SymbolId,
    ty: SourceStructureType,
}

pub(super) fn extract_program(
    ast: &SurfaceAst,
    module: ModuleId,
    symbols: &SymbolEnv,
    local_block: Option<SourceRange>,
) -> Result<SourceStructureProgramInput, String> {
    if symbols.module_id() != &module || ast.nodes().iter().any(|node| node.recovered) {
        return Err("source/module or recovery boundary mismatch".to_owned());
    }

    let types = ExtractedTypes {
        ast,
        local_block,
        table: RefCell::new(NormalizedTypeTable::new()),
        actual_terms: RefCell::new(Vec::new()),
    };
    let (mut definitions, extracted_definitions) = extract_definitions(ast, symbols, &types)?;
    let (variables, extracted_variables) =
        extract_variables(ast, &module, &extracted_definitions, &types)?;
    // Keep only the selected declaration and its earlier field types.
    if local_block.is_some() {
        let mut needed = std::collections::BTreeSet::new();
        for definition in definitions.iter().rev() {
            if needed.is_empty() || needed.contains(definition.symbol()) {
                needed.insert(definition.symbol().clone());
                needed.extend(
                    definition
                        .members()
                        .iter()
                        .filter_map(|m| m.ty().symbol())
                        .cloned(),
                );
            }
        }
        definitions.retain(|d| needed.contains(d.symbol()));
        let mut input = SourceStructureProgramInput::new(
            ast.source_id,
            module,
            definitions,
            vec![],
            variables,
            vec![],
            vec![],
        );
        input.normalized_types = types.table.into_inner();
        return Ok(input);
    }
    let inheritances = extract_inheritances(
        ast,
        &extracted_definitions,
        &extracted_variables,
        &types,
        usize::MAX,
    )?;
    for implementation in nodes_of_kind(ast, |kind| {
        matches!(kind, SurfaceNodeKind::PropertyImplementation)
    }) {
        let tokens = direct_token_texts(ast, implementation);
        let head = tokens
            .iter()
            .position(|token| token == "property")
            .ok_or("missing property head")?;
        let [subject, dot, property, equals] = tokens
            .get(head + 1..head + 5)
            .ok_or("incomplete property head")?
        else {
            return Err("incomplete property head".to_owned());
        };
        if dot != "." || equals != "equals" {
            return Err("only unconditional equals-selector bodies are supported".to_owned());
        }
        let receiver = extracted_variables
            .iter()
            .find(|variable| {
                &variable.spelling == subject
                    && binding_visible(ast, variable, implementation.range)
            })
            .ok_or_else(|| format!("unresolved property receiver {subject}"))?;
        let property_start = implementation
            .children
            .iter()
            .filter_map(|id| ast.node(*id))
            .find(|node| node.token_text() == Some("property"))
            .ok_or("missing property token")?
            .range
            .start;
        if receiver.range.end > property_start {
            return Err("property receiver is not in scope".into());
        }
        let owner = structure_definition_for_type(&extracted_definitions, Some(&receiver.ty))?;
        if !owner.formals.is_empty() {
            return Err(
                "parameterized property implementations require general Property admission".into(),
            );
        }
        let declared = unique_member_by_spelling(owner, property)
            .filter(|member| member.kind == SourceStructureMemberKind::Property)
            .ok_or("unresolved declaring property")?;
        let body_node = first_descendant(ast, implementation, |kind| {
            matches!(kind, SurfaceNodeKind::TermDefiniens)
        })
        .ok_or("missing equals body")?;
        let body_term = one_structural_child_of_kind(ast, body_node, |kind| {
            matches!(kind, SurfaceNodeKind::TermExpression)
        })?;
        let (body, _) = extract_term(
            ast,
            body_term,
            &extracted_definitions,
            &extracted_variables,
            &types,
        )?;
        let SourceStructureTerm::Select {
            subject: body_receiver,
            member: Some(field),
            ..
        } = body
        else {
            return Err("property body is not a field selector".to_owned());
        };
        if !matches!(*body_receiver, SourceStructureTerm::Variable { ref symbol, .. } if symbol == &receiver.symbol)
            || !owner.members.iter().any(|member| {
                member.symbol == field && member.kind == SourceStructureMemberKind::Field
            })
        {
            return Err(
                "property body has a foreign receiver or missing field denotation".to_owned(),
            );
        }
        let input = definitions
            .iter_mut()
            .find(|input| input.symbol() == &owner.symbol)
            .ok_or("missing property owner")?;
        let mut members = input.members().to_vec();
        let member = members
            .iter_mut()
            .find(|member| member.symbol() == &declared.symbol)
            .ok_or("missing property signature")?;
        if member.implementation().is_some() {
            return Err("overlapping property implementation".to_owned());
        }
        *member = member
            .clone()
            .with_field_implementation(field, implementation.range);
        input.members = members;
    }
    let (mut terms, claims) = extract_claims(
        ast,
        symbols,
        &extracted_definitions,
        &extracted_variables,
        &types,
    )?;
    for declaration in nodes_of_kind(ast, |kind| {
        matches!(kind, SurfaceNodeKind::VariableDeclaration)
    }) {
        if direct_token_texts(ast, declaration)
            .iter()
            .any(|token| token == "as")
        {
            return Err("ordinary storage declarations require be or being".into());
        }
        let children = structural_child_ids(ast, declaration);
        let target = children
            .iter()
            .filter_map(|id| ast.node(*id))
            .find(|node| matches!(node.kind, SurfaceNodeKind::TypeExpression));
        for binding in children
            .iter()
            .filter_map(|id| ast.node(*id))
            .filter(|node| matches!(node.kind, SurfaceNodeKind::VariableBinding))
        {
            let initializer = one_structural_child_of_kind(ast, binding, |kind| {
                matches!(kind, SurfaceNodeKind::TermExpression)
            })?;
            let (subject, inferred) = extract_term(
                ast,
                initializer,
                &extracted_definitions,
                &extracted_variables,
                &types,
            )?;
            let target = match target {
                Some(target) => extract_type(
                    ast,
                    target,
                    &extracted_definitions,
                    &extracted_variables,
                    &types,
                )?,
                None => inferred.clone().ok_or("missing inferred storage target")?,
            };
            if target == SourceStructureType::Set
                && inferred.as_ref().is_some_and(|ty| ty.symbol().is_some())
            {
                return Err("implicit structure-to-set storage forgetting".into());
            }
            if target.symbol().is_some() {
                terms.push(SourceStructureTerm::View {
                    subject: Box::new(subject),
                    target,
                    operation: SourceStructureViewOperation::Storage,
                    source_range: binding.range,
                    source_ordinal: binding.range.start,
                    recovered: false,
                });
            }
        }
    }
    for assignment in nodes_of_kind(ast, |kind| {
        matches!(kind, SurfaceNodeKind::AssignmentStatement)
    }) {
        let lvalue = first_descendant(ast, assignment, |kind| {
            matches!(kind, SurfaceNodeKind::Lvalue)
        })
        .ok_or("missing assignment lvalue")?;
        let tokens = subtree_token_texts(ast, lvalue);
        if tokens
            .iter()
            .any(|token| matches!(token.as_str(), "." | "the" | "qua"))
        {
            return Err("illegal field write or view lvalue".into());
        }
    }
    terms.extend(types.actual_terms.take());
    terms.sort_by_key(SourceStructureTerm::source_ordinal);
    terms.dedup_by_key(|term| term.source_ordinal());

    let mut input = SourceStructureProgramInput::new(
        ast.source_id,
        module,
        definitions,
        inheritances,
        variables,
        terms,
        claims,
    );
    input.normalized_types = types.table.into_inner();
    Ok(input)
}

fn extract_definitions(
    ast: &SurfaceAst,
    symbols: &SymbolEnv,
    types: &ExtractedTypes<'_>,
) -> Result<
    (
        Vec<SourceStructureDefinitionInput>,
        Vec<ExtractedDefinition>,
    ),
    String,
> {
    let mut nodes = nodes_of_kind(ast, |kind| {
        matches!(kind, SurfaceNodeKind::StructureDefinition)
    });
    if let Some(block) = types.local_block {
        nodes.retain(|node| node.range.end <= block.end);
    }
    nodes.sort_by_key(|node| node.range.start);
    if nodes.is_empty() {
        return Err("structure program has no definition".to_owned());
    }

    let mut inputs = Vec::new();
    let mut extracted = Vec::new();
    for (source_ordinal, node) in nodes.into_iter().enumerate() {
        let children = structural_child_ids(ast, node);
        let pattern = children
            .iter()
            .filter_map(|id| ast.node(*id))
            .find(|child| matches!(child.kind, SurfaceNodeKind::StructurePattern))
            .ok_or_else(|| "structure definition has no pattern".to_owned())?;
        let pattern_tokens = direct_token_texts(ast, pattern);
        let base_spelling = pattern_tokens
            .first()
            .filter(|spelling| types.identifier(spelling))
            .cloned()
            .ok_or_else(|| "structure pattern has no base spelling".to_owned())?;
        let parameters = parse_bracket_parameters(&pattern_tokens, types)?;
        let (structure_symbol, resolver_spelling) =
            symbol_declared_at(symbols, node.range, SymbolKind::Structure)?;

        let source =
            mizar_resolve::resolved_ast::SurfaceResolvedArena::lower(ast, symbols.module_id())
                .map_err(|error| error.to_string())?;
        let mut member_names = Vec::new();
        let duplicate_member = children
            .iter()
            .filter_map(|id| ast.node(*id))
            .filter(|child| {
                matches!(
                    child.kind,
                    SurfaceNodeKind::StructureField | SurfaceNodeKind::StructureProperty
                )
            })
            .any(|child| {
                let tokens = direct_token_texts(ast, child);
                let Some(name) = tokens.get(1) else {
                    return false;
                };
                let duplicate = member_names.contains(name);
                member_names.push(name.clone());
                duplicate
            });
        // Preserve the existing bare duplicate-member diagnostic. Such a
        // definition stops checking before it can supply any view or proof.
        let formal_nodes = if parameters.is_empty() && duplicate_member {
            Vec::new()
        } else {
            mizar_resolve::symbols::source_constructor_formals(&source, symbols, &structure_symbol)?
        };
        let mut formals = Vec::new();
        let mut parameter_bindings: Vec<ExtractedVariable> = Vec::new();
        for (binder, domain) in &formal_nodes {
            let row = source
                .arena()
                .node(*binder)
                .ok_or("missing formal binder")?;
            let spelling = match row.kind() {
                SurfaceNodeKind::Token(token) => token.text.to_string(),
                _ => return Err("invalid formal binder".into()),
            };
            let SourceAnchor::Range(range) = row.origin().anchor() else {
                return Err("missing formal range".into());
            };
            let scope = lexical_scope(ast, *range)?;
            let ordinal = 0;
            let (ty, argument, domain) = if let Some(domain) = domain {
                let domain = source
                    .arena()
                    .node(*domain)
                    .ok_or("missing formal domain")?;
                let spelling = match domain.kind() {
                    SurfaceNodeKind::Token(token) => token.text.as_ref(),
                    _ => return Err("invalid formal domain".into()),
                };
                let ty = match spelling {
                    "set" => SourceStructureType::Set,
                    "object" => SourceStructureType::Object,
                    name => parameter_bindings
                        .iter()
                        .find(|variable| variable.spelling == name)
                        .ok_or("forward formal dependency")?
                        .ty
                        .clone(),
                };
                let id = normalized_type(&ty, *range, types)?;
                (
                    ty,
                    NormalizedTypeArgument::Value {
                        module: symbols.module_id().clone(),
                        scope,
                        ordinal,
                        ty: id,
                    },
                    Some(id),
                )
            } else {
                let id = types.table.borrow_mut().intern_checked_structure_type(
                    TypeHeadRef::Formal {
                        module: symbols.module_id().clone(),
                        scope,
                        ordinal,
                    },
                    Vec::new(),
                    TypeSource::new(&spelling, *range),
                );
                (
                    SourceStructureType::Normalized {
                        symbol: None,
                        application: id,
                    },
                    NormalizedTypeArgument::Type(id),
                    None,
                )
            };
            let id = normalized_type(&ty, *range, types)?;
            formals.push((id, domain, argument.clone()));
            parameter_bindings.push(ExtractedVariable {
                range: *range,
                spelling: spelling.clone(),
                symbol: source_local_variable_symbol(symbols.module_id(), &spelling),
                ty,
                argument,
            });
        }
        let mut member_inputs = Vec::new();
        let mut members = Vec::new();
        for child in children
            .iter()
            .filter_map(|id| ast.node(*id))
            .filter(|child| {
                matches!(
                    child.kind,
                    SurfaceNodeKind::StructureField | SurfaceNodeKind::StructureProperty
                )
            })
        {
            let member_tokens = direct_token_texts(ast, child);
            let spelling = member_tokens
                .get(1)
                .filter(|spelling| types.identifier(spelling))
                .cloned()
                .ok_or_else(|| "structure member has no spelling".to_owned())?;
            if member_tokens.iter().any(|token| token == ":=") {
                return Err("field defaults are outside Step 5C.2".to_owned());
            }
            let kind = match child.kind {
                SurfaceNodeKind::StructureField => SourceStructureMemberKind::Field,
                SurfaceNodeKind::StructureProperty => SourceStructureMemberKind::Property,
                _ => unreachable!(),
            };
            let type_node = one_structural_child_of_kind(ast, child, |kind| {
                matches!(kind, SurfaceNodeKind::TypeExpression)
            })?;
            let ty = extract_type(ast, type_node, &extracted, &parameter_bindings, types)?;
            let (symbol, resolver_member_spelling) =
                symbol_declared_at(symbols, child.range, SymbolKind::Selector)?;
            let member = ExtractedMember {
                spelling: spelling.clone(),
                resolver_spelling: resolver_member_spelling.clone(),
                symbol: symbol.clone(),
                kind,
                ty: ty.clone(),
            };
            member_inputs.push(SourceStructureMemberInput::new(
                symbol,
                spelling,
                resolver_member_spelling,
                kind,
                ty,
                child.range,
                member_inputs.len(),
                subtree_has_recovery(ast, child),
            ));
            if member.kind == SourceStructureMemberKind::Field {
                let ty_id = normalized_type(&member.ty, child.range, types)?;
                parameter_bindings.push(ExtractedVariable {
                    range: child.range,
                    spelling: member.spelling.clone(),
                    symbol: member.symbol.clone(),
                    ty: member.ty.clone(),
                    argument: NormalizedTypeArgument::Field {
                        owner: structure_symbol.clone(),
                        selector: member.symbol.clone(),
                        ty: ty_id,
                    },
                });
            }
            members.push(member);
        }
        if member_inputs.is_empty() {
            return Err("structure definition has no members".to_owned());
        }
        inputs.push(
            SourceStructureDefinitionInput::new(
                structure_symbol.clone(),
                resolver_spelling,
                parameters,
                member_inputs,
                node.range,
                source_ordinal,
                subtree_has_recovery(ast, node),
            )
            .with_normalized_formals(formals.clone()),
        );
        extracted.push(ExtractedDefinition {
            base_spelling,
            symbol: structure_symbol,
            members,
            formals,
            parameter_bindings,
        });
    }
    Ok((inputs, extracted))
}

fn extract_inheritances(
    ast: &SurfaceAst,
    definitions: &[ExtractedDefinition],
    variables: &[ExtractedVariable],
    types: &ExtractedTypes<'_>,
    before: usize,
) -> Result<Vec<SourceStructureInheritanceInput>, String> {
    let mut nodes = nodes_of_kind(ast, |kind| {
        matches!(kind, SurfaceNodeKind::InheritanceDefinition)
    });
    nodes.sort_by_key(|node| node.range.start);
    let mut output = Vec::new();
    for (source_ordinal, node) in nodes.into_iter().enumerate() {
        if node.range.end > before {
            continue;
        }
        let children = structural_child_ids(ast, node);
        let targets = children
            .iter()
            .filter_map(|id| ast.node(*id))
            .filter(|child| matches!(child.kind, SurfaceNodeKind::InheritanceTarget))
            .collect::<Vec<_>>();
        let [child_target, parent_target] = targets.as_slice() else {
            return Err("inheritance must have exactly two targets".to_owned());
        };
        let child_type = extract_type(ast, child_target, definitions, variables, types)?;
        let child_symbol = child_type.symbol().ok_or("nonstructural child")?;
        let child = definitions
            .iter()
            .find(|definition| &definition.symbol == child_symbol)
            .ok_or("unknown child")?;
        let parent_type = if subtree_token_texts(ast, parent_target) == ["set"] {
            None
        } else {
            Some(extract_type(
                ast,
                parent_target,
                definitions,
                variables,
                types,
            )?)
        };
        let parent_definition = parent_type
            .as_ref()
            .and_then(SourceStructureType::symbol)
            .and_then(|symbol| {
                definitions
                    .iter()
                    .find(|definition| &definition.symbol == symbol)
            });
        let parent = match parent_type {
            Some(SourceStructureType::Normalized {
                symbol: Some(symbol),
                application,
            }) => SourceStructureInheritanceParent::Normalized {
                symbol,
                application,
            },
            Some(SourceStructureType::Structure { symbol, arguments }) => {
                SourceStructureInheritanceParent::Structure { symbol, arguments }
            }
            None => SourceStructureInheritanceParent::Set,
            _ => return Err("invalid parent type".into()),
        };
        let explicit = direct_token_texts(ast, node)
            .iter()
            .any(|token| token == "where");
        let mut mappings = Vec::new();
        for mapping_node in children
            .iter()
            .filter_map(|id| ast.node(*id))
            .filter(|child| {
                matches!(
                    child.kind,
                    SurfaceNodeKind::FieldRedefinition | SurfaceNodeKind::PropertyRedefinition
                )
            })
        {
            let tokens = direct_token_texts(ast, mapping_node);
            if !matches!(tokens.len(), 5 | 6)
                || !matches!(tokens[0].as_str(), "field" | "property")
                || tokens[tokens.len() - 3] != "from"
                || tokens[tokens.len() - 1] != ";"
            {
                return Err("typed or malformed inheritance mapping is unsupported".to_owned());
            }
            let child_spelling = tokens[1].clone();
            let parent_spelling = tokens[tokens.len() - 2].clone();
            let kind = if tokens[0] == "field" {
                SourceStructureMemberKind::Field
            } else {
                SourceStructureMemberKind::Property
            };
            let child_member = unique_member_by_spelling(child, &child_spelling);
            if tokens.len() == 6 {
                let annotation_node = one_structural_child_of_kind(ast, mapping_node, |kind| {
                    matches!(kind, SurfaceNodeKind::TypeExpression)
                })?;
                let annotation = extract_type(ast, annotation_node, definitions, variables, types)?;
                if tokens[2] != "->" || child_member.is_none_or(|member| member.ty != annotation) {
                    return Err(
                        "mapping annotation does not match the resolved child member".to_owned(),
                    );
                }
            }
            let from_it = parent_spelling == "it";
            let parent_member = if from_it {
                None
            } else {
                parent_definition
                    .and_then(|parent| unique_member_by_spelling(parent, &parent_spelling))
            };
            mappings.push(SourceStructureInheritanceMappingInput::new(
                child_member.map(|member| member.symbol.clone()),
                child_spelling,
                child_member.map(|member| member.resolver_spelling.clone()),
                parent_member.map(|member| member.symbol.clone()),
                parent_spelling,
                parent_member.map(|member| member.resolver_spelling.clone()),
                from_it,
                kind,
                mapping_node.range,
                mappings.len(),
                subtree_has_recovery(ast, mapping_node),
            ));
        }
        if explicit == mappings.is_empty() {
            return Err("inheritance mapping block shape is unsupported".to_owned());
        }
        let mut input = SourceStructureInheritanceInput::new(
            child.symbol.clone(),
            parent,
            explicit,
            mappings,
            children.iter().filter_map(|id| ast.node(*id)).any(|child| {
                subtree_token_texts(ast, child)
                    .first()
                    .is_some_and(|token| token == "coherence")
            }),
            node.range,
            source_ordinal,
            subtree_has_recovery(ast, node),
        );
        input.child_type = Some(child_type);
        output.push(input);
    }
    Ok(output)
}

fn extract_variables(
    ast: &SurfaceAst,
    module: &ModuleId,
    definitions: &[ExtractedDefinition],
    types: &ExtractedTypes<'_>,
) -> Result<(Vec<SourceStructureVariableInput>, Vec<ExtractedVariable>), String> {
    let mut segments = nodes_of_kind(ast, |kind| {
        matches!(
            kind,
            SurfaceNodeKind::ReserveSegment
                | SurfaceNodeKind::TemplateParameter
                | SurfaceNodeKind::DefinitionParameter
                | SurfaceNodeKind::QuantifierVariableSegment
                | SurfaceNodeKind::QualifiedVariableSegment
        )
    });
    if let Some(block) = types.local_block {
        segments.retain(|node| block.start <= node.range.start && node.range.end <= block.end);
    }
    segments.sort_by_key(|node| node.range.start);
    let mut inputs = Vec::new();
    let mut generalized = std::collections::BTreeSet::new();
    let mut extracted = definitions
        .iter()
        .flat_map(|definition| definition.parameter_bindings.iter())
        .filter(|variable| matches!(variable.argument, NormalizedTypeArgument::Type(_)))
        .cloned()
        .collect::<Vec<_>>();
    for segment in segments {
        if matches!(segment.kind, SurfaceNodeKind::DefinitionParameter)
            && segment
                .children
                .iter()
                .filter_map(|id| ast.node(*id))
                .any(|node| matches!(node.kind, SurfaceNodeKind::QualifiedVariableSegment))
        {
            continue;
        }
        let tokens = segment
            .children
            .iter()
            .filter_map(|id| ast.node(*id))
            .filter_map(|node| {
                if matches!(node.kind, SurfaceNodeKind::QualifiedSymbol) {
                    Some(
                        qualified_symbol_spelling(ast, node)
                            .map_err(|()| "invalid binding spelling"),
                    )
                } else {
                    node.token_text().map(|text| Ok(text.to_owned()))
                }
            })
            .collect::<Result<Vec<_>, _>>()?;
        let boundary = tokens
            .iter()
            .position(|token| matches!(token.as_str(), "for" | "be" | "being"));
        let names = tokens[usize::from(tokens.first().is_some_and(|token| token == "let"))
            ..boundary.unwrap_or(tokens.len())]
            .iter()
            .filter(|token| token.as_str() != ",")
            .cloned()
            .collect::<Vec<_>>();
        if names.is_empty() || names.iter().any(|name| !types.identifier(name)) {
            return Err("variable segment has unsupported spelling".to_owned());
        }
        let type_node = structural_child_ids(ast, segment)
            .into_iter()
            .filter_map(|id| ast.node(id))
            .find(|node| {
                matches!(
                    node.kind,
                    SurfaceNodeKind::TypeExpression | SurfaceNodeKind::TypeHead
                )
            });
        let Some(type_node) = type_node else {
            if names.iter().all(|name| {
                extracted
                    .iter()
                    .any(|variable: &ExtractedVariable| &variable.spelling == name)
            }) {
                continue;
            }
            return Err("untyped variable has no earlier exact declaration".to_owned());
        };
        if subtree_token_texts(ast, type_node) == ["type"] {
            continue;
        }
        let ty = extract_type(ast, type_node, definitions, &extracted, types)?;
        for (ordinal, name) in names.into_iter().enumerate() {
            if let Some(prior) = extracted
                .iter()
                .find(|variable: &&ExtractedVariable| variable.spelling == name)
            {
                let owner = |range: SourceRange| {
                    ast.nodes()
                        .iter()
                        .find(|node| {
                            matches!(node.kind, SurfaceNodeKind::TheoremItem)
                                && node.range.start <= range.start
                                && range.end <= node.range.end
                        })
                        .map(|node| node.range)
                };
                if prior.ty != ty
                    || !matches!(segment.kind, SurfaceNodeKind::QualifiedVariableSegment)
                    || owner(segment.range).is_none()
                    || owner(segment.range) != owner(prior.range)
                    || !binding_visible(ast, prior, segment.range)
                    || !generalized.insert(name.clone())
                {
                    return Err("ambiguous shadowed structure binding".into());
                }
                continue;
            }
            let symbol = source_local_variable_symbol(module, &name);
            inputs.push(SourceStructureVariableInput::new(
                symbol.clone(),
                name.clone(),
                ty.clone(),
                segment.range,
                inputs.len(),
                subtree_has_recovery(ast, segment),
            ));
            inputs.last_mut().ok_or("missing binding")?.scope_range = ast
                .nodes()
                .iter()
                .filter(|node| {
                    matches!(
                        node.kind,
                        SurfaceNodeKind::DefinitionBlockItem
                            | SurfaceNodeKind::PropertyImplementation
                            | SurfaceNodeKind::TheoremItem
                    ) && node.range.start <= segment.range.start
                        && segment.range.end <= node.range.end
                })
                .min_by_key(|node| node.range.end - node.range.start)
                .map(|node| node.range);
            let argument = NormalizedTypeArgument::Value {
                module: module.clone(),
                scope: lexical_scope(ast, segment.range)?,
                ordinal,
                ty: normalized_type(&ty, segment.range, types)?,
            };
            inputs
                .last_mut()
                .ok_or("missing source variable")?
                .normalized_argument = Some(argument.clone());
            extracted.push(ExtractedVariable {
                range: segment.range,
                argument,
                spelling: name,
                symbol,
                ty: ty.clone(),
            });
        }
    }
    Ok((inputs, extracted))
}

fn extract_claims(
    ast: &SurfaceAst,
    symbols: &SymbolEnv,
    definitions: &[ExtractedDefinition],
    variables: &[ExtractedVariable],
    types: &ExtractedTypes<'_>,
) -> Result<(Vec<SourceStructureTerm>, Vec<SourceStructureClaimInput>), String> {
    let mut theorems = nodes_of_kind(ast, |kind| matches!(kind, SurfaceNodeKind::TheoremItem));
    theorems.sort_by_key(|node| node.range.start);
    let mut terms = Vec::new();
    let mut claims = Vec::new();
    for theorem in theorems {
        let formula = structural_child_ids(ast, theorem)
            .into_iter()
            .filter_map(|id| ast.node(id))
            .find(|node| matches!(node.kind, SurfaceNodeKind::FormulaExpression))
            .ok_or_else(|| "theorem has no proposition formula".to_owned())?;
        let mut premises = Vec::new();
        let proposition =
            extract_equality(ast, formula, definitions, variables, types, &mut premises)?;
        for premise in &premises {
            terms.push(premise.left().clone());
            terms.push(premise.right().clone());
        }
        terms.push(proposition.left().clone());
        terms.push(proposition.right().clone());

        let mut conclusion_nodes = Vec::new();
        collect_descendants(ast, theorem, &mut |node| {
            if matches!(node.kind, SurfaceNodeKind::ConclusionStatement) {
                conclusion_nodes.push(node);
            }
        });
        conclusion_nodes.sort_by_key(|node| node.range.start);
        let mut conclusions = Vec::new();
        for conclusion in conclusion_nodes {
            let proposition_node = first_descendant(ast, conclusion, |kind| {
                matches!(kind, SurfaceNodeKind::Proposition)
            })
            .ok_or_else(|| "thus conclusion has no proposition".to_owned())?;
            let mut restrictions = Vec::new();
            let equality = extract_equality(
                ast,
                proposition_node,
                definitions,
                variables,
                types,
                &mut restrictions,
            )?;
            if !restrictions.is_empty() {
                return Err("restricted proof conclusions are outside the structure slice".into());
            }
            terms.push(equality.left().clone());
            terms.push(equality.right().clone());
            conclusions.push(equality);
        }
        if conclusions.is_empty() {
            return Err("Step 5C.2 theorem has no thus conclusion".to_owned());
        }
        claims.push(SourceStructureClaimInput::new(
            proposition,
            conclusions,
            theorem.range,
            claims.len(),
            subtree_has_recovery(ast, theorem),
        ));
        let claim = claims.last_mut().ok_or("missing claim")?;
        claim.symbol = Some(symbol_declared_at(symbols, theorem.range, SymbolKind::Theorem)?.0);
        claim.premises = premises;
    }
    terms.sort_by_key(SourceStructureTerm::source_ordinal);
    if terms
        .windows(2)
        .any(|window| window[0].source_ordinal() >= window[1].source_ordinal())
    {
        return Err("top-level structure terms are not strictly source ordered".to_owned());
    }
    Ok((terms, claims))
}

fn extract_equality(
    ast: &SurfaceAst,
    root: &SurfaceNode,
    definitions: &[ExtractedDefinition],
    variables: &[ExtractedVariable],
    types: &ExtractedTypes<'_>,
    premises: &mut Vec<SourceStructureEqualityInput>,
) -> Result<SourceStructureEqualityInput, String> {
    fn equality_node<'a>(
        ast: &'a SurfaceAst,
        node: &'a SurfaceNode,
        conditions: &mut Vec<&'a SurfaceNode>,
    ) -> Option<&'a SurfaceNode> {
        use mizar_syntax::SurfaceQuantifierKind;
        match node.kind {
            SurfaceNodeKind::BuiltinPredicateApplication => Some(node),
            SurfaceNodeKind::FormulaExpression
            | SurfaceNodeKind::ParenthesizedFormula
            | SurfaceNodeKind::Proposition => {
                let children = structural_child_ids(ast, node);
                let [child] = children.as_slice() else {
                    return None;
                };
                equality_node(ast, ast.node(*child)?, conditions)
            }
            SurfaceNodeKind::QuantifiedFormula(SurfaceQuantifierKind::Universal) => {
                let children = structural_child_ids(ast, node)
                    .into_iter()
                    .filter_map(|id| ast.node(id))
                    .filter(|child| {
                        !matches!(child.kind, SurfaceNodeKind::QuantifierVariableSegment)
                    })
                    .collect::<Vec<_>>();
                match children.as_slice() {
                    [child] => equality_node(ast, child, conditions),
                    [condition, child]
                        if direct_token_texts(ast, node)
                            .iter()
                            .any(|token| token == "st") =>
                    {
                        conditions.push(condition);
                        equality_node(ast, child, conditions)
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }
    let mut conditions = Vec::new();
    let predicate = equality_node(ast, root, &mut conditions)
        .ok_or_else(|| "claim is not a builtin equality".to_owned())?;
    for condition in conditions {
        if matches!(condition.kind, SurfaceNodeKind::QuantifiedFormula(_))
            || first_descendant(ast, condition, |kind| {
                matches!(kind, SurfaceNodeKind::QuantifiedFormula(_))
            })
            .is_some()
        {
            return Err("quantified restrictions are outside the structure slice".into());
        }
        let mut nested = Vec::new();
        let equality =
            extract_equality(ast, condition, definitions, variables, types, &mut nested)?;
        if !nested.is_empty() {
            return Err("nested equality restrictions are outside the structure slice".into());
        }
        premises.push(equality);
    }
    if direct_token_texts(ast, predicate).as_slice() != ["="] {
        return Err("claim predicate is not exact equality".to_owned());
    }
    let children = structural_child_ids(ast, predicate);
    let [left_id, right_id] = children.as_slice() else {
        return Err("equality does not have two terms".to_owned());
    };
    let left_node = ast
        .node(*left_id)
        .ok_or_else(|| "equality left term disappeared".to_owned())?;
    let right_node = ast
        .node(*right_id)
        .ok_or_else(|| "equality right term disappeared".to_owned())?;
    let (left, _) = extract_term(ast, left_node, definitions, variables, types)?;
    let (right, _) = extract_term(ast, right_node, definitions, variables, types)?;
    Ok(SourceStructureEqualityInput::new(
        left,
        right,
        predicate.range,
        predicate.range.start,
        subtree_has_recovery(ast, predicate),
    ))
}

fn extract_term(
    ast: &SurfaceAst,
    node: &SurfaceNode,
    definitions: &[ExtractedDefinition],
    variables: &[ExtractedVariable],
    types: &ExtractedTypes<'_>,
) -> Result<(SourceStructureTerm, Option<SourceStructureType>), String> {
    if subtree_has_recovery(ast, node) {
        return Err("recovered term is not admitted".to_owned());
    }
    match &node.kind {
        SurfaceNodeKind::ChoiceTerm => {
            let type_node = one_structural_child_of_kind(ast, node, |kind| {
                matches!(kind, SurfaceNodeKind::TypeExpression)
            })?;
            let tokens = subtree_token_texts(ast, type_node);
            if tokens.get(1).map(String::as_str) != Some("of") {
                return Err("ordinary choice is outside the structure slice".into());
            }
            let target = definition_by_spelling(definitions, &tokens[0])?;
            let subject_node = first_descendant(ast, type_node, |kind| {
                matches!(kind, SurfaceNodeKind::TermExpression)
            })
            .ok_or("missing forgetting subject")?;
            let (subject, _) = extract_term(ast, subject_node, definitions, variables, types)?;
            let target = SourceStructureType::Structure {
                symbol: target.symbol.clone(),
                arguments: Vec::new(),
            };
            Ok((
                SourceStructureTerm::View {
                    subject: Box::new(subject),
                    target: target.clone(),
                    operation: SourceStructureViewOperation::Forget,
                    source_range: node.range,
                    source_ordinal: node.range.start,
                    recovered: false,
                },
                Some(target),
            ))
        }
        SurfaceNodeKind::QuaExpression => {
            let target_node = one_structural_child_of_kind(ast, node, |kind| {
                matches!(kind, SurfaceNodeKind::TypeExpression)
            })?;
            let subject_node = structural_child_ids(ast, node)
                .into_iter()
                .filter_map(|id| ast.node(id))
                .find(|child| !matches!(child.kind, SurfaceNodeKind::TypeExpression))
                .ok_or("qua has no subject")?;
            let (subject, _) = extract_term(ast, subject_node, definitions, variables, types)?;
            let target = extract_type(ast, target_node, definitions, variables, types)?;
            Ok((
                SourceStructureTerm::View {
                    subject: Box::new(subject),
                    target: target.clone(),
                    operation: SourceStructureViewOperation::Qua,
                    source_range: node.range,
                    source_ordinal: node.range.start,
                    recovered: false,
                },
                Some(target),
            ))
        }
        SurfaceNodeKind::TermExpression | SurfaceNodeKind::ParenthesizedTerm => {
            let children = structural_child_ids(ast, node);
            let [child] = children.as_slice() else {
                return Err("term shell does not have one structural child".to_owned());
            };
            extract_term(
                ast,
                ast.node(*child)
                    .ok_or_else(|| "term shell child disappeared".to_owned())?,
                definitions,
                variables,
                types,
            )
        }
        SurfaceNodeKind::TermReference => {
            let spelling = match direct_token_texts(ast, node).as_slice() {
                [spelling] => spelling.clone(),
                [] => {
                    let qualified = one_structural_child_of_kind(ast, node, |kind| {
                        matches!(kind, SurfaceNodeKind::QualifiedSymbol)
                    })?;
                    qualified_symbol_spelling(ast, qualified)
                        .map_err(|()| "invalid qualified reference")?
                }
                _ => return Err("unsupported reference arguments".into()),
            };
            if let Some((receiver, target)) = spelling.split_once('.')
                && let (Some(variable), Ok(definition)) = (
                    variables.iter().find(|variable| {
                        variable.spelling == receiver && binding_visible(ast, variable, node.range)
                    }),
                    definition_by_spelling(definitions, target),
                )
            {
                let owner = structure_definition_for_type(definitions, Some(&variable.ty))?;
                if variable.range.end > node.range.start
                    || unique_member_by_spelling(owner, target).is_some()
                    || !definition.formals.is_empty()
                {
                    return Err("ambiguous or unavailable outer forgetting".into());
                }
                let receiver_range = first_descendant(ast, node, |kind| {
                    matches!(kind, SurfaceNodeKind::PathSegment)
                })
                .map_or(node.range, |segment| segment.range);
                let subject = SourceStructureTerm::Variable {
                    symbol: variable.symbol.clone(),
                    spelling: receiver.into(),
                    source_range: receiver_range,
                    source_ordinal: receiver_range.start,
                    recovered: false,
                };
                let target = SourceStructureType::Structure {
                    symbol: definition.symbol.clone(),
                    arguments: Vec::new(),
                };
                return Ok((
                    SourceStructureTerm::View {
                        subject: Box::new(subject),
                        target: target.clone(),
                        operation: SourceStructureViewOperation::Forget,
                        source_range: node.range,
                        source_ordinal: node.range.start,
                        recovered: false,
                    },
                    Some(target),
                ));
            }
            let variable = variables
                .iter()
                .find(|variable| {
                    variable.spelling == spelling && binding_visible(ast, variable, node.range)
                })
                .ok_or_else(|| format!("unresolved structure variable `{spelling}`"))?;
            if variable.range.end > node.range.start {
                return Err("structure binding is not yet in scope".into());
            }
            Ok((
                SourceStructureTerm::Variable {
                    symbol: variable.symbol.clone(),
                    spelling,
                    source_range: node.range,
                    source_ordinal: node.range.start,
                    recovered: false,
                },
                Some(variable.ty.clone()),
            ))
        }
        SurfaceNodeKind::StructureConstructor => {
            let children = structural_child_ids(ast, node);
            let symbol_node = children
                .iter()
                .filter_map(|id| ast.node(*id))
                .find(|child| matches!(child.kind, SurfaceNodeKind::QualifiedSymbol))
                .ok_or_else(|| "constructor has no structure symbol".to_owned())?;
            let spelling = qualified_symbol_spelling(ast, symbol_node)
                .map_err(|()| "constructor structure spelling is malformed".to_owned())?;
            let definition = definition_by_spelling(definitions, &spelling)?;
            let mut arguments = Vec::new();
            for argument_node in children
                .iter()
                .filter_map(|id| ast.node(*id))
                .filter(|child| matches!(child.kind, SurfaceNodeKind::FieldArgument))
            {
                let argument_spelling = direct_token_texts(ast, argument_node)
                    .first()
                    .cloned()
                    .ok_or_else(|| "field argument has no spelling".to_owned())?;
                let value_node = one_structural_child_of_kind(ast, argument_node, |kind| {
                    matches!(kind, SurfaceNodeKind::TermExpression)
                })?;
                let (value, _) = extract_term(ast, value_node, definitions, variables, types)?;
                let member = member_by_spelling(definition, &argument_spelling)
                    .filter(|member| member.kind == SourceStructureMemberKind::Field)
                    .map(|member| member.symbol.clone());
                let resolver_spelling = member
                    .as_ref()
                    .and_then(|symbol| {
                        definition
                            .members
                            .iter()
                            .find(|candidate| &candidate.symbol == symbol)
                    })
                    .map(|member| member.resolver_spelling.clone());
                arguments.push(SourceStructureFieldArgument::new(
                    member,
                    argument_spelling,
                    resolver_spelling,
                    Box::new(value),
                    argument_node.range,
                    arguments.len(),
                    false,
                ));
            }
            let ty = if children
                .iter()
                .filter_map(|id| ast.node(*id))
                .any(|node| matches!(node.kind, SurfaceNodeKind::TypeArguments))
            {
                extract_type(ast, node, definitions, variables, types)?
            } else {
                if !definition.formals.is_empty() {
                    return Err("missing constructor actuals".into());
                }
                SourceStructureType::Structure {
                    symbol: definition.symbol.clone(),
                    arguments: Vec::new(),
                }
            };
            let application = match ty {
                SourceStructureType::Normalized { application, .. } => Some(application),
                _ => None,
            };
            Ok((
                SourceStructureTerm::Constructor {
                    application,
                    structure: definition.symbol.clone(),
                    type_arguments: Vec::new(),
                    arguments,
                    source_range: node.range,
                    source_ordinal: node.range.start,
                    recovered: false,
                },
                Some(ty),
            ))
        }
        SurfaceNodeKind::SelectorAccess => {
            let children = structural_child_ids(ast, node);
            let subject_node = children
                .first()
                .and_then(|id| ast.node(*id))
                .ok_or_else(|| "selector subject disappeared".to_owned())?;
            if children.len() != 1 {
                return Err("selector calls are outside Step 5C.2".to_owned());
            }
            let tokens = direct_token_texts(ast, node);
            let [dot, spelling] = tokens.as_slice() else {
                return Err("selector token shape is unsupported".to_owned());
            };
            if dot != "." || !is_identifier_spelling(spelling) {
                return Err("selector spelling is malformed".to_owned());
            }
            let (subject, subject_ty) =
                extract_term(ast, subject_node, definitions, variables, types)?;
            let definition = structure_definition_for_type(definitions, subject_ty.as_ref())?;
            let member = unique_member_by_spelling(definition, spelling);
            if let Ok(target) = definition_by_spelling(definitions, spelling) {
                if member.is_some() {
                    return Err("ambiguous selector/forgetting role".to_owned());
                }
                let target = SourceStructureType::Structure {
                    symbol: target.symbol.clone(),
                    arguments: Vec::new(),
                };
                return Ok((
                    SourceStructureTerm::View {
                        subject: Box::new(subject),
                        target: target.clone(),
                        operation: SourceStructureViewOperation::Forget,
                        source_range: node.range,
                        source_ordinal: node.range.start,
                        recovered: false,
                    },
                    Some(target),
                ));
            }
            let selected_ty = member
                .map(|member| {
                    selected_type(
                        definition,
                        member,
                        subject_ty
                            .as_ref()
                            .ok_or("missing selector receiver type")?,
                        &subject,
                        definitions,
                        variables,
                        types,
                    )
                })
                .transpose()?;
            Ok((
                SourceStructureTerm::Select {
                    subject: Box::new(subject),
                    member: member.map(|member| member.symbol.clone()),
                    spelling: spelling.clone(),
                    resolver_spelling: member.map(|member| member.resolver_spelling.clone()),
                    source_range: node.range,
                    source_ordinal: node.range.start,
                    recovered: false,
                },
                selected_ty,
            ))
        }
        SurfaceNodeKind::StructureUpdate => {
            let children = structural_child_ids(ast, node);
            let subject_node = children
                .first()
                .and_then(|id| ast.node(*id))
                .ok_or_else(|| "update subject disappeared".to_owned())?;
            let updates = children
                .iter()
                .filter_map(|id| ast.node(*id))
                .filter(|child| matches!(child.kind, SurfaceNodeKind::FieldUpdate))
                .collect::<Vec<_>>();
            let [update] = updates.as_slice() else {
                return Err("Step 5C.2 requires exactly one field update".to_owned());
            };
            let (subject, subject_ty) =
                extract_term(ast, subject_node, definitions, variables, types)?;
            let definition = structure_definition_for_type(definitions, subject_ty.as_ref())?;
            let tokens = direct_token_texts(ast, update);
            let [spelling, assign] = tokens.as_slice() else {
                return Err("field update path is unsupported".to_owned());
            };
            if assign != ":=" || !is_identifier_spelling(spelling) {
                return Err("field update spelling is malformed".to_owned());
            }
            let value_node = one_structural_child_of_kind(ast, update, |kind| {
                matches!(kind, SurfaceNodeKind::TermExpression)
            })?;
            let (value, _) = extract_term(ast, value_node, definitions, variables, types)?;
            let member = unique_member_by_spelling(definition, spelling)
                .filter(|member| member.kind == SourceStructureMemberKind::Field)
                .ok_or_else(|| "update field did not resolve uniquely".to_owned())?;
            Ok((
                SourceStructureTerm::Update {
                    subject: Box::new(subject),
                    member: Some(member.symbol.clone()),
                    spelling: spelling.clone(),
                    resolver_spelling: Some(member.resolver_spelling.clone()),
                    value: Box::new(value),
                    source_range: node.range,
                    source_ordinal: node.range.start,
                    recovered: false,
                },
                subject_ty,
            ))
        }
        kind => Err(format!("unsupported Step 5C.2 term node {kind:?}")),
    }
}

fn extract_type(
    ast: &SurfaceAst,
    node: &SurfaceNode,
    definitions: &[ExtractedDefinition],
    variables: &[ExtractedVariable],
    types: &ExtractedTypes<'_>,
) -> Result<SourceStructureType, String> {
    if subtree_has_recovery(ast, node) {
        return Err("recovered type is not admitted".into());
    }
    let tokens = subtree_token_texts(ast, node);
    if tokens == ["set"] {
        return Ok(SourceStructureType::Set);
    }
    if tokens == ["object"] {
        return Ok(SourceStructureType::Object);
    }
    if let [name] = tokens.as_slice() {
        if let Some(variable) = variables.iter().rev().find(|variable| {
            variable.spelling == *name
                && variable.range.end <= node.range.start
                && binding_visible(ast, variable, node.range)
        }) && matches!(variable.argument, NormalizedTypeArgument::Type(_))
        {
            return Ok(variable.ty.clone());
        }
        let definition = definition_by_spelling(definitions, name)?;
        if !definition.formals.is_empty() {
            return Err("missing complete structure actuals".into());
        }
        return Ok(SourceStructureType::Structure {
            symbol: definition.symbol.clone(),
            arguments: Vec::new(),
        });
    }
    let name = tokens.first().ok_or("missing type head")?;
    let definition = definition_by_spelling(definitions, name)?;
    let args = first_descendant(ast, node, |kind| {
        matches!(
            kind,
            SurfaceNodeKind::TypeArguments | SurfaceNodeKind::TemplateArguments
        )
    })
    .ok_or_else(|| format!("missing bracket actuals in {:?}: {:?}", node.kind, tokens))?;
    let actual_nodes = structural_child_ids(ast, args);
    if actual_nodes.len() != definition.formals.len() {
        return Err("incomplete structure actuals".into());
    }
    let mut actuals = Vec::new();
    for (argument, (_, domain, _)) in actual_nodes.iter().zip(&definition.formals) {
        let argument = ast.node(*argument).ok_or("missing argument node")?;
        if domain.is_none() {
            let ty = extract_type(ast, argument, definitions, variables, types)?;
            actuals.push(NormalizedTypeArgument::Type(normalized_type(
                &ty,
                argument.range,
                types,
            )?));
        } else {
            let (term, _) = extract_term(ast, argument, definitions, variables, types)?;
            let actual = normalized_argument(&term, definitions, variables, types)?;
            if types.local_block.is_some()
                && !matches!(
                    actual,
                    NormalizedTypeArgument::Field { .. } | NormalizedTypeArgument::Value { .. }
                )
            {
                return Err("unsupported field dependency".into());
            }
            if !matches!(actual, NormalizedTypeArgument::Field { .. }) {
                types.actual_terms.borrow_mut().push(term);
            }
            actuals.push(actual);
        }
    }
    let formals = definition
        .formals
        .iter()
        .map(|(id, domain, _)| (*id, *domain))
        .collect::<Vec<_>>();
    types
        .table
        .borrow()
        .check_structure_actuals(&formals, &actuals)?;
    let id = types.table.borrow_mut().intern_checked_structure_type(
        TypeHeadRef::Structure(definition.symbol.clone()),
        actuals,
        TypeSource::new(name, node.range),
    );
    Ok(SourceStructureType::Normalized {
        symbol: Some(definition.symbol.clone()),
        application: id,
    })
}

fn binding_visible(ast: &SurfaceAst, variable: &ExtractedVariable, usage: SourceRange) -> bool {
    if let Some(quantifier) = ast
        .nodes()
        .iter()
        .filter(|node| {
            matches!(node.kind, SurfaceNodeKind::QuantifiedFormula(_))
                && node.range.start <= variable.range.start
                && variable.range.end <= node.range.end
        })
        .min_by_key(|node| node.range.end - node.range.start)
    {
        if quantifier.range.start <= usage.start && usage.end <= quantifier.range.end {
            return true;
        }
        let Some(theorem) = ast.nodes().iter().find(|node| {
            matches!(node.kind, SurfaceNodeKind::TheoremItem)
                && node.range.start <= variable.range.start
                && usage.end <= node.range.end
        }) else {
            return false;
        };
        let Some(formula) = theorem
            .children
            .iter()
            .filter_map(|id| ast.node(*id))
            .find(|node| matches!(node.kind, SurfaceNodeKind::FormulaExpression))
        else {
            return false;
        };
        if usage.start < formula.range.end {
            return false;
        }
        for outer in ast.nodes().iter().filter(|node| {
            matches!(node.kind, SurfaceNodeKind::QuantifiedFormula(_))
                && node.range.start <= quantifier.range.start
                && quantifier.range.end <= node.range.end
        }) {
            let children = structural_child_ids(ast, outer)
                .into_iter()
                .filter_map(|id| ast.node(id))
                .filter(|node| !matches!(node.kind, SurfaceNodeKind::QuantifierVariableSegment))
                .collect::<Vec<_>>();
            if let [condition, _] = children.as_slice()
                && condition.range.start <= quantifier.range.start
                && quantifier.range.end <= condition.range.end
            {
                return false;
            }
        }
    }
    ast.nodes()
        .iter()
        .filter(|node| {
            matches!(
                node.kind,
                SurfaceNodeKind::DefinitionBlockItem
                    | SurfaceNodeKind::PropertyImplementation
                    | SurfaceNodeKind::TheoremItem
            ) && node.range.start <= variable.range.start
                && variable.range.end <= node.range.end
        })
        .min_by_key(|node| node.range.end - node.range.start)
        .is_none_or(|owner| owner.range.start <= usage.start && usage.end <= owner.range.end)
}

fn normalized_type(
    ty: &SourceStructureType,
    range: SourceRange,
    types: &ExtractedTypes<'_>,
) -> Result<NormalizedTypeId, String> {
    let head = match ty {
        SourceStructureType::Normalized { application, .. } => return Ok(*application),
        SourceStructureType::Set => TypeHeadRef::BuiltinSet,
        SourceStructureType::Object => TypeHeadRef::BuiltinObject,
        SourceStructureType::Structure { symbol, arguments } if arguments.is_empty() => {
            TypeHeadRef::Structure(symbol.clone())
        }
        _ => return Err("unresolved source actual".into()),
    };
    Ok(types.table.borrow_mut().intern_checked_structure_type(
        head,
        Vec::new(),
        TypeSource::new("structure type", range),
    ))
}

fn argument_source_type(
    argument: &NormalizedTypeArgument,
    types: &ExtractedTypes<'_>,
) -> Result<SourceStructureType, String> {
    let id = match argument {
        NormalizedTypeArgument::Value { ty, .. }
        | NormalizedTypeArgument::Field { ty, .. }
        | NormalizedTypeArgument::Select { ty, .. } => *ty,
        NormalizedTypeArgument::View { target, .. }
        | NormalizedTypeArgument::StructuralView { target, .. } => *target,
        _ => return Err("type used as selector receiver".into()),
    };
    super::source_type(&types.table.borrow(), id).ok_or_else(|| "missing actual type".into())
}

fn selected_type(
    owner: &ExtractedDefinition,
    member: &ExtractedMember,
    instance: &SourceStructureType,
    subject: &SourceStructureTerm,
    definitions: &[ExtractedDefinition],
    variables: &[ExtractedVariable],
    types: &ExtractedTypes<'_>,
) -> Result<SourceStructureType, String> {
    let instance = normalized_type(instance, subject.source_range(), types)?;
    let member_ty = normalized_type(&member.ty, subject.source_range(), types)?;
    let needed = types.table.borrow().structure_field_dependencies(member_ty);
    let mut values = Vec::new();
    for field in owner
        .members
        .iter()
        .take_while(|row| row.symbol != member.symbol)
        .filter(|row| row.kind == SourceStructureMemberKind::Field && needed.contains(&row.symbol))
    {
        let raw_ty = normalized_type(&field.ty, subject.source_range(), types)?;
        let ty = types
            .table
            .borrow_mut()
            .instantiate_structure_member(&owner.formals, instance, raw_ty, &values, &[])
            .ok_or("uninstantiated preceding field")?;
        let value = if let SourceStructureTerm::Constructor { arguments, .. } = subject {
            normalized_argument(
                arguments
                    .iter()
                    .find(|argument| argument.member() == Some(&field.symbol))
                    .ok_or("missing preceding constructor field")?
                    .value(),
                definitions,
                variables,
                types,
            )?
        } else {
            NormalizedTypeArgument::Select {
                value: Box::new(normalized_argument(subject, definitions, variables, types)?),
                selector: field.symbol.clone(),
                ty,
            }
        };
        values.push((
            NormalizedTypeArgument::Field {
                owner: owner.symbol.clone(),
                selector: field.symbol.clone(),
                ty: raw_ty,
            },
            value,
        ));
    }
    let ty = normalized_type(&member.ty, subject.source_range(), types)?;
    let id = types
        .table
        .borrow_mut()
        .instantiate_structure_member(&owner.formals, instance, ty, &values, &[])
        .ok_or("uninstantiated selector result")?;
    super::source_type(&types.table.borrow(), id)
        .ok_or_else(|| "missing selector result type".into())
}

fn normalized_argument(
    term: &SourceStructureTerm,
    definitions: &[ExtractedDefinition],
    variables: &[ExtractedVariable],
    types: &ExtractedTypes<'_>,
) -> Result<NormalizedTypeArgument, String> {
    match term {
        SourceStructureTerm::Variable { symbol, .. } => variables
            .iter()
            .find(|variable| &variable.symbol == symbol)
            .map(|variable| variable.argument.clone())
            .ok_or_else(|| "missing actual binder".into()),
        SourceStructureTerm::Select {
            subject,
            member: Some(selector),
            ..
        } => {
            let value = normalized_argument(subject, definitions, variables, types)?;
            let instance = argument_source_type(&value, types)?;
            let owner = structure_definition_for_type(definitions, Some(&instance))?;
            let member = owner
                .members
                .iter()
                .find(|member| &member.symbol == selector)
                .ok_or("missing actual selector")?;
            let ty = selected_type(
                owner,
                member,
                &instance,
                subject,
                definitions,
                variables,
                types,
            )?;
            Ok(NormalizedTypeArgument::Select {
                value: Box::new(value),
                selector: selector.clone(),
                ty: normalized_type(&ty, term.source_range(), types)?,
            })
        }
        SourceStructureTerm::View {
            subject,
            target,
            operation: SourceStructureViewOperation::Qua,
            ..
        } => {
            let value = Box::new(normalized_argument(subject, definitions, variables, types)?);
            let target_id = normalized_type(target, term.source_range(), types)?;
            if target == &SourceStructureType::Object {
                let source_ty = match &*value {
                    NormalizedTypeArgument::Value { ty, .. }
                    | NormalizedTypeArgument::Select { ty, .. }
                    | NormalizedTypeArgument::Field { ty, .. } => *ty,
                    NormalizedTypeArgument::View { target, .. }
                    | NormalizedTypeArgument::StructuralView { target, .. } => *target,
                    _ => return Err("type used as a value actual".into()),
                };
                if !matches!(
                    types.table.borrow().get(source_ty).map(|row| &row.head),
                    Some(
                        TypeHeadRef::BuiltinSet
                            | TypeHeadRef::BuiltinObject
                            | TypeHeadRef::Structure(_)
                    )
                ) {
                    return Err("unjustified object view".into());
                }
                return Ok(NormalizedTypeArgument::View {
                    value,
                    target: target_id,
                });
            }
            let source_id = match &*value {
                NormalizedTypeArgument::Value { ty, .. }
                | NormalizedTypeArgument::Select { ty, .. }
                | NormalizedTypeArgument::Field { ty, .. } => *ty,
                NormalizedTypeArgument::View { target, .. }
                | NormalizedTypeArgument::StructuralView { target, .. } => *target,
                _ => return Err("type used as a value actual".into()),
            };
            let source = super::source_type(&types.table.borrow(), source_id)
                .ok_or("missing actual source type")?;
            // Path candidates come only from earlier complete declarations. They
            // grant no admission; the ordinary semantic pass and all edge VCs still run.
            let edges = extract_inheritances(
                types.ast,
                definitions,
                variables,
                types,
                term.source_range().start,
            )?;
            let candidates = edges
                .into_iter()
                .map(|edge| super::SourceStructureView {
                    child: edge.child.clone(),
                    parent: edge.parent,
                    mappings: edge.mappings,
                    identity: false,
                    source_range: edge.source_range,
                    source_ordinal: edge.source_ordinal,
                    child_type: edge.child_type.unwrap_or(SourceStructureType::Structure {
                        symbol: edge.child,
                        arguments: Vec::new(),
                    }),
                })
                .collect::<Vec<_>>();
            let path = super::typed_view_path(
                &candidates,
                &source,
                target,
                term.source_range().start,
                &mut types.table.borrow_mut(),
            )
            .map_err(|error| error.to_string())?;
            let path = path
                .into_iter()
                .map(|index| candidates[index].identity())
                .collect();
            Ok(NormalizedTypeArgument::StructuralView {
                value,
                target: target_id,
                path,
            })
        }
        _ => Err("unsupported value actual".into()),
    }
}

fn lexical_scope(ast: &SurfaceAst, range: SourceRange) -> Result<LocalTermScope, String> {
    fn visit(
        ast: &SurfaceAst,
        node: &SurfaceNode,
        range: SourceRange,
        path: &mut Vec<u32>,
    ) -> Option<Vec<u32>> {
        if !(node.range.source_id == range.source_id
            && node.range.start <= range.start
            && range.end <= node.range.end)
        {
            return None;
        }
        for (index, id) in structural_child_ids(ast, node).into_iter().enumerate() {
            let child = ast.node(id)?;
            if child.range.source_id == range.source_id
                && child.range.start <= range.start
                && range.end <= child.range.end
            {
                path.push(u32::try_from(index).ok()?);
                return visit(ast, child, range, path);
            }
        }
        Some(path.clone())
    }
    let root = ast
        .node(ast.root().ok_or("missing source root")?)
        .ok_or("missing source root")?;
    let path = visit(ast, root, range, &mut Vec::new()).ok_or("missing lexical owner")?;
    Ok(LocalTermScope::new(path))
}

fn symbol_declared_at(
    symbols: &SymbolEnv,
    range: SourceRange,
    kind: SymbolKind,
) -> Result<(SymbolId, String), String> {
    let candidates = symbols
        .symbols()
        .iter()
        .filter(|entry| {
            entry.kind() == kind
                && entry.symbol().module() == symbols.module_id()
                && matches!(entry.origin().anchor(), SourceAnchor::Range(origin) if *origin == range)
        })
        .collect::<Vec<_>>();
    let [entry] = candidates.as_slice() else {
        return Err(format!(
            "expected one {kind:?} resolver row at {}..{}, found {}",
            range.start,
            range.end,
            candidates.len()
        ));
    };
    let definition = symbols
        .definitions()
        .by_symbol(entry.symbol())
        .ok_or_else(|| "resolver symbol has no definition row".to_owned())?;
    let expected_definition_kind = match kind {
        SymbolKind::Structure => DefinitionKind::Structure,
        SymbolKind::Theorem => DefinitionKind::Theorem,
        _ => DefinitionKind::Selector,
    };
    if definition.kind() != expected_definition_kind
        || symbols
            .definitions()
            .iter()
            .filter(|candidate| candidate.symbol() == entry.symbol())
            .count()
            != 1
    {
        return Err("resolver definition identity is not exact".to_owned());
    }
    Ok((entry.symbol().clone(), entry.primary_spelling().to_owned()))
}

fn definition_by_spelling<'a>(
    definitions: &'a [ExtractedDefinition],
    spelling: &str,
) -> Result<&'a ExtractedDefinition, String> {
    let candidates = definitions
        .iter()
        .filter(|definition| definition.base_spelling == spelling)
        .collect::<Vec<_>>();
    let [definition] = candidates.as_slice() else {
        return Err(format!(
            "structure `{spelling}` did not resolve uniquely in source definitions"
        ));
    };
    Ok(definition)
}

fn structure_definition_for_type<'a>(
    definitions: &'a [ExtractedDefinition],
    ty: Option<&SourceStructureType>,
) -> Result<&'a ExtractedDefinition, String> {
    let Some(symbol) = ty.and_then(SourceStructureType::symbol) else {
        return Err("selector/update subject has no exact structure type".to_owned());
    };
    definitions
        .iter()
        .find(|definition| &definition.symbol == symbol)
        .ok_or_else(|| "subject structure identity is not source declared".to_owned())
}

fn member_by_spelling<'a>(
    definition: &'a ExtractedDefinition,
    spelling: &str,
) -> Option<&'a ExtractedMember> {
    definition
        .members
        .iter()
        .find(|member| member.spelling == spelling)
}

fn unique_member_by_spelling<'a>(
    definition: &'a ExtractedDefinition,
    spelling: &str,
) -> Option<&'a ExtractedMember> {
    let mut matches = definition
        .members
        .iter()
        .filter(|member| member.spelling == spelling);
    let first = matches.next()?;
    matches.next().is_none().then_some(first)
}

fn parse_bracket_parameters(
    tokens: &[String],
    types: &ExtractedTypes<'_>,
) -> Result<Vec<String>, String> {
    match tokens {
        [_] => Ok(Vec::new()),
        [_, open, entries @ .., close]
            if open == "[" && close == "]" && !entries.is_empty() && entries.len() % 2 == 1 =>
        {
            let mut names = Vec::new();
            for (index, token) in entries.iter().enumerate() {
                if index % 2 == 1 {
                    if token != "," {
                        return Err("invalid parameter separator".into());
                    }
                } else if types.identifier(token) && !names.contains(token) {
                    names.push(token.clone());
                } else {
                    return Err("invalid or repeated parameter".into());
                }
            }
            Ok(names)
        }
        _ => Err(format!("unsupported structure pattern {tokens:?}")),
    }
}

fn source_local_variable_symbol(module: &ModuleId, spelling: &str) -> SymbolId {
    SymbolId::new(
        module.clone(),
        LocalSymbolId::new(format!("step5c2/variable/{spelling}")),
        FullyQualifiedName::new(format!(
            "{}::step5c2::variable::{spelling}",
            module.path().as_str()
        )),
    )
}

fn one_structural_child_of_kind<'a>(
    ast: &'a SurfaceAst,
    node: &SurfaceNode,
    predicate: impl Fn(&SurfaceNodeKind) -> bool,
) -> Result<&'a SurfaceNode, String> {
    let children = structural_child_ids(ast, node)
        .into_iter()
        .filter_map(|id| ast.node(id))
        .filter(|child| predicate(&child.kind))
        .collect::<Vec<_>>();
    let [child] = children.as_slice() else {
        return Err("expected exactly one structural child".to_owned());
    };
    Ok(child)
}

fn nodes_of_kind(
    ast: &SurfaceAst,
    predicate: impl Fn(&SurfaceNodeKind) -> bool,
) -> Vec<&SurfaceNode> {
    ast.nodes()
        .iter()
        .filter(|node| predicate(&node.kind))
        .collect()
}

fn first_descendant<'a>(
    ast: &'a SurfaceAst,
    node: &'a SurfaceNode,
    predicate: impl Fn(&SurfaceNodeKind) -> bool + Copy,
) -> Option<&'a SurfaceNode> {
    if predicate(&node.kind) {
        return Some(node);
    }
    node.children
        .iter()
        .filter_map(|id| ast.node(*id))
        .find_map(|child| first_descendant(ast, child, predicate))
}

fn collect_descendants<'a>(
    ast: &'a SurfaceAst,
    node: &'a SurfaceNode,
    visitor: &mut impl FnMut(&'a SurfaceNode),
) {
    for child in node.children.iter().filter_map(|id| ast.node(*id)) {
        visitor(child);
        collect_descendants(ast, child, visitor);
    }
}

fn subtree_token_texts(ast: &SurfaceAst, node: &SurfaceNode) -> Vec<String> {
    let mut output = Vec::new();
    collect_subtree_tokens(ast, node, &mut output);
    output
}

fn collect_subtree_tokens(ast: &SurfaceAst, node: &SurfaceNode, output: &mut Vec<String>) {
    if let Some(text) = node.token_text() {
        output.push(text.to_owned());
        return;
    }
    for child in node.children.iter().filter_map(|id| ast.node(*id)) {
        collect_subtree_tokens(ast, child, output);
    }
}

fn is_identifier_spelling(spelling: &str) -> bool {
    let mut chars = spelling.chars();
    chars
        .next()
        .is_some_and(|first| first == '_' || first.is_ascii_alphabetic())
        && chars.all(|character| character == '_' || character.is_ascii_alphanumeric())
}

fn structural_child_ids(ast: &SurfaceAst, node: &SurfaceNode) -> Vec<SurfaceNodeId> {
    node.children
        .iter()
        .copied()
        .filter(|child| {
            ast.node(*child)
                .is_some_and(|child_node| !matches!(child_node.kind, SurfaceNodeKind::Token(_)))
        })
        .collect()
}

fn direct_token_texts(ast: &SurfaceAst, node: &SurfaceNode) -> Vec<String> {
    node.children
        .iter()
        .filter_map(|child| ast.node(*child))
        .filter_map(SurfaceNode::token_text)
        .map(str::to_owned)
        .collect()
}

fn qualified_symbol_spelling(ast: &SurfaceAst, node: &SurfaceNode) -> Result<String, ()> {
    if !matches!(node.kind, SurfaceNodeKind::QualifiedSymbol) || node.children.is_empty() {
        return Err(());
    }
    let mut segments = Vec::new();
    for child_id in &node.children {
        let child = ast.node(*child_id).ok_or(())?;
        if child.token_text() == Some(".") {
            continue;
        }
        if !matches!(child.kind, SurfaceNodeKind::PathSegment) || child.children.len() != 1 {
            return Err(());
        }
        let token = ast
            .node(child.children[0])
            .and_then(SurfaceNode::token_text)
            .ok_or(())?;
        segments.push(token.to_owned());
    }
    Ok(segments.join("."))
}

fn subtree_has_recovery(ast: &SurfaceAst, node: &SurfaceNode) -> bool {
    node.recovered
        || node
            .children
            .iter()
            .filter_map(|child| ast.node(*child))
            .any(|child| subtree_has_recovery(ast, child))
}
