use super::*;
use mizar_atp::translator::translate_source_sequent;
use mizar_core::core_ir::{
    CoreFormulaKind, CoreIr, CoreItemKind, CoreProofStatus, CoreProvenance, CoreProvenancePhase,
    CoreSourceAnchor, CoreTermKind, CoreVarId,
};

const TRANSITIVITY: &str =
    "theorem SubsetTrans: for X, Y, Z being set st X c= Y & Y c= Z holds X c= Z by SubsetDef;";
const CHECKER_REFUSAL: &str = "subset.source.unsupported_or_inconsistent";

fn original_source() -> String {
    format!(
        "{}\n{TRANSITIVITY}\n",
        fs::read_to_string(foundation_2026_root().join("foundation/src/subset.miz")).unwrap()
    )
}

#[test]
fn subset_sequent_preserves_primitive_guards_and_source_occurrences() {
    let output = subset_sequent_frontend(TRANSITIVITY);
    with_subset_sequent(&output, |check, core, vcs| {
        let primitive = mizar_resolve::resolved_ast::BuiltinId::language_core("in").unwrap();
        assert_eq!(check.membership(), &primitive);
        let types = check
            .bindings()
            .map(|(_, _, ty, _)| ty.clone())
            .collect::<Vec<_>>();
        let set = mizar_resolve::resolved_ast::BuiltinId::language_core("set").unwrap();
        let object = mizar_resolve::resolved_ast::BuiltinId::language_core("object").unwrap();
        assert_eq!(
            types,
            [
                set.clone(),
                set.clone(),
                object.clone(),
                set.clone(),
                set.clone(),
                set.clone()
            ]
        );
        assert_eq!(
            core.proofs().iter().next().unwrap().1.status,
            CoreProofStatus::PendingAutomaticProof
        );
        assert_eq!(core.definitions().len(), 1);
        assert_eq!(vcs.vcs().len(), 1);
        assert_eq!(vcs.vcs()[0].premises.len(), 1);
        for (id, term) in core.terms().iter() {
            assert_eq!(core.source_map().term_sources.get(&id), Some(&term.source));
        }
        let mut membership_operands = Vec::new();
        for (id, formula) in core.formulas().iter() {
            assert_eq!(
                core.source_map().formula_sources.get(&id),
                Some(&formula.source)
            );
            if let CoreFormulaKind::Membership { element, set } = formula.kind {
                assert!(
                    formula
                        .source
                        .provenance
                        .iter()
                        .any(|origin| origin.key.as_str() == primitive.as_str())
                );
                let variable = |term| match core.terms().get(term).unwrap().kind {
                    CoreTermKind::Var(variable) => variable.index(),
                    _ => panic!("source membership operand was not a checked variable"),
                };
                membership_operands.push([variable(element), variable(set)]);
            }
        }
        assert_eq!(membership_operands, [[2, 0], [2, 1]]);
        // An independent logical oracle checks the complete graph, including binder guards.
        fn shape(core: &CoreIr, id: mizar_core::core_ir::CoreFormulaId) -> String {
            let var = |term| match core.terms().get(term).unwrap().kind {
                CoreTermKind::Var(var) => var.index().to_string(),
                _ => panic!("expected scoped variable"),
            };
            let child = |id| shape(core, id);
            match &core.formulas().get(id).unwrap().kind {
                CoreFormulaKind::Membership { element, set } => {
                    format!("in({},{})", var(*element), var(*set))
                }
                CoreFormulaKind::Atom { args, .. } => format!(
                    "subset({})",
                    args.iter().map(|id| var(*id)).collect::<Vec<_>>().join(",")
                ),
                CoreFormulaKind::TypePred { subject, ty } => {
                    let name = if ty.as_str()
                        == mizar_resolve::resolved_ast::BuiltinId::language_core("set")
                            .unwrap()
                            .as_str()
                    {
                        "set"
                    } else {
                        assert_eq!(
                            ty.as_str(),
                            mizar_resolve::resolved_ast::BuiltinId::language_core("object")
                                .unwrap()
                                .as_str()
                        );
                        "object"
                    };
                    format!("{name}({})", var(*subject))
                }
                CoreFormulaKind::And(ids) => format!(
                    "and({})",
                    ids.iter()
                        .map(|id| child(*id))
                        .collect::<Vec<_>>()
                        .join(",")
                ),
                CoreFormulaKind::Implies {
                    premise,
                    conclusion,
                } => format!("implies({},{})", child(*premise), child(*conclusion)),
                CoreFormulaKind::Iff { left, right } => {
                    format!("iff({},{})", child(*left), child(*right))
                }
                CoreFormulaKind::Forall { binders, body } => format!(
                    "all[{}]({})",
                    binders
                        .iter()
                        .map(|b| format!("{}:{}", b.var.index(), child(b.ty_guard.unwrap())))
                        .collect::<Vec<_>>()
                        .join(","),
                    child(*body)
                ),
                other => panic!("unexpected logical shape: {other:?}"),
            }
        }
        let seed = core.obligation_seeds().iter().next().unwrap().1;
        assert_eq!(
            shape(core, seed.context[0]),
            concat!(
                "all[0:set(0),1:set(1)](implies(and(set(0),set(1)),",
                "iff(subset(0,1),all[2:object(2)](implies(object(2),implies(in(2,0),in(2,1)))))))"
            )
        );
        assert_eq!(
            shape(core, seed.goal.unwrap()),
            concat!(
                "all[3:set(3),4:set(4),5:set(5)](implies(and(set(3),set(4),set(5)),",
                "implies(and(subset(3,4),subset(4,5)),subset(3,5))))"
            )
        );
        let definition = core.definitions().iter().next().unwrap().1;
        let mizar_core::core_ir::DefinitionBody::Formula(body) = &definition.body else {
            panic!()
        };
        assert_eq!(
            shape(core, *body),
            "all[2:object(2)](implies(object(2),implies(in(2,0),in(2,1))))"
        );
        assert!(core.formulas().iter().all(|(_, f)| !matches!(&f.kind,
            CoreFormulaKind::Atom { predicate, .. } if predicate != check.symbols().0)));

        use mizar_atp::problem::*;
        let atom = |name: &str, args: &[usize]| {
            AtpFormulaTree::Atom(AtpAtom::new(
                name,
                args.iter()
                    .map(|v| AtpTerm::Variable(AtpSymbolName::new(format!("binding:{v}"))))
                    .collect(),
            ))
        };
        let imp = |a, b| AtpFormulaTree::Implies(Box::new(a), Box::new(b));
        let all = |vars: &[usize], body| AtpFormulaTree::Forall {
            binders: vars
                .iter()
                .map(|v| AtpBinder::new(format!("binding:{v}"), None))
                .collect(),
            body: Box::new(body),
        };
        let predicate = format!("{:?}", check.symbols().0);
        let inner = all(
            &[2],
            imp(
                atom(object.as_str(), &[2]),
                imp(
                    atom(primitive.as_str(), &[2, 0]),
                    atom(primitive.as_str(), &[2, 1]),
                ),
            ),
        );
        let application = atom(&predicate, &[0, 1]);
        let expected_definition = all(
            &[0, 1],
            imp(
                AtpFormulaTree::And(vec![atom(set.as_str(), &[0]), atom(set.as_str(), &[1])]),
                AtpFormulaTree::And(vec![
                    imp(application.clone(), inner.clone()),
                    imp(inner, application),
                ]),
            ),
        );
        let expected_goal = all(
            &[3, 4, 5],
            imp(
                AtpFormulaTree::And(vec![
                    atom(set.as_str(), &[3]),
                    atom(set.as_str(), &[4]),
                    atom(set.as_str(), &[5]),
                ]),
                imp(
                    AtpFormulaTree::And(vec![atom(&predicate, &[3, 4]), atom(&predicate, &[4, 5])]),
                    atom(&predicate, &[3, 5]),
                ),
            ),
        );
        let problem =
            translate_source_sequent(check, core, vcs, subset_atp_profile(), None).unwrap();
        assert_eq!(problem.axioms().len(), 1);
        assert_eq!(problem.axioms()[0].formula(), Some(&expected_definition));
        assert_eq!(problem.conjecture().formula(), Some(&expected_goal));
        assert_eq!(problem.provenance().len(), 3);
        let premise = &problem.provenance()[1];
        let goal = &problem.provenance()[2];
        assert_eq!(problem.axioms()[0].provenance(), premise.id());
        assert_eq!(problem.conjecture().provenance(), goal.id());
        assert_eq!(
            premise.source(),
            &AtpSourceRef::CitedPremise(AtpSourceBinding::new(format!(
                "{:?};context:{:?};formula:{:?}",
                check.symbols().0,
                vcs.vcs()[0].local_context.entries()[0].id,
                seed.context[0]
            )))
        );
        assert_eq!(
            goal.source(),
            &AtpSourceRef::GeneratedVcFact(AtpSourceBinding::new(format!(
                "{:?};goal:{:?}",
                vcs.vcs()[0].id,
                seed.goal.unwrap()
            )))
        );
        assert!(premise.payload().as_str().ends_with(&format!(
            "role=positive-cited-definition;formula={:?}",
            seed.context[0]
        )));
        assert!(goal.payload().as_str().ends_with(&format!(
            "role=conjecture-negated-by-backend;formula={:?}",
            seed.goal.unwrap()
        )));
    })
    .unwrap();
}

