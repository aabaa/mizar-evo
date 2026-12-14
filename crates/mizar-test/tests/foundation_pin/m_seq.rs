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

#[test]
fn subset_sequent_development_artifact() {
    use mizar_artifact::{
        claim::{claim_closure_json, read_claim_closure},
        store::*,
    };
    use mizar_proof::{
        claim::{evaluate_source_sequent_claim, source_claim_identity},
        policy::VerifierPolicy,
    };
    let output = subset_sequent_frontend(TRANSITIVITY);
    with_subset_sequent(&output, |check, core, vcs| {
        let policy = VerifierPolicy::development().with_instance_search_limits(Some([4, 3, 0, 1]));
        let current = evaluate_source_sequent_claim(check, vcs.snapshot(), &policy).unwrap();
        let value = claim_closure_json(current.record()).unwrap();
        let path = PublishedArtifactPath::new("development/claim-closure.json").unwrap();
        let domain = artifact_hash_domain(
            mizar_artifact::claim::CLAIM_CLOSURE_SCHEMA_FAMILY,
            SchemaVersion::new(1, 0),
        );
        let written = write_published_artifact(&output.root, &path, &value, &domain, &[]).unwrap();
        let read = read_published_artifact(
            &output.root,
            &path,
            PublishedArtifactReadOptions {
                artifact_hash_domain: Some(&domain),
                expected_artifact_hash: Some(written.artifact_hash),
                ..Default::default()
            },
        )
        .unwrap();
        let json = canonical_json_bytes(&read.value);
        println!("development claim {}", std::str::from_utf8(&json).unwrap());
        let (predicate, theorem) = check.symbols();
        let target = source_claim_identity(theorem);
        let definition = source_claim_identity(predicate);
        let fresh = evaluate_source_sequent_claim(check, vcs.snapshot(), &policy).unwrap();
        let problem =
            translate_source_sequent(check, core, vcs, subset_atp_profile(), None).unwrap();
        let input = mizar_atp::backend::EncodedBackendProblem::encode(
            &problem,
            mizar_atp::problem::ConcreteFormat::Tptp,
        )
        .unwrap();
        for artifact in [
            read.value,
            parse_canonical_json_bytes(&json, "development-claim").unwrap(),
        ] {
            let stored = read_claim_closure(&artifact).unwrap();
            fresh.validate_stored(&stored).unwrap();
            assert_eq!(stored.source_hash, output.source.source_hash);
            assert_eq!(
                stored.policy_fingerprint,
                policy.policy_fingerprint().hash()
            );
            assert_eq!(stored.targets.as_slice(), std::slice::from_ref(&target));
            assert!(!stored.proof_evidence);
            assert_eq!(stored.records.len(), 5);
            assert!(stored.decisions[0].assumptions.is_empty());
            assert!(stored.decisions[0].unfinished.is_empty());
            assert_eq!(stored.decisions[0].disposition, "development");
            assert!(stored.decisions[0].paths.contains(&vec![
                target.clone(),
                definition.clone(),
                check.membership().as_str().to_owned()
            ]));
            let claim = stored
                .records
                .iter()
                .find(|r| r.identity == target)
                .unwrap();
            assert_eq!(claim.authority, "solver_trusted_batsat");
            assert!(claim.evidence_hash.is_some());
            let evidence = claim.evidence_target.as_deref().unwrap();
            assert!(evidence.contains("assert_false_for_refutation"));
            assert!(evidence.contains("producer=Vampire 4.9"));
            assert!(evidence.contains("kernel_verified formula_substitution"));
            assert!(evidence.contains("by SubsetDef"));
            assert!(stored.decisions[0].paths.contains(&vec![
                    target.clone(),
                    mizar_resolve::resolved_ast::BuiltinId::language_core("set")
                        .unwrap()
                        .as_str()
                        .to_owned()
                ]));
            assert!(evidence.starts_with(&format!(
                "1:{}:",
                mizar_session::lower_hex(problem.target_binding().fingerprint().digest())
            )));
            assert!(evidence.contains(&format!(
                "input={} provenance={}",
                input.input_hash().to_lower_hex(),
                input.provenance_hash().to_lower_hex()
            )));
            assert!(evidence.contains("candidate=source-sequent-v1:"));
        }
        let mismatch = "claim closure differs from current source, evidence or policy";
        for mutation in 0..6 {
            let mut stored = current.record().clone();
            let claim = stored
                .records
                .iter_mut()
                .find(|r| r.identity == target)
                .unwrap();
            match mutation {
                0 => claim.dependencies.clear(),
                1 => claim.evidence_target = Some("foreign".into()),
                2 => claim.evidence_hash = Some("00".repeat(32)),
                3 => stored.decisions[0].disposition = "independent".into(),
                4 => {
                    stored
                        .records
                        .iter_mut()
                        .find(|r| r.identity == definition)
                        .unwrap()
                        .fingerprint = "00".repeat(32)
                }
                _ => stored.source_hash = hash_text("stale"),
            }
            // A well-framed, freshly serialized replacement is still untrusted.
            let decoded = read_claim_closure(&claim_closure_json(&stored).unwrap()).unwrap();
            assert_eq!(fresh.validate_stored(&decoded).unwrap_err(), mismatch);
        }
        let other = BuildSnapshotId::from_published_schema_str(&format!(
            "mizar-session-build-snapshot-v1:{}",
            "74".repeat(32)
        ))
        .unwrap();
        let changed = evaluate_source_sequent_claim(check, other, &policy).unwrap();
        assert_eq!(
            changed.validate_stored(current.record()).unwrap_err(),
            mismatch
        );
    })
    .unwrap();
}

