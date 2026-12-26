use super::*;

#[test]
fn m_act_genuine_source_setup() {
    let text = "definition\n  let T be type;\n  let x be T;\n  let y be object;\n  struct ActualBox[T,x,y] where\n    field item -> set;\n  end;\nend;\ntheorem ActualUse: for a,b being set for sample being ActualBox[set,a,b qua object] holds sample = sample;\n";
    let frontend = super::super::formula_statement::step5c8_test_frontend(text);
    assert!(frontend.diagnostics.is_empty(), "{:?}", frontend.diagnostics);
    let ast = frontend.ast.unwrap();
    let config = step5c11_config();
    let plan = build_test_plan(&config).unwrap();
    let case = plan.cases.iter().find(|case| case.id.0 == "pass_type_elaboration_mode_dependent_of_params_001").unwrap();
    let collected = resolver_symbol_collection(&config.workspace_root, case, &ast);
    assert!(collected.detail_keys.is_empty(), "{:?}", collected.detail_keys);
    let arena = mizar_resolve::resolved_ast::SurfaceResolvedArena::lower(&ast, &collected.module).unwrap();
    mizar_resolve::symbols::validate_source_symbol_env(&arena, &collected.env).unwrap();
}

fn m_act_source_inputs(
    text: &str,
) -> (
    mizar_resolve::resolved_ast::SurfaceResolvedArena,
    mizar_checker::typed_ast::TypedArena,
    mizar_resolve::env::SymbolEnv,
) {
    let config = step5c11_config();
    let case = step5c11_plan()
        .cases
        .iter()
        .find(|case| case.id.0 == "pass_type_elaboration_actual_spine_001")
        .unwrap();
    let frontend = super::super::formula_statement::step5c8_test_frontend(text);
    assert!(frontend.diagnostics.is_empty(), "{:?}", frontend.diagnostics);
    super::super::source_registration_inputs(&config.workspace_root, case, frontend).unwrap()
}

const M_ACT_SOURCE: &str = "definition\n  let T be type;\n  let x be T;\n  let y be object;\n  struct ActualBox[T,x,y] where\n    field item -> set;\n  end;\nend;\ntheorem ActualUse: for a,b being set for sample being ActualBox[set,a,b qua object] holds sample = sample;\n";