#[test]
fn subset_sequent_refuses_competition_and_wrong_static_operands_before_search() {
    use mizar_frontend::{
        lexical_env::LexicalEnvironmentDiagnosticCode, lexing::LexingDiagnosticKind,
        orchestration::DiagnosticCode,
    };
    use mizar_lexer::ScopeSkeletonDiagnosticCode;

    let source = original_source();
    for (name, text) in [
        (
            "parameter-type",
            source.replace("let X, Y be set", "let X, Y be object"),
        ),
        (
            "inner-type",
            source.replace("x being object", "x being set"),
        ),
        (
            "theorem-type",
            source.replace("Z being set", "Z being object"),
        ),
        ("operand-reversal", source.replace("x in X", "X in x")),
        (
            "foreign-substitution",
            source.replace("holds X c= Z", "holds Foreign c= Z"),
        ),
    ] {
        let output = subset_sequent_source_frontend(&text);
        assert!(
            output.diagnostics.is_empty(),
            "{name}: {:?}",
            output.diagnostics
        );
        let error = with_subset_sequent(&output, |_, _, _| ()).unwrap_err();
        assert_eq!(error, CHECKER_REFUSAL, "{name}");
    }
    // EN04 scope rules/15.10: duplicate names are a Frontend error.
    let duplicate =
        subset_sequent_source_frontend(&source.replace("X, Y, Z being", "X, Y, Y being"));
    assert!(duplicate.diagnostics.iter().any(|diagnostic| {
        diagnostic.code
            == DiagnosticCode::Lexing(LexingDiagnosticKind::ScopeSkeleton(
                ScopeSkeletonDiagnosticCode::DuplicateBindingName,
            ))
    }));
    assert_eq!(
        with_subset_sequent(&duplicate, |_, _, _| ()).unwrap_err(),
        "invalid edition-bound frontend"
    );
    for (expected, text) in [
        ("resolver.SameSignatureDefinitionConflict", source.replace("theorem SubsetTrans", "definition let A, B be set; pred Competing: A c= B means A = B; end; theorem SubsetTrans")),
        (CHECKER_REFUSAL, source.replace("theorem SubsetTrans", "definition let a, A be set; pred ForeignMembership: a in A means a = a; end; theorem SubsetTrans")),
    ] {
        let output = subset_sequent_source_frontend(&text);
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        assert_eq!(with_subset_sequent(&output, |_, _, _| ()).unwrap_err(), expected);
    }
    let imported = subset_sequent_source_frontend(&format!("import core as Foreign;\n{source}"));
    assert!(imported.diagnostics.iter().any(|diagnostic| {
        diagnostic.code
            == DiagnosticCode::LexicalEnvironment(
                LexicalEnvironmentDiagnosticCode::UnresolvedImport,
            )
    }));
    assert_eq!(
        with_subset_sequent(&imported, |_, _, _| ()).unwrap_err(),
        "invalid edition-bound frontend"
    );
}