#[test]
fn subset_sequent_kernel_checks_scoped_instances_and_equality() {
    use mizar_atp::backend::{BackendCandidatePayload, run_source_sequent_vampire};
    use mizar_kernel::sat_encoding::EncodedSatProblem;
    let output = subset_sequent_frontend(TRANSITIVITY);
    with_subset_sequent(&output, |check, core, vcs| {
        let run = run_source_sequent_vampire(check, core, vcs, Some([4, 3, 0, 1])).unwrap();
        let candidate = run.candidate_evidence().unwrap();
        let BackendCandidatePayload::FormulaSubstitutionBytes(wire) = candidate.payload() else {
            panic!("expected scoped candidate")
        };
        let vc = vcs.debug_text();
        let problem = EncodedSatProblem::from_source_sequent(check, &vc, wire).unwrap();
        use mizar_kernel::{
            clause::{SymbolKind, Term, VariableId},
            formula_evidence::Formula,
            sat_checker::{SatCheckContext, check_lrat, check_sat_problem},
        };
        assert!(check_sat_problem(&problem, &SatCheckContext::v1()).is_unsat());
        assert_eq!(problem.assertions().len(), 4);
        assert_eq!(
            problem
                .assertions()
                .iter()
                .filter(|a| !a.asserted_true)
                .count(),
            1
        );
        assert!(
            !problem
                .atom_variables()
                .iter()
                .any(|a| a.atom.symbol.kind == SymbolKind::Equality)
        );
        // Separate SAT-CHECK cross-check of this exact Tseitin order. The dev
        // artifact above is based on BatSat and does not consume this witness.
        check_lrat(&problem, SUBSET_RUP).unwrap();
        let wire = std::str::from_utf8(wire).unwrap();
        let replay = |s: &str| EncodedSatProblem::from_source_sequent(check, &vc, s.as_bytes());
        let invalid = "source-sequent.kernel.invalid_instance";
        for (from, to) in [
            ("refute-v1", "consistent-v1"),
            (" 12 23\n", " 23 12\n"),
            ("fresh 3 6", "fresh 3 3"),
            ("fresh 4 7", "fresh 4 6"),
            ("fresh 2 9\n", ""),
            ("fresh 2 9", "fresh 2 8"),
            ("+ 13 6 7 9", "+ 13 7 6 9"),
            ("+ 14 7 8 9", "+ 14 6 8 9"),
            ("+ 13 6 7 9", "+ 13 6 7 2"),
            ("+ 14", "+ 13"),
            ("- 16", "+ 16"),
            ("+ 13", "- 13"),
            ("- 16 6 8 9", "- 16 6 9 9"),
        ] {
            let forged = wire.replacen(from, to, 1);
            assert_ne!(forged, wire);
            assert_eq!(replay(&forged).unwrap_err(), invalid, "{from} -> {to}");
        }
        assert_eq!(
            EncodedSatProblem::from_source_sequent(check, &(vc.clone() + "stale"), wire.as_bytes())
                .unwrap_err(),
            invalid
        );
        assert_eq!(replay(wire.trim_end()).unwrap_err(), invalid);
        let named = replay(&format!("{wire}reflexivity 9\n")).unwrap();
        let equality = named
            .assertions()
            .iter()
            .find(|a| a.equality_instance_id == Some(1))
            .unwrap();
        let Formula::Atom(atom) = &equality.formula else {
            panic!("expected equality")
        };
        assert_eq!(atom.symbol.kind, SymbolKind::Equality);
        assert_eq!(
            atom.arguments,
            [Term::Variable(VariableId(9)), Term::Variable(VariableId(9))]
        );
        assert!(equality.asserted_true && equality.source_formula_id.is_none());
        for suffix in [
            "reflexivity 2\n",
            "symmetry 9\n",
            "reflexivity 9 8\n",
            "reflexivity 9\nfalse\n",
        ] {
            assert_eq!(replay(&format!("{wire}{suffix}")).unwrap_err(), invalid);
        }
        let renamed = subset_sequent_frontend(&TRANSITIVITY.replace('Y', "Middle"));
        with_subset_sequent(&renamed, |other, other_core, other_vcs| {
            let new_vc = other_vcs.debug_text();
            assert_eq!(
                EncodedSatProblem::from_source_sequent(other, &new_vc, wire.as_bytes())
                    .unwrap_err(),
                invalid
            );
            let run = run_source_sequent_vampire(other, other_core, other_vcs, Some([4, 3, 0, 1]))
                .unwrap();
            let BackendCandidatePayload::FormulaSubstitutionBytes(new) =
                run.candidate_evidence().unwrap().payload()
            else {
                panic!("missing renamed candidate")
            };
            let renamed_problem =
                EncodedSatProblem::from_source_sequent(other, &new_vc, new).unwrap();
            assert_eq!(renamed_problem.clauses(), problem.clauses());
            assert_ne!(renamed_problem.target_vc(), problem.target_vc());
            check_lrat(&renamed_problem, SUBSET_RUP).unwrap();
        })
        .unwrap();
    })
    .unwrap();
}