#[test]
fn m_act_actual_spine_positive_and_source_replay() {
    use mizar_checker::binding_env::{BinderIdentity, BindingKind};
    use mizar_checker::type_checker::{check_source_actual_spine, NormalizedTypeArgument};
    use mizar_checker::typed_ast::{Polarity, TypeEntryActual};

    let (source, typed, symbols) = m_act_source_inputs(M_ACT_SOURCE);
    let before = (source.clone(), typed.clone(), symbols.clone());
    let (bindings, declarations, coercions, correspondence) =
        check_source_actual_spine(&source, &typed, &symbols).unwrap();
    assert_eq!(before, (source.clone(), typed.clone(), symbols.clone()));
    assert!(bindings.diagnostics().is_empty());
    assert!(declarations.diagnostics().is_empty());
    assert_eq!(correspondence.len(), 3);
    assert_eq!(declarations.declarations().len(), 3);
    assert!(declarations.declarations().iter().all(|(_, declaration)| {
        declaration.status == mizar_checker::type_checker::DeclarationStatus::Checked
            && declaration.deferred.is_empty()
    }));
    assert!(declarations
        .facts()
        .iter()
        .all(|(_, fact)| fact.status == mizar_checker::typed_ast::FactStatus::Assumed));
    assert!(declarations.normalized_types().iter().all(|(_, ty)| {
        ty.status == mizar_checker::type_checker::NormalizedTypeStatus::Known
    }));
    let quantified = bindings.bindings().iter().collect::<Vec<_>>();
    assert_eq!(quantified.len(), 3);
    for (index, spelling) in ["a", "b", "sample"].into_iter().enumerate() {
        let (id, binding) = quantified[index];
        assert_eq!(binding.spelling, spelling);
        assert_eq!(binding.kind, BindingKind::QuantifierBinder);
        let (scope, ordinal) = match &binding.identity {
            BinderIdentity::ResolverLocal { scope, ordinal, .. } => (scope.path(), *ordinal),
            identity => panic!("unexpected authenticated binder identity: {identity:?}"),
        };
        assert_eq!(
            scope,
            if index < 2 {
                &[1, 0][..]
            } else {
                &[1, 0, 0][..]
            }
        );
        assert_eq!(ordinal, binding.visible_after_ordinal);
        let declaration = declarations
            .declarations()
            .iter()
            .find(|(_, declaration)| declaration.binding == id)
            .unwrap()
            .1;
        let entry = declarations
            .type_entries()
            .get(declaration.type_entry.unwrap())
            .unwrap();
        assert_eq!(entry.owner, declaration.site);
        assert_eq!(entry.status, mizar_checker::typed_ast::TypeStatus::Known);
        let TypeEntryActual::Known(type_id) = entry.actual else {
            panic!("quantifier declaration lacks a checked normalized type");
        };
        let fact = declarations.facts().get(declaration.facts[0]).unwrap();
        assert_eq!(fact.subject, declaration.site);
        assert_eq!(fact.polarity, Polarity::Positive);
        assert!(matches!(fact.provenance, mizar_checker::typed_ast::FactProvenance::Assumed(_)));
        assert_eq!(fact.status, mizar_checker::typed_ast::FactStatus::Assumed);
        let mut expected_predicate = String::from("mizar-type:");
        for byte in declarations.normalized_types().semantic_key(type_id).unwrap() {
            use std::fmt::Write as _;
            write!(expected_predicate, "{byte:02x}").unwrap();
        }
        assert_eq!(fact.predicate.as_str(), expected_predicate);
    }
    let set_id = declarations
        .normalized_types()
        .iter()
        .find(|(_, ty)| ty.head == mizar_checker::type_checker::TypeHeadRef::BuiltinSet)
        .unwrap()
        .0;
    let object_id = declarations
        .normalized_types()
        .iter()
        .find(|(_, ty)| ty.head == mizar_checker::type_checker::TypeHeadRef::BuiltinObject)
        .unwrap()
        .0;
    let structure = declarations
        .normalized_types()
        .iter()
        .find(|(_, ty)| matches!(ty.head, mizar_checker::type_checker::TypeHeadRef::Structure(_)))
        .unwrap()
        .1;
    let expected_scope = mizar_resolve::names::LocalTermScope::new(vec![1, 0]);
    assert_eq!(
        structure.args,
        vec![
            NormalizedTypeArgument::Type(set_id),
            NormalizedTypeArgument::Value {
                module: source.module().clone(),
                scope: expected_scope.clone(),
                ordinal: 0,
                ty: set_id,
            },
            NormalizedTypeArgument::View {
                value: Box::new(NormalizedTypeArgument::Value {
                    module: source.module().clone(),
                    scope: expected_scope,
                    ordinal: 1,
                    ty: set_id,
                }),
                target: object_id,
            },
        ]
    );
    let constructor = symbols
        .symbols()
        .iter()
        .find(|entry| entry.kind() == mizar_resolve::env::SymbolKind::Structure)
        .unwrap()
        .symbol();
    let formal_roles =
        mizar_resolve::symbols::source_constructor_formals(&source, &symbols, constructor).unwrap();
    assert_eq!(formal_roles.len(), 3);
    assert_eq!(formal_roles[0].1, None);
    assert_eq!(formal_roles[1].1, Some(formal_roles[0].0));
    assert!(formal_roles[2].1.is_some());
    let actual_start = M_ACT_SOURCE.find("ActualBox[set,a,b qua object]").unwrap();
    let actual_nodes = [
        (
            mizar_syntax::SurfaceNodeKind::TypeExpression,
            actual_start + "ActualBox[".len(),
        ),
        (
            mizar_syntax::SurfaceNodeKind::TermExpression,
            actual_start + "ActualBox[set,".len(),
        ),
        (
            mizar_syntax::SurfaceNodeKind::TermExpression,
            actual_start + "ActualBox[set,a,".len(),
        ),
    ]
    .map(|(kind, start)| {
        source
            .arena()
            .iter()
            .find(|(_, node)| {
                node.kind() == &kind
                    && matches!(node.origin().anchor(), mizar_session::SourceAnchor::Range(range) if range.start == start)
            })
            .unwrap()
            .0
    });
    assert_eq!(
        correspondence.iter().map(|row| row.0).collect::<Vec<_>>(),
        formal_roles.iter().map(|row| row.0).collect::<Vec<_>>()
    );
    assert_eq!(
        correspondence.iter().map(|row| row.1).collect::<Vec<_>>(),
        actual_nodes
    );
    assert!(coercions.iter().any(|(_, entry)| {
        entry.kind == mizar_checker::typed_ast::CoercionKind::SourceQua
            && entry.status == mizar_checker::typed_ast::CoercionStatus::Candidate
    }));
    declarations
        .validate_source_actual_spine(
            &source,
            &typed,
            &symbols,
            &bindings,
            &coercions,
            &correspondence,
        )
        .unwrap();
    let (again_bindings, again_declarations, again_coercions, again_correspondence) =
        check_source_actual_spine(&source, &typed, &symbols).unwrap();
    assert_eq!(bindings, again_bindings);
    assert_eq!(declarations, again_declarations);
    assert_eq!(coercions, again_coercions);
    assert_eq!(correspondence, again_correspondence);
    let widened = M_ACT_SOURCE.replace("ActualBox[set,a,b qua object]", "ActualBox[object,a,b qua object]");
    let (source, typed, symbols) = m_act_source_inputs(&widened);
    let (_, widened_output, widened_coercions, _) = check_source_actual_spine(&source, &typed, &symbols).unwrap();
    let table = widened_output.normalized_types();
    let (_, application) = table.iter().find(|(_, ty)| matches!(ty.head, mizar_checker::type_checker::TypeHeadRef::Structure(_))).unwrap();
    let NormalizedTypeArgument::Type(formal_type) = application.args[0] else { panic!("missing type actual") };
    let NormalizedTypeArgument::Value { ty: actual_type, .. } = application.args[1] else { panic!("missing value actual") };
    assert_eq!(table.get(formal_type).unwrap().head, mizar_checker::type_checker::TypeHeadRef::BuiltinObject);
    assert_eq!(table.get(actual_type).unwrap().head, mizar_checker::type_checker::TypeHeadRef::BuiltinSet);
    assert_eq!(widened_coercions.len(), 1);

}

#[test]
fn m_act_mixed_actuals_retain_quantifier_type_spellings() {
    use mizar_checker::type_checker::{
        NormalizedTypeArgument as Arg, TypeHeadRef, check_source_actual_spine,
    };
    use mizar_checker::typed_ast::{CoercionStatus, FactStatus};

    let text = M_ACT_SOURCE
        .replace("for a,b being set", "for a being object for b being set")
        .replace("ActualBox[set,a,b", "ActualBox[object,a,b");
    let (source, typed, symbols) = m_act_source_inputs(&text);
    let (_, output, coercions, _) = check_source_actual_spine(&source, &typed, &symbols).unwrap();
    let table = output.normalized_types();
    let (_, application) = table
        .iter()
        .find(|(_, ty)| matches!(ty.head, TypeHeadRef::Structure(_)))
        .unwrap();
    let [
        Arg::Type(object),
        Arg::Value { ty, .. },
        Arg::View { value, target },
    ] = application.args.as_slice()
    else {
        panic!("expected ordered type, value and view");
    };
    let Arg::Value { ty: set, .. } = value.as_ref() else {
        panic!("expected a bound view subject");
    };
    assert_eq!(ty, object);
    assert_eq!(target, object);
    assert_eq!(coercions.len(), 1);
    let (_, view) = coercions.iter().next().unwrap();
    assert_eq!((view.from, view.to), (Some(*set), *object));
    assert_eq!(view.status, CoercionStatus::Candidate);
    assert_eq!(output.facts().len(), 3);
    assert!(
        output
            .facts()
            .iter()
            .all(|(_, f)| f.status == FactStatus::Assumed)
    );

    for (id, head, spelling) in [
        (*object, TypeHeadRef::BuiltinObject, "object"),
        (*set, TypeHeadRef::BuiltinSet, "set"),
    ] {
        let row = table.get(id).unwrap();
        assert_eq!(row.head, head);
        let start = text.find(&format!("being {spelling}")).unwrap() + "being ".len();
        let range = row.source.range;
        assert_eq!(range.source_id, source.source_id());
        assert_eq!((range.start, range.end), (start, start + spelling.len()));
        assert_eq!(row.source.spelling, &text[range.start..range.end]);
    }

    let (source, typed, symbols) =
        m_act_source_inputs(&text.replace("b qua object", "a qua object"));
    assert!(check_source_actual_spine(&source, &typed, &symbols).is_err());
}