#[test]
fn subset_sequent_citation_and_alpha_controls_keep_exact_context() {
    let missing = subset_sequent_frontend(&TRANSITIVITY.replace(" by SubsetDef", ""));
    with_subset_sequent(&missing, |check, core, vcs| {
        assert!(!check.cited());
        assert!(
            core.obligation_seeds()
                .iter()
                .next()
                .unwrap()
                .1
                .context
                .is_empty()
        );
        assert!(vcs.vcs()[0].premises.is_empty());
        assert!(
            translate_source_sequent(check, core, vcs, subset_atp_profile(), None)
                .unwrap()
                .axioms()
                .is_empty()
        );
    })
    .unwrap();
    let wrong =
        subset_sequent_frontend(&TRANSITIVITY.replace("by SubsetDef", "by ForeignDefinition"));
    assert!(wrong.diagnostics.is_empty());
    assert_eq!(
        with_subset_sequent(&wrong, |_, _, _| ()).unwrap_err(),
        CHECKER_REFUSAL
    );

    let source = original_source();
    let renamed = source
        .replace('X', "Alpha")
        .replace('Y', "Beta")
        .replace('Z', "Gamma")
        .replace(" x", " element");
    let mut expected_shape = None;
    for text in [
        source.clone(),
        renamed,
        format!(":: harmless layout\n{source}"),
    ] {
        let output = subset_sequent_source_frontend(&text);
        let shape = with_subset_sequent(&output, |check, core, vcs| {
            assert_eq!(
                mizar_core::source_sequent::lower_source_sequent(check).unwrap(),
                *core
            );
            let first =
                translate_source_sequent(check, core, vcs, subset_atp_profile(), None).unwrap();
            let second =
                translate_source_sequent(check, core, vcs, subset_atp_profile(), None).unwrap();
            assert_eq!(first, second);
            assert_eq!(first.axioms().len(), 1);
            check
                .formulas()
                .map(|(_, kind, _, children, args)| (kind, children.to_vec(), args.to_vec()))
                .collect::<Vec<_>>()
        })
        .unwrap();
        if let Some(expected) = &expected_shape {
            assert_eq!(&shape, expected);
        } else {
            expected_shape = Some(shape);
        }
    }
}

