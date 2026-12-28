    use std::path::PathBuf;

    use mizar_checker::source_structure_semantics::{
        SourceStructureClaimInput, SourceStructureDefinitionInput, SourceStructureEqualityInput,
        SourceStructureMemberInput, SourceStructureMemberKind, SourceStructureProgramInput,
        SourceStructureSemanticsChecker, SourceStructureSemanticsOutput, SourceStructureTerm,
        SourceStructureType, SourceStructureVariableInput,
    };
    use mizar_core::elaborator::{
        SourceStructureCoreNormalizationError, SourceStructureCoreNormalizer,
    };
    use mizar_resolve::env::{DefinitionKind, DefinitionShell, SymbolIndex};

    fn m_view_source(
        text: &str,
    ) -> Result<(mizar_syntax::SurfaceAst, mizar_resolve::env::SymbolEnv), String> {
        let frontend = super::formula_statement::step5c8_test_frontend(text);
        if !frontend.diagnostics.is_empty() {
            return Err(format!("frontend: {:?}", frontend.diagnostics));
        }
        let ast = frontend.ast.ok_or("missing source AST")?;
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let config = DiscoveryConfig {
            workspace_root: root.to_path_buf(),
            tests_root: root.join("tests"),
            manifest_path: root.join("tests/coverage/spec_trace.toml"),
            profile: TestProfile::Fast,
            validation_mode: ValidationMode::Metadata,
        };
        let plan = build_test_plan(&config).map_err(|error| error.to_string())?;
        let case = plan
            .cases
            .iter()
            .find(|case| case.id.0 == "pass_proof_verification_struct_constructor_access_001")
            .ok_or("missing owner fixture")?;
        let resolver = resolver_symbol_collection(root, case, &ast);
        if !resolver.detail_keys.is_empty() {
            return Err(format!("resolver: {:?}", resolver.detail_keys));
        }
        Ok((ast, resolver.env))
    }

    fn m_view_source_output(text: &str) -> Result<SourceStructureSemanticsOutput, String> {
        let (source, symbols) = m_view_source(text)?;
        SourceStructureSemanticsChecker::check_source(&source, &symbols)
    }

    fn m_view_checker_refusal(
        text: &str,
        reason: mizar_checker::source_structure_semantics::SourceStructurePayloadError,
    ) {
        let (source, symbols) = m_view_source(text).expect("Frontend and Resolver pass");
        assert_eq!(
            SourceStructureSemanticsChecker::check_source(&source, &symbols).unwrap_err(),
            reason.to_string()
        );
    }

    fn m_view_unproved(text: &str, kind: mizar_core::core_ir::ObligationSeedKind) {
        use mizar_core::core_ir::{CoreFormulaKind, CoreIr, ObligationSeedTable};
        let checked = m_view_source_output(text).expect("Frontend, Resolver and Checker pass");
        assert!(checked.diagnostics().is_empty());
        let core =
            SourceStructureCoreNormalizer::lower_views(&checked).expect("Core lowering passes");
        assert!(mizar_kernel::checker::check_finite_structure(&core).is_none());
        let mut refused = 0;
        for (_, seed) in core.obligation_seeds().iter() {
            let mut isolated = m_view_core_parts(&core);
            isolated.obligation_seeds = ObligationSeedTable::new();
            let id = isolated.obligation_seeds.insert(seed.clone());
            isolated.source_map.obligation_sources =
                [(id, seed.source.clone())].into_iter().collect();
            let isolated = CoreIr::try_new(isolated).unwrap();
            if mizar_kernel::checker::check_finite_structure(&isolated).is_none() {
                refused += 1;
                assert_eq!(seed.kind, kind, "only the intended obligation fails");
                assert!(matches!(
                    core.formulas().get(seed.goal.unwrap()).unwrap().kind,
                    CoreFormulaKind::Equals { .. }
                ));
                assert!(!seed.context.is_empty(), "the equality is guarded");
                if kind == mizar_core::core_ir::ObligationSeedKind::DefinitionCorrectness {
                    let CoreFormulaKind::Equals { left, right } =
                        core.formulas().get(seed.goal.unwrap()).unwrap().kind
                    else {
                        unreachable!();
                    };
                    for term in [left, right] {
                        let mizar_core::core_ir::CoreTermKind::Select { selector, .. } =
                            &core.terms().get(term).unwrap().kind
                        else {
                            panic!("property correspondence selector");
                        };
                        assert!(
                            checked
                                .structures()
                                .iter()
                                .flat_map(|row| row.members())
                                .any(|member| {
                                    member.symbol() == selector
                                        && member.kind() == SourceStructureMemberKind::Property
                                })
                        );
                    }
                    assert!(
                        checked.views().iter().any(|edge| {
                            seed.source
                                == mizar_core::core_ir::CoreSourceRef::direct(edge.source_range())
                        }),
                        "concrete correspondence belongs to its inheritance edge"
                    );
                }
            }
        }
        assert!(refused > 0, "an unproved equality must remain open");
        if kind == mizar_core::core_ir::ObligationSeedKind::DefinitionCorrectness {
            assert_eq!(refused, 1, "only the concrete Property edge equation fails");
        }
    }

    #[test]
    fn m_view_source_fixture_setup() {
        let text = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/m-view/source.miz"
        ));
        let checked = m_view_source_output(text).expect("genuine structure source setup");
        assert!(checked.diagnostics().is_empty());
        assert_eq!(checked.structures().len(), 2);
        let core = SourceStructureCoreNormalizer::normalize(&checked).expect("source reaches Core");
        assert_eq!(core.equality_count(), 2);
        let lowered = SourceStructureCoreNormalizer::lower_views(&checked).unwrap();
        eprintln!("M-VIEW fixture Core terms: {}", lowered.terms().len());
        // Only byte ordinals have at least three elements in this fixture.
        // Both field names share one prefix chain, extended at the first 'x'.
        let ordinals: Vec<_> = lowered
            .terms()
            .iter()
            .filter_map(|(_, term)| {
                if let mizar_core::core_ir::CoreTermKind::SetEnum(elements) = &term.kind {
                    (elements.len() >= 3).then_some((elements, &term.source))
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(ordinals.len(), 118);
        let (last, _) = ordinals.last().unwrap();
        for (index, (elements, source)) in ordinals.iter().enumerate() {
            assert_eq!(elements.as_slice(), &last[..index + 3]);
            let member = if elements.len() <= usize::from(b't') {
                &checked.structures()[0].members()[0]
            } else {
                &checked.structures()[1].members()[1]
            };
            assert_eq!(
                **source,
                mizar_core::core_ir::CoreSourceRef::direct(member.source_range())
            );
        }
    }

    fn m_view_theorem(definitions: &str, proposition: &str, binders: &str) -> String {
        format!("{definitions}\ntheorem ViewLaw: for {binders} holds {proposition}\nproof\n  let {binders};\n  thus {proposition};\nend;\n")
            .replace(&format!("let {binders}"), &format!("let {}", binders.replace(" being ", " be ")))
    }

    fn m_view_core_parts(core: &mizar_core::core_ir::CoreIr) -> mizar_core::core_ir::CoreIrParts {
        mizar_core::core_ir::CoreIrParts {
            source_id: core.source_id(),
            module_id: core.module_id().clone(),
            items: core.items().clone(),
            terms: core.terms().clone(),
            formulas: core.formulas().clone(),
            definitions: core.definitions().clone(),
            proofs: core.proofs().clone(),
            proof_nodes: core.proof_nodes().clone(),
            algorithms: core.algorithms().clone(),
            algorithm_statements: core.algorithm_statements().clone(),
            generated: core.generated().clone(),
            obligation_seeds: core.obligation_seeds().clone(),
            source_map: core.source_map().clone(),
            diagnostics: core.diagnostics().clone(),
        }
    }

    fn m_view_kernel(text: &str) -> Result<mizar_core::core_ir::CoreIr, String> {
        let (source, symbols) = m_view_source(text)?;
        let checked = SourceStructureSemanticsChecker::check_source(&source, &symbols)?;
        let core = SourceStructureCoreNormalizer::lower_views(&checked)?;
        let result = mizar_kernel::checker::check_finite_structure(&core)
            .ok_or("finite-record derivation refused")?;
        assert_eq!(result.goals().len(), core.obligation_seeds().len());
        for (_, definition) in core.definitions().iter() {
            use mizar_core::core_ir::{CoreSourceAnchor, DefinitionBody};
            let owner = core.items().get(definition.owner.anchor_item()).unwrap();
            let CoreSourceAnchor::SourceRange(owner_range) = owner.source.anchor else {
                panic!("direct definition owner");
            };
            let CoreSourceAnchor::SourceRange(definition_range) = definition.source.anchor else {
                panic!("direct definition source");
            };
            assert!(
                owner_range.start <= definition_range.start
                    && definition_range.end <= owner_range.end
            );
            let DefinitionBody::Formula(body) = definition.body else {
                panic!("formula definition");
            };
            assert_eq!(core.formulas().get(body).unwrap().source, definition.source);
        }
        use mizar_core::core_ir::{CoreItemKind, CoreSourceAnchor, ObligationSeedKind};
        for (_, seed) in core.obligation_seeds().iter() {
            let owner = core.items().get(seed.owner).unwrap();
            let CoreSourceAnchor::SourceRange(owner_range) = owner.source.anchor else {
                panic!("direct source owner");
            };
            let CoreSourceAnchor::SourceRange(use_range) = seed.source.anchor else {
                panic!("direct source use");
            };
            assert!(owner_range.start <= use_range.start && use_range.end <= owner_range.end);
            if seed.kind == ObligationSeedKind::TheoremProof {
                assert_eq!(owner.kind, CoreItemKind::Theorem);
            }
            assert_eq!(
                core.formulas().get(seed.goal.unwrap()).unwrap().source,
                seed.source
            );
        }
        assert!(std::ptr::eq(result.core(), &core));
        let policy = mizar_proof::policy::VerifierPolicy::development();
        assert_eq!(
            mizar_proof::status::check_source_structure_views(&source, &symbols, &core, &policy)?,
            result.goals()
        );
        assert!(
            mizar_proof::status::check_source_structure_views(
                &source,
                &symbols,
                &core,
                &policy.with_checker_schema_version(2)
            )
            .is_err()
        );
        Ok(core)
    }

    #[test]
    fn m_view_identity_is_a_guarded_same_value() {
        let source = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/m-view/source.miz"
        ));
        let definitions = source.split("theorem").next().unwrap();
        let source = m_view_theorem(definitions, "(x qua ViewBase) = x", "x being ViewChild");
        let first = m_view_kernel(&source).expect("identity with an extra child field");
        let second = m_view_kernel(&source).expect("same source replay");
        assert_eq!(first, second);
        let negated = source.replace("(x qua ViewBase) = x", "not ((x qua ViewBase) = x)");
        let (changed_source, changed_symbols) = m_view_source(&negated).unwrap();
        assert!(
            mizar_proof::status::check_source_structure_views(
                &changed_source,
                &changed_symbols,
                &first,
                &mizar_proof::policy::VerifierPolicy::development()
            )
            .is_err(),
            "an equality nested in a negation cannot be adopted as the source claim"
        );
    }

    #[test]
    fn m_view_rename_projects_without_an_identity_equation() {
        let definitions = "definition\n struct ViewBase where field item -> set; end;\n struct ViewChild where field value -> set; field extra -> set; end;\n inherit ViewChild extends ViewBase where field value from item; end;\nend;";
        let source = m_view_theorem(
            definitions,
            "(x qua ViewBase).item = x.value",
            "x being ViewChild",
        );
        m_view_kernel(&source).expect("renamed projection and selector correspondence");
        let false_identity =
            m_view_theorem(definitions, "(x qua ViewBase) = x", "x being ViewChild");
        m_view_unproved(
            &false_identity,
            mizar_core::core_ir::ObligationSeedKind::TheoremProof,
        );
        let with_storage = definitions.replace(
            "inherit ViewChild",
            "struct ViewHolder where field value -> ViewBase; end;\n inherit ViewChild",
        );
        let hidden = m_view_theorem(
            &with_storage,
            "ViewHolder(value:x).value = x",
            "x being ViewChild",
        );
        m_view_checker_refusal(
            &hidden,
            mizar_checker::source_structure_semantics::SourceStructurePayloadError::TypeMismatch,
        );
    }

    #[test]
    fn m_view_explicit_diamond_paths_and_no_fact_transfer() {
        let distinct = "definition
 struct Magma where field binop -> set; end;
 struct Addition where field add -> set; end;
 struct Multiplication where field mul -> set; end;
 struct RingView where field add -> set; field mul -> set; end;
 inherit Addition extends Magma where field add from binop; end;
 inherit Multiplication extends Magma where field mul from binop; end;
 inherit RingView extends Addition;
 inherit RingView extends Multiplication;
end;";
        let mut explicit = distinct.to_owned();
        for (index, proposition) in [
            "((x qua Addition) qua Magma).binop = x.add",
            "((x qua Multiplication) qua Magma).binop = x.mul",
        ]
        .iter()
        .enumerate()
        {
            explicit.push_str(
                &m_view_theorem(
                    "",
                    &proposition.replace("x", &format!("path_{index}")),
                    &format!("path_{index} being RingView"),
                )
                .replace("ViewLaw", &format!("PathLaw{index}")),
            );
        }
        m_view_kernel(&explicit).unwrap();
        m_view_checker_refusal(
            &m_view_theorem(distinct, "(x qua Magma).binop = x.add", "x being RingView"),
            mizar_checker::source_structure_semantics::SourceStructurePayloadError::UnsupportedShape,
        );
        m_view_unproved(
            &m_view_theorem(
                distinct,
                "((x qua Addition) qua Magma) = ((x qua Multiplication) qua Magma)",
                "x being RingView",
            ),
            mizar_core::core_ir::ObligationSeedKind::TheoremProof,
        );
        let equal = distinct
            .replace(
                "field add -> set; field mul -> set;",
                "field common -> set;",
            )
            .replace(
                "inherit RingView extends Addition;",
                "inherit RingView extends Addition where field common from add; end;",
            )
            .replace(
                "inherit RingView extends Multiplication;",
                "inherit RingView extends Multiplication where field common from mul; end;",
            );
        m_view_kernel(&m_view_theorem(
            &equal,
            "((x qua Addition) qua Magma) = ((x qua Multiplication) qua Magma)",
            "x being RingView",
        ))
        .unwrap();
    }

    #[test]
    fn m_view_properties_and_incomplete_parent_projection() {
        let abstract_parent = "definition
 struct PropertyParent where field item -> set; property result -> set; end;
 struct PropertyChild where field value -> set; property answer -> set; end;
 struct IdentityParent where field item -> set; property result -> set; end;
 struct IdentityChild where field item -> set; property answer -> set; end;
 inherit PropertyChild extends PropertyParent where field value from item; property answer from result; end;
 inherit IdentityChild extends IdentityParent where field item from item; property answer from result; end;
end;
definition let child be PropertyChild; property child.answer equals child.value; end;";
        let projection = m_view_theorem(
            abstract_parent,
            "(x qua PropertyParent).item = x.value",
            "x being PropertyChild",
        );
        let identity = m_view_theorem("", "(y qua IdentityParent) = y", "y being IdentityChild")
            .replace("ViewLaw", "IdentityLaw");
        m_view_kernel(&format!("{projection}\n{identity}")).unwrap();
        for (proposition, binders) in [
            ("PropertyParent(item:a).item = a", "a being set"),
            ("(x.PropertyParent).item = x.value", "x being PropertyChild"),
            (
                "(x qua PropertyParent).result = x.value",
                "x being PropertyChild",
            ),
        ] {
            let mut source = m_view_theorem(abstract_parent, proposition, binders);
            if proposition.contains(".result") {
                // A later body must not retroactively authorize this earlier access.
                source.push_str("\ndefinition let parent be PropertyParent; property parent.result equals parent.item; end;");
            }
            m_view_checker_refusal(
                &source,
                mizar_checker::source_structure_semantics::SourceStructurePayloadError::UnsupportedShape,
            );
        }
    }

    #[test]
    fn m_view_composition_forgetting_and_storage_are_distinct() {
        let chain = "definition
 struct RootView where field root -> set; end;
 struct MiddleView where field middle -> set; end;
 struct LeafView where field middle -> set; field extra -> set; end;
 inherit MiddleView extends RootView where field middle from root; end;
 inherit LeafView extends MiddleView;
end;";
        m_view_kernel(&m_view_theorem(
            chain,
            "((x qua MiddleView) qua RootView).root = x.middle",
            "x being LeafView",
        ))
        .unwrap();
        let source = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/m-view/source.miz"
        ));
        let definitions = source.split("theorem").next().unwrap();
        m_view_kernel(&m_view_theorem(
            definitions,
            "x.ViewBase = ViewBase(item:x.item)",
            "x being ViewChild",
        ))
        .unwrap();
        m_view_kernel(&m_view_theorem(
            definitions,
            "the ViewBase of x = x.ViewBase",
            "x being ViewChild",
        ))
        .unwrap();
        assert!(
            m_view_kernel(&m_view_theorem(
                definitions,
                "x.ViewBase = x",
                "x being ViewChild"
            ))
            .is_err()
        );
        let storage = format!(
            "{}\ndefinition\n let source be ViewChild;\n terminating algorithm storeview(source) -> ViewBase\n do\n var slot := source being ViewBase;\n return slot;\n end;\nend;",
            definitions
        );
        assert!(
            m_view_source_output(&storage.replace("being ViewBase", "as ViewBase")).is_err(),
            "ordinary declaration as T is not a storage annotation"
        );
        let checked = m_view_source_output(&storage).unwrap();
        assert!(checked.terms().iter().any(|term| matches!(term, SourceStructureTerm::View { operation: mizar_checker::source_structure_semantics::SourceStructureViewOperation::Storage, .. })));
        m_view_kernel(&storage).unwrap();
        assert!(
            m_view_kernel(
                &storage.replace("return slot;", "slot.item := source.item;\n return slot;")
            )
            .is_err()
        );
    }

    #[test]
    fn m_view_no_abstract_sibling_equation_or_guard_extensionality() {
        let definitions = "definition
 struct AbstractRoot where field first -> set; field second -> set; property result -> set; end;
 struct FirstChild where field first -> set; field second -> set; property result -> set; end;
 struct SecondChild where field first -> set; field second -> set; property result -> set; end;
end;
definition let lhs be FirstChild; property lhs.result equals lhs.first; end;
definition let rhs be SecondChild; property rhs.result equals rhs.second; end;
definition
 inherit FirstChild extends AbstractRoot;
 inherit SecondChild extends AbstractRoot;
end;";
        m_view_kernel(&m_view_theorem(
            definitions,
            "(x qua AbstractRoot) = x",
            "x being FirstChild",
        ))
        .unwrap();
        assert!(
            m_view_kernel(&m_view_theorem(
                definitions,
                "(x qua AbstractRoot).result = x.first",
                "x being FirstChild"
            ))
            .is_err()
        );
        let broad = "definition struct Broad where field item -> set; end; end;
theorem TooStrong: for x,y being Broad st x.item = y.item holds x = y
proof let x,y be Broad; assume x.item = y.item; thus x = y; end;";
        let (source, symbols) = m_view_source(broad).unwrap();
        let checked = SourceStructureSemanticsChecker::check_source(&source, &symbols).unwrap();
        assert!(checked.diagnostics().is_empty());
        assert_eq!(checked.claims()[0].premises().len(), 1);
        let core = SourceStructureCoreNormalizer::lower_views(&checked).unwrap();
        assert!(
            mizar_kernel::checker::check_finite_structure(&core).is_none(),
            "field equations do not give broad-guard uniqueness or image evidence"
        );
        let mut control = m_view_core_parts(&core);
        for (_, seed) in control
            .obligation_seeds
            .iter_mut()
            .filter(|(_, seed)| seed.kind == mizar_core::core_ir::ObligationSeedKind::TheoremProof)
        {
            seed.goal = seed.context.last().copied();
        }
        let control = mizar_core::core_ir::CoreIr::try_new(control).unwrap();
        assert!(
            mizar_kernel::checker::check_finite_structure(&control).is_some(),
            "the equality restriction itself is a usable premise"
        );
        assert!(
            mizar_proof::status::check_source_structure_views(
                &source,
                &symbols,
                &control,
                &mizar_proof::policy::VerifierPolicy::development()
            )
            .is_err()
        );
    }

    #[test]
    fn m_view_renamed_field_keeps_edge_owner_with_inherited_property() {
        use mizar_core::core_ir::{CoreFormulaKind, CoreItemKind, CoreSourceRef, CoreTermKind};

        let source = "definition
 struct LumenChart where field glint -> set; property echo -> set; end;
 struct EmberAtlas where field spark -> set; property shimmer -> set; end;
end;
definition let chart be LumenChart; property chart.echo equals chart.glint; end;
definition
 inherit EmberAtlas extends LumenChart where
  field spark from glint;
  property shimmer from echo;
 end;
end;
theorem EmberProjection: for atlas being EmberAtlas holds (atlas qua LumenChart).glint = atlas.spark
proof let atlas be EmberAtlas; thus (atlas qua LumenChart).glint = atlas.spark; end;";
        let checked = m_view_source_output(source).unwrap();
        assert!(checked.diagnostics().is_empty());
        assert!(checked.claims()[0].premises().is_empty());
        let edge = &checked.views()[0];
        assert!(!edge.is_identity());
        let direct = CoreSourceRef::direct(edge.source_range());
        let core = SourceStructureCoreNormalizer::lower_views(&checked).unwrap();
        let mut property_guards = 0;
        let mut edge_goals = 0;
        let mut equations = 0;
        for (_, seed) in core
            .obligation_seeds()
            .iter()
            .filter(|(_, seed)| seed.source == direct)
        {
            let goal = core.formulas().get(seed.goal.unwrap()).unwrap();
            let owner = core.items().get(seed.owner).unwrap();
            assert_eq!(owner.source, direct);
            assert_eq!(goal.source, direct);
            if matches!(goal.kind, CoreFormulaKind::TypePred { .. }) && seed.context.len() == 1 {
                assert_eq!(owner.kind, CoreItemKind::Functor);
                assert_eq!(Some(&owner.symbol), edge.mappings()[1].child_member());
                property_guards += 1;
                continue;
            }
            assert_eq!(owner.kind, CoreItemKind::GeneratedDefinition);
            assert_eq!(owner.symbol, edge.identity());
            edge_goals += 1;
            if let CoreFormulaKind::Equals { left, right } = goal.kind {
                let mapping = &edge.mappings()[equations];
                for (term, member) in [
                    (left, mapping.parent_member()),
                    (right, mapping.child_member()),
                ] {
                    let CoreTermKind::Select { selector, .. } = &core.terms().get(term).unwrap().kind
                    else {
                        panic!("expected mapped selector");
                    };
                    assert_eq!(Some(selector), member);
                }
                equations += 1;
            }
        }
        assert_eq!((property_guards, edge_goals, equations), (1, 4, 2));
    }

    #[test]
    fn m_view_property_implementation_source_order() {
        let source = "definition
 struct EarlierParent where field item -> set; property result -> set; end;
 struct EarlierChild where field item -> set; property result -> set; end;
end;
definition
 let parent be EarlierParent;
 property parent.result equals parent.item;
end;
definition
 inherit EarlierChild extends EarlierParent;
end;
theorem EarlierUse: for x being EarlierChild holds x.result = x.item
proof let x be EarlierChild; thus x.result = x.item; end;
definition
 let child be EarlierChild;
 property child.result equals child.item;
end;";
        let late = "definition
 struct LateParent where field first -> set; field second -> set; property result -> set; end;
 struct LateChild where field first -> set; field second -> set; property result -> set; end;
 inherit LateChild extends LateParent;
end;";
        let child = "definition let late_child be LateChild; property late_child.result equals late_child.first; end;";
        let parent = "definition let late_parent be LateParent; property late_parent.result equals late_parent.first; end;";
        let forward = format!("{late}\n{child}\n{parent}");
        let reverse = format!("{late}\n{parent}\n{child}")
            .replace("Late", "Reverse")
            .replace("late_child", "reverse_child")
            .replace("late_parent", "reverse_parent");
        let forward_use = m_view_theorem(
            "",
            "(late_x qua LateParent).result = late_x.result",
            "late_x being LateChild",
        );
        let reverse_use = m_view_theorem(
            "",
            "(reverse_x qua ReverseParent).result = reverse_x.result",
            "reverse_x being ReverseChild",
        )
        .replace("ViewLaw", "ReverseLaw");
        let before_edge = format!(
            "{}\n{child}\n{parent}\ndefinition inherit LateChild extends LateParent; end;",
            late.replace(" inherit LateChild extends LateParent;\n", "")
        );
        let concrete_use = forward_use
            .replace("Late", "Concrete")
            .replace("late_x", "concrete_x")
            .replace("ViewLaw", "ConcreteLaw");
        let concrete = before_edge
            .replace("Late", "Concrete")
            .replace("late_child", "concrete_child")
            .replace("late_parent", "concrete_parent");
        m_view_kernel(&format!("{source}\n{forward}\n{reverse}\n{concrete}\n{forward_use}\n{reverse_use}\n{concrete_use}"))
            .expect("earlier inherited use and both agreeing late implementation orders");
        let disagree = source
            .replace(
                "struct EarlierChild where field item -> set;",
                "struct EarlierChild where field item -> set; field other -> set;",
            )
            .replace(
                "property child.result equals child.item;",
                "property child.result equals child.other;",
            );
        let output = m_view_source_output(&disagree).unwrap();
        let diagnostic = output
            .diagnostics()
            .first()
            .expect("later disagreement refused at its declaration");
        assert_eq!(
            diagnostic.phase(),
            mizar_checker::source_structure_semantics::SourceStructureDiagnosticPhase::TypeCheck
        );
        assert_eq!(
            diagnostic.detail_key(),
            "structures.inherit.diamond_inconsistency"
        );
        assert!(
            diagnostic.source_range().start >= disagree.find("definition\n let child").unwrap()
        );
        for declarations in [
            format!("{late}\n{child}\n{parent}"),
            format!("{late}\n{parent}\n{child}"),
        ] {
            let declarations = declarations.replace(
                "late_parent.result equals late_parent.first",
                "late_parent.result equals late_parent.second",
            );
            // Later access is valid on each side; only guarded edge agreement fails.
            let text = m_view_theorem(
                &declarations,
                "(x qua LateParent).result = x.second",
                "x being LateChild",
            );
            let child_use = m_view_theorem(
                "",
                "child_x.result = child_x.first",
                "child_x being LateChild",
            )
            .replace("ViewLaw", "ChildLaw");
            m_view_unproved(
                &format!("{text}\n{child_use}"),
                mizar_core::core_ir::ObligationSeedKind::DefinitionCorrectness,
            );
        }
        let before_edge_disagree = before_edge.replace(
            "late_parent.result equals late_parent.first",
            "late_parent.result equals late_parent.second",
        );
        let output = m_view_source_output(&before_edge_disagree).unwrap();
        assert_eq!(output.diagnostics().len(), 1);
        assert_eq!(
            output.diagnostics()[0].phase(),
            mizar_checker::source_structure_semantics::SourceStructureDiagnosticPhase::TypeCheck
        );
        assert_eq!(
            output.diagnostics()[0].detail_key(),
            "structures.inherit.diamond_inconsistency"
        );
        let unsupported = format!("{late}\n{parent}");
        let checked = m_view_source_output(&unsupported).expect("late parent body is source-valid");
        assert!(checked.diagnostics().is_empty());
        assert_eq!(
            SourceStructureCoreNormalizer::lower_views(&checked).unwrap_err(),
            "structure.view.missing_body"
        );
    }

    #[test]
    fn m_view_justified_specialization_and_implicit_widening() {
        let definitions = "definition
 struct WideParent where field item -> object; end;
 struct NarrowChild where field item -> set; field extra -> set; end;
 struct Holder where field value -> WideParent; end;
 inherit NarrowChild extends WideParent where field item -> set from item; coherence proof thus thesis; end; end;
end;";
        m_view_kernel(&m_view_theorem(
            definitions,
            "Holder(value:x).value = x",
            "x being NarrowChild",
        ))
        .unwrap();
        let wrong = definitions
            .replace(
                "struct WideParent where field item -> object;",
                "struct WideParent where field item -> set;",
            )
            .replace(
                "struct NarrowChild where field item -> set;",
                "struct NarrowChild where field item -> object;",
            )
            .replace(
                "field item -> set from item",
                "field item -> object from item",
            );
        let refused = m_view_source_output(&m_view_theorem(
            &wrong,
            "(x qua WideParent) = x",
            "x being NarrowChild",
        ))
        .unwrap();
        assert!(
            !refused.diagnostics().is_empty(),
            "a genuine, well-formed wrong specialization reaches semantic refusal"
        );
    }

    #[test]
    fn m_view_complete_dependent_actuals_are_substituted() {
        let definitions = "definition
 let T be type; let a be T; let b be object;
 struct GenericParent[T,a,b] where field item -> T; end;
 struct GenericChild[T,a,b] where field item -> T; field extra -> set; end;
 inherit GenericChild[T,a,b] extends GenericParent[T,a,b];
end;";
        let source = format!("{definitions}
theorem ActualView: for s,t being set for x being GenericChild[set,s,t qua object] holds (x qua GenericParent[set,s,t qua object]) = x
proof let s,t be set; let x be GenericChild[set,s,t qua object]; thus (x qua GenericParent[set,s,t qua object]) = x; end;");
        m_view_kernel(&source).unwrap();
        let swapped = source.replace(
            "qua GenericParent[set,s,t qua object]",
            "qua GenericParent[set,t,s qua object]",
        );
        assert!(m_view_kernel(&swapped).is_err());
    }

    #[test]
    fn m_view_preceding_fields_instantiate_dependent_guards() {
        let definitions = "definition
 let a be set;
 struct Indexed[a] where field item -> set; end;
 struct DependentParent where field carrier -> set; field data -> Indexed[carrier]; end;
 struct DependentChild where field renamed -> set; field value -> Indexed[renamed]; field extra -> set; end;
 inherit DependentChild extends DependentParent where field renamed from carrier; field value from data; end;
end;";
        m_view_kernel(&m_view_theorem(
            definitions,
            "(x qua DependentParent).data.item = x.value.item",
            "x being DependentChild",
        ))
        .unwrap();
    }

    #[test]
    fn m_view_independent_selector_accepts_preceding_nested_constructor() {
        let text = "definition
 struct NestedInner where field item -> set; end;
 struct NestedOuter where field inside -> NestedInner; field extra -> set; end;
end;
definition let T be type;
 struct NestedGeneric[T] where field inside -> NestedInner; field extra -> T; end;
end;
theorem IndependentSelector: for a,b being set holds NestedOuter(inside:NestedInner(item:a),extra:b).extra=b
proof let a,b be set; thus NestedOuter(inside:NestedInner(item:a),extra:b).extra=b; end;
theorem GenericIndependentSelector: for c,d being set holds NestedGeneric[set](inside:NestedInner(item:c),extra:d).extra=d
proof let c,d be set; thus NestedGeneric[set](inside:NestedInner(item:c),extra:d).extra=d; end;";
        m_view_kernel(text).unwrap();
    }

    #[test]
    fn m_view_selected_dependent_result_retains_its_receiver() {
        let definitions = "definition let a be set;
 struct SelectedIndex[a] where field item -> set; end;
 struct SelectedDependent where field carrier -> set; field data -> SelectedIndex[carrier]; end;
end;";
        m_view_kernel(&m_view_theorem(
            definitions,
            "x.data = x.data",
            "x being SelectedDependent",
        ))
        .unwrap();
    }

    #[test]
    fn m_view_quantified_premise_binding_cannot_escape() {
        let fixture = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/m-view/source.miz"
        ));
        let definitions = fixture.split("theorem").next().unwrap();
        let text = format!(
            "{definitions}\ntheorem ScopeLeak: for a being set st (for b being set holds b=b) holds b=b proof let a,b be set; thus b=b; end;"
        );
        m_view_source(&text).unwrap();
        assert!(
            m_view_source_output(&text).is_err(),
            "a premise-local quantified binder cannot enter the outer goal"
        );
        let valid = format!(
            "{definitions}\ntheorem NestedScope: for a being set st a=a holds (for b being set holds b=b) proof let a,b be set; thus b=b; end;"
        );
        m_view_kernel(&valid).unwrap();
    }

    #[test]
    fn m_view_instance_specific_inheritance_cannot_complete_other_actuals() {
        let definitions = "definition
 struct InstanceBase where field item -> set; property result -> set; end;
end;
definition let p be InstanceBase; property p.result equals p.item; end;
definition let T be type;
 struct InstanceChild[T] where field item -> set; property result -> set; end;
 inherit InstanceChild[set] extends InstanceBase;
end;";
        let text = m_view_theorem(
            definitions,
            "x.result = x.item",
            "x being InstanceChild[object]",
        );
        m_view_source(&text).unwrap();
        assert!(
            m_view_source_output(&text).is_err(),
            "a concrete instance edge cannot install a universally available implementation"
        );
        let applicable = text.replace("InstanceChild[object]", "InstanceChild[set]");
        assert!(
            m_view_source_output(&applicable).is_err(),
            "parameterized concrete inheritance is outside the bounded Property admission even on its own instance"
        );
    }

    #[test]
    fn m_view_dependent_constructor_substitutes_preceding_values() {
        let definitions = "definition let a be set;
 struct ConstructorIndex[a] where field item -> set; end;
 struct ConstructorDependent where field carrier -> set; field data -> ConstructorIndex[carrier]; end;
end;";
        let text = format!("{definitions}
 theorem ConstructorValues: for s,t being set for v being ConstructorIndex[s] holds ConstructorDependent(carrier:s,data:v).data = v
 proof let s,t be set; let v be ConstructorIndex[s]; thus ConstructorDependent(carrier:s,data:v).data = v; end;");
        m_view_kernel(&text).unwrap();
        m_view_kernel(&text.replace("carrier:s,data:v", "data:v,carrier:s")).unwrap();
        let wrong = text
            .replace("v being ConstructorIndex[s]", "v being ConstructorIndex[t]")
            .replace("v be ConstructorIndex[s]", "v be ConstructorIndex[t]");
        m_view_source(&wrong).unwrap();
        assert!(
            m_view_source_output(&wrong).is_err(),
            "another carrier actual cannot satisfy this dependent field"
        );
    }

    #[test]
    fn m_view_nested_constructor_checks_both_preceding_fields() {
        use mizar_checker::source_structure_semantics::SourceStructurePayloadError::TypeMismatch;
        use mizar_core::core_ir::ObligationSeedKind::TheoremProof;

        let definitions = "definition let i be set; let j be set;
 struct Entry[i,j] where field item -> set; end;
end;
definition
 struct Frame where field first -> set; field second -> set; field data -> Entry[first,second]; end;
end;";
        let term = "Frame(data:Entry[s,t](item:u),second:t,first:s)";
        let claim = |goal: &str| m_view_theorem(definitions, goal, "s,t,u being set");
        for goal in [
            "Frame(first:s,second:t,data:Entry[s,t](item:u)).data.item = u".to_owned(),
            format!("{term}.data.item = u"),
            format!("{term}.first = s"),
        ] {
            let core = m_view_kernel(&claim(&goal)).unwrap();
            assert!(core.obligation_seeds().iter().any(|(_, seed)| {
                seed.kind == TheoremProof && !seed.context.is_empty()
            }));
        }
        // Selecting first must still check both actuals of the unused data field.
        for actuals in ["[u,t]", "[s,u]", "[t,s]"] {
            let wrong = term.replace("[s,t]", actuals);
            m_view_checker_refusal(&claim(&format!("{wrong}.first = s")), TypeMismatch);
        }
        m_view_unproved(&claim(&format!("{term}.data.item = t")), TheoremProof);
    }

    #[test]
    fn m_view_selector_actual_uses_receiver_instance() {
        let text = "definition let T be type;
 struct SelectorGeneric[T] where field item -> T; end;
end;
definition let U be type; let a be U;
 struct SelectorParent[U,a] where field item -> U; end;
 struct SelectorChild[U,a] where field item -> U; field extra -> set; end;
 inherit SelectorChild[U,a] extends SelectorParent[U,a];
end;
theorem SelectorActual: for x being SelectorGeneric[set] for y being SelectorChild[set,x.item] holds (y qua SelectorParent[set,x.item]) = y
proof let x be SelectorGeneric[set]; let y be SelectorChild[set,x.item]; thus (y qua SelectorParent[set,x.item]) = y; end;";
        m_view_kernel(text).unwrap();
        let wrong = text.replace("SelectorGeneric[set]", "SelectorGeneric[object]");
        m_view_source(&wrong).unwrap();
        assert!(
            m_view_source_output(&wrong).is_err(),
            "the receiver's object result cannot supply a set-valued actual"
        );
    }

    #[test]
    fn m_view_nested_storage_retains_outer_forgetting_distinction() {
        use mizar_core::core_ir::{CoreFormulaKind as F, CoreTermKind as T, ObligationSeedKind};
        let source = "definition
 struct InnerBase where field item -> set; end;
 struct InnerChild where field item -> set; field extra -> set; end;
 inherit InnerChild extends InnerBase;
 struct OuterBase where field inside -> InnerBase; end;
 struct OuterChild where field inside -> InnerChild; field extra -> set; end;
 inherit OuterChild extends OuterBase where field inside -> InnerChild from inside; coherence proof thus thesis; end; end;
end;
definition
 let source be OuterChild;
 terminating algorithm nestedstore(source) -> OuterBase
 do
 var slot := source being OuterBase;
 return slot;
end; end;
theorem NestedView: for x being OuterChild holds (x qua OuterBase).inside = x.inside
proof let x be OuterChild; thus (x qua OuterBase).inside = x.inside; end;
theorem OuterForget: for y being OuterChild holds (y.OuterBase).inside = y.inside
proof let y be OuterChild; thus (y.OuterBase).inside = y.inside; end;";
        let core = m_view_kernel(source).unwrap();
        let fixed_point = core
            .obligation_seeds()
            .iter()
            .filter(|(_, seed)| seed.kind == ObligationSeedKind::DefinitionCorrectness)
            .find_map(|(_, seed)| match core.formulas().get(seed.goal?)?.kind {
                F::Equals { right, .. }
                    if matches!(core.terms().get(right)?.kind, T::SetEnum(_)) =>
                {
                    Some(right)
                }
                _ => None,
            })
            .unwrap();
        let T::SetEnum(fields) = &core.terms().get(fixed_point).unwrap().kind else {
            panic!("outer aggregate");
        };
        assert_eq!(fields.len(), 1);
        let T::SetEnum(pair) = &core.terms().get(fields[0]).unwrap().kind else {
            panic!("outer pair");
        };
        let T::SetEnum(key_value) = &core.terms().get(pair[1]).unwrap().kind else {
            panic!("outer value");
        };
        let T::SetEnum(nested_fields) = &core.terms().get(key_value[1]).unwrap().kind else {
            panic!("recursive declared storage");
        };
        assert_eq!(
            nested_fields.len(),
            1,
            "nested extra field is forgotten at its declared storage target"
        );
    }

    #[test]
    fn m_view_kernel_mutations_preserve_extensionality_and_refuse_bad_projections() {
        use mizar_core::core_ir::{
            CoreFormulaKind as F, CoreIr, CoreTerm, CoreTermKind as T, CoreVarId, DefinitionBody,
            ObligationSeedKind,
        };
        let definitions = "definition\n let T be type;\n struct MutationBase[T] where field item -> set; property result -> T; end;\n struct MutationChild[T] where field value -> set; field extra -> set; property result -> T; end;\n inherit MutationChild[T] extends MutationBase[T] where field value from item; property result from result; end;\nend;";
        let text = m_view_theorem(
            definitions,
            "(x qua MutationBase[set]).item = x.value",
            "x being MutationChild[set]",
        );
        let (source, symbols) = m_view_source(&text).unwrap();
        let core = m_view_kernel(&text).unwrap();
        let goal = core
            .obligation_seeds()
            .iter()
            .find(|(_, seed)| seed.kind == ObligationSeedKind::TheoremProof)
            .unwrap()
            .1
            .goal
            .unwrap();
        let F::Equals { left, .. } = core.formulas().get(goal).unwrap().kind else {
            panic!("equality");
        };
        let T::Select { base: record, .. } = core.terms().get(left).unwrap().kind else {
            panic!("projection");
        };
        let T::SetEnum(edges) = &core.terms().get(record).unwrap().kind else {
            panic!("finite graph");
        };
        let edge = edges[0];
        let T::SetEnum(pair) = &core.terms().get(edge).unwrap().kind else {
            panic!("ordered pair");
        };
        let T::SetEnum(singleton) = &core.terms().get(pair[0]).unwrap().kind else {
            panic!("key singleton");
        };
        let key = singleton[0];
        let source_ref = core.terms().get(key).unwrap().source.clone();
        let policy = mizar_proof::policy::VerifierPolicy::development();

        // Reordering and repeated elements denote the same finite sets. This
        // changes written keys without treating their syntax as inequality.
        let mut extensional = m_view_core_parts(&core);
        let mut key_nodes = std::collections::BTreeSet::new();
        let mut pending = vec![key];
        while let Some(id) = pending.pop() {
            if key_nodes.insert(id)
                && let T::SetEnum(elements) = &extensional.terms.get(id).unwrap().kind
            {
                pending.extend(elements.iter().copied());
            }
        }
        for id in key_nodes {
            if let T::SetEnum(elements) = &mut extensional.terms.get_mut(id).unwrap().kind {
                elements.reverse();
                if let Some(first) = elements.first().copied() {
                    elements.push(first);
                }
            }
        }
        let extensional = CoreIr::try_new(extensional).unwrap();
        assert!(mizar_kernel::checker::check_finite_structure(&extensional).is_some());
        assert!(
            mizar_proof::status::check_source_structure_views(
                &source,
                &symbols,
                &extensional,
                &policy
            )
            .is_err()
        );

        for mutation in 0..7 {
            let mut changed = m_view_core_parts(&core);
            match mutation {
                0 => changed.terms.get_mut(record).unwrap().kind = T::SetEnum(Vec::new()),
                1 => {
                    let other = changed.terms.insert(CoreTerm::new(
                        T::Var(CoreVarId::new(9999)),
                        source_ref.clone(),
                    ));
                    let singleton = changed
                        .terms
                        .insert(CoreTerm::new(T::SetEnum(vec![key]), source_ref.clone()));
                    let doubleton = changed.terms.insert(CoreTerm::new(
                        T::SetEnum(vec![key, other]),
                        source_ref.clone(),
                    ));
                    let conflicting = changed.terms.insert(CoreTerm::new(
                        T::SetEnum(vec![singleton, doubleton]),
                        source_ref.clone(),
                    ));
                    changed.terms.get_mut(record).unwrap().kind =
                        T::SetEnum(vec![edge, conflicting]);
                }
                2 => changed.terms.get_mut(key).unwrap().kind = T::Var(CoreVarId::new(9999)),
                3 => {
                    let definition = changed
                        .definitions
                        .iter()
                        .find(|(_, definition)| definition.params.len() == 2)
                        .unwrap()
                        .1;
                    let DefinitionBody::Formula(body) = definition.body else {
                        panic!("field relation");
                    };
                    let F::And(parts) = &changed.formulas.get(body).unwrap().kind else {
                        panic!("unique edge");
                    };
                    let unique = parts[1];
                    let var = definition.params[0].var;
                    let F::Forall { binders, .. } =
                        &mut changed.formulas.get_mut(unique).unwrap().kind
                    else {
                        panic!("uniqueness binder");
                    };
                    binders[0].var = var;
                }
                4 => {
                    for (_, seed) in changed.obligation_seeds.iter_mut() {
                        seed.context.clear();
                    }
                }
                5 => changed.formulas.get_mut(goal).unwrap().kind = F::False,
                _ => {
                    let goal = changed.obligation_seeds.iter().find_map(|(_, seed)| {
                        let id = seed.goal?;
                        matches!(&changed.formulas.get(id)?.kind, F::Atom { predicate, .. } if predicate.local().as_str().starts_with("type-formal/")).then_some(id)
                    }).expect("abstract signature correspondence has its own guard goal");
                    let F::Atom { predicate, .. } =
                        &mut changed.formulas.get_mut(goal).unwrap().kind
                    else {
                        panic!("guard predicate");
                    };
                    *predicate = mizar_resolve::resolved_ast::SymbolId::new(
                        predicate.module().clone(),
                        mizar_resolve::resolved_ast::LocalSymbolId::new("different-result-guard"),
                        mizar_resolve::resolved_ast::FullyQualifiedName::new(
                            "different-result-guard",
                        ),
                    );
                }
            }
            changed.source_map.term_sources.extend(
                changed
                    .terms
                    .iter()
                    .skip(core.terms().len())
                    .map(|(id, row)| (id, row.source.clone())),
            );
            let changed = CoreIr::try_new(changed).unwrap();
            assert!(
                mizar_kernel::checker::check_finite_structure(&changed).is_none(),
                "mutation {mutation}"
            );
            assert!(
                mizar_proof::status::check_source_structure_views(
                    &source, &symbols, &changed, &policy
                )
                .is_err(),
                "source binding {mutation}"
            );
        }
    }
    #[test]
    fn predicate_parentheses_preserve_source_to_fol_lowering() {
        use mizar_core::core_ir::CoreFormulaKind;
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let config = DiscoveryConfig {
            workspace_root: root.to_path_buf(),
            tests_root: root.join("tests"),
            manifest_path: root.join("tests/coverage/spec_trace.toml"),
            profile: TestProfile::Fast,
            validation_mode: ValidationMode::Metadata,
        };
        let plan = build_test_plan(&config).unwrap();
        for (id, head) in [
            (
                "pass_proof_verification_pred_phrase_identifier_001",
                "likes",
            ),
            ("pass_proof_verification_pred_symbolic_infix_001", "<<="),
        ] {
            let case = plan.cases.iter().find(|case| case.id.0 == id).unwrap();
            let text = std::fs::read_to_string(&case.source_path).unwrap();
            let fol = |source: &str| {
                let frontend = super::formula_statement::step5c8_test_frontend_for_case(
                    source, root, case, &mizar_session::InMemorySessionIdAllocator::new(),
                );
                assert!(
                    frontend.diagnostics.is_empty(),
                    "{source}: {:?}",
                    frontend.diagnostics
                );
                let (core, _) =
                    super::proof_verification::phrase_theorem_output(root, case, frontend).unwrap();
                let formulas = core.formulas().iter().map(|(_, row)| match &row.kind {
                    CoreFormulaKind::Forall { binders, body } | CoreFormulaKind::Exists { binders, body } => {
                        let binders = binders.iter().map(|binder| (binder.var, &binder.role, binder.ty_guard, &binder.source_name)).collect::<Vec<_>>();
                        format!("{} {binders:?} {body:?}", if matches!(row.kind, CoreFormulaKind::Forall { .. }) { "forall" } else { "exists" })
                    }
                    kind => format!("{kind:?}"),
                }).collect::<Vec<_>>();
                let terms = core.terms().iter().map(|(_, row)| row.kind.clone()).collect::<Vec<_>>();
                assert!(core.formulas().iter().any(|(_, row)| matches!(row.kind, CoreFormulaKind::Atom { .. })));
                (formulas, terms)
            };
            let baseline = fol(&text);
            for call in [
                format!("(X) {head} X"),
                format!("X {head}(X)"),
                format!("(X) {head}(X)"),
            ] {
                assert_eq!(
                    fol(&text.replace(&format!("X {head} X"), &call)),
                    baseline,
                    "{call}"
                );
            }
        }
    }

    #[test]
    fn task31_repository_vc_debug_is_deterministic() {
        let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("mizar-test crate should live below the workspace root")
            .to_path_buf();
        let config = DiscoveryConfig {
            workspace_root: workspace_root.clone(),
            tests_root: workspace_root.join("tests"),
            manifest_path: workspace_root.join("tests/coverage/spec_trace.toml"),
            profile: TestProfile::Fast,
            validation_mode: ValidationMode::Metadata,
        };
        let plan = build_test_plan(&config).expect("repository test plan should build");
        let (ordinal, case) = super::active_proof_verification_cases(&plan)
            .enumerate()
            .find(|(_, case)| {
                case.id.0 == "pass_proof_verification_contradiction_formula_constant_001"
            })
            .expect("exact Task-180 proof-verification case");
        let first = super::proof_verification::generate_case_vc(&workspace_root, case, ordinal)
            .expect("first exact Task-180 VC generation");
        let second = super::proof_verification::generate_case_vc(&workspace_root, case, ordinal)
            .expect("second exact Task-180 VC generation");
        assert_eq!(first, second);
        assert_eq!(first.debug_text(), second.debug_text());
        assert_eq!(
            first.debug_text(),
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../tests/snapshots/vc/pass_proof_verification_contradiction_formula_constant_001.vc_ir.snap"
            ))
        );
    }

    #[test]
    fn task31_admission_rejects_every_reserved_case_mismatch() {
        let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("workspace root")
            .to_path_buf();
        let config = DiscoveryConfig {
            workspace_root: workspace_root.clone(),
            tests_root: workspace_root.join("tests"),
            manifest_path: workspace_root.join("tests/coverage/spec_trace.toml"),
            profile: TestProfile::Fast,
            validation_mode: ValidationMode::Metadata,
        };
        let plan = build_test_plan(&config).expect("repository plan");
        let exact = plan
            .cases
            .iter()
            .find(|case| {
                case.id.0 == "pass_proof_verification_contradiction_formula_constant_001"
            })
            .expect("exact Task-180 case")
            .clone();
        let type_sidecar = plan
            .cases
            .iter()
            .find(|case| {
                case.id.0 == "pass_type_elaboration_contradiction_formula_constant_001"
            })
            .expect("unchanged type sidecar");
        assert!(!super::proof_verification::is_active_proof_verification(
            type_sidecar
        ));

        let mut variants = Vec::new();
        let mut wrong_stage = exact.clone();
        wrong_stage.expectation.stage = crate::Stage::TypeElaboration;
        variants.push(wrong_stage);
        let mut missing_tag = exact.clone();
        missing_tag.expectation.tags.clear();
        variants.push(missing_tag);
        let mut duplicate_tag = exact.clone();
        duplicate_tag
            .expectation
            .tags
            .push("active_proof_verification".to_owned());
        variants.push(duplicate_tag);
        let mut wrong_tag = exact.clone();
        wrong_tag.expectation.tags = vec!["active_type_elaboration".to_owned()];
        variants.push(wrong_tag);
        let mut wrong_phase = exact.clone();
        wrong_phase.expectation.expected_phase = Some(crate::PipelinePhase::Verification);
        variants.push(wrong_phase);
        let mut wrong_outcome = exact.clone();
        wrong_outcome.expectation.expected_outcome = crate::ExpectedOutcome::Fail;
        variants.push(wrong_outcome);
        let mut absent_snapshot = exact;
        absent_snapshot.expectation.snapshots = None;
        variants.push(absent_snapshot);

        for variant in variants {
            let mut mutated = plan.clone();
            mutated.cases = vec![variant];
            let diagnostics =
                super::proof_verification::validate_active_proof_verification_tags(
                    &workspace_root,
                    &mutated,
                );
            assert_eq!(
                diagnostics
                    .iter()
                    .filter(|diagnostic| {
                        diagnostic.code.0 == "E-PROOF-VERIFICATION-ACTIVE-GATE"
                    })
                    .count(),
                1,
                "{:#?}",
                mutated.cases[0]
            );
            assert_eq!(super::active_proof_verification_cases(&mutated).count(), 0);
        }
    }

    #[test]
    fn step5c2_proof_admission_and_inventory_fail_closed() {
        let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("workspace root")
            .to_path_buf();
        let config = DiscoveryConfig {
            workspace_root: workspace_root.clone(),
            tests_root: workspace_root.join("tests"),
            manifest_path: workspace_root.join("tests/coverage/spec_trace.toml"),
            profile: TestProfile::Fast,
            validation_mode: ValidationMode::Metadata,
        };
        let mut plan = build_test_plan(&config).expect("repository plan");
        let (id, source) = super::proof_verification::STEP5C2_PROOF_CASES[0];
        let exact = plan
            .cases
            .iter()
            .find(|case| case.id.0 == id)
            .expect("first Step 5C.2 proof case")
            .clone();
        assert!(super::proof_verification::is_active_proof_verification(
            &exact
        ));

        let mut duplicate_tag = exact.clone();
        duplicate_tag
            .expectation
            .tags
            .push("active_proof_verification".to_owned());
        assert!(!super::proof_verification::is_active_proof_verification(
            &duplicate_tag
        ));

        let mut unexpected_snapshot = exact.clone();
        unexpected_snapshot.expectation.snapshots = Some(PathBuf::from("unexpected.snap"));
        assert!(!super::proof_verification::is_active_proof_verification(
            &unexpected_snapshot
        ));

        let mut alias = exact.clone();
        alias.source_path = workspace_root.join(format!("alias/{source}"));
        assert!(alias.source_path.ends_with(source));
        plan.cases.push(alias);
        let diagnostics = super::proof_verification::validate_active_proof_verification_tags(
            &workspace_root,
            &plan,
        );
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic.code.0 == "E-PROOF-VERIFICATION-ACTIVE-GATE"
        }));

        let duplicate = plan
            .cases
            .iter()
            .find(|case| case.id.0 == super::proof_verification::STEP5C2_PROOF_CASES[1].0)
            .expect("second Step 5C.2 proof case")
            .clone();
        plan.cases.push(duplicate);
        let diagnostics = super::proof_verification::validate_active_proof_verification_tags(
            &workspace_root,
            &plan,
        );
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic.code.0 == "E-PROOF-VERIFICATION-STEP5C2-INVENTORY"
        }));

        let public_code_case = plan
            .cases
            .iter_mut()
            .find(|case| case.id.0 == id)
            .expect("Step 5C.2 proof case in mutable plan");
        public_code_case
            .expectation
            .diagnostic_codes
            .push("E-FORBIDDEN".to_owned());
        let diagnostics = super::proof_verification::validate_active_proof_verification_tags(
            &workspace_root,
            &plan,
        );
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic.code.0 == "E-PROOF-VERIFICATION-PUBLIC-DIAGNOSTIC-CODES"
        }));
    }

    #[test]
    fn step5c4_proof_admission_inventory_and_semantics_fail_closed() {
        let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("workspace root")
            .to_path_buf();
        let config = DiscoveryConfig {
            workspace_root: workspace_root.clone(),
            tests_root: workspace_root.join("tests"),
            manifest_path: workspace_root.join("tests/coverage/spec_trace.toml"),
            profile: TestProfile::Fast,
            validation_mode: ValidationMode::Metadata,
        };
        let plan = build_test_plan(&config).expect("repository plan");
        let id = "fail_proof_verification_mode_sethood_unprovable_001";
        let exact = plan
            .cases
            .iter()
            .find(|case| case.id.0 == id)
            .expect("Step 5C.4 proof case")
            .clone();
        assert!(super::proof_verification::is_active_proof_verification(
            &exact
        ));

        let mut variants = Vec::new();
        let mut missing_tag = exact.clone();
        missing_tag.expectation.tags.clear();
        variants.push(missing_tag);
        let mut duplicate_tag = exact.clone();
        duplicate_tag
            .expectation
            .tags
            .push("active_proof_verification".to_owned());
        variants.push(duplicate_tag);
        let mut wrong_stage = exact.clone();
        wrong_stage.expectation.stage = crate::Stage::TypeElaboration;
        variants.push(wrong_stage);
        let mut wrong_phase = exact.clone();
        wrong_phase.expectation.expected_phase = Some(crate::PipelinePhase::VcGeneration);
        variants.push(wrong_phase);
        let mut wrong_outcome = exact.clone();
        wrong_outcome.expectation.expected_outcome = crate::ExpectedOutcome::Pass;
        variants.push(wrong_outcome);
        let mut wrong_key = exact.clone();
        wrong_key.expectation.stable_detail_key = Some("wrong.key".to_owned());
        variants.push(wrong_key);
        for variant in variants {
            assert!(!super::proof_verification::is_active_proof_verification(
                &variant
            ));
            let mut mutated = plan.clone();
            *mutated
                .cases
                .iter_mut()
                .find(|case| case.id.0 == id)
                .expect("mutable Step 5C.4 proof case") = variant;
            assert!(super::proof_verification::validate_active_proof_verification_tags(
                &workspace_root,
                &mutated
            )
            .iter()
            .any(|diagnostic| diagnostic.code.0 == "E-PROOF-VERIFICATION-ACTIVE-GATE"));
        }

        let mut alias_plan = plan.clone();
        let mut alias = exact.clone();
        alias.source_path = workspace_root.join("alias").join(&alias.expectation.source);
        alias_plan.cases.push(alias);
        assert!(super::proof_verification::validate_active_proof_verification_tags(
            &workspace_root,
            &alias_plan
        )
        .iter()
        .any(|diagnostic| diagnostic.code.0 == "E-PROOF-VERIFICATION-ACTIVE-GATE"));

        let mut duplicate_plan = plan.clone();
        duplicate_plan.cases.push(exact.clone());
        assert!(super::proof_verification::validate_active_proof_verification_tags(
            &workspace_root,
            &duplicate_plan
        )
        .iter()
        .any(|diagnostic| diagnostic.code.0 == "E-PROOF-VERIFICATION-STEP5C4-INVENTORY"));
        let mut missing_plan = plan;
        missing_plan.cases.retain(|case| case.id.0 != id);
        assert!(super::proof_verification::validate_active_proof_verification_tags(
            &workspace_root,
            &missing_plan
        )
        .iter()
        .any(|diagnostic| diagnostic.code.0 == "E-PROOF-VERIFICATION-STEP5C4-INVENTORY"));

        let source = std::fs::read_to_string(&exact.source_path).expect("Step 5C.4 proof source");
        let (ast, module, shells, symbols) = task253_ast_from_source_text(&source, 504_020);
        assert!(super::type_elaboration::step5c4_mode_sethood_is_unprovable(
            &ast, &module, &shells, &symbols
        )
        .is_ok());
        let changed_kind = rebuild_surface_ast_replacing_kind(
            &ast,
            SurfaceNodeKind::ModeProperty,
            SurfaceNodeKind::CorrectnessCondition,
        );
        assert_eq!(changed_kind.token_texts(), ast.token_texts());
        assert!(super::type_elaboration::step5c4_mode_sethood_is_unprovable(
            &changed_kind,
            &module,
            &shells,
            &symbols
        )
        .is_err());
        let changed_source = source.replacen("TinyOf", "OtherTiny", 1);
        let (_, _, changed_shells, changed_symbols) =
            task253_ast_from_source_text(&changed_source, 504_021);
        assert!(super::type_elaboration::step5c4_mode_sethood_is_unprovable(
            &ast,
            &module,
            &changed_shells,
            &changed_symbols
        )
        .is_err());
        let object_radix = source.replacen("is set;\n  sethood", "is object;\n  sethood", 1);
        let (object_ast, object_module, object_shells, object_symbols) =
            task253_ast_from_source_text(&object_radix, 504_022);
        assert!(super::type_elaboration::step5c4_mode_sethood_is_unprovable(
            &object_ast,
            &object_module,
            &object_shells,
            &object_symbols
        )
        .is_err());
    }

    #[test]
    fn task31_snapshot_failures_and_report_projection_fail_closed() {
        let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("workspace root")
            .to_path_buf();
        let config = DiscoveryConfig {
            workspace_root: workspace_root.clone(),
            tests_root: workspace_root.join("tests"),
            manifest_path: workspace_root.join("tests/coverage/spec_trace.toml"),
            profile: TestProfile::Fast,
            validation_mode: ValidationMode::Metadata,
        };
        let plan = build_test_plan(&config).expect("repository plan");
        let (ordinal, case) = super::active_proof_verification_cases(&plan)
            .enumerate()
            .find(|(_, case)| {
                case.id.0 == "pass_proof_verification_contradiction_formula_constant_001"
            })
            .expect("exact Task-180 case");
        let vc = super::proof_verification::generate_case_vc(&workspace_root, case, ordinal)
            .expect("exact VC");
        let mut absent = case.clone();
        absent.expectation.snapshots = None;
        let absent_result = super::proof_verification::run_proof_verification_case(
            &workspace_root,
            &workspace_root.join("tests"),
            &absent,
            ordinal,
        );
        assert_eq!(
            absent_result.status,
            super::ProofVerificationCaseStatus::Failed
        );
        assert!(
            absent_result
                .failure
                .as_deref()
                .is_some_and(|failure| failure.contains("absent"))
        );

        static NEXT_VC31_TEMP_ID: std::sync::atomic::AtomicUsize =
            std::sync::atomic::AtomicUsize::new(0);
        let temp = std::env::temp_dir().join(format!(
            "mizar-test-vc31-snapshot-{}-{}",
            std::process::id(),
            NEXT_VC31_TEMP_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&temp).expect("temp directory");
        let mut missing = case.clone();
        missing.expectation.snapshots = Some(PathBuf::from("missing.snap"));
        let missing_result = super::proof_verification::run_proof_verification_case(
            &workspace_root,
            &temp,
            &missing,
            ordinal,
        );
        assert_eq!(
            missing_result.status,
            super::ProofVerificationCaseStatus::Failed
        );
        assert!(
            missing_result
                .failure
                .as_deref()
                .is_some_and(|failure| failure.contains("could not read"))
        );
        std::fs::create_dir_all(temp.join("unreadable.snap")).expect("unreadable directory");
        let mut unreadable = case.clone();
        unreadable.expectation.snapshots = Some(PathBuf::from("unreadable.snap"));
        let unreadable_result = super::proof_verification::run_proof_verification_case(
            &workspace_root,
            &temp,
            &unreadable,
            ordinal,
        );
        assert_eq!(
            unreadable_result.status,
            super::ProofVerificationCaseStatus::Failed
        );
        std::fs::write(temp.join("mismatch.snap"), "wrong\n").expect("mismatch baseline");
        let mut mismatch_plan = plan.clone();
        let mismatch_case = mismatch_plan
            .cases
            .iter_mut()
            .find(|candidate| candidate.id == case.id)
            .expect("exact case in cloned plan");
        mismatch_case.expectation.snapshots = Some(PathBuf::from("mismatch.snap"));
        let mismatch_report = super::run_proof_verification_plan(
            &workspace_root,
            &temp,
            &mismatch_plan,
        );
        assert_eq!(mismatch_report.results.len(), 23);
        let mismatch_result = mismatch_report
            .results
            .iter()
            .find(|result| result.id == case.id)
            .expect("exact Task-180 result");
        assert_eq!(
            mismatch_result.status,
            super::ProofVerificationCaseStatus::Failed
        );
        assert!(
            mismatch_result
                .failure
                .as_deref()
                .is_some_and(|failure| failure.contains("differed"))
        );
        assert!(mismatch_report.diagnostics.iter().any(|diagnostic| {
            diagnostic.code.0 == "E-PROOF-VERIFICATION-CASE"
                && diagnostic.detail_key
                    == "proof_verification.pass_proof_verification_contradiction_formula_constant_001"
        }));
        assert_eq!(vc.vcs().len(), 1);
        std::fs::remove_dir_all(temp).expect("remove temp directory");
    }

    #[test]
    fn repository_proof_verification_report_preserves_task180_and_adds_step5c2() {
        let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("workspace root")
            .to_path_buf();
        let config = DiscoveryConfig {
            workspace_root: workspace_root.clone(),
            tests_root: workspace_root.join("tests"),
            manifest_path: workspace_root.join("tests/coverage/spec_trace.toml"),
            profile: TestProfile::Fast,
            validation_mode: ValidationMode::Metadata,
        };
        let report = super::run_proof_verification_corpus(&config).expect("proof report");
        assert_eq!(report.results.len(), 23);
        let id = "fail_proof_verification_per_cases_incomplete_001";
        let plan = build_test_plan(&config).unwrap();
        let case = plan.cases.iter().find(|case| case.id.0 == id).unwrap();
        assert_eq!(case.expectation.stage, crate::Stage::ProofVerification);
        assert_eq!(case.expectation.expected_phase, Some(crate::PipelinePhase::Verification));
        assert!(super::is_active_proof_verification(case));
        assert!(!super::formula_statement::is_active_formula_statement(&workspace_root, case));
        assert_eq!(report.results.iter().find(|result| result.id.0 == id).unwrap().status,
            super::ProofVerificationCaseStatus::Passed);
        assert_eq!(report.passed_count(), 23);
        assert_eq!(report.failed_count(), 0);
        assert_eq!(report.error_count(), 0, "{:#?}", report.diagnostics);
    }

    #[test]
    fn step5c2_structure_receipts_are_deterministic_and_have_no_residual_vcs() {
        let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("workspace root")
            .to_path_buf();
        let config = DiscoveryConfig {
            workspace_root: workspace_root.clone(),
            tests_root: workspace_root.join("tests"),
            manifest_path: workspace_root.join("tests/coverage/spec_trace.toml"),
            profile: TestProfile::Fast,
            validation_mode: ValidationMode::Metadata,
        };
        let plan = build_test_plan(&config).expect("repository plan");

        for (id, _) in super::proof_verification::STEP5C2_PROOF_CASES {
            let (ordinal, case) = super::active_proof_verification_cases(&plan)
                .enumerate()
                .find(|(_, case)| case.id.0 == id)
                .expect("exact Step 5C.2 proof case");
            let first = super::proof_verification::normalize_structure_case(
                &workspace_root,
                case,
                ordinal,
            )
            .expect("first structure normalization");
            let second = super::proof_verification::normalize_structure_case(
                &workspace_root,
                case,
                ordinal,
            )
            .expect("second structure normalization");
            assert_eq!(first, second);
            assert_eq!(first.equality_count(), 2);
            assert_eq!(first.residual_vc_count(), 0);
            assert!(first.has_zero_residual_vcs());
        }
    }

    #[test]
    fn step5c2_public_normalizer_rejects_all_frozen_error_classes() {
        let source = normalizer_source();
        let pair = normalizer_definition(
            source,
            "Pair",
            0,
            Some(("value", SourceStructureType::Set)),
        );
        let diagnostic = normalizer_output(
            source,
            vec![pair.clone()],
            &[pair],
            vec![],
            vec![SourceStructureTerm::Constructor {
                application: None,
                structure: normalizer_symbol("Pair"),
                type_arguments: vec![],
                arguments: vec![],
                source_range: normalizer_range(source, 60, 70),
                source_ordinal: 0,
                recovered: false,
            }],
            vec![],
        );
        assert_eq!(
            SourceStructureCoreNormalizer::normalize(&diagnostic),
            Err(SourceStructureCoreNormalizationError::DiagnosticBearingOutput)
        );

        let external = normalizer_definition(source, "External", 0, None);
        let boxed = normalizer_definition(
            source,
            "Box",
            1,
            Some((
                "value",
                SourceStructureType::Structure {
                    symbol: normalizer_symbol("External"),
                    arguments: vec![],
                },
            )),
        );
        let malformed = normalizer_output(
            source,
            vec![boxed.clone()],
            &[external, boxed],
            vec![normalizer_variable(source, "a", 0)],
            vec![],
            vec![normalizer_claim(source, "a", "a")],
        );
        assert_eq!(
            SourceStructureCoreNormalizer::normalize(&malformed),
            Err(SourceStructureCoreNormalizationError::MalformedOutput)
        );

        let marker = normalizer_definition(source, "Marker", 0, None);
        let unequal = normalizer_output(
            source,
            vec![marker.clone()],
            &[marker],
            vec![
                normalizer_variable(source, "a", 0),
                normalizer_variable(source, "b", 1),
            ],
            vec![],
            vec![normalizer_claim(source, "a", "b")],
        );
        assert_eq!(
            SourceStructureCoreNormalizer::normalize(&unequal),
            Err(SourceStructureCoreNormalizationError::UnequalEquality)
        );

        let unsupported = normalizer_output(source, vec![], &[], vec![], vec![], vec![]);
        assert_eq!(
            SourceStructureCoreNormalizer::normalize(&unsupported),
            Err(SourceStructureCoreNormalizationError::UnsupportedShape)
        );
    }

    fn normalizer_source() -> SourceId {
        let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
            "mizar-session-build-snapshot-v1:{}",
            "7a".repeat(32)
        ))
        .expect("snapshot");
        InMemorySessionIdAllocator::new()
            .next_source_id(snapshot)
            .expect("source")
    }

    fn normalizer_module() -> ResolverModuleId {
        ResolverModuleId::new(PackageId::new("mizar-test"), ModulePath::new("normalizer"))
    }

    fn normalizer_symbol(name: &str) -> ResolverSymbolId {
        let module = normalizer_module();
        ResolverSymbolId::new(
            module.clone(),
            LocalSymbolId::new(name),
            FullyQualifiedName::new(format!("{}::{name}", module.path().as_str())),
        )
    }

    fn normalizer_variable_symbol(name: &str) -> ResolverSymbolId {
        let module = normalizer_module();
        ResolverSymbolId::new(
            module.clone(),
            LocalSymbolId::new(format!("step5c2/variable/{name}")),
            FullyQualifiedName::new(format!(
                "{}::step5c2::variable::{name}",
                module.path().as_str()
            )),
        )
    }

    const fn normalizer_range(source: SourceId, start: usize, end: usize) -> SourceRange {
        SourceRange {
            source_id: source,
            start,
            end,
        }
    }

    fn normalizer_definition(
        source: SourceId,
        name: &str,
        ordinal: usize,
        member: Option<(&str, SourceStructureType)>,
    ) -> SourceStructureDefinitionInput {
        let start = ordinal * 40;
        let members = member.into_iter().map(|(member, ty)| {
            SourceStructureMemberInput::new(
                normalizer_symbol(&format!("{name}/{member}")),
                member,
                member,
                SourceStructureMemberKind::Field,
                ty,
                normalizer_range(source, start + 10, start + 11),
                0,
                false,
            )
        });
        SourceStructureDefinitionInput::new(
            normalizer_symbol(name),
            name,
            vec![],
            members.collect(),
            normalizer_range(source, start, start + 30),
            ordinal,
            false,
        )
    }

    fn normalizer_env(
        source: SourceId,
        definitions: &[SourceStructureDefinitionInput],
    ) -> SymbolEnv {
        let module = normalizer_module();
        let mut symbols = SymbolIndex::new();
        let mut definitions_index = mizar_resolve::env::DefinitionIndex::new();
        let mut contributions = mizar_resolve::env::SourceContributionIndex::new();
        let contribution = contributions.insert(
            module.clone(),
            ContributionKind::LocalSource { source_id: source },
            SourceAnchor::Range(normalizer_range(source, 0, 1)),
        );
        for definition in definitions {
            let origin = SemanticOrigin::new(
                source,
                module.clone(),
                SourceAnchor::Range(definition.source_range()),
                vec![definition.source_ordinal() as u32],
            );
            symbols.insert(SymbolEntry::new(
                definition.symbol().clone(),
                SymbolKind::Structure,
                NamespacePath::new(module.path().as_str()),
                definition.spelling(),
                origin.clone(),
                contribution,
            ));
            definitions_index.insert(DefinitionShell::new(
                definition.symbol().clone(),
                DefinitionKind::Structure,
                origin,
                contribution,
            ));
            for member in definition.members() {
                let origin = SemanticOrigin::new(
                    source,
                    module.clone(),
                    SourceAnchor::Range(member.source_range()),
                    vec![
                        definition.source_ordinal() as u32,
                        member.source_ordinal() as u32,
                    ],
                );
                symbols.insert(SymbolEntry::new(
                    member.symbol().clone(),
                    SymbolKind::Selector,
                    NamespacePath::new(module.path().as_str()),
                    member.resolver_spelling(),
                    origin.clone(),
                    contribution,
                ));
                definitions_index.insert(DefinitionShell::new(
                    member.symbol().clone(),
                    DefinitionKind::Selector,
                    origin,
                    contribution,
                ));
            }
        }
        SymbolEnv::new(
            module,
            SymbolEnvIndexes {
                symbols,
                definitions: definitions_index,
                contributions,
                ..SymbolEnvIndexes::default()
            },
        )
    }

    fn normalizer_variable(
        source: SourceId,
        name: &str,
        ordinal: usize,
    ) -> SourceStructureVariableInput {
        SourceStructureVariableInput::new(
            normalizer_variable_symbol(name),
            name,
            SourceStructureType::Set,
            normalizer_range(source, 80 + ordinal, 81 + ordinal),
            ordinal,
            false,
        )
    }

    fn normalizer_term(
        source: SourceId,
        name: &str,
        start: usize,
        ordinal: usize,
    ) -> SourceStructureTerm {
        SourceStructureTerm::Variable {
            symbol: normalizer_variable_symbol(name),
            spelling: name.to_owned(),
            source_range: normalizer_range(source, start, start + 1),
            source_ordinal: ordinal,
            recovered: false,
        }
    }

    fn normalizer_claim(source: SourceId, left: &str, right: &str) -> SourceStructureClaimInput {
        let proposition = SourceStructureEqualityInput::new(
            normalizer_term(source, left, 110, 0),
            normalizer_term(source, right, 112, 1),
            normalizer_range(source, 108, 114),
            0,
            false,
        );
        let conclusion = SourceStructureEqualityInput::new(
            normalizer_term(source, left, 130, 2),
            normalizer_term(source, left, 132, 3),
            normalizer_range(source, 128, 134),
            1,
            false,
        );
        SourceStructureClaimInput::new(
            proposition,
            vec![conclusion],
            normalizer_range(source, 100, 140),
            0,
            false,
        )
    }

    fn normalizer_output(
        source: SourceId,
        definitions: Vec<SourceStructureDefinitionInput>,
        resolver_definitions: &[SourceStructureDefinitionInput],
        variables: Vec<SourceStructureVariableInput>,
        terms: Vec<SourceStructureTerm>,
        claims: Vec<SourceStructureClaimInput>,
    ) -> SourceStructureSemanticsOutput {
        SourceStructureSemanticsChecker::check(
            SourceStructureProgramInput::new(
                source,
                normalizer_module(),
                definitions,
                vec![],
                variables,
                terms,
                claims,
            ),
            &normalizer_env(source, resolver_definitions),
        )
        .expect("checker output")
    }