#[test]
fn m_act_rejects_incomplete_and_wrong_role_actual_spines() {
    use mizar_checker::type_checker::check_source_actual_spine;

    for source_text in [
        M_ACT_SOURCE.replace("ActualBox[set,a,b qua object]", "ActualBox[set,a]"),
        M_ACT_SOURCE.replace(
            "ActualBox[set,a,b qua object]",
            "ActualBox[set,a,b qua object,set]",
        ),
        M_ACT_SOURCE.replace("ActualBox[set,a,b qua object]", "ActualBox[a,set,b qua object]"),
        M_ACT_SOURCE.replace("for a,b being set", "for a being object for b being set"),
        M_ACT_SOURCE.replace("ActualBox[set,a,b qua object]", "ActualBox[ActualBox,a,b qua object]"),
        M_ACT_SOURCE.replace("field item -> set", "field item -> object"),
        M_ACT_SOURCE.replace("let x be T", "let x be object"),
    ] {
        let (source, typed, symbols) = m_act_source_inputs(&source_text);
        assert!(check_source_actual_spine(&source, &typed, &symbols).is_err());
    }
}

#[test]
fn m_act_rejects_reverse_and_unsupported_qua_views() {
    use mizar_checker::type_checker::check_source_actual_spine;

    let reverse_view = M_ACT_SOURCE
        .replace("for a,b being set", "for a being set for b being object")
        .replace("b qua object", "b qua set");
    let unsupported_same_type_view = M_ACT_SOURCE.replace("b qua object", "b qua set");
    for source_text in [reverse_view, unsupported_same_type_view] {
        let (source, typed, symbols) = m_act_source_inputs(&source_text);
        assert!(check_source_actual_spine(&source, &typed, &symbols).is_err());
    }
}

#[test]
fn m_act_renaming_preserves_complete_semantic_spine_key() {
    use mizar_checker::type_checker::check_source_actual_spine;

    let renamed = M_ACT_SOURCE
        .replace("for a,b being set", "for alpha,beta being set")
        .replace("ActualBox[set,a,b qua object]", "ActualBox[set,alpha,beta qua object]");
    let (source, typed, symbols) = m_act_source_inputs(M_ACT_SOURCE);
    let (_, original, _, _) = check_source_actual_spine(&source, &typed, &symbols).unwrap();
    let (renamed_source, renamed_typed, renamed_symbols) = m_act_source_inputs(&renamed);
    let (_, renamed_output, _, _) =
        check_source_actual_spine(&renamed_source, &renamed_typed, &renamed_symbols).unwrap();
    let mut original_keys = original
        .normalized_types()
        .iter()
        .filter(|(_, ty)| matches!(ty.head, mizar_checker::type_checker::TypeHeadRef::Structure(_)))
        .map(|(id, _)| original.normalized_types().semantic_key(id).unwrap())
        .collect::<Vec<_>>();
    let mut renamed_keys = renamed_output
        .normalized_types()
        .iter()
        .filter(|(_, ty)| matches!(ty.head, mizar_checker::type_checker::TypeHeadRef::Structure(_)))
        .map(|(id, _)| renamed_output.normalized_types().semantic_key(id).unwrap())
        .collect::<Vec<_>>();
    original_keys.sort();
    renamed_keys.sort();
    assert_eq!(original_keys, renamed_keys);
    let shadowed = M_ACT_SOURCE.replace(
        "for a,b being set for sample being",
        "for a,b being set for a being set for sample being",
    );
    let (shadowed_source, shadowed_typed, shadowed_symbols) = m_act_source_inputs(&shadowed);
    let (_, shadowed_output, _, _) =
        check_source_actual_spine(&shadowed_source, &shadowed_typed, &shadowed_symbols).unwrap();
    let shadowed_type = shadowed_output
        .normalized_types()
        .iter()
        .find(|(_, ty)| matches!(ty.head, mizar_checker::type_checker::TypeHeadRef::Structure(_)))
        .unwrap()
        .1;
    assert!(matches!(
        shadowed_type.args.get(1),
        Some(mizar_checker::type_checker::NormalizedTypeArgument::Value { scope, ordinal: 0, .. })
            if scope.path() == [1, 0, 0]
    ));
    let shadowed_key = shadowed_output
        .normalized_types()
        .semantic_key(shadowed_type.id)
        .unwrap();
    assert_ne!(original_keys[0], shadowed_key);
    let swapped_actuals = M_ACT_SOURCE.replace(
        "ActualBox[set,a,b qua object]",
        "ActualBox[set,b,a qua object]",
    );
    let (swapped_source, swapped_typed, swapped_symbols) = m_act_source_inputs(&swapped_actuals);
    let (_, swapped_output, _, _) =
        check_source_actual_spine(&swapped_source, &swapped_typed, &swapped_symbols).unwrap();
    let mut swapped_keys = swapped_output
        .normalized_types()
        .iter()
        .filter(|(_, ty)| matches!(ty.head, mizar_checker::type_checker::TypeHeadRef::Structure(_)))
        .map(|(id, _)| swapped_output.normalized_types().semantic_key(id).unwrap())
        .collect::<Vec<_>>();
    swapped_keys.sort();
    assert_ne!(original_keys, swapped_keys);

    let config = step5c11_config();
    let other_case = step5c11_plan()
        .cases
        .iter()
        .find(|case| case.id.0 == "pass_type_elaboration_mode_dependent_of_params_001")
        .unwrap();
    let frontend = super::super::formula_statement::step5c8_test_frontend(M_ACT_SOURCE);
    assert!(frontend.diagnostics.is_empty(), "{:?}", frontend.diagnostics);
    let (other_source, other_typed, other_symbols) = super::super::source_registration_inputs(
        &config.workspace_root,
        other_case,
        frontend,
    )
    .unwrap();
    let (_, other_output, _, _) =
        check_source_actual_spine(&other_source, &other_typed, &other_symbols).unwrap();
    let mut other_keys = other_output
        .normalized_types()
        .iter()
        .filter(|(_, ty)| matches!(ty.head, mizar_checker::type_checker::TypeHeadRef::Structure(_)))
        .map(|(id, _)| other_output.normalized_types().semantic_key(id).unwrap())
        .collect::<Vec<_>>();
    other_keys.sort();
    assert_ne!(original_keys, other_keys);
}