#[test]
fn subset_sequent_replay_refuses_source_root_sign_binding_and_context_mutations() {
    let output = subset_sequent_frontend(TRANSITIVITY);
    with_subset_sequent(&output, |check, core, vcs| {
        let membership = core
            .formulas()
            .iter()
            .filter_map(|(id, formula)| {
                matches!(formula.kind, CoreFormulaKind::Membership { .. }).then_some(id)
            })
            .collect::<Vec<_>>();
        let first_term = core.terms().iter().next().unwrap().0;
        for mutation in 0..8 {
            let mut parts = subset_core_parts(core);
            match mutation {
                0 => {
                    let term = parts.terms.get_mut(first_term).unwrap();
                    let CoreSourceAnchor::SourceRange(range) = &mut term.source.anchor else {
                        panic!("source occurrence required");
                    };
                    range.start += 1;
                    parts
                        .source_map
                        .term_sources
                        .insert(first_term, term.source.clone());
                }
                1 => {
                    let formula = parts.formulas.get_mut(membership[0]).unwrap();
                    formula.source.provenance = vec![CoreProvenance::new(
                        CoreProvenancePhase::Checker,
                        "foreign primitive root",
                    )];
                    parts
                        .source_map
                        .formula_sources
                        .insert(membership[0], formula.source.clone());
                }
                2 => {
                    let CoreFormulaKind::Membership { element, set } =
                        &mut parts.formulas.get_mut(membership[0]).unwrap().kind
                    else {
                        unreachable!();
                    };
                    std::mem::swap(element, set);
                }
                3 => {
                    parts.formulas.get_mut(membership[1]).unwrap().kind =
                        CoreFormulaKind::Not(membership[0])
                }
                4 => {
                    parts.terms.get_mut(first_term).unwrap().kind =
                        CoreTermKind::Var(CoreVarId::new(0))
                }
                5 => {
                    let (_, seed) = parts.obligation_seeds.iter_mut().next().unwrap();
                    seed.context.push(seed.goal.unwrap());
                }
                6 => parts
                    .items
                    .iter_mut()
                    .find(|(_, item)| item.kind == CoreItemKind::Theorem)
                    .unwrap()
                    .1
                    .dependencies
                    .clear(),
                7 => {
                    let (id, item) = parts
                        .items
                        .iter_mut()
                        .find(|(_, item)| item.kind == CoreItemKind::Theorem)
                        .unwrap();
                    item.source.provenance.clear();
                    parts
                        .source_map
                        .item_sources
                        .insert(id, item.source.clone());
                }
                _ => unreachable!(),
            }
            let changed = CoreIr::try_new(parts).unwrap_or_else(|error| {
                panic!("mutation {mutation} must remain structurally valid: {error}")
            });
            if matches!(mutation, 0 | 1 | 6 | 7) {
                assert!(
                    core.formulas()
                        .iter()
                        .zip(changed.formulas().iter())
                        .all(|((_, original), (_, changed))| original.kind == changed.kind),
                    "provenance-only controls preserve the printed formula"
                );
            }
            let error = translate_source_sequent(check, &changed, vcs, subset_atp_profile(), None)
                .unwrap_err();
            assert!(
                error.contains("invalid_source_correspondence"),
                "mutation {mutation}: {error}"
            );
        }
        // Keep genuine Core unchanged: these controls must reach the VC replay check.
        use mizar_vc::vc_ir::*;
        for mutation in 0..2 {
            let mut changed_vcs = vcs.vcs().to_vec();
            let vc = &mut changed_vcs[0];
            if mutation == 0 {
                let mut entries = vc.local_context.entries().to_vec();
                let mut forged = entries[0].clone();
                forged.id = ContextEntryId::new(1);
                forged.sort_key =
                    CanonicalSortKey::new(format!("{}~forged", forged.sort_key.as_str()));
                forged.formula = Some(vc.goal);
                entries.push(forged);
                vc.local_context =
                    LocalContext::try_new(entries, vc.local_context.policy_inputs().to_vec())
                        .unwrap();
                vc.premises
                    .push(PremiseRef::LocalContext(ContextEntryId::new(1)));
            } else {
                // Printed formulas, references and premises stay unchanged.
                vc.source.primary.provenance.push(CoreProvenance::new(
                    CoreProvenancePhase::Checker,
                    "forged-negative-cited-definition",
                ));
            }
            let changed = VcSet::try_new(VcSetParts {
                schema_version: vcs.schema_version().clone(),
                snapshot: vcs.snapshot(),
                source: vcs.source(),
                module: vcs.module().clone(),
                generated_formulas: vcs.generated_formulas().to_vec(),
                vcs: changed_vcs,
                seed_accounting: vcs.seed_accounting().to_vec(),
            })
            .unwrap();
            let mut launches = 0;
            let error = translate_source_sequent(check, core, &changed, subset_atp_profile(), None)
                .map(|problem| {
                    launches += 1;
                    subset_vampire(&problem)
                })
                .unwrap_err();
            assert!(
                error.contains("invalid_source_correspondence"),
                "VC mutation {mutation}: {error}"
            );
            assert_eq!(launches, 0);
        }
    })
    .unwrap();
}