const SUBSET_RUP: &[u8] =
    b"63 0 16 32 48 62 53 49 50 3 15 51 19 31 35 47 60 57 54 13 55 29 58 45 37 11 27 41 38 9 25 39 0\n";

#[test]
fn subset_sequent_no_candidate_or_claim_for_missing_inclusion() {
    use mizar_kernel::{
        sat_checker::{SatCheckContext, SatCheckResult, check_lrat, check_sat_problem},
        sat_encoding::EncodedSatProblem,
    };
    use mizar_proof::{claim::evaluate_source_sequent_claim, policy::VerifierPolicy};
    let output = subset_sequent_frontend(&TRANSITIVITY.replace(" & Y c= Z", ""));
    with_subset_sequent(&output, |check, core, vcs| {
        let policy = VerifierPolicy::development().with_instance_search_limits(Some([4,3,0,1]));
        assert_eq!(evaluate_source_sequent_claim(check, vcs.snapshot(), &policy).unwrap_err(),
            "no guarded Vampire candidate for source sequent");
        // Force the correct schedule for the weakened input through the Kernel
        // even though search produced no proof. All guards and binders remain.
        let problem = translate_source_sequent(check, core, vcs, subset_atp_profile(), None).unwrap();
        let digest = mizar_session::lower_hex(problem.target_binding().fingerprint().digest());
        let (def, goal) = check.roots();
        let wire = format!("refute-v1 {digest} {def} {goal}\nfresh 3 6\nfresh 4 7\nfresh 5 8\nfresh 2 9\n+ 13 6 7 9\n- 14 6 8 9\n");
        let encoded = EncodedSatProblem::from_source_sequent(check, &vcs.debug_text(), wire.as_bytes()).unwrap();
        assert!(matches!(check_sat_problem(&encoded, &SatCheckContext::v1()), SatCheckResult::Sat(_)));
        assert_eq!(check_lrat(&encoded, SUBSET_RUP).unwrap_err(), "invalid LRAT proof");
    }).unwrap();
}