#[test]
fn m_act_semantic_key_lookup_requires_exact_complete_bytes() {
    use mizar_checker::type_checker::check_source_actual_spine;

    let (source, typed, symbols) = m_act_source_inputs(M_ACT_SOURCE);
    let (_, output, _, _) = check_source_actual_spine(&source, &typed, &symbols).unwrap();
    let table = output.normalized_types();
    let (id, _) = table
        .iter()
        .find(|(_, ty)| matches!(ty.head, mizar_checker::type_checker::TypeHeadRef::Structure(_)))
        .unwrap();
    let key = table.semantic_key(id).unwrap();
    let (_, structure) = table.iter().find(|(candidate, _)| *candidate == id).unwrap();
    let mizar_checker::type_checker::TypeHeadRef::Structure(symbol) = &structure.head else {
        unreachable!();
    };
    assert_eq!(
        symbol,
        symbols
            .symbols()
            .iter()
            .find(|entry| entry.kind() == mizar_resolve::env::SymbolKind::Structure)
            .unwrap()
            .symbol()
    );
    let mut expected = b"MIZAR-TYPE\x01".to_vec();
    let write_len = |target: &mut Vec<u8>, value: usize| {
        target.extend(u64::try_from(value).unwrap().to_be_bytes());
    };
    let write_string = |target: &mut Vec<u8>, value: &str| {
        write_len(target, value.len());
        target.extend(value.as_bytes());
    };
    let write_module = |target: &mut Vec<u8>, module: &mizar_resolve::resolved_ast::ModuleId| {
        target.push(0x30);
        write_string(target, module.package().as_str());
        write_string(target, module.path().as_str());
    };
    let write_builtin_type = |target: &mut Vec<u8>, selector: &str| {
        target.push(0x10);
        target.push(if selector == "object" { 0x01 } else { 0x02 });
        let builtin = mizar_resolve::resolved_ast::BuiltinId::language_core(selector).unwrap();
        write_string(target, builtin.as_str());
        write_len(target, 0);
        target.extend([0x40, 0, 0, 0, 0, 0, 0, 0, 0]);
        target.extend([0x41, 0, 0, 0, 0, 0, 0, 0, 0]);
    };
    expected.extend([0x10, 0x04, 0x31]);
    write_module(&mut expected, symbol.module());
    write_string(&mut expected, symbol.local().as_str());
    write_string(&mut expected, symbol.fqn().as_str());
    let argument_count_offset = expected.len();
    write_len(&mut expected, 3);
    let type_role_offset = expected.len();
    expected.push(0x20);
    write_builtin_type(&mut expected, "set");
    let value_start = expected.len();
    let mut scope_component_offset = 0;
    let mut value_ordinal_offset = 0;
    let mut view_role_offset = 0;
    for ordinal in [0, 1] {
        if ordinal == 1 {
            view_role_offset = expected.len();
        }
        expected.push(if ordinal == 0 { 0x21 } else { 0x22 });
        if ordinal == 1 {
            expected.push(0x21);
        }
        write_module(&mut expected, source.module());
        write_len(&mut expected, 2);
        if ordinal == 0 {
            scope_component_offset = expected.len();
        }
        expected.extend(1_u32.to_be_bytes());
        expected.extend(0_u32.to_be_bytes());
        if ordinal == 0 {
            value_ordinal_offset = expected.len();
        }
        write_len(&mut expected, ordinal);
        write_builtin_type(&mut expected, "set");
        if ordinal == 1 {
            write_builtin_type(&mut expected, "object");
        }
    }
    let view_end = expected.len();
    expected.extend([0x40, 0, 0, 0, 0, 0, 0, 0, 0]);
    expected.extend([0x41, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(key, expected);
    assert_eq!(table.resolve_semantic_key(&key), Some(id));
    for malformed in [
        key[..key.len() - 1].to_vec(),
        [key.as_slice(), &[0]].concat(),
        {
            let mut changed = key.clone();
            changed[argument_count_offset + 7] = 2;
            changed
        },
        {
            let mut changed = key.clone();
            changed[type_role_offset] = 0x21;
            changed
        },
        {
            let mut changed = key.clone();
            changed[view_role_offset] = 0x20;
            changed
        },
        {
            let mut changed = key.clone();
            changed[scope_component_offset + 3] = 2;
            changed
        },
        {
            let mut changed = key.clone();
            changed[value_ordinal_offset + 7] = 2;
            changed
        },
        {
            let mut reordered = Vec::with_capacity(key.len());
            reordered.extend_from_slice(&key[..value_start]);
            reordered.extend_from_slice(&key[view_role_offset..view_end]);
            reordered.extend_from_slice(&key[value_start..view_role_offset]);
            reordered.extend_from_slice(&key[view_end..]);
            reordered
        },
    ] {
        assert_eq!(table.resolve_semantic_key(&malformed), None);
    }
}

#[test]
fn m_act_selected_correspondence_is_independent_and_authenticated() {
    use mizar_checker::type_checker::check_source_actual_spine;
    use mizar_session::SessionIdAllocator;

    let (source, typed, symbols) = m_act_source_inputs(M_ACT_SOURCE);
    let (bindings, output, coercions, correspondence) =
        check_source_actual_spine(&source, &typed, &symbols).unwrap();
    let mut swapped = correspondence.clone();
    swapped.swap(0, 2);
    assert!(output
        .validate_source_actual_spine(&source, &typed, &symbols, &bindings, &coercions, &swapped)
        .is_err());
    let renamed = M_ACT_SOURCE.replace("for a,b being set", "for alpha,beta being set").replace(
        "ActualBox[set,a,b qua object]",
        "ActualBox[set,alpha,beta qua object]",
    );
    let (foreign_source, foreign_typed, foreign_symbols) = m_act_source_inputs(&renamed);
    assert!(output
        .validate_source_actual_spine(
            &foreign_source,
            &foreign_typed,
            &foreign_symbols,
            &bindings,
            &coercions,
            &correspondence,
        )
        .is_err());

    let config = step5c11_config();
    let case = step5c11_plan()
        .cases
        .iter()
        .find(|case| case.id.0 == "pass_type_elaboration_actual_spine_001")
        .unwrap();
    use mizar_frontend::{orchestration::Frontend, source::{FrontendSourceLoader, SourceUnitRequest}};
    use mizar_session::{DiskSourceLoader, Edition, InMemorySessionIdAllocator, ModulePath, PackageId, SourceInput, SourceOriginInput};
    let temporary = std::process::Command::new("mktemp").arg("-d").output().unwrap();
    assert!(temporary.status.success());
    let root = std::path::PathBuf::from(String::from_utf8(temporary.stdout).unwrap().trim());
    std::fs::create_dir(root.join("src")).unwrap();
    let path = root.join("src/fresh.miz");
    std::fs::write(&path, M_ACT_SOURCE).unwrap();
    let allocator = InMemorySessionIdAllocator::new();
    // Allocate before parsing so every original range and symbol carries the fresh ID.
    allocator.next_source_id(super::super::shared::snapshot_id(5800)).unwrap();
    let parsed = Frontend::new(
        FrontendSourceLoader::new(DiskSourceLoader::new(&root)),
        super::super::ParseOnlyImportProvider,
        mizar_frontend::parsing::MizarParserSeam,
    ).run(SourceUnitRequest {
        snapshot: super::super::shared::snapshot_id(5800),
        input: SourceInput {
            package_id: PackageId::new("formula-mutation"),
            module_path: ModulePath::new("formula_mutation"),
            normalized_path: mizar_session::normalize_path(&root, &path).unwrap(),
            edition: Edition::new("2026"),
            origin: SourceOriginInput::Disk { path: path.clone() },
        },
    }, &allocator).unwrap();
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    let reloaded = super::super::FrontendRun {
        source_text: M_ACT_SOURCE.into(), ast: parsed.ast, ast_snapshot: None,
        diagnostics: parsed.diagnostics, bound_source: None,
    };
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(root.join("src")).unwrap();
    std::fs::remove_dir(root).unwrap();
    let (fresh_source, fresh_typed, fresh_symbols) = super::super::source_registration_inputs(
        &config.workspace_root,
        case,
        reloaded,
    )
    .unwrap();
    assert_ne!(fresh_source.source_id(), source.source_id());
    let (_, fresh_output, _, _) =
        check_source_actual_spine(&fresh_source, &fresh_typed, &fresh_symbols).unwrap();
    let original_key = output
        .normalized_types()
        .iter()
        .find(|(_, ty)| matches!(ty.head, mizar_checker::type_checker::TypeHeadRef::Structure(_)))
        .map(|(id, _)| output.normalized_types().semantic_key(id).unwrap())
        .unwrap();
    assert!(fresh_output
        .normalized_types()
        .resolve_semantic_key(&original_key)
        .is_some());
    assert!(output
        .validate_source_actual_spine(
            &fresh_source,
            &fresh_typed,
            &fresh_symbols,
            &bindings,
            &coercions,
            &correspondence,
        )
        .is_err());
}

#[test]
fn m_act_rejects_recovered_actual_source_evidence() {
    use mizar_checker::type_checker::check_source_actual_spine;
    use mizar_checker::typed_ast::{NodeRecoveryState, TypedArena};

    let (source, typed, symbols) = m_act_source_inputs(M_ACT_SOURCE);
    let mut nodes = typed.iter().map(|(_, node)| node.clone()).collect::<Vec<_>>();
    let actual = M_ACT_SOURCE.find("ActualBox[set,a,b qua object]").unwrap() + "ActualBox[set,".len();
    let index = typed
        .iter()
        .find(|(_, node)| {
            node.kind.as_str() == "TermReference"
                && matches!(node.anchor, mizar_session::SourceAnchor::Range(range) if range.start == actual)
        })
        .unwrap()
        .0
        .index();
    nodes[index].recovery = NodeRecoveryState::Recovered;
    let recovered = TypedArena::try_new(typed.root(), nodes).unwrap();
    assert!(check_source_actual_spine(&source, &recovered, &symbols).is_err());
}

#[test]
fn step5c4_dependent_mode_preserves_actual_parameter_bindings_and_checked_types() {
    use mizar_checker::binding_env::{
        BinderIdentity, BindingKind, BindingLookupResult, BindingLookupSite, BindingTypeSite,
    };
    use mizar_checker::type_checker::{
        DeclarationStatus, FormulaKind, FormulaStatus, NormalizedTypeStatus, TermReference,
        TermStatus, TypeHeadRef, check_source_dependent_mode_types,
    };
    use mizar_checker::typed_ast::{FactProvenance, FactStatus, TypeEntryActual};
    let config = step5c11_config();
    let plan = build_test_plan(&config).unwrap();
    let case = plan
        .cases
        .iter()
        .find(|case| case.id.0 == "pass_type_elaboration_mode_dependent_of_params_001")
        .unwrap();
    let exact = std::fs::read_to_string(&case.source_path).unwrap();
    let renamed = exact
        .replace("let X be set", "let Formal be set")
        .replace("of X is", "of Formal is")
        .replace(
            "for A for m being MemberKind of A holds m = m",
            "for Header being set for q being MemberKind of Header holds q = q",
        )
        .replace("let A;", "let Local be set;")
        .replace("let m be MemberKind of A", "let n be MemberKind of Local")
        .replace("thus m = m", "thus n = n");
    for (text, names, nonreflexive) in [
        (exact.clone(), ["X", "A", "A", "m", "A", "m"], false),
        (renamed, ["Formal", "A", "Header", "q", "Local", "n"], false),
        (
            exact.replace("m = m", "m = A"),
            ["X", "A", "A", "m", "A", "m"],
            true,
        ),
    ] {
        let inputs = || {
            super::super::source_registration_inputs(
                &config.workspace_root,
                case,
                super::super::formula_statement::step5c8_test_frontend(&text),
            )
            .unwrap()
        };
        let (source, typed, symbols) = inputs();
        let output = check_source_dependent_mode_types(&source, &typed, &symbols).unwrap();
        let (replay_source, replay_typed, replay_symbols) = inputs();
        assert_eq!(
            output,
            check_source_dependent_mode_types(&replay_source, &replay_typed, &replay_symbols)
                .unwrap()
        );
        let (bindings, declarations, inferred) = output;
        assert_eq!(bindings.source_id(), source.source_id());
        assert_eq!(bindings.module_id(), source.module());
        assert!(
            bindings.diagnostics().is_empty()
                && declarations.diagnostics().is_empty()
                && inferred.diagnostics().is_empty()
        );
        assert_eq!(bindings.bindings().len(), 6);
        assert_eq!(declarations.declarations().len(), 6);
        assert_eq!(inferred.terms().len(), 6);
        assert_eq!(inferred.formulas().len(), 2);
        assert!(inferred.candidate_sets().is_empty() && inferred.facts().is_empty());
        assert!(declarations.facts().iter().all(|(_, fact)| matches!(
            fact.status,
            FactStatus::Known | FactStatus::Assumed
        ) && matches!(
            fact.provenance,
            FactProvenance::Declared(_) | FactProvenance::Assumed(_)
        )));
        let proof_start = text.find("proof").unwrap();
        let starts = [
            text.find(&format!("let {} be", names[0])).unwrap() + 4,
            text.find(&format!("reserve {} for", names[1])).unwrap() + 8,
            text.find(&format!("for {} ", names[2])).unwrap() + 4,
            text.find(&format!("for {} being", names[3])).unwrap() + 4,
            proof_start
                + text[proof_start..]
                    .find(&format!("let {}", names[4]))
                    .unwrap()
                + 4,
            proof_start
                + text[proof_start..]
                    .find(&format!("let {} be", names[5]))
                    .unwrap()
                + 4,
        ];
        let expected_kinds = [
            BindingKind::DefinitionParameter,
            BindingKind::ReservedVariable,
            BindingKind::QuantifierBinder,
            BindingKind::QuantifierBinder,
            BindingKind::LetBinding,
            BindingKind::LetBinding,
        ];
        let actual = starts.map(|start| {
            bindings
                .bindings()
                .iter()
                .find(|(_, binding)| binding.declaration_range.start == start)
                .unwrap()
                .1
        });
        assert_eq!(
            actual
                .iter()
                .map(|binding| binding.id)
                .collect::<BTreeSet<_>>()
                .len(),
            6
        );
        for (index, binding) in actual.iter().enumerate() {
            assert_eq!(binding.spelling, names[index]);
            assert_eq!(binding.kind, expected_kinds[index]);
            assert_eq!(
                binding.declaration_range.end,
                starts[index] + names[index].len()
            );
            assert!(!matches!(
                binding.identity,
                BinderIdentity::Generated { .. }
            ));
            let declaration = declarations
                .declarations()
                .iter()
                .find(|(_, declaration)| declaration.binding == binding.id)
                .unwrap()
                .1;
            assert_eq!(declaration.status, DeclarationStatus::Checked);
            assert!(declaration.deferred.is_empty());
            assert_eq!(declaration.context, binding.owner_context);
            let TypeEntryActual::Known(ty) = declarations
                .type_entries()
                .get(declaration.type_entry.unwrap())
                .unwrap()
                .actual
            else {
                panic!("known declaration type")
            };
            let ty = declarations.normalized_types().get(ty).unwrap();
            assert_eq!(ty.head, TypeHeadRef::BuiltinSet);
            assert_eq!(ty.status, NormalizedTypeStatus::Known);
            assert!(
                ty.args.is_empty()
                    && ty.attributes.positive().is_empty()
                    && ty.attributes.negative().is_empty()
            );
        }
        assert_ne!(actual[0].owner_context, actual[2].owner_context);
        assert_ne!(actual[2].owner_context, actual[4].owner_context);
        let mut argument_sites = Vec::new();
        for (use_index, (argument_binding, member_binding)) in
            [(actual[2], actual[3]), (actual[4], actual[5])]
                .into_iter()
                .enumerate()
        {
            let spelling = format!("MemberKind of {}", argument_binding.spelling);
            let application_start = if use_index == 0 {
                text.find(&spelling).unwrap()
            } else {
                proof_start + text[proof_start..].find(&spelling).unwrap()
            };
            let argument_start = application_start + "MemberKind of ".len();
            let argument = inferred.terms().iter().find(|(_, term)| matches!(typed.node(term.site.node()).unwrap().anchor, SourceAnchor::Range(range) if range.start == argument_start && range.end == argument_start + argument_binding.spelling.len())).unwrap().1;
            argument_sites.push(argument.site.clone());
            assert_eq!(
                argument.reference,
                Some(TermReference::Binding(argument_binding.id))
            );
            assert_eq!(argument.status, TermStatus::Inferred);
            assert!(argument.deferred.is_empty() && argument.candidate_set.is_none());
            assert_ne!(
                argument.reference,
                Some(TermReference::Binding(actual[0].id))
            );
            assert_ne!(
                argument.reference,
                Some(TermReference::Binding(actual[1].id))
            );
            let context = bindings.contexts().get(argument.context).unwrap();
            assert!(context.visible_bindings.contains(&argument_binding.id));
            assert!(!context.visible_bindings.contains(&actual[0].id));
            assert_eq!(
                bindings
                    .lookup(&BindingLookupSite::new(
                        &argument_binding.spelling,
                        argument.context,
                        context.lexical_scope.clone(),
                        argument_start
                    ))
                    .unwrap(),
                BindingLookupResult::Local(argument_binding.id)
            );
            let TypeEntryActual::Known(actual_type) = inferred
                .type_entries()
                .get(argument.type_entry)
                .unwrap()
                .actual
            else {
                panic!("known actual argument")
            };
            assert_eq!(
                inferred.normalized_types().get(actual_type).unwrap().head,
                TypeHeadRef::BuiltinSet
            );
            assert_eq!(
                inferred
                    .normalized_types()
                    .get(argument.expected_type.unwrap())
                    .unwrap()
                    .head,
                TypeHeadRef::BuiltinSet
            );
            let declaration = declarations
                .declarations()
                .iter()
                .find(|(_, declaration)| declaration.binding == member_binding.id)
                .unwrap()
                .1;
            let application_range = SourceRange {
                source_id: source.source_id(),
                start: application_start,
                end: application_start + spelling.len(),
            };
            assert_eq!(
                typed
                    .node(declaration.type_site.as_ref().unwrap().node())
                    .unwrap()
                    .anchor,
                SourceAnchor::Range(application_range)
            );
            assert_eq!(
                member_binding.type_site,
                BindingTypeSite::Source(application_range)
            );
        }
        assert_ne!(argument_sites[0], argument_sites[1]);
        for (_, formula) in inferred.formulas().iter() {
            assert_eq!(formula.kind, FormulaKind::Equality);
            assert_eq!(formula.status, FormulaStatus::Checked);
            assert!(formula.deferred.is_empty() && formula.facts.is_empty());
            let expected = if formula.source_range.start < proof_start {
                [
                    actual[3].id,
                    if nonreflexive {
                        actual[2].id
                    } else {
                        actual[3].id
                    },
                ]
            } else {
                [
                    actual[5].id,
                    if nonreflexive {
                        actual[4].id
                    } else {
                        actual[5].id
                    },
                ]
            };
            assert_eq!(formula.terms.len(), 2);
            for (site, binding) in formula.terms.iter().zip(expected) {
                let term = inferred
                    .terms()
                    .iter()
                    .find(|(_, term)| term.site == *site)
                    .unwrap()
                    .1;
                assert_eq!(term.reference, Some(TermReference::Binding(binding)));
                assert_eq!(term.status, TermStatus::Inferred);
            }
        }
    }
}

#[test]
fn step5c4_dependent_mode_rejects_each_bad_argument_and_corrupt_source_association() {
    use mizar_checker::type_checker::check_source_dependent_mode_types;
    use mizar_checker::typed_ast::{NodeRecoveryState, TypedArena, TypingState};
    use mizar_resolve::resolved_ast::SurfaceResolvedArena;
    use mizar_syntax::ast::{SurfaceAstBuilder, SurfaceNodeKind};
    let config = step5c11_config();
    let plan = build_test_plan(&config).unwrap();
    let case = plan
        .cases
        .iter()
        .find(|case| case.id.0 == "pass_type_elaboration_mode_dependent_of_params_001")
        .unwrap();
    let text = std::fs::read_to_string(&case.source_path).unwrap();
    let check = |text: &str| {
        let frontend = super::super::formula_statement::step5c8_test_frontend(text);
        assert!(
            frontend.diagnostics.is_empty(),
            "semantic control must parse cleanly: {text}: {:?}",
            frontend.diagnostics
        );
        let (source, typed, symbols) =
            super::super::source_registration_inputs(&config.workspace_root, case, frontend)
                .unwrap_or_else(|error| {
                    panic!("semantic control must reach checker: {text}: {error}")
                });
        check_source_dependent_mode_types(&source, &typed, &symbols)
    };
    assert!(check(&text).is_ok());
    let uses = text
        .match_indices("MemberKind of A")
        .map(|(start, _)| start)
        .collect::<Vec<_>>();
    assert_eq!(uses.len(), 2);
    for start in &uses {
        for replacement in [
            "MemberKind of X",
            "MemberKind of Missing",
            "MemberKind of A, A",
            "MemberKind",
            "set",
        ] {
            let mut changed = text.clone();
            changed.replace_range(*start..*start + "MemberKind of A".len(), replacement);
            assert!(check(&changed).is_err(), "{changed}");
        }
    }
    for start in &uses {
        for replacement in ["MemberKind of", "MissingMode of A"] {
            let mut malformed = text.clone();
            malformed.replace_range(*start..*start + "MemberKind of A".len(), replacement);
            let frontend = super::super::formula_statement::step5c8_test_frontend(&malformed);
            assert!(!frontend.diagnostics.is_empty(), "{malformed}");
            assert!(
                super::super::source_registration_inputs(&config.workspace_root, case, frontend).is_err()
            );
        }
    }
    for (from, to) in [
        ("for A for m", "for A being object for m"),
        ("let A;", "let A be object;"),
        ("reserve A for set", "reserve A for object"),
    ] {
        let changed = text.replace(from, to);
        assert!(check(&changed).is_err(), "{changed}");
    }
    for (from, to) in [
        ("let X be set", "let X be object"),
        ("of X is set", "of A is set"),
        ("of X is set", "of X is object"),
    ] {
        let changed = text.replace(from, to);
        assert_ne!(changed, text);
        assert!(check(&changed).is_err(), "{changed}");
    }
    for replacement in ["of X is non empty set", "of X is MissingMode"] {
        let malformed = text.replace("of X is set", replacement);
        let frontend = super::super::formula_statement::step5c8_test_frontend(&malformed);
        assert!(!frontend.diagnostics.is_empty(), "{malformed}");
        assert!(super::super::source_registration_inputs(&config.workspace_root, case, frontend).is_err());
    }
    let (definition, rest) = text.split_once("\n\nreserve").unwrap();
    let forward =
        super::super::formula_statement::step5c8_test_frontend(&format!("reserve{rest}\n{definition}"));
    assert!(!forward.diagnostics.is_empty());
    assert!(super::super::source_registration_inputs(&config.workspace_root, case, forward).is_err());
    let frontend = super::super::formula_statement::step5c8_test_frontend(&text);
    let ast = frontend.ast.clone().unwrap();
    for start in &uses {
        let mut builder = SurfaceAstBuilder::new(ast.source_id);
        let mut rebuilt = Vec::new();
        let mut changed_tokens = 0;
        for node in ast.nodes() {
            let children = node.children.iter().map(|id| rebuilt[id.index()]).collect();
            let id = match &node.kind {
                SurfaceNodeKind::Token(token) => {
                    let spelling = if node.range.start == *start {
                        assert_eq!(token.text.as_ref(), "MemberKind");
                        assert_eq!(node.range.end - node.range.start, "OtherKindX".len());
                        changed_tokens += 1;
                        "OtherKindX".into()
                    } else {
                        token.text.clone()
                    };
                    builder.add_token(token.kind, spelling, node.range)
                }
                kind => builder.add_node(kind.clone(), node.range, children),
            };
            rebuilt.push(id);
        }
        assert_eq!(changed_tokens, 1);
        let mut changed_frontend = super::super::formula_statement::step5c8_test_frontend(&text);
        assert!(changed_frontend.diagnostics.is_empty());
        changed_frontend.ast =
            Some(builder.finish(Some(rebuilt[ast.root().unwrap().index()]), None));
        let (changed_source, changed_typed, changed_symbols) =
            super::super::source_registration_inputs(&config.workspace_root, case, changed_frontend)
                .unwrap();
        mizar_resolve::symbols::validate_source_symbol_env(&changed_source, &changed_symbols)
            .unwrap();
        assert!(
            check_source_dependent_mode_types(&changed_source, &changed_typed, &changed_symbols)
                .is_err()
        );
    }
    let (source, typed, symbols) =
        super::super::source_registration_inputs(&config.workspace_root, case, frontend).unwrap();
    let argument_nodes = uses.iter().map(|start| typed.iter().find(|(_, node)| node.kind.as_str() == "TermReference" && matches!(node.anchor, SourceAnchor::Range(range) if range.start == start + "MemberKind of ".len())).unwrap().0).collect::<Vec<_>>();
    let raw = typed
        .iter()
        .map(|(_, node)| node.clone())
        .collect::<Vec<_>>();
    for mutation in 0..7 {
        let mut nodes = raw.clone();
        let first = argument_nodes[0].index();
        let second = argument_nodes[1].index();
        match mutation {
            0 => nodes[first].resolved_node = nodes[second].resolved_node,
            1 => nodes[second].anchor = nodes[first].anchor.clone(),
            2 => nodes[first].kind = "TypeExpression".into(),
            3 => nodes[second].recovery = NodeRecoveryState::Recovered,
            4 => nodes[first].typing = TypingState::Successful,
            5 => nodes[first].children.clear(),
            6 => nodes[second].children = nodes[first].children.clone(),
            _ => unreachable!(),
        }
        assert_ne!(nodes, raw);
        let changed = TypedArena::try_new(typed.root(), nodes).unwrap();
        assert!(
            check_source_dependent_mode_types(&source, &changed, &symbols).is_err(),
            "typed mutation {mutation}"
        );
    }
    let foreign_module =
        ResolverModuleId::new(PackageId::new("foreign"), ModulePath::new("dependent"));
    let foreign = SurfaceResolvedArena::lower(&ast, &foreign_module).unwrap();
    assert!(check_source_dependent_mode_types(&foreign, &typed, &symbols).is_err());
    let mut foreign_ast = ast.clone();
    let ids = InMemorySessionIdAllocator::new();
    ids.next_source_id(snapshot_id(0)).unwrap();
    foreign_ast.source_id = ids.next_source_id(snapshot_id(0)).unwrap();
    let foreign_source = SurfaceResolvedArena::lower(&foreign_ast, symbols.module_id()).unwrap();
    assert!(check_source_dependent_mode_types(&foreign_source, &typed, &symbols).is_err());
    let stale =
        super::super::formula_statement::step5c8_test_frontend(&text.replace("MemberKind", "OtherKind"))
            .ast
            .unwrap();
    let wrong = super::super::resolver_symbol_collection(&config.workspace_root, case, &stale);
    assert!(check_source_dependent_mode_types(&source, &typed, &wrong.env).is_err());
    let mut indexes = super::super::import_fixtures::clone_symbol_env_indexes(&symbols);
    indexes.definitions = Default::default();
    assert!(
        check_source_dependent_mode_types(
            &source,
            &typed,
            &SymbolEnv::new(symbols.module_id().clone(), indexes)
        )
        .is_err()
    );
}