// Keep the actual disk source alive through edition-bound intake.
struct SubsetSourceFixture {
    output: mizar_frontend::orchestration::FrontendOutput<mizar_syntax::SurfaceAst>,
    witness: Option<mizar_frontend::orchestration::CommentMetadata>,
    root: PathBuf,
}
impl std::ops::Deref for SubsetSourceFixture {
    type Target = mizar_frontend::orchestration::FrontendOutput<mizar_syntax::SurfaceAst>;
    fn deref(&self) -> &Self::Target {
        &self.output
    }
}
impl Drop for SubsetSourceFixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root)
            .unwrap_or_else(|error| panic!("{}: {error}", self.root.display()));
    }
}

fn subset_sequent_frontend(client: &str) -> SubsetSourceFixture {
    let original =
        fs::read_to_string(foundation_2026_root().join("foundation/src/subset.miz")).unwrap();
    subset_sequent_source_frontend(&format!("{original}\n{client}\n"))
}

fn subset_sequent_source_frontend(text: &str) -> SubsetSourceFixture {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let ordinal = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let root = scratch_from(&foundation_2026_root(), &format!("m-seq-{ordinal}"));
    let resolved = packages(&root);
    let package = resolved.first_key_value().unwrap().1;
    let path = package.root.join("src/subset.miz");
    fs::write(&path, text).unwrap();
    let loader = DiskSourceLoader::new(&package.root);
    let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        "73".repeat(32)
    ))
    .unwrap();
    let source = mizar_frontend::source::source_unit_from_loaded(
        mizar_session::SourceLoader::load(
            &loader,
            snapshot,
            SourceInput {
                package_id: package.package_id.clone(),
                module_path: ModulePath::new("subset"),
                normalized_path: normalize_source_path(&package.root, &path).unwrap(),
                edition: package.edition.clone(),
                origin: SourceOriginInput::Disk { path: path.clone() },
            },
            &InMemorySessionIdAllocator::new(),
        )
        .unwrap(),
        path,
    );
    let (output, witness) = Frontend::new(
        FrontendSourceLoader::new(loader),
        NoImports,
        MizarParserSeam,
    )
    .run_loaded_with_comment_metadata(source, text)
    .unwrap();
    assert!(witness.is_some());
    SubsetSourceFixture {
        output,
        witness,
        root,
    }
}