#[test]
fn subset_sequent_requires_closed_citations_and_development_policy() {
    use mizar_frontend::orchestration::{DiagnosticCode, DiagnosticLocation};
    use mizar_proof::{
        claim::{evaluate_source_sequent_claim, source_claim_identity},
        policy::VerifierPolicy,
    };
    let policy = VerifierPolicy::development().with_instance_search_limits(Some([4, 3, 0, 1]));
    let output = subset_sequent_frontend(TRANSITIVITY);
    let invalid_candidate = "source-sequent.atp.invalid_candidate";
    with_subset_sequent(&output, |check, _, vcs| {
        for rejected in [
            VerifierPolicy::development(),
            policy
                .clone()
                .with_instance_search_limits(Some([3, 3, 0, 1])),
            policy
                .clone()
                .with_instance_search_limits(Some([4, 2, 0, 1])),
            policy
                .clone()
                .with_instance_search_limits(Some([4, 3, 0, 0])),
        ] {
            assert_eq!(
                evaluate_source_sequent_claim(check, vcs.snapshot(), &rejected).unwrap_err(),
                invalid_candidate
            );
        }
        for rejected in [
            policy.clone().with_kernel_evidence_formats([]),
            policy.clone().with_require_kernel_certificates(true),
            policy.clone().with_profile_id("publish"),
            policy.clone().with_effective_context(
                hash_text("consumer"),
                vec![source_claim_identity(check.symbols().1)],
                true,
                None,
            ),
            policy.clone().with_effective_context(
                hash_text("consumer"),
                vec![source_claim_identity(check.symbols().0)],
                false,
                None,
            ),
        ] {
            assert_eq!(
                evaluate_source_sequent_claim(check, vcs.snapshot(), &rejected).unwrap_err(),
                "source sequent requires an exact development policy"
            );
        }
    })
    .unwrap();
    let missing = subset_sequent_frontend(&TRANSITIVITY.replace(" by SubsetDef", ""));
    with_subset_sequent(&missing, |check, _, vcs| {
        assert_eq!(
            evaluate_source_sequent_claim(check, vcs.snapshot(), &policy).unwrap_err(),
            invalid_candidate
        );
    })
    .unwrap();
    for dependency in [
        "open theorem Pending: for X being set holds X c= X;",
        "draft theorem Pending: for X being set holds X c= X proof sorry; end;",
    ] {
        let client = TRANSITIVITY.replace("by SubsetDef", "by Pending");
        let pending = subset_sequent_frontend(&format!("{dependency}\n{client}"));
        let expected = if dependency.contains("sorry") {
            assert!(pending.diagnostics.iter().any(|d| {
                d.code == DiagnosticCode::Syntax("malformed_formula_expression".into())
                    && matches!(d.location, DiagnosticLocation::SourceRange(range)
                        if &pending.source.source_text[range.start..range.end] == "sorry")
            }));
            "invalid edition-bound frontend"
        } else {
            assert!(pending.diagnostics.is_empty(), "{:?}", pending.diagnostics);
            CHECKER_REFUSAL
        };
        assert_eq!(
            with_subset_sequent(&pending, |_, _, _| ()).unwrap_err(),
            expected
        );
    }
}