#[test]
fn subset_sequent_real_source_fixture() {
    let output = subset_sequent_frontend(TRANSITIVITY);
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    with_subset_sequent(&output, |checked, core, vcs| {
        assert_eq!(checked.source().module().path().as_str(), "subset");
        assert_eq!(checked.parameters().len(), 2);
        assert_eq!(checked.bindings().count(), 6);
        assert!(checked.cited());
        assert_eq!(core.definitions().len(), 1);
        assert_eq!(vcs.vcs()[0].premises.len(), 1);
        let structural = mizar_resolve::resolved_ast::SurfaceResolvedArena::lower(
            output.ast.as_ref().unwrap(),
            checked.source().module(),
        )
        .unwrap();
        assert!(structural.source_context().is_none());
        let ast = output.ast.as_ref().unwrap();
        let shells =
            mizar_resolve::declarations::DeclarationShellCollector::new(ast, structural.module())
                .collect();
        let symbols = mizar_resolve::symbols::SignatureProjectionExtractor::new(
            ast,
            &shells,
            mizar_resolve::env::NamespacePath::new("subset"),
        )
        .collect(structural.module());
        assert_eq!(
            mizar_checker::source_sequent::check_source_sequent(&structural, symbols.env())
                .unwrap_err(),
            CHECKER_REFUSAL
        );
    })
    .unwrap();
    fs::write(
        &output.source.file_path,
        format!("{}\n:: changed after parsing\n", output.source.source_text),
    )
    .unwrap();
    assert_eq!(
        with_subset_sequent(&output, |_, _, _| ()).unwrap_err(),
        "stale or foreign source context"
    );
}

fn subset_atp_profile() -> mizar_atp::problem::LogicProfile {
    use mizar_atp::problem::*;
    LogicProfile::try_new(
        "subset-sequent",
        LogicFragment::Fof,
        EqualitySupport::Supported,
        QuantifierPolicy::FirstOrder,
        SoftTypeStrategy::ScopedGuardPredicates,
        NativePropertySupport::Unsupported,
        [ConcreteFormat::Tptp].into(),
    )
    .unwrap()
}

fn with_subset_sequent<T>(
    output: &SubsetSourceFixture,
    consume: impl FnOnce(
        &mizar_checker::source_sequent::SourceSequentCheck<'_>,
        &mizar_core::core_ir::CoreIr,
        &mizar_vc::vc_ir::VcSet,
    ) -> T,
) -> Result<T, String> {
    use mizar_resolve::{
        declarations::DeclarationShellCollector, env::NamespacePath,
        resolved_ast::SurfaceResolvedArena, symbols::SignatureProjectionExtractor,
    };
    assert!(output.witness.as_ref().unwrap().matches_output(output));
    let source = SurfaceResolvedArena::lower_edition_bound_frontend(
        output,
        Some(&output.source),
        output.witness.as_ref(),
    )?;
    let ast = output.ast.as_ref().ok_or("missing subset AST")?;
    let shells = DeclarationShellCollector::new(ast, source.module()).collect();
    let symbols = SignatureProjectionExtractor::new(ast, &shells, NamespacePath::new("subset"))
        .collect(source.module());
    match symbols.diagnostics() {
        [] => {}
        [diagnostic] => return Err(format!("resolver.{:?}", diagnostic.class())),
        diagnostics => panic!("unexpected symbol diagnostics: {diagnostics:?}"),
    }
    let checked = mizar_checker::source_sequent::check_source_sequent(&source, symbols.env())?;
    let core = mizar_core::source_sequent::lower_source_sequent(&checked)?;
    let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        "73".repeat(32)
    ))
    .unwrap();
    let vcs = mizar_vc::generator::generate_source_theorem_vcs(
        &core,
        snapshot,
        &mizar_vc::vc_ir::GenerationSchemaVersion::new("m-seq"),
        &mizar_vc::vc_ir::VcSchemaVersion::new("m-seq"),
    )?;
    Ok(consume(&checked, &core, &vcs))
}

fn subset_core_parts(core: &mizar_core::core_ir::CoreIr) -> mizar_core::core_ir::CoreIrParts {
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

#[test]
fn subset_sequent_real_atp_and_missing_inclusion() {
    use mizar_atp::translator::translate_source_sequent;
    let client =
        "theorem SubsetTrans: for X, Y, Z being set st X c= Y & Y c= Z holds X c= Z by SubsetDef;";
    for (client, theorem) in [
        (client.to_owned(), true),
        (client.replace(" & Y c= Z", ""), false),
    ] {
        let output = subset_sequent_frontend(&client);
        assert!(output.diagnostics.is_empty());
        with_subset_sequent(&output, |check, core, vcs| {
            let problem =
                translate_source_sequent(check, core, vcs, subset_atp_profile(), None).unwrap();
            assert_eq!(problem.axioms().len(), 1);
            assert_eq!(
                problem,
                translate_source_sequent(check, core, vcs, subset_atp_profile(), None).unwrap()
            );
            let result = subset_vampire(&problem);
            let stdout = String::from_utf8_lossy(result.stdout().retained_bytes());
            assert!(
                !result.stdout().truncated() && !result.stdout().incomplete(),
                "Vampire stdout incomplete: {} total bytes",
                result.stdout().total_bytes()
            );
            assert!(
                result
                    .version_record()
                    .is_some_and(|record| record.success()),
                "{:?}",
                result.version_record()
            );
            assert!(
                result.exit_status().is_some_and(|status| status.success())
                    && result.child_reaped()
            );
            println!(
                "subset theorem={theorem}: {}",
                stdout
                    .lines()
                    .find(|line| line.contains("SZS status"))
                    .unwrap_or("missing SZS status")
            );
            assert!(
                stdout.contains(if theorem {
                    "SZS status Theorem"
                } else {
                    "SZS status CounterSatisfiable"
                }) || (!theorem && stdout.contains("SZS status Satisfiable")),
                "{}",
                stdout.chars().take(2000).collect::<String>()
            );
            // Raw search output cannot become a Kernel-accepted candidate.
            assert!(result.candidate_evidence().is_none());
        })
        .unwrap();
    }
}

#[test]
fn subset_sequent_complete_budget_precedes_backend_launch() {
    use mizar_atp::translator::translate_source_sequent;
    use mizar_vc::vc_ir::ProofHint;
    let output = subset_sequent_frontend(
        "theorem SubsetTrans: for X, Y, Z being set st X c= Y & Y c= Z holds X c= Z by SubsetDef;",
    );
    with_subset_sequent(&output, |check, core, vcs| {
        let mut hint = ProofHint {
            citations: vec![],
            unfold_requests: vec![],
            premise_restrictions: vec![],
            solver: None,
            max_axioms: Some(0),
            timeout: None,
            computation: None,
            provenance: vec![],
        };
        let mut launches = 0;
        let rejected =
            translate_source_sequent(check, core, vcs, subset_atp_profile(), Some(&hint));
        let rejected = rejected.map(|problem| {
            launches += 1;
            subset_vampire(&problem)
        });
        assert!(rejected.unwrap_err().contains("E0321"));
        assert_eq!(launches, 0);
        hint.max_axioms = Some(1);
        let accepted =
            translate_source_sequent(check, core, vcs, subset_atp_profile(), Some(&hint)).unwrap();
        assert_eq!(accepted.axioms().len(), 1);
        assert_eq!(
            accepted.axioms(),
            translate_source_sequent(check, core, vcs, subset_atp_profile(), None)
                .unwrap()
                .axioms()
        );
    })
    .unwrap();
}

#[test]
fn subset_sequent_scoped_profile_rejects_free_missing_and_shadowed_guards() {
    use mizar_atp::{problem::*, translator::translate_source_sequent};
    let output = subset_sequent_frontend(
        "theorem SubsetTrans: for X, Y, Z being set st X c= Y & Y c= Z holds X c= Z by SubsetDef;",
    );
    with_subset_sequent(&output, |check, core, vcs| {
        let problem =
            translate_source_sequent(check, core, vcs, subset_atp_profile(), None).unwrap();
        for fault in 0..4 {
            let mut tree = problem.conjecture().formula().unwrap().clone();
            let AtpFormulaTree::Forall { binders, body } = &mut tree else {
                panic!("missing quantified source goal");
            };
            match fault {
                0 => {
                    // binding:0 is declared for the definition, but outside this theorem's scope.
                    let AtpFormulaTree::Implies(_, conclusion) = body.as_mut() else {
                        panic!();
                    };
                    let AtpFormulaTree::Implies(_, goal) = conclusion.as_mut() else {
                        panic!();
                    };
                    let AtpFormulaTree::Atom(atom) = goal.as_ref() else {
                        panic!();
                    };
                    **goal = AtpFormulaTree::Atom(AtpAtom::new(
                        atom.predicate().clone(),
                        vec![
                            AtpTerm::Variable(AtpSymbolName::new("binding:0")),
                            atom.arguments()[1].clone(),
                        ],
                    ));
                }
                1 => {
                    let AtpFormulaTree::Implies(_, conclusion) = body.as_ref() else {
                        panic!();
                    };
                    *body = conclusion.clone();
                }
                2 => {
                    binders[1] = binders[0].clone();
                }
                _ => {
                    let shadowed = binders[0].clone();
                    let variable = AtpTerm::Variable(shadowed.variable().clone());
                    **body = AtpFormulaTree::Implies(
                        Box::new(AtpFormulaTree::And(
                            binders
                                .iter()
                                .map(|binder| {
                                    AtpFormulaTree::Atom(AtpAtom::new(
                                        check.bindings().next().unwrap().2.as_str(),
                                        vec![AtpTerm::Variable(binder.variable().clone())],
                                    ))
                                })
                                .collect(),
                        )),
                        Box::new(AtpFormulaTree::Forall {
                            binders: vec![shadowed],
                            body: Box::new(AtpFormulaTree::Implies(
                                Box::new(AtpFormulaTree::Atom(AtpAtom::new(
                                    check.bindings().next().unwrap().2.as_str(),
                                    vec![variable],
                                ))),
                                body.clone(),
                            )),
                        }),
                    );
                }
            }
            let result = AtpProblem::try_new(AtpProblemParts {
                vc_id: problem.vc_id(),
                target_binding: problem.target_binding().clone(),
                logic_profile: problem.logic_profile().clone(),
                expected_result: problem.expected_result(),
                declarations: problem.declarations().to_vec(),
                axioms: problem.axioms().to_vec(),
                conjecture: AtpFormula::new(
                    problem.conjecture().id(),
                    tree,
                    problem.conjecture().provenance(),
                ),
                type_context: problem.type_context().clone(),
                properties: problem.properties().to_vec(),
                symbol_map: problem.symbol_map().to_vec(),
                provenance: problem.provenance().to_vec(),
                diagnostics: vec![],
            });
            assert!(
                matches!(
                    result,
                    Err(AtpProblemError::UnsupportedProfileFeature {
                        feature: "scoped-guard sequent"
                    })
                ),
                "fault {fault}: {result:?}"
            );
        }
    })
    .unwrap();
}

fn subset_vampire(
    problem: &mizar_atp::problem::AtpProblem,
) -> mizar_atp::backend::BackendRunResult {
    use mizar_atp::{backend::*, problem::ConcreteFormat};
    use std::time::Duration;
    let encoded = EncodedBackendProblem::encode(problem, ConcreteFormat::Tptp).unwrap();
    let executable =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.tools/provers/vampire-4.9/vampire");
    assert!(executable.is_file(), "required genuine Vampire is missing");
    let profile = BackendProfile::new(
        BackendProfileId::new("subset-search").unwrap(),
        BackendKind::new("vampire").unwrap(),
        ConcreteFormat::Tptp,
    )
    .with_version_probe(
        BackendVersionProbe::new(
            &executable,
            vec!["--version".into()],
            Duration::from_secs(10),
        )
        .unwrap(),
    );
    let command = BackendCommand::new(
        &executable,
        [
            "--mode",
            "vampire",
            "--time_limit",
            "5",
            "--proof",
            "off",
            "--input_syntax",
            "tptp",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
    )
    .unwrap();
    run_backend(BackendRunInput::new(
        BackendRunId::new("subset-search").unwrap(),
        encoded,
        profile,
        command,
        BackendResourceLimits::new().with_wall_timeout(Duration::from_secs(10)),
        BackendIoMode::PrivateProblemFile,
        Default::default(),
    ))
}
